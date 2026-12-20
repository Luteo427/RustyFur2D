# Записи 1261001–1262000

[По модулям](README.md) · [Предыдущий том](symbols-1261.md) · [Следующий том](symbols-1263.md)

<a id="sym-1261001"></a>

## FSetProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4192 · prototype

```
UE_API EConvertFromTypeResult FSetProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246099)

<a id="sym-1261002"></a>

## FSetProperty::GetValueAddressAtIndex_Direct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4193 · prototype

```
UE_API void * FSetProperty::GetValueAddressAtIndex_Direct(const FProperty * Inner,void * InValueAddress,int32 LogicalIndex) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246105)

<a id="sym-1261003"></a>

## FSetProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4194 · prototype

```
UE_API bool FSetProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246106)

<a id="sym-1261004"></a>

## FSetProperty::LoadTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4195 · prototype

```
UE_API bool FSetProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag=nullptr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246107)

<a id="sym-1261005"></a>

## FSetProperty::SaveTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4196 · prototype

```
UE_API void FSetProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246108)

<a id="sym-1261006"></a>

## FSetProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4197 · prototype

```
UE_API bool FSetProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246109)

<a id="sym-1261007"></a>

## FSetProperty::Visit

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4198 · prototype

```
UE_API EPropertyVisitorControlFlow FSetProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246110)

<a id="sym-1261008"></a>

## FSetProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4199 · prototype

```
UE_API void * FSetProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246111)

<a id="sym-1261009"></a>

## FSetProperty::GetCPPTypeCustom

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4202 · prototype

```
UE_API FString FSetProperty::GetCPPTypeCustom(FString * ExtendedTypeText,uint32 CPPExportFlags,const FString & ElementTypeText,const FString & InElementExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246087)

<a id="sym-1261010"></a>

## FSetProperty::GetNum

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4208 · function

```
int32 FSetProperty::GetNum(void * InSet) const
```

AST · строки 4208–4212

```
4210 Объявляет — FScriptSet* Set = (FScriptSet*)InSet;
4211 Возвращает Set->Num()
```

<a id="sym-1261011"></a>

## FSetProperty::GetStride

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4218 · function

```
int32 FSetProperty::GetStride() const
```

AST · строки 4218–4221

```
4220 Возвращает SetLayout.Size
```

<a id="sym-1261012"></a>

## FSetProperty::IsValidIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4227 · function

```
bool FSetProperty::IsValidIndex(void * InSet,int32 InternalIndex) const
```

AST · строки 4227–4231

```
4229 Объявляет — FScriptSet* Set = (FScriptSet*)InSet;
4230 Возвращает Set->IsValidIndex(InternalIndex)
```

<a id="sym-1261013"></a>

## FSetProperty::GetElementPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4237 · function

```
uint8 * FSetProperty::GetElementPtr(void * InSet,int32 InternalIndex) const
```

AST · строки 4237–4241

```
4239 Объявляет — FScriptSet* Set = (FScriptSet*)InSet;
4240 Возвращает (uint8*)Set->GetData(InternalIndex, SetLayout)
```

<a id="sym-1261014"></a>

## FSetProperty::GetElementProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4243 · function

```
const FProperty * FSetProperty::GetElementProperty() const
```

AST · строки 4243–4246

```
4245 Возвращает ElementProp
```

<a id="sym-1261015"></a>

## FSetProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4249 · prototype

```
UE_API void FSetProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246100)

<a id="sym-1261016"></a>

## FSetProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4252 · prototype

```
UE_API bool FSetProperty::HasIntrusiveUnsetOptionalState() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246112)

<a id="sym-1261017"></a>

## FSetProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4253 · prototype

```
UE_API void FSetProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246113)

<a id="sym-1261018"></a>

## FSetProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4254 · prototype

```
UE_API bool FSetProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246114)

<a id="sym-1261019"></a>

## FSetProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4255 · prototype

```
UE_API void FSetProperty::ClearIntrusiveOptionalValue(void * Data) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246115)

<a id="sym-1261020"></a>

## FSetProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4256 · prototype

```
UE_API void FSetProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243641)

<a id="sym-1261021"></a>

## FScriptArrayHelper::WithScriptArray

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4267 · function

```
auto FScriptArrayHelper::WithScriptArray(CallableType && Callable) const
```

AST · строки 4267–4277

```
4269 Если (!!(ArrayFlags & EArrayPropertyFlags::UsesMemoryImageAllocator))
4271   Возвращает Callable(FreezableArray)
4273 Иначе
4275   Возвращает Callable(HeapArray)
```

<a id="sym-1261022"></a>

## FScriptArrayHelper::FScriptArrayHelper

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4285 · function

```
UE_FORCEINLINE_HINT FScriptArrayHelper::FScriptArrayHelper(const FArrayProperty * InProperty,const void * InArray)
```

Границы Ctags · строки 4285–4288

```
4287 Пустое тело функции.
```

<a id="sym-1261023"></a>

## FScriptArrayHelper::IsValidIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4295 · function

```
UE_FORCEINLINE_HINT bool FScriptArrayHelper::IsValidIndex(int32 Index) const
```

AST · строки 4295–4298

```
4297 Возвращает Index >= 0 && Index < Num()
```

<a id="sym-1261024"></a>

## FScriptArrayHelper::Num

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4303 · function

```
int32 FScriptArrayHelper::Num() const
```

AST · строки 4303–4308

```
4305 Объявляет — int32 Result = WithScriptArray([](auto* Array) { return Array->Num(); });
4306 Вызывает checkSlow(Result >= 0)
4307 Возвращает Result
```

<a id="sym-1261025"></a>

## FScriptArrayHelper::Num::__anona0f82b240a02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4305 · function

```
FScriptArrayHelper::Num::__anona0f82b240a02(auto* Array)
```

Лямбда AST · строки 4305–4305

```
4305 Захват лямбды — []
4305 Возвращает Array->Num()
```

<a id="sym-1261026"></a>

## FScriptArrayHelper::NumUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4314 · function

```
int32 FScriptArrayHelper::NumUnchecked() const
```

AST · строки 4314–4318

```
4316 Объявляет — int32 Result = WithScriptArray([](auto* Array) { return Array->NumUnchecked(); });
4317 Возвращает Result
```

<a id="sym-1261027"></a>

## FScriptArrayHelper::NumUnchecked::__anona0f82b240b02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4316 · function

```
FScriptArrayHelper::NumUnchecked::__anona0f82b240b02(auto* Array)
```

Лямбда AST · строки 4316–4316

```
4316 Захват лямбды — []
4316 Возвращает Array->NumUnchecked()
```

<a id="sym-1261028"></a>

## FScriptArrayHelper::GetRawPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4324 · function

```
uint8 * FScriptArrayHelper::GetRawPtr(int32 Index=0)
```

AST · строки 4324–4333

```
4326 Если (!Num())
4328   Вызывает checkSlow(!Index)
4329   Возвращает NULL
4331 Вызывает checkSlow(IsValidIndex(Index))
4332 Возвращает (uint8*)WithScriptArray([](auto* Array) { return Array->GetData(); }) + Index * static_cast<size_t>(ElementSize)
```

<a id="sym-1261029"></a>

## FScriptArrayHelper::GetRawPtr::__anona0f82b240c02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4332 · function

```
FScriptArrayHelper::GetRawPtr::__anona0f82b240c02(auto* Array)
```

Лямбда AST · строки 4332–4332

```
4332 Захват лямбды — []
4332 Возвращает Array->GetData()
```

<a id="sym-1261030"></a>

## FScriptArrayHelper::GetElementPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4340 · function

```
UE_FORCEINLINE_HINT uint8 * FScriptArrayHelper::GetElementPtr(int32 Index=0)
```

Возвращает результат GetRawPtr с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4340–4343

```
4342 Возвращает GetRawPtr(Index)
```

<a id="sym-1261031"></a>

## FScriptArrayHelper::EmptyAndAddValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4348 · function

```
void FScriptArrayHelper::EmptyAndAddValues(int32 Count)
```

AST · строки 4348–4354

```
4350 Вызывает check(Count>=0)
4351 Вызывает checkSlow(Num() >= 0)
4352 Вызывает EmptyValues(Count)
4353 Вызывает AddValues(Count)
```

<a id="sym-1261032"></a>

## FScriptArrayHelper::EmptyAndAddUninitializedValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4359 · function

```
void FScriptArrayHelper::EmptyAndAddUninitializedValues(int32 Count)
```

AST · строки 4359–4365

```
4361 Вызывает check(Count>=0)
4362 Вызывает checkSlow(Num() >= 0)
4363 Вызывает EmptyValues(Count)
4364 Вызывает AddUninitializedValues(Count)
```

<a id="sym-1261033"></a>

## FScriptArrayHelper::ExpandForIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4372 · function

```
bool FScriptArrayHelper::ExpandForIndex(int32 Index)
```

AST · строки 4372–4382

```
4374 Вызывает check(Index>=0)
4375 Вызывает checkSlow(Num() >= 0)
4376 Если (Index >= Num())
4378   Вызывает AddValues(Index - Num() + 1)
4379   Возвращает true
4381 Возвращает false
```

<a id="sym-1261034"></a>

## FScriptArrayHelper::Resize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4387 · function

```
void FScriptArrayHelper::Resize(int32 Count)
```

AST · строки 4387–4403

```
4389 Если (Count < 0)
4391   Вызывает UE::Core::Private::OnInvalidArrayNum(Count)
4394 Объявляет — int32 OldNum = Num();
4395 Если (Count > OldNum)
4397   Вызывает AddValues(Count - OldNum)
4399 Иначе
4399   Если (Count < OldNum)
4401     Вызывает RemoveValues(Count, OldNum - Count)
```

<a id="sym-1261035"></a>

## FScriptArrayHelper::AddValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4409 · function

```
int32 FScriptArrayHelper::AddValues(int32 Count)
```

AST · строки 4409–4414

```
4411 Объявляет — const int32 OldNum = AddUninitializedValues(Count);
4412 Вызывает ConstructItems(OldNum, Count)
4413 Возвращает OldNum
```

<a id="sym-1261036"></a>

## FScriptArrayHelper::AddValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4419 · function

```
UE_FORCEINLINE_HINT int32 FScriptArrayHelper::AddValue()
```

Возвращает результат AddValues с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4419–4422

```
4421 Возвращает AddValues(1)
```

<a id="sym-1261037"></a>

## FScriptArrayHelper::AddUninitializedValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4428 · function

```
int32 FScriptArrayHelper::AddUninitializedValues(int32 Count)
```

AST · строки 4428–4434

```
4430 Вызывает check(Count>=0)
4431 Вызывает checkSlow(Num() >= 0)
4432 Объявляет — const int32 OldNum = WithScriptArray([this, Count](auto* Array) { return Array->Add(Count, ElementSize, ElementAlignment); });
4433 Возвращает OldNum
```

<a id="sym-1261038"></a>

## FScriptArrayHelper::AddUninitializedValues::__anona0f82b240d02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4432 · function

```
FScriptArrayHelper::AddUninitializedValues::__anona0f82b240d02(auto* Array)
```

Лямбда AST · строки 4432–4432

```
4432 Захват лямбды — [this, Count]
4432 Возвращает Array->Add(Count, ElementSize, ElementAlignment)
```

<a id="sym-1261039"></a>

## FScriptArrayHelper::AddUninitializedValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4439 · function

```
UE_FORCEINLINE_HINT int32 FScriptArrayHelper::AddUninitializedValue()
```

Возвращает результат AddUninitializedValues с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4439–4442

```
4441 Возвращает AddUninitializedValues(1)
```

<a id="sym-1261040"></a>

## FScriptArrayHelper::InsertValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4448 · function

```
void FScriptArrayHelper::InsertValues(int32 Index,int32 Count=1)
```

AST · строки 4448–4454

```
4450 Вызывает check(Count>=0)
4451 Вызывает check(Index>=0 && Index <= Num())
4452 Вызывает WithScriptArray([this, Index, Count](auto* Array) { Array->Insert(Index, Count, ElementSize, ElementAlignment); })
4453 Вызывает ConstructItems(Index, Count)
```

<a id="sym-1261041"></a>

## FScriptArrayHelper::InsertValues::__anona0f82b240e02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4452 · function

```
FScriptArrayHelper::InsertValues::__anona0f82b240e02(auto* Array)
```

Лямбда AST · строки 4452–4452

```
4452 Захват лямбды — [this, Index, Count]
4452 Вызывает Array->Insert(Index, Count, ElementSize, ElementAlignment)
```

<a id="sym-1261042"></a>

## FScriptArrayHelper::EmptyValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4459 · function

```
void FScriptArrayHelper::EmptyValues(int32 Slack=0)
```

AST · строки 4459–4471

```
4461 Вызывает checkSlow(Slack>=0)
4462 Объявляет — const int32 OldNum = NumUnchecked();
4463 Если (OldNum)
4465   Вызывает DestructItems(0, OldNum)
4467 Если (OldNum || Slack)
4469   Вызывает WithScriptArray([this, Slack](auto* Array) { Array->Empty(Slack, ElementSize, ElementAlignment); })
```

<a id="sym-1261043"></a>

## FScriptArrayHelper::EmptyValues::__anona0f82b240f02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4469 · function

```
FScriptArrayHelper::EmptyValues::__anona0f82b240f02(auto* Array)
```

Лямбда AST · строки 4469–4469

```
4469 Захват лямбды — [this, Slack]
4469 Вызывает Array->Empty(Slack, ElementSize, ElementAlignment)
```

<a id="sym-1261044"></a>

## FScriptArrayHelper::RemoveValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4477 · function

```
void FScriptArrayHelper::RemoveValues(int32 Index,int32 Count=1)
```

AST · строки 4477–4483

```
4479 Вызывает check(Count>=0)
4480 Вызывает check(Index>=0 && Index + Count <= Num())
4481 Вызывает DestructItems(Index, Count)
4482 Вызывает WithScriptArray([this, Index, Count](auto* Array) { Array->Remove(Index, Count, ElementSize, ElementAlignment); })
```

<a id="sym-1261045"></a>

## FScriptArrayHelper::RemoveValues::__anona0f82b241002

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4482 · function

```
FScriptArrayHelper::RemoveValues::__anona0f82b241002(auto* Array)
```

Лямбда AST · строки 4482–4482

```
4482 Захват лямбды — [this, Index, Count]
4482 Вызывает Array->Remove(Index, Count, ElementSize, ElementAlignment)
```

<a id="sym-1261046"></a>

## FScriptArrayHelper::ClearValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4490 · function

```
void FScriptArrayHelper::ClearValues(int32 Index,int32 Count=1)
```

AST · строки 4490–4495

```
4492 Вызывает check(Count>=0)
4493 Вызывает check(Index>=0)
4494 Вызывает ClearItems(Index, Count)
```

<a id="sym-1261047"></a>

## FScriptArrayHelper::SwapValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4502 · function

```
void FScriptArrayHelper::SwapValues(int32 A,int32 B)
```

AST · строки 4502–4505

```
4504 Вызывает WithScriptArray([this, A, B](auto* Array) { Array->SwapMemory(A, B, ElementSize); })
```

<a id="sym-1261048"></a>

## FScriptArrayHelper::SwapValues::__anona0f82b241102

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4504 · function

```
FScriptArrayHelper::SwapValues::__anona0f82b241102(auto* Array)
```

Лямбда AST · строки 4504–4504

```
4504 Захват лямбды — [this, A, B]
4504 Вызывает Array->SwapMemory(A, B, ElementSize)
```

<a id="sym-1261049"></a>

## FScriptArrayHelper::MoveAssign

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4512 · function

```
void FScriptArrayHelper::MoveAssign(void * InOtherArray)
```

AST · строки 4512–4518

```
4514 Вызывает checkSlow(InOtherArray)
4516 Вызывает DestructItems(0, Num())
4517 Вызывает WithScriptArray([this, InOtherArray](auto* Array) { Array->MoveAssign(*static_cast<decltype(Array)>(InOtherArray), ElementSize, ElementAlignment); })
```

<a id="sym-1261050"></a>

## FScriptArrayHelper::MoveAssign::__anona0f82b241202

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4517 · function

```
FScriptArrayHelper::MoveAssign::__anona0f82b241202(auto* Array)
```

Лямбда AST · строки 4517–4517

```
4517 Захват лямбды — [this, InOtherArray]
4517 Вызывает Array->MoveAssign(*static_cast<decltype(Array)>(InOtherArray), ElementSize, ElementAlignment)
```

<a id="sym-1261051"></a>

## FScriptArrayHelper::CountBytes

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4524 · function

```
void FScriptArrayHelper::CountBytes(FArchive & Ar) const
```

AST · строки 4524–4527

```
4526 Вызывает WithScriptArray([this, &Ar](auto* Array) { Array->CountBytes(Ar, ElementSize); })
```

<a id="sym-1261052"></a>

## FScriptArrayHelper::CountBytes::__anona0f82b241302

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4526 · function

```
FScriptArrayHelper::CountBytes::__anona0f82b241302(auto* Array)
```

Лямбда AST · строки 4526–4526

```
4526 Захват лямбды — [this, &Ar]
4526 Вызывает Array->CountBytes(Ar, ElementSize)
```

<a id="sym-1261053"></a>

## FScriptArrayHelper::DestroyContainer_Unsafe

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4532 · function

```
void FScriptArrayHelper::DestroyContainer_Unsafe()
```

AST · строки 4532–4535

```
4534 Вызывает WithScriptArray([](auto* Array) { DestructItem(Array); })
```

<a id="sym-1261054"></a>

## FScriptArrayHelper::DestroyContainer_Unsafe::__anona0f82b241402

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4534 · function

```
FScriptArrayHelper::DestroyContainer_Unsafe::__anona0f82b241402(auto* Array)
```

Лямбда AST · строки 4534–4534

```
4534 Захват лямбды — []
4534 Вызывает DestructItem(Array)
```

<a id="sym-1261055"></a>

## FScriptArrayHelper::CreateHelperFormInnerProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4537 · function

```
FScriptArrayHelper FScriptArrayHelper::CreateHelperFormInnerProperty(const FProperty * InInnerProperty,const void * InArray,EArrayPropertyFlags InArrayFlags=EArrayPropertyFlags::None)
```

AST · строки 4537–4540

```
4539 Возвращает FScriptArrayHelper(Internal, InInnerProperty, InArray, InInnerProperty->GetElementSize(), InInnerProperty->GetMinAlignment(), InArrayFlags)
```

<a id="sym-1261056"></a>

## FScriptArrayHelper::FScriptArrayHelper

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4543 · function

```
FScriptArrayHelper::FScriptArrayHelper(EInternal,const FProperty * InInnerProperty,const void * InArray,int32 InElementSize,uint32 InElementAlignment,EArrayPropertyFlags InArrayFlags)
```

AST · строки 4543–4561

```
4544 Инициализирует — : InnerProperty(InInnerProperty) , ElementSize(InElementSize) , ElementAlignment(InElementAlignment) , ArrayFlags(InArrayFlags)
4550 Если (!!(InArrayFlags & EArrayPropertyFlags::UsesMemoryImageAllocator))
4552   Записывает в FreezableArray значение (FFreezableScriptArray*)InArray
4554 Иначе
4556   Записывает в HeapArray значение (FScriptArray*)InArray
4559 Вызывает check(ElementSize > 0)
4560 Вызывает check(InnerProperty)
```

<a id="sym-1261057"></a>

## FScriptArrayHelper::ConstructItems

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4568 · function

```
void FScriptArrayHelper::ConstructItems(int32 Index,int32 Count)
```

AST · строки 4568–4589

```
4570 Вызывает checkSlow(Count >= 0)
4571 Вызывает checkSlow(Index >= 0)
4572 Вызывает checkSlow(Index <= Num())
4573 Вызывает checkSlow(Index + Count <= Num())
4574 Если (Count > 0)
4576   Объявляет — uint8* Dest = GetRawPtr(Index);
4577   Если (InnerProperty->PropertyFlags & CPF_ZeroConstructor)
4579     Вызывает FMemory::Memzero(Dest, Count * static_cast<size_t>(ElementSize))
4581   Иначе
4583     Цикл — for (int32 LoopIndex = 0; LoopIndex < Count; LoopIndex++, Dest += ElementSize)
4585       Вызывает InnerProperty->InitializeValue(Dest)
```

<a id="sym-1261058"></a>

## FScriptArrayHelper::DestructItems

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4595 · function

```
void FScriptArrayHelper::DestructItems(int32 Index,int32 Count)
```

AST · строки 4595–4611

```
4597 Если (!(InnerProperty->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)))
4599   Вызывает checkSlow(Count >= 0)
4600   Вызывает checkSlow(Index >= 0)
4601   Вызывает checkSlow(Index + Count <= Num())
4602   Если (Count > 0)
4604     Объявляет — uint8* Dest = GetRawPtr(Index);
4605     Цикл — for (int32 LoopIndex = 0; LoopIndex < Count; LoopIndex++, Dest += ElementSize)
4607       Вызывает InnerProperty->DestroyValue(Dest)
```

<a id="sym-1261059"></a>

## FScriptArrayHelper::ClearItems

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4617 · function

```
void FScriptArrayHelper::ClearItems(int32 Index,int32 Count)
```

AST · строки 4617–4638

```
4619 Вызывает checkSlow(Count >= 0)
4620 Вызывает checkSlow(Index >= 0)
4621 Вызывает checkSlow(Index < Num())
4622 Вызывает checkSlow(Index + Count <= Num())
4623 Если (Count > 0)
4625   Объявляет — uint8* Dest = GetRawPtr(Index);
4626   Если ((InnerProperty->PropertyFlags & (CPF_ZeroConstructor | CPF_NoDestructor)) == (CPF_ZeroConstructor | CPF_NoDestructor))
4628     Вызывает FMemory::Memzero(Dest, Count * static_cast<size_t>(ElementSize))
4630   Иначе
4632     Цикл — for (int32 LoopIndex = 0; LoopIndex < Count; LoopIndex++, Dest += ElementSize)
4634       Вызывает InnerProperty->ClearValue(Dest)
```

<a id="sym-1261060"></a>

## FScriptArrayHelper_InContainer::FScriptArrayHelper_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4654 · function

```
UE_FORCEINLINE_HINT FScriptArrayHelper_InContainer::FScriptArrayHelper_InContainer(const FArrayProperty * InProperty,const void * InContainer,int32 FixedArrayIndex=0)
```

Границы Ctags · строки 4654–4657

```
4656 Пустое тело функции.
```

<a id="sym-1261061"></a>

## FScriptArrayHelper_InContainer::FScriptArrayHelper_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4659 · function

```
UE_FORCEINLINE_HINT FScriptArrayHelper_InContainer::FScriptArrayHelper_InContainer(const FArrayProperty * InProperty,const UObject * InContainer,int32 FixedArrayIndex=0)
```

Границы Ctags · строки 4659–4662

```
4661 Пустое тело функции.
```

<a id="sym-1261062"></a>

## TScriptContainerIterator::TScriptContainerIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4677 · function

```
TScriptContainerIterator::TScriptContainerIterator(const ContainerType & InContainer)
```

AST · строки 4677–4680

```
4677 Инициализирует — : Container(InContainer)
4679 Вызывает Advance()
```

<a id="sym-1261063"></a>

## TScriptContainerIterator::TScriptContainerIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4682 · function

```
TScriptContainerIterator::TScriptContainerIterator(const ContainerType & InContainer,const int32 InLogicalIndex)
```

AST · строки 4682–4697

```
4682 Инициализирует — : Container(InContainer)
4684 Объявляет — const int32 MaxIndex = Container.GetMaxIndex();
4685 Если (MaxIndex == Container.Num())
4687   Записывает в InternalIndex значение InLogicalIndex
4688   Записывает в LogicalIndex значение InLogicalIndex
4689   Завершает вызов без значения
4692 Тело цикла — do
4694   Вызывает Advance()
4692 Условие продолжения — (LogicalIndex < InLogicalIndex && InternalIndex < MaxIndex)
```

<a id="sym-1261064"></a>

## TScriptContainerIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4699 · function

```
TScriptContainerIterator & TScriptContainerIterator::operator ++()
```

Границы Ctags · строки 4699–4703

```
4701 Вызывает Advance()
4702 Возвращает *this
```

<a id="sym-1261065"></a>

## TScriptContainerIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4705 · function

```
TScriptContainerIterator TScriptContainerIterator::operator ++(int)
```

AST · строки 4705–4710

```
4707 Объявляет — const TScriptContainerIterator Temp(*this);
4708 Вызывает Advance()
4709 Возвращает Temp
```

<a id="sym-1261066"></a>

## TScriptContainerIterator::operator bool

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4712 · function

```
TScriptContainerIterator::operator bool() const
```

Возвращает результат Container.IsValidIndex с аргументами InternalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4712–4715

```
4714 Возвращает Container.IsValidIndex(InternalIndex)
```

<a id="sym-1261067"></a>

## TScriptContainerIterator::GetInternalIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4717 · function

```
int32 TScriptContainerIterator::GetInternalIndex() const
```

AST · строки 4717–4720

```
4719 Возвращает InternalIndex
```

<a id="sym-1261068"></a>

## TScriptContainerIterator::GetLogicalIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4722 · function

```
int32 TScriptContainerIterator::GetLogicalIndex() const
```

AST · строки 4722–4725

```
4724 Возвращает LogicalIndex
```

<a id="sym-1261069"></a>

## TScriptContainerIterator::Advance

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4732 · function

```
void TScriptContainerIterator::Advance()
```

AST · строки 4732–4742

```
4734 Операция — ++InternalIndex
4735 Объявляет — const int32 MaxIndex = Container.GetMaxIndex();
4736 Цикл с условием — while (InternalIndex < MaxIndex && !Container.IsValidIndex(InternalIndex))
4738   Операция — ++InternalIndex
4741 Операция — ++LogicalIndex
```

<a id="sym-1261070"></a>

## FScriptMapHelper::WithScriptMap

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4766 · function

```
auto FScriptMapHelper::WithScriptMap(CallableType && Callable) const
```

AST · строки 4766–4776

```
4768 Если (!!(MapFlags & EMapPropertyFlags::UsesMemoryImageAllocator))
4770   Возвращает Callable(FreezableMap)
4772 Иначе
4774   Возвращает Callable(HeapMap)
```

<a id="sym-1261071"></a>

## FScriptMapHelper::FScriptMapHelper

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4785 · function

```
FScriptMapHelper::FScriptMapHelper(const FMapProperty * InProperty,const void * InMap)
```

AST · строки 4785–4788

```
4786 Инициализирует — : FScriptMapHelper(Internal, InProperty->KeyProp, InProperty->ValueProp, InMap, InProperty->MapLayout, InProperty->MapFlags)
4787 Пустое тело функции.
```

<a id="sym-1261072"></a>

## FScriptMapHelper::FScriptMapHelper

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4790 · function

```
FScriptMapHelper::FScriptMapHelper(FProperty * InKeyProp,FProperty * InValueProp,const void * InMap,const FScriptMapLayout & InMapLayout,EMapPropertyFlags InMapFlags)
```

AST · строки 4790–4793

```
4791 Инициализирует — : FScriptMapHelper(Internal, InKeyProp, InValueProp, InMap, InMapLayout, InMapFlags)
4792 Пустое тело функции.
```

<a id="sym-1261073"></a>

## FScriptMapHelper::CreateIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4797 · function

```
FIterator FScriptMapHelper::CreateIterator() const
```

Возвращает результат FIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4797–4800

```
4799 Возвращает FIterator(*this)
```

<a id="sym-1261074"></a>

## FScriptMapHelper::CreateIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4802 · function

```
FIterator FScriptMapHelper::CreateIterator(const int32 InLogicalIndex) const
```

Возвращает результат FIterator с аргументами *this, InLogicalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4802–4805

```
4804 Возвращает FIterator(*this, InLogicalIndex)
```

<a id="sym-1261075"></a>

## FScriptMapHelper::IsValidIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4814 · function

```
UE_FORCEINLINE_HINT bool FScriptMapHelper::IsValidIndex(int32 InternalIndex) const
```

AST · строки 4814–4817

```
4816 Возвращает WithScriptMap([InternalIndex](auto* Map) { return Map->IsValidIndex(InternalIndex); })
```

<a id="sym-1261076"></a>

## FScriptMapHelper::IsValidIndex::__anona0f82b241602

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4816 · function

```
FScriptMapHelper::IsValidIndex::__anona0f82b241602(auto* Map)
```

Лямбда AST · строки 4816–4816

```
4816 Захват лямбды — [InternalIndex]
4816 Возвращает Map->IsValidIndex(InternalIndex)
```

<a id="sym-1261077"></a>

## FScriptMapHelper::Num

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4824 · function

```
int32 FScriptMapHelper::Num() const
```

AST · строки 4824–4829

```
4826 Объявляет — int32 Result = WithScriptMap([](auto* Map) { return Map->Num(); });
4827 Вызывает checkSlow(Result >= 0)
4828 Возвращает Result
```

<a id="sym-1261078"></a>

## FScriptMapHelper::Num::__anona0f82b241702

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4826 · function

```
FScriptMapHelper::Num::__anona0f82b241702(auto* Map)
```

Лямбда AST · строки 4826–4826

```
4826 Захват лямбды — []
4826 Возвращает Map->Num()
```

<a id="sym-1261079"></a>

## FScriptMapHelper::NumUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4836 · function

```
int32 FScriptMapHelper::NumUnchecked() const
```

AST · строки 4836–4841

```
4838 Объявляет — int32 Result = WithScriptMap([](auto* Map) { return Map->NumUnchecked(); });
4839 Вызывает checkSlow(Result >= 0)
4840 Возвращает Result
```

<a id="sym-1261080"></a>

## FScriptMapHelper::NumUnchecked::__anona0f82b241802

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4838 · function

```
FScriptMapHelper::NumUnchecked::__anona0f82b241802(auto* Map)
```

Лямбда AST · строки 4838–4838

```
4838 Захват лямбды — []
4838 Возвращает Map->NumUnchecked()
```

<a id="sym-1261081"></a>

## FScriptMapHelper::GetMaxIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4848 · function

```
int32 FScriptMapHelper::GetMaxIndex() const
```

AST · строки 4848–4856

```
4850 Возвращает WithScriptMap([](auto* Map) { int32 Result = Map->GetMaxIndex(); checkSlow(Result >= Map->Num()); return Result; })
```

<a id="sym-1261082"></a>

## FScriptMapHelper::GetMaxIndex::__anona0f82b241902

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4851 · function

```
FScriptMapHelper::GetMaxIndex::__anona0f82b241902(auto* Map)
```

Лямбда AST · строки 4851–4855

```
4850 Захват лямбды — []
4852 Объявляет — int32 Result = Map->GetMaxIndex();
4853 Вызывает checkSlow(Result >= Map->Num())
4854 Возвращает Result
```

<a id="sym-1261083"></a>

## FScriptMapHelper::GetPairPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4865 · function

```
uint8 * FScriptMapHelper::GetPairPtr(int32 InternalIndex)
```

AST · строки 4865–4878

```
4867 Возвращает WithScriptMap([this, InternalIndex](auto* Map) -> uint8* { if (Map->Num() == 0) { checkf(InternalIndex == 0, TEXT("Legacy implementation was only allowing requesting InternalIndex 0 on an empty container.")); return nullptr; } checkf(IsValidIndex(InternalIndex), TEXT("Invalid internal index. Use IsValidIndex before calling this method.")); return (uint8*)Map->GetData(InternalIndex, MapLayout); })
```

<a id="sym-1261084"></a>

## FScriptMapHelper::GetPairPtr::__anona0f82b241a02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4868 · function

```
uint8 * FScriptMapHelper::GetPairPtr::__anona0f82b241a02(auto* Map)
```

Лямбда AST · строки 4868–4877

```
4867 Захват лямбды — [this, InternalIndex]
4869 Если (Map->Num() == 0)
4871   Вызывает checkf(InternalIndex == 0, TEXT("Legacy implementation was only allowing requesting InternalIndex 0 on an empty container."))
4872   Возвращает nullptr
4875 Вызывает checkf(IsValidIndex(InternalIndex), TEXT("Invalid internal index. Use IsValidIndex before calling this method."))
4876 Возвращает (uint8*)Map->GetData(InternalIndex, MapLayout)
```

<a id="sym-1261085"></a>

## FScriptMapHelper::GetPairPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4887 · function

```
UE_FORCEINLINE_HINT const uint8 * FScriptMapHelper::GetPairPtr(const int32 InternalIndex) const
```

AST · строки 4887–4890

```
4889 Возвращает const_cast<FScriptMapHelper*>(this)->GetPairPtr(InternalIndex)
```

<a id="sym-1261086"></a>

## FScriptMapHelper::GetKeyPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4901 · function

```
uint8 * FScriptMapHelper::GetKeyPtr(int32 InternalIndex)
```

AST · строки 4901–4914

```
4903 Возвращает WithScriptMap([this, InternalIndex](auto* Map) -> uint8* { if (Map->Num() == 0) { checkf(InternalIndex == 0, TEXT("Legacy implementation was only allowing requesting InternalIndex 0 on an empty container.")); return nullptr; } checkf(IsValidIndex(InternalIndex), TEXT("Invalid internal index. Use IsValidIndex before calling this method.")); return (uint8*)Map->GetData(InternalIndex, MapLayout); })
```

<a id="sym-1261087"></a>

## FScriptMapHelper::GetKeyPtr::__anona0f82b241b02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4904 · function

```
uint8 * FScriptMapHelper::GetKeyPtr::__anona0f82b241b02(auto* Map)
```

Лямбда AST · строки 4904–4913

```
4903 Захват лямбды — [this, InternalIndex]
4905 Если (Map->Num() == 0)
4907   Вызывает checkf(InternalIndex == 0, TEXT("Legacy implementation was only allowing requesting InternalIndex 0 on an empty container."))
4908   Возвращает nullptr
4911 Вызывает checkf(IsValidIndex(InternalIndex), TEXT("Invalid internal index. Use IsValidIndex before calling this method."))
4912 Возвращает (uint8*)Map->GetData(InternalIndex, MapLayout)
```

<a id="sym-1261088"></a>

## FScriptMapHelper::GetValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4923 · function

```
uint8 * FScriptMapHelper::GetValuePtr(int32 InternalIndex)
```

AST · строки 4923–4936

```
4925 Возвращает WithScriptMap([this, InternalIndex](auto* Map) -> uint8* { if (Map->Num() == 0) { checkf(InternalIndex == 0, TEXT("Legacy implementation was only allowing requesting InternalIndex 0 on an empty container.")); return nullptr; } checkf(IsValidIndex(InternalIndex), TEXT("Invalid internal index. Use IsValidIndex before calling this method.")); return (uint8*)Map->GetData(InternalIndex, MapLayout) + MapLayout.ValueOffset; })
```

<a id="sym-1261089"></a>

## FScriptMapHelper::GetValuePtr::__anona0f82b241c02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4926 · function

```
uint8 * FScriptMapHelper::GetValuePtr::__anona0f82b241c02(auto* Map)
```

Лямбда AST · строки 4926–4935

```
4925 Захват лямбды — [this, InternalIndex]
4927 Если (Map->Num() == 0)
4929   Вызывает checkf(InternalIndex == 0, TEXT("Legacy implementation was only allowing requesting InternalIndex 0 on an empty container."))
4930   Возвращает nullptr
4933 Вызывает checkf(IsValidIndex(InternalIndex), TEXT("Invalid internal index. Use IsValidIndex before calling this method."))
4934 Возвращает (uint8*)Map->GetData(InternalIndex, MapLayout) + MapLayout.ValueOffset
```

<a id="sym-1261090"></a>

## FScriptMapHelper::GetPairPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4945 · function

```
uint8 * FScriptMapHelper::GetPairPtr(const FIterator Iterator)
```

AST · строки 4945–4952

```
4947 Возвращает WithScriptMap([this, Iterator](auto* Map) -> uint8* { checkf(Iterator, TEXT("Invalid Iterator. Test Iterator before calling this method.")); return (uint8*)Map->GetData(Iterator.GetInternalIndex(), MapLayout); })
```

<a id="sym-1261091"></a>

## FScriptMapHelper::GetPairPtr::__anona0f82b241d02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4948 · function

```
uint8 * FScriptMapHelper::GetPairPtr::__anona0f82b241d02(auto* Map)
```

Лямбда AST · строки 4948–4951

```
4947 Захват лямбды — [this, Iterator]
4949 Вызывает checkf(Iterator, TEXT("Invalid Iterator. Test Iterator before calling this method."))
4950 Возвращает (uint8*)Map->GetData(Iterator.GetInternalIndex(), MapLayout)
```

<a id="sym-1261092"></a>

## FScriptMapHelper::GetPairPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4961 · function

```
UE_FORCEINLINE_HINT const uint8 * FScriptMapHelper::GetPairPtr(const FIterator Iterator) const
```

AST · строки 4961–4964

```
4963 Возвращает const_cast<FScriptMapHelper*>(this)->GetPairPtr(Iterator)
```

<a id="sym-1261093"></a>

## FScriptMapHelper::GetKeyPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4975 · function

```
uint8 * FScriptMapHelper::GetKeyPtr(const FIterator Iterator)
```

AST · строки 4975–4982

```
4977 Возвращает WithScriptMap([this, Iterator](auto* Map) -> uint8* { checkf(Iterator, TEXT("Invalid Iterator. Test Iterator before calling this method.")); return (uint8*)Map->GetData(Iterator.GetInternalIndex(), MapLayout); })
```

<a id="sym-1261094"></a>

## FScriptMapHelper::GetKeyPtr::__anona0f82b241e02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4978 · function

```
uint8 * FScriptMapHelper::GetKeyPtr::__anona0f82b241e02(auto* Map)
```

Лямбда AST · строки 4978–4981

```
4977 Захват лямбды — [this, Iterator]
4979 Вызывает checkf(Iterator, TEXT("Invalid Iterator. Test Iterator before calling this method."))
4980 Возвращает (uint8*)Map->GetData(Iterator.GetInternalIndex(), MapLayout)
```

<a id="sym-1261095"></a>

## FScriptMapHelper::GetKeyPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4993 · function

```
UE_FORCEINLINE_HINT const uint8 * FScriptMapHelper::GetKeyPtr(const FIterator Iterator) const
```

AST · строки 4993–4996

```
4995 Возвращает const_cast<FScriptMapHelper*>(this)->GetKeyPtr(Iterator)
```

<a id="sym-1261096"></a>

## FScriptMapHelper::GetValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5005 · function

```
uint8 * FScriptMapHelper::GetValuePtr(const FIterator Iterator)
```

AST · строки 5005–5012

```
5007 Возвращает WithScriptMap([this, Iterator](auto* Map) -> uint8* { checkf(Iterator, TEXT("Invalid Iterator. Test Iterator before calling this method.")); return (uint8*)Map->GetData(Iterator.GetInternalIndex(), MapLayout) + MapLayout.ValueOffset; })
```

<a id="sym-1261097"></a>

## FScriptMapHelper::GetValuePtr::__anona0f82b241f02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5008 · function

```
uint8 * FScriptMapHelper::GetValuePtr::__anona0f82b241f02(auto* Map)
```

Лямбда AST · строки 5008–5011

```
5007 Захват лямбды — [this, Iterator]
5009 Вызывает checkf(Iterator, TEXT("Invalid Iterator. Test Iterator before calling this method."))
5010 Возвращает (uint8*)Map->GetData(Iterator.GetInternalIndex(), MapLayout) + MapLayout.ValueOffset
```

<a id="sym-1261098"></a>

## FScriptMapHelper::GetValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5021 · function

```
UE_FORCEINLINE_HINT const uint8 * FScriptMapHelper::GetValuePtr(const FIterator Iterator) const
```

AST · строки 5021–5024

```
5023 Возвращает const_cast<FScriptMapHelper*>(this)->GetValuePtr(Iterator)
```

<a id="sym-1261099"></a>

## FScriptMapHelper::FindNthPairPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5032 · function

```
uint8 * FScriptMapHelper::FindNthPairPtr(int32 N)
```

AST · строки 5032–5036

```
5034 Объявляет — const int32 InternalIndex = FindInternalIndex(N);
5035 Возвращает (InternalIndex != INDEX_NONE) ? GetPairPtrWithoutCheck(InternalIndex) : nullptr
```

<a id="sym-1261100"></a>

## FScriptMapHelper::FindNthKeyPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5044 · function

```
uint8 * FScriptMapHelper::FindNthKeyPtr(int32 N)
```

AST · строки 5044–5048

```
5046 Объявляет — const int32 InternalIndex = FindInternalIndex(N);
5047 Возвращает (InternalIndex != INDEX_NONE) ? GetKeyPtrWithoutCheck(InternalIndex) : nullptr
```

<a id="sym-1261101"></a>

## FScriptMapHelper::FindNthValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5056 · function

```
uint8 * FScriptMapHelper::FindNthValuePtr(int32 N)
```

AST · строки 5056–5060

```
5058 Объявляет — const int32 InternalIndex = FindInternalIndex(N);
5059 Возвращает (InternalIndex != INDEX_NONE) ? GetValuePtrWithoutCheck(InternalIndex) : nullptr
```

<a id="sym-1261102"></a>

## FScriptMapHelper::FindNthPairPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5068 · function

```
const uint8 * FScriptMapHelper::FindNthPairPtr(int32 N) const
```

AST · строки 5068–5072

```
5070 Объявляет — const int32 InternalIndex = FindInternalIndex(N);
5071 Возвращает (InternalIndex != INDEX_NONE) ? GetPairPtrWithoutCheck(InternalIndex) : nullptr
```

<a id="sym-1261103"></a>

## FScriptMapHelper::MoveAssign

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5080 · function

```
void FScriptMapHelper::MoveAssign(void * InOtherMap)
```

AST · строки 5080–5089

```
5082 Вызывает checkSlow(InOtherMap)
5084 Вызывает DestructItems(0, Num())
5085 Возвращает WithScriptMap([this, InOtherMap](auto* Map) { Map->MoveAssign(*(decltype(Map))InOtherMap, MapLayout); })
```

<a id="sym-1261104"></a>

## FScriptMapHelper::MoveAssign::__anona0f82b242002

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5086 · function

```
FScriptMapHelper::MoveAssign::__anona0f82b242002(auto* Map)
```

Лямбда AST · строки 5086–5088

```
5085 Захват лямбды — [this, InOtherMap]
5087 Вызывает Map->MoveAssign(*(decltype(Map))InOtherMap, MapLayout)
```

<a id="sym-1261105"></a>

## FScriptMapHelper::AddUninitializedValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5096 · function

```
int32 FScriptMapHelper::AddUninitializedValue()
```

AST · строки 5096–5104

```
5098 Возвращает WithScriptMap([this](auto* Map) { checkSlow(Map->Num() >= 0); return Map->AddUninitialized(MapLayout); })
```

<a id="sym-1261106"></a>

## FScriptMapHelper::AddUninitializedValue::__anona0f82b242102

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5099 · function

```
FScriptMapHelper::AddUninitializedValue::__anona0f82b242102(auto* Map)
```

Лямбда AST · строки 5099–5103

```
5098 Захват лямбды — [this]
5100 Вызывает checkSlow(Map->Num() >= 0)
5102 Возвращает Map->AddUninitialized(MapLayout)
```

<a id="sym-1261107"></a>

## FScriptMapHelper::EmptyValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5110 · function

```
void FScriptMapHelper::EmptyValues(int32 Slack=0)
```

AST · строки 5110–5126

```
5112 Вызывает checkSlow(Slack >= 0)
5114 Объявляет — int32 OldNum = NumUnchecked();
5115 Если (OldNum)
5117   Вызывает DestructItems(0, OldNum)
5119 Если (OldNum || Slack)
5121   Возвращает WithScriptMap([this, Slack](auto* Map) { Map->Empty(Slack, MapLayout); })
```

<a id="sym-1261108"></a>

## FScriptMapHelper::EmptyValues::__anona0f82b242202

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5122 · function

```
FScriptMapHelper::EmptyValues::__anona0f82b242202(auto* Map)
```

Лямбда AST · строки 5122–5124

```
5121 Захват лямбды — [this, Slack]
5123 Вызывает Map->Empty(Slack, MapLayout)
```

<a id="sym-1261109"></a>

## FScriptMapHelper::AddDefaultValue_Invalid_NeedsRehash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5134 · function

```
int32 FScriptMapHelper::AddDefaultValue_Invalid_NeedsRehash()
```

AST · строки 5134–5145

```
5136 Возвращает WithScriptMap([this](auto* Map) { checkSlow(Map->Num() >= 0); int32 Result = Map->AddUninitialized(MapLayout); ConstructItem(Result); return Result; })
```

<a id="sym-1261110"></a>

## FScriptMapHelper::AddDefaultValue_Invalid_NeedsRehash::__anona0f82b242302

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5137 · function

```
FScriptMapHelper::AddDefaultValue_Invalid_NeedsRehash::__anona0f82b242302(auto* Map)
```

Лямбда AST · строки 5137–5144

```
5136 Захват лямбды — [this]
5138 Вызывает checkSlow(Map->Num() >= 0)
5140 Объявляет — int32 Result = Map->AddUninitialized(MapLayout);
5141 Вызывает ConstructItem(Result)
5143 Возвращает Result
```

<a id="sym-1261111"></a>

## FScriptMapHelper::GetKeyProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5152 · function

```
FProperty * FScriptMapHelper::GetKeyProperty() const
```

AST · строки 5152–5155

```
5154 Возвращает KeyProp
```

<a id="sym-1261112"></a>

## FScriptMapHelper::GetValueProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5162 · function

```
FProperty * FScriptMapHelper::GetValueProperty() const
```

AST · строки 5162–5165

```
5164 Возвращает ValueProp
```

<a id="sym-1261113"></a>

## FScriptMapHelper::RemoveAt

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5172 · function

```
void FScriptMapHelper::RemoveAt(int32 InternalIndex,int32 Count=1)
```

AST · строки 5172–5217

```
5174 Возвращает WithScriptMap([this, InternalIndex, Count](auto* Map) { check(Map->IsValidIndex(InternalIndex)); // Checking against max as sparse sets may want to remove a range including invalid items, so num is not a correct validation here check(InternalIndex + Count <= Map->Max()); #if UE_USE_COMPACT_SET_AS_DEFAULT auto GetHashKey = [this](const void* ElementKey) { return KeyProp->GetValueTypeHash(ElementKey); }; auto DestroyElement = [this](void* Element) { if (!(KeyProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))) { KeyProp->DestroyValue(Element); } void* ValuePtr = (uint8*)Element + MapLayout.ValueOffset; if (!(ValueProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))) { ValueProp->DestroyValue(ValuePtr); } }; // Last element will get swapped into current spot, so go in reverse so everything moves safely for (int32 Index = InternalIndex + Count - 1; Index >= InternalIndex; --Index) { Map->RemoveAt(Index, MapLayout, GetHashKey, DestroyElement); } #else DestructItems(InternalIndex, Count); for (int32 LocalCount = Count, LocalIndex = InternalIndex; LocalCount; ++LocalIndex) { if (Map->IsValidIndex(LocalIndex)) { Map->RemoveAt(LocalIndex, MapLayout); --LocalCount; } } #endif })
```

<a id="sym-1261114"></a>

## FScriptMapHelper::RemoveAt::__anona0f82b242402

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5175 · function

```
FScriptMapHelper::RemoveAt::__anona0f82b242402(auto* Map)
```

Лямбда AST · строки 5175–5216

```
5174 Захват лямбды — [this, InternalIndex, Count]
5176 Вызывает check(Map->IsValidIndex(InternalIndex))
5179 Вызывает check(InternalIndex + Count <= Map->Max())
5181 Ветка препроцессора — #if UE_USE_COMPACT_SET_AS_DEFAULT
5182   Объявляет — auto GetHashKey = [this](const void* ElementKey) { return KeyProp->GetValueTypeHash(ElementKey); };
5187   Объявляет — auto DestroyElement = [this](void* Element) { if (!(KeyProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))) { KeyProp->DestroyValue(Element); } void* ValuePtr = (uint8*)Element + MapLayout.ValueOffset; if (!(ValueProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))) { ValueProp->DestroyValue(ValuePtr); } };
5201   Цикл — for (int32 Index = InternalIndex + Count - 1; Index >= InternalIndex; --Index)
5203     Вызывает Map->RemoveAt(Index, MapLayout, GetHashKey, DestroyElement)
5205   Ветка препроцессора — #else
5206     Вызывает DestructItems(InternalIndex, Count)
5207     Цикл — for (int32 LocalCount = Count, LocalIndex = InternalIndex; LocalCount; ++LocalIndex)
5209       Если (Map->IsValidIndex(LocalIndex))
5211         Вызывает Map->RemoveAt(LocalIndex, MapLayout)
5212         Операция — --LocalCount
```

<a id="sym-1261115"></a>

## FScriptMapHelper::RemoveAt::__anona0f82b242402::__anona0f82b242502

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5183 · function

```
FScriptMapHelper::RemoveAt::__anona0f82b242402::__anona0f82b242502(const void* ElementKey)
```

Лямбда AST · строки 5183–5185

```
5182 Захват лямбды — [this]
5184 Возвращает KeyProp->GetValueTypeHash(ElementKey)
```

<a id="sym-1261116"></a>

## FScriptMapHelper::RemoveAt::__anona0f82b242402::__anona0f82b242602

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5188 · function

```
FScriptMapHelper::RemoveAt::__anona0f82b242402::__anona0f82b242602(void* Element)
```

Лямбда AST · строки 5188–5198

```
5187 Захват лямбды — [this]
5189 Если (!(KeyProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)))
5191   Вызывает KeyProp->DestroyValue(Element)
5193 Объявляет — void* ValuePtr = (uint8*)Element + MapLayout.ValueOffset;
5194 Если (!(ValueProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)))
5196   Вызывает ValueProp->DestroyValue(ValuePtr)
```

<a id="sym-1261117"></a>

## FScriptMapHelper::Rehash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5223 · prototype

```
void FScriptMapHelper::Rehash()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245855)

Комментарий исходника

```
Rehashes the keys in the map.
This function must be called to create a valid map.
```

<a id="sym-1261118"></a>

## FScriptMapHelper::FindInternalIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5230 · function

```
int32 FScriptMapHelper::FindInternalIndex(int32 LogicalIdx) const
```

AST · строки 5230–5260

```
5232 Возвращает WithScriptMap([this, LogicalIdx](auto* Map) -> int32 { int32 LocalLogicalIdx = LogicalIdx; if (LocalLogicalIdx < 0 || LocalLogicalIdx >= Map->Num()) { return INDEX_NONE; } // if map is compact, use random access if (Num() == GetMaxIndex()) { return IsValidIndex(LogicalIdx) ? LogicalIdx : INDEX_NONE; } int32 MaxIndex = Map->GetMaxIndex(); for (int32 Actual = 0; Actual < MaxIndex; ++Actual) { if (Map->IsValidIndex(Actual)) { if (LocalLogicalIdx == 0) { return Actual; } --LocalLogicalIdx; } } return INDEX_NONE; })
```

<a id="sym-1261119"></a>

## FScriptMapHelper::FindInternalIndex::__anona0f82b242702

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5233 · function

```
int32 FScriptMapHelper::FindInternalIndex::__anona0f82b242702(auto* Map)
```

Лямбда AST · строки 5233–5259

```
5232 Захват лямбды — [this, LogicalIdx]
5234 Объявляет — int32 LocalLogicalIdx = LogicalIdx;
5235 Если (LocalLogicalIdx < 0 || LocalLogicalIdx >= Map->Num())
5237   Возвращает INDEX_NONE
5241 Если (Num() == GetMaxIndex())
5243   Возвращает IsValidIndex(LogicalIdx) ? LogicalIdx : INDEX_NONE
5246 Объявляет — int32 MaxIndex = Map->GetMaxIndex();
5247 Цикл — for (int32 Actual = 0; Actual < MaxIndex; ++Actual)
5249   Если (Map->IsValidIndex(Actual))
5251     Если (LocalLogicalIdx == 0)
5253       Возвращает Actual
5255     Операция — --LocalLogicalIdx
5258 Возвращает INDEX_NONE
```

<a id="sym-1261120"></a>

## FScriptMapHelper::FindLogicalIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5267 · function

```
int32 FScriptMapHelper::FindLogicalIndex(int32 InternalIdx) const
```

AST · строки 5267–5293

```
5269 Возвращает WithScriptMap([this, InternalIdx](auto* Map) -> int32 { if( !IsValidIndex(InternalIdx) ) { return INDEX_NONE; } // if map is compact, use random access if (GetMaxIndex() == Num()) { return InternalIdx; } int32 LogicalIndex = InternalIdx; for (int i = 0; i < InternalIdx; ++i) { if (!IsValidIndex(i)) { LogicalIndex--; } } return LogicalIndex; })
```

<a id="sym-1261121"></a>

## FScriptMapHelper::FindLogicalIndex::__anona0f82b242802

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5270 · function

```
int32 FScriptMapHelper::FindLogicalIndex::__anona0f82b242802(auto* Map)
```

Лямбда AST · строки 5270–5292

```
5269 Захват лямбды — [this, InternalIdx]
5271 Если ( !IsValidIndex(InternalIdx) )
5273   Возвращает INDEX_NONE
5277 Если (GetMaxIndex() == Num())
5279   Возвращает InternalIdx
5282 Объявляет — int32 LogicalIndex = InternalIdx;
5283 Цикл — for (int i = 0; i < InternalIdx; ++i)
5285   Если (!IsValidIndex(i))
5287     Операция — LogicalIndex--
5291 Возвращает LogicalIndex
```

<a id="sym-1261122"></a>

## FScriptMapHelper::FindMapIndexWithKey

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5304 · function

```
int32 FScriptMapHelper::FindMapIndexWithKey(const void * PairWithKeyToFind,int32 IndexHint=0) const
```

AST · строки 5304–5347

```
5306 Возвращает WithScriptMap([this, PairWithKeyToFind, &IndexHint](auto* Map) -> int32 { int32 MapMax = Map->GetMaxIndex(); if (MapMax == 0) { return INDEX_NONE; } if (IndexHint >= MapMax) { IndexHint = 0; } check(IndexHint >= 0); FProperty* LocalKeyProp = this->KeyProp; // prevent aliasing in loop below int32 InternalIndex = IndexHint; for (;;) { if (Map->IsValidIndex(InternalIndex)) { const void* PairToSearch = Map->GetData(InternalIndex, MapLayout); if (LocalKeyProp->Identical(PairWithKeyToFind, PairToSearch)) { return InternalIndex; } } ++InternalIndex; if (InternalIndex == MapMax) { InternalIndex = 0; } if (InternalIndex == IndexHint) { return INDEX_NONE; } } })
```

<a id="sym-1261123"></a>

## FScriptMapHelper::FindMapIndexWithKey::__anona0f82b242902

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5307 · function

```
int32 FScriptMapHelper::FindMapIndexWithKey::__anona0f82b242902(auto* Map)
```

Лямбда AST · строки 5307–5346

```
5306 Захват лямбды — [this, PairWithKeyToFind, &IndexHint]
5308 Объявляет — int32 MapMax = Map->GetMaxIndex();
5309 Если (MapMax == 0)
5311   Возвращает INDEX_NONE
5314 Если (IndexHint >= MapMax)
5316   Записывает в IndexHint значение 0
5319 Вызывает check(IndexHint >= 0)
5321 Объявляет — FProperty* LocalKeyProp = this->KeyProp;
5323 Объявляет — int32 InternalIndex = IndexHint;
5324 Цикл — for (;;)
5326   Если (Map->IsValidIndex(InternalIndex))
5328     Объявляет — const void* PairToSearch = Map->GetData(InternalIndex, MapLayout);
5329     Если (LocalKeyProp->Identical(PairWithKeyToFind, PairToSearch))
5331       Возвращает InternalIndex
5335   Операция — ++InternalIndex
5336   Если (InternalIndex == MapMax)
5338     Записывает в InternalIndex значение 0
5341   Если (InternalIndex == IndexHint)
5343     Возвращает INDEX_NONE
```

<a id="sym-1261124"></a>

## FScriptMapHelper::FindMapPairPtrWithKey

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5357 · function

```
uint8 * FScriptMapHelper::FindMapPairPtrWithKey(const void * PairWithKeyToFind,int32 IndexHint=0)
```

AST · строки 5357–5362

```
5359 Объявляет — const int32 InternalIndex = FindMapIndexWithKey(PairWithKeyToFind, IndexHint);
5360 Объявляет — uint8* Result = (InternalIndex >= 0) ? GetPairPtrWithoutCheck(InternalIndex) : nullptr;
5361 Возвращает Result
```

<a id="sym-1261125"></a>

## FScriptMapHelper::FindMapPairIndexFromHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5365 · function

```
int32 FScriptMapHelper::FindMapPairIndexFromHash(const void * KeyPtr)
```

AST · строки 5365–5377

```
5367 Объявляет — const int32 InternalIndex = WithScriptMap([this, KeyPtr, LocalKeyPropForCapture = this->KeyProp](auto* Map) { return Map->FindPairIndex( KeyPtr, MapLayout, [LocalKeyPropForCapture](const void* ElementKey) { return LocalKeyPropForCapture->GetValueTypeHash(ElementKey); }, [LocalKeyPropForCapture](const void* A, const void* B) { return LocalKeyPropForCapture->Identical(A, B); } ); });
5376 Возвращает InternalIndex
```

<a id="sym-1261126"></a>

## FScriptMapHelper::FindMapPairIndexFromHash::__anona0f82b242a02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5368 · function

```
FScriptMapHelper::FindMapPairIndexFromHash::__anona0f82b242a02(auto* Map)
```

Лямбда AST · строки 5368–5375

```
5367 Захват лямбды — [this, KeyPtr, LocalKeyPropForCapture = this->KeyProp]
5369 Возвращает Map->FindPairIndex( KeyPtr, MapLayout, [LocalKeyPropForCapture](const void* ElementKey) { return LocalKeyPropForCapture->GetValueTypeHash(ElementKey); }, [LocalKeyPropForCapture](const void* A, const void* B) { return LocalKeyPropForCapture->Identical(A, B); } )
```

<a id="sym-1261127"></a>

## FScriptMapHelper::FindMapPairIndexFromHash::__anona0f82b242a02::__anona0f82b242b02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5372 · function

```
FScriptMapHelper::FindMapPairIndexFromHash::__anona0f82b242a02::__anona0f82b242b02(const void* ElementKey)
```

Лямбда AST · строки 5372–5372

```
5372 Захват лямбды — [LocalKeyPropForCapture]
5372 Возвращает LocalKeyPropForCapture->GetValueTypeHash(ElementKey)
```

<a id="sym-1261128"></a>

## FScriptMapHelper::FindMapPairIndexFromHash::__anona0f82b242a02::__anona0f82b242c02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5373 · function

```
FScriptMapHelper::FindMapPairIndexFromHash::__anona0f82b242a02::__anona0f82b242c02(const void* A, const void* B)
```

Лямбда AST · строки 5373–5373

```
5373 Захват лямбды — [LocalKeyPropForCapture]
5373 Возвращает LocalKeyPropForCapture->Identical(A, B)
```

<a id="sym-1261129"></a>

## FScriptMapHelper::FindMapPairPtrFromHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5380 · function

```
uint8 * FScriptMapHelper::FindMapPairPtrFromHash(const void * KeyPtr)
```

AST · строки 5380–5385

```
5382 Объявляет — const int32 InternalIndex = FindMapPairIndexFromHash(KeyPtr);
5383 Объявляет — uint8* Result = (InternalIndex >= 0) ? GetPairPtrWithoutCheck(InternalIndex) : nullptr;
5384 Возвращает Result
```

<a id="sym-1261130"></a>

## FScriptMapHelper::FindValueFromHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5388 · function

```
uint8 * FScriptMapHelper::FindValueFromHash(const void * KeyPtr)
```

AST · строки 5388–5399

```
5390 Возвращает WithScriptMap([this, KeyPtr, LocalKeyPropForCapture = this->KeyProp](auto* Map) { return Map->FindValue( KeyPtr, MapLayout, [LocalKeyPropForCapture](const void* ElementKey) { return LocalKeyPropForCapture->GetValueTypeHash(ElementKey); }, [LocalKeyPropForCapture](const void* A, const void* B) { return LocalKeyPropForCapture->Identical(A, B); } ); })
```

<a id="sym-1261131"></a>

## FScriptMapHelper::FindValueFromHash::__anona0f82b242d02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5391 · function

```
FScriptMapHelper::FindValueFromHash::__anona0f82b242d02(auto* Map)
```

Лямбда AST · строки 5391–5398

```
5390 Захват лямбды — [this, KeyPtr, LocalKeyPropForCapture = this->KeyProp]
5392 Возвращает Map->FindValue( KeyPtr, MapLayout, [LocalKeyPropForCapture](const void* ElementKey) { return LocalKeyPropForCapture->GetValueTypeHash(ElementKey); }, [LocalKeyPropForCapture](const void* A, const void* B) { return LocalKeyPropForCapture->Identical(A, B); } )
```

<a id="sym-1261132"></a>

## FScriptMapHelper::FindValueFromHash::__anona0f82b242d02::__anona0f82b242e02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5395 · function

```
FScriptMapHelper::FindValueFromHash::__anona0f82b242d02::__anona0f82b242e02(const void* ElementKey)
```

Лямбда AST · строки 5395–5395

```
5395 Захват лямбды — [LocalKeyPropForCapture]
5395 Возвращает LocalKeyPropForCapture->GetValueTypeHash(ElementKey)
```

<a id="sym-1261133"></a>

## FScriptMapHelper::FindValueFromHash::__anona0f82b242d02::__anona0f82b242f02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5396 · function

```
FScriptMapHelper::FindValueFromHash::__anona0f82b242d02::__anona0f82b242f02(const void* A, const void* B)
```

Лямбда AST · строки 5396–5396

```
5396 Захват лямбды — [LocalKeyPropForCapture]
5396 Возвращает LocalKeyPropForCapture->Identical(A, B)
```

<a id="sym-1261134"></a>

## FScriptMapHelper::AddPair

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5402 · function

```
void FScriptMapHelper::AddPair(const void * KeyPtr,const void * ValuePtr)
```

AST · строки 5402–5458

```
5404 Возвращает WithScriptMap([this, KeyPtr, ValuePtr, LocalKeyPropForCapture = this->KeyProp, LocalValuePropForCapture = this->ValueProp](auto* Map) { Map->Add( KeyPtr, ValuePtr, MapLayout, [LocalKeyPropForCapture](const void* ElementKey) { return LocalKeyPropForCapture->GetValueTypeHash(ElementKey); }, [LocalKeyPropForCapture](const void* A, const void* B) { return LocalKeyPropForCapture->Identical(A, B); }, [LocalKeyPropForCapture, KeyPtr](void* NewElementKey) { if (LocalKeyPropForCapture->PropertyFlags & CPF_ZeroConstructor) { FMemory::Memzero(NewElementKey, LocalKeyPropForCapture->GetSize()); } else { LocalKeyPropForCapture->InitializeValue(NewElementKey); } LocalKeyPropForCapture->CopySingleValueToScriptVM(NewElementKey, KeyPtr); }, [LocalValuePropForCapture, ValuePtr](void* NewElementValue) { if (LocalValuePropForCapture->PropertyFlags & CPF_ZeroConstructor) { FMemory::Memzero(NewElementValue, LocalValuePropForCapture->GetSize()); } else { LocalValuePropForCapture->InitializeValue(NewElementValue); } LocalValuePropForCapture->CopySingleValueToScriptVM(NewElementValue, ValuePtr); }, [LocalValuePropForCapture, ValuePtr](void* ExistingElementValue) { LocalValuePropForCapture->CopySingleValueToScriptVM(ExistingElementValue, ValuePtr); }, [LocalKeyPropForCapture](void* ElementKey) { if (!(LocalKeyPropForCapture->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))) { LocalKeyPropForCapture->DestroyValue(ElementKey); } }, [LocalValuePropForCapture](void* ElementValue) { if (!(LocalValuePropForCapture->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))) { LocalValuePropForCapture->DestroyValue(ElementValue); } } ); })
```

<a id="sym-1261135"></a>

## FScriptMapHelper::AddPair::__anona0f82b243002

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5405 · function

```
FScriptMapHelper::AddPair::__anona0f82b243002(auto* Map)
```

Лямбда AST · строки 5405–5457

```
5404 Захват лямбды — [this, KeyPtr, ValuePtr, LocalKeyPropForCapture = this->KeyProp, LocalValuePropForCapture = this->ValueProp]
5406 Вызывает Map->Add( KeyPtr, ValuePtr, MapLayout, [LocalKeyPropForCapture](const void* ElementKey) { return LocalKeyPropForCapture->GetValueTypeHash(ElementKey); }, [LocalKeyPropForCapture](const void* A, const void* B) { return LocalKeyPropForCapture->Identical(A, B); }, [LocalKeyPropForCapture, KeyPtr](void* NewElementKey) { if (LocalKeyPropForCapture->PropertyFlags & CPF_ZeroConstructor) { FMemory::Memzero(NewElementKey, LocalKeyPropForCapture->GetSize()); } else { LocalKeyPropForCapture->InitializeValue(NewElementKey); } LocalKeyPropForCapture->CopySingleValueToScriptVM(NewElementKey, KeyPtr); }, [LocalValuePropForCapture, ValuePtr](void* NewElementValue) { if (LocalValuePropForCapture->PropertyFlags & CPF_ZeroConstructor) { FMemory::Memzero(NewElementValue, LocalValuePropForCapture->GetSize()); } else { LocalValuePropForCapture->InitializeValue(NewElementValue); } LocalValuePropForCapture->CopySingleValueToScriptVM(NewElementValue, ValuePtr); }, [LocalValuePropForCapture, ValuePtr](void* ExistingElementValue) { LocalValuePropForCapture->CopySingleValueToScriptVM(ExistingElementValue, ValuePtr); }, [LocalKeyPropForCapture](void* ElementKey) { if (!(LocalKeyPropForCapture->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))) { LocalKeyPropForCapture->DestroyValue(ElementKey); } }, [LocalValuePropForCapture](void* ElementValue) { if (!(LocalValuePropForCapture->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))) { LocalValuePropForCapture->DestroyValue(ElementValue); } } )
```

<a id="sym-1261136"></a>

## FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243102

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5410 · function

```
FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243102(const void* ElementKey)
```

Лямбда AST · строки 5410–5410

```
5410 Захват лямбды — [LocalKeyPropForCapture]
5410 Возвращает LocalKeyPropForCapture->GetValueTypeHash(ElementKey)
```

<a id="sym-1261137"></a>

## FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243202

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5411 · function

```
FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243202(const void* A, const void* B)
```

Лямбда AST · строки 5411–5411

```
5411 Захват лямбды — [LocalKeyPropForCapture]
5411 Возвращает LocalKeyPropForCapture->Identical(A, B)
```

<a id="sym-1261138"></a>

## FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243302

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5413 · function

```
FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243302(void* NewElementKey)
```

Лямбда AST · строки 5413–5424

```
5412 Захват лямбды — [LocalKeyPropForCapture, KeyPtr]
5414 Если (LocalKeyPropForCapture->PropertyFlags & CPF_ZeroConstructor)
5416   Вызывает FMemory::Memzero(NewElementKey, LocalKeyPropForCapture->GetSize())
5418 Иначе
5420   Вызывает LocalKeyPropForCapture->InitializeValue(NewElementKey)
5423 Вызывает LocalKeyPropForCapture->CopySingleValueToScriptVM(NewElementKey, KeyPtr)
```

<a id="sym-1261139"></a>

## FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243402

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5426 · function

```
FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243402(void* NewElementValue)
```

Лямбда AST · строки 5426–5437

```
5425 Захват лямбды — [LocalValuePropForCapture, ValuePtr]
5427 Если (LocalValuePropForCapture->PropertyFlags & CPF_ZeroConstructor)
5429   Вызывает FMemory::Memzero(NewElementValue, LocalValuePropForCapture->GetSize())
5431 Иначе
5433   Вызывает LocalValuePropForCapture->InitializeValue(NewElementValue)
5436 Вызывает LocalValuePropForCapture->CopySingleValueToScriptVM(NewElementValue, ValuePtr)
```

<a id="sym-1261140"></a>

## FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243502

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5439 · function

```
FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243502(void* ExistingElementValue)
```

Лямбда AST · строки 5439–5441

```
5438 Захват лямбды — [LocalValuePropForCapture, ValuePtr]
5440 Вызывает LocalValuePropForCapture->CopySingleValueToScriptVM(ExistingElementValue, ValuePtr)
```

<a id="sym-1261141"></a>

## FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243602

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5443 · function

```
FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243602(void* ElementKey)
```

Лямбда AST · строки 5443–5448

```
5442 Захват лямбды — [LocalKeyPropForCapture]
5444 Если (!(LocalKeyPropForCapture->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)))
5446   Вызывает LocalKeyPropForCapture->DestroyValue(ElementKey)
```

<a id="sym-1261142"></a>

## FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243702

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5450 · function

```
FScriptMapHelper::AddPair::__anona0f82b243002::__anona0f82b243702(void* ElementValue)
```

Лямбда AST · строки 5450–5455

```
5449 Захват лямбды — [LocalValuePropForCapture]
5451 Если (!(LocalValuePropForCapture->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)))
5453   Вызывает LocalValuePropForCapture->DestroyValue(ElementValue)
```

<a id="sym-1261143"></a>

## FScriptMapHelper::FindOrAdd

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5468 · function

```
void * FScriptMapHelper::FindOrAdd(const void * KeyPtr)
```

AST · строки 5468–5501

```
5470 Возвращает WithScriptMap([this, KeyPtr, LocalKeyPropForCapture = this->KeyProp, LocalValuePropForCapture = this->ValueProp](auto* Map) { return Map->FindOrAdd( KeyPtr, MapLayout, [LocalKeyPropForCapture](const void* ElementKey) { return LocalKeyPropForCapture->GetValueTypeHash(ElementKey); }, [LocalKeyPropForCapture](const void* A, const void* B) { return LocalKeyPropForCapture->Identical(A, B); }, [LocalKeyPropForCapture, LocalValuePropForCapture, KeyPtr](void* NewElementKey, void* NewElementValue) { if (LocalKeyPropForCapture->PropertyFlags & CPF_ZeroConstructor) { FMemory::Memzero(NewElementKey, LocalKeyPropForCapture->GetSize()); } else { LocalKeyPropForCapture->InitializeValue(NewElementKey); } LocalKeyPropForCapture->CopySingleValue(NewElementKey, KeyPtr); if (LocalValuePropForCapture->PropertyFlags & CPF_ZeroConstructor) { FMemory::Memzero(NewElementValue, LocalValuePropForCapture->GetSize()); } else { LocalValuePropForCapture->InitializeValue(NewElementValue); } } ); })
```

<a id="sym-1261144"></a>

## FScriptMapHelper::FindOrAdd::__anona0f82b243802

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5471 · function

```
FScriptMapHelper::FindOrAdd::__anona0f82b243802(auto* Map)
```

Лямбда AST · строки 5471–5500

```
5470 Захват лямбды — [this, KeyPtr, LocalKeyPropForCapture = this->KeyProp, LocalValuePropForCapture = this->ValueProp]
5472 Возвращает Map->FindOrAdd( KeyPtr, MapLayout, [LocalKeyPropForCapture](const void* ElementKey) { return LocalKeyPropForCapture->GetValueTypeHash(ElementKey); }, [LocalKeyPropForCapture](const void* A, const void* B) { return LocalKeyPropForCapture->Identical(A, B); }, [LocalKeyPropForCapture, LocalValuePropForCapture, KeyPtr](void* NewElementKey, void* NewElementValue) { if (LocalKeyPropForCapture->PropertyFlags & CPF_ZeroConstructor) { FMemory::Memzero(NewElementKey, LocalKeyPropForCapture->GetSize()); } else { LocalKeyPropForCapture->InitializeValue(NewElementKey); } LocalKeyPropForCapture->CopySingleValue(NewElementKey, KeyPtr); if (LocalValuePropForCapture->PropertyFlags & CPF_ZeroConstructor) { FMemory::Memzero(NewElementValue, LocalValuePropForCapture->GetSize()); } else { LocalValuePropForCapture->InitializeValue(NewElementValue); } } )
```

<a id="sym-1261145"></a>

## FScriptMapHelper::FindOrAdd::__anona0f82b243802::__anona0f82b243902

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5475 · function

```
FScriptMapHelper::FindOrAdd::__anona0f82b243802::__anona0f82b243902(const void* ElementKey)
```

Лямбда AST · строки 5475–5475

```
5475 Захват лямбды — [LocalKeyPropForCapture]
5475 Возвращает LocalKeyPropForCapture->GetValueTypeHash(ElementKey)
```

<a id="sym-1261146"></a>

## FScriptMapHelper::FindOrAdd::__anona0f82b243802::__anona0f82b243a02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5476 · function

```
FScriptMapHelper::FindOrAdd::__anona0f82b243802::__anona0f82b243a02(const void* A, const void* B)
```

Лямбда AST · строки 5476–5476

```
5476 Захват лямбды — [LocalKeyPropForCapture]
5476 Возвращает LocalKeyPropForCapture->Identical(A, B)
```

<a id="sym-1261147"></a>

## FScriptMapHelper::FindOrAdd::__anona0f82b243802::__anona0f82b243b02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5478 · function

```
FScriptMapHelper::FindOrAdd::__anona0f82b243802::__anona0f82b243b02(void* NewElementKey, void* NewElementValue)
```

Лямбда AST · строки 5478–5498

```
5477 Захват лямбды — [LocalKeyPropForCapture, LocalValuePropForCapture, KeyPtr]
5479 Если (LocalKeyPropForCapture->PropertyFlags & CPF_ZeroConstructor)
5481   Вызывает FMemory::Memzero(NewElementKey, LocalKeyPropForCapture->GetSize())
5483 Иначе
5485   Вызывает LocalKeyPropForCapture->InitializeValue(NewElementKey)
5488 Вызывает LocalKeyPropForCapture->CopySingleValue(NewElementKey, KeyPtr)
5490 Если (LocalValuePropForCapture->PropertyFlags & CPF_ZeroConstructor)
5492   Вызывает FMemory::Memzero(NewElementValue, LocalValuePropForCapture->GetSize())
5494 Иначе
5496   Вызывает LocalValuePropForCapture->InitializeValue(NewElementValue)
```

<a id="sym-1261148"></a>

## FScriptMapHelper::RemovePair

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5505 · function

```
bool FScriptMapHelper::RemovePair(const void * KeyPtr)
```

AST · строки 5505–5525

```
5507 Возвращает WithScriptMap([this, KeyPtr, LocalKeyPropForCapture = this->KeyProp](auto* Map) { if (uint8* Entry = Map->FindValue( KeyPtr, MapLayout, [LocalKeyPropForCapture](const void* ElementKey) { return LocalKeyPropForCapture->GetValueTypeHash(ElementKey); }, [LocalKeyPropForCapture](const void* A, const void* B) { return LocalKeyPropForCapture->Identical(A, B); } )) { int32 Idx = (int32)((Entry - (uint8*)Map->GetData(0, MapLayout)) / MapLayout.SetLayout.Size); RemoveAt(Idx); return true; } else { return false; } })
```

<a id="sym-1261149"></a>

## FScriptMapHelper::RemovePair::__anona0f82b243c02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5508 · function

```
FScriptMapHelper::RemovePair::__anona0f82b243c02(auto* Map)
```

Лямбда AST · строки 5508–5524

```
5507 Захват лямбды — [this, KeyPtr, LocalKeyPropForCapture = this->KeyProp]
5509 Если (uint8* Entry = Map->FindValue( KeyPtr, MapLayout, [LocalKeyPropForCapture](const void* ElementKey) { return LocalKeyPropForCapture->GetValueTypeHash(ElementKey); }, [LocalKeyPropForCapture](const void* A, const void* B) { return LocalKeyPropForCapture->Identical(A, B); } ))
5516   Объявляет — int32 Idx = (int32)((Entry - (uint8*)Map->GetData(0, MapLayout)) / MapLayout.SetLayout.Size);
5517   Вызывает RemoveAt(Idx)
5518   Возвращает true
5520 Иначе
5522   Возвращает false
```

<a id="sym-1261150"></a>

## FScriptMapHelper::RemovePair::__anona0f82b243c02::__anona0f82b243d02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5512 · function

```
FScriptMapHelper::RemovePair::__anona0f82b243c02::__anona0f82b243d02(const void* ElementKey)
```

Лямбда AST · строки 5512–5512

```
5512 Захват лямбды — [LocalKeyPropForCapture]
5512 Возвращает LocalKeyPropForCapture->GetValueTypeHash(ElementKey)
```

<a id="sym-1261151"></a>

## FScriptMapHelper::RemovePair::__anona0f82b243c02::__anona0f82b243e02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5513 · function

```
FScriptMapHelper::RemovePair::__anona0f82b243c02::__anona0f82b243e02(const void* A, const void* B)
```

Лямбда AST · строки 5513–5513

```
5513 Захват лямбды — [LocalKeyPropForCapture]
5513 Возвращает LocalKeyPropForCapture->Identical(A, B)
```

<a id="sym-1261152"></a>

## FScriptMapHelper::CreateHelperFormInnerProperties

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5527 · function

```
FScriptMapHelper FScriptMapHelper::CreateHelperFormInnerProperties(FProperty * InKeyProperty,FProperty * InValProperty,const void * InMap,EMapPropertyFlags InMapFlags=EMapPropertyFlags::None)
```

AST · строки 5527–5537

```
5529 Возвращает FScriptMapHelper( Internal, InKeyProperty, InValProperty, InMap, FScriptMap::GetScriptLayout(InKeyProperty->GetSize(), InKeyProperty->GetMinAlignment(), InValProperty->GetSize(), InValProperty->GetMinAlignment()), InMapFlags )
```

<a id="sym-1261153"></a>

## FScriptMapHelper::FScriptMapHelper

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5540 · function

```
FScriptMapHelper::FScriptMapHelper(EInternal,FProperty * InKeyProp,FProperty * InValueProp,const void * InMap,const FScriptMapLayout & InMapLayout,EMapPropertyFlags InMapFlags)
```

AST · строки 5540–5559

```
5541 Инициализирует — : KeyProp (InKeyProp) , ValueProp(InValueProp) , MapLayout(InMapLayout) , MapFlags (InMapFlags)
5546 Вызывает check(InKeyProp && InValueProp)
5549 Если (!!(InMapFlags & EMapPropertyFlags::UsesMemoryImageAllocator))
5551   Записывает в FreezableMap значение (FFreezableScriptMap*)InMap
5553 Иначе
5555   Записывает в HeapMap значение (FScriptMap*)InMap
5558 Вызывает check(KeyProp && ValueProp)
```

<a id="sym-1261154"></a>

## FScriptMapHelper::ConstructItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5567 · function

```
void FScriptMapHelper::ConstructItem(int32 InternalIndex)
```

AST · строки 5567–5591

```
5569 Вызывает check(IsValidIndex(InternalIndex))
5571 Объявляет — bool bZeroKey = !!(KeyProp ->PropertyFlags & CPF_ZeroConstructor);
5572 Объявляет — bool bZeroValue = !!(ValueProp->PropertyFlags & CPF_ZeroConstructor);
5574 Объявляет — void* Dest = WithScriptMap([this, InternalIndex](auto* Map) { return Map->GetData(InternalIndex, MapLayout); });
5576 Если (bZeroKey || bZeroValue)
5579   Вызывает FMemory::Memzero(Dest, MapLayout.SetLayout.Size)
5582 Если (!bZeroKey)
5584   Вызывает KeyProp->InitializeValue_InContainer(Dest)
5587 Если (!bZeroValue)
5589   Вызывает ValueProp->InitializeValue_InContainer(Dest)
```

<a id="sym-1261155"></a>

## FScriptMapHelper::ConstructItem::__anona0f82b243f02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5574 · function

```
FScriptMapHelper::ConstructItem::__anona0f82b243f02(auto* Map)
```

Лямбда AST · строки 5574–5574

```
5574 Захват лямбды — [this, InternalIndex]
5574 Возвращает Map->GetData(InternalIndex, MapLayout)
```

<a id="sym-1261156"></a>

## FScriptMapHelper::DestructItems

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5596 · function

```
void FScriptMapHelper::DestructItems(int32 InternalIndex,int32 Count)
```

AST · строки 5596–5654

```
5598 Вызывает check(InternalIndex >= 0)
5599 Вызывает check(Count >= 0)
5601 Если (Count == 0)
5603   Завершает вызов без значения
5606 Объявляет — bool bDestroyKeys = !(KeyProp ->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor));
5607 Объявляет — bool bDestroyValues = !(ValueProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor));
5609 Если (bDestroyKeys || bDestroyValues)
5611   Объявляет — uint32 Stride = MapLayout.SetLayout.Size;
5612   Объявляет — uint8* PairPtr = WithScriptMap([this, InternalIndex](auto* Map) { return (uint8*)Map->GetData(InternalIndex, MapLayout); });
5613   Если (bDestroyKeys)
5615     Если (bDestroyValues)
5617       Цикл — for (; Count; ++InternalIndex)
5619         Если (IsValidIndex(InternalIndex))
5621           Вызывает KeyProp ->DestroyValue_InContainer(PairPtr)
5622           Вызывает ValueProp->DestroyValue_InContainer(PairPtr)
5623           Операция — --Count
5625         Обновляет PairPtr операцией += с Stride
5628     Иначе
5630       Цикл — for (; Count; ++InternalIndex)
5632         Если (IsValidIndex(InternalIndex))
5634           Вызывает KeyProp->DestroyValue_InContainer(PairPtr)
5635           Операция — --Count
5637         Обновляет PairPtr операцией += с Stride
5641   Иначе
5643     Цикл — for (; Count; ++InternalIndex)
5645       Если (IsValidIndex(InternalIndex))
5647         Вызывает ValueProp->DestroyValue_InContainer(PairPtr)
5648         Операция — --Count
5650       Обновляет PairPtr операцией += с Stride
```

<a id="sym-1261157"></a>

## FScriptMapHelper::DestructItems::__anona0f82b244002

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5612 · function

```
FScriptMapHelper::DestructItems::__anona0f82b244002(auto* Map)
```

Лямбда AST · строки 5612–5612

```
5612 Захват лямбды — [this, InternalIndex]
5612 Возвращает (uint8*)Map->GetData(InternalIndex, MapLayout)
```

<a id="sym-1261158"></a>

## FScriptMapHelper::GetPairPtrWithoutCheck

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5663 · function

```
UE_FORCEINLINE_HINT uint8 * FScriptMapHelper::GetPairPtrWithoutCheck(int32 InternalIndex)
```

AST · строки 5663–5666

```
5665 Возвращает WithScriptMap([this, InternalIndex](auto* Map) { return (uint8*)Map->GetData(InternalIndex, MapLayout); })
```

<a id="sym-1261159"></a>

## FScriptMapHelper::GetPairPtrWithoutCheck::__anona0f82b244102

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5665 · function

```
FScriptMapHelper::GetPairPtrWithoutCheck::__anona0f82b244102(auto* Map)
```

Лямбда AST · строки 5665–5665

```
5665 Захват лямбды — [this, InternalIndex]
5665 Возвращает (uint8*)Map->GetData(InternalIndex, MapLayout)
```

<a id="sym-1261160"></a>

## FScriptMapHelper::GetPairPtrWithoutCheck

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5675 · function

```
UE_FORCEINLINE_HINT const uint8 * FScriptMapHelper::GetPairPtrWithoutCheck(int32 InternalIndex) const
```

AST · строки 5675–5678

```
5677 Возвращает const_cast<FScriptMapHelper*>(this)->GetPairPtrWithoutCheck(InternalIndex)
```

<a id="sym-1261161"></a>

## FScriptMapHelper::GetKeyPtrWithoutCheck

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5687 · function

```
UE_FORCEINLINE_HINT uint8 * FScriptMapHelper::GetKeyPtrWithoutCheck(int32 InternalIndex)
```

AST · строки 5687–5690

```
5689 Возвращает WithScriptMap([this, InternalIndex](auto* Map) { return (uint8*)Map->GetData(InternalIndex, MapLayout); })
```

<a id="sym-1261162"></a>

## FScriptMapHelper::GetKeyPtrWithoutCheck::__anona0f82b244202

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5689 · function

```
FScriptMapHelper::GetKeyPtrWithoutCheck::__anona0f82b244202(auto* Map)
```

Лямбда AST · строки 5689–5689

```
5689 Захват лямбды — [this, InternalIndex]
5689 Возвращает (uint8*)Map->GetData(InternalIndex, MapLayout)
```

<a id="sym-1261163"></a>

## FScriptMapHelper::GetKeyPtrWithoutCheck

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5699 · function

```
UE_FORCEINLINE_HINT const uint8 * FScriptMapHelper::GetKeyPtrWithoutCheck(int32 InternalIndex) const
```

AST · строки 5699–5702

```
5701 Возвращает const_cast<FScriptMapHelper*>(this)->GetKeyPtrWithoutCheck(InternalIndex)
```

<a id="sym-1261164"></a>

## FScriptMapHelper::GetValuePtrWithoutCheck

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5711 · function

```
UE_FORCEINLINE_HINT uint8 * FScriptMapHelper::GetValuePtrWithoutCheck(int32 InternalIndex)
```

AST · строки 5711–5714

```
5713 Возвращает WithScriptMap([this, InternalIndex](auto* Map) { return (uint8*)Map->GetData(InternalIndex, MapLayout) + MapLayout.ValueOffset; })
```

<a id="sym-1261165"></a>

## FScriptMapHelper::GetValuePtrWithoutCheck::__anona0f82b244302

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5713 · function

```
FScriptMapHelper::GetValuePtrWithoutCheck::__anona0f82b244302(auto* Map)
```

Лямбда AST · строки 5713–5713

```
5713 Захват лямбды — [this, InternalIndex]
5713 Возвращает (uint8*)Map->GetData(InternalIndex, MapLayout) + MapLayout.ValueOffset
```

<a id="sym-1261166"></a>

## FScriptMapHelper::GetValuePtrWithoutCheck

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5723 · function

```
UE_FORCEINLINE_HINT const uint8 * FScriptMapHelper::GetValuePtrWithoutCheck(int32 InternalIndex) const
```

AST · строки 5723–5726

```
5725 Возвращает const_cast<FScriptMapHelper*>(this)->GetValuePtrWithoutCheck(InternalIndex)
```

<a id="sym-1261167"></a>

## FScriptMapHelper_InContainer::FScriptMapHelper_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5743 · function

```
UE_FORCEINLINE_HINT FScriptMapHelper_InContainer::FScriptMapHelper_InContainer(const FMapProperty * InProperty,const void * InArray,int32 FixedArrayIndex=0)
```

Границы Ctags · строки 5743–5746

```
5745 Пустое тело функции.
```

<a id="sym-1261168"></a>

## FScriptSetHelper::CreateIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5771 · function

```
FIterator FScriptSetHelper::CreateIterator() const
```

Возвращает результат FIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5771–5774

```
5773 Возвращает FIterator(*this)
```

<a id="sym-1261169"></a>

## FScriptSetHelper::CreateIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5776 · function

```
FIterator FScriptSetHelper::CreateIterator(const int32 InLogicalIndex) const
```

Возвращает результат FIterator с аргументами *this, InLogicalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5776–5779

```
5778 Возвращает FIterator(*this, InLogicalIndex)
```

<a id="sym-1261170"></a>

## FScriptSetHelper::FScriptSetHelper

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5787 · function

```
FScriptSetHelper::FScriptSetHelper(const FSetProperty * InProperty,const void * InSet)
```

AST · строки 5787–5790

```
5788 Инициализирует — : FScriptSetHelper(InProperty->ElementProp, InSet, InProperty->SetLayout)
5789 Пустое тело функции.
```

<a id="sym-1261171"></a>

## FScriptSetHelper::FScriptSetHelper

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5792 · function

```
FScriptSetHelper::FScriptSetHelper(FProperty * InElementProp,const void * InSet,const FScriptSetLayout & InLayout)
```

AST · строки 5792–5798

```
5793 Инициализирует — : ElementProp(InElementProp) , Set((FScriptSet*)InSet) //@todo, we are casting away the const here , SetLayout(InLayout)
5797 Вызывает check(ElementProp)
```

<a id="sym-1261172"></a>

## FScriptSetHelper::IsValidIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5807 · function

```
UE_FORCEINLINE_HINT bool FScriptSetHelper::IsValidIndex(int32 InternalIndex) const
```

Возвращает результат Set->IsValidIndex с аргументами InternalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5807–5810

```
5809 Возвращает Set->IsValidIndex(InternalIndex)
```

<a id="sym-1261173"></a>

## FScriptSetHelper::Num

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5817 · function

```
int32 FScriptSetHelper::Num() const
```

AST · строки 5817–5822

```
5819 Объявляет — const int32 Result = Set->Num();
5820 Вызывает checkSlow(Result >= 0)
5821 Возвращает Result
```

<a id="sym-1261174"></a>

## FScriptSetHelper::NumUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5829 · function

```
int32 FScriptSetHelper::NumUnchecked() const
```

AST · строки 5829–5833

```
5831 Объявляет — const int32 Result = Set->NumUnchecked();
5832 Возвращает Result
```

<a id="sym-1261175"></a>

## FScriptSetHelper::GetMaxIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5840 · function

```
int32 FScriptSetHelper::GetMaxIndex() const
```

AST · строки 5840–5845

```
5842 Объявляет — const int32 Result = Set->GetMaxIndex();
5843 Вызывает checkSlow(Result >= Num())
5844 Возвращает Result
```

<a id="sym-1261176"></a>

## FScriptSetHelper::Num

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5854 · function

```
int32 FScriptSetHelper::Num(const void * Target)
```

AST · строки 5854–5859

```
5856 Объявляет — const int32 Result = ((const FScriptSet*)Target)->Num();
5857 Вызывает checkSlow(Result >= 0)
5858 Возвращает Result
```

<a id="sym-1261177"></a>

## FScriptSetHelper::GetElementPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5868 · function

```
uint8 * FScriptSetHelper::GetElementPtr(int32 InternalIndex)
```

AST · строки 5868–5878

```
5870 Если (Num() == 0)
5872   Вызывает checkf(InternalIndex == 0, TEXT("Legacy implementation was only allowing requesting InternalIndex 0 on an empty container."))
5873   Возвращает nullptr
5876 Вызывает checkf(IsValidIndex(InternalIndex), TEXT("Invalid internal index. Use IsValidIndex before calling this method."))
5877 Возвращает (uint8*)Set->GetData(InternalIndex, SetLayout)
```

<a id="sym-1261178"></a>

## FScriptSetHelper::GetElementPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5887 · function

```
UE_FORCEINLINE_HINT const uint8 * FScriptSetHelper::GetElementPtr(int32 InternalIndex) const
```

AST · строки 5887–5890

```
5889 Возвращает const_cast<FScriptSetHelper*>(this)->GetElementPtr(InternalIndex)
```

<a id="sym-1261179"></a>

## FScriptSetHelper::GetElementPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5899 · function

```
uint8 * FScriptSetHelper::GetElementPtr(const FIterator Iterator)
```

AST · строки 5899–5903

```
5901 Вызывает checkf(Iterator, TEXT("Invalid Iterator. Test Iterator before calling this method."))
5902 Возвращает (uint8*)Set->GetData(Iterator.GetInternalIndex(), SetLayout)
```

<a id="sym-1261180"></a>

## FScriptSetHelper::GetElementPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5912 · function

```
UE_FORCEINLINE_HINT const uint8 * FScriptSetHelper::GetElementPtr(const FIterator Iterator) const
```

AST · строки 5912–5915

```
5914 Возвращает const_cast<FScriptSetHelper*>(this)->GetElementPtr(Iterator)
```

<a id="sym-1261181"></a>

## FScriptSetHelper::FindNthElementPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5923 · function

```
uint8 * FScriptSetHelper::FindNthElementPtr(int32 N)
```

AST · строки 5923–5927

```
5925 Объявляет — const int32 InternalIndex = FindInternalIndex(N);
5926 Возвращает (InternalIndex != INDEX_NONE) ? GetElementPtrWithoutCheck(InternalIndex) : nullptr
```

<a id="sym-1261182"></a>

## FScriptSetHelper::FindNthElementPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5935 · function

```
const uint8 * FScriptSetHelper::FindNthElementPtr(int32 N) const
```

AST · строки 5935–5939

```
5937 Объявляет — const int32 InternalIndex = FindInternalIndex(N);
5938 Возвращает (InternalIndex != INDEX_NONE) ? GetElementPtrWithoutCheck(InternalIndex) : nullptr
```

<a id="sym-1261183"></a>

## FScriptSetHelper::MoveAssign

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5947 · function

```
void FScriptSetHelper::MoveAssign(void * InOtherSet)
```

AST · строки 5947–5952

```
5949 Объявляет — FScriptSet* OtherSet = (FScriptSet*)InOtherSet;
5950 Вызывает checkSlow(OtherSet)
5951 Вызывает Set->MoveAssign(*OtherSet, SetLayout)
```

<a id="sym-1261184"></a>

## FScriptSetHelper::AddUninitializedValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5959 · function

```
int32 FScriptSetHelper::AddUninitializedValue()
```

AST · строки 5959–5964

```
5961 Вызывает checkSlow(Num() >= 0)
5963 Возвращает Set->AddUninitialized(SetLayout)
```

<a id="sym-1261185"></a>

## FScriptSetHelper::EmptyElements

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5970 · function

```
void FScriptSetHelper::EmptyElements(int32 Slack=0)
```

AST · строки 5970–5983

```
5972 Вызывает checkSlow(Slack >= 0)
5974 Объявляет — int32 OldNum = NumUnchecked();
5975 Если (OldNum)
5977   Вызывает DestructItems(0, OldNum)
5979 Если (OldNum || Slack)
5981   Вызывает Set->Empty(Slack, SetLayout)
```

<a id="sym-1261186"></a>

## FScriptSetHelper::AddDefaultValue_Invalid_NeedsRehash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 5991 · function

```
int32 FScriptSetHelper::AddDefaultValue_Invalid_NeedsRehash()
```

AST · строки 5991–5999

```
5993 Вызывает checkSlow(Num() >= 0)
5995 Объявляет — int32 Result = AddUninitializedValue();
5996 Вызывает ConstructItem(Result)
5998 Возвращает Result
```

<a id="sym-1261187"></a>

## FScriptSetHelper::GetElementProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6004 · function

```
FProperty * FScriptSetHelper::GetElementProperty() const
```

AST · строки 6004–6007

```
6006 Возвращает ElementProp
```

<a id="sym-1261188"></a>

## FScriptSetHelper::RemoveAt

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6014 · function

```
void FScriptSetHelper::RemoveAt(int32 InternalIndex,int32 Count=1)
```

AST · строки 6014–6051

```
6016 Вызывает check(IsValidIndex(InternalIndex))
6019 Вызывает check(InternalIndex + Count <= Set->Max())
6021 Ветка препроцессора — #if UE_USE_COMPACT_SET_AS_DEFAULT
6022   Объявляет — auto GetHashKey = [this](const void* ElementKey) { return ElementProp->GetValueTypeHash(ElementKey); };
6027   Объявляет — auto DestroyElement = [this](void* Element) { if (!(ElementProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))) { ElementProp->DestroyValue(Element); } };
6036   Цикл — for (int32 Index = InternalIndex + Count - 1; Index >= InternalIndex; --Index)
6038     Вызывает Set->RemoveAt(Index, SetLayout, GetHashKey, DestroyElement)
6040   Ветка препроцессора — #else
6041     Вызывает DestructItems(InternalIndex, Count)
6042     Цикл — for (; Count; ++InternalIndex)
6044       Если (IsValidIndex(InternalIndex))
6046         Вызывает Set->RemoveAt(InternalIndex, SetLayout)
6047         Операция — --Count
```

<a id="sym-1261189"></a>

## FScriptSetHelper::RemoveAt::__anona0f82b244502

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6023 · function

```
FScriptSetHelper::RemoveAt::__anona0f82b244502(const void* ElementKey)
```

Лямбда AST · строки 6023–6025

```
6022 Захват лямбды — [this]
6024 Возвращает ElementProp->GetValueTypeHash(ElementKey)
```

<a id="sym-1261190"></a>

## FScriptSetHelper::RemoveAt::__anona0f82b244602

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6028 · function

```
FScriptSetHelper::RemoveAt::__anona0f82b244602(void* Element)
```

Лямбда AST · строки 6028–6033

```
6027 Захват лямбды — [this]
6029 Если (!(ElementProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)))
6031   Вызывает ElementProp->DestroyValue(Element)
```

<a id="sym-1261191"></a>

## FScriptSetHelper::Rehash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6057 · prototype

```
void FScriptSetHelper::Rehash()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246101)

Комментарий исходника

```
Rehashes the keys in the set.
This function must be called to create a valid set.
```

<a id="sym-1261192"></a>

## FScriptSetHelper::FindInternalIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6064 · function

```
int32 FScriptSetHelper::FindInternalIndex(int32 LogicalIdx) const
```

AST · строки 6064–6090

```
6066 Если (LogicalIdx < 0 || LogicalIdx >= Num())
6068   Возвращает INDEX_NONE
6072 Если (Num() == GetMaxIndex())
6074   Возвращает IsValidIndex(LogicalIdx) ? LogicalIdx : INDEX_NONE
6077 Объявляет — int32 MaxIndex = GetMaxIndex();
6078 Цикл — for (int32 Actual = 0; Actual < MaxIndex; ++Actual)
6080   Если (IsValidIndex(Actual))
6082     Если (LogicalIdx == 0)
6084       Возвращает Actual
6086     Операция — --LogicalIdx
6089 Возвращает INDEX_NONE
```

<a id="sym-1261193"></a>

## FScriptSetHelper::FindLogicalIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6097 · function

```
int32 FScriptSetHelper::FindLogicalIndex(int32 InternalIdx) const
```

AST · строки 6097–6120

```
6099 Если (!IsValidIndex(InternalIdx))
6101   Возвращает INDEX_NONE
6105 Если (GetMaxIndex() == Num())
6107   Возвращает InternalIdx
6110 Объявляет — int32 LogicalIndex = InternalIdx;
6111 Цикл — for (int i = 0; i < InternalIdx; ++i)
6113   Если (!IsValidIndex(i))
6115     Операция — LogicalIndex--
6119 Возвращает LogicalIndex
```

<a id="sym-1261194"></a>

## FScriptSetHelper::FindElementIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6130 · function

```
int32 FScriptSetHelper::FindElementIndex(const void * ElementToFind,int32 IndexHint=0) const
```

AST · строки 6130–6170

```
6132 Объявляет — const int32 SetMax = GetMaxIndex();
6133 Если (SetMax == 0)
6135   Возвращает INDEX_NONE
6138 Если (IndexHint >= SetMax)
6140   Записывает в IndexHint значение 0
6143 Вызывает check(IndexHint >= 0)
6145 Объявляет — FProperty* LocalKeyProp = this->ElementProp;
6147 Объявляет — int32 InternalIndex = IndexHint;
6148 Цикл — for (;;)
6150   Если (IsValidIndex(InternalIndex))
6152     Объявляет — const void* ElementToCheck = GetElementPtrWithoutCheck(InternalIndex);
6153     Если (LocalKeyProp->Identical(ElementToFind, ElementToCheck))
6155       Возвращает InternalIndex
6159   Операция — ++InternalIndex
6160   Если (InternalIndex == SetMax)
6162     Записывает в InternalIndex значение 0
6165   Если (InternalIndex == IndexHint)
6167     Возвращает INDEX_NONE
```

<a id="sym-1261195"></a>

## FScriptSetHelper::FindElementPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6180 · function

```
uint8 * FScriptSetHelper::FindElementPtr(const void * ElementToFind,int32 IndexHint=0)
```

AST · строки 6180–6185

```
6182 Объявляет — const int32 InternalIndex = FindElementIndex(ElementToFind, IndexHint);
6183 Объявляет — uint8* Result = (InternalIndex >= 0 ? GetElementPtrWithoutCheck(InternalIndex) : nullptr);
6184 Возвращает Result
```

<a id="sym-1261196"></a>

## FScriptSetHelper::FindElementIndexFromHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6188 · function

```
int32 FScriptSetHelper::FindElementIndexFromHash(const void * ElementToFind) const
```

AST · строки 6188–6197

```
6190 Объявляет — FProperty* LocalElementPropForCapture = ElementProp;
6191 Возвращает Set->FindIndex( ElementToFind, SetLayout, [LocalElementPropForCapture](const void* Element) { return LocalElementPropForCapture->GetValueTypeHash(Element); }, [LocalElementPropForCapture](const void* A, const void* B) { return LocalElementPropForCapture->Identical(A, B); } )
```

<a id="sym-1261197"></a>

## FScriptSetHelper::FindElementIndexFromHash::__anona0f82b244702

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6194 · function

```
FScriptSetHelper::FindElementIndexFromHash::__anona0f82b244702(const void* Element)
```

Лямбда AST · строки 6194–6194

```
6194 Захват лямбды — [LocalElementPropForCapture]
6194 Возвращает LocalElementPropForCapture->GetValueTypeHash(Element)
```

<a id="sym-1261198"></a>

## FScriptSetHelper::FindElementIndexFromHash::__anona0f82b244802

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6195 · function

```
FScriptSetHelper::FindElementIndexFromHash::__anona0f82b244802(const void* A, const void* B)
```

Лямбда AST · строки 6195–6195

```
6195 Захват лямбды — [LocalElementPropForCapture]
6195 Возвращает LocalElementPropForCapture->Identical(A, B)
```

<a id="sym-1261199"></a>

## FScriptSetHelper::FindElementPtrFromHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6200 · function

```
uint8 * FScriptSetHelper::FindElementPtrFromHash(const void * ElementToFind)
```

AST · строки 6200–6205

```
6202 Объявляет — const int32 InternalIndex = FindElementIndexFromHash(ElementToFind);
6203 Объявляет — uint8* Result = (InternalIndex >= 0 ? GetElementPtrWithoutCheck(InternalIndex) : nullptr);
6204 Возвращает Result
```

<a id="sym-1261200"></a>

## FScriptSetHelper::AddElement

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6208 · function

```
void FScriptSetHelper::AddElement(const void * ElementToAdd)
```

AST · строки 6208–6238

```
6210 Объявляет — FProperty* LocalElementPropForCapture = ElementProp;
6211 Объявляет — FScriptSetLayout& LocalSetLayoutForCapture = SetLayout;
6212 Вызывает Set->Add( ElementToAdd, SetLayout, [LocalElementPropForCapture](const void* Element) { return LocalElementPropForCapture->GetValueTypeHash(Element); }, [LocalElementPropForCapture](const void* A, const void* B) { return LocalElementPropForCapture->Identical(A, B); }, [LocalElementPropForCapture, ElementToAdd, LocalSetLayoutForCapture](void* NewElement) { if (LocalElementPropForCapture->PropertyFlags & CPF_ZeroConstructor) { FMemory::Memzero(NewElement, LocalElementPropForCapture->GetSize()); } else { LocalElementPropForCapture->InitializeValue(NewElement); } LocalElementPropForCapture->CopySingleValueToScriptVM(NewElement, ElementToAdd); }, [LocalElementPropForCapture](void* Element) { if (!(LocalElementPropForCapture->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))) { LocalElementPropForCapture->DestroyValue(Element); } } )
```

<a id="sym-1261201"></a>

## FScriptSetHelper::AddElement::__anona0f82b244902

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6215 · function

```
FScriptSetHelper::AddElement::__anona0f82b244902(const void* Element)
```

Лямбда AST · строки 6215–6215

```
6215 Захват лямбды — [LocalElementPropForCapture]
6215 Возвращает LocalElementPropForCapture->GetValueTypeHash(Element)
```

<a id="sym-1261202"></a>

## FScriptSetHelper::AddElement::__anona0f82b244a02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6216 · function

```
FScriptSetHelper::AddElement::__anona0f82b244a02(const void* A, const void* B)
```

Лямбда AST · строки 6216–6216

```
6216 Захват лямбды — [LocalElementPropForCapture]
6216 Возвращает LocalElementPropForCapture->Identical(A, B)
```

<a id="sym-1261203"></a>

## FScriptSetHelper::AddElement::__anona0f82b244b02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6218 · function

```
FScriptSetHelper::AddElement::__anona0f82b244b02(void* NewElement)
```

Лямбда AST · строки 6218–6229

```
6217 Захват лямбды — [LocalElementPropForCapture, ElementToAdd, LocalSetLayoutForCapture]
6219 Если (LocalElementPropForCapture->PropertyFlags & CPF_ZeroConstructor)
6221   Вызывает FMemory::Memzero(NewElement, LocalElementPropForCapture->GetSize())
6223 Иначе
6225   Вызывает LocalElementPropForCapture->InitializeValue(NewElement)
6228 Вызывает LocalElementPropForCapture->CopySingleValueToScriptVM(NewElement, ElementToAdd)
```

<a id="sym-1261204"></a>

## FScriptSetHelper::AddElement::__anona0f82b244c02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6231 · function

```
FScriptSetHelper::AddElement::__anona0f82b244c02(void* Element)
```

Лямбда AST · строки 6231–6236

```
6230 Захват лямбды — [LocalElementPropForCapture]
6232 Если (!(LocalElementPropForCapture->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)))
6234   Вызывает LocalElementPropForCapture->DestroyValue(Element)
```

<a id="sym-1261205"></a>

## FScriptSetHelper::RemoveElement

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6241 · function

```
bool FScriptSetHelper::RemoveElement(const void * ElementToRemove)
```

AST · строки 6241–6259

```
6243 Объявляет — FProperty* LocalElementPropForCapture = ElementProp;
6244 Объявляет — int32 FoundIndex = Set->FindIndex( ElementToRemove, SetLayout, [LocalElementPropForCapture](const void* Element) { return LocalElementPropForCapture->GetValueTypeHash(Element); }, [LocalElementPropForCapture](const void* A, const void* B) { return LocalElementPropForCapture->Identical(A, B); } );
6250 Если (FoundIndex != INDEX_NONE)
6252   Вызывает RemoveAt(FoundIndex)
6253   Возвращает true
6255 Иначе
6257   Возвращает false
```

<a id="sym-1261206"></a>

## FScriptSetHelper::RemoveElement::__anona0f82b244d02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6247 · function

```
FScriptSetHelper::RemoveElement::__anona0f82b244d02(const void* Element)
```

Лямбда AST · строки 6247–6247

```
6247 Захват лямбды — [LocalElementPropForCapture]
6247 Возвращает LocalElementPropForCapture->GetValueTypeHash(Element)
```

<a id="sym-1261207"></a>

## FScriptSetHelper::RemoveElement::__anona0f82b244e02

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6248 · function

```
FScriptSetHelper::RemoveElement::__anona0f82b244e02(const void* A, const void* B)
```

Лямбда AST · строки 6248–6248

```
6248 Захват лямбды — [LocalElementPropForCapture]
6248 Возвращает LocalElementPropForCapture->Identical(A, B)
```

<a id="sym-1261208"></a>

## FScriptSetHelper::CreateHelperFormElementProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6261 · function

```
FScriptSetHelper FScriptSetHelper::CreateHelperFormElementProperty(FProperty * InElementProperty,const void * InSet)
```

AST · строки 6261–6274

```
6263 Вызывает check(InElementProperty)
6265 Объявляет — FScriptSetHelper ScriptSetHelper;
6266 Записывает в ScriptSetHelper.ElementProp значение InElementProperty
6267 Записывает в ScriptSetHelper.Set значение (FScriptSet*)InSet
6269 Объявляет — const int32 ElementPropSize = InElementProperty->GetSize();
6270 Объявляет — const int32 ElementPropAlignment = InElementProperty->GetMinAlignment();
6271 Записывает в ScriptSetHelper.SetLayout значение FScriptSet::GetScriptLayout(ElementPropSize, ElementPropAlignment)
6273 Возвращает ScriptSetHelper
```

<a id="sym-1261209"></a>

## FScriptSetHelper::FScriptSetHelper

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6277 · function

```
FScriptSetHelper::FScriptSetHelper()
```

AST · строки 6277–6281

```
6278 Инициализирует — : ElementProp(nullptr) , Set(nullptr) , SetLayout(FScriptSet::GetScriptLayout(0, 1))
6281 Пустое тело функции.
```

<a id="sym-1261210"></a>

## FScriptSetHelper::ConstructItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6289 · function

```
void FScriptSetHelper::ConstructItem(int32 InternalIndex)
```

AST · строки 6289–6306

```
6291 Вызывает check(IsValidIndex(InternalIndex))
6293 Объявляет — bool bZeroElement = !!(ElementProp->PropertyFlags & CPF_ZeroConstructor);
6294 Объявляет — uint8* Dest = GetElementPtrWithoutCheck(InternalIndex);
6296 Если (bZeroElement)
6299   Вызывает FMemory::Memzero(Dest, SetLayout.Size)
6302 Если (!bZeroElement)
6304   Вызывает ElementProp->InitializeValue_InContainer(Dest)
```

<a id="sym-1261211"></a>

## FScriptSetHelper::DestructItems

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6311 · function

```
void FScriptSetHelper::DestructItems(int32 InternalIndex,int32 Count)
```

AST · строки 6311–6338

```
6313 Вызывает check(InternalIndex >= 0)
6314 Вызывает check(Count >= 0)
6316 Если (Count == 0)
6318   Завершает вызов без значения
6321 Объявляет — bool bDestroyElements = !(ElementProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor));
6323 Если (bDestroyElements)
6325   Объявляет — uint32 Stride = SetLayout.Size;
6326   Объявляет — uint8* ElementPtr = GetElementPtrWithoutCheck(InternalIndex);
6328   Цикл — for (; Count; ++InternalIndex)
6330     Если (IsValidIndex(InternalIndex))
6332       Вызывает ElementProp->DestroyValue_InContainer(ElementPtr)
6333       Операция — --Count
6335     Обновляет ElementPtr операцией += с Stride
```

<a id="sym-1261212"></a>

## FScriptSetHelper::GetElementPtrWithoutCheck

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6347 · function

```
UE_FORCEINLINE_HINT uint8 * FScriptSetHelper::GetElementPtrWithoutCheck(int32 InternalIndex)
```

AST · строки 6347–6350

```
6349 Возвращает (uint8*)Set->GetData(InternalIndex, SetLayout)
```

<a id="sym-1261213"></a>

## FScriptSetHelper::GetElementPtrWithoutCheck

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6359 · function

```
UE_FORCEINLINE_HINT const uint8 * FScriptSetHelper::GetElementPtrWithoutCheck(int32 InternalIndex) const
```

AST · строки 6359–6362

```
6361 Возвращает const_cast<FScriptSetHelper*>(this)->GetElementPtrWithoutCheck(InternalIndex)
```

<a id="sym-1261214"></a>

## FScriptSetHelper_InContainer::FScriptSetHelper_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6373 · function

```
UE_FORCEINLINE_HINT FScriptSetHelper_InContainer::FScriptSetHelper_InContainer(const FSetProperty * InProperty,const void * InArray,int32 FixedArrayIndex=0)
```

Границы Ctags · строки 6373–6376

```
6375 Пустое тело функции.
```

<a id="sym-1261215"></a>

## FStructProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6389 · prototype

```
FStructProperty::DECLARE_FIELD_API(FStructProperty,FProperty,CASTCLASS_FStructProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1261216"></a>

## FStructProperty::FStructProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6394 · prototype

```
UE_API FStructProperty::FStructProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261217"></a>

## FStructProperty::FStructProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6396 · function

```
FStructProperty::FStructProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 6396–6396

```
6396 Инициализирует — : FStructProperty(InOwner, InName)
6396 Пустое тело функции.
```

<a id="sym-1261218"></a>

## FStructProperty::FStructProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6403 · prototype

```
UE_API FStructProperty::FStructProperty(FFieldVariant InOwner,const UECodeGen_Private::FStructPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246169)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1261219"></a>

## FStructProperty::FStructProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6406 · function

```
FStructProperty::FStructProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,int32 StructSize,UE::CodeGen::ConstInit::TObjectRefParam<UScriptStruct> InScriptStruct)
```

AST · строки 6406–6414

```
6411 Инициализирует — : Super(InBaseParams.SetElementSize(StructSize)) , Struct(InScriptStruct)
6413 Пустое тело функции.
```

<a id="sym-1261220"></a>

## FStructProperty::FStructProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6418 · prototype

```
UE_API FStructProperty::FStructProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246170)

<a id="sym-1261221"></a>

## FStructProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6422 · prototype

```
UE_API void FStructProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246182)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261222"></a>

## FStructProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6423 · prototype

```
UE_API void FStructProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246183)

<a id="sym-1261223"></a>

## FStructProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6424 · prototype

```
UE_API void FStructProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246181)

<a id="sym-1261224"></a>

## FStructProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6426 · prototype

```
UE_API void FStructProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242603)

<a id="sym-1261225"></a>

## FStructProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6431 · prototype

```
UE_API void FStructProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246172)

Комментарий исходника

```
Field interface
```

<a id="sym-1261226"></a>

## FStructProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6434 · prototype

```
UE_API FString FStructProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246185)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1261227"></a>

## FStructProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6435 · prototype

```
UE_API FString FStructProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246184)

<a id="sym-1261228"></a>

## FStructProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6436 · prototype

```
UE_API void FStructProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246173)

<a id="sym-1261229"></a>

## FStructProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6437 · prototype

```
UE_API bool FStructProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246174)

<a id="sym-1261230"></a>

## FStructProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6438 · prototype

```
UE_API void FStructProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246178)

<a id="sym-1261231"></a>

## FStructProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6439 · prototype

```
UE_API bool FStructProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246179)

<a id="sym-1261232"></a>

## FStructProperty::SupportsNetSharedSerialization

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6440 · prototype

```
UE_API bool FStructProperty::SupportsNetSharedSerialization() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246180)

<a id="sym-1261233"></a>

## FStructProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6442 · prototype

```
UE_API void FStructProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246186)

<a id="sym-1261234"></a>

## FStructProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6443 · prototype

```
UE_API const TCHAR * FStructProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246187)

<a id="sym-1261235"></a>

## FStructProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6444 · prototype

```
UE_API bool FStructProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246193)

<a id="sym-1261236"></a>

## FStructProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6445 · prototype

```
UE_API void FStructProperty::FinishDestroyInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246194)

<a id="sym-1261237"></a>

## FStructProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6447 · prototype

```
UE_API void FStructProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246189)

<a id="sym-1261238"></a>

## FStructProperty::ClearValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6448 · prototype

```
UE_API void FStructProperty::ClearValueInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246191)

<a id="sym-1261239"></a>

## FStructProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6449 · prototype

```
UE_API void FStructProperty::DestroyValueInternal(void * Dest) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246192)

<a id="sym-1261240"></a>

## FStructProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6450 · prototype

```
UE_API void FStructProperty::InitializeValueInternal(void * Dest) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246190)

<a id="sym-1261241"></a>

## FStructProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6451 · prototype

```
UE_API void FStructProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,struct FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246199)

<a id="sym-1261242"></a>

## FStructProperty::GetMinAlignment

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6452 · prototype

```
UE_API int32 FStructProperty::GetMinAlignment() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246171)

<a id="sym-1261243"></a>

## FStructProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6453 · prototype

```
UE_API bool FStructProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243631)

<a id="sym-1261244"></a>

## FStructProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6454 · prototype

```
UE_API void FStructProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243645)

<a id="sym-1261245"></a>

## FStructProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6455 · prototype

```
UE_API bool FStructProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246200)

<a id="sym-1261246"></a>

## FStructProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6456 · prototype

```
UE_API EConvertFromTypeResult FStructProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246201)

<a id="sym-1261247"></a>

## FStructProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6458 · prototype

```
UE_API void FStructProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246202)

<a id="sym-1261248"></a>

## FStructProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6460 · prototype

```
UE_API bool FStructProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246175)

<a id="sym-1261249"></a>

## FStructProperty::LoadTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6461 · prototype

```
UE_API bool FStructProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag=nullptr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246203)

<a id="sym-1261250"></a>

## FStructProperty::SaveTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6462 · prototype

```
UE_API void FStructProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246204)

<a id="sym-1261251"></a>

## FStructProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6463 · prototype

```
UE_API bool FStructProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246205)

<a id="sym-1261252"></a>

## FStructProperty::Visit

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6464 · prototype

```
UE_API EPropertyVisitorControlFlow FStructProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246206)

<a id="sym-1261253"></a>

## FStructProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6465 · prototype

```
UE_API void * FStructProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246207)

<a id="sym-1261254"></a>

## FStructProperty::FindInnerPropertyInstance

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6468 · prototype

```
UE_API bool FStructProperty::FindInnerPropertyInstance(FName PropertyName,const void * Data,const FProperty * & OutProp,const void * & OutData) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246176)

<a id="sym-1261255"></a>

## FStructProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6470 · prototype

```
UE_API bool FStructProperty::HasIntrusiveUnsetOptionalState() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246195)

<a id="sym-1261256"></a>

## FStructProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6471 · prototype

```
UE_API void FStructProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246196)

<a id="sym-1261257"></a>

## FStructProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6472 · prototype

```
UE_API bool FStructProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246197)

<a id="sym-1261258"></a>

## FStructProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6473 · prototype

```
UE_API void FStructProperty::ClearIntrusiveOptionalValue(void * Data) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246198)

<a id="sym-1261259"></a>

## FStructProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6474 · prototype

```
UE_API void FStructProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243646)

<a id="sym-1261260"></a>

## FStructProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6477 · prototype

```
UE_API uint32 FStructProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246177)

<a id="sym-1261261"></a>

## FDelegateProperty::FDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6498 · prototype

```
UE_API FDelegateProperty::FDelegateProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261262"></a>

## FDelegateProperty::FDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6500 · function

```
FDelegateProperty::FDelegateProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 6500–6500

```
6500 Инициализирует — : FDelegateProperty(InOwner, InName)
6500 Пустое тело функции.
```

<a id="sym-1261263"></a>

## FDelegateProperty::FDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6507 · prototype

```
UE_API FDelegateProperty::FDelegateProperty(FFieldVariant InOwner,const UECodeGen_Private::FDelegatePropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245697)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1261264"></a>

## FDelegateProperty::FDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6510 · function

```
FDelegateProperty::FDelegateProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UFunction> InSignatureFunction)
```

AST · строки 6510–6514

```
6511 Инициализирует — : Super(InBaseParams) , SignatureFunction(InSignatureFunction)
6513 Пустое тело функции.
```

<a id="sym-1261265"></a>

## FDelegateProperty::FDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6518 · prototype

```
UE_API FDelegateProperty::FDelegateProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245698)

<a id="sym-1261266"></a>

## FDelegateProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6522 · prototype

```
UE_API void FDelegateProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245708)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261267"></a>

## FDelegateProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6523 · prototype

```
UE_API void FDelegateProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245709)

<a id="sym-1261268"></a>

## FDelegateProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6525 · prototype

```
UE_API void FDelegateProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242604)

<a id="sym-1261269"></a>

## FDelegateProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6530 · prototype

```
UE_API void FDelegateProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245699)

Комментарий исходника

```
Field interface
```

<a id="sym-1261270"></a>

## FDelegateProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6533 · prototype

```
UE_API FString FDelegateProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245704)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1261271"></a>

## FDelegateProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6534 · prototype

```
UE_API bool FDelegateProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245701)

<a id="sym-1261272"></a>

## FDelegateProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6535 · prototype

```
UE_API void FDelegateProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245702)

<a id="sym-1261273"></a>

## FDelegateProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6536 · prototype

```
UE_API bool FDelegateProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245703)

<a id="sym-1261274"></a>

## FDelegateProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6538 · prototype

```
UE_API void FDelegateProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245705)

<a id="sym-1261275"></a>

## FDelegateProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6539 · prototype

```
UE_API const TCHAR * FDelegateProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245707)

<a id="sym-1261276"></a>

## FDelegateProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6541 · prototype

```
UE_API bool FDelegateProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243633)

<a id="sym-1261277"></a>

## FDelegateProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6542 · prototype

```
UE_API void FDelegateProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,struct FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245700)

<a id="sym-1261278"></a>

## FDelegateProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6543 · prototype

```
UE_API bool FDelegateProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245710)

<a id="sym-1261279"></a>

## FDelegateProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6545 · prototype

```
UE_API void FDelegateProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245711)

<a id="sym-1261280"></a>

## FMulticastDelegateProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6560 · prototype

```
FMulticastDelegateProperty::DECLARE_FIELD_API(FMulticastDelegateProperty,FProperty,CASTCLASS_FMulticastDelegateProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1261281"></a>

## FMulticastDelegateProperty::FMulticastDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6567 · prototype

```
UE_API FMulticastDelegateProperty::FMulticastDelegateProperty(FFieldVariant InOwner,const FName & InName)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245871)

<a id="sym-1261282"></a>

## FMulticastDelegateProperty::FMulticastDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6569 · function

```
FMulticastDelegateProperty::FMulticastDelegateProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 6569–6569

```
6569 Инициализирует — : FMulticastDelegateProperty(InOwner, InName)
6569 Пустое тело функции.
```

<a id="sym-1261283"></a>

## FMulticastDelegateProperty::FMulticastDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6576 · prototype

```
UE_API FMulticastDelegateProperty::FMulticastDelegateProperty(FFieldVariant InOwner,const UECodeGen_Private::FMulticastDelegatePropertyParams & Prop,EPropertyFlags AdditionalPropertyFlags=CPF_None)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245872)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1261284"></a>

## FMulticastDelegateProperty::FMulticastDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6579 · function

```
FMulticastDelegateProperty::FMulticastDelegateProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UFunction> InSignatureFunction)
```

AST · строки 6579–6583

```
6580 Инициализирует — : Super(InBaseParams) , SignatureFunction(InSignatureFunction)
6582 Пустое тело функции.
```

<a id="sym-1261285"></a>

## FMulticastDelegateProperty::FMulticastDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6587 · prototype

```
UE_API FMulticastDelegateProperty::FMulticastDelegateProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245873)

<a id="sym-1261286"></a>

## FMulticastDelegateProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6591 · prototype

```
UE_API void FMulticastDelegateProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245883)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261287"></a>

## FMulticastDelegateProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6592 · prototype

```
UE_API void FMulticastDelegateProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245886)

<a id="sym-1261288"></a>

## FMulticastDelegateProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6594 · prototype

```
UE_API void FMulticastDelegateProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242605)

<a id="sym-1261289"></a>

## FMulticastDelegateProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6599 · prototype

```
UE_API void FMulticastDelegateProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245874)

Комментарий исходника

```
Field interface
```

<a id="sym-1261290"></a>

## FMulticastDelegateProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6602 · prototype

```
UE_API FString FMulticastDelegateProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245878)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1261291"></a>

## FMulticastDelegateProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6603 · prototype

```
UE_API bool FMulticastDelegateProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245876)

<a id="sym-1261292"></a>

## FMulticastDelegateProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6604 · prototype

```
UE_API bool FMulticastDelegateProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245877)

<a id="sym-1261293"></a>

## FMulticastDelegateProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6606 · prototype

```
UE_API void FMulticastDelegateProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245879)

<a id="sym-1261294"></a>

## FMulticastDelegateProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6608 · prototype

```
UE_API bool FMulticastDelegateProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243634)

<a id="sym-1261295"></a>

## FMulticastDelegateProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6609 · prototype

```
UE_API void FMulticastDelegateProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,struct FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245875)

<a id="sym-1261296"></a>

## FMulticastDelegateProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6610 · prototype

```
UE_API bool FMulticastDelegateProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245884)

<a id="sym-1261297"></a>

## FMulticastDelegateProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6611 · prototype

```
UE_API EConvertFromTypeResult FMulticastDelegateProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245885)

<a id="sym-1261298"></a>

## FMulticastDelegateProperty::GetMulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6614 · prototype

```
const FMulticastScriptDelegate * FMulticastDelegateProperty::GetMulticastDelegate(const void * PropertyValue) const
```

Явное объявление · строки 6614–6614

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1261299"></a>

## FMulticastDelegateProperty::SetMulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6615 · prototype

```
void FMulticastDelegateProperty::SetMulticastDelegate(void * PropertyValue,FMulticastScriptDelegate ScriptDelegate) const
```

Явное объявление · строки 6615–6615

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1261300"></a>

## FMulticastDelegateProperty::AddDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6617 · prototype

```
void FMulticastDelegateProperty::AddDelegate(FScriptDelegate ScriptDelegate,UObject * Parent=nullptr,void * PropertyValue=nullptr) const
```

Явное объявление · строки 6617–6617

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1261301"></a>

## FMulticastDelegateProperty::RemoveDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6618 · prototype

```
void FMulticastDelegateProperty::RemoveDelegate(const FScriptDelegate & ScriptDelegate,UObject * Parent=nullptr,void * PropertyValue=nullptr) const
```

Явное объявление · строки 6618–6618

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1261302"></a>

## FMulticastDelegateProperty::ClearDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6619 · prototype

```
void FMulticastDelegateProperty::ClearDelegate(UObject * Parent=nullptr,void * PropertyValue=nullptr) const
```

Явное объявление · строки 6619–6619

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1261303"></a>

## FMulticastDelegateProperty::GetMulticastScriptDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6625 · prototype

```
FMulticastScriptDelegate & FMulticastDelegateProperty::GetMulticastScriptDelegate(const void * PropertyValue,int32 Index) const
```

Явное объявление · строки 6625–6625

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1261304"></a>

## FMulticastDelegateProperty::ImportText_Add

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6628 · prototype

```
UE_API const TCHAR * FMulticastDelegateProperty::ImportText_Add(const TCHAR * Buffer,void * PropertyValue,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245881)

<a id="sym-1261305"></a>

## FMulticastDelegateProperty::ImportText_Remove

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6629 · prototype

```
UE_API const TCHAR * FMulticastDelegateProperty::ImportText_Remove(const TCHAR * Buffer,void * PropertyValue,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245882)

<a id="sym-1261306"></a>

## FMulticastDelegateProperty::ImportDelegateFromText

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6631 · prototype

```
UE_API const TCHAR * FMulticastDelegateProperty::ImportDelegateFromText(FMulticastScriptDelegate & MulticastDelegate,const TCHAR * Buffer,UObject * OwnerObject,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245880)

<a id="sym-1261307"></a>

## TProperty_MulticastDelegate::TProperty_MulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6641 · function

```
TProperty_MulticastDelegate::TProperty_MulticastDelegate(FFieldVariant InOwner,const FName & InName,UFunction * InSignatureFunction)
```

AST · строки 6641–6645

```
6642 Инициализирует — : Super(InOwner, InName)
6644 Записывает в this->SignatureFunction значение InSignatureFunction
```

<a id="sym-1261308"></a>

## TProperty_MulticastDelegate::TProperty_MulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6647 · function

```
TProperty_MulticastDelegate::TProperty_MulticastDelegate(FFieldVariant InOwner,const FName & InName)
```

AST · строки 6647–6651

```
6648 Инициализирует — : Super(InOwner, InName)
6650 Записывает в this->SignatureFunction значение nullptr
```

<a id="sym-1261309"></a>

## TProperty_MulticastDelegate::TProperty_MulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6653 · function

```
TProperty_MulticastDelegate::TProperty_MulticastDelegate(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 6653–6653

```
6653 Инициализирует — : TProperty_MulticastDelegate(InOwner, InName)
6653 Пустое тело функции.
```

<a id="sym-1261310"></a>

## TProperty_MulticastDelegate::TProperty_MulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6655 · function

```
TProperty_MulticastDelegate::TProperty_MulticastDelegate(EInternal InInernal,FFieldClass * InClass)
```

AST · строки 6655–6658

```
6656 Инициализирует — : Super(EC_InternalUseOnlyConstructor, InClass)
6657 Пустое тело функции.
```

<a id="sym-1261311"></a>

## TProperty_MulticastDelegate::TProperty_MulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6665 · function

```
TProperty_MulticastDelegate::TProperty_MulticastDelegate(FFieldVariant InOwner,const UECodeGen_Private::FMulticastDelegatePropertyParams & Prop)
```

AST · строки 6665–6669

```
6666 Инициализирует — : Super(InOwner, Prop)
6668 Записывает в this->SignatureFunction значение Prop.SignatureFunctionFunc ? Prop.SignatureFunctionFunc(ETypeConstructPhase::Inner) : nullptr
```

<a id="sym-1261312"></a>

## TProperty_MulticastDelegate::TProperty_MulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6672 · function

```
TProperty_MulticastDelegate::TProperty_MulticastDelegate(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UFunction> InSignatureFunction)
```

AST · строки 6672–6675

```
6673 Инициализирует — : Super(InBaseParams, InSignatureFunction)
6674 Пустое тело функции.
```

<a id="sym-1261313"></a>

## TProperty_MulticastDelegate::TProperty_MulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6679 · function

```
TProperty_MulticastDelegate::TProperty_MulticastDelegate(UField * InField)
```

AST · строки 6679–6682

```
6680 Инициализирует — : Super(InField)
6681 Пустое тело функции.
```

<a id="sym-1261314"></a>

## TProperty_MulticastDelegate::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6686 · function

```
FString TProperty_MulticastDelegate::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

Возвращает результат FMulticastDelegateProperty::GetCPPType с аргументами ExtendedTypeText, CPPExportFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6686–6689

```
6688 Возвращает FMulticastDelegateProperty::GetCPPType(ExtendedTypeText, CPPExportFlags)
```

<a id="sym-1261315"></a>

## FMulticastInlineDelegateProperty::FMulticastInlineDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6699 · function

```
FMulticastInlineDelegateProperty::FMulticastInlineDelegateProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 6699–6702

```
6700 Инициализирует — : TProperty_MulticastDelegate(InOwner, InName)
6701 Пустое тело функции.
```

<a id="sym-1261316"></a>

## FMulticastInlineDelegateProperty::FMulticastInlineDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6704 · function

```
FMulticastInlineDelegateProperty::FMulticastInlineDelegateProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 6704–6704

```
6704 Инициализирует — : FMulticastInlineDelegateProperty(InOwner, InName)
6704 Пустое тело функции.
```

<a id="sym-1261317"></a>

## FMulticastInlineDelegateProperty::FMulticastInlineDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6711 · prototype

```
UE_API FMulticastInlineDelegateProperty::FMulticastInlineDelegateProperty(FFieldVariant InOwner,const UECodeGen_Private::FMulticastDelegatePropertyParams & Prop)
```

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1261318"></a>

## FMulticastInlineDelegateProperty::FMulticastInlineDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6714 · function

```
FMulticastInlineDelegateProperty::FMulticastInlineDelegateProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UFunction> InSignatureFunction)
```

AST · строки 6714–6720

```
6718 Инициализирует — : Super(InBaseParams, InSignatureFunction)
6719 Пустое тело функции.
```

<a id="sym-1261319"></a>

## FMulticastInlineDelegateProperty::FMulticastInlineDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6724 · function

```
FMulticastInlineDelegateProperty::FMulticastInlineDelegateProperty(UField * InField)
```

AST · строки 6724–6727

```
6725 Инициализирует — : TProperty_MulticastDelegate(InField)
6726 Пустое тело функции.
```

<a id="sym-1261320"></a>

## FMulticastInlineDelegateProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6731 · prototype

```
UE_API void FMulticastInlineDelegateProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245891)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1261321"></a>

## FMulticastInlineDelegateProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6732 · prototype

```
UE_API const TCHAR * FMulticastInlineDelegateProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245892)

<a id="sym-1261322"></a>

## FMulticastInlineDelegateProperty::GetMulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6736 · prototype

```
UE_API const FMulticastScriptDelegate * FMulticastInlineDelegateProperty::GetMulticastDelegate(const void * PropertyValue) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245888)

Комментарий исходника

```
FMulticastDelegateProperty interface
```

<a id="sym-1261323"></a>

## FMulticastInlineDelegateProperty::SetMulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6737 · prototype

```
UE_API void FMulticastInlineDelegateProperty::SetMulticastDelegate(void * PropertyValue,FMulticastScriptDelegate ScriptDelegate) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245889)

<a id="sym-1261324"></a>

## FMulticastInlineDelegateProperty::AddDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6739 · prototype

```
UE_API void FMulticastInlineDelegateProperty::AddDelegate(FScriptDelegate ScriptDelegate,UObject * Parent=nullptr,void * PropertyValue=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245894)

<a id="sym-1261325"></a>

## FMulticastInlineDelegateProperty::RemoveDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6740 · prototype

```
UE_API void FMulticastInlineDelegateProperty::RemoveDelegate(const FScriptDelegate & ScriptDelegate,UObject * Parent=nullptr,void * PropertyValue=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245895)

<a id="sym-1261326"></a>

## FMulticastInlineDelegateProperty::ClearDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6741 · prototype

```
UE_API void FMulticastInlineDelegateProperty::ClearDelegate(UObject * Parent=nullptr,void * PropertyValue=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245896)

<a id="sym-1261327"></a>

## FMulticastInlineDelegateProperty::GetMulticastScriptDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6744 · prototype

```
UE_API FMulticastScriptDelegate & FMulticastInlineDelegateProperty::GetMulticastScriptDelegate(const void * PropertyValue,int32 Index) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245890)

<a id="sym-1261328"></a>

## FMulticastSparseDelegateProperty::FMulticastSparseDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6754 · function

```
FMulticastSparseDelegateProperty::FMulticastSparseDelegateProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 6754–6757

```
6755 Инициализирует — : TProperty_MulticastDelegate(InOwner, InName)
6756 Пустое тело функции.
```

<a id="sym-1261329"></a>

## FMulticastSparseDelegateProperty::FMulticastSparseDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6759 · function

```
FMulticastSparseDelegateProperty::FMulticastSparseDelegateProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 6759–6759

```
6759 Инициализирует — : FMulticastSparseDelegateProperty(InOwner, InName)
6759 Пустое тело функции.
```

<a id="sym-1261330"></a>

## FMulticastSparseDelegateProperty::FMulticastSparseDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6766 · prototype

```
UE_API FMulticastSparseDelegateProperty::FMulticastSparseDelegateProperty(FFieldVariant InOwner,const UECodeGen_Private::FMulticastDelegatePropertyParams & Prop)
```

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1261331"></a>

## FMulticastSparseDelegateProperty::FMulticastSparseDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6769 · function

```
FMulticastSparseDelegateProperty::FMulticastSparseDelegateProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UFunction> InSignatureFunction)
```

AST · строки 6769–6775

```
6773 Инициализирует — : Super(InBaseParams, InSignatureFunction)
6774 Пустое тело функции.
```

<a id="sym-1261332"></a>

## FMulticastSparseDelegateProperty::FMulticastSparseDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6779 · function

```
FMulticastSparseDelegateProperty::FMulticastSparseDelegateProperty(UField * InField)
```

AST · строки 6779–6782

```
6780 Инициализирует — : TProperty_MulticastDelegate(InField)
6781 Пустое тело функции.
```

<a id="sym-1261333"></a>

## FMulticastSparseDelegateProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6786 · prototype

```
UE_API void FMulticastSparseDelegateProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245901)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1261334"></a>

## FMulticastSparseDelegateProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6787 · prototype

```
UE_API const TCHAR * FMulticastSparseDelegateProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245903)

<a id="sym-1261335"></a>

## FMulticastSparseDelegateProperty::LoadTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6788 · prototype

```
UE_API bool FMulticastSparseDelegateProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245908)

<a id="sym-1261336"></a>

## FMulticastSparseDelegateProperty::GetMulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6792 · prototype

```
UE_API const FMulticastScriptDelegate * FMulticastSparseDelegateProperty::GetMulticastDelegate(const void * PropertyValue) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245898)

Комментарий исходника

```
FMulticastDelegateProperty interface
```

<a id="sym-1261337"></a>

## FMulticastSparseDelegateProperty::SetMulticastDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6793 · prototype

```
UE_API void FMulticastSparseDelegateProperty::SetMulticastDelegate(void * PropertyValue,FMulticastScriptDelegate ScriptDelegate) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245899)

<a id="sym-1261338"></a>

## FMulticastSparseDelegateProperty::AddDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6795 · prototype

```
UE_API void FMulticastSparseDelegateProperty::AddDelegate(FScriptDelegate ScriptDelegate,UObject * Parent=nullptr,void * PropertyValue=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245905)

<a id="sym-1261339"></a>

## FMulticastSparseDelegateProperty::RemoveDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6796 · prototype

```
UE_API void FMulticastSparseDelegateProperty::RemoveDelegate(const FScriptDelegate & ScriptDelegate,UObject * Parent=nullptr,void * PropertyValue=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245906)

<a id="sym-1261340"></a>

## FMulticastSparseDelegateProperty::ClearDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6797 · prototype

```
UE_API void FMulticastSparseDelegateProperty::ClearDelegate(UObject * Parent=nullptr,void * PropertyValue=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245907)

<a id="sym-1261341"></a>

## FMulticastSparseDelegateProperty::GetMulticastScriptDelegate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6800 · prototype

```
UE_API FMulticastScriptDelegate & FMulticastSparseDelegateProperty::GetMulticastScriptDelegate(const void * PropertyValue,int32 Index) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245900)

<a id="sym-1261342"></a>

## FMulticastSparseDelegateProperty::SerializeItemInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6804 · prototype

```
UE_API void FMulticastSparseDelegateProperty::SerializeItemInternal(FArchive & Ar,void * Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245902)

<a id="sym-1261343"></a>

## FCustomPropertyListNode::FCustomPropertyListNode

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6823 · function

```
FCustomPropertyListNode::FCustomPropertyListNode(FProperty * InProperty=nullptr,int32 InArrayIndex=0)
```

AST · строки 6823–6829

```
6824 Инициализирует — :Property(InProperty) , ArrayIndex(InArrayIndex) , SubPropertyList(nullptr) , PropertyListNext(nullptr)
6828 Пустое тело функции.
```

<a id="sym-1261344"></a>

## FCustomPropertyListNode::GetNextPropertyAndAdvance

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6832 · function

```
FProperty * FCustomPropertyListNode::GetNextPropertyAndAdvance(const FCustomPropertyListNode * & Node)
```

AST · строки 6832–6840

```
6834 Если (Node)
6836   Записывает в Node значение Node->PropertyListNext
6839 Возвращает Node ? Node->Property : nullptr
```

<a id="sym-1261345"></a>

## FEditPropertyChain::FEditPropertyChain

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6853 · function

```
FEditPropertyChain::FEditPropertyChain()
```

AST · строки 6853–6853

```
6853 Инициализирует — : ActivePropertyNode(NULL), ActiveMemberPropertyNode(NULL), bFilterAffectedInstances(false)
6853 Пустое тело функции.
```

<a id="sym-1261346"></a>

## FEditPropertyChain::SetActivePropertyNode

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6863 · prototype

```
UE_API bool FEditPropertyChain::SetActivePropertyNode(FProperty * NewActiveProperty)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242911)

Комментарий исходника

```
Sets the ActivePropertyNode to the node associated with the property specified.

@param	NewActiveProperty	the FProperty that is currently being evaluated by Pre/PostEditChange

@return	true if the ActivePropertyNode was successfully changed to the node associated with the property
		specified.  false if there was no node corresponding to that property.
```

<a id="sym-1261347"></a>

## FEditPropertyChain::SetActiveMemberPropertyNode

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6874 · prototype

```
UE_API bool FEditPropertyChain::SetActiveMemberPropertyNode(FProperty * NewActiveMemberProperty)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242912)

Комментарий исходника

```
Sets the ActiveMemberPropertyNode to the node associated with the property specified.

@param	NewActiveMemberProperty		the member FProperty which contains the property currently being evaluated
									by Pre/PostEditChange

@return	true if the ActiveMemberPropertyNode was successfully changed to the node associated with the
		property specified.  false if there was no node corresponding to that property.
```

<a id="sym-1261348"></a>

## FEditPropertyChain::SetAffectedArchetypeInstances

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6880 · function

```
void FEditPropertyChain::SetAffectedArchetypeInstances(T && InAffectedInstances)
```

AST · строки 6880–6884

```
6882 Записывает в bFilterAffectedInstances значение true
6883 Записывает в AffectedInstances значение Forward<T>(InAffectedInstances)
```

<a id="sym-1261349"></a>

## FEditPropertyChain::IsArchetypeInstanceAffected

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6889 · prototype

```
UE_API bool FEditPropertyChain::IsArchetypeInstanceAffected(UObject * InInstance) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242913)

Комментарий исходника

```
Returns whether the specified archetype instance will be affected by the property change.
```

<a id="sym-1261350"></a>

## FEditPropertyChain::GetActiveNode

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6894 · prototype

```
UE_API TDoubleLinkedListNode * FEditPropertyChain::GetActiveNode() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242914)

Комментарий исходника

```
Returns the node corresponding to the currently active property.
```

<a id="sym-1261351"></a>

## FEditPropertyChain::GetActiveMemberNode

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6901 · prototype

```
UE_API TDoubleLinkedListNode * FEditPropertyChain::GetActiveMemberNode() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242915)

Комментарий исходника

```
Returns the node corresponding to the currently active property, or if the currently active property
is not a member variable (i.e. inside of a struct/array), the node corresponding to the member variable
which contains the currently active property.
```

<a id="sym-1261352"></a>

## FEditPropertyChain::SetListSize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6937 · prototype

```
UE_API void FEditPropertyChain::SetListSize(int32 NewListSize)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242916)

Комментарий исходника

```
Updates the size reported by Num().  Child classes can use this function to conveniently
hook into list additions/removals.

This version ensures that the ActivePropertyNode and ActiveMemberPropertyNode point to a valid nodes or NULL if this list is empty.

@param	NewListSize		the new size for this list
```

<a id="sym-1261353"></a>

## FPropertyChangedEvent::FPropertyChangedEvent

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6977 · function

```
FPropertyChangedEvent::FPropertyChangedEvent(FProperty * InProperty,EPropertyChangeType::Type InChangeType=EPropertyChangeType::Unspecified,TArrayView<const UObject * const> InTopLevelObjects=TArrayView<const UObject * const> ())
```

AST · строки 6977–6985

```
6978 Инициализирует — : Property(InProperty) , MemberProperty(InProperty) , ChangeType(InChangeType) , ObjectIteratorIndex(INDEX_NONE) , bFilterChangedInstances(false) , TopLevelObjects(InTopLevelObjects)
6984 Пустое тело функции.
```

<a id="sym-1261354"></a>

## FPropertyChangedEvent::SetActiveMemberProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6987 · function

```
void FPropertyChangedEvent::SetActiveMemberProperty(FProperty * InActiveMemberProperty)
```

Выполняет присваивание MemberProperty из InActiveMemberProperty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6987–6990

```
6989 Записывает в MemberProperty значение InActiveMemberProperty
```

<a id="sym-1261355"></a>

## FPropertyChangedEvent::SetArrayIndexPerObject

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 6995 · function

```
void FPropertyChangedEvent::SetArrayIndexPerObject(TArrayView<const TMap<FString,int32>> InArrayIndices)
```

Выполняет присваивание ArrayIndicesPerObject из InArrayIndices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6995–6998

```
6997 Записывает в ArrayIndicesPerObject значение InArrayIndices
```

<a id="sym-1261356"></a>

## FPropertyChangedEvent::SetInstancesChanged

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7004 · function

```
void FPropertyChangedEvent::SetInstancesChanged(T && InInstancesChanged)
```

AST · строки 7004–7008

```
7006 Записывает в bFilterChangedInstances значение true
7007 Записывает в InstancesChanged значение Forward<T>(InInstancesChanged)
```

<a id="sym-1261357"></a>

## FPropertyChangedEvent::GetArrayIndicesPerObject

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7010 · function

```
bool FPropertyChangedEvent::GetArrayIndicesPerObject(int32 InObjectIteratorIndex,TMap<FString,int32> & OutArrayIndicesPerObject) const
```

AST · строки 7010–7019

```
7012 Если (!(ArrayIndicesPerObject.IsValidIndex(InObjectIteratorIndex)))
7014   Возвращает false
7017 Записывает в OutArrayIndicesPerObject значение ArrayIndicesPerObject[InObjectIteratorIndex]
7018 Возвращает true
```

<a id="sym-1261358"></a>

## FPropertyChangedEvent::GetArrayIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7025 · function

```
int32 FPropertyChangedEvent::GetArrayIndex(const FString & InName) const
```

AST · строки 7025–7038

```
7028 Объявляет — int32 Retval = -1;
7029 Если (ArrayIndicesPerObject.IsValidIndex(ObjectIteratorIndex))
7031   Объявляет — const int32* ValuePtr = ArrayIndicesPerObject[ObjectIteratorIndex].Find(InName);
7032   Если (ValuePtr)
7034     Записывает в Retval значение *ValuePtr
7037 Возвращает Retval
```

<a id="sym-1261359"></a>

## FPropertyChangedEvent::HasArchetypeInstanceChanged

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7044 · function

```
bool FPropertyChangedEvent::HasArchetypeInstanceChanged(UObject * InInstance) const
```

AST · строки 7044–7047

```
7046 Возвращает !bFilterChangedInstances || InstancesChanged.Contains(InInstance)
```

<a id="sym-1261360"></a>

## FPropertyChangedEvent::GetNumObjectsBeingEdited

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7052 · function

```
int32 FPropertyChangedEvent::GetNumObjectsBeingEdited() const
```

Возвращает результат TopLevelObjects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7052–7052

```
7052 Возвращает TopLevelObjects.Num()
```

<a id="sym-1261361"></a>

## FPropertyChangedEvent::GetObjectBeingEdited

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7060 · function

```
const UObject * FPropertyChangedEvent::GetObjectBeingEdited(int32 Index) const
```

Возвращает результат индексирования TopLevelObjects значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа TopLevelObjects.

AST · строки 7060–7060

```
7060 Возвращает TopLevelObjects[Index]
```

<a id="sym-1261362"></a>

## FPropertyChangedEvent::GetPropertyName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7065 · function

```
FName FPropertyChangedEvent::GetPropertyName() const
```

AST · строки 7065–7068

```
7067 Возвращает (Property != nullptr) ? Property->GetFName() : NAME_None
```

<a id="sym-1261363"></a>

## FPropertyChangedEvent::GetMemberPropertyName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7073 · function

```
FName FPropertyChangedEvent::GetMemberPropertyName() const
```

AST · строки 7073–7076

```
7075 Возвращает (MemberProperty != nullptr) ? MemberProperty->GetFName() : NAME_None
```

<a id="sym-1261364"></a>

## FPropertyChangedChainEvent::FPropertyChangedChainEvent

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7113 · function

```
FPropertyChangedChainEvent::FPropertyChangedChainEvent(FEditPropertyChain & InPropertyChain,const FPropertyChangedEvent & SrcChangeEvent)
```

AST · строки 7113–7117

```
7113 Инициализирует — : FPropertyChangedEvent(SrcChangeEvent), PropertyChain(InPropertyChain)
7116 Пустое тело функции.
```

<a id="sym-1261365"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7145 · prototype

```
ENUM_CLASS_FLAGS(EFieldIterationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1261366"></a>

## GetChildFieldsFromStruct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7170 · function

```
FieldType * GetChildFieldsFromStruct(const UStruct * Owner)
```

AST · строки 7170–7174

```
7172 Вызывает check(false)
7173 Возвращает nullptr
```

<a id="sym-1261367"></a>

## GetChildFieldsFromStruct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7177 · function

```
UField * GetChildFieldsFromStruct(const UStruct * Owner)
```

AST · строки 7177–7180

```
7179 Возвращает Owner->Children
```

<a id="sym-1261368"></a>

## GetChildFieldsFromStruct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7183 · function

```
FField * GetChildFieldsFromStruct(const UStruct * Owner)
```

AST · строки 7183–7186

```
7185 Возвращает Owner->ChildProperties
```

<a id="sym-1261369"></a>

## TFieldIterator::TFieldIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7210 · function

```
TFieldIterator::TFieldIterator(const UStruct * InStruct,EFieldIterationFlags InIterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7210–7219

```
7211 Инициализирует — : Struct ( InStruct ) , Field ( InStruct ? GetChildFieldsFromStruct<typename T::BaseFieldClass>(InStruct) : NULL ) , InterfaceIndex ( -1 ) , bIncludeSuper ( EnumHasAnyFlags(InIterationFlags, EFieldIterationFlags::IncludeSuper) ) , bIncludeDeprecated( EnumHasAnyFlags(InIterationFlags, EFieldIterationFlags::IncludeDeprecated) ) , bIncludeInterface ( EnumHasAnyFlags(InIterationFlags, EFieldIterationFlags::IncludeInterfaces) && InStruct && InStruct->IsA(UClass::StaticClass()) )
7218 Вызывает IterateToNext()
```

<a id="sym-1261370"></a>

## TFieldIterator::TFieldIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7222 · function

```
TFieldIterator::TFieldIterator(const UStruct * InStruct,EFieldIteratorFlags::SuperClassFlags InSuperClassFlags,EFieldIteratorFlags::DeprecatedPropertyFlags InDeprecatedFieldFlags=EFieldIteratorFlags::IncludeDeprecated,EFieldIteratorFlags::InterfaceClassFlags InInterfaceFieldFlags=EFieldIteratorFlags::ExcludeInterfaces)
```

AST · строки 7222–7228

```
7226 Инициализирует — : TFieldIterator(InStruct, (EFieldIterationFlags)(InSuperClassFlags | InDeprecatedFieldFlags | InInterfaceFieldFlags))
7227 Пустое тело функции.
```

<a id="sym-1261371"></a>

## TFieldIterator::operator bool

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7231 · function

```
UE_FORCEINLINE_HINT TFieldIterator::operator bool() const
```

Результат определяет оператор != для левого операнда Field и правого операнда NULL.

Границы Ctags · строки 7231–7234

```
7233 Возвращает Field != NULL
```

<a id="sym-1261372"></a>

## TFieldIterator::operator !

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7236 · function

```
UE_FORCEINLINE_HINT bool TFieldIterator::operator !() const
```

AST · строки 7236–7239

```
7238 Возвращает !(bool)*this
```

<a id="sym-1261373"></a>

## TFieldIterator::operator ==

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7241 · function

```
bool TFieldIterator::operator ==(const TFieldIterator<T> & Rhs) const
```

Результат определяет оператор == для левого операнда Field и правого операнда Rhs.Field.

AST · строки 7241–7241

```
7241 Возвращает Field == Rhs.Field
```

<a id="sym-1261374"></a>

## TFieldIterator::operator !=

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7242 · function

```
bool TFieldIterator::operator !=(const TFieldIterator<T> & Rhs) const
```

Результат определяет оператор != для левого операнда Field и правого операнда Rhs.Field.

AST · строки 7242–7242

```
7242 Возвращает Field != Rhs.Field
```

<a id="sym-1261375"></a>

## TFieldIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7244 · function

```
void TFieldIterator::operator ++()
```

AST · строки 7244–7249

```
7246 Вызывает checkSlow(Field)
7247 Записывает в Field значение Field->Next
7248 Вызывает IterateToNext()
```

<a id="sym-1261376"></a>

## TFieldIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7250 · function

```
T * TFieldIterator::operator *()
```

AST · строки 7250–7254

```
7252 Вызывает checkSlow(Field)
7253 Возвращает (T*)Field
```

<a id="sym-1261377"></a>

## TFieldIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7255 · function

```
const T * TFieldIterator::operator *() const
```

AST · строки 7255–7259

```
7257 Вызывает checkSlow(Field)
7258 Возвращает (const T*)Field
```

<a id="sym-1261378"></a>

## TFieldIterator::operator ->

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7260 · function

```
T * TFieldIterator::operator ->()
```

AST · строки 7260–7264

```
7262 Вызывает checkSlow(Field)
7263 Возвращает (T*)Field
```

<a id="sym-1261379"></a>

## TFieldIterator::GetStruct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7265 · function

```
const UStruct * TFieldIterator::GetStruct()
```

AST · строки 7265–7268

```
7267 Возвращает Struct
```

<a id="sym-1261380"></a>

## TFieldIterator::IterateToNext

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7270 · function

```
void TFieldIterator::IterateToNext()
```

AST · строки 7270–7329

```
7272 Объявляет — typename T::BaseFieldClass* CurrentField = Field;
7273 Объявляет — const UStruct* CurrentStruct = Struct;
7275 Цикл с условием — while (CurrentStruct)
7277   Цикл — for (; CurrentField; CurrentField = CurrentField->Next)
7279     Объявляет — typename T::FieldTypeClass* FieldClass = CurrentField->GetClass();
7281     Если (!FieldClass->HasAllCastFlags(T::StaticClassCastFlags()))
7283       Переходит к следующей итерации — continue;
7286     Если (FieldClass->HasAllCastFlags(CASTCLASS_FProperty))
7288       Объявляет — FProperty* Prop = (FProperty*)CurrentField;
7289       Если (Prop->HasAllPropertyFlags(CPF_Deprecated) && !bIncludeDeprecated)
7291         Переходит к следующей итерации — continue;
7295     Записывает в Struct значение CurrentStruct
7296     Записывает в Field значение CurrentField
7297     Завершает вызов без значения
7300   Если (bIncludeInterface)
7303     Объявляет — UClass* CurrentClass = (UClass*)CurrentStruct;
7304     Операция — ++InterfaceIndex
7305     Если (InterfaceIndex < CurrentClass->Interfaces.Num())
7307       Объявляет — FImplementedInterface& Interface = CurrentClass->Interfaces[InterfaceIndex];
7308       Записывает в CurrentField значение Interface.Class ? GetChildFieldsFromStruct<typename T::BaseFieldClass>(Interface.Class) : nullptr
7309       Переходит к следующей итерации — continue;
7313   Если (bIncludeSuper)
7315     Записывает в CurrentStruct значение CurrentStruct->GetInheritanceSuper()
7316     Если (CurrentStruct)
7318       Записывает в CurrentField значение GetChildFieldsFromStruct<typename T::BaseFieldClass>(CurrentStruct)
7319       Записывает в InterfaceIndex значение -1
7320       Переходит к следующей итерации — continue;
7324   Выходит из ближайшего цикла или switch — break;
7327 Записывает в Struct значение CurrentStruct
7328 Записывает в Field значение CurrentField
```

<a id="sym-1261381"></a>

## TFieldRange::TFieldRange

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7335 · function

```
TFieldRange::TFieldRange(const UStruct * InStruct,EFieldIterationFlags InIterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7335–7338

```
7336 Инициализирует — : Begin(InStruct, InIterationFlags)
7337 Пустое тело функции.
```

<a id="sym-1261382"></a>

## TFieldRange::TFieldRange

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7341 · function

```
TFieldRange::TFieldRange(const UStruct * InStruct,EFieldIteratorFlags::SuperClassFlags InSuperClassFlags,EFieldIteratorFlags::DeprecatedPropertyFlags InDeprecatedFieldFlags=EFieldIteratorFlags::IncludeDeprecated,EFieldIteratorFlags::InterfaceClassFlags InInterfaceFieldFlags=EFieldIteratorFlags::ExcludeInterfaces)
```

AST · строки 7341–7347

```
7345 Инициализирует — : TFieldRange(InStruct, (EFieldIterationFlags)(InSuperClassFlags | InDeprecatedFieldFlags | InInterfaceFieldFlags))
7346 Пустое тело функции.
```

<a id="sym-1261383"></a>

## begin

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7349 · function

```
TFieldIterator<T> begin(const TFieldRange & Range)
```

AST · строки 7349–7349

```
7349 Возвращает Range.Begin
```

<a id="sym-1261384"></a>

## end

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7350 · function

```
TFieldIterator<T> end(const TFieldRange & Range)
```

Границы Ctags · строки 7350–7350

```
7350 Возвращает TFieldIterator<T>(NULL)
```

<a id="sym-1261385"></a>

## FindUField

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7360 · function

```
T * FindUField(const UStruct * Owner,FName FieldName,EFieldIterationFlags IterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7360–7381

```
7362 Операция — static_assert(sizeof(T) > 0, "T must not be an incomplete type");
7365 Если (FieldName.IsNone())
7367   Возвращает nullptr
7371 Цикл — for (TFieldIterator<T>It(Owner, IterationFlags); It; ++It)
7373   Если (It->GetFName() == FieldName)
7375     Возвращает *It
7380 Возвращает nullptr
```

<a id="sym-1261386"></a>

## FindUField

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7384 · function

```
T * FindUField(const UStruct * Owner,const TCHAR * FieldName,EFieldIterationFlags IterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7384–7391

```
7386 Операция — static_assert(sizeof(T) > 0, "T must not be an incomplete type");
7389 Объявляет — FName Name(FieldName, FNAME_Find);
7390 Возвращает FindUField<T>(Owner, Name, IterationFlags)
```

<a id="sym-1261387"></a>

## FindFProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7394 · function

```
T * FindFProperty(const UStruct * Owner,FName FieldName,EFieldIterationFlags IterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7394–7415

```
7396 Операция — static_assert(sizeof(T) > 0, "T must not be an incomplete type");
7399 Если (FieldName.IsNone())
7401   Возвращает nullptr
7405 Цикл — for (TFieldIterator<T>It(Owner, IterationFlags); It; ++It)
7407   Если (It->GetFName() == FieldName)
7409     Возвращает *It
7414 Возвращает nullptr
```

<a id="sym-1261388"></a>

## FindFProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7418 · function

```
T * FindFProperty(const UStruct * Owner,const TCHAR * FieldName,EFieldIterationFlags IterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7418–7425

```
7420 Операция — static_assert(sizeof(T) > 0, "T must not be an incomplete type");
7423 Объявляет — FName Name(FieldName, FNAME_Find);
7424 Возвращает FindFProperty<T>(Owner, Name, IterationFlags)
```

<a id="sym-1261389"></a>

## FindUFieldOrFProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7428 · function

```
FFieldVariant FindUFieldOrFProperty(const UStruct * Owner,FName FieldName,EFieldIterationFlags IterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7428–7437

```
7431 Объявляет — FFieldVariant Result = FindFProperty<FProperty>(Owner, FieldName, IterationFlags);
7432 Если (!Result)
7434   Записывает в Result значение FindUField<UField>(Owner, FieldName, IterationFlags)
7436 Возвращает Result
```

<a id="sym-1261390"></a>

## FindUFieldOrFProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7440 · function

```
FFieldVariant FindUFieldOrFProperty(const UStruct * Owner,const TCHAR * FieldName,EFieldIterationFlags IterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7440–7445

```
7443 Объявляет — FName Name(FieldName, FNAME_Find);
7444 Возвращает FindUFieldOrFProperty(Owner, Name, IterationFlags)
```

<a id="sym-1261391"></a>

## FindUFieldOrFProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7448 · function

```
T * FindUFieldOrFProperty(const UStruct * Owner,FName FieldName,EFieldIterationFlags IterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7448–7451

```
7450 Возвращает FindUField<T>(Owner, FieldName, IterationFlags)
```

<a id="sym-1261392"></a>

## FindUFieldOrFProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7454 · function

```
T * FindUFieldOrFProperty(const UStruct * Owner,const TCHAR * FieldName,EFieldIterationFlags IterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7454–7457

```
7456 Возвращает FindUField<T>(Owner, FieldName, IterationFlags)
```

<a id="sym-1261393"></a>

## FindUFieldOrFProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7460 · function

```
T * FindUFieldOrFProperty(const UStruct * Owner,FName FieldName,EFieldIterationFlags IterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7460–7463

```
7462 Возвращает FindFProperty<T>(Owner, FieldName, IterationFlags)
```

<a id="sym-1261394"></a>

## FindUFieldOrFProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7466 · function

```
T * FindUFieldOrFProperty(const UStruct * Owner,const TCHAR * FieldName,EFieldIterationFlags IterationFlags=EFieldIterationFlags::Default)
```

AST · строки 7466–7469

```
7468 Возвращает FindFProperty<T>(Owner, FieldName, IterationFlags)
```

<a id="sym-1261395"></a>

## FindFieldChecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7478 · function

```
T * FindFieldChecked(const UStruct * Scope,FName FieldName)
```

AST · строки 7478–7498

```
7480 Если ( FieldName != NAME_None && Scope != NULL )
7482   Объявляет — const UStruct* InitialScope = Scope;
7483   Цикл — for ( ; Scope != NULL; Scope = dynamic_cast<const UStruct*>(Scope->GetOuter()) )
7485     Цикл — for ( TFieldIterator<T> It(Scope); It; ++It )
7487       Если ( It->GetFName() == FieldName )
7489         Возвращает *It
7494   Вызывает UE_LOGF( LogType, Fatal, "Failed to find %ls %ls in %ls", *T::StaticClass()->GetName(), *FieldName.ToString(), *InitialScope->GetFullName() )
7497 Возвращает NULL
```

<a id="sym-1261396"></a>

## FPropertyValueIterator::FPropertyValueIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7526 · prototype

```
FPropertyValueIterator::FPropertyValueIterator(FFieldClass * InPropertyClass,const UStruct * InStruct,const void * InStructValue,EPropertyValueIteratorFlags InRecursionFlags=EPropertyValueIteratorFlags::FullRecursion,EFieldIteratorFlags::DeprecatedPropertyFlags InDeprecatedPropertyFlags=EFieldIteratorFlags::IncludeDeprecated)
```

Комментарий исходника

```
Construct an iterator using a struct and struct value

@param InPropertyClass	The UClass of the FProperty type you are looking for
@param InStruct			The UClass or UScriptStruct containing properties to search for
@param InStructValue		Address in memory of struct to search for property values
@param InRecursionFlags	Rather to recurse into container and struct properties
@param InDeprecatedPropertyFlags	Rather to iterate over deprecated properties
```

<a id="sym-1261397"></a>

## FPropertyValueIterator::FPropertyValueIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7531 · function

```
FPropertyValueIterator::FPropertyValueIterator()
```

AST · строки 7531–7537

```
7532 Инициализирует — : PropertyClass(nullptr) , RecursionFlags(EPropertyValueIteratorFlags::FullRecursion) , DeprecatedPropertyFlags(EFieldIteratorFlags::IncludeDeprecated) , bSkipRecursionOnce(false)
7536 Пустое тело функции.
```

<a id="sym-1261398"></a>

## FPropertyValueIterator::operator bool

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7540 · function

```
FPropertyValueIterator::operator bool() const
```

Границы Ctags · строки 7540–7548

```
7543 Если (PropertyIteratorStack.Num() > 0)
7545   Возвращает true
7547 Возвращает false
```

<a id="sym-1261399"></a>

## FPropertyValueIterator::operator ==

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7550 · function

```
UE_FORCEINLINE_HINT bool FPropertyValueIterator::operator ==(const FPropertyValueIterator & Rhs) const
```

Результат определяет оператор == для левого операнда PropertyIteratorStack и правого операнда Rhs.PropertyIteratorStack.

AST · строки 7550–7553

```
7552 Возвращает PropertyIteratorStack == Rhs.PropertyIteratorStack
```

<a id="sym-1261400"></a>

## FPropertyValueIterator::operator !=

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7555 · function

```
UE_FORCEINLINE_HINT bool FPropertyValueIterator::operator !=(const FPropertyValueIterator & Rhs) const
```

AST · строки 7555–7558

```
7557 Возвращает !(PropertyIteratorStack == Rhs.PropertyIteratorStack)
```

<a id="sym-1261401"></a>

## FPropertyValueIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7561 · function

```
const BasePairType & FPropertyValueIterator::operator *() const
```

Границы Ctags · строки 7561–7565

```
7563 Объявляет — const FPropertyValueStackEntry& Entry = PropertyIteratorStack.Last();
7564 Возвращает Entry.GetPropertyValue()
```

<a id="sym-1261402"></a>

## FPropertyValueIterator::operator ->

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7567 · function

```
const BasePairType * FPropertyValueIterator::operator ->() const
```

AST · строки 7567–7571

```
7569 Объявляет — const FPropertyValueStackEntry& Entry = PropertyIteratorStack.Last();
7570 Возвращает &Entry.GetPropertyValue()
```

<a id="sym-1261403"></a>

## FPropertyValueIterator::Key

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7574 · function

```
UE_FORCEINLINE_HINT const FProperty * FPropertyValueIterator::Key() const
```

AST · строки 7574–7577

```
7576 Возвращает (*this)->Key
```

<a id="sym-1261404"></a>

## FPropertyValueIterator::Value

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7580 · function

```
UE_FORCEINLINE_HINT const void * FPropertyValueIterator::Value() const
```

AST · строки 7580–7583

```
7582 Возвращает (*this)->Value
```

<a id="sym-1261405"></a>

## FPropertyValueIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7586 · function

```
UE_FORCEINLINE_HINT void FPropertyValueIterator::operator ++()
```

Передаёт управление IterateToNext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7586–7589

```
7588 Вызывает IterateToNext()
```

<a id="sym-1261406"></a>

## FPropertyValueIterator::SkipRecursiveProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7592 · function

```
UE_FORCEINLINE_HINT void FPropertyValueIterator::SkipRecursiveProperty()
```

Выполняет присваивание bSkipRecursionOnce из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7592–7595

```
7594 Записывает в bSkipRecursionOnce значение true
```

<a id="sym-1261407"></a>

## FPropertyValueIterator::GetPropertyChain

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7602 · prototype

```
void FPropertyValueIterator::GetPropertyChain(TArray<const FProperty * > & PropertyChain) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248704)

Комментарий исходника

```
Returns the full stack of properties for the property currently being iterated. This includes struct and container properties

@param PropertyChain	Filled in with ordered list of Properties, with currently active property first and top parent last
```

<a id="sym-1261408"></a>

## FPropertyValueIterator::GetPropertyPathDebugString

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7617 · prototype

```
FString FPropertyValueIterator::GetPropertyPathDebugString() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248705)

Комментарий исходника

```
Returns a string of the property chain in a form that makes reading it easy.  The format may change over time,
do not depend on this being in a specific Unreal path format.  It's primary intention is to aid in debugging
and in reporting paths to the end developer in an editor environment.

Now for the implementation details, normally paths involving an array, will do things like print the array
name twice, since an array in the path is actually 2 properties, one for the array and another for the index.
Maps are similar.  The end result is stuff like seeing, ActionsArray.ActionsArray.ActionIfo.ActionPower.

What this function does is tries to make this stuff a lot more human readable, by printing,
ActionsArray[3].ActionIfo.ActionPower, so that you know the index it comes from.  Similarly Maps would print
ActionMap["Action Name"].ActionIfo.ActionPower, so that you know the index it comes from.  Similarly Maps would print
```

<a id="sym-1261409"></a>

## FPropertyValueIterator::FPropertyValueStackEntry::FPropertyValueStackEntry

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7651 · function

```
FPropertyValueIterator::FPropertyValueStackEntry::FPropertyValueStackEntry(const void * InValue)
```

AST · строки 7651–7653

```
7652 Инициализирует — : Owner(InValue)
7653 Пустое тело функции.
```

<a id="sym-1261410"></a>

## FPropertyValueIterator::FPropertyValueStackEntry::FPropertyValueStackEntry

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7655 · function

```
FPropertyValueIterator::FPropertyValueStackEntry::FPropertyValueStackEntry(const UStruct * InStruct,const void * InValue,EFieldIteratorFlags::DeprecatedPropertyFlags InDeprecatedPropertyFlags)
```

AST · строки 7655–7657

```
7656 Инициализирует — : Owner(InValue)
7657 Пустое тело функции.
```

<a id="sym-1261411"></a>

## FPropertyValueIterator::FPropertyValueStackEntry::operator ==

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7659 · function

```
UE_FORCEINLINE_HINT bool FPropertyValueIterator::FPropertyValueStackEntry::operator ==(const FPropertyValueStackEntry & Rhs) const
```

AST · строки 7659–7662

```
7661 Возвращает Owner == Rhs.Owner && ValueIndex == Rhs.ValueIndex
```

<a id="sym-1261412"></a>

## FPropertyValueIterator::FPropertyValueStackEntry::GetPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7664 · function

```
UE_FORCEINLINE_HINT const BasePairType & FPropertyValueIterator::FPropertyValueStackEntry::GetPropertyValue() const
```

Границы Ctags · строки 7664–7668

```
7667 Возвращает ValueArray[ValueIndex].Key
```

<a id="sym-1261413"></a>

## FPropertyValueIterator::GetPropertyValueFlags

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7690 · prototype

```
EPropertyValueFlags FPropertyValueIterator::GetPropertyValueFlags(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248699)

Комментарий исходника

```
Returns EPropertyValueFlags to describe if this Property is a match and/or a container/struct
```

<a id="sym-1261414"></a>

## FPropertyValueIterator::FillStructProperties

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7693 · prototype

```
void FPropertyValueIterator::FillStructProperties(const UStruct * Struct,FPropertyValueStackEntry & Entry)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248700)

Комментарий исходника

```
Fills the Entry.ValueArray with all relevant properties found in Struct
```

<a id="sym-1261415"></a>

## FPropertyValueIterator::NextValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7699 · prototype

```
bool FPropertyValueIterator::NextValue(EPropertyValueIteratorFlags RecursionFlags)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248702)

Комментарий исходника

```
Goes to the next Property/value pair.
Returns false on a match or out of properties, true when iteration should continue
```

<a id="sym-1261416"></a>

## FPropertyValueIterator::IterateToNext

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7702 · prototype

```
void FPropertyValueIterator::IterateToNext()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248703)

Комментарий исходника

```
Iterates to next property being checked for or until reaching the end of the structure
```

<a id="sym-1261417"></a>

## TPropertyValueIterator::TPropertyValueIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7720 · function

```
TPropertyValueIterator::TPropertyValueIterator(const UStruct * InStruct,const void * InStructValue,EPropertyValueIteratorFlags InRecursionFlags=EPropertyValueIteratorFlags::FullRecursion,EFieldIteratorFlags::DeprecatedPropertyFlags InDeprecatedPropertyFlags=EFieldIteratorFlags::IncludeDeprecated)
```

AST · строки 7720–7725

```
7723 Инициализирует — : FPropertyValueIterator(T::StaticClass(), InStruct, InStructValue, InRecursionFlags, InDeprecatedPropertyFlags)
7724 Пустое тело функции.
```

<a id="sym-1261418"></a>

## TPropertyValueIterator::TPropertyValueIterator

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7728 · prototype

```
TPropertyValueIterator::TPropertyValueIterator()
```

Явное объявление · строки 7728–7728

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1261419"></a>

## TPropertyValueIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7731 · function

```
UE_FORCEINLINE_HINT const PairType & TPropertyValueIterator::operator *() const
```

Границы Ctags · строки 7731–7734

```
7733 Возвращает (const PairType&)FPropertyValueIterator::operator*()
```

<a id="sym-1261420"></a>

## TPropertyValueIterator::operator ->

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7736 · function

```
UE_FORCEINLINE_HINT const PairType * TPropertyValueIterator::operator ->() const
```

AST · строки 7736–7739

```
7738 Возвращает (const PairType*)FPropertyValueIterator::operator->()
```

<a id="sym-1261421"></a>

## TPropertyValueIterator::Key

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7742 · function

```
UE_FORCEINLINE_HINT const T * TPropertyValueIterator::Key() const
```

AST · строки 7742–7745

```
7744 Возвращает (*this)->Key
```

<a id="sym-1261422"></a>

## TPropertyValueRange::TPropertyValueRange

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7760 · function

```
TPropertyValueRange::TPropertyValueRange(const UStruct * InStruct,const void * InStructValue,EPropertyValueIteratorFlags InRecursionFlags=EPropertyValueIteratorFlags::FullRecursion,EFieldIteratorFlags::DeprecatedPropertyFlags InDeprecatedPropertyFlags=EFieldIteratorFlags::IncludeDeprecated)
```

AST · строки 7760–7765

```
7763 Инициализирует — : Begin(InStruct, InStructValue, InRecursionFlags, InDeprecatedPropertyFlags)
7764 Пустое тело функции.
```

<a id="sym-1261423"></a>

## begin

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7767 · function

```
TPropertyValueIterator<T> begin(const TPropertyValueRange & Range)
```

AST · строки 7767–7767

```
7767 Возвращает Range.Begin
```

<a id="sym-1261424"></a>

## end

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7768 · function

```
TPropertyValueIterator<T> end(const TPropertyValueRange & Range)
```

AST · строки 7768–7768

```
7768 Возвращает TPropertyValueIterator<T>()
```

<a id="sym-1261425"></a>

## UObject::IsBasedOnArchetype

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 7776 · function

```
bool UObject::IsBasedOnArchetype(const UObject * const SomeObject) const
```

AST · строки 7776–7791

```
7778 Вызывает checkfSlow(this, TEXT("IsBasedOnArchetype() is called on a null pointer. Fix the call site."))
7779 Если ( SomeObject != this )
7781   Цикл — for ( UObject* Template = GetArchetype(); Template; Template = Template->GetArchetype() )
7783     Если ( SomeObject == Template )
7785       Возвращает true
7790 Возвращает false
```

<a id="sym-1261426"></a>

## UProperty::UProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 47 · prototype

```
UProperty::UProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1247.md#sym-1246031)

Комментарий исходника

```
Constructors.
```

<a id="sym-1261427"></a>

## UProperty::UProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 48 · prototype

```
UProperty::UProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246032)

<a id="sym-1261428"></a>

## UProperty::UProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 49 · prototype

```
UProperty::UProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246033)

<a id="sym-1261429"></a>

## UProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 52 · prototype

```
void UProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246034)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261430"></a>

## UProperty::GetOwnerProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 58 · function

```
UProperty * UProperty::GetOwnerProperty()
```

AST · строки 58–66

```
60 Объявляет — UProperty* Result=this;
61 Цикл — for (UProperty* PropBase = dynamic_cast<UProperty*>(GetOuter()); PropBase; PropBase = dynamic_cast<UProperty*>(PropBase->GetOuter()))
63   Записывает в Result значение PropBase
65 Возвращает Result
```

<a id="sym-1261431"></a>

## UProperty::GetOwnerProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 68 · function

```
const UProperty * UProperty::GetOwnerProperty() const
```

AST · строки 68–76

```
70 Объявляет — const UProperty* Result = this;
71 Цикл — for (UProperty* PropBase = dynamic_cast<UProperty*>(GetOuter()); PropBase; PropBase = dynamic_cast<UProperty*>(PropBase->GetOuter()))
73   Записывает в Result значение PropBase
75 Возвращает Result
```

<a id="sym-1261432"></a>

## UProperty::HasAnyPropertyFlags

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 78 · function

```
UE_FORCEINLINE_HINT bool UProperty::HasAnyPropertyFlags(uint64 FlagsToCheck) const
```

AST · строки 78–81

```
80 Возвращает (PropertyFlags & FlagsToCheck) != 0 || FlagsToCheck == CPF_AllFlags
```

<a id="sym-1261433"></a>

## UProperty::HasAllPropertyFlags

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 92 · function

```
UE_FORCEINLINE_HINT bool UProperty::HasAllPropertyFlags(uint64 FlagsToCheck) const
```

AST · строки 92–95

```
94 Возвращает ((PropertyFlags & FlagsToCheck) == FlagsToCheck)
```

<a id="sym-1261434"></a>

## UProperty::IsEditorOnlyProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 104 · function

```
UE_FORCEINLINE_HINT bool UProperty::IsEditorOnlyProperty() const
```

AST · строки 104–107

```
106 Возвращает (PropertyFlags & CPF_DevelopmentAssets) != 0
```

<a id="sym-1261435"></a>

## UProperty::ContainerVoidPtrToValuePtrInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 111 · function

```
void * UProperty::ContainerVoidPtrToValuePtrInternal(void * ContainerPtr,int32 ArrayIndex) const
```

AST · строки 111–123

```
113 Вызывает check(ArrayIndex < ArrayDim)
114 Вызывает check(ContainerPtr)
116 Если (0)
119   Вызывает check(!Cast<UClass>(GetOuter()))
122 Возвращает (uint8*)ContainerPtr + Offset_Internal + ElementSize * ArrayIndex
```

<a id="sym-1261436"></a>

## UProperty::ContainerUObjectPtrToValuePtrInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 125 · function

```
void * UProperty::ContainerUObjectPtrToValuePtrInternal(UObject * ContainerPtr,int32 ArrayIndex) const
```

AST · строки 125–150

```
127 Вызывает check(ArrayIndex < ArrayDim)
128 Вызывает check(ContainerPtr)
132 Вызывает check(((UObject*)ContainerPtr)->IsValidLowLevel())
133 Вызывает check(((UObject*)ContainerPtr)->GetClass() != NULL)
134 Вызывает check(GetOuter()->IsA(UClass::StaticClass()))
137 Вызывает checkf(((UObject*)ContainerPtr)->IsA((UClass*)GetOuter()), TEXT("'%s' is of class '%s' however property '%s' belongs to class '%s'") , *((UObject*)ContainerPtr)->GetName() , *((UObject*)ContainerPtr)->GetClass()->GetName() , *GetName() , *((UClass*)GetOuter())->GetName())
143 Если (0)
146   Вызывает check(!GetOuter()->IsA(UClass::StaticClass()))
149 Возвращает (uint8*)ContainerPtr + Offset_Internal + ElementSize * ArrayIndex
```

<a id="sym-1261437"></a>

## UProperty::ContainerPtrToValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 155 · function

```
UE_FORCEINLINE_HINT ValueType * UProperty::ContainerPtrToValuePtr(UObject * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 155–158

```
157 Возвращает (ValueType*)ContainerUObjectPtrToValuePtrInternal(ContainerPtr, ArrayIndex)
```

<a id="sym-1261438"></a>

## UProperty::ContainerPtrToValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 160 · function

```
UE_FORCEINLINE_HINT ValueType * UProperty::ContainerPtrToValuePtr(void * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 160–163

```
162 Возвращает (ValueType*)ContainerVoidPtrToValuePtrInternal(ContainerPtr, ArrayIndex)
```

<a id="sym-1261439"></a>

## UProperty::ContainerPtrToValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 165 · function

```
UE_FORCEINLINE_HINT ValueType const * UProperty::ContainerPtrToValuePtr(UObject const * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 165–168

```
167 Возвращает ContainerPtrToValuePtr<ValueType>((UObject*)ContainerPtr, ArrayIndex)
```

<a id="sym-1261440"></a>

## UProperty::ContainerPtrToValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 170 · function

```
UE_FORCEINLINE_HINT ValueType const * UProperty::ContainerPtrToValuePtr(void const * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 170–173

```
172 Возвращает ContainerPtrToValuePtr<ValueType>((void*)ContainerPtr, ArrayIndex)
```

<a id="sym-1261441"></a>

## UProperty::GetAssociatedFField

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 179 · prototype

```
FField * UProperty::GetAssociatedFField()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246035)

<a id="sym-1261442"></a>

## UProperty::SetAssociatedFField

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 180 · prototype

```
void UProperty::SetAssociatedFField(FField * InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246036)

<a id="sym-1261443"></a>

## UNumericProperty::UNumericProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 190 · function

```
UNumericProperty::UNumericProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 190–193

```
191 Инициализирует — : Super(ObjectInitializer)
192 Пустое тело функции.
```

<a id="sym-1261444"></a>

## UNumericProperty::UNumericProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 195 · function

```
UNumericProperty::UNumericProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 195–197

```
196 Инициализирует — : UProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
197 Пустое тело функции.
```

<a id="sym-1261445"></a>

## UNumericProperty::UNumericProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 199 · function

```
UNumericProperty::UNumericProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 199–201

```
200 Инициализирует — : UProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags )
201 Пустое тело функции.
```

<a id="sym-1261446"></a>

## UByteProperty::UByteProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 215 · function

```
UByteProperty::UByteProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 215–218

```
216 Инициализирует — : Super(ObjectInitializer)
217 Пустое тело функции.
```

<a id="sym-1261447"></a>

## UByteProperty::UByteProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 220 · function

```
UByteProperty::UByteProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UEnum * InEnum=nullptr)
```

AST · строки 220–224

```
221 Инициализирует — : UNumericProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags) , Enum(InEnum)
223 Пустое тело функции.
```

<a id="sym-1261448"></a>

## UByteProperty::UByteProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 226 · function

```
UByteProperty::UByteProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UEnum * InEnum=nullptr)
```

AST · строки 226–230

```
227 Инициализирует — : UNumericProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags) , Enum( InEnum )
229 Пустое тело функции.
```

<a id="sym-1261449"></a>

## UByteProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 233 · prototype

```
void UByteProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246049)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1261450"></a>

## UInt8Property::UInt8Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 243 · function

```
UInt8Property::UInt8Property(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 243–246

```
244 Инициализирует — : Super(ObjectInitializer)
245 Пустое тело функции.
```

<a id="sym-1261451"></a>

## UInt8Property::UInt8Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 248 · function

```
UInt8Property::UInt8Property(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 248–251

```
249 Инициализирует — : UNumericProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
250 Пустое тело функции.
```

<a id="sym-1261452"></a>

## UInt8Property::UInt8Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 253 · function

```
UInt8Property::UInt8Property(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 253–256

```
254 Инициализирует — : UNumericProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags)
255 Пустое тело функции.
```

<a id="sym-1261453"></a>

## UInt16Property::UInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 265 · function

```
UInt16Property::UInt16Property(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 265–268

```
266 Инициализирует — : Super(ObjectInitializer)
267 Пустое тело функции.
```

<a id="sym-1261454"></a>

## UInt16Property::UInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 270 · function

```
UInt16Property::UInt16Property(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 270–273

```
271 Инициализирует — : UNumericProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
272 Пустое тело функции.
```

<a id="sym-1261455"></a>

## UInt16Property::UInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 275 · function

```
UInt16Property::UInt16Property(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 275–278

```
276 Инициализирует — : UNumericProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags)
277 Пустое тело функции.
```

<a id="sym-1261456"></a>

## UIntProperty::UIntProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 287 · function

```
UIntProperty::UIntProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 287–290

```
288 Инициализирует — : Super(ObjectInitializer)
289 Пустое тело функции.
```

<a id="sym-1261457"></a>

## UIntProperty::UIntProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 292 · function

```
UIntProperty::UIntProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 292–295

```
293 Инициализирует — : UNumericProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
294 Пустое тело функции.
```

<a id="sym-1261458"></a>

## UIntProperty::UIntProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 297 · function

```
UIntProperty::UIntProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 297–300

```
298 Инициализирует — : UNumericProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags)
299 Пустое тело функции.
```

<a id="sym-1261459"></a>

## UInt64Property::UInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 309 · function

```
UInt64Property::UInt64Property(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 309–312

```
310 Инициализирует — : Super(ObjectInitializer)
311 Пустое тело функции.
```

<a id="sym-1261460"></a>

## UInt64Property::UInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 314 · function

```
UInt64Property::UInt64Property(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 314–317

```
315 Инициализирует — : UNumericProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
316 Пустое тело функции.
```

<a id="sym-1261461"></a>

## UInt64Property::UInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 319 · function

```
UInt64Property::UInt64Property(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 319–322

```
320 Инициализирует — : UNumericProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags )
321 Пустое тело функции.
```

<a id="sym-1261462"></a>

## UUInt16Property::UUInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 331 · function

```
UUInt16Property::UUInt16Property(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 331–334

```
332 Инициализирует — : Super(ObjectInitializer)
333 Пустое тело функции.
```

<a id="sym-1261463"></a>

## UUInt16Property::UUInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 336 · function

```
UUInt16Property::UUInt16Property(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 336–339

```
337 Инициализирует — : UNumericProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
338 Пустое тело функции.
```

<a id="sym-1261464"></a>

## UUInt16Property::UUInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 341 · function

```
UUInt16Property::UUInt16Property(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 341–344

```
342 Инициализирует — : UNumericProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags )
343 Пустое тело функции.
```

<a id="sym-1261465"></a>

## UUInt32Property::UUInt32Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 353 · function

```
UUInt32Property::UUInt32Property(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 353–356

```
354 Инициализирует — : Super(ObjectInitializer)
355 Пустое тело функции.
```

<a id="sym-1261466"></a>

## UUInt32Property::UUInt32Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 358 · function

```
UUInt32Property::UUInt32Property(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 358–361

```
359 Инициализирует — : UNumericProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags )
360 Пустое тело функции.
```

<a id="sym-1261467"></a>

## UUInt64Property::UUInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 370 · function

```
UUInt64Property::UUInt64Property(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 370–373

```
371 Инициализирует — : Super(ObjectInitializer)
372 Пустое тело функции.
```

<a id="sym-1261468"></a>

## UUInt64Property::UUInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 375 · function

```
UUInt64Property::UUInt64Property(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 375–378

```
376 Инициализирует — : UNumericProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
377 Пустое тело функции.
```

<a id="sym-1261469"></a>

## UUInt64Property::UUInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 380 · function

```
UUInt64Property::UUInt64Property(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 380–383

```
381 Инициализирует — : UNumericProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags )
382 Пустое тело функции.
```

<a id="sym-1261470"></a>

## UFloatProperty::UFloatProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 392 · function

```
UFloatProperty::UFloatProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 392–395

```
393 Инициализирует — : Super(ObjectInitializer)
394 Пустое тело функции.
```

<a id="sym-1261471"></a>

## UFloatProperty::UFloatProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 397 · function

```
UFloatProperty::UFloatProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 397–400

```
398 Инициализирует — : UNumericProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
399 Пустое тело функции.
```

<a id="sym-1261472"></a>

## UFloatProperty::UFloatProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 402 · function

```
UFloatProperty::UFloatProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 402–405

```
403 Инициализирует — : UNumericProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags )
404 Пустое тело функции.
```

<a id="sym-1261473"></a>

## UDoubleProperty::UDoubleProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 414 · function

```
UDoubleProperty::UDoubleProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 414–417

```
415 Инициализирует — : Super(ObjectInitializer)
416 Пустое тело функции.
```

<a id="sym-1261474"></a>

## UDoubleProperty::UDoubleProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 419 · function

```
UDoubleProperty::UDoubleProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 419–422

```
420 Инициализирует — : UNumericProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
421 Пустое тело функции.
```

<a id="sym-1261475"></a>

## UDoubleProperty::UDoubleProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 424 · function

```
UDoubleProperty::UDoubleProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 424–427

```
425 Инициализирует — : UNumericProperty(ObjectInitializer, EC_CppProperty, InOffset, InFlags)
426 Пустое тело функции.
```

<a id="sym-1261476"></a>

## UBoolProperty::UBoolProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 447 · prototype

```
UBoolProperty::UBoolProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1247.md#sym-1246044)

<a id="sym-1261477"></a>

## UBoolProperty::UBoolProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 460 · prototype

```
UBoolProperty::UBoolProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,uint32 InBitMask,uint32 InElementSize,bool bIsNativeBool)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246045)

Комментарий исходника

```
Constructor.

@param ECppProperty Unused.
@param InOffset Offset of the property.
@param InCategory Category of the property.
@param InFlags Property flags.
@param InBitMask Bitmask of the bitfield this property represents.
@param InElementSize Sizeof of the boolean type this property represents.
@param bIsNativeBool true if this property represents C++ bool type.
```

<a id="sym-1261478"></a>

## UBoolProperty::UBoolProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 474 · prototype

```
UBoolProperty::UBoolProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,uint32 InBitMask,uint32 InElementSize,bool bIsNativeBool)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246046)

Комментарий исходника

```
Constructor.

@param ObjectInitializer Properties.
@param ECppProperty Unused.
@param InOffset Offset of the property.
@param InCategory Category of the property.
@param InFlags Property flags.
@param InBitMask Bitmask of the bitfield this property represents.
@param InElementSize Sizeof of the boolean type this property represents.
@param bIsNativeBool true if this property represents C++ bool type.
```

<a id="sym-1261479"></a>

## UBoolProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 477 · prototype

```
void UBoolProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246048)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1261480"></a>

## UBoolProperty::SetBoolSize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 487 · prototype

```
void UBoolProperty::SetBoolSize(const uint32 InSize,const bool bIsNativeBool=false,const uint32 InBitMask=0)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246047)

Комментарий исходника

```
Sets the bitfield/bool type and size. 
This function must be called before UBoolProperty can be used.

@param InSize size of the bitfield/bool type.
@param bIsNativeBool true if this property represents C++ bool type.
```

<a id="sym-1261481"></a>

## UBoolProperty::IsNativeBool

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 492 · function

```
UE_FORCEINLINE_HINT bool UBoolProperty::IsNativeBool() const
```

AST · строки 492–495

```
494 Возвращает FieldMask == 0xff
```

<a id="sym-1261482"></a>

## UObjectPropertyBase::UObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 509 · function

```
UObjectPropertyBase::UObjectPropertyBase(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 509–512

```
510 Инициализирует — : Super(ObjectInitializer)
511 Пустое тело функции.
```

<a id="sym-1261483"></a>

## UObjectPropertyBase::UObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 514 · function

```
UObjectPropertyBase::UObjectPropertyBase(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InClass=NULL)
```

AST · строки 514–517

```
515 Инициализирует — : UProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags) , PropertyClass(InClass)
517 Пустое тело функции.
```

<a id="sym-1261484"></a>

## UObjectPropertyBase::UObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 519 · function

```
UObjectPropertyBase::UObjectPropertyBase(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InClass=NULL)
```

AST · строки 519–522

```
520 Инициализирует — : UProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags ) , PropertyClass( InClass )
522 Пустое тело функции.
```

<a id="sym-1261485"></a>

## UObjectPropertyBase::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 525 · prototype

```
void UObjectPropertyBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246042)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261486"></a>

## UObjectPropertyBase::BeginDestroy

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 526 · prototype

```
void UObjectPropertyBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246041)

<a id="sym-1261487"></a>

## UObjectPropertyBase::SetPropertyClass

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 530 · prototype

```
void UObjectPropertyBase::SetPropertyClass(UClass * NewPropertyClass)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246043)

<a id="sym-1261488"></a>

## UObjectPropertyBase::SetPropertyClass

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 532 · function

```
UE_FORCEINLINE_HINT void UObjectPropertyBase::SetPropertyClass(UClass * NewPropertyClass)
```

Выполняет присваивание PropertyClass из NewPropertyClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 532–532

```
532 Записывает в PropertyClass значение NewPropertyClass
```

<a id="sym-1261489"></a>

## UObjectProperty::UObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 542 · function

```
UObjectProperty::UObjectProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 542–545

```
543 Инициализирует — : Super(ObjectInitializer)
544 Пустое тело функции.
```

<a id="sym-1261490"></a>

## UObjectProperty::UObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 547 · function

```
UObjectProperty::UObjectProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InClass)
```

AST · строки 547–550

```
548 Инициализирует — : UObjectPropertyBase(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags, InClass)
549 Пустое тело функции.
```

<a id="sym-1261491"></a>

## UObjectProperty::UObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 552 · function

```
UObjectProperty::UObjectProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InClass)
```

AST · строки 552–555

```
553 Инициализирует — : UObjectPropertyBase(ObjectInitializer, EC_CppProperty, InOffset, InFlags, InClass)
554 Пустое тело функции.
```

<a id="sym-1261492"></a>

## UWeakObjectProperty::UWeakObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 564 · function

```
UWeakObjectProperty::UWeakObjectProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 564–567

```
565 Инициализирует — : Super(ObjectInitializer)
566 Пустое тело функции.
```

<a id="sym-1261493"></a>

## UWeakObjectProperty::UWeakObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 569 · function

```
UWeakObjectProperty::UWeakObjectProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InClass)
```

AST · строки 569–572

```
570 Инициализирует — : UObjectPropertyBase(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags, InClass)
571 Пустое тело функции.
```

<a id="sym-1261494"></a>

## UWeakObjectProperty::UWeakObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 574 · function

```
UWeakObjectProperty::UWeakObjectProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InClass)
```

AST · строки 574–577

```
575 Инициализирует — : UObjectPropertyBase( ObjectInitializer, EC_CppProperty, InOffset, InFlags, InClass )
576 Пустое тело функции.
```

<a id="sym-1261495"></a>

## ULazyObjectProperty::ULazyObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 586 · function

```
ULazyObjectProperty::ULazyObjectProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 586–589

```
587 Инициализирует — : Super(ObjectInitializer)
588 Пустое тело функции.
```

<a id="sym-1261496"></a>

## ULazyObjectProperty::ULazyObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 591 · function

```
ULazyObjectProperty::ULazyObjectProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InClass)
```

AST · строки 591–594

```
592 Инициализирует — : UObjectPropertyBase(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags, InClass)
593 Пустое тело функции.
```

<a id="sym-1261497"></a>

## ULazyObjectProperty::ULazyObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 596 · function

```
ULazyObjectProperty::ULazyObjectProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InClass)
```

AST · строки 596–599

```
597 Инициализирует — : UObjectPropertyBase(ObjectInitializer, EC_CppProperty, InOffset, InFlags, InClass)
598 Пустое тело функции.
```

<a id="sym-1261498"></a>

## USoftObjectProperty::USoftObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 608 · function

```
USoftObjectProperty::USoftObjectProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 608–611

```
609 Инициализирует — : Super(ObjectInitializer)
610 Пустое тело функции.
```

<a id="sym-1261499"></a>

## USoftObjectProperty::USoftObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 613 · function

```
USoftObjectProperty::USoftObjectProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InClass)
```

AST · строки 613–615

```
614 Инициализирует — : UObjectPropertyBase(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags, InClass)
615 Пустое тело функции.
```

<a id="sym-1261500"></a>

## USoftObjectProperty::USoftObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 617 · function

```
USoftObjectProperty::USoftObjectProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InClass)
```

AST · строки 617–619

```
618 Инициализирует — : UObjectPropertyBase(ObjectInitializer, EC_CppProperty, InOffset, InFlags, InClass)
619 Пустое тело функции.
```

<a id="sym-1261501"></a>

## UClassProperty::UClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 633 · function

```
UClassProperty::UClassProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 633–636

```
634 Инициализирует — : Super(ObjectInitializer)
635 Пустое тело функции.
```

<a id="sym-1261502"></a>

## UClassProperty::UClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 638 · function

```
UClassProperty::UClassProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InMetaClass,UClass * InClassType)
```

AST · строки 638–642

```
639 Инициализирует — : UObjectProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags, InClassType ? InClassType : UClass::StaticClass()) , MetaClass(InMetaClass)
641 Пустое тело функции.
```

<a id="sym-1261503"></a>

## UClassProperty::UClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 644 · function

```
UClassProperty::UClassProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InMetaClass,UClass * InClassType)
```

AST · строки 644–648

```
645 Инициализирует — : UObjectProperty(ObjectInitializer, EC_CppProperty, InOffset, InFlags, InClassType ? InClassType : UClass::StaticClass()) , MetaClass( InMetaClass )
647 Пустое тело функции.
```

<a id="sym-1261504"></a>

## UClassProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 651 · prototype

```
void UClassProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246051)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261505"></a>

## UClassProperty::BeginDestroy

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 652 · prototype

```
void UClassProperty::BeginDestroy()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246050)

<a id="sym-1261506"></a>

## UClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 665 · prototype

```
void UClassProperty::SetMetaClass(UClass * NewMetaClass)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246052)

<a id="sym-1261507"></a>

## UClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 667 · function

```
UE_FORCEINLINE_HINT void UClassProperty::SetMetaClass(UClass * NewMetaClass)
```

Выполняет присваивание MetaClass из NewMetaClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 667–667

```
667 Записывает в MetaClass значение NewMetaClass
```

<a id="sym-1261508"></a>

## USoftClassProperty::USoftClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 682 · function

```
USoftClassProperty::USoftClassProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 682–685

```
683 Инициализирует — : Super(ObjectInitializer)
684 Пустое тело функции.
```

<a id="sym-1261509"></a>

## USoftClassProperty::USoftClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 687 · function

```
USoftClassProperty::USoftClassProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InMetaClass)
```

AST · строки 687–690

```
688 Инициализирует — : Super(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags, UClass::StaticClass()) , MetaClass(InMetaClass)
690 Пустое тело функции.
```

<a id="sym-1261510"></a>

## USoftClassProperty::USoftClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 692 · function

```
USoftClassProperty::USoftClassProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InMetaClass)
```

AST · строки 692–695

```
693 Инициализирует — : Super(ObjectInitializer, EC_CppProperty, InOffset, InFlags, UClass::StaticClass() ) , MetaClass( InMetaClass )
695 Пустое тело функции.
```

<a id="sym-1261511"></a>

## USoftClassProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 698 · prototype

```
void USoftClassProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246065)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261512"></a>

## USoftClassProperty::BeginDestroy

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 699 · prototype

```
void USoftClassProperty::BeginDestroy()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246064)

<a id="sym-1261513"></a>

## USoftClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 712 · prototype

```
void USoftClassProperty::SetMetaClass(UClass * NewMetaClass)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246066)

<a id="sym-1261514"></a>

## USoftClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 714 · function

```
UE_FORCEINLINE_HINT void USoftClassProperty::SetMetaClass(UClass * NewMetaClass)
```

Выполняет присваивание MetaClass из NewMetaClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 714–714

```
714 Записывает в MetaClass значение NewMetaClass
```

<a id="sym-1261515"></a>

## UInterfaceProperty::UInterfaceProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 729 · function

```
UInterfaceProperty::UInterfaceProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 729–732

```
730 Инициализирует — : Super(ObjectInitializer)
731 Пустое тело функции.
```

<a id="sym-1261516"></a>

## UInterfaceProperty::UInterfaceProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 734 · function

```
UInterfaceProperty::UInterfaceProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InInterfaceClass)
```

AST · строки 734–738

```
735 Инициализирует — : UProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, (InFlags & ~CPF_InterfaceClearMask)) , InterfaceClass(InInterfaceClass)
737 Пустое тело функции.
```

<a id="sym-1261517"></a>

## UInterfaceProperty::UInterfaceProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 740 · function

```
UInterfaceProperty::UInterfaceProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UClass * InInterfaceClass)
```

AST · строки 740–744

```
741 Инициализирует — : UProperty( ObjectInitializer, EC_CppProperty, InOffset, (InFlags & ~CPF_InterfaceClearMask) ) , InterfaceClass( InInterfaceClass )
743 Пустое тело функции.
```

<a id="sym-1261518"></a>

## UInterfaceProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 747 · prototype

```
void UInterfaceProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246056)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261519"></a>

## UInterfaceProperty::BeginDestroy

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 748 · prototype

```
void UInterfaceProperty::BeginDestroy()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246055)

<a id="sym-1261520"></a>

## UInterfaceProperty::SetInterfaceClass

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 761 · prototype

```
void UInterfaceProperty::SetInterfaceClass(UClass * NewInterfaceClass)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246057)

<a id="sym-1261521"></a>

## UInterfaceProperty::SetInterfaceClass

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 763 · function

```
UE_FORCEINLINE_HINT void UInterfaceProperty::SetInterfaceClass(UClass * NewInterfaceClass)
```

Выполняет присваивание InterfaceClass из NewInterfaceClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 763–763

```
763 Записывает в InterfaceClass значение NewInterfaceClass
```

<a id="sym-1261522"></a>

## UNameProperty::UNameProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 773 · function

```
UNameProperty::UNameProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 773–776

```
774 Инициализирует — : Super(ObjectInitializer)
775 Пустое тело функции.
```

<a id="sym-1261523"></a>

## UNameProperty::UNameProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 778 · function

```
UNameProperty::UNameProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 778–781

```
779 Инициализирует — : UProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
780 Пустое тело функции.
```

<a id="sym-1261524"></a>

## UNameProperty::UNameProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 783 · function

```
UNameProperty::UNameProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 783–786

```
784 Инициализирует — : UProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags )
785 Пустое тело функции.
```

<a id="sym-1261525"></a>

## UStrProperty::UStrProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 795 · function

```
UStrProperty::UStrProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 795–798

```
796 Инициализирует — : Super(ObjectInitializer)
797 Пустое тело функции.
```

<a id="sym-1261526"></a>

## UStrProperty::UStrProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 800 · function

```
UStrProperty::UStrProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 800–803

```
801 Инициализирует — : UProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
802 Пустое тело функции.
```

<a id="sym-1261527"></a>

## UStrProperty::UStrProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 805 · function

```
UStrProperty::UStrProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 805–808

```
806 Инициализирует — : UProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags)
807 Пустое тело функции.
```

<a id="sym-1261528"></a>

## UArrayProperty::UArrayProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 822 · function

```
UArrayProperty::UArrayProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 822–825

```
823 Инициализирует — : Super(ObjectInitializer)
824 Пустое тело функции.
```

<a id="sym-1261529"></a>

## UArrayProperty::UArrayProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 827 · function

```
UArrayProperty::UArrayProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 827–830

```
828 Инициализирует — : UProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
829 Пустое тело функции.
```

<a id="sym-1261530"></a>

## UArrayProperty::UArrayProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 832 · function

```
UArrayProperty::UArrayProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 832–835

```
833 Инициализирует — : UProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags)
834 Пустое тело функции.
```

<a id="sym-1261531"></a>

## UArrayProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 838 · prototype

```
void UArrayProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246040)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261532"></a>

## UMapProperty::UMapProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 856 · function

```
UMapProperty::UMapProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 856–859

```
857 Инициализирует — : Super(ObjectInitializer)
858 Пустое тело функции.
```

<a id="sym-1261533"></a>

## UMapProperty::UMapProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 860 · prototype

```
UMapProperty::UMapProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246058)

<a id="sym-1261534"></a>

## UMapProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 863 · prototype

```
void UMapProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246059)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261535"></a>

## USetProperty::USetProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 879 · function

```
USetProperty::USetProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 879–882

```
880 Инициализирует — : Super(ObjectInitializer)
881 Пустое тело функции.
```

<a id="sym-1261536"></a>

## USetProperty::USetProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 883 · prototype

```
USetProperty::USetProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246062)

<a id="sym-1261537"></a>

## USetProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 886 · prototype

```
void USetProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246063)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261538"></a>

## UStructProperty::UStructProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 901 · function

```
UStructProperty::UStructProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 901–904

```
902 Инициализирует — : Super(ObjectInitializer)
903 Пустое тело функции.
```

<a id="sym-1261539"></a>

## UStructProperty::UStructProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 905 · prototype

```
UStructProperty::UStructProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246068)

<a id="sym-1261540"></a>

## UStructProperty::UStructProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 906 · prototype

```
UStructProperty::UStructProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246069)

<a id="sym-1261541"></a>

## UStructProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 909 · prototype

```
void UStructProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246070)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261542"></a>

## UDelegateProperty::UDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 924 · function

```
UDelegateProperty::UDelegateProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 924–927

```
925 Инициализирует — : Super(ObjectInitializer)
926 Пустое тело функции.
```

<a id="sym-1261543"></a>

## UDelegateProperty::UDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 929 · function

```
UDelegateProperty::UDelegateProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UFunction * InSignatureFunction=NULL)
```

AST · строки 929–933

```
930 Инициализирует — : UProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags) , SignatureFunction(InSignatureFunction)
932 Пустое тело функции.
```

<a id="sym-1261544"></a>

## UDelegateProperty::UDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 935 · function

```
UDelegateProperty::UDelegateProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UFunction * InSignatureFunction=NULL)
```

AST · строки 935–939

```
936 Инициализирует — : UProperty( ObjectInitializer, EC_CppProperty, InOffset, InFlags) , SignatureFunction(InSignatureFunction)
938 Пустое тело функции.
```

<a id="sym-1261545"></a>

## UDelegateProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 942 · prototype

```
void UDelegateProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246053)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261546"></a>

## UDelegateProperty::BeginDestroy

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 943 · prototype

```
void UDelegateProperty::BeginDestroy()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246054)

<a id="sym-1261547"></a>

## UMulticastDelegateProperty::UMulticastDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 958 · function

```
UMulticastDelegateProperty::UMulticastDelegateProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 958–961

```
959 Инициализирует — : Super(ObjectInitializer)
960 Пустое тело функции.
```

<a id="sym-1261548"></a>

## UMulticastDelegateProperty::UMulticastDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 963 · function

```
UMulticastDelegateProperty::UMulticastDelegateProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UFunction * InSignatureFunction=nullptr)
```

AST · строки 963–967

```
964 Инициализирует — : UProperty(ObjectInitializer, EC_CppProperty, InOffset, InFlags) , SignatureFunction(InSignatureFunction)
966 Пустое тело функции.
```

<a id="sym-1261549"></a>

## UMulticastDelegateProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 970 · prototype

```
void UMulticastDelegateProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246060)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261550"></a>

## UMulticastDelegateProperty::BeginDestroy

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 971 · prototype

```
void UMulticastDelegateProperty::BeginDestroy()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246061)

<a id="sym-1261551"></a>

## UMulticastInlineDelegateProperty::UMulticastInlineDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 981 · function

```
UMulticastInlineDelegateProperty::UMulticastInlineDelegateProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 981–984

```
982 Инициализирует — : Super(ObjectInitializer)
983 Пустое тело функции.
```

<a id="sym-1261552"></a>

## UMulticastInlineDelegateProperty::UMulticastInlineDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 986 · function

```
UMulticastInlineDelegateProperty::UMulticastInlineDelegateProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UFunction * InSignatureFunction=nullptr)
```

AST · строки 986–989

```
987 Инициализирует — : UMulticastDelegateProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags, InSignatureFunction)
988 Пустое тело функции.
```

<a id="sym-1261553"></a>

## UMulticastInlineDelegateProperty::UMulticastInlineDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 991 · function

```
UMulticastInlineDelegateProperty::UMulticastInlineDelegateProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UFunction * InSignatureFunction=nullptr)
```

AST · строки 991–994

```
992 Инициализирует — : UMulticastDelegateProperty(ObjectInitializer, EC_CppProperty, InOffset, InFlags, InSignatureFunction)
993 Пустое тело функции.
```

<a id="sym-1261554"></a>

## UMulticastSparseDelegateProperty::UMulticastSparseDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 1004 · function

```
UMulticastSparseDelegateProperty::UMulticastSparseDelegateProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 1004–1007

```
1005 Инициализирует — : Super(ObjectInitializer)
1006 Пустое тело функции.
```

<a id="sym-1261555"></a>

## UMulticastSparseDelegateProperty::UMulticastSparseDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 1009 · function

```
UMulticastSparseDelegateProperty::UMulticastSparseDelegateProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UFunction * InSignatureFunction=nullptr)
```

AST · строки 1009–1012

```
1010 Инициализирует — : UMulticastDelegateProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags, InSignatureFunction)
1011 Пустое тело функции.
```

<a id="sym-1261556"></a>

## UMulticastSparseDelegateProperty::UMulticastSparseDelegateProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 1014 · function

```
UMulticastSparseDelegateProperty::UMulticastSparseDelegateProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UFunction * InSignatureFunction=nullptr)
```

AST · строки 1014–1017

```
1015 Инициализирует — : UMulticastDelegateProperty(ObjectInitializer, EC_CppProperty, InOffset, InFlags, InSignatureFunction)
1016 Пустое тело функции.
```

<a id="sym-1261557"></a>

## UEnumProperty::UEnumProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 1027 · function

```
UEnumProperty::UEnumProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 1027–1030

```
1028 Инициализирует — : Super(ObjectInitializer)
1029 Пустое тело функции.
```

<a id="sym-1261558"></a>

## UEnumProperty::UEnumProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 1031 · prototype

```
UEnumProperty::UEnumProperty(const FObjectInitializer & ObjectInitializer,UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246037)

<a id="sym-1261559"></a>

## UEnumProperty::UEnumProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 1032 · prototype

```
UEnumProperty::UEnumProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246038)

<a id="sym-1261560"></a>

## UEnumProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 1035 · prototype

```
void UEnumProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246039)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261561"></a>

## UTextProperty::UTextProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 1051 · function

```
UTextProperty::UTextProperty(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 1051–1054

```
1052 Инициализирует — : UProperty(ObjectInitializer)
1053 Пустое тело функции.
```

<a id="sym-1261562"></a>

## UTextProperty::UTextProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 1056 · function

```
UTextProperty::UTextProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 1056–1059

```
1057 Инициализирует — : UProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags)
1058 Пустое тело функции.
```

<a id="sym-1261563"></a>

## UTextProperty::UTextProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealTypePrivate.h, строка 1061 · function

```
UTextProperty::UTextProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 1061–1064

```
1062 Инициализирует — : UProperty(ObjectInitializer, EC_CppProperty, InOffset, InFlags)
1063 Пустое тело функции.
```

<a id="sym-1261564"></a>

## FVerseClassProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 12 · prototype

```
FVerseClassProperty::DECLARE_FIELD_API(FVerseClassProperty,FClassProperty,CASTCLASS_None,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1261565"></a>

## FVerseClassProperty::FVerseClassProperty

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 22 · prototype

```
UE_API FVerseClassProperty::FVerseClassProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261566"></a>

## FVerseClassProperty::FVerseClassProperty

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 29 · prototype

```
UE_API FVerseClassProperty::FVerseClassProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseClassPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248707)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1261567"></a>

## FVerseClassProperty::FVerseClassProperty

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 32 · function

```
FVerseClassProperty::FVerseClassProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UClass> InPropertyClass,UE::CodeGen::ConstInit::TObjectRefParam<UClass> InMetaClass,bool bInRequiresConcrete,bool bInRequiresCastable)
```

AST · строки 32–43

```
39 Инициализирует — : Super(InBaseParams, InPropertyClass, InMetaClass) , bRequiresConcrete(bInRequiresConcrete) , bRequiresCastable(bInRequiresCastable)
42 Пустое тело функции.
```

<a id="sym-1261568"></a>

## FVerseClassProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 47 · prototype

```
UE_API void FVerseClassProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248708)

Комментарий исходника

```
UObject interface
```

<a id="sym-1261569"></a>

## FVerseClassProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 51 · prototype

```
UE_API FString FVerseClassProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248710)

Комментарий исходника

```
UHT interface
```

<a id="sym-1261570"></a>

## FVerseClassProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 55 · prototype

```
UE_API const TCHAR * FVerseClassProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248709)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1261571"></a>

## FVerseClassProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 56 · prototype

```
UE_API void FVerseClassProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248711)

<a id="sym-1261572"></a>

## FVerseClassProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 57 · prototype

```
UE_API bool FVerseClassProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248712)

<a id="sym-1261573"></a>

## FVerseClassProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 59 · prototype

```
UE_API void FVerseClassProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248713)

<a id="sym-1261574"></a>

## FVerseClassProperty::StaticIsClassConcrete

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 63 · prototype

```
UE_API bool FVerseClassProperty::StaticIsClassConcrete(const UClass * Class)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248715)

<a id="sym-1261575"></a>

## FVerseClassProperty::StaticIsClassCastable

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 64 · prototype

```
UE_API bool FVerseClassProperty::StaticIsClassCastable(const UClass * Class)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248716)

<a id="sym-1261576"></a>

## FVerseClassProperty::GetVerseClass

Source/Runtime/CoreUObject/Public/UObject/VerseClassProperty.h, строка 68 · prototype

```
const UVerseClass * FVerseClassProperty::GetVerseClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248714)

Комментарий исходника

```
Searches the class hierarchy for a valid Verse class; covers BP generated classes also.
```

<a id="sym-1261577"></a>

## FVerseStringProperty::FVerseStringProperty

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 24 · function

```
FVerseStringProperty::FVerseStringProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 24–27

```
25 Инициализирует — : Super(InOwner, InName)
26 Пустое тело функции.
```

<a id="sym-1261578"></a>

## FVerseStringProperty::FVerseStringProperty

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 29 · function

```
FVerseStringProperty::FVerseStringProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseStringPropertyParams & Prop)
```

AST · строки 29–32

```
30 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
31 Пустое тело функции.
```

<a id="sym-1261579"></a>

## FVerseStringProperty::FVerseStringProperty

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 35 · function

```
FVerseStringProperty::FVerseStringProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,FProperty * InInner)
```

AST · строки 35–39

```
36 Инициализирует — : Super(InBaseParams) , Inner(InInner)
38 Пустое тело функции.
```

<a id="sym-1261580"></a>

## FVerseStringProperty::~FVerseStringProperty

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 42 · prototype

```
UE_API FVerseStringProperty::~FVerseStringProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1261581"></a>

## FVerseStringProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 45 · prototype

```
UE_API void FVerseStringProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248723)

Комментарий исходника

```
FField interface
```

<a id="sym-1261582"></a>

## FVerseStringProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 46 · prototype

```
UE_API void FVerseStringProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248724)

<a id="sym-1261583"></a>

## FVerseStringProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 47 · prototype

```
UE_API void FVerseStringProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248725)

<a id="sym-1261584"></a>

## FVerseStringProperty::AddCppProperty

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 48 · prototype

```
UE_API void FVerseStringProperty::AddCppProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248726)

<a id="sym-1261585"></a>

## FVerseStringProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 49 · prototype

```
UE_API FField * FVerseStringProperty::GetInnerFieldByName(const FName & InName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248719)

<a id="sym-1261586"></a>

## FVerseStringProperty::GetInnerFields

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 50 · prototype

```
UE_API void FVerseStringProperty::GetInnerFields(TArray<FField * > & OutFields)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248720)

<a id="sym-1261587"></a>

## FVerseStringProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 55 · prototype

```
UE_API void FVerseStringProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248721)

<a id="sym-1261588"></a>

## FVerseStringProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 56 · prototype

```
UE_API const TCHAR * FVerseStringProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248722)

<a id="sym-1261589"></a>

## FVerseStringProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 57 · prototype

```
UE_API uint32 FVerseStringProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248718)

<a id="sym-1261590"></a>

## FVerseStringProperty::LoadTypeName

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 58 · prototype

```
UE_API bool FVerseStringProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248727)

<a id="sym-1261591"></a>

## FVerseStringProperty::SaveTypeName

Source/Runtime/CoreUObject/Public/UObject/VerseStringProperty.h, строка 59 · prototype

```
UE_API void FVerseStringProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248728)

<a id="sym-1261592"></a>

## TPropertyTypeFundamentals::TWriteBarrier::VCell::GetTypeName

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 29 · function

```
const TCHAR * TPropertyTypeFundamentals::TWriteBarrier::VCell::GetTypeName()
```

Возвращает результат TEXT с аргументами "Verse::TWriteBarrier<Verse::VCell>". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TEXT("Verse::TWriteBarrier<Verse::VCell>")
```

<a id="sym-1261593"></a>

## TPropertyTypeFundamentals::TWriteBarrier::VValue::GetTypeName

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 35 · function

```
const TCHAR * TPropertyTypeFundamentals::TWriteBarrier::VValue::GetTypeName()
```

Возвращает результат TEXT с аргументами "Verse::TWriteBarrier<Verse::VValue>". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TEXT("Verse::TWriteBarrier<Verse::VValue>")
```

<a id="sym-1261594"></a>

## TPropertyTypeFundamentals::VRestValue::GetTypeName

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 41 · function

```
const TCHAR * TPropertyTypeFundamentals::VRestValue::GetTypeName()
```

Возвращает результат TEXT с аргументами "Verse::VRestValue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("Verse::VRestValue")
```

<a id="sym-1261595"></a>

## TPropertyTypeFundamentals::VRestValue::GetDefaultPropertyValue

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 47 · function

```
Verse::VRestValue TPropertyTypeFundamentals::VRestValue::GetDefaultPropertyValue()
```

AST · строки 47–52

```
49 Объявляет — Verse::VRestValue Value(0);
50 Вызывает Value.SetNonCellNorPlaceholder(Verse::VValue())
51 Возвращает Value
```

<a id="sym-1261596"></a>

## TPropertyTypeFundamentals::VRestValue::InitializePropertyValue

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 55 · function

```
Verse::VRestValue * TPropertyTypeFundamentals::VRestValue::InitializePropertyValue(void * A)
```

AST · строки 55–60

```
57 Объявляет — Verse::VRestValue* Value = new (A) Verse::VRestValue(0);
58 Вызывает Value->SetNonCellNorPlaceholder(Verse::VValue())
59 Возвращает Value
```

<a id="sym-1261597"></a>

## TFVersePropertyBase::TFVersePropertyBase

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 70 · function

```
TFVersePropertyBase::TFVersePropertyBase(EInternal InInternal,FFieldClass * InClass)
```

AST · строки 70–73

```
71 Инициализирует — : Super(EC_InternalUseOnlyConstructor, InClass)
72 Пустое тело функции.
```

<a id="sym-1261598"></a>

## TFVersePropertyBase::TFVersePropertyBase

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 75 · function

```
TFVersePropertyBase::TFVersePropertyBase(FFieldVariant InOwner,const FName & InName)
```

AST · строки 75–78

```
76 Инициализирует — : Super(InOwner, InName)
77 Пустое тело функции.
```

<a id="sym-1261599"></a>

## TFVersePropertyBase::TFVersePropertyBase

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 80 · function

```
TFVersePropertyBase::TFVersePropertyBase(FFieldVariant InOwner,const UECodeGen_Private::FPropertyParamsBaseWithOffset & Prop)
```

AST · строки 80–83

```
81 Инициализирует — : Super(InOwner, Prop)
82 Пустое тело функции.
```

<a id="sym-1261600"></a>

## TFVersePropertyBase::TFVersePropertyBase

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 86 · function

```
TFVersePropertyBase::TFVersePropertyBase(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 86–89

```
87 Инициализирует — : Super(InBaseParams)
88 Пустое тело функции.
```

<a id="sym-1261601"></a>

## TFVersePropertyBase::TFVersePropertyBase

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 93 · function

```
TFVersePropertyBase::TFVersePropertyBase(UField * InField)
```

AST · строки 93–96

```
94 Инициализирует — : Super(InField)
95 Пустое тело функции.
```

<a id="sym-1261602"></a>

## TFVersePropertyBase::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 100 · prototype

```
FString TFVersePropertyBase::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248756)

Комментарий исходника

```
UHT interface
```

<a id="sym-1261603"></a>

## TFVersePropertyBase::Identical

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 104 · prototype

```
bool TFVersePropertyBase::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248757)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1261604"></a>

## TFVersePropertyBase::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 105 · prototype

```
void TFVersePropertyBase::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248758)

<a id="sym-1261605"></a>

## TFVersePropertyBase::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 106 · prototype

```
void TFVersePropertyBase::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248759)

<a id="sym-1261606"></a>

## TFVersePropertyBase::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 107 · prototype

```
const TCHAR * TFVersePropertyBase::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248760)

<a id="sym-1261607"></a>

## TFVersePropertyBase::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 108 · prototype

```
bool TFVersePropertyBase::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248761)

<a id="sym-1261608"></a>

## TFVersePropertyBase::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 109 · prototype

```
void TFVersePropertyBase::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248762)

<a id="sym-1261609"></a>

## TFVersePropertyBase::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 111 · function

```
bool TFVersePropertyBase::HasIntrusiveUnsetOptionalState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-1261610"></a>

## FVCellProperty::FVCellProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 123 · prototype

```
FVCellProperty::FVCellProperty(FFieldVariant InOwner,const FName & InName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248729)

<a id="sym-1261611"></a>

## FVCellProperty::FVCellProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 130 · prototype

```
FVCellProperty::FVCellProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseCellValuePropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248730)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param Prop Pointer to the compiled in structure describing the property
```

<a id="sym-1261612"></a>

## FVCellProperty::FVCellProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 133 · function

```
FVCellProperty::FVCellProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 133–136

```
134 Инициализирует — : Super(InBaseParams)
135 Пустое тело функции.
```

<a id="sym-1261613"></a>

## FVValueProperty::FVValueProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 148 · prototype

```
FVValueProperty::FVValueProperty(FFieldVariant InOwner,const FName & InName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248731)

<a id="sym-1261614"></a>

## FVValueProperty::FVValueProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 155 · prototype

```
FVValueProperty::FVValueProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseValuePropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248732)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param Prop Pointer to the compiled in structure describing the property
```

<a id="sym-1261615"></a>

## FVValueProperty::FVValueProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 158 · function

```
FVValueProperty::FVValueProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 158–161

```
159 Инициализирует — : Super(InBaseParams)
160 Пустое тело функции.
```

<a id="sym-1261616"></a>

## FVRestValueProperty::FVRestValueProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 181 · prototype

```
FVRestValueProperty::FVRestValueProperty(FFieldVariant InOwner,const FName & InName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248733)

<a id="sym-1261617"></a>

## FVRestValueProperty::FVRestValueProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 188 · prototype

```
FVRestValueProperty::FVRestValueProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseValuePropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248734)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param Prop Pointer to the compiled in structure describing the property
```

<a id="sym-1261618"></a>

## FVRestValueProperty::FVRestValueProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 191 · function

```
FVRestValueProperty::FVRestValueProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 191–194

```
192 Инициализирует — : Super(InBaseParams)
193 Пустое тело функции.
```

<a id="sym-1261619"></a>

## FVRestValueProperty::FVRestValueProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 196 · function

```
FVRestValueProperty::FVRestValueProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,FProperty * InLegacyProperty)
```

AST · строки 196–203

```
197 Инициализирует — : Super(InBaseParams) , LegacyProperty(InLegacyProperty) #if WITH_EDITORONLY_DATA , bNativeRepresentation(false)
202 Пустое тело функции.
```

<a id="sym-1261620"></a>

## FVRestValueProperty::~FVRestValueProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 206 · prototype

```
FVRestValueProperty::~FVRestValueProperty()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248735)

<a id="sym-1261621"></a>

## FVRestValueProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 207 · prototype

```
void FVRestValueProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248736)

<a id="sym-1261622"></a>

## FVRestValueProperty::AddCppProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 208 · prototype

```
void FVRestValueProperty::AddCppProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248737)

<a id="sym-1261623"></a>

## FVRestValueProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 209 · prototype

```
FField * FVRestValueProperty::GetInnerFieldByName(const FName & InName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248738)

<a id="sym-1261624"></a>

## FVRestValueProperty::GetInnerFields

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 210 · prototype

```
void FVRestValueProperty::GetInnerFields(TArray<FField * > & OutFields)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248739)

<a id="sym-1261625"></a>

## FVRestValueProperty::GetVersePropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 215 · prototype

```
NativeType FVRestValueProperty::GetVersePropertyValue_InContainer(const void * Container) const
```

[Разбор связанной реализации](symbols-1264.md#sym-1263510)

Комментарий исходника

```
Defined in VVMNativeConverter.h
TODO(SOL-9134): Consider moving this to FVerseValue so consumers don't need to care about FVRestValueProperty.
```

<a id="sym-1261626"></a>

## FVRestValueProperty::GetOrCreateLegacyProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 217 · prototype

```
FProperty * FVRestValueProperty::GetOrCreateLegacyProperty(Verse::FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248740)

<a id="sym-1261627"></a>

## FVRestValueProperty::AllocateAndInitializeLegacyValue

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 218 · prototype

```
AUTORTFM_DISABLE void * FVRestValueProperty::AllocateAndInitializeLegacyValue(Verse::FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261628"></a>

## FVRestValueProperty::VisitProperties

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 221 · prototype

```
void FVRestValueProperty::VisitProperties(const FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248744)

Комментарий исходника

```
Like FProperty::Visit, but not an override because this can easily cause stack overflows on cycles in unsuspecting callers.
```

<a id="sym-1261629"></a>

## FVRestValueProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 223 · prototype

```
void FVRestValueProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248742)

<a id="sym-1261630"></a>

## FVRestValueProperty::ConvertToVValueLegacy

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 227 · prototype

```
Verse::VValue FVRestValueProperty::ConvertToVValueLegacy(Verse::FAllocationContext Context,const void * Container,FProperty * Property)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248745)

Комментарий исходника

```
For conversion from uncooked BPVM data during deserialization.
```

<a id="sym-1261631"></a>

## FVRestValueProperty::ConvertFromVValueLegacy

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 228 · prototype

```
bool FVRestValueProperty::ConvertFromVValueLegacy(Verse::FAllocationContext Context,void * Container,FProperty * Property,Verse::VValue Value)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248746)

<a id="sym-1261632"></a>

## FVRestValueProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 229 · prototype

```
EConvertFromTypeResult FVRestValueProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248748)

<a id="sym-1261633"></a>

## FVRestValueProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 232 · prototype

```
void FVRestValueProperty::CopyValuesInternal(void * Dest,const void * Src,int32 Count) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248749)

<a id="sym-1261634"></a>

## FVRestValueProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 233 · prototype

```
void FVRestValueProperty::InstanceSubobjects(void * Data,const void * DefaultData,TNotNull<UObject * > Owner,FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248755)

<a id="sym-1261635"></a>

## IsVerseProperty

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 236 · function

```
bool IsVerseProperty(const FProperty * Property)
```

AST · строки 236–239

```
238 Возвращает Property->IsA<FVRestValueProperty>() || Property->IsA<FVValueProperty>() || Property->IsA<FVCellProperty>()
```

<a id="sym-1261636"></a>

## VersePropertyToJSON

Source/Runtime/CoreUObject/Public/UObject/VerseValueProperty.h, строка 241 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> VersePropertyToJSON(Verse::FRunningContext,const FProperty *,const void * Value,TMap<const void *,Verse::EVisitState> & VisitedObjects,Verse::FToJsonCallback,const uint32 RecursionDepth=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261637"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 24 · prototype

```
bool operator ==(const TWeakFieldPtr<LhsType> & Lhs,const TWeakFieldPtr<RhsType> & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261638"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 31 · prototype

```
bool operator ==(const TWeakFieldPtr<LhsType> & Lhs,const RhsType * Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261639"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 38 · prototype

```
bool operator ==(const LhsType * Lhs,const TWeakFieldPtr<RhsType> & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261640"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 46 · prototype

```
bool operator !=(const TWeakFieldPtr<LhsType> & Lhs,const TWeakFieldPtr<RhsType> & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261641"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 53 · prototype

```
bool operator !=(const TWeakFieldPtr<LhsType> & Lhs,const RhsType * Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261642"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 60 · prototype

```
bool operator !=(const LhsType * Lhs,const TWeakFieldPtr<RhsType> & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1261643"></a>

## TWeakFieldPtr::TWeakFieldPtr

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 124 · prototype

```
TWeakFieldPtr::TWeakFieldPtr()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1261644"></a>

## TWeakFieldPtr::TWeakFieldPtr

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 125 · prototype

```
TWeakFieldPtr::TWeakFieldPtr(const TWeakFieldPtr &)
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1261645"></a>

## TWeakFieldPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 126 · prototype

```
TWeakFieldPtr & TWeakFieldPtr::operator =(const TWeakFieldPtr &)
```

Явное объявление · строки 126–126

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1261646"></a>

## TWeakFieldPtr::~TWeakFieldPtr

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 127 · prototype

```
TWeakFieldPtr::~TWeakFieldPtr()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1261647"></a>

## TWeakFieldPtr::TWeakFieldPtr

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 132 · function

```
TWeakFieldPtr::TWeakFieldPtr(TYPE_OF_NULLPTR)
```

AST · строки 132–136

```
133 Инициализирует — : Owner((UObject*)nullptr) , Field()
135 Пустое тело функции.
```

<a id="sym-1261648"></a>

## TWeakFieldPtr::TWeakFieldPtr

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 146 · function

```
TWeakFieldPtr::TWeakFieldPtr(U * InField,EDummy1=Dummy1)
```

AST · строки 146–153

```
147 Инициализирует — : Owner(InField ? InField->GetOwnerUObject() : (UObject*)nullptr) , Field(InField)
152 Операция — static_assert(std::is_convertible_v<T*, const volatile FField*>, "TWeakFieldPtr can only be constructed with FField types");
```

<a id="sym-1261649"></a>

## TWeakFieldPtr::TWeakFieldPtr

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 163 · function

```
TWeakFieldPtr::TWeakFieldPtr(const TWeakFieldPtr<OtherT> & Other)
```

AST · строки 163–170

```
164 Инициализирует — : Owner(Other.Owner) , Field(Other.Field)
169 Операция — static_assert(std::is_convertible_v<T*, const volatile FField*>, "TWeakFieldPtr can only be constructed with FField types");
```

<a id="sym-1261650"></a>

## TWeakFieldPtr::Reset

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 175 · function

```
void TWeakFieldPtr::Reset()
```

AST · строки 175–179

```
177 Вызывает Owner.Reset()
178 Вызывает Field.Reset()
```

<a id="sym-1261651"></a>

## TWeakFieldPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 189 · function

```
void TWeakFieldPtr::operator =(U * InField)
```

AST · строки 189–193

```
191 Записывает в Owner значение InField ? InField->GetOwnerUObject() : (UObject*)nullptr
192 Записывает в Field значение (U*)InField
```

<a id="sym-1261652"></a>

## TWeakFieldPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 203 · function

```
void TWeakFieldPtr::operator =(const TWeakFieldPtr<OtherT> & Other)
```

AST · строки 203–207

```
205 Записывает в Owner значение Other.Owner
206 Записывает в Field значение Other.Field
```

<a id="sym-1261653"></a>

## TWeakFieldPtr::Get

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 214 · function

```
T * TWeakFieldPtr::Get(bool bEvenIfPendingKill) const
```

AST · строки 214–226

```
216 Если (Owner.Get(bEvenIfPendingKill))
218   Возвращает Field.Get()
220 Иначе
223   Вызывает Field.ClearCachedField()
225 Возвращает nullptr
```

<a id="sym-1261654"></a>

## TWeakFieldPtr::Get

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 231 · function

```
T * TWeakFieldPtr::Get() const
```

AST · строки 231–243

```
233 Если (Owner.Get())
235   Возвращает Field.Get()
237 Иначе
240   Вызывает Field.ClearCachedField()
242 Возвращает nullptr
```

<a id="sym-1261655"></a>

## TWeakFieldPtr::GetEvenIfUnreachable

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 246 · function

```
T * TWeakFieldPtr::GetEvenIfUnreachable() const
```

AST · строки 246–258

```
248 Если (Owner.GetEvenIfUnreachable())
250   Возвращает Field.Get()
252 Иначе
255   Вызывает Field.ClearCachedField()
257 Возвращает nullptr
```

<a id="sym-1261656"></a>

## TWeakFieldPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 263 · function

```
UE_FORCEINLINE_HINT T & TWeakFieldPtr::operator *() const
```

Границы Ctags · строки 263–266

```
265 Возвращает *Get()
```

<a id="sym-1261657"></a>

## TWeakFieldPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 271 · function

```
UE_FORCEINLINE_HINT T * TWeakFieldPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает Get()
```

<a id="sym-1261658"></a>

## TWeakFieldPtr::IsValid

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 283 · function

```
UE_FORCEINLINE_HINT bool TWeakFieldPtr::IsValid(bool bEvenIfPendingKill,bool bThreadsafeTest=false) const
```

AST · строки 283–286

```
285 Возвращает Owner.IsValid(bEvenIfPendingKill, bThreadsafeTest) && Field.Get()
```

<a id="sym-1261659"></a>

## TWeakFieldPtr::IsValid

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 292 · function

```
UE_FORCEINLINE_HINT bool TWeakFieldPtr::IsValid() const
```

AST · строки 292–295

```
294 Возвращает Owner.IsValid() && Field.Get()
```

<a id="sym-1261660"></a>

## TWeakFieldPtr::IsStale

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 303 · function

```
UE_FORCEINLINE_HINT bool TWeakFieldPtr::IsStale(bool bIncludingIfPendingKill=false,bool bThreadsafeTest=false) const
```

Возвращает результат Owner.IsStale с аргументами bIncludingIfPendingKill, bThreadsafeTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает Owner.IsStale(bIncludingIfPendingKill, bThreadsafeTest)
```

<a id="sym-1261661"></a>

## TWeakFieldPtr::HasSameIndexAndSerialNumber

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 308 · function

```
UE_FORCEINLINE_HINT bool TWeakFieldPtr::HasSameIndexAndSerialNumber(const TWeakFieldPtr & Other) const
```

Возвращает результат Owner.HasSameIndexAndSerialNumber с аргументами Other.Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает Owner.HasSameIndexAndSerialNumber(Other.Owner)
```

<a id="sym-1261662"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 314 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TWeakFieldPtr & WeakObjectPtr)
```

Возвращает результат GetTypeHash с аргументами WeakObjectPtr.Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает GetTypeHash(WeakObjectPtr.Field)
```

<a id="sym-1261663"></a>

## TWeakFieldPtr::Serialize

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 319 · function

```
void TWeakFieldPtr::Serialize(FArchive & Ar)
```

AST · строки 319–323

```
321 Операция — Ar << Owner
322 Операция — Ar << Field
```

<a id="sym-1261664"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 336 · function

```
UE_FORCEINLINE_HINT bool operator ==(const TWeakFieldPtr<LhsType> & Lhs,const TWeakFieldPtr<RhsType> & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Field и правого операнда Rhs.Field.

AST · строки 336–339

```
338 Возвращает Lhs.Field == Rhs.Field
```

<a id="sym-1261665"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 351 · function

```
UE_FORCEINLINE_HINT bool operator ==(const TWeakFieldPtr<LhsType> & Lhs,const RhsType * Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Field и правого операнда Rhs.

AST · строки 351–354

```
353 Возвращает Lhs.Field == Rhs
```

<a id="sym-1261666"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 366 · function

```
UE_FORCEINLINE_HINT bool operator ==(const LhsType * Lhs,const TWeakFieldPtr<RhsType> & Rhs)
```

Результат определяет оператор == для левого операнда Lhs и правого операнда Rhs.Field.

AST · строки 366–369

```
368 Возвращает Lhs == Rhs.Field
```

<a id="sym-1261667"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 376 · function

```
UE_FORCEINLINE_HINT bool operator ==(const TWeakFieldPtr<LhsType> & Lhs,TYPE_OF_NULLPTR)
```

AST · строки 376–379

```
378 Возвращает !Lhs.Get()
```

<a id="sym-1261668"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 386 · function

```
UE_FORCEINLINE_HINT bool operator ==(TYPE_OF_NULLPTR,const TWeakFieldPtr<RhsType> & Rhs)
```

AST · строки 386–389

```
388 Возвращает !Rhs.Get()
```

<a id="sym-1261669"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 402 · function

```
UE_FORCEINLINE_HINT bool operator !=(const TWeakFieldPtr<LhsType> & Lhs,const TWeakFieldPtr<RhsType> & Rhs)
```

AST · строки 402–405

```
404 Возвращает !(Lhs == Rhs)
```

<a id="sym-1261670"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 417 · function

```
UE_FORCEINLINE_HINT bool operator !=(const TWeakFieldPtr<LhsType> & Lhs,const RhsType * Rhs)
```

AST · строки 417–420

```
419 Возвращает !(Lhs == Rhs)
```

<a id="sym-1261671"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 432 · function

```
UE_FORCEINLINE_HINT bool operator !=(const LhsType * Lhs,const TWeakFieldPtr<RhsType> & Rhs)
```

AST · строки 432–435

```
434 Возвращает !(Lhs == Rhs)
```

<a id="sym-1261672"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 442 · function

```
UE_FORCEINLINE_HINT bool operator !=(const TWeakFieldPtr<LhsType> & Lhs,TYPE_OF_NULLPTR)
```

AST · строки 442–445

```
444 Возвращает !(Lhs == nullptr)
```

<a id="sym-1261673"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 452 · function

```
UE_FORCEINLINE_HINT bool operator !=(TYPE_OF_NULLPTR,const TWeakFieldPtr<RhsType> & Rhs)
```

AST · строки 452–455

```
454 Возвращает !(nullptr == Rhs)
```

<a id="sym-1261674"></a>

## MakeWeakFieldPtr

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 460 · function

```
UE_FORCEINLINE_HINT TWeakFieldPtr<T> MakeWeakFieldPtr(T * Ptr)
```

AST · строки 460–463

```
462 Возвращает TWeakFieldPtr<T>(Ptr)
```

<a id="sym-1261675"></a>

## TWeakFieldPtrMapKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 478 · function

```
UE_FORCEINLINE_HINT bool TWeakFieldPtrMapKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 478–481

```
480 Возвращает A == B
```

<a id="sym-1261676"></a>

## TWeakFieldPtrMapKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 483 · function

```
UE_FORCEINLINE_HINT uint32 TWeakFieldPtrMapKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает GetTypeHash(Key)
```

<a id="sym-1261677"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/WeakFieldPtr.h, строка 490 · function

```
FArchive & operator <<(FArchive & Ar,TWeakFieldPtr<T> & WeakFieldPtr)
```

Границы Ctags · строки 490–494

```
492 Вызывает WeakFieldPtr.Serialize(Ar)
493 Возвращает Ar
```

<a id="sym-1261678"></a>

## TWeakInterfacePtr::TWeakInterfacePtr

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 22 · prototype

```
UE_FORCEINLINE_HINT TWeakInterfacePtr::TWeakInterfacePtr()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1261679"></a>

## TWeakInterfacePtr::TWeakInterfacePtr

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 23 · prototype

```
UE_FORCEINLINE_HINT TWeakInterfacePtr::TWeakInterfacePtr(const TWeakInterfacePtr & Other)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1261680"></a>

## TWeakInterfacePtr::TWeakInterfacePtr

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 24 · prototype

```
UE_FORCEINLINE_HINT TWeakInterfacePtr::TWeakInterfacePtr(TWeakInterfacePtr && Other)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1261681"></a>

## TWeakInterfacePtr::~TWeakInterfacePtr

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 25 · prototype

```
UE_FORCEINLINE_HINT TWeakInterfacePtr::~TWeakInterfacePtr()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1261682"></a>

## TWeakInterfacePtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 26 · prototype

```
UE_FORCEINLINE_HINT TWeakInterfacePtr & TWeakInterfacePtr::operator =(const TWeakInterfacePtr & Other)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1261683"></a>

## TWeakInterfacePtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 27 · prototype

```
UE_FORCEINLINE_HINT TWeakInterfacePtr & TWeakInterfacePtr::operator =(TWeakInterfacePtr && Other)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1261684"></a>

## TWeakInterfacePtr::TWeakInterfacePtr

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 32 · function

```
UE_FORCEINLINE_HINT TWeakInterfacePtr::TWeakInterfacePtr(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 32–35

```
34 Пустое тело функции.
```

<a id="sym-1261685"></a>

## TWeakInterfacePtr::TWeakInterfacePtr

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 45 · function

```
TWeakInterfacePtr::TWeakInterfacePtr(U && Object)
```

AST · строки 45–52

```
47 Записывает в InterfaceInstance значение Cast<T>(ImplicitConv<TCopyQualifiersFromTo_T<U, UObject>*>(Object))
48 Если (InterfaceInstance != nullptr)
50   Записывает в ObjectInstance значение Object
```

<a id="sym-1261686"></a>

## TWeakInterfacePtr::TWeakInterfacePtr

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 58 · function

```
TWeakInterfacePtr::TWeakInterfacePtr(T * Interface)
```

AST · строки 58–65

```
60 Записывает в ObjectInstance значение Cast<UObject>(Interface)
61 Если (ObjectInstance != nullptr)
63   Записывает в InterfaceInstance значение Interface
```

<a id="sym-1261687"></a>

## TWeakInterfacePtr::TWeakInterfacePtr

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 72 · function

```
TWeakInterfacePtr::TWeakInterfacePtr(const TScriptInterface<T> & ScriptInterface)
```

AST · строки 72–76

```
74 Записывает в ObjectInstance значение ScriptInterface.GetObject()
75 Записывает в InterfaceInstance значение ScriptInterface.GetInterface()
```

<a id="sym-1261688"></a>

## TWeakInterfacePtr::Reset

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 81 · function

```
void TWeakInterfacePtr::Reset()
```

AST · строки 81–85

```
83 Записывает в InterfaceInstance значение nullptr
84 Вызывает ObjectInstance.Reset()
```

<a id="sym-1261689"></a>

## TWeakInterfacePtr::IsValid

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 90 · function

```
UE_FORCEINLINE_HINT bool TWeakInterfacePtr::IsValid(bool bEvenIfPendingKill,bool bThreadsafeTest=false) const
```

AST · строки 90–93

```
92 Возвращает InterfaceInstance != nullptr && ObjectInstance.IsValid(bEvenIfPendingKill, bThreadsafeTest)
```

<a id="sym-1261690"></a>

## TWeakInterfacePtr::IsValid

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 98 · function

```
UE_FORCEINLINE_HINT bool TWeakInterfacePtr::IsValid() const
```

AST · строки 98–101

```
100 Возвращает InterfaceInstance != nullptr && ObjectInstance.IsValid()
```

<a id="sym-1261691"></a>

## TWeakInterfacePtr::IsStale

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 106 · function

```
UE_FORCEINLINE_HINT bool TWeakInterfacePtr::IsStale(bool bEvenIfPendingKill=false,bool bThreadsafeTest=false) const
```

AST · строки 106–109

```
108 Возвращает InterfaceInstance != nullptr && ObjectInstance.IsStale(bEvenIfPendingKill, bThreadsafeTest)
```

<a id="sym-1261692"></a>

## TWeakInterfacePtr::Get

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 114 · function

```
UE_FORCEINLINE_HINT T * TWeakInterfacePtr::Get() const
```

AST · строки 114–117

```
116 Возвращает IsValid() ? InterfaceInstance : nullptr
```

<a id="sym-1261693"></a>

## TWeakInterfacePtr::GetObject

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 122 · function

```
UE_FORCEINLINE_HINT UObjectType * TWeakInterfacePtr::GetObject() const
```

Возвращает результат ObjectInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает ObjectInstance.Get()
```

<a id="sym-1261694"></a>

## TWeakInterfacePtr::operator *

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 130 · function

```
T & TWeakInterfacePtr::operator *() const
```

Границы Ctags · строки 130–134

```
132 Вызывает check(IsValid())
133 Возвращает *InterfaceInstance
```

<a id="sym-1261695"></a>

## TWeakInterfacePtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 139 · function

```
T * TWeakInterfacePtr::operator ->() const
```

AST · строки 139–143

```
141 Вызывает check(IsValid())
142 Возвращает InterfaceInstance
```

<a id="sym-1261696"></a>

## TWeakInterfacePtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 148 · function

```
TWeakInterfacePtr<T> & TWeakInterfacePtr::operator =(T * Other)
```

Границы Ctags · строки 148–152

```
150 Записывает в *this значение TWeakInterfacePtr<T>(Other)
151 Возвращает *this
```

<a id="sym-1261697"></a>

## TWeakInterfacePtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 157 · function

```
TWeakInterfacePtr<T> & TWeakInterfacePtr::operator =(const TScriptInterface<T> & Other)
```

Границы Ctags · строки 157–162

```
159 Записывает в ObjectInstance значение Other.GetObject()
160 Записывает в InterfaceInstance значение (T*)Other.GetInterface()
161 Возвращает *this
```

<a id="sym-1261698"></a>

## TWeakInterfacePtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 164 · function

```
UE_FORCEINLINE_HINT bool TWeakInterfacePtr::operator ==(const TWeakInterfacePtr<T> & Other) const
```

Результат определяет оператор == для левого операнда InterfaceInstance и правого операнда Other.InterfaceInstance.

AST · строки 164–167

```
166 Возвращает InterfaceInstance == Other.InterfaceInstance
```

<a id="sym-1261699"></a>

## TWeakInterfacePtr::operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 169 · function

```
UE_FORCEINLINE_HINT bool TWeakInterfacePtr::operator !=(const TWeakInterfacePtr<T> & Other) const
```

Результат определяет оператор != для левого операнда InterfaceInstance и правого операнда Other.InterfaceInstance.

AST · строки 169–172

```
171 Возвращает InterfaceInstance != Other.InterfaceInstance
```

<a id="sym-1261700"></a>

## TWeakInterfacePtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 174 · function

```
FORCENOINLINE bool TWeakInterfacePtr::operator ==(TYPE_OF_NULLPTR) const
```

AST · строки 174–177

```
176 Возвращает !IsValid()
```

<a id="sym-1261701"></a>

## TWeakInterfacePtr::operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 179 · function

```
UE_FORCEINLINE_HINT bool TWeakInterfacePtr::operator !=(TYPE_OF_NULLPTR) const
```

AST · строки 179–182

```
181 Возвращает !(*this == nullptr)
```

<a id="sym-1261702"></a>

## TWeakInterfacePtr::ToScriptInterface

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 184 · function

```
TScriptInterface<T> TWeakInterfacePtr::ToScriptInterface() const
```

AST · строки 184–193

```
186 Объявляет — UObjectType* Object = ObjectInstance.Get();
187 Если (Object)
189   Возвращает TScriptInterface<T>(Object)
192 Возвращает TScriptInterface<T>()
```

<a id="sym-1261703"></a>

## TWeakInterfacePtr::GetWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/WeakInterfacePtr.h, строка 195 · function

```
UE_FORCEINLINE_HINT TWeakObjectPtr<UObjectType> TWeakInterfacePtr::GetWeakObjectPtr() const
```

AST · строки 195–198

```
197 Возвращает ObjectInstance
```

<a id="sym-1261704"></a>

## FWeakObjectPtr::FWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 56 · prototype

```
FWeakObjectPtr::FWeakObjectPtr()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1261705"></a>

## FWeakObjectPtr::FWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 58 · function

```
UE_FORCEINLINE_HINT FWeakObjectPtr::FWeakObjectPtr(TYPE_OF_NULLPTR)
```

AST · строки 58–61

```
60 Пустое тело функции.
```

<a id="sym-1261706"></a>

## FWeakObjectPtr::FWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 64 · function

```
UE_FORCEINLINE_HINT FWeakObjectPtr::FWeakObjectPtr()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Reset()
```

<a id="sym-1261707"></a>

## FWeakObjectPtr::FWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 73 · function

```
UE_FORCEINLINE_HINT FWeakObjectPtr::FWeakObjectPtr(TYPE_OF_NULLPTR)
```

AST · строки 73–76

```
75 Записывает в (*this) значение nullptr
```

<a id="sym-1261708"></a>

## FWeakObjectPtr::FWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 83 · function

```
UE_FORCEINLINE_HINT FWeakObjectPtr::FWeakObjectPtr(FObjectPtr Object)
```

AST · строки 83–86

```
85 Записывает в *this значение Object
```

<a id="sym-1261709"></a>

## FWeakObjectPtr::FWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 87 · function

```
UE_FORCEINLINE_HINT FWeakObjectPtr::FWeakObjectPtr(const UObject * Object)
```

AST · строки 87–90

```
89 Пустое тело функции.
```

<a id="sym-1261710"></a>

## FWeakObjectPtr::FWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 92 · function

```
UE_FORCEINLINE_HINT FWeakObjectPtr::FWeakObjectPtr(TObjectPtr<T> Object)
```

Границы Ctags · строки 92–100

```
94 Пустое тело функции.
```

<a id="sym-1261711"></a>

## FWeakObjectPtr::FWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 106 · prototype

```
FWeakObjectPtr::FWeakObjectPtr(const FWeakObjectPtr & Other)
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1261712"></a>

## FWeakObjectPtr::FWeakObjectPtr

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 109 · function

```
FWeakObjectPtr::FWeakObjectPtr(FRemoteObjectId RemoteId)
```

AST · строки 109–117

```
114 Записывает в ObjectIndex значение 0
115 Записывает в ObjectSerialNumber значение 0
116 Записывает в ObjectRemoteId значение RemoteId
```

<a id="sym-1261713"></a>

## FWeakObjectPtr::Reset

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 123 · function

```
void FWeakObjectPtr::Reset()
```

AST · строки 123–132

```
125 Объявляет — using namespace UE::Core::Private;
127 Записывает в ObjectIndex значение InvalidWeakObjectIndex
128 Записывает в ObjectSerialNumber значение 0
129 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
130   Записывает в ObjectRemoteId значение FRemoteObjectId()
```

<a id="sym-1261714"></a>

## FWeakObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 138 · prototype

```
void FWeakObjectPtr::operator =(FObjectPtr Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248765)

Комментарий исходника

```
Copy from an object pointer
@param Object object to create a weak pointer to
```

<a id="sym-1261715"></a>

## FWeakObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 139 · function

```
UE_FORCEINLINE_HINT void FWeakObjectPtr::operator =(const UObject * Object)
```

AST · строки 139–142

```
141 Записывает в *this значение FObjectPtr(const_cast<UObject*>(Object))
```

<a id="sym-1261716"></a>

## FWeakObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 144 · function

```
UE_FORCEINLINE_HINT void FWeakObjectPtr::operator =(TObjectPtr<T> Object)
```

AST · строки 144–153

```
152 Записывает в *this значение FObjectPtr(Object)
```

<a id="sym-1261717"></a>

## FWeakObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 159 · prototype

```
FWeakObjectPtr & FWeakObjectPtr::operator =(const FWeakObjectPtr & Other)
```

Явное объявление · строки 159–159

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1261718"></a>

## FWeakObjectPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 166 · function

```
bool FWeakObjectPtr::operator ==(const FWeakObjectPtr & Other) const
```

AST с фрагментами · строки 166–175

```
168 Фрагмент с неоднозначным синтаксисом — return
169 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
170   Операция — ObjectRemoteId == Other.ObjectRemoteId || #else (ObjectIndex == Other.ObjectIndex && ObjectSerialNumber == Other.ObjectSerialNumber) || #endif (!IsValid() && !Other.IsValid())
```

<a id="sym-1261719"></a>

## FWeakObjectPtr::operator !=

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 182 · function

```
bool FWeakObjectPtr::operator !=(const FWeakObjectPtr & Other) const
```

AST с фрагментами · строки 182–191

```
184 Фрагмент с неоднозначным синтаксисом — return
185 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
186   Операция — ObjectRemoteId != Other.ObjectRemoteId && #else (ObjectIndex != Other.ObjectIndex || ObjectSerialNumber != Other.ObjectSerialNumber) && #endif (IsValid() || Other.IsValid())
```

<a id="sym-1261720"></a>

## FWeakObjectPtr::HasSameIndexAndSerialNumber

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 198 · function

```
bool FWeakObjectPtr::HasSameIndexAndSerialNumber(const FWeakObjectPtr & Other) const
```

AST · строки 198–205

```
200 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
201   Возвращает ObjectRemoteId == Other.ObjectRemoteId
202   Ветка препроцессора — #else
203     Возвращает ObjectIndex == Other.ObjectIndex && ObjectSerialNumber == Other.ObjectSerialNumber
```

<a id="sym-1261721"></a>

## FWeakObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 212 · prototype

```
class:UObject * FWeakObjectPtr::Get(bool bEvenIfGarbage) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248770)

Комментарий исходника

```
Dereference the weak pointer.
@param bEvenIfGarbage if this is true, Garbage objects are considered valid
@return nullptr if this object is gone or the weak pointer is explicitly null, otherwise a valid uobject pointer
```

<a id="sym-1261722"></a>

## FWeakObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 218 · prototype

```
class:UObject * FWeakObjectPtr::Get() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248769)

Комментарий исходника

```
Dereference the weak pointer. This is an optimized version implying bEvenIfGarbage=false.
@return nullptr if this object is gone or the weak pointer is explicitly null, otherwise a valid uobject pointer
```

<a id="sym-1261723"></a>

## FWeakObjectPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 221 · function

```
UE_REWRITE UObject & FWeakObjectPtr::operator *() const
```

Границы Ctags · строки 221–224

```
223 Возвращает *Get()
```

<a id="sym-1261724"></a>

## FWeakObjectPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 225 · function

```
UE_REWRITE UObject * FWeakObjectPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает Get()
```

<a id="sym-1261725"></a>

## FWeakObjectPtr::GetEvenIfUnreachable

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 231 · prototype

```
class:UObject * FWeakObjectPtr::GetEvenIfUnreachable() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248771)

Комментарий исходника

```
Dereference the weak pointer even if it is marked as Garbage or Unreachable
```

<a id="sym-1261726"></a>

## FWeakObjectPtr::Pin

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 238 · prototype

```
class:TStrongObjectPtr FWeakObjectPtr::Pin(bool bEvenIfGarbage) const
```

Комментарий исходника

```
Get a strong object ptr to the weak pointer.
@param bEvenIfGarbage if this is true, Garbage objects are considered valid
@return TStrongObjectPtr will be invalid if this object is gone or the weak pointer is explicitly null, otherwise a valid TStrongObjectPtr
```

<a id="sym-1261727"></a>

## FWeakObjectPtr::Pin

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 244 · prototype

```
class:TStrongObjectPtr FWeakObjectPtr::Pin() const
```

Комментарий исходника

```
Get a strong object ptr to the weak pointer. This is an optimized version implying bEvenIfGarbage=false.
@return TStrongObjectPtr will be invalid if this object is gone or the weak pointer is explicitly null, otherwise a valid TStrongObjectPtr
```

<a id="sym-1261728"></a>

## FWeakObjectPtr::PinEvenIfUnreachable

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 250 · prototype

```
class:TStrongObjectPtr FWeakObjectPtr::PinEvenIfUnreachable() const
```

Комментарий исходника

```
Get a strong object ptr even if it is marked as Garbage or Unreachable 
@return TStrongObjectPtr will be invalid if this object is gone or the weak pointer is explicitly null, otherwise a valid TStrongObjectPtr
```

<a id="sym-1261729"></a>

## FWeakObjectPtr::TryPin

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 259 · prototype

```
class:TStrongObjectPtr FWeakObjectPtr::TryPin(bool & bOutPinValid,bool bEvenIfGarbage) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248776)

Комментарий исходника

```
Attempt to get a strong object ptr to the weak pointer, but only if garbage collection is not in progress.
@param bEvenIfGarbage if this is true, Garbage objects are considered valid
@param bOutPinValid will be true if the pin attempt was successful, and false if it was blocked by garbage collection
@return TStrongObjectPtr will be invalid if this object is gone or the weak pointer is explicitly null, otherwise a valid TStrongObjectPtr
```

<a id="sym-1261730"></a>

## FWeakObjectPtr::TryPin

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 266 · prototype

```
class:TStrongObjectPtr FWeakObjectPtr::TryPin(bool & bOutPinValid) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248777)

Комментарий исходника

```
Attempt to get a strong object ptr to the weak pointer, but only if garbage collection is not in progress. This is an optimized version implying bEvenIfGarbage=false.
@param bOutPinValid will be true if the pin attempt was successful, and false if it was blocked by garbage collection
@return TStrongObjectPtr will be invalid if this object is gone or the weak pointer is explicitly null, otherwise a valid TStrongObjectPtr
```

<a id="sym-1261731"></a>

## FWeakObjectPtr::TryPinEvenIfUnreachable

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 273 · prototype

```
bool FWeakObjectPtr::TryPinEvenIfUnreachable(class TStrongObjectPtr<UObject> & OutResult) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248778)

Комментарий исходника

```
Attempt to get a strong object ptr even if it is marked as Garbage or Unreachable, but only if garbage collection is not in progress
@param OutResult will be invalid if this object is gone, or the weak pointer is explicitly null, or garbage collection is in progress. Otherwise a valid TStrongObjectPtr
@return  true if garbage collection was not in progress, and OutResult was successfully captured, false if garbage collection was in progress and OutResult was not captured
```

<a id="sym-1261732"></a>

## FWeakObjectPtr::operator bool

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 276 · prototype

```
FWeakObjectPtr::operator bool() const
```

Явное объявление · строки 276–276

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1261733"></a>

## FWeakObjectPtr::IsValid

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 290 · prototype

```
bool FWeakObjectPtr::IsValid(bool bEvenIfGarbage,bool bThreadsafeTest=false) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248766)

Комментарий исходника

```
Test if this points to a live UObject
This should be done only when needed as excess resolution of the underlying pointer can cause performance issues.

@param bEvenIfGarbage if this is true, Garbage objects are considered valid. When false, an object is considered invalid as soon as it is
                      marked for destruction.
@param bThreadsafeTest if true then function will just give you information whether referenced
						UObject is gone forever (return false) or if it is still there (return true, no object flags checked).
						This is required as without it IsValid can return false during the mark phase of the GC
						due to the presence of the Unreachable flag.
@return true if Get() would return a valid non-null pointer
```

<a id="sym-1261734"></a>

## FWeakObjectPtr::IsValid

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 300 · prototype

```
bool FWeakObjectPtr::IsValid() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248767)

Комментарий исходника

```
Test if this points to a live UObject. This is an optimized version implying bEvenIfGarbage=false, bThreadsafeTest=false.
This should be done only when needed as excess resolution of the underlying pointer can cause performance issues.
Note that IsValid can not be used on another thread as it will incorrectly return false during the mark phase of the GC
due to the Unreachable flag being set. (see bThreadsafeTest above)

@return true if Get() would return a valid non-null pointer.
```

<a id="sym-1261735"></a>

## FWeakObjectPtr::IsStale

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 308 · prototype

```
bool FWeakObjectPtr::IsStale(bool bIncludingGarbage=true,bool bThreadsafeTest=false) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248768)

Комментарий исходника

```
Slightly different than !IsValid(), returns true if this used to point to a UObject, but doesn't any more and has not been assigned or reset in the mean time.
@param bIncludingGarbage if this is false, Garbage objects are NOT considered stale
@param bThreadsafeTest set it to true when testing outside of Game Thread. Results in false if WeakObjPtr point to an existing object (no flags checked)
@return true if this used to point at a real object but no longer does.
```

<a id="sym-1261736"></a>

## FWeakObjectPtr::IsExplicitlyNull

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 314 · function

```
bool FWeakObjectPtr::IsExplicitlyNull() const
```

AST · строки 314–326

```
316 Объявляет — using namespace UE::Core::Private;
317 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
318   Возвращает !ObjectRemoteId.IsValid()
319   Ветка препроцессора — #else
320     Ветка препроцессора — #if UE_WEAKOBJECTPTR_ZEROINIT_FIX
321       Возвращает ObjectIndex == InvalidWeakObjectIndex && ObjectSerialNumber == 0
322       Ветка препроцессора — #else
323         Возвращает ObjectIndex == InvalidWeakObjectIndex
```

<a id="sym-1261737"></a>

## FWeakObjectPtr::GetRemoteId

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 332 · function

```
UE_FORCEINLINE_HINT FRemoteObjectId FWeakObjectPtr::GetRemoteId() const
```

AST · строки 332–335

```
334 Возвращает ObjectRemoteId
```

<a id="sym-1261738"></a>

## FWeakObjectPtr::HasSameObject

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 340 · prototype

```
bool FWeakObjectPtr::HasSameObject(const UObject * Other) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248781)

Комментарий исходника

```
Returns true if this weak pointer resolves to the specified object
```

<a id="sym-1261739"></a>

## FWeakObjectPtr::GetResidence

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 345 · function

```
UE_FORCEINLINE_HINT EResidence FWeakObjectPtr::GetResidence() const
```

Возвращает результат UE::RemoteObject::Handle::GetResidence с аргументами ObjectRemoteId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает UE::RemoteObject::Handle::GetResidence(ObjectRemoteId)
```

<a id="sym-1261740"></a>

## FWeakObjectPtr::IsRemote

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 354 · function

```
UE_FORCEINLINE_HINT bool FWeakObjectPtr::IsRemote() const
```

AST · строки 354–357

```
356 Возвращает GetResidence() == EResidence::Remote
```

<a id="sym-1261741"></a>

## FWeakObjectPtr::GetResidence

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 359 · function

```
UE_FORCEINLINE_HINT EResidence FWeakObjectPtr::GetResidence() const
```

AST · строки 359–362

```
361 Возвращает EResidence::Local
```

<a id="sym-1261742"></a>

## FWeakObjectPtr::IsRemote

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 365 · function

```
UE_FORCEINLINE_HINT bool FWeakObjectPtr::IsRemote() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 365–368

```
367 Возвращает false
```

<a id="sym-1261743"></a>

## FWeakObjectPtr::GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 372 · function

```
uint32 FWeakObjectPtr::GetTypeHash() const
```

AST · строки 372–379

```
374 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
375   Возвращает ::GetTypeHash(ObjectRemoteId)
376   Ветка препроцессора — #else
377     Возвращает uint32(ObjectIndex ^ ObjectSerialNumber)
```

<a id="sym-1261744"></a>

## FWeakObjectPtr::Serialize

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 387 · prototype

```
void FWeakObjectPtr::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248780)

Комментарий исходника

```
Weak object pointer serialization.  Weak object pointers only have weak references to objects and
won't serialize the object when gathering references for garbage collection.  So in many cases, you
don't need to bother serializing weak object pointers.  However, serialization is required if you
want to load and save your object.
```

<a id="sym-1261745"></a>

## FWeakObjectPtr::GetObjectIndex_Private

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 390 · function

```
int32 FWeakObjectPtr::GetObjectIndex_Private() const
```

AST · строки 390–400

```
392 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
393   Объявляет — using namespace UE::Core::Private;
394   Если ((ObjectIndex == InvalidWeakObjectIndex) && ObjectRemoteId.IsValid())
396     Вызывает TryResolveRemoteObject()
399 Возвращает ObjectIndex
```

<a id="sym-1261746"></a>

## FWeakObjectPtr::TryResolveRemoteObject

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 406 · prototype

```
FUObjectItem * FWeakObjectPtr::TryResolveRemoteObject() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248782)

<a id="sym-1261747"></a>

## FWeakObjectPtr::CanBeResolved

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 407 · prototype

```
bool FWeakObjectPtr::CanBeResolved(UE::RemoteObject::Handle::ECanResolveObjectBehavior CanResolveObjectBehavior) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248783)

<a id="sym-1261748"></a>

## FWeakObjectPtr::SerialNumbersMatch

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 414 · function

```
bool FWeakObjectPtr::SerialNumbersMatch() const
```

AST · строки 414–426

```
416 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
417   Вызывает checkSlow(ObjectIndex >= 0)
418   Объявляет — FRemoteObjectId ActualId = GUObjectArray.GetRemoteId(ObjectIndex);
419   Возвращает ActualId == ObjectRemoteId
420   Ветка препроцессора — #else
421     Вызывает checkSlow(ObjectSerialNumber > FUObjectArray::START_SERIAL_NUMBER && ObjectIndex >= 0)
422     Объявляет — int32 ActualSerialNumber = GUObjectArray.GetSerialNumber(ObjectIndex);
423     Вызывает checkSlow(!ActualSerialNumber || ActualSerialNumber >= ObjectSerialNumber)
424     Возвращает ActualSerialNumber == ObjectSerialNumber
```

<a id="sym-1261749"></a>

## FWeakObjectPtr::SerialNumbersMatch

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 428 · function

```
bool FWeakObjectPtr::SerialNumbersMatch(FUObjectItem * ObjectItem) const
```

AST · строки 428–440

```
430 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
431   Вызывает checkSlow(ObjectIndex >= 0)
432   Объявляет — FRemoteObjectId ActualId = ObjectItem->GetRemoteId();
433   Возвращает ActualId == ObjectRemoteId
434   Ветка препроцессора — #else
435     Вызывает checkSlow(ObjectSerialNumber > FUObjectArray::START_SERIAL_NUMBER && ObjectIndex >= 0)
436     Объявляет — const int32 ActualSerialNumber = ObjectItem->GetSerialNumber();
437     Вызывает checkSlow(!ActualSerialNumber || ActualSerialNumber >= ObjectSerialNumber)
438     Возвращает ActualSerialNumber == ObjectSerialNumber
```

<a id="sym-1261750"></a>

## FWeakObjectPtr::Internal_GetObjectItem

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 442 · function

```
FUObjectItem * FWeakObjectPtr::Internal_GetObjectItem() const
```

AST · строки 442–505

```
444 Объявляет — using namespace UE::Core::Private;
446 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
447   Если (IsExplicitlyNull())
449     Возвращает nullptr
451   Если (ObjectIndex < 0)
453     Возвращает nullptr
456   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(ObjectIndex);
457   Объявляет — bool bResolved = false;
459   Если (!ObjectItem || ObjectItem->HasAnyFlags(EInternalObjectFlags::Remote))
461     Записывает в ObjectItem значение TryResolveRemoteObject()
462     Если (!ObjectItem)
464       Возвращает nullptr
466     Записывает в bResolved значение true
469   Если (!bResolved && !SerialNumbersMatch(ObjectItem))
471     Записывает в ObjectItem значение TryResolveRemoteObject()
472     Если (!ObjectItem)
474       Возвращает nullptr
477   Возвращает ObjectItem
478   Ветка препроцессора — #else
479     Если (ObjectSerialNumber == 0)
481       Ветка препроцессора — #if UE_WEAKOBJECTPTR_ZEROINIT_FIX
482         Вызывает checkSlow(ObjectIndex == InvalidWeakObjectIndex)
483         Ветка препроцессора — #else
484           Вызывает checkSlow(ObjectIndex == 0 || ObjectIndex == -1)
487       Возвращает nullptr
490     Если (ObjectIndex < 0)
492       Возвращает nullptr
494     Объявляет — FUObjectItem* const ObjectItem = GUObjectArray.IndexToObject(ObjectIndex);
495     Если (!ObjectItem)
497       Возвращает nullptr
499     Если (!SerialNumbersMatch(ObjectItem))
501       Возвращает nullptr
503     Возвращает ObjectItem
```

<a id="sym-1261751"></a>

## FWeakObjectPtr::Internal_IsValid

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 512 · function

```
bool FWeakObjectPtr::Internal_IsValid(bool bEvenIfGarbage,bool bThreadsafeTest) const
```

AST · строки 512–542

```
514 Объявляет — using namespace UE::Core::Private;
516 Если (IsExplicitlyNull())
518   Возвращает false
520 Если (ObjectIndex < 0)
522   Возвращает false
525 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(ObjectIndex);
526 Если (!ObjectItem || !SerialNumbersMatch(ObjectItem))
528   Если (bEvenIfGarbage)
530     Возвращает CanBeResolved(UE::RemoteObject::Handle::ECanResolveObjectBehavior::Default)
532   Иначе
534     Возвращает CanBeResolved(UE::RemoteObject::Handle::ECanResolveObjectBehavior::CannotResolveGarbageObjects)
537 Иначе
537   Если (bThreadsafeTest)
539     Возвращает true
541 Возвращает GUObjectArray.IsValid(ObjectItem, bEvenIfGarbage)
```

<a id="sym-1261752"></a>

## FWeakObjectPtr::Internal_IsValid

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 545 · function

```
bool FWeakObjectPtr::Internal_IsValid(bool bEvenIfGarbage,bool bThreadsafeTest) const
```

AST · строки 545–556

```
547 Объявляет — FUObjectItem* const ObjectItem = Internal_GetObjectItem();
548 Если (bThreadsafeTest)
550   Возвращает (ObjectItem != nullptr)
552 Иначе
554   Возвращает (ObjectItem != nullptr) && GUObjectArray.IsValid(ObjectItem, bEvenIfGarbage)
```

<a id="sym-1261753"></a>

## FWeakObjectPtr::Internal_Get

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 560 · function

```
UObject * FWeakObjectPtr::Internal_Get(bool bEvenIfGarbage) const
```

AST · строки 560–564

```
562 Объявляет — FUObjectItem* const ObjectItem = Internal_GetObjectItem();
563 Возвращает ((ObjectItem != nullptr) && GUObjectArray.IsValid(ObjectItem, bEvenIfGarbage)) ? (UObject*)ObjectItem->GetObject() : nullptr
```

<a id="sym-1261754"></a>

## FWeakObjectPtr::Internal_Pin

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 566 · prototype

```
TStrongObjectPtr<UObject> FWeakObjectPtr::Internal_Pin(bool bEvenIfGarbage) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248775)

<a id="sym-1261755"></a>

## FWeakObjectPtr::Internal_TryPin

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 567 · prototype

```
TStrongObjectPtr<UObject> FWeakObjectPtr::Internal_TryPin(bool & bOutPinValid,bool bEvenIfGarbage) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248779)

<a id="sym-1261756"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/WeakObjectPtr.h, строка 583 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FWeakObjectPtr & WeakObjectPtr)
```

Возвращает результат WeakObjectPtr.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает WeakObjectPtr.GetTypeHash()
```

<a id="sym-1261757"></a>

## Verse::FAbstractVisitor::FReferrerContext::FReferrerContext

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMAbstractVisitorInline.h, строка 16 · function

```
Verse::FAbstractVisitor::FReferrerContext::FReferrerContext(FAbstractVisitor & InVisitor,FReferenceToken InReferrer)
```

Границы Ctags · строки 16–22

```
20 Записывает в Previous значение Visitor.Context
21 Записывает в Visitor.Context значение this
```

<a id="sym-1261758"></a>

## Verse::FAbstractVisitor::FReferrerContext::~FReferrerContext

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMAbstractVisitorInline.h, строка 24 · function

```
Verse::FAbstractVisitor::FReferrerContext::~FReferrerContext()
```

Выполняет присваивание Visitor.Context из Previous. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 24–27

```
26 Записывает в Visitor.Context значение Previous
```

<a id="sym-1261759"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMAbstractVisitorInline.h, строка 30 · function

```
void Verse::FAbstractVisitor::Visit(T & Value,const TCHAR * ElementName)
```

AST · строки 30–34

```
32 Объявляет — using Verse::Visit;
33 Вызывает Visit(*this, Value)
```

<a id="sym-1261760"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMAbstractVisitorInline.h, строка 38 · function

```
void Verse::FAbstractVisitor::Visit(T Begin,T End,const TCHAR * ElementName)
```

AST · строки 38–45

```
40 Цикл — for (; Begin != End; ++Begin)
42   Объявляет — auto&& Element = *Begin;
43   Вызывает Visit(Element, TEXT(""))
```

<a id="sym-1261761"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMAbstractVisitorInline.h, строка 49 · function

```
void Verse::FAbstractVisitor::Visit(TArray<ElementType,AllocatorType> & Values,const TCHAR * ElementName)
```

AST · строки 49–52

```
51 Вызывает Visit(Values.begin(), Values.end(), ElementName)
```

<a id="sym-1261762"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMAbstractVisitorInline.h, строка 56 · function

```
void Verse::FAbstractVisitor::Visit(TSet<ElementType,KeyFuncs,Allocator> & Values,const TCHAR * ElementName)
```

AST · строки 56–62

```
58 Перебор — for (ElementType& Value : Values)
60   Вызывает Visit(Value, TEXT(""))
```

<a id="sym-1261763"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMAbstractVisitorInline.h, строка 66 · function

```
void Verse::FAbstractVisitor::Visit(TMap<KeyType,ValueType,SetAllocator,KeyFuncs> & Values,const TCHAR * ElementName)
```

AST · строки 66–73

```
68 Перебор — for (TPair<KeyType, ValueType>& Pair : Values)
70   Вызывает Visit(Pair.Key, TEXT("Key"))
71   Вызывает Visit(Pair.Value, TEXT("Value"))
```

<a id="sym-1261764"></a>

## Verse::VBuffer::SetVValue

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMArrayBaseInline.h, строка 20 · function

```
void Verse::VBuffer::SetVValue(FAllocationContext Context,uint32 Index,VValue Value)
```

AST · строки 20–31

```
22 Вызывает checkSlow(GetArrayType() == EArrayType::VValue)
23 Если (IsTransactional<WriteMode>())
25   Вызывает GetData<TWriteBarrier<VValue>>()[Index].SetTransactionally(Context, Value)
27 Иначе
29   Операция — new (&GetData<TWriteBarrier<VValue>>()[Index]) TWriteBarrier<VValue>(Context, Value)
```

<a id="sym-1261765"></a>

## Verse::VArrayBase::IsInBounds

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMArrayBaseInline.h, строка 33 · function

```
bool Verse::VArrayBase::IsInBounds(uint32 Index) const
```

AST · строки 33–36

```
35 Возвращает Index < Num()
```

<a id="sym-1261766"></a>

## Verse::VArrayBase::IsInBounds

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMArrayBaseInline.h, строка 38 · function

```
bool Verse::VArrayBase::IsInBounds(const VInt & Index,const uint32 Bounds) const
```

AST · строки 38–51

```
40 Если (Index.IsInt64())
42   Объявляет — const int64 IndexInt64 = Index.AsInt64();
43   Возвращает (IndexInt64 >= 0) && (IndexInt64 < Bounds)
45 Иначе
49   Возвращает false
```

<a id="sym-1261767"></a>

## Verse::VArrayBase::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMArrayBaseInline.h, строка 53 · function

```
VValue Verse::VArrayBase::GetValue(uint32 Index)
```

AST · строки 53–70

```
55 Вызывает checkSlow(IsInBounds(Index))
56 Выбор ветви — switch (GetArrayType())
58   Ветка EArrayType::VValue
59     Возвращает GetData<VValue>()[Index].Follow()
60   Ветка EArrayType::Int32
61     Возвращает VValue::FromInt32(GetData<int32>()[Index])
62   Ветка EArrayType::Char8
63     Возвращает VValue::Char(GetData<UTF8CHAR>()[Index])
64   Ветка EArrayType::Char32
65     Возвращает VValue::Char32(GetData<UTF32CHAR>()[Index])
66   Ветка EArrayType::None
67   Ветка default
68     Вызывает V_DIE("Unhandled EArrayType (%u) encountered!", static_cast<uint32>(GetArrayType()))
```

<a id="sym-1261768"></a>

## Verse::VArrayBase::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMArrayBaseInline.h, строка 72 · function

```
const VValue Verse::VArrayBase::GetValue(uint32 Index) const
```

AST · строки 72–89

```
74 Вызывает checkSlow(IsInBounds(Index))
75 Выбор ветви — switch (GetArrayType())
77   Ветка EArrayType::VValue
78     Возвращает GetData<VValue>()[Index].Follow()
79   Ветка EArrayType::Int32
80     Возвращает VValue::FromInt32(GetData<int32>()[Index])
81   Ветка EArrayType::Char8
82     Возвращает VValue::Char(GetData<UTF8CHAR>()[Index])
83   Ветка EArrayType::Char32
84     Возвращает VValue::Char32(GetData<UTF32CHAR>()[Index])
85   Ветка EArrayType::None
86   Ветка default
87     Вызывает V_DIE("Unhandled EArrayType (%u) encountered!", static_cast<uint32>(GetArrayType()))
```

<a id="sym-1261769"></a>

## Verse::VArrayBase::ConvertDataToVValues

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMArrayBaseInline.h, строка 92 · function

```
void Verse::VArrayBase::ConvertDataToVValues(FAllocationContext Context,uint32 NewCapacity)
```

AST · строки 92–110

```
94 Если (GetArrayType() != EArrayType::VValue)
96   Объявляет — uint32 Num = this->Num();
97   Объявляет — VBuffer NewBuffer = VBuffer(Context, Num, NewCapacity, EArrayType::VValue);
98   Цикл — for (uint32 Index = 0; Index < Num; ++Index)
100     Операция — new (&NewBuffer.GetData<TWriteBarrier<VValue>>()[Index]) TWriteBarrier<VValue>(Context, GetValue(Index))
104   Вызывает FMemory::Memzero(NewBuffer.GetData<VValue>() + Num, (NewCapacity - Num) * Verse::ByteLength(EArrayType::VValue))
108   Вызывает SetBufferWithStoreBarrier<WriteMode>(Context, NewBuffer)
```

<a id="sym-1261770"></a>

## Verse::VArrayBase::SetValue

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMArrayBaseInline.h, строка 113 · function

```
void Verse::VArrayBase::SetValue(FAllocationContext Context,uint32 Index,VValue Value)
```

AST · строки 113–146

```
115 Операция — static_assert(WriteMode != EWriteMode::Default, "Use EWriteMode::NonTransactional or EWriteMode::Transactional");
116 Вызывает checkSlow(Index < Capacity())
117 Объявляет — EArrayType ArrayType = GetArrayType();
118 Если (ArrayType == EArrayType::VValue)
120   Вызывает SetVValue<WriteMode>(Context, Index, Value)
122 Иначе
122   Если (ArrayType != DetermineArrayType(Value))
124     Вызывает ConvertDataToVValues<WriteMode>(Context, Capacity())
125     Вызывает SetVValue<WriteMode>(Context, Index, Value)
127   Иначе
129     Выбор ветви — switch (ArrayType)
131       Ветка EArrayType::Int32
132         Вызывает SetInt32<WriteMode>(Index, Value.AsInt32())
133         Выходит из ближайшего цикла или switch — break;
134       Ветка EArrayType::Char8
135         Вызывает SetChar<WriteMode>(Index, Value.AsChar())
136         Выходит из ближайшего цикла или switch — break;
137       Ветка EArrayType::Char32
138         Вызывает SetChar32<WriteMode>(Index, Value.AsChar32())
139         Выходит из ближайшего цикла или switch — break;
140       Ветка EArrayType::VValue
141       Ветка EArrayType::None
142       Ветка default
143         Вызывает V_DIE("Unhandled EArrayType (%u) encountered!", static_cast<uint32>(ArrayType))
```

<a id="sym-1261771"></a>

## Verse::VArrayBase::SetValue

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMArrayBaseInline.h, строка 148 · function

```
void Verse::VArrayBase::SetValue(FAllocationContext Context,uint32 Index,VValue Value)
```

AST · строки 148–151

```
150 Вызывает SetValue<EWriteMode::NonTransactional>(Context, Index, Value)
```

<a id="sym-1261772"></a>

## Verse::VArrayBase::SetValueTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMArrayBaseInline.h, строка 153 · function

```
void Verse::VArrayBase::SetValueTransactionally(FAllocationContext Context,uint32 Index,VValue Value)
```

AST · строки 153–156

```
155 Вызывает SetValue<EWriteMode::Transactional>(Context, Index, Value)
```

<a id="sym-1261773"></a>

## Verse::VArrayBase::SerializeLayoutImpl

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMArrayBaseInline.h, строка 159 · function

```
void Verse::VArrayBase::SerializeLayoutImpl(FAllocationContext Context,TArray * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 159–165

```
161 Если (Visitor.IsLoading())
163   Записывает в This значение &TArray::New(Context)
```

<a id="sym-1261774"></a>

## Verse::FOp::ForEachReg

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMBytecodeInline.h, строка 14 · function

```
void Verse::FOp::ForEachReg(VProcedure & Procedure,FunctionType && Function)
```

AST с фрагментами · строки 14–33

```
16 Выбор ветви — switch (Opcode)
18   Операция — #define VISIT_OP(Name) \ case EOpcode::Name: \ { \ FOp##Name* DerivedOp = static_cast<FOp##Name*>(this); \ DerivedOp->ForEachOperand([&](EOperandRole Role, auto& Operand, const TCHAR* Name) { \ ForEachRegImpl(Procedure, Operand, [&](FRegisterIndex& Register) { \ Function(Role, Register); \ }); \ }); \ break; \ }
30   Вызывает VERSE_ENUM_OPS(VISIT_OP)
31   Операция — #undef VISIT_OP
```

<a id="sym-1261775"></a>

## Verse::FOp::ForEachRegImpl

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMBytecodeInline.h, строка 36 · function

```
void Verse::FOp::ForEachRegImpl(VProcedure &,FRegisterIndex & Register,FunctionType && Function)
```

AST · строки 36–42

```
38 Если (Register.Index != FRegisterIndex::UNINITIALIZED)
40   Вызывает Function(Register)
```

<a id="sym-1261776"></a>

## Verse::FOp::ForEachRegImpl

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMBytecodeInline.h, строка 45 · function

```
void Verse::FOp::ForEachRegImpl(VProcedure &,FValueOperand & Operand,FunctionType && Function)
```

AST · строки 45–51

```
47 Если (Operand.IsRegister() && Operand.AsRegister().Index != FRegisterIndex::UNINITIALIZED)
49   Вызывает Function(Operand.AsRegister())
```

<a id="sym-1261777"></a>

## Verse::FOp::ForEachRegImpl

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMBytecodeInline.h, строка 54 · function

```
void Verse::FOp::ForEachRegImpl(VProcedure &,TWriteBarrier<CellType> &,FunctionType &&)
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1261778"></a>

## Verse::FOp::ForEachRegImpl

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMBytecodeInline.h, строка 59 · function

```
void Verse::FOp::ForEachRegImpl(VProcedure & Procedure,TOperandRange<FValueOperand> ValueOperands,FunctionType && Function)
```

AST · строки 59–69

```
61 Цикл — for (uint32 Index = 0; Index < ValueOperands.Num; ++Index)
63   Объявляет — FValueOperand& Operand = Procedure.GetOperandsBegin()[ValueOperands.Index + Index];
64   Если (Operand.IsRegister() && Operand.AsRegister().Index != FRegisterIndex::UNINITIALIZED)
66     Вызывает Function(Operand.AsRegister())
```

<a id="sym-1261779"></a>

## Verse::FOp::ForEachRegImpl

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMBytecodeInline.h, строка 72 · function

```
void Verse::FOp::ForEachRegImpl(VProcedure &,TOperandRange<TWriteBarrier<CellType>>,FunctionType &&)
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1261780"></a>

## Verse::FOp::ForEachJump

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMBytecodeInline.h, строка 77 · function

```
void Verse::FOp::ForEachJump(VProcedure & Procedure,FunctionType && Function)
```

AST с фрагментами · строки 77–97

```
79 Выбор ветви — switch (Opcode)
81   Операция — #define VISIT_OP(Name) \ case EOpcode::Name: \ { \ static_cast<FOp##Name*>(this)->ForEachJump([&](auto& Label, const TCHAR* Name) { \ ForEachJumpImpl(Procedure, Label, Name, Forward<FunctionType>(Function)); \ }); \ break; \ }
90   Вызывает VERSE_ENUM_OPS(VISIT_OP)
91   Операция — #undef VISIT_OP
93   Ветка default
94     Вызывает V_DIE("Invalid opcode encountered: %u", static_cast<FOpcodeInt>(Opcode))
95     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1261781"></a>

## Verse::FOp::ForEachJumpImpl

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMBytecodeInline.h, строка 100 · function

```
void Verse::FOp::ForEachJumpImpl(VProcedure & Procedure,TOperandRange<FLabelOffset> LabelOffsets,const TCHAR * Name,FunctionType && Function)
```

AST · строки 100–106

```
102 Цикл — for (uint32 I = 0; I < LabelOffsets.Num; ++I)
104   Вызывает Function(Procedure.GetLabelsBegin()[LabelOffsets.Index + I], Name)
```

<a id="sym-1261782"></a>

## Verse::FOp::ForEachJumpImpl

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMBytecodeInline.h, строка 109 · function

```
void Verse::FOp::ForEachJumpImpl(VProcedure &,FLabelOffset & Label,const TCHAR * Name,FunctionType && Function)
```

Передаёт управление Function с аргументами Label, Name. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает Function(Label, Name)
```

<a id="sym-1261783"></a>

## Verse::VCell::GetEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 19 · function

```
VEmergentType * Verse::VCell::GetEmergentType() const
```

Возвращает результат FHeap::EmergentTypeOffsetToPtr с аргументами EmergentTypeOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FHeap::EmergentTypeOffsetToPtr(EmergentTypeOffset)
```

<a id="sym-1261784"></a>

## Verse::VCell::GetCppClassInfo

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 24 · function

```
const VCppClassInfo * Verse::VCell::GetCppClassInfo() const
```

AST · строки 24–27

```
26 Возвращает GetEmergentType()->CppClassInfo
```

<a id="sym-1261785"></a>

## Verse::VCell::AddRef

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 29 · function

```
void Verse::VCell::AddRef(FAccessContext Context)
```

AST · строки 29–32

```
31 Вызывает GlobalStrongCellRegistry.Get()->Add(Context, this)
```

<a id="sym-1261786"></a>

## Verse::VCell::ReleaseRef

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 34 · function

```
void Verse::VCell::ReleaseRef()
```

AST · строки 34–37

```
36 Вызывает GlobalStrongCellRegistry.Get()->Remove(this)
```

<a id="sym-1261787"></a>

## Verse::VCell::IsA

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 40 · function

```
bool Verse::VCell::IsA() const
```

AST · строки 40–44

```
42 Операция — static_assert(std::is_base_of_v<VCell, CastType>);
43 Возвращает GetCppClassInfo()->IsA(&CastType::StaticCppClassInfo)
```

<a id="sym-1261788"></a>

## Verse::VCell::StaticCast

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 47 · function

```
const CastType & Verse::VCell::StaticCast() const
```

Границы Ctags · строки 47–54

```
49 Вызывает checkf(IsA<CastType>(), TEXT("Expected object of type %s, but got object of type %s."), *CastType::StaticCppClassInfo.DebugName(), *DebugName())
53 Возвращает *static_cast<const CastType*>(this)
```

<a id="sym-1261789"></a>

## Verse::VCell::StaticCast

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 57 · function

```
CastType & Verse::VCell::StaticCast()
```

Границы Ctags · строки 57–64

```
59 Вызывает checkf(IsA<CastType>(), TEXT("Expected object of type %s, but got object of type %s."), *CastType::StaticCppClassInfo.DebugName(), *DebugName())
63 Возвращает *static_cast<CastType*>(this)
```

<a id="sym-1261790"></a>

## Verse::VCell::DynamicCast

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 67 · function

```
CastType * Verse::VCell::DynamicCast()
```

AST · строки 67–70

```
69 Возвращает IsA<CastType>() ? static_cast<CastType*>(this) : nullptr
```

<a id="sym-1261791"></a>

## Verse::VCell::DynamicCast

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 73 · function

```
CastType * Verse::VCell::DynamicCast() const
```

AST · строки 73–76

```
75 Возвращает IsA<CastType>() ? static_cast<CastType*>(this) : nullptr
```

<a id="sym-1261792"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 78 · function

```
uint32 Verse::GetTypeHash(VCell & Cell)
```

AST · строки 78–81

```
80 Возвращает Cell.GetEmergentType()->CppClassInfo->GetTypeHash(&Cell)
```

<a id="sym-1261793"></a>

## Verse::VCell::VisitReferencesImpl

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 84 · function

```
void Verse::VCell::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 84–99

```
86 Вызывает Visitor.Visit(GetEmergentType(), TEXT("EmergentType"))
87 Если ((GCData.load(std::memory_order_relaxed) & GCDataIsWeakKeyBit))
89   Объявляет — FWeakKeyMapGuard Guard(FHeapPageHeader::Get(this));
90   Если (FWeakKeyMap* Map = Guard.TryGet())
92     Вызывает Map->Visit(this, Visitor)
94   Иначе
96     Обновляет GCData операцией &= с ~GCDataIsWeakKeyBit
```

<a id="sym-1261794"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMCellInline.h, строка 101 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VHeapValue)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1261795"></a>

## Verse::FEmergentTypesCacheKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 20 · function

```
bool Verse::FEmergentTypesCacheKeyFuncs::Matches(FEmergentTypesCacheKeyFuncs::KeyInitType A,FEmergentTypesCacheKeyFuncs::KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 20–23

```
22 Возвращает A == B
```

<a id="sym-1261796"></a>

## Verse::FEmergentTypesCacheKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 25 · function

```
bool Verse::FEmergentTypesCacheKeyFuncs::Matches(FEmergentTypesCacheKeyFuncs::KeyInitType A,const VUniqueStringSet & B)
```

AST · строки 25–28

```
27 Возвращает *(A.Get()) == B
```

<a id="sym-1261797"></a>

## Verse::FEmergentTypesCacheKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 30 · function

```
uint32 Verse::FEmergentTypesCacheKeyFuncs::GetKeyHash(FEmergentTypesCacheKeyFuncs::KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает GetTypeHash(Key)
```

<a id="sym-1261798"></a>

## Verse::FEmergentTypesCacheKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 35 · function

```
uint32 Verse::FEmergentTypesCacheKeyFuncs::GetKeyHash(const VUniqueStringSet & Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetTypeHash(Key)
```

<a id="sym-1261799"></a>

## Verse::VArchetype::New

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 40 · function

```
VArchetype & Verse::VArchetype::New(FAllocationContext Context,VValue InNextArchetype,const TArray<VEntry> & InEntries)
```

Границы Ctags · строки 40–44

```
42 Объявляет — size_t NumBytes = offsetof(VArchetype, Entries) + InEntries.Num() * sizeof(Entries[0]);
43 Возвращает *new (Context.AllocateFastCell(NumBytes)) VArchetype(Context, InNextArchetype, InEntries)
```

<a id="sym-1261800"></a>

## Verse::VArchetype::VArchetype

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 46 · function

```
Verse::VArchetype::VArchetype(FAllocationContext Context,VValue InNextArchetype,const TArray<VEntry> & InEntries)
```

AST · строки 46–56

```
47 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , NumEntries(InEntries.Num())
50 Вызывает Class.SetNonCellNorPlaceholder(VValue())
51 Вызывает NextArchetype.Set(Context, InNextArchetype)
52 Цикл — for (uint32 Index = 0; Index < NumEntries; ++Index)
54   Операция — new (&Entries[Index]) VEntry(InEntries[Index])
```

<a id="sym-1261801"></a>

## Verse::VArchetype::VArchetype

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 58 · function

```
Verse::VArchetype::VArchetype(FAllocationContext Context,const uint32 InNumEntries)
```

AST · строки 58–66

```
59 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , NumEntries(InNumEntries)
62 Цикл — for (uint32 Index = 0; Index < NumEntries; ++Index)
64   Операция — new (&Entries[Index]) VEntry{}
```

<a id="sym-1261802"></a>

## Verse::VArchetype::VEntry::Constant

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 68 · function

```
VArchetype::VEntry Verse::VArchetype::VEntry::Constant(FAllocationContext Context,VUniqueString & InQualifiedField,VValue InType,VValue InValue)
```

Границы Ctags · строки 68–77

```
70 Вызывает checkSlow(InQualifiedField.AsStringView().Len() > 0)
71 Возвращает { .Name = {Context, InQualifiedField}, .Type = {Context, InType}, .Value = {Context, InValue}, .Flags = EArchetypeEntryFlags::HasDefaultValueExpression, }
```

<a id="sym-1261803"></a>

## Verse::VArchetype::VEntry::Field

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 79 · function

```
VArchetype::VEntry Verse::VArchetype::VEntry::Field(FAllocationContext Context,VUniqueString & InQualifiedField,VValue InType)
```

Границы Ctags · строки 79–88

```
81 Вызывает checkSlow(InQualifiedField.AsStringView().Len() > 0)
82 Возвращает { .Name = {Context, InQualifiedField}, .Type = {Context, InType}, .Value = {}, .Flags = EArchetypeEntryFlags::None, }
```

<a id="sym-1261804"></a>

## Verse::VArchetype::VEntry::InitializedField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 90 · function

```
VArchetype::VEntry Verse::VArchetype::VEntry::InitializedField(FAllocationContext Context,VUniqueString & InQualifiedField,VValue InType)
```

Границы Ctags · строки 90–99

```
92 Вызывает checkSlow(InQualifiedField.AsStringView().Len() > 0)
93 Возвращает { .Name = {Context, InQualifiedField}, .Type = {Context, InType}, .Value = {}, // Uninitialized `VValue` here since the field data is just set by `UnifyField` when the class body procedure runs. .Flags = EArchetypeEntryFlags::HasDefaultValueExpression, }
```

<a id="sym-1261805"></a>

## Verse::VArchetype::VEntry::ObjectField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 101 · function

```
VArchetype::VEntry Verse::VArchetype::VEntry::ObjectField(FAllocationContext Context,VUniqueString & InQualifiedField)
```

Границы Ctags · строки 101–110

```
103 Вызывает checkSlow(InQualifiedField.AsStringView().Len() > 0)
104 Возвращает { .Name = {Context, InQualifiedField}, .Type = {}, .Value = {}, .Flags = EArchetypeEntryFlags::None, }
```

<a id="sym-1261806"></a>

## Verse::VArchetype::VEntry::IsConstant

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 112 · function

```
bool Verse::VArchetype::VEntry::IsConstant() const
```

Границы Ctags · строки 112–115

```
114 Возвращает !Value.Get().IsUninitialized()
```

<a id="sym-1261807"></a>

## Verse::VArchetype::VEntry::IsNativeRepresentation

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 117 · function

```
bool Verse::VArchetype::VEntry::IsNativeRepresentation() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EArchetypeEntryFlags::NativeRepresentation. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 117–120

```
119 Возвращает EnumHasAnyFlags(Flags, EArchetypeEntryFlags::NativeRepresentation)
```

<a id="sym-1261808"></a>

## Verse::VArchetype::VEntry::UseCRCName

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 122 · function

```
bool Verse::VArchetype::VEntry::UseCRCName() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EArchetypeEntryFlags::UseCRCName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–125

```
124 Возвращает EnumHasAnyFlags(Flags, EArchetypeEntryFlags::UseCRCName)
```

<a id="sym-1261809"></a>

## Verse::VArchetype::VEntry::HasDefaultValueExpression

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 127 · function

```
bool Verse::VArchetype::VEntry::HasDefaultValueExpression() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EArchetypeEntryFlags::HasDefaultValueExpression. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 127–132

```
131 Возвращает EnumHasAnyFlags(Flags, EArchetypeEntryFlags::HasDefaultValueExpression)
```

<a id="sym-1261810"></a>

## Verse::VArchetype::VEntry::IsInstanced

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 134 · function

```
bool Verse::VArchetype::VEntry::IsInstanced() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EArchetypeEntryFlags::Instanced. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–137

```
136 Возвращает EnumHasAnyFlags(Flags, EArchetypeEntryFlags::Instanced)
```

<a id="sym-1261811"></a>

## Verse::VArchetype::VEntry::IsPredicts

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 139 · function

```
bool Verse::VArchetype::VEntry::IsPredicts() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EArchetypeEntryFlags::Predicts. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 139–142

```
141 Возвращает EnumHasAnyFlags(Flags, EArchetypeEntryFlags::Predicts)
```

<a id="sym-1261812"></a>

## Verse::VArchetype::VEntry::IsVar

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 144 · function

```
bool Verse::VArchetype::VEntry::IsVar() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EArchetypeEntryFlags::Var. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–147

```
146 Возвращает EnumHasAnyFlags(Flags, EArchetypeEntryFlags::Var)
```

<a id="sym-1261813"></a>

## Verse::VClass::NewNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 150 · function

```
VNativeStruct & Verse::VClass::NewNativeStruct(FAllocationContext Context,CppStructType && Struct)
```

Границы Ctags · строки 150–154

```
152 Объявляет — VEmergentType& EmergentType = GetOrCreateEmergentTypeForNativeStruct(Context);
153 Возвращает VNativeStruct::New(Context, EmergentType, Forward<CppStructType>(Struct))
```

<a id="sym-1261814"></a>

## Verse::VClass::New

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMClassInline.h, строка 156 · function

```
VClass & Verse::VClass::New(FAllocationContext InContext,VPackage * InPackage,VArray * InRelativePath,VArray * InClassName,VArray * InAttributeIndices,VArray * InAttributes,VValue InImportStruct,bool bInNativeBound,EKind InKind,EFlags InFlags,const TArray<VClass * > & InInherited,VArchetype & InArchetype,VProcedure & InConstructor,VProcedure * InBlocks)
```

Границы Ctags · строки 156–188

```
172 Объявляет — const size_t NumBytes = offsetof(VClass, Inherited) + InInherited.Num() * sizeof(Inherited[0]);
173 Возвращает *new (InContext.Allocate(FHeap::DestructorSpace, NumBytes)) VClass( InContext, InPackage, InRelativePath, InClassName, InAttributeIndices, InAttributes, InImportStruct, bInNativeBound, InKind, InFlags, InInherited, InArchetype, InConstructor, InBlocks)
```

<a id="sym-1261815"></a>

## Verse::FNativeFrame::WalkCallstackFrames

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMContextImplInline.h, строка 18 · function

```
void Verse::FNativeFrame::WalkCallstackFrames(const FOp * InPC,VFrame * InFrame,VTask * InTask,VFrameCallback FrameCallback,NativeFrameCallback NativeCallback) const
```

AST · строки 18–49

```
20 Цикл — for (const FNativeFrame* NativeFrame = this; NativeFrame; NativeFrame = NativeFrame->PreviousNativeFrame)
22   Цикл с условием — while (InFrame)
24     Если (InPC != &StopInterpreterSentry)
26       Вызывает FrameCallback(InPC, InFrame)
29     Если (InTask && InFrame == InTask->RootFrame.Get())
32       Записывает в InPC значение InTask->YieldPC
33       Записывает в InFrame значение InTask->YieldFrame.Get()
34       Записывает в InTask значение InTask->YieldTask.Get()
36     Иначе
38       Записывает в InPC значение InFrame->CallerPC
39       Записывает в InFrame значение InFrame->CallerFrame.Get()
43   Вызывает NativeCallback(NativeFrame)
45   Записывает в InPC значение NativeFrame->CallerPC
46   Записывает в InFrame значение NativeFrame->CallerFrame
47   Записывает в InTask значение NativeFrame->Task
```

<a id="sym-1261816"></a>

## Verse::FRunningContext::EnterVM_Internal

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMEnterVMInline.h, строка 26 · function

```
void Verse::FRunningContext::EnterVM_Internal(EEnterVMMode Mode,TFunctor F)
```

AST с фрагментами · строки 26–141

```
28 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
34 Вызывает V_DIE_UNLESS(UE::GC::IsFrankenGCEnabled())
38 Объявляет — FFloatStateSaveRestoreGuard Guard;
40 Объявляет — FContextImpl* Impl = GetImpl();
45 Объявляет — VTaskGroup* PreviousTaskGroup = Impl->CurrentTaskGroup();
46 Если (verse::FContentScopeGuard::IsActive())
48   Объявляет — const TSharedRef<verse::FContentScope>& Scope = verse::FContentScopeGuard::GetActiveScope();
49   Если (!Scope->ShouldExecuteCodeWithThisScope())
52     Завершает вызов без значения
54   Вызывает Impl->SetCurrentTaskGroup(Scope->GetTaskGroup())
57 Операция — ON_SCOPE_EXIT { Impl->SetCurrentTaskGroup(PreviousTaskGroup); }
62 Объявляет — const bool bTopLevel = Impl->_NativeFrame == nullptr;
63 Если (bTopLevel)
67   Вызывает ensure(IsInGameThread() && (!IsInAsyncLoadingThread() || FUObjectThreadContext::Get().IsRoutingPostLoad))
69   Вызывает Impl->StartComputationWatchdog()
72 Объявляет — auto SetupAndRun = [&]() { AutoRTFM::UnreachableIfClosed("#jira SOL-8415"); COREUOBJECT_API extern FOpErr StopInterpreterSentry; if (bTopLevel) { // We need to create a 'root' frame as this call into the interpreter could either come // from the top level or from some C++ that Verse called into higher up the stack. // So, this frame represents that top level C++. This task is meant as a "last resort," // and the interpreter is expected to create a new task in BeginTask instead of using this. // (However, it's valid for the interpreter to just stay in this task and never BeginTask,
			// if we're just running non-task-y code that never uses spawn/sync/race/etc.) VTask* Task = &VTask::New(*this, &StopInterpreterSentry, VFrame::GlobalEmptyFrame.Get(), /*YieldTask*/ nullptr, /*Parent*/ nullptr); VFailureContext* FailureContext = &VFailureContext::New( *this, Task, /*Parent*/ nullptr, *VFrame::GlobalEmptyFrame.Get(), /*IncomingEffectToken*/ {}, /*BatchedRefs*/ nullptr, &StopInterpreterSentry); FNativeFrame NewNativeFrame{ .FailureContext = FailureContext, .Task = Task, .EffectToken = VValue::EffectDoneMarker()}; TGuardValue<FNativeFrame*> NativeFrameGuard(Impl->_NativeFrame, &NewNativeFrame); NewNativeFrame.Start(*this); F(); NewNativeFrame.CommitIfNoAbort(*this); } else if (Mode == EEnterVMMode::NewTransaction) { const FNativeFrame* NativeFrame = GetImpl()->NativeFrame(); VFailureContext* NewFailureContext = &VFailureContext::New( *this, NativeFrame->Task, NativeFrame->FailureContext, *VFrame::GlobalEmptyFrame.Get(), /*IncomingEffectToken*/ {}, /*BatchedRefs*/ nullptr, &StopInterpreterSentry); TGuardValue<VFailureContext*> FailureContextGuard(Impl->_NativeFrame->FailureContext, NewFailureContext); Impl->_NativeFrame->Start(*this); F(); Impl->_NativeFrame->CommitIfNoAbort(*this); } else { F(); } };
126 Если (AutoRTFM::IsTransactional())
128   Вызывает SetupAndRun()
130 Иначе
134   Вызывает AutoRTFM::TransactThenOpen([&] { SetupAndRun(); })
137 Если (bTopLevel)
139   Вызывает Impl->PauseComputationWatchdog()
```

<a id="sym-1261817"></a>

## Verse::FRunningContext::EnterVM_Internal::__anonecb2ae5e0102

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMEnterVMInline.h, строка 72 · function

```
Verse::FRunningContext::EnterVM_Internal::__anonecb2ae5e0102()
```

Лямбда AST с фрагментами · строки 72–124

```
72 Захват лямбды — [&]
73 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
75 Объявляет — COREUOBJECT_API extern FOpErr StopInterpreterSentry;
76 Если (bTopLevel)
84   Объявляет — VTask* Task = &VTask::New(*this, &StopInterpreterSentry, VFrame::GlobalEmptyFrame.Get(), /*YieldTask*/ nullptr, /*Parent*/ nullptr);
85   Объявляет — VFailureContext* FailureContext = &VFailureContext::New( *this, Task, /*Parent*/ nullptr, *VFrame::GlobalEmptyFrame.Get(), /*IncomingEffectToken*/ {}, /*BatchedRefs*/ nullptr, &StopInterpreterSentry);
93   Объявляет — FNativeFrame NewNativeFrame{ .FailureContext = FailureContext, .Task = Task, .EffectToken = VValue::EffectDoneMarker()};
97   Объявляет — TGuardValue<FNativeFrame*> NativeFrameGuard(Impl->_NativeFrame, &NewNativeFrame);
99   Вызывает NewNativeFrame.Start(*this)
100   Вызывает F()
101   Вызывает NewNativeFrame.CommitIfNoAbort(*this)
103 Иначе
103   Если (Mode == EEnterVMMode::NewTransaction)
105     Объявляет — const FNativeFrame* NativeFrame = GetImpl()->NativeFrame();
106     Объявляет — VFailureContext* NewFailureContext = &VFailureContext::New( *this, NativeFrame->Task, NativeFrame->FailureContext, *VFrame::GlobalEmptyFrame.Get(), /*IncomingEffectToken*/ {}, /*BatchedRefs*/ nullptr, &StopInterpreterSentry);
114     Объявляет — TGuardValue<VFailureContext*> FailureContextGuard(Impl->_NativeFrame->FailureContext, NewFailureContext);
116     Вызывает Impl->_NativeFrame->Start(*this)
117     Вызывает F()
118     Вызывает Impl->_NativeFrame->CommitIfNoAbort(*this)
120   Иначе
122     Вызывает F()
```

<a id="sym-1261818"></a>

## Verse::FRunningContext::EnterVM_Internal::__anonecb2ae5e0202

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMEnterVMInline.h, строка 134 · function

```
Verse::FRunningContext::EnterVM_Internal::__anonecb2ae5e0202
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [&]
134 Вызывает SetupAndRun()
```

<a id="sym-1261819"></a>

## Verse::VEnumeration::GetEnumeratorChecked

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMEnumerationInline.h, строка 11 · function

```
VEnumerator & Verse::VEnumeration::GetEnumeratorChecked(int32 IntValue) const
```

Границы Ctags · строки 11–15

```
13 Вызывает V_DIE_UNLESS(IntValue >= 0 && IntValue < int32(NumEnumerators))
14 Возвращает *Enumerators[IntValue].Get()
```

<a id="sym-1261820"></a>

## Verse::VEnumeration::New

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMEnumerationInline.h, строка 17 · function

```
VEnumeration & Verse::VEnumeration::New(FAllocationContext Context,VPackage * Package,VArray * RelativePath,VArray * EnumName,VArray * AttributeIndices,VArray * Attributes,UEnum * ImportEnum,bool bNative,const TArray<VEnumerator * > & Enumerators)
```

Границы Ctags · строки 17–20

```
19 Возвращает *new (Context.AllocateFastCell(sizeof(VEnumeration) + Enumerators.Num() * sizeof(TWriteBarrier<VEnumerator>))) VEnumeration(Context, Package, RelativePath, EnumName, AttributeIndices, Attributes, ImportEnum, bNative, Enumerators)
```

<a id="sym-1261821"></a>

## Verse::IsEmptyContainer

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMEqualInline.h, строка 19 · function

```
bool Verse::IsEmptyContainer(VValue Value)
```

AST · строки 19–30

```
21 Если (VArrayBase* Array = Value.DynamicCast<VArrayBase>())
23   Возвращает Array->Num() == 0
25 Если (VMapBase* Map = Value.DynamicCast<VMapBase>())
27   Возвращает Map->Num() == 0
29 Возвращает false
```

<a id="sym-1261822"></a>

## Verse::VValue::Equal

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMEqualInline.h, строка 33 · function

```
ECompares Verse::VValue::Equal(FAllocationContext Context,VValue Left,VValue Right,HandlePlaceholderFunction HandlePlaceholder)
```

AST · строки 33–90

```
35 Если (Left.IsPlaceholder() || Right.IsPlaceholder())
37   Вызывает HandlePlaceholder(Left, Right)
38   Возвращает ECompares::Eq
40 Если (Left == Right)
42   Возвращает ECompares::Eq
44 Если (Left.IsFloat() && Right.IsFloat())
46   Возвращает Left.AsFloat() == Right.AsFloat() ? ECompares::Eq : ECompares::Neq
48 Если (Left.IsInt())
50   Возвращает VInt::Eq(Context, Left.AsInt(), Right) ? ECompares::Eq : ECompares::Neq
52 Если (Right.IsInt())
54   Возвращает VInt::Eq(Context, Right.AsInt(), Left) ? ECompares::Eq : ECompares::Neq
56 Если (IsEmptyContainer(Left))
58   Возвращает (Right.IsLogic() && !Right.AsBool()) || IsEmptyContainer(Right) ? ECompares::Eq : ECompares::Neq
60 Если (IsEmptyContainer(Right))
62   Возвращает (Left.IsLogic() && !Left.AsBool()) || IsEmptyContainer(Left) ? ECompares::Eq : ECompares::Neq
64 Если (Left.IsLogic() || Right.IsLogic())
66   Возвращает (Left.IsLogic() && Right.IsLogic() && Left.AsBool() == Right.AsBool()) ? ECompares::Eq : ECompares::Neq
68 Если (Left.IsEnumerator() || Right.IsEnumerator())
70   Вызывает checkSlow(Left != Right)
71   Возвращает ECompares::Neq
73 Если (Left.IsCell() && Right.IsCell())
75   Объявляет — VCell* LeftCell = &Left.AsCell();
76   Объявляет — VCell* RightCell = &Right.AsCell();
78   Если (LeftCell->IsA<VOption>())
80     Если (!RightCell->IsA<VOption>())
82       Возвращает ECompares::Neq
84     Возвращает Equal(Context, LeftCell->StaticCast<VOption>().GetValue(), RightCell->StaticCast<VOption>().GetValue(), HandlePlaceholder)
86   Возвращает LeftCell->Equal(Context, RightCell, HandlePlaceholder)
89 Возвращает ECompares::Neq
```

<a id="sym-1261823"></a>

## Verse::VInt::ConvertToFloat

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 15 · function

```
VFloat Verse::VInt::ConvertToFloat() const
```

AST · строки 15–23

```
17 Если (IsInt32())
19   Возвращает VFloat(AsInt32())
22 Возвращает StaticCast<VHeapInt>().ConvertToFloat()
```

<a id="sym-1261824"></a>

## Verse::VInt::Add

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 25 · function

```
VInt Verse::VInt::Add(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 25–36

```
27 Если (Lhs.IsInt32() && Rhs.IsInt32())
29   Объявляет — const int64 Result64 = static_cast<int64>(Lhs.AsInt32()) + static_cast<int64>(Rhs.AsInt32());
30   Возвращает VInt(Context, Result64)
32 Иначе
34   Возвращает VInt::AddSlowPath(Context, Lhs, Rhs)
```

<a id="sym-1261825"></a>

## Verse::VInt::Sub

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 37 · function

```
VInt Verse::VInt::Sub(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 37–48

```
39 Если (Lhs.IsInt32() && Rhs.IsInt32())
41   Объявляет — const int64 Result64 = static_cast<int64>(Lhs.AsInt32()) - static_cast<int64>(Rhs.AsInt32());
42   Возвращает VInt(Context, Result64)
44 Иначе
46   Возвращает VInt::SubSlowPath(Context, Lhs, Rhs)
```

<a id="sym-1261826"></a>

## Verse::VInt::Mul

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 49 · function

```
VInt Verse::VInt::Mul(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 49–60

```
51 Если (Lhs.IsInt32() && Rhs.IsInt32())
53   Объявляет — const int64 Result64 = static_cast<int64>(Lhs.AsInt32()) * static_cast<int64>(Rhs.AsInt32());
54   Возвращает VInt(Context, Result64)
56 Иначе
58   Возвращает VInt::MulSlowPath(Context, Lhs, Rhs)
```

<a id="sym-1261827"></a>

## Verse::VInt::Div

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 61 · function

```
VInt Verse::VInt::Div(FAllocationContext Context,VInt Lhs,VInt Rhs,bool * bOutHasNonZeroRemainder)
```

AST · строки 61–87

```
63 Вызывает checkf(!Rhs.IsZero(), TEXT("Division by 0 is undefined!"))
64 Если (Lhs.IsInt32() && Rhs.IsInt32())
66   Если (Rhs.AsInt32() == -1 && Lhs.AsInt32() == INT32_MIN)
68     Если (bOutHasNonZeroRemainder)
70       Записывает в *bOutHasNonZeroRemainder значение false
72     Возвращает VInt(Context, int64(INT32_MAX) + 1)
74   Объявляет — const int32 Lhs32 = Lhs.AsInt32();
75   Объявляет — const int32 Rhs32 = Rhs.AsInt32();
76   Объявляет — const int32 Result32 = Lhs32 / Rhs32;
77   Если (bOutHasNonZeroRemainder)
79     Записывает в *bOutHasNonZeroRemainder значение (Lhs32 != Rhs32 * Result32)
81   Возвращает VInt(Result32)
83 Иначе
85   Возвращает VInt::DivSlowPath(Context, Lhs, Rhs, bOutHasNonZeroRemainder)
```

<a id="sym-1261828"></a>

## Verse::VInt::Mod

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 88 · function

```
VInt Verse::VInt::Mod(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 88–104

```
90 Вызывает checkf(!Rhs.IsZero(), TEXT("Division by 0 is undefined!"))
91 Если (Lhs.IsInt32() && Rhs.IsInt32())
93   Если (Rhs.AsInt32() == -1 || Rhs.AsInt32() == 1)
95     Возвращает VInt(0)
97   Объявляет — const int32 Result32 = Lhs.AsInt32() % Rhs.AsInt32();
98   Возвращает VInt(Result32)
100 Иначе
102   Возвращает VInt::ModSlowPath(Context, Lhs, Rhs)
```

<a id="sym-1261829"></a>

## Verse::VInt::Neg

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 105 · function

```
VInt Verse::VInt::Neg(FAllocationContext Context,VInt x)
```

AST · строки 105–113

```
107 Если (x.IsInt32())
109   Объявляет — const int64 r64 = static_cast<int64>(x.AsInt32());
110   Возвращает VInt(Context, -r64)
112 Возвращает VInt::NegSlowPath(Context, x)
```

<a id="sym-1261830"></a>

## Verse::VInt::Abs

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 114 · function

```
VInt Verse::VInt::Abs(FAllocationContext Context,VInt x)
```

AST · строки 114–122

```
116 Если (x.IsInt32())
118   Объявляет — const int64 r64 = static_cast<int64>(x.AsInt32());
119   Возвращает VInt(Context, r64 < 0 ? -r64 : r64)
121 Возвращает VInt::AbsSlowPath(Context, x)
```

<a id="sym-1261831"></a>

## Verse::VInt::Eq

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 124 · function

```
bool Verse::VInt::Eq(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 124–134

```
126 Если (Lhs.IsInt32() && Rhs.IsInt32())
128   Возвращает Lhs.AsInt32() == Rhs.AsInt32()
130 Иначе
132   Возвращает VInt::EqSlowPath(Context, Lhs, Rhs)
```

<a id="sym-1261832"></a>

## Verse::VInt::Eq

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 136 · function

```
bool Verse::VInt::Eq(FAllocationContext Context,VInt Lhs,VValue Rhs)
```

AST · строки 136–147

```
138 Если (Rhs.IsInt())
140   Возвращает VInt::Eq(Context, Lhs, Rhs.AsInt())
142 Иначе
142   Если (VRational* RhsRational = Rhs.DynamicCast<VRational>())
144     Возвращает VRational::Eq(Context, *RhsRational, Lhs)
146 Возвращает false
```

<a id="sym-1261833"></a>

## Verse::VInt::Lt

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 149 · function

```
bool Verse::VInt::Lt(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 149–156

```
151 Если (Lhs.IsInt32() && Rhs.IsInt32())
153   Возвращает Lhs.AsInt32() < Rhs.AsInt32()
155 Возвращает VInt::LtSlowPath(Context, Lhs, Rhs)
```

<a id="sym-1261834"></a>

## Verse::VInt::Gt

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 158 · function

```
bool Verse::VInt::Gt(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 158–165

```
160 Если (Lhs.IsInt32() && Rhs.IsInt32())
162   Возвращает Lhs.AsInt32() > Rhs.AsInt32()
164 Возвращает VInt::GtSlowPath(Context, Lhs, Rhs)
```

<a id="sym-1261835"></a>

## Verse::VInt::Lte

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 167 · function

```
bool Verse::VInt::Lte(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 167–174

```
169 Если (Lhs.IsInt32() && Rhs.IsInt32())
171   Возвращает Lhs.AsInt32() <= Rhs.AsInt32()
173 Возвращает VInt::LteSlowPath(Context, Lhs, Rhs)
```

<a id="sym-1261836"></a>

## Verse::VInt::Gte

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 176 · function

```
bool Verse::VInt::Gte(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 176–183

```
178 Если (Lhs.IsInt32() && Rhs.IsInt32())
180   Возвращает Lhs.AsInt32() >= Rhs.AsInt32()
182 Возвращает VInt::GteSlowPath(Context, Lhs, Rhs)
```

<a id="sym-1261837"></a>

## Verse::VInt::AddSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 185 · function

```
VInt Verse::VInt::AddSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 185–201

```
187 Если (Lhs.IsInt64() && Rhs.IsInt64())
189   Объявляет — const int64 Lhs64 = Lhs.AsInt64();
190   Объявляет — const int64 Rhs64 = Rhs.AsInt64();
191   Объявляет — FGuardedInt64 Result = FGuardedInt64(Lhs64) + FGuardedInt64(Rhs64);
192   Если (Result.IsValid())
194     Возвращает VInt(Context, Result.GetChecked())
198 Объявляет — VHeapInt& LhsHeapInt = VInt::AsHeapInt(Context, Lhs);
199 Объявляет — VHeapInt& RhsHeapInt = VInt::AsHeapInt(Context, Rhs);
200 Возвращает VInt(*VHeapInt::Add(Context, LhsHeapInt, RhsHeapInt))
```

<a id="sym-1261838"></a>

## Verse::VInt::SubSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 203 · function

```
VInt Verse::VInt::SubSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 203–218

```
205 Если (Lhs.IsInt64() && Rhs.IsInt64())
207   Объявляет — const int64 Lhs64 = Lhs.AsInt64();
208   Объявляет — const int64 Rhs64 = Rhs.AsInt64();
209   Объявляет — FGuardedInt64 Result = FGuardedInt64(Lhs64) - FGuardedInt64(Rhs64);
210   Если (Result.IsValid())
212     Возвращает VInt(Context, Result.GetChecked())
215 Объявляет — VHeapInt& LhsHeapInt = VInt::AsHeapInt(Context, Lhs);
216 Объявляет — VHeapInt& RhsHeapInt = VInt::AsHeapInt(Context, Rhs);
217 Возвращает VInt(*VHeapInt::Sub(Context, LhsHeapInt, RhsHeapInt))
```

<a id="sym-1261839"></a>

## Verse::VInt::MulSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 220 · function

```
VInt Verse::VInt::MulSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 220–235

```
222 Если (Lhs.IsInt64() && Rhs.IsInt64())
224   Объявляет — const int64 Lhs64 = Lhs.AsInt64();
225   Объявляет — const int64 Rhs64 = Rhs.AsInt64();
226   Объявляет — FGuardedInt64 Result = FGuardedInt64(Lhs64) * FGuardedInt64(Rhs64);
227   Если (Result.IsValid())
229     Возвращает VInt(Context, Result.GetChecked())
232 Объявляет — VHeapInt& LhsHeapInt = VInt::AsHeapInt(Context, Lhs);
233 Объявляет — VHeapInt& RhsHeapInt = VInt::AsHeapInt(Context, Rhs);
234 Возвращает VInt(*VHeapInt::Multiply(Context, LhsHeapInt, RhsHeapInt))
```

<a id="sym-1261840"></a>

## Verse::VInt::DivSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 237 · function

```
VInt Verse::VInt::DivSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs,bool * bOutHasNonZeroRemainder)
```

AST · строки 237–256

```
239 Если (Lhs.IsInt64() && Rhs.IsInt64())
241   Объявляет — const int64 Lhs64 = Lhs.AsInt64();
242   Объявляет — const int64 Rhs64 = Rhs.AsInt64();
243   Объявляет — FGuardedInt64 Result = FGuardedInt64(Lhs64) / FGuardedInt64(Rhs64);
244   Если (Result.IsValid())
246     Если (bOutHasNonZeroRemainder)
248       Записывает в *bOutHasNonZeroRemainder значение (Lhs64 != Rhs64 * Result.GetChecked())
250     Возвращает VInt(Context, Result.GetChecked())
253 Объявляет — VHeapInt& LhsHeapInt = VInt::AsHeapInt(Context, Lhs);
254 Объявляет — VHeapInt& RhsHeapInt = VInt::AsHeapInt(Context, Rhs);
255 Возвращает VInt(*VHeapInt::Divide(Context, LhsHeapInt, RhsHeapInt, bOutHasNonZeroRemainder))
```

<a id="sym-1261841"></a>

## Verse::VInt::ModSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 258 · function

```
VInt Verse::VInt::ModSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 258–273

```
260 Если (Lhs.IsInt64() && Rhs.IsInt64())
262   Объявляет — const int64 Lhs64 = Lhs.AsInt64();
263   Объявляет — const int64 Rhs64 = Rhs.AsInt64();
264   Объявляет — FGuardedInt64 Result = FGuardedInt64(Lhs64) % FGuardedInt64(Rhs64);
265   Если (Result.IsValid())
267     Возвращает VInt(Context, Result.GetChecked())
270 Объявляет — VHeapInt& LhsHeapInt = VInt::AsHeapInt(Context, Lhs);
271 Объявляет — VHeapInt& RhsHeapInt = VInt::AsHeapInt(Context, Rhs);
272 Возвращает VInt(*VHeapInt::Modulo(Context, LhsHeapInt, RhsHeapInt))
```

<a id="sym-1261842"></a>

## Verse::VInt::EqSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 275 · function

```
bool Verse::VInt::EqSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 275–286

```
277 Если (Lhs.IsInt32() || Rhs.IsInt32())
279   Возвращает false
283 Объявляет — VHeapInt& LhsHeapInt = VInt::AsHeapInt(FAllocationContext(Context), Lhs);
284 Объявляет — VHeapInt& RhsHeapInt = VInt::AsHeapInt(FAllocationContext(Context), Rhs);
285 Возвращает VHeapInt::Equals(LhsHeapInt, RhsHeapInt)
```

<a id="sym-1261843"></a>

## Verse::VInt::NegSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 288 · function

```
VInt Verse::VInt::NegSlowPath(FAllocationContext Context,VInt N)
```

AST · строки 288–292

```
290 Объявляет — VHeapInt& NHeap = N.StaticCast<VHeapInt>();
291 Возвращает VInt(*VHeapInt::UnaryMinus(Context, NHeap))
```

<a id="sym-1261844"></a>

## Verse::VInt::AbsSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 294 · function

```
VInt Verse::VInt::AbsSlowPath(FAllocationContext Context,VInt N)
```

AST · строки 294–298

```
296 Объявляет — VHeapInt& NHeap = N.StaticCast<VHeapInt>();
297 Возвращает VInt(NHeap.GetSign() ? *VHeapInt::UnaryMinus(Context, NHeap) : NHeap)
```

<a id="sym-1261845"></a>

## Verse::VInt::LtSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 300 · function

```
bool Verse::VInt::LtSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 300–305

```
302 Объявляет — VHeapInt& LhsHeap = VInt::AsHeapInt(Context, Lhs);
303 Объявляет — VHeapInt& RhsHeap = VInt::AsHeapInt(Context, Rhs);
304 Возвращает VHeapInt::Compare(LhsHeap, RhsHeap) == VHeapInt::ComparisonResult::LessThan
```

<a id="sym-1261846"></a>

## Verse::VInt::GtSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 307 · function

```
bool Verse::VInt::GtSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 307–312

```
309 Объявляет — VHeapInt& LhsHeap = VInt::AsHeapInt(Context, Lhs);
310 Объявляет — VHeapInt& RhsHeap = VInt::AsHeapInt(Context, Rhs);
311 Возвращает VHeapInt::Compare(LhsHeap, RhsHeap) == VHeapInt::ComparisonResult::GreaterThan
```

<a id="sym-1261847"></a>

## Verse::VInt::LteSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 314 · function

```
bool Verse::VInt::LteSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 314–320

```
316 Объявляет — VHeapInt& LhsHeap = VInt::AsHeapInt(Context, Lhs);
317 Объявляет — VHeapInt& RhsHeap = VInt::AsHeapInt(Context, Rhs);
318 Объявляет — const VHeapInt::ComparisonResult Result = VHeapInt::Compare(LhsHeap, RhsHeap);
319 Возвращает Result == VHeapInt::ComparisonResult::LessThan || Result == VHeapInt::ComparisonResult::Equal
```

<a id="sym-1261848"></a>

## Verse::VInt::GteSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 322 · function

```
bool Verse::VInt::GteSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

AST · строки 322–328

```
324 Объявляет — VHeapInt& LhsHeap = VInt::AsHeapInt(Context, Lhs);
325 Объявляет — VHeapInt& RhsHeap = VInt::AsHeapInt(Context, Rhs);
326 Объявляет — const VHeapInt::ComparisonResult Result = VHeapInt::Compare(LhsHeap, RhsHeap);
327 Возвращает Result == VHeapInt::ComparisonResult::GreaterThan || Result == VHeapInt::ComparisonResult::Equal
```

<a id="sym-1261849"></a>

## Verse::VInt::AsHeapInt

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 330 · function

```
VHeapInt & Verse::VInt::AsHeapInt(FAllocationContext Context,VInt N)
```

Границы Ctags · строки 330–335

```
332 Возвращает N.IsInt32() ? VHeapInt::FromInt64(Context, N.AsInt32()) : N.StaticCast<VHeapInt>()
```

<a id="sym-1261850"></a>

## Verse::VInt::IsInt64

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 337 · function

```
bool Verse::VInt::IsInt64() const
```

AST · строки 337–348

```
339 Если (IsInt32())
341   Возвращает true
343 Если (VHeapInt* HeapInt = DynamicCast<VHeapInt>())
345   Возвращает HeapInt->IsInt64()
347 Возвращает false
```

<a id="sym-1261851"></a>

## Verse::VInt::AsInt64

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 350 · function

```
int64 Verse::VInt::AsInt64() const
```

AST · строки 350–361

```
352 Если (IsInt32())
354   Возвращает static_cast<int64>(AsInt32())
356 Иначе
358   Вызывает checkSlow(IsInt64())
359   Возвращает StaticCast<VHeapInt>().AsInt64()
```

<a id="sym-1261852"></a>

## Verse::VInt::IsUint32

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 363 · function

```
bool Verse::VInt::IsUint32() const
```

AST · строки 363–372

```
365 Если (IsInt64())
367   Объявляет — int64 I64 = AsInt64();
368   Возвращает I64 >= 0 && static_cast<uint64>(I64) <= static_cast<uint64>(std::numeric_limits<uint32>::max())
371 Возвращает false
```

<a id="sym-1261853"></a>

## Verse::VInt::AsUint32

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 374 · function

```
uint32 Verse::VInt::AsUint32() const
```

AST · строки 374–378

```
376 Вызывает checkSlow(IsUint32())
377 Возвращает static_cast<uint32>(AsInt64())
```

<a id="sym-1261854"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMIntInline.h, строка 380 · function

```
AUTORTFM_OPEN uint32 Verse::GetTypeHash(VInt Int)
```

AST · строки 380–391

```
382 Если (Int.IsInt32())
384   Возвращает ::GetTypeHash(Int.AsInt32())
386 Если (Int.IsInt64())
388   Возвращает ::GetTypeHash(Int.AsInt64())
390 Возвращает GetTypeHash(Int.StaticCast<VHeapInt>())
```

<a id="sym-1261855"></a>

## Verse::VMapBase::Add

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMapInline.h, строка 19 · function

```
void Verse::VMapBase::Add(FAllocationContext Context,VValue Key,VValue Value)
```

AST · строки 19–26

```
21 Вызывает check(Capacity > 0)
22 Объявляет — FCellUniqueLock Lock(Mutex);
24 Объявляет — uint32 KeyHash = GetTypeHash(Key);
25 Вызывает AddWithoutLocking(Context, KeyHash, Key, Value)
```

<a id="sym-1261856"></a>

## Verse::VMapBase::AddTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMapInline.h, строка 28 · function

```
void Verse::VMapBase::AddTransactionally(FAllocationContext Context,VValue Key,VValue Value)
```

AST · строки 28–36

```
30 Вызывает check(Capacity > 0)
31 Объявляет — FCellUniqueLock Lock(Mutex);
33 Объявляет — uint32 KeyHash = GetTypeHash(Key);
34 Объявляет — bool bTransactional = true;
35 Вызывает AddWithoutLocking(Context, KeyHash, Key, Value, bTransactional)
```

<a id="sym-1261857"></a>

## Verse::VMapBase::VMapBase

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMapInline.h, строка 38 · function

```
Verse::VMapBase::VMapBase(FAllocationContext Context,uint32 InitialCapacity,VEmergentType * Type)
```

AST · строки 38–47

```
39 Инициализирует — : VHeapValue(Context, Type) , NumElements(0) , Capacity(0)
43 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
45 Вызывает SetIsDeeplyMutable()
46 Вызывает Reserve(Context, InitialCapacity)
```

<a id="sym-1261858"></a>

## Verse::VMapBase::VMapBase

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMapInline.h, строка 50 · function

```
Verse::VMapBase::VMapBase(FAllocationContext Context,uint32 MaxNumEntries,const GetEntryByIndex & GetEntry,VEmergentType * Type)
```

AST · строки 50–101

```
51 Инициализирует — : VHeapValue(Context, Type) , NumElements(0) , Capacity(0)
55 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
57 Вызывает SetIsDeeplyMutable()
58 Вызывает Reserve(Context, MaxNumEntries * 2)
65 Цикл — for (uint32 Index = 0; Index < MaxNumEntries; ++Index)
67   Объявляет — TPair<VValue, VValue> Pair = GetEntry(Index);
69   Если (Pair.Key.IsUninitialized() || Pair.Value.IsUninitialized())
73     Записывает в NumElements значение 0
74     Записывает в Capacity значение 0
75     Вызывает Data.Set(Context, TAux<PairType>())
76     Вызывает SequenceData.Set(Context, TAux<SequenceType>())
77     Выходит из ближайшего цикла или switch — break;
80   Объявляет — uint32 KeyHash = GetTypeHash(Pair.Key);
81   Объявляет — TPair<uint32, bool> Res = AddWithoutLocking(Context, KeyHash, Pair.Key, Pair.Value);
82   Объявляет — uint32 Slot = Res.Get<0>();
83   Объявляет — bool SlotOverwritten = Res.Get<1>();
84   Если (SlotOverwritten)
86     Объявляет — SequenceType* SequenceTable = GetSequenceTable();
87     Объявляет — uint32 SeqIdx = 0;
88     Цикл с условием — while (SeqIdx < NumElements)
90       Если (SequenceTable[SeqIdx] == Slot)
93         Вызывает FMemory::Memmove(SequenceTable + SeqIdx, SequenceTable + SeqIdx + 1, sizeof(SequenceTable[0]) * (NumElements - SeqIdx - 1))
94         Записывает в SequenceTable[NumElements - 1] значение Slot
95         Выходит из ближайшего цикла или switch — break;
97       Операция — ++SeqIdx
```

<a id="sym-1261859"></a>

## Verse::VMapBase::New

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMapInline.h, строка 104 · function

```
MapType & Verse::VMapBase::New(FAllocationContext Context,uint32 MaxNumEntries,const GetEntryByIndex & GetEntry)
```

Границы Ctags · строки 104–107

```
106 Возвращает *new (FAllocationContext(Context).AllocateFastCell(sizeof(MapType))) MapType(Context, MaxNumEntries, GetEntry, &MapType::GlobalTrivialEmergentType.Get(Context))
```

<a id="sym-1261860"></a>

## Verse::VMapBase::SerializeLayoutImpl

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMapInline.h, строка 110 · function

```
void Verse::VMapBase::SerializeLayoutImpl(FAllocationContext Context,MapType * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 110–116

```
112 Если (Visitor.IsLoading())
114   Записывает в This значение &VMapBase::New<MapType>(Context)
```

<a id="sym-1261861"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMarkStackVisitorInline.h, строка 14 · function

```
void Verse::FMarkStackVisitor::Visit(T & Value,const TCHAR *)
```

AST · строки 14–18

```
16 Объявляет — using Verse::Visit;
17 Вызывает Visit(*this, Value)
```

<a id="sym-1261862"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMarkStackVisitorInline.h, строка 21 · function

```
void Verse::FMarkStackVisitor::Visit(T Begin,T End,const TCHAR *)
```

AST · строки 21–28

```
23 Цикл — for (; Begin != End; ++Begin)
25   Объявляет — auto&& Element = *Begin;
26   Вызывает Visit(Element, TEXT(""))
```

<a id="sym-1261863"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMarkStackVisitorInline.h, строка 30 · function

```
void Verse::FMarkStackVisitor::Visit(VValue Value,const TCHAR *)
```

AST · строки 30–40

```
32 Если (VCell* Cell = Value.ExtractCell())
34   Вызывает Visit(Cell, TEXT(""))
36 Иначе
36   Если (UObject* Object = Value.ExtractUObject())
38     Вызывает Visit(Object, TEXT(""))
```

<a id="sym-1261864"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMarkStackVisitorInline.h, строка 44 · function

```
void Verse::FMarkStackVisitor::Visit(TArray<ElementType,AllocatorType> & Values,const TCHAR *)
```

AST · строки 44–47

```
46 Вызывает Visit(Values.begin(), Values.end(), TEXT(""))
```

<a id="sym-1261865"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMarkStackVisitorInline.h, строка 51 · function

```
void Verse::FMarkStackVisitor::Visit(TSet<ElementType,KeyFuncs,Allocator> & Values,const TCHAR *)
```

AST · строки 51–57

```
53 Перебор — for (ElementType& Value : Values)
55   Вызывает Visit(Value, TEXT(""))
```

<a id="sym-1261866"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMarkStackVisitorInline.h, строка 61 · function

```
void Verse::FMarkStackVisitor::Visit(TMap<KeyType,ValueType,SetAllocator,KeyFuncs> & Values,const TCHAR *)
```

AST · строки 61–68

```
63 Перебор — for (TPair<KeyType, ValueType>& Pair : Values)
65   Вызывает Visit(Pair.Key, TEXT(""))
66   Вызывает Visit(Pair.Value, TEXT(""))
```

<a id="sym-1261867"></a>

## Verse::VMutableArray::AddValue

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMutableArrayInline.h, строка 18 · function

```
void Verse::VMutableArray::AddValue(FAllocationContext Context,VValue Value)
```

AST · строки 18–81

```
20 Операция — static_assert(WriteMode != EWriteMode::Default, "Use EWriteMode::NonTransactional or EWriteMode::Transactional");
21 Если (!GetData())
23   Объявляет — uint32 Num = 0;
24   Объявляет — uint32 Capacity = 4;
25   Объявляет — EArrayType ArrayType = DetermineArrayType(Value);
26   Объявляет — VBuffer NewBuffer = VBuffer(Context, Num, Capacity, ArrayType);
27   Если (ArrayType == EArrayType::VValue)
30     Вызывает FMemory::Memzero(NewBuffer.GetData(), Capacity * Verse::ByteLength(EArrayType::VValue))
32   Вызывает SetBufferWithStoreBarrier<WriteMode>(Context, NewBuffer)
34 Иначе
34   Если (GetArrayType() != EArrayType::VValue && GetArrayType() != DetermineArrayType(Value))
36     Объявляет — uint32 Capacity = this->Capacity();
37     Если (Num() == Capacity)
39       Записывает в Capacity значение Capacity * 2
41     Вызывает ConvertDataToVValues<WriteMode>(Context, Capacity)
43   Иначе
43     Если (Num() == Capacity())
45       Объявляет — uint32 NewCapacity = Capacity() * 2;
46       Объявляет — VBuffer NewBuffer = VBuffer(Context, Num(), NewCapacity, GetArrayType());
47       Если (Num())
49         Вызывает FMemory::Memcpy(NewBuffer.GetData(), GetData(), ByteLength())
52       Если (GetArrayType() == EArrayType::VValue)
55         Объявляет — uint32 AdditionalCapacity = NewCapacity - Num();
56         Вызывает FMemory::Memzero(NewBuffer.GetData<VValue>() + Num(), AdditionalCapacity * Verse::ByteLength(EArrayType::VValue))
60       Вызывает SetBufferWithStoreBarrier<WriteMode>(Context, NewBuffer)
63 Объявляет — uint32 Index = Num();
64 Вызывает V_DIE_UNLESS(Index < Capacity())
65 Вызывает SetValue<WriteMode>(Context, Index, Value)
67 Вызывает StoreStoreFence()
68 Объявляет — uint32& NumValues = Buffer.Get().GetHeader()->NumValues;
69 Если (IsTransactional<WriteMode>())
71   Вызывает AutoRTFM::Assign(NumValues, NumValues + 1)
73 Иначе
75   Операция — ++NumValues
77 Если (::Verse::IsNullTerminatedString(GetArrayType()))
79   Вызывает SetNullTerminator<WriteMode>()
```

<a id="sym-1261868"></a>

## Verse::VMutableArray::Append

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMutableArrayInline.h, строка 84 · function

```
void Verse::VMutableArray::Append(FAllocationContext Context,VArrayBase & Array)
```

AST · строки 84–111

```
86 Вызывает checkSlow(GetArrayType() != EArrayType::None && GetArrayType() != EArrayType::VValue && GetArrayType() == Array.GetArrayType())
87 Если (Array.Num())
89   Объявляет — const uint32 NewNumValues = Num() + Array.Num();
90   Объявляет — uint32 Capacity = this->Capacity();
91   Если (NewNumValues > Capacity)
93     Записывает в Capacity значение NewNumValues * 2
94     Объявляет — VBuffer NewBuffer = VBuffer(Context, Num(), Capacity, GetArrayType());
95     Если (Num())
97       Вызывает FMemory::Memcpy(NewBuffer.GetData(), GetData(), ByteLength())
101     Вызывает SetBufferWithStoreBarrier(Context, NewBuffer)
103   Вызывает FMemory::Memcpy(GetData<T>() + Num(), Array.GetData<T>(), Array.ByteLength())
105   Записывает в Buffer.Get().GetHeader()->NumValues значение NewNumValues
106   Если (::Verse::IsNullTerminatedString(GetArrayType()))
108     Вызывает SetNullTerminator()
```

<a id="sym-1261869"></a>

## Verse::VMutableArray::Append

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMutableArrayInline.h, строка 114 · function

```
void Verse::VMutableArray::Append(FAllocationContext Context,VArrayBase & Array)
```

Границы Ctags · строки 114–121

```
116 Вызывает checkSlow(GetArrayType() == EArrayType::VValue)
117 Цикл — for (uint32 Index = 0, End = Array.Num(); Index < End; ++Index)
119   Вызывает AddValue(Context, Array.GetValue(Index))
```

<a id="sym-1261870"></a>

## Verse::VMutableArray::Concat

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMutableArrayInline.h, строка 123 · function

```
VMutableArray & Verse::VMutableArray::Concat(FAllocationContext Context,VArrayBase & Lhs,VArrayBase & Rhs)
```

Границы Ctags · строки 123–129

```
125 Объявляет — VMutableArray& NewArray = VMutableArray::New(Context, 0, Lhs.Num() + Rhs.Num(), DetermineCombinedType(Lhs.GetArrayType(), Rhs.GetArrayType()));
126 Вызывает NewArray.Append(Context, Lhs)
127 Вызывает NewArray.Append(Context, Rhs)
128 Возвращает NewArray
```

<a id="sym-1261871"></a>

## Verse::VMutableArray::InPlaceMakeImmutable

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMMutableArrayInline.h, строка 131 · function

```
void Verse::VMutableArray::InPlaceMakeImmutable(FAllocationContext Context)
```

AST · строки 131–136

```
133 Операция — static_assert(std::is_base_of_v<VArrayBase, VArray>);
134 Операция — static_assert(sizeof(VArray) == sizeof(VArrayBase));
135 Вызывает SetEmergentType(Context, &VArray::GlobalTrivialEmergentType.Get(Context))
```

<a id="sym-1261872"></a>

## Verse::VNativeConstructorWrapper::CreateFieldCached

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeConstructorWrapperInline.h, строка 20 · function

```
bool Verse::VNativeConstructorWrapper::CreateFieldCached(FAllocationContext Context,FCreateFieldCacheCase Cache)
```

AST · строки 20–75

```
22 Объявляет — bool bNewField = EmergentTypeOffset != Cache.NextEmergentTypeOffset;
23 Выбор ветви — switch (Cache.Kind)
25   Ветка FCreateFieldCacheCase::EKind::NativeStruct
27     Объявляет — VNativeStruct& NativeStruct = WrappedObject().template StaticCast<VNativeStruct>();
28     Объявляет — VShape* Shape = NativeStruct.GetEmergentType()->Shape.Get();
29     Объявляет — const VShape::VEntry& Field = Shape->GetField(Cache.FieldIndex);
30     Если (bNewField)
32       Вызывает SetEmergentType(Context, FHeap::EmergentTypeOffsetToPtr(Cache.NextEmergentTypeOffset))
33       Если (Field.IsProperty())
35         Объявляет — const bool bClose = !CVarUObjectLeniency.GetValueOnAnyThread();
36         Объявляет — FOpResult Result = Context.CloseIf(bClose, [&] { void* Data = NativeStruct.GetData(*NativeStruct.GetEmergentType()->CppClassInfo); Field.UProperty->InitializeValue_InContainer(Data); if (Field.Type == EFieldType::FVerseProperty) { Field.UProperty->ContainerPtrToValuePtr<VRestValue>(Data)->Reset(0); } });
44         Вызывает V_DIE_UNLESS(Result.IsReturn())
47     Выходит из ближайшего цикла или switch — break;
49   Ветка FCreateFieldCacheCase::EKind::UObject
51     Объявляет — UObject* UEObject = WrappedObject().ExtractUObject();
52     Объявляет — UVerseClass* VerseClass = Cast<UVerseClass>(UEObject->GetClass());
53     Объявляет — VShape& Shape = VerseClass->Shape.Get(Context).StaticCast<VShape>();
54     Объявляет — const VShape::VEntry& Field = Shape.GetField(Cache.FieldIndex);
55     Если (bNewField)
57       Вызывает SetEmergentType(Context, FHeap::EmergentTypeOffsetToPtr(Cache.NextEmergentTypeOffset))
58       Если (Field.IsProperty())
60         Объявляет — const bool bClose = !CVarUObjectLeniency.GetValueOnAnyThread();
61         Объявляет — FOpResult Result = Context.CloseIf(bClose, [&] { Field.UProperty->InitializeValue_InContainer(UEObject); if (Field.Type == EFieldType::FVerseProperty) { Field.UProperty->ContainerPtrToValuePtr<VRestValue>(UEObject)->Reset(0); } });
68         Вызывает V_DIE_UNLESS(Result.IsReturn())
71     Выходит из ближайшего цикла или switch — break;
74 Возвращает bNewField
```

<a id="sym-1261873"></a>

## Verse::VNativeConstructorWrapper::CreateFieldCached::__anonf7221a6b0102

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeConstructorWrapperInline.h, строка 36 · function

```
Verse::VNativeConstructorWrapper::CreateFieldCached::__anonf7221a6b0102
```

Лямбда AST · строки 36–43

```
36 Захват лямбды — [&]
37 Объявляет — void* Data = NativeStruct.GetData(*NativeStruct.GetEmergentType()->CppClassInfo);
38 Вызывает Field.UProperty->InitializeValue_InContainer(Data)
39 Если (Field.Type == EFieldType::FVerseProperty)
41   Вызывает Field.UProperty->ContainerPtrToValuePtr<VRestValue>(Data)->Reset(0)
```

<a id="sym-1261874"></a>

## Verse::VNativeConstructorWrapper::CreateFieldCached::__anonf7221a6b0202

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeConstructorWrapperInline.h, строка 61 · function

```
Verse::VNativeConstructorWrapper::CreateFieldCached::__anonf7221a6b0202
```

Лямбда AST · строки 61–67

```
61 Захват лямбды — [&]
62 Вызывает Field.UProperty->InitializeValue_InContainer(UEObject)
63 Если (Field.Type == EFieldType::FVerseProperty)
65   Вызывает Field.UProperty->ContainerPtrToValuePtr<VRestValue>(UEObject)->Reset(0)
```

<a id="sym-1261875"></a>

## Verse::VNativeConstructorWrapper::CreateField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeConstructorWrapperInline.h, строка 77 · function

```
bool Verse::VNativeConstructorWrapper::CreateField(FAllocationContext Context,VUniqueString & FieldName,FCreateFieldCacheCase * OutCacheCase)
```

AST · строки 77–169

```
79 Если (VNativeStruct* NativeStruct = WrappedObject().DynamicCast<VNativeStruct>())
81   Если (VShape* Shape = NativeStruct->GetEmergentType()->Shape.Get())
83     Объявляет — int32 FieldIndex = Shape->GetFieldIndex(FieldName);
84     Объявляет — const VShape::VEntry& Field = Shape->GetField(FieldIndex);
85     Если (Field.IsProperty() || Field.IsAccessor())
87       Если (IsFieldCreated(FieldIndex))
89         Если (OutCacheCase)
91           Записывает в OutCacheCase->Kind значение FCreateFieldCacheCase::EKind::NativeStruct
92           Записывает в OutCacheCase->FieldIndex значение FieldIndex
93           Записывает в OutCacheCase->NextEmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(GetEmergentType())
95         Возвращает false
97       Объявляет — VEmergentType* NewType = GetEmergentType()->MarkFieldAsCreated(Context, FieldIndex);
98       Вызывает SetEmergentType(Context, NewType)
99       Если (OutCacheCase)
101         Записывает в OutCacheCase->Kind значение FCreateFieldCacheCase::EKind::NativeStruct
102         Записывает в OutCacheCase->FieldIndex значение FieldIndex
103         Записывает в OutCacheCase->NextEmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(NewType)
106       Если (Field.IsProperty())
108         Объявляет — const bool bClose = !CVarUObjectLeniency.GetValueOnAnyThread();
109         Объявляет — FOpResult Result = Context.CloseIf(bClose, [&] { void* Data = NativeStruct->GetData(*NativeStruct->GetEmergentType()->CppClassInfo); Field.UProperty->InitializeValue_InContainer(Data); if (Field.Type == EFieldType::FVerseProperty) { Field.UProperty->ContainerPtrToValuePtr<VRestValue>(Data)->Reset(0); } });
117         Вызывает V_DIE_UNLESS(Result.IsReturn())
119       Возвращает true
123 Иначе
123   Если (UObject* UEObject = WrappedObject().ExtractUObject())
125     Если (UVerseClass* VerseClass = Cast<UVerseClass>(UEObject->GetClass()))
127       Объявляет — VShape& Shape = VerseClass->Shape.Get(Context).StaticCast<VShape>();
128       Объявляет — int32 FieldIndex = Shape.GetFieldIndex(FieldName);
129       Объявляет — const VShape::VEntry& Field = Shape.GetField(FieldIndex);
130       Если (Field.IsProperty() || Field.IsAccessor())
132         Если (IsFieldCreated(FieldIndex))
134           Если (OutCacheCase)
136             Записывает в OutCacheCase->Kind значение FCreateFieldCacheCase::EKind::UObject
137             Записывает в OutCacheCase->FieldIndex значение FieldIndex
138             Записывает в OutCacheCase->NextEmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(GetEmergentType())
140           Возвращает false
142         Объявляет — VEmergentType* NewType = GetEmergentType()->MarkFieldAsCreated(Context, FieldIndex);
143         Вызывает SetEmergentType(Context, NewType)
144         Если (OutCacheCase)
146           Записывает в OutCacheCase->Kind значение FCreateFieldCacheCase::EKind::UObject
147           Записывает в OutCacheCase->FieldIndex значение FieldIndex
148           Записывает в OutCacheCase->NextEmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(NewType)
151         Если (Field.IsProperty())
153           Объявляет — const bool bClose = !CVarUObjectLeniency.GetValueOnAnyThread();
154           Объявляет — FOpResult Result = Context.CloseIf(bClose, [&] { Field.UProperty->InitializeValue_InContainer(UEObject); if (Field.Type == EFieldType::FVerseProperty) { Field.UProperty->ContainerPtrToValuePtr<VRestValue>(UEObject)->Reset(0); } });
161           Вызывает V_DIE_UNLESS(Result.IsReturn())
163         Возвращает true
167 Вызывает V_DIE("Could not create field for imported class/struct!")
168 Возвращает false
```

<a id="sym-1261876"></a>

## Verse::VNativeConstructorWrapper::CreateField::__anonf7221a6b0302

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeConstructorWrapperInline.h, строка 109 · function

```
Verse::VNativeConstructorWrapper::CreateField::__anonf7221a6b0302
```

Лямбда AST · строки 109–116

```
109 Захват лямбды — [&]
110 Объявляет — void* Data = NativeStruct->GetData(*NativeStruct->GetEmergentType()->CppClassInfo);
111 Вызывает Field.UProperty->InitializeValue_InContainer(Data)
112 Если (Field.Type == EFieldType::FVerseProperty)
114   Вызывает Field.UProperty->ContainerPtrToValuePtr<VRestValue>(Data)->Reset(0)
```

<a id="sym-1261877"></a>

## Verse::VNativeConstructorWrapper::CreateField::__anonf7221a6b0402

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeConstructorWrapperInline.h, строка 154 · function

```
Verse::VNativeConstructorWrapper::CreateField::__anonf7221a6b0402
```

Лямбда AST · строки 154–160

```
154 Захват лямбды — [&]
155 Вызывает Field.UProperty->InitializeValue_InContainer(UEObject)
156 Если (Field.Type == EFieldType::FVerseProperty)
158   Вызывает Field.UProperty->ContainerPtrToValuePtr<VRestValue>(UEObject)->Reset(0)
```

<a id="sym-1261878"></a>

## Verse::VNativeConstructorWrapper::WrappedObject

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeConstructorWrapperInline.h, строка 171 · function

```
VValue Verse::VNativeConstructorWrapper::WrappedObject() const
```

Возвращает результат NativeObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает NativeObject.Get()
```

<a id="sym-1261879"></a>

## Verse::VNativeStruct::GetStruct

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 17 · function

```
CppStructType & Verse::VNativeStruct::GetStruct()
```

Границы Ctags · строки 17–22

```
19 Вызывает checkSlow(GetUScriptStruct(*GetEmergentType()) == StaticStruct<CppStructType>())
21 Возвращает *BitCast<CppStructType*>(GetStruct())
```

<a id="sym-1261880"></a>

## Verse::VNativeStruct::GetStruct

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 24 · function

```
void * Verse::VNativeStruct::GetStruct()
```

AST · строки 24–27

```
26 Возвращает VObject::GetData(*GetEmergentType()->CppClassInfo)
```

<a id="sym-1261881"></a>

## Verse::VNativeStruct::GetUScriptStruct

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 29 · function

```
UScriptStruct * Verse::VNativeStruct::GetUScriptStruct(VEmergentType & EmergentType)
```

AST · строки 29–32

```
31 Возвращает EmergentType.Type->StaticCast<VClass>().GetUETypeChecked<UScriptStruct>()
```

<a id="sym-1261882"></a>

## Verse::VNativeStruct::New

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 35 · function

```
VNativeStruct & Verse::VNativeStruct::New(FAllocationContext Context,VEmergentType & InEmergentType,CppStructType && InStruct)
```

Границы Ctags · строки 35–40

```
37 Объявляет — UScriptStruct* ScriptStruct = GetUScriptStruct(InEmergentType);
38 Объявляет — bool bHasDestructor = (ScriptStruct->StructFlags & STRUCT_NoDestructor) == 0;
39 Возвращает *new (AllocateCell(Context, ScriptStruct->GetStructureSize(), bHasDestructor)) VNativeStruct(Context, InEmergentType, Forward<CppStructType>(InStruct))
```

<a id="sym-1261883"></a>

## Verse::VNativeStruct::NewUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 42 · function

```
VNativeStruct & Verse::VNativeStruct::NewUninitialized(FAllocationContext Context,VEmergentType & InEmergentType)
```

Границы Ctags · строки 42–47

```
44 Объявляет — UScriptStruct* ScriptStruct = GetUScriptStruct(InEmergentType);
45 Объявляет — bool bHasDestructor = (ScriptStruct->StructFlags & STRUCT_NoDestructor) == 0;
46 Возвращает *new (AllocateCell(Context, ScriptStruct->GetStructureSize(), bHasDestructor)) VNativeStruct(Context, InEmergentType)
```

<a id="sym-1261884"></a>

## Verse::VNativeStruct::AllocateCell

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 49 · function

```
std::byte * Verse::VNativeStruct::AllocateCell(FAllocationContext Context,size_t Size,bool bHasDestructor)
```

AST · строки 49–53

```
51 Объявляет — const size_t ByteSize = DataOffset(StaticCppClassInfo) + Size;
52 Возвращает bHasDestructor ? Context.Allocate(FHeap::DestructorSpace, ByteSize) : Context.AllocateFastCell(ByteSize)
```

<a id="sym-1261885"></a>

## Verse::VNativeStruct::VNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 56 · function

```
Verse::VNativeStruct::VNativeStruct(FAllocationContext Context,VEmergentType & InEmergentType,CppStructType && InStruct)
```

AST · строки 56–74

```
57 Инициализирует — : VObject(Context, InEmergentType)
59 Вызывает SetIsStruct()
61 Операция — using StructType = typename TDecay<CppStructType>::Type;
62 Вызывает checkSlow(sizeof(StructType) == GetUScriptStruct(InEmergentType)->GetStructureSize())
64 Объявляет — void* Data = GetData(*InEmergentType.CppClassInfo);
67 Вызывает FMemory::Memzero(Data, sizeof(StructType))
69 Объявляет — bool const bConstructInClosed = AutoRTFM::IsTransactional() && !CVarUObjectLeniency.GetValueOnAnyThread();
70 Объявляет — FOpResult Result = Context.CloseIf(bConstructInClosed, [&] { new (Data) StructType(Forward<CppStructType>(InStruct)); });
73 Вызывает V_DIE_UNLESS(Result.IsReturn())
```

<a id="sym-1261886"></a>

## Verse::VNativeStruct::VNativeStruct::__anonf016fa490102

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 70 · function

```
Verse::VNativeStruct::VNativeStruct::__anonf016fa490102
```

Лямбда AST · строки 70–72

```
70 Захват лямбды — [&]
71 Операция — new (Data) StructType(Forward<CppStructType>(InStruct))
```

<a id="sym-1261887"></a>

## Verse::VNativeStruct::VNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 76 · function

```
Verse::VNativeStruct::VNativeStruct(FAllocationContext Context,VEmergentType & InEmergentType)
```

AST · строки 76–92

```
77 Инициализирует — : VObject(Context, InEmergentType)
79 Вызывает SetIsStruct()
81 Объявляет — UScriptStruct* ScriptStruct = GetUScriptStruct(InEmergentType);
82 Объявляет — void* Data = GetData(*InEmergentType.CppClassInfo);
85 Вызывает FMemory::Memzero(Data, ScriptStruct->GetStructureSize())
87 Объявляет — bool const bInitializeInClosed = AutoRTFM::IsTransactional() && !CVarUObjectLeniency.GetValueOnAnyThread();
88 Объявляет — FOpResult Result = Context.CloseIf(bInitializeInClosed, [&] { ScriptStruct->InitializeStruct(Data); });
91 Вызывает V_DIE_UNLESS(Result.IsReturn())
```

<a id="sym-1261888"></a>

## Verse::VNativeStruct::VNativeStruct::__anonf016fa490202

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 88 · function

```
Verse::VNativeStruct::VNativeStruct::__anonf016fa490202
```

Лямбда AST · строки 88–90

```
88 Захват лямбды — [&]
89 Вызывает ScriptStruct->InitializeStruct(Data)
```

<a id="sym-1261889"></a>

## Verse::VNativeStruct::VNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 94 · function

```
Verse::VNativeStruct::VNativeStruct(FAllocationContext Context)
```

AST · строки 94–98

```
95 Инициализирует — : VObject(Context, GlobalTrivialEmergentType.Get(Context))
97 Вызывает SetIsStruct()
```

<a id="sym-1261890"></a>

## Verse::VNativeStruct::~VNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 100 · function

```
Verse::VNativeStruct::~VNativeStruct()
```

AST · строки 100–109

```
102 Объявляет — VEmergentType* EmergentType = GetEmergentType();
103 Объявляет — UScriptStruct* ScriptStruct = GetUScriptStruct(*EmergentType);
105 Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::CloseIfTransactional([&] { ScriptStruct->DestroyStruct(VObject::GetData(*EmergentType->CppClassInfo)); });
108 Вызывает V_DIE_IF(Status != AutoRTFM::ETransactionStatus::Executing)
```

<a id="sym-1261891"></a>

## Verse::VNativeStruct::~VNativeStruct::__anonf016fa490302

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMNativeStructInline.h, строка 105 · function

```
Verse::VNativeStruct::~VNativeStruct::__anonf016fa490302
```

Лямбда AST · строки 105–107

```
105 Захват лямбды — [&]
106 Вызывает ScriptStruct->DestroyStruct(VObject::GetData(*EmergentType->CppClassInfo))
```

<a id="sym-1261892"></a>

## Verse::VObject::AllFields

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMObjectInline.h, строка 29 · function

```
bool Verse::VObject::AllFields(FAllocationContext Context,TBinaryFunction F)
```

AST · строки 29–40

```
31 Объявляет — VEmergentType* EmergentType = GetEmergentType();
32 Цикл — for (auto I = EmergentType->Shape->CreateFieldsIterator(); I; ++I)
34   Если (!::Invoke(F, I->Key->AsStringView(), LoadField(Context, *EmergentType, &I->Value)))
36     Возвращает false
39 Возвращает true
```

<a id="sym-1261893"></a>

## Verse::VObject::LoadField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMObjectInline.h, строка 42 · function

```
FOpResult Verse::VObject::LoadField(FAllocationContext Context,const VUniqueString & Name,VValue Self,FLoadFieldCacheCase * OutCacheCase)
```

AST · строки 42–46

```
44 Объявляет — VEmergentType* EmergentType = GetEmergentType();
45 Возвращает LoadField(Context, *EmergentType, EmergentType->Shape->GetField(Name), Self, OutCacheCase)
```

<a id="sym-1261894"></a>

## Verse::VObject::SetField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMObjectInline.h, строка 49 · function

```
FOpResult Verse::VObject::SetField(FAllocationContext Context,const VShape & Shape,const VUniqueString & Name,void * Data,VValue Value)
```

AST · строки 49–54

```
51 Объявляет — const VShape::VEntry* Field = Shape.GetField(Name);
52 Вызывает V_DIE_IF(Field == nullptr)
53 Возвращает SetField<WriteMode>(Context, *Field, Data, Value)
```

<a id="sym-1261895"></a>

## Verse::VObject::SetField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMObjectInline.h, строка 57 · function

```
FOpResult Verse::VObject::SetField(FAllocationContext Context,const VShape::VEntry & Field,void * Data,VValue Value)
```

AST · строки 57–78

```
59 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
61 Выбор ветви — switch (Field.Type)
63   Ветка EFieldType::Offset
64     Вызывает BitCast<VRestValue*>(Data)[Field.Index].Set<WriteMode>(Context, Value)
65     Возвращает {FOpResult::Return}
66   Ветка EFieldType::FProperty
67     Возвращает VNativeRef::Set<WriteMode>(Context, nullptr, Data, Field.UProperty, Value)
68   Ветка EFieldType::FPropertyVar
69     Возвращает VNativeRef::Set<WriteMode>(Context, nullptr, Data, Field.UProperty, Value.StaticCast<VRef>().Get(Context))
70   Ветка EFieldType::FVerseProperty
71     Вызывает Field.UProperty->ContainerPtrToValuePtr<VRestValue>(Data)->Set<WriteMode>(Context, Value)
72     Возвращает {FOpResult::Return}
73   Ветка EFieldType::Constant
74   Ветка default
75     Вызывает VERSE_UNREACHABLE()
76     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1261896"></a>

## Verse::VObject::SetField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMObjectInline.h, строка 81 · function

```
FOpResult Verse::VObject::SetField(FAllocationContext Context,const VUniqueString & Name,VValue Value)
```

AST · строки 81–85

```
83 Объявляет — const VEmergentType* EmergentType = GetEmergentType();
84 Возвращает SetField<WriteMode>(Context, *EmergentType->Shape, Name, GetData(*EmergentType->CppClassInfo), Value)
```

<a id="sym-1261897"></a>

## Verse::VPackage::ForEachUsedTupleType

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMPackageInline.h, строка 17 · function

```
void Verse::VPackage::ForEachUsedTupleType(FunctorType && F)
```

AST · строки 17–23

```
19 Если (UsedTupleTypes)
21   Вызывает UsedTupleTypes->ForEach([&](VCell* Key, VCell* Value) { F(&Key->StaticCast<VTupleType>()); })
```

<a id="sym-1261898"></a>

## Verse::VPackage::ForEachUsedTupleType::__anon241c39290102

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMPackageInline.h, строка 21 · function

```
Verse::VPackage::ForEachUsedTupleType::__anon241c39290102(VCell* Key, VCell* Value)
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — [&]
21 Вызывает F(&Key->StaticCast<VTupleType>())
```

<a id="sym-1261899"></a>

## Verse::VPackage::ForEachUsedImport

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMPackageInline.h, строка 26 · function

```
void Verse::VPackage::ForEachUsedImport(FunctorType && F)
```

AST · строки 26–35

```
28 Если (UsedImports)
30   Цикл — for (uint32 Index = 0; Index < UsedImports->Num(); ++Index)
32     Вызывает F(&UsedImports->GetValue(Index).StaticCast<VNamedType>())
```

<a id="sym-1261900"></a>

## Verse::VPlaceholder::SetModeTrailed

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMPlaceholderInline.h, строка 11 · function

```
void Verse::VPlaceholder::SetModeTrailed(FAllocationContext Context,FTrail & Trail,EMode InMode)
```

AST · строки 11–15

```
13 Вызывает Trail.LogBeforeWrite(Context, Mode())
14 Записывает в Mode() значение InMode
```

<a id="sym-1261901"></a>

## Verse::VRestValue::SetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 16 · function

```
void Verse::VRestValue::SetTransactionally(FAccessContext Context,VValue NewValue)
```

AST · строки 16–20

```
18 Вызывает checkSlow(!NewValue.IsRoot())
19 Вызывает Value.SetTransactionally(Context, NewValue)
```

<a id="sym-1261902"></a>

## Verse::VRestValue::SetTrailed

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 22 · function

```
void Verse::VRestValue::SetTrailed(FAllocationContext Context,FTrail & Trail,VValue NewValue)
```

AST · строки 22–26

```
24 Вызывает checkSlow(!NewValue.IsRoot())
25 Вызывает Value.SetTrailed(Context, Trail, NewValue)
```

<a id="sym-1261903"></a>

## Verse::FRefAwaiterHeader::ForEach

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 29 · function

```
void Verse::FRefAwaiterHeader::ForEach(const TSet<FRefAwaiter> & Set,UnaryFunction F) const
```

AST · строки 29–35

```
31 Цикл — for (FSetElementId I = Next; I.IsValidId(); I = Set.Get(I).Next)
33   Вызывает F(Set[I])
```

<a id="sym-1261904"></a>

## Verse::FRefAwaiterHeader::AnyOf

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 38 · function

```
bool Verse::FRefAwaiterHeader::AnyOf(const TSet<FRefAwaiter> & Set,UnaryFunction F) const
```

AST · строки 38–54

```
40 Объявляет — TArray<FSetElementId> ElementIds;
41 Вызывает ElementIds.Reserve(Set.Num())
42 Цикл — for (FSetElementId I = Next; I.IsValidId(); I = Set.Get(I).Next)
44   Вызывает ElementIds.Add(I)
46 Перебор — for (FSetElementId ElementId : ElementIds)
48   Если (F(Set[ElementId]))
50     Возвращает true
53 Возвращает false
```

<a id="sym-1261905"></a>

## Verse::FRefAwaiter::FRefAwaiter

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 56 · function

```
Verse::FRefAwaiter::FRefAwaiter(FAccessContext Context,VTask & Task,const FOp & AwaitPC)
```

AST · строки 56–60

```
57 Инициализирует — : Task{Context, Task} , AwaitPC{&AwaitPC}
59 Пустое тело функции.
```

<a id="sym-1261906"></a>

## Verse::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 62 · function

```
bool Verse::operator ==(const FRefAwaiter & Left,const FRefAwaiter & Right)
```

AST · строки 62–65

```
64 Возвращает Left.Task == Right.Task && Left.AwaitPC == Right.AwaitPC
```

<a id="sym-1261907"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 67 · function

```
uint32 Verse::GetTypeHash(const FRefAwaiter & Arg)
```

AST · строки 67–73

```
69 Объявляет — uint32 Result = 0;
70 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Arg.Task))
71 Записывает в Result значение HashCombineFast(Result, PointerHash(Arg.AwaitPC))
72 Возвращает Result
```

<a id="sym-1261908"></a>

## Verse::VRefRareData::ForEachAwaitTask

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 76 · function

```
void Verse::VRefRareData::ForEachAwaitTask(UnaryFunction F) const
```

AST · строки 76–86

```
78 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
79 Вызывает AwaiterHeader.ForEach(AwaiterBuffer, [&](const FRefAwaiter& Awaiter) { AutoRTFM::UnreachableIfClosed("#jira SOL-8415"); if (ContainsAwaitTask(*Awaiter.Task, *Awaiter.AwaitPC)) { F(*Awaiter.Task); } })
```

<a id="sym-1261909"></a>

## Verse::VRefRareData::ForEachAwaitTask::__anon9e268e5a0102

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 79 · function

```
Verse::VRefRareData::ForEachAwaitTask::__anon9e268e5a0102(const FRefAwaiter& Awaiter)
```

Лямбда AST · строки 79–85

```
79 Захват лямбды — [&]
80 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
81 Если (ContainsAwaitTask(*Awaiter.Task, *Awaiter.AwaitPC))
83   Вызывает F(*Awaiter.Task)
```

<a id="sym-1261910"></a>

## Verse::VRefRareData::AnyAwaitTask

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 89 · function

```
bool Verse::VRefRareData::AnyAwaitTask(UnaryFunction F) const
```

AST · строки 89–96

```
91 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
92 Возвращает AwaiterHeader.AnyOf(AwaiterBuffer, [&](const FRefAwaiter& Awaiter) { AutoRTFM::UnreachableIfClosed("#jira SOL-8415"); return ContainsAwaitTask(*Awaiter.Task, *Awaiter.AwaitPC) && F(*Awaiter.Task); })
```

<a id="sym-1261911"></a>

## Verse::VRefRareData::AnyAwaitTask::__anon9e268e5a0202

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 92 · function

```
Verse::VRefRareData::AnyAwaitTask::__anon9e268e5a0202(const FRefAwaiter& Awaiter)
```

Лямбда AST · строки 92–95

```
92 Захват лямбды — [&]
93 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
94 Возвращает ContainsAwaitTask(*Awaiter.Task, *Awaiter.AwaitPC) && F(*Awaiter.Task)
```

<a id="sym-1261912"></a>

## Verse::VRef::Set

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMRefInline.h, строка 98 · function

```
void Verse::VRef::Set(FAllocationContext Context,VValue NewValue)
```

Возвращает результат Value.SetTransactionally с аргументами Context, NewValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает Value.SetTransactionally(Context, NewValue)
```

<a id="sym-1261913"></a>

## Verse::VScope::NumBytes

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMScopeInline.h, строка 12 · function

```
size_t Verse::VScope::NumBytes(uint32 NumCaptures)
```

AST · строки 12–16

```
14 Операция — static_assert(std::is_array_v<decltype(Captures)>);
15 Возвращает offsetof(VScope, Captures) + sizeof(std::remove_extent_t<decltype(Captures)>) * NumCaptures
```

<a id="sym-1261914"></a>

## Verse::VScope::New

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMScopeInline.h, строка 18 · function

```
VScope & Verse::VScope::New(FAllocationContext Context,VScope * ParentScope,uint32 NumCaptures)
```

Границы Ctags · строки 18–21

```
20 Возвращает *new (Context.AllocateFastCell(NumBytes(NumCaptures))) VScope{Context, ParentScope, NumCaptures}
```

<a id="sym-1261915"></a>

## Verse::VScope::New

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMScopeInline.h, строка 23 · function

```
VScope & Verse::VScope::New(FAllocationContext Context,VArchetype & Archetype)
```

Границы Ctags · строки 23–28

```
25 Объявляет — VScope& Scope = New(Context, nullptr, 1);
26 Вызывает Scope.Captures[0].Set(Context, Archetype)
27 Возвращает Scope
```

<a id="sym-1261916"></a>

## Verse::VScope::New

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMScopeInline.h, строка 30 · function

```
VScope & Verse::VScope::New(FAllocationContext Context)
```

Возвращает результат New с аргументами Context, nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–33

```
32 Возвращает New(Context, nullptr, 0)
```

<a id="sym-1261917"></a>

## Verse::VScope::NewUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMScopeInline.h, строка 35 · function

```
VScope & Verse::VScope::NewUninitialized(FAllocationContext Context,uint32 NumCaptures)
```

Границы Ctags · строки 35–38

```
37 Возвращает *new (Context.AllocateFastCell(NumBytes(NumCaptures))) VScope{Context, nullptr, NumCaptures}
```

<a id="sym-1261918"></a>

## Verse::VScope::GetRootScope

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMScopeInline.h, строка 40 · function

```
VScope & Verse::VScope::GetRootScope()
```

Границы Ctags · строки 40–51

```
42 Цикл — for (auto I = this;;)
44   Объявляет — auto J = I->ParentScope.Get();
45   Если (!J)
47     Возвращает *I
49   Записывает в I значение J
```

<a id="sym-1261919"></a>

## Verse::VScope::VScope

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMScopeInline.h, строка 53 · function

```
Verse::VScope::VScope(FAllocationContext Context,VScope * ParentScope,uint32 NumCaptures)
```

AST · строки 53–63

```
54 Инициализирует — : VCell{Context, &GlobalTrivialEmergentType.Get(Context)} , ParentScope{Context, ParentScope} , NumCaptures{NumCaptures}
58 Цикл — for (auto I = Captures, Last = Captures + NumCaptures; I != Last; ++I)
60   Операция — static_assert(std::is_array_v<decltype(Captures)>);
61   Операция — new (I) std::remove_extent_t<decltype(Captures)>{}
```

<a id="sym-1261920"></a>

## Verse::VShape::VEntry::VEntry

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 18 · function

```
Verse::VShape::VEntry::VEntry(const VShape::VEntry & Other)
```

Границы Ctags · строки 18–35

```
21 Выбор ветви — switch (Type)
23   Ветка EFieldType::Offset
24     Записывает в Index значение Other.Index
25     Выходит из ближайшего цикла или switch — break;
26   Ветка EFieldType::FProperty
27   Ветка EFieldType::FPropertyVar
28   Ветка EFieldType::FVerseProperty
29     Записывает в UProperty значение Other.UProperty
30     Выходит из ближайшего цикла или switch — break;
31   Ветка EFieldType::Constant
32     Операция — new (&Value) TWriteBarrier<VValue>(Other.Value)
33     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1261921"></a>

## Verse::VShape::VEntry::IsAccessor

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 37 · function

```
bool Verse::VShape::VEntry::IsAccessor() const
```

Границы Ctags · строки 37–40

```
39 Возвращает Type == EFieldType::Constant && Value.Get().IsCellOfType<VAccessor>()
```

<a id="sym-1261922"></a>

## Verse::VShape::VEntry::IsMethod

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 42 · function

```
bool Verse::VShape::VEntry::IsMethod() const
```

Границы Ctags · строки 42–53

```
44 Если (Type == EFieldType::Constant)
46   Объявляет — VValue EntryValue = Value.Follow();
47   Если (VFunction* EntryFunction = EntryValue.DynamicCast<VFunction>())
49     Возвращает !EntryFunction->HasSelf()
52 Возвращает false
```

<a id="sym-1261923"></a>

## Verse::VShape::VEntry::VEntry

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 55 · function

```
Verse::VShape::VEntry::VEntry()
```

Границы Ctags · строки 55–57

```
57 Пустое тело функции.
```

<a id="sym-1261924"></a>

## Verse::VShape::VEntry::VEntry

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 59 · function

```
Verse::VShape::VEntry::VEntry(FProperty * InProperty,EFieldType InType)
```

Границы Ctags · строки 59–61

```
61 Пустое тело функции.
```

<a id="sym-1261925"></a>

## Verse::VShape::VEntry::VEntry

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 63 · function

```
Verse::VShape::VEntry::VEntry(FAccessContext Context,VValue InConstant)
```

Границы Ctags · строки 63–65

```
65 Пустое тело функции.
```

<a id="sym-1261926"></a>

## Verse::VShape::VEntry::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 67 · function

```
bool Verse::VShape::VEntry::operator ==(const VShape::VEntry & Other) const
```

Границы Ctags · строки 67–91

```
69 Если (Type != Other.Type)
71   Возвращает false
73 Выбор ветви — switch (Type)
75   Ветка EFieldType::Offset
76     Возвращает Index == Other.Index
77   Ветка EFieldType::FProperty
78   Ветка EFieldType::FPropertyVar
79   Ветка EFieldType::FVerseProperty
80     Возвращает UProperty == Other.UProperty
81   Ветка EFieldType::Constant
83     Объявляет — ECompares Cmp = VValue::Equal(FAllocationContext(FRunningContextPromise()), Value.Get(), Other.Value.Get(), [](VValue Left, VValue Right) { checkSlow(!Left.IsPlaceholder()); checkSlow(!Right.IsPlaceholder()); });
88     Возвращает Cmp == ECompares::Eq
```

<a id="sym-1261927"></a>

## Verse::VShape::VEntry::operator ==::__anonbe4d7ece0102

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 84 · function

```
Verse::VShape::VEntry::operator ==::__anonbe4d7ece0102(VValue Left, VValue Right)
```

Лямбда AST · строки 84–87

```
84 Захват лямбды — []
85 Вызывает checkSlow(!Left.IsPlaceholder())
86 Вызывает checkSlow(!Right.IsPlaceholder())
```

<a id="sym-1261928"></a>

## Verse::VShape::FFieldsMapKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 93 · function

```
bool Verse::VShape::FFieldsMapKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

Границы Ctags · строки 93–96

```
95 Возвращает A == B
```

<a id="sym-1261929"></a>

## Verse::VShape::FFieldsMapKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 98 · function

```
bool Verse::VShape::FFieldsMapKeyFuncs::Matches(KeyInitType A,const VUniqueString & B)
```

Границы Ctags · строки 98–101

```
100 Возвращает *(A.Get()) == B
```

<a id="sym-1261930"></a>

## Verse::VShape::FFieldsMapKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 103 · function

```
uint32 Verse::VShape::FFieldsMapKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–106

```
105 Возвращает GetTypeHash(Key)
```

<a id="sym-1261931"></a>

## Verse::VShape::FFieldsMapKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 108 · function

```
uint32 Verse::VShape::FFieldsMapKeyFuncs::GetKeyHash(const VUniqueString & Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 108–111

```
110 Возвращает GetTypeHash(Key)
```

<a id="sym-1261932"></a>

## Verse::VShape::GetField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 113 · function

```
const VShape::VEntry * Verse::VShape::GetField(const VUniqueString & Name) const
```

AST · строки 113–116

```
115 Возвращает Fields.FindByHash(GetTypeHash(Name), Name)
```

<a id="sym-1261933"></a>

## Verse::VShape::GetField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 118 · function

```
const VShape::VEntry & Verse::VShape::GetField(int32 FieldIndex) const
```

Границы Ctags · строки 118–121

```
120 Возвращает Fields.Get(FSetElementId::FromInteger(FieldIndex)).Value
```

<a id="sym-1261934"></a>

## Verse::VShape::GetNumFields

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 123 · function

```
uint64 Verse::VShape::GetNumFields() const
```

Возвращает результат Fields.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает Fields.Num()
```

<a id="sym-1261935"></a>

## Verse::VShape::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 128 · function

```
bool Verse::VShape::operator ==(const VShape & Other) const
```

Возвращает результат Fields.OrderIndependentCompareEqual с аргументами Other.Fields. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает Fields.OrderIndependentCompareEqual(Other.Fields)
```

<a id="sym-1261936"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 133 · function

```
uint32 Verse::GetTypeHash(const VShape::VEntry & Field)
```

AST · строки 133–147

```
135 Выбор ветви — switch (Field.Type)
137   Ветка Verse::EFieldType::Offset
138     Возвращает HashCombineFast(::GetTypeHash(static_cast<int8>(Field.Type)), ::GetTypeHash(Field.Index))
139   Ветка Verse::EFieldType::Constant
140     Возвращает HashCombineFast(::GetTypeHash(static_cast<int8>(Field.Type)), GetTypeHash(Field.Value.Get()))
141   Ветка Verse::EFieldType::FProperty
142   Ветка Verse::EFieldType::FPropertyVar
143   Ветка Verse::EFieldType::FVerseProperty
144   Ветка default
145     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1261937"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMShapeInline.h, строка 149 · function

```
uint32 Verse::GetTypeHash(const VShape & Shape)
```

AST · строки 149–158

```
151 Объявляет — uint32 Hash = 0;
152 Перебор — for (const auto& It : Shape.Fields)
154   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(It.Key))
155   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(It.Value))
157 Возвращает Hash
```

<a id="sym-1261938"></a>

## Verse::FUniqueStringSetKeyFuncsBase::GetSetKey

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 14 · function

```
FUtf8StringView Verse::FUniqueStringSetKeyFuncsBase::GetSetKey(VUniqueString & Element)
```

Возвращает результат Element.AsStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Element.AsStringView()
```

<a id="sym-1261939"></a>

## Verse::FUniqueStringSetKeyFuncsBase::GetSetKey

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 20 · function

```
FUtf8StringView Verse::FUniqueStringSetKeyFuncsBase::GetSetKey(const T & Element)
```

AST · строки 20–30

```
22 Если (const VUniqueString* String = Element.Get())
24   Возвращает String->AsStringView()
26 Иначе
28   Возвращает FUtf8StringView()
```

<a id="sym-1261940"></a>

## Verse::FUniqueStringSetKeyFuncsBase::Matches

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 33 · function

```
bool Verse::FUniqueStringSetKeyFuncsBase::Matches(FUtf8StringView A,FUtf8StringView B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-1261941"></a>

## Verse::FUniqueStringSetKeyFuncsBase::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 39 · function

```
uint32 Verse::FUniqueStringSetKeyFuncsBase::GetKeyHash(FUtf8StringView Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает GetTypeHash(Key)
```

<a id="sym-1261942"></a>

## Verse::VUniqueStringSet::FConstIterator::FConstIterator

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 47 · function

```
Verse::VUniqueStringSet::FConstIterator::FConstIterator(SetType::TRangedForConstIterator InCurrentIteration)
```

Границы Ctags · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-1261943"></a>

## Verse::VUniqueStringSet::FConstIterator::operator ->

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 50 · function

```
const TWriteBarrier<VUniqueString> * Verse::VUniqueStringSet::FConstIterator::operator ->() const
```

Границы Ctags · строки 50–53

```
52 Возвращает &*CurrentIteration
```

<a id="sym-1261944"></a>

## Verse::VUniqueStringSet::FConstIterator::operator *

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 55 · function

```
const TWriteBarrier<VUniqueString> & Verse::VUniqueStringSet::FConstIterator::operator *() const
```

Границы Ctags · строки 55–58

```
57 Возвращает *CurrentIteration
```

<a id="sym-1261945"></a>

## Verse::VUniqueStringSet::FConstIterator::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 60 · function

```
bool Verse::VUniqueStringSet::FConstIterator::operator ==(const FConstIterator & Rhs) const
```

Результат определяет оператор == для левого операнда CurrentIteration и правого операнда Rhs.CurrentIteration.

Границы Ctags · строки 60–63

```
62 Возвращает CurrentIteration == Rhs.CurrentIteration
```

<a id="sym-1261946"></a>

## Verse::VUniqueStringSet::FConstIterator::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 65 · function

```
bool Verse::VUniqueStringSet::FConstIterator::operator !=(const FConstIterator & Rhs) const
```

Результат определяет оператор != для левого операнда CurrentIteration и правого операнда Rhs.CurrentIteration.

Границы Ctags · строки 65–68

```
67 Возвращает CurrentIteration != Rhs.CurrentIteration
```

<a id="sym-1261947"></a>

## Verse::VUniqueStringSet::FConstIterator::operator ++

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 70 · function

```
VUniqueStringSet::FConstIterator & Verse::VUniqueStringSet::FConstIterator::operator ++()
```

Границы Ctags · строки 70–74

```
72 Операция — ++CurrentIteration
73 Возвращает *this
```

<a id="sym-1261948"></a>

## Verse::VUniqueStringSet::begin

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 76 · function

```
VUniqueStringSet::FConstIterator Verse::VUniqueStringSet::begin() const
```

Возвращает результат Strings.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает Strings.begin()
```

<a id="sym-1261949"></a>

## Verse::VUniqueStringSet::end

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 81 · function

```
VUniqueStringSet::FConstIterator Verse::VUniqueStringSet::end() const
```

Возвращает результат Strings.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Strings.end()
```

<a id="sym-1261950"></a>

## Verse::VUniqueStringSet::New

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 86 · function

```
VUniqueStringSet & Verse::VUniqueStringSet::New(FAllocationContext Context,TSet<VUniqueString * > InStrings)
```

Возвращает результат Pool->Intern с аргументами Context, InStrings. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–89

```
88 Возвращает Pool->Intern(Context, InStrings)
```

<a id="sym-1261951"></a>

## Verse::VUniqueStringSet::New

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 91 · function

```
VUniqueStringSet & Verse::VUniqueStringSet::New(FAllocationContext Context,const std::initializer_list<FUtf8StringView> & InStrings)
```

Границы Ctags · строки 91–101

```
93 Объявляет — TSet<VUniqueString*> StringSet;
94 Вызывает StringSet.Reserve(InStrings.size())
95 Перебор — for (const FUtf8StringView& String : InStrings)
97   Объявляет — VUniqueString& UniqueString = VUniqueString::New(Context, String);
98   Вызывает StringSet.Add(&UniqueString)
100 Возвращает Pool->Intern(Context, StringSet)
```

<a id="sym-1261952"></a>

## Verse::VUniqueStringSet::Make

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 103 · function

```
VUniqueStringSet & Verse::VUniqueStringSet::Make(FAllocationContext Context,const TSet<VUniqueString * > & InSet)
```

Границы Ctags · строки 103–108

```
106 Объявляет — const size_t NumBytes = sizeof(VUniqueStringSet);
107 Возвращает *new (Context.Allocate(FHeap::DestructorSpace, NumBytes)) VUniqueStringSet(Context, InSet)
```

<a id="sym-1261953"></a>

## Verse::VUniqueStringSet::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 110 · function

```
bool Verse::VUniqueStringSet::operator ==(const VUniqueStringSet & Other) const
```

AST · строки 110–114

```
113 Возвращает this == &Other
```

<a id="sym-1261954"></a>

## Verse::VUniqueStringSet::Num

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 116 · function

```
uint32 Verse::VUniqueStringSet::Num() const
```

Возвращает результат Strings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает Strings.Num()
```

<a id="sym-1261955"></a>

## Verse::VUniqueStringSet::FindId

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 121 · function

```
FSetElementId Verse::VUniqueStringSet::FindId(const FUtf8StringView & String) const
```

Возвращает результат Strings.FindId с аргументами String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает Strings.FindId(String)
```

<a id="sym-1261956"></a>

## Verse::VUniqueStringSet::IsValidId

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 126 · function

```
bool Verse::VUniqueStringSet::IsValidId(const FSetElementId & Id) const
```

Возвращает результат Strings.IsValidId с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает Strings.IsValidId(Id)
```

<a id="sym-1261957"></a>

## Verse::VUniqueStringSet::FormSet

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 131 · function

```
VUniqueStringSet::SetType Verse::VUniqueStringSet::FormSet(FAllocationContext Context,const TSet<VUniqueString * > & InSet)
```

AST · строки 131–141

```
133 Объявляет — VUniqueStringSet::SetType Strings;
134 Вызывает Strings.Reserve(InSet.Num())
135 Перебор — for (VUniqueString* InString : InSet)
137   Объявляет — TWriteBarrier<VUniqueString> Test{Context, InString};
138   Вызывает Strings.Add({Context, *InString})
140 Возвращает Strings
```

<a id="sym-1261958"></a>

## Verse::VUniqueStringSet::VUniqueStringSet

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 143 · function

```
Verse::VUniqueStringSet::VUniqueStringSet(FAllocationContext Context,const TSet<VUniqueString * > & InSet)
```

AST · строки 143–147

```
144 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , Strings(FormSet(Context, InSet))
146 Пустое тело функции.
```

<a id="sym-1261959"></a>

## Verse::VUniqueStringSet::Equals

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 149 · function

```
bool Verse::VUniqueStringSet::Equals(const TSet<VUniqueString * > & A,const TSet<VUniqueString * > & B)
```

AST · строки 149–156

```
151 Если (A.Num() != B.Num())
153   Возвращает false
155 Возвращает GetSetVUniqueStringTypeHash(A) == GetSetVUniqueStringTypeHash(B)
```

<a id="sym-1261960"></a>

## Verse::GetSetVUniqueStringTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 158 · function

```
uint32 Verse::GetSetVUniqueStringTypeHash(const TSet<VUniqueString * > & Set)
```

AST · строки 158–170

```
164 Объявляет — uint32 Result = 0;
165 Перебор — for (const VUniqueString* const Element : Set)
167   Обновляет Result операцией ^= с PointerHash(Element)
169 Возвращает Result
```

<a id="sym-1261961"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 172 · function

```
uint32 Verse::GetTypeHash(const VUniqueStringSet & Set)
```

AST · строки 172–183

```
177 Объявляет — uint32 Result = 0;
178 Перебор — for (const TWriteBarrier<VUniqueString>& Element : Set)
180   Обновляет Result операцией ^= с PointerHash(Element.Get())
182 Возвращает Result
```

<a id="sym-1261962"></a>

## Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 185 · function

```
Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey()
```

AST · строки 185–186

```
186 Инициализирует — : Type(EType::Invalid)
186 Пустое тело функции.
```

<a id="sym-1261963"></a>

## Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 188 · function

```
Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey(const TSet<VUniqueString * > & InSet)
```

AST · строки 188–190

```
189 Инициализирует — : Set(&InSet) , Type(EType::Set)
190 Пустое тело функции.
```

<a id="sym-1261964"></a>

## Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 192 · function

```
Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey(const VUniqueStringSet & InCell)
```

AST · строки 192–194

```
193 Инициализирует — : Cell(&InCell) , Type(EType::Cell)
194 Пустое тело функции.
```

<a id="sym-1261965"></a>

## Verse::FHashableUniqueStringSetKey::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 196 · function

```
bool Verse::FHashableUniqueStringSetKey::operator ==(const FHashableUniqueStringSetKey & Other) const
```

AST · строки 196–265

```
198 Объявляет — auto CompareCellAndSet = [](const VUniqueStringSet& InCell, const TSet<VUniqueString*>& InSet) { if (InCell.Num() != static_cast<uint32>(InSet.Num())) { return false; } for (const TWriteBarrier<VUniqueString>& UniqueString : InCell) { if (!InSet.Contains(UniqueString.Get())) { return false; } } return true; };
213 Объявляет — auto CompareCells = [](const VUniqueStringSet& InCell, const VUniqueStringSet& InOther) { // We are just doing a basic pointer comparison here because this path should only ever get hit // when both cells are not the same. If you hit this, check how you're adding to the unique string set pool. V_DIE_IF(InCell == InOther); checkSlow(!InCell.Equals(InOther)); return false; };
221 Если (Type == EType::Invalid || Other.Type == EType::Invalid)
223   Вызывает V_DIE_IF(Type == Other.Type)
224   Возвращает false
227 Выбор ветви — switch (Type)
229   Ветка EType::Cell
230     Выбор ветви — switch (Other.Type)
232       Ветка EType::Cell
233         Возвращает CompareCells(*Cell, *Other.Cell)
234       Ветка EType::Set
235         Возвращает CompareCellAndSet(*Cell, *Other.Set)
236       Ветка EType::Invalid
237         Вызывает VERSE_UNREACHABLE()
238       Ветка default
239         Возвращает false
241     Выходит из ближайшего цикла или switch — break;
242   Ветка EType::Set
243     Выбор ветви — switch (Other.Type)
245       Ветка EType::Cell
246         Возвращает CompareCellAndSet(*Other.Cell, *Set)
247       Ветка EType::Invalid
248       Ветка EType::Set
251         Вызывает VERSE_UNREACHABLE()
252         Выходит из ближайшего цикла или switch — break;
253       Ветка default
254         Возвращает false
256     Выходит из ближайшего цикла или switch — break;
258   Ветка EType::Invalid
259   Ветка default
260     Вызывает VERSE_UNREACHABLE()
261     Выходит из ближайшего цикла или switch — break;
264 Возвращает true
```

<a id="sym-1261966"></a>

## Verse::FHashableUniqueStringSetKey::operator ==::__anond1b0e34b0102

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 198 · function

```
Verse::FHashableUniqueStringSetKey::operator ==::__anond1b0e34b0102(const VUniqueStringSet& InCell, const TSet<VUniqueString*>& InSet)
```

Лямбда AST · строки 198–211

```
198 Захват лямбды — []
199 Если (InCell.Num() != static_cast<uint32>(InSet.Num()))
201   Возвращает false
203 Перебор — for (const TWriteBarrier<VUniqueString>& UniqueString : InCell)
205   Если (!InSet.Contains(UniqueString.Get()))
207     Возвращает false
210 Возвращает true
```

<a id="sym-1261967"></a>

## Verse::FHashableUniqueStringSetKey::operator ==::__anond1b0e34b0202

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 213 · function

```
Verse::FHashableUniqueStringSetKey::operator ==::__anond1b0e34b0202(const VUniqueStringSet& InCell, const VUniqueStringSet& InOther)
```

Лямбда AST · строки 213–219

```
213 Захват лямбды — []
216 Вызывает V_DIE_IF(InCell == InOther)
217 Вызывает checkSlow(!InCell.Equals(InOther))
218 Возвращает false
```

<a id="sym-1261968"></a>

## Verse::FHashableUniqueStringSetKeyFuncs::GetSetKey

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 267 · function

```
FHashableUniqueStringSetKeyFuncs::KeyInitType Verse::FHashableUniqueStringSetKeyFuncs::GetSetKey(FHashableUniqueStringSetKeyFuncs::ElementInitType & Element)
```

AST · строки 267–270

```
269 Возвращает {Element}
```

<a id="sym-1261969"></a>

## Verse::FHashableUniqueStringSetKeyFuncs::GetSetKey

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 272 · function

```
FHashableUniqueStringSetKeyFuncs::KeyInitType Verse::FHashableUniqueStringSetKeyFuncs::GetSetKey(const TWeakBarrier<VUniqueStringSet> & Element)
```

AST · строки 272–283

```
274 Объявляет — const VUniqueStringSet* ElementSet = Element.Get();
275 Если (!ElementSet)
280   Возвращает {}
282 Возвращает {*ElementSet}
```

<a id="sym-1261970"></a>

## Verse::FHashableUniqueStringSetKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 285 · function

```
bool Verse::FHashableUniqueStringSetKeyFuncs::Matches(FHashableUniqueStringSetKeyFuncs::KeyInitType A,FHashableUniqueStringSetKeyFuncs::KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 285–288

```
287 Возвращает A == B
```

<a id="sym-1261971"></a>

## Verse::FHashableUniqueStringSetKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMUniqueStringInline.h, строка 290 · function

```
uint32 Verse::FHashableUniqueStringSetKeyFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 290–305

```
292 Выбор ветви — switch (Key.Type)
294   Ветка FHashableUniqueStringSetKey::EType::Cell
295     Вызывает V_DIE_UNLESS(Key.Cell)
296     Возвращает GetTypeHash(*Key.Cell)
297   Ветка FHashableUniqueStringSetKey::EType::Set
298     Вызывает V_DIE_UNLESS(Key.Set)
299     Возвращает GetSetVUniqueStringTypeHash(*Key.Set)
300   Ветка FHashableUniqueStringSetKey::EType::Invalid
301   Ветка default
302     Выходит из ближайшего цикла или switch — break;
304 Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1261972"></a>

## Verse::VRestValue::Get

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 23 · function

```
V_FORCEINLINE VValue Verse::VRestValue::Get(FAllocationContext Context)
```

AST · строки 23–31

```
25 Если (UNLIKELY(Value.Get().IsRoot()))
27   Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
28   Возвращает GetSlow(Context)
30 Возвращает Value.Get().Follow()
```

<a id="sym-1261973"></a>

## Verse::VRestValue::GetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 33 · function

```
V_FORCEINLINE VValue Verse::VRestValue::GetTransactionally(FAllocationContext Context)
```

AST · строки 33–40

```
35 Если (UNLIKELY(Value.Get().IsRoot()))
37   Возвращает GetSlowTransactionally(Context)
39 Возвращает Value.Get().Follow()
```

<a id="sym-1261974"></a>

## Verse::VRestValue::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 42 · function

```
bool Verse::VRestValue::operator ==(const VRestValue & Other) const
```

AST · строки 42–49

```
44 Если (Value.Get().IsRoot() && Other.Value.Get().IsRoot())
46   Возвращает this == &Other
48 Возвращает Value.Get() == Other.Value.Get()
```

<a id="sym-1261975"></a>

## Verse::VValue::VValue

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 51 · function

```
Verse::VValue::VValue(VCell & Cell)
```

AST · строки 51–56

```
52 Инициализирует — : Cell(&Cell)
54 Вызывает checkSlow(IsCell())
55 Вызывает checkSlow(!IsCellOfType<VPlaceholder>())
```

<a id="sym-1261976"></a>

## Verse::VValue::VValue

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 58 · function

```
Verse::VValue::VValue(UObject * Object)
```

AST · строки 58–62

```
59 Инициализирует — : EncodedBits(BitCast<uint64>(Object) | UObjectTag)
61 Вызывает checkSlow(IsUObject())
```

<a id="sym-1261977"></a>

## Verse::VValue::IsInt

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 64 · function

```
bool Verse::VValue::IsInt() const
```

AST · строки 64–67

```
66 Возвращает IsInt32() || IsCellOfType<VHeapInt>()
```

<a id="sym-1261978"></a>

## Verse::VValue::AsInt

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 69 · function

```
VInt Verse::VValue::AsInt() const
```

Возвращает результат VInt с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает VInt(*this)
```

<a id="sym-1261979"></a>

## Verse::VValue::IsUint32

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 74 · function

```
bool Verse::VValue::IsUint32() const
```

AST · строки 74–77

```
76 Возвращает IsInt() && AsInt().IsUint32()
```

<a id="sym-1261980"></a>

## Verse::VValue::AsUint32

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 79 · function

```
uint32 Verse::VValue::AsUint32() const
```

AST · строки 79–82

```
81 Возвращает AsInt().AsUint32()
```

<a id="sym-1261981"></a>

## Verse::VValue::FromBool

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 84 · function

```
VValue Verse::VValue::FromBool(bool Bool)
```

AST · строки 84–87

```
86 Возвращает Bool ? VValue(GlobalTrue()) : VValue(GlobalFalse())
```

<a id="sym-1261982"></a>

## Verse::VValue::Follow

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 89 · function

```
V_FORCEINLINE VValue Verse::VValue::Follow() const
```

AST · строки 89–97

```
91 Вызывает checkSlow(!IsRoot())
92 Если (UNLIKELY(IsPlaceholder()))
94   Возвращает AsPlaceholder().Follow()
96 Возвращает *this
```

<a id="sym-1261983"></a>

## Verse::VValue::GetRootPlaceholder

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 99 · function

```
VPlaceholder & Verse::VValue::GetRootPlaceholder()
```

Границы Ctags · строки 99–102

```
101 Возвращает AsPlaceholder().Follow().AsPlaceholder()
```

<a id="sym-1261984"></a>

## Verse::VValue::EnqueueSuspension

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 104 · function

```
void Verse::VValue::EnqueueSuspension(FAccessContext Context,VSuspension & Suspension)
```

AST · строки 104–107

```
106 Вызывает GetRootPlaceholder().EnqueueSuspension(Context, Suspension)
```

<a id="sym-1261985"></a>

## Verse::VValue::IsLogic

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 109 · function

```
bool Verse::VValue::IsLogic() const
```

AST · строки 109–112

```
111 Возвращает Cell == GlobalFalsePtr.Get() || Cell == GlobalTruePtr.Get()
```

<a id="sym-1261986"></a>

## Verse::VValue::AsBool

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 114 · function

```
bool Verse::VValue::AsBool() const
```

AST · строки 114–118

```
116 Вызывает check(IsLogic())
117 Возвращает Cell == GlobalTruePtr.Get()
```

<a id="sym-1261987"></a>

## Verse::VValue::IsEnumerator

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 120 · function

```
bool Verse::VValue::IsEnumerator() const
```

AST · строки 120–123

```
122 Возвращает IsCellOfType<VEnumerator>()
```

<a id="sym-1261988"></a>

## Verse::VValue::IsCellOfType

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 126 · function

```
bool Verse::VValue::IsCellOfType() const
```

AST · строки 126–129

```
128 Возвращает IsCell() && AsCell().IsA<ObjectType>()
```

<a id="sym-1261989"></a>

## Verse::VValue::StaticCast

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 132 · function

```
ObjectType & Verse::VValue::StaticCast() const
```

Границы Ctags · строки 132–135

```
134 Возвращает AsCell().StaticCast<ObjectType>()
```

<a id="sym-1261990"></a>

## Verse::VValue::DynamicCast

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 138 · function

```
ObjectType * Verse::VValue::DynamicCast() const
```

AST · строки 138–141

```
140 Возвращает IsCell() ? AsCell().DynamicCast<ObjectType>() : nullptr
```

<a id="sym-1261991"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 143 · function

```
uint32 Verse::GetTypeHash(VValue Value)
```

AST · строки 143–186

```
145 Вызывает V_DIE_IF(Value.IsPlaceholder() || Value.IsUninitialized())
146 Если (Value.IsFloat())
148   Объявляет — const Verse::VFloat ValueAsFloat = Value.AsFloat();
150   Если (ValueAsFloat.IsNaN())
152     Возвращает ::GetTypeHash(VFloat::NaN().AsDouble())
156   Возвращает ::GetTypeHash(ValueAsFloat.AsDouble())
158 Иначе
158   Если (Value.IsInt())
160     Возвращает GetTypeHash(Value.AsInt())
162   Иначе
162     Если (Value.IsLogic())
164       Возвращает Value.AsBool() ? PointerHash(Verse::GlobalTruePtr.Get()) : PointerHash(Verse::GlobalFalsePtr.Get())
166     Иначе
166       Если (Value.IsCell())
168         Возвращает GetTypeHash(Value.AsCell())
170       Иначе
170         Если (Value.IsUObject())
172           Возвращает ::GetTypeHash(Value.AsUObject())
174         Иначе
174           Если (Value.IsChar())
176             Возвращает ::GetTypeHash(Value.AsChar())
178           Иначе
178             Если (Value.IsChar32())
180               Возвращает ::GetTypeHash(Value.AsChar32())
182             Иначе
184               Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1261992"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 188 · function

```
uint32 Verse::GetTypeHash(const VPlaceholder & Placeholder)
```

AST · строки 188–194

```
193 Возвращает GetTypeHash(const_cast<VPlaceholder&>(Placeholder).Follow())
```

<a id="sym-1261993"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 196 · function

```
uint32 Verse::GetTypeHash(VRestValue RestValue)
```

AST · строки 196–199

```
198 Возвращает GetTypeHash(RestValue.Value.Follow())
```

<a id="sym-1261994"></a>

## Verse::VValue::Melt

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 201 · function

```
VValue Verse::VValue::Melt(FAllocationContext Context,VValue Value)
```

AST · строки 201–208

```
203 Если (Value.IsCell() && Value.AsCell().IsDeeplyMutable())
205   Возвращает Value.AsCell().Melt(Context)
207 Возвращает Value
```

<a id="sym-1261995"></a>

## Verse::VValue::Freeze

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueInline.h, строка 210 · function

```
FOpResult Verse::VValue::Freeze(FAllocationContext Context,VValue Value,VTask * Task)
```

AST · строки 210–221

```
212 Если (Value.IsPlaceholder())
214   Вызывает V_DIE("Freezing does not support non-concrete values!")
216 Иначе
216   Если (Value.IsCell() && Value.AsCell().IsDeeplyMutable())
218     Возвращает Value.AsCell().Freeze(Context, Task)
220 Вызывает V_RETURN(Value)
```

<a id="sym-1261996"></a>

## Verse::VValueObject::NewUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueObjectInline.h, строка 22 · function

```
VValueObject & Verse::VValueObject::NewUninitialized(FAllocationContext Context,VEmergentType & InEmergentType)
```

Границы Ctags · строки 22–25

```
24 Возвращает *new (AllocateCell(Context, *InEmergentType.CppClassInfo, InEmergentType.Shape->NumIndexedFields)) VValueObject(Context, InEmergentType)
```

<a id="sym-1261997"></a>

## Verse::VValueObject::VValueObject

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueObjectInline.h, строка 27 · function

```
Verse::VValueObject::VValueObject(FAllocationContext Context,VEmergentType & InEmergentType)
```

AST · строки 27–39

```
28 Инициализирует — : VObject(Context, InEmergentType)
32 Объявляет — VRestValue* Data = GetFieldData(*InEmergentType.CppClassInfo);
33 Объявляет — const uint64 NumIndexedFields = InEmergentType.Shape->NumIndexedFields;
34 Цикл — for (uint64 Index = 0; Index < NumIndexedFields; ++Index)
37   Операция — new (&Data[Index]) VRestValue(0)
```

<a id="sym-1261998"></a>

## Verse::VValueObject::CreateFieldCached

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueObjectInline.h, строка 41 · function

```
bool Verse::VValueObject::CreateFieldCached(FAllocationContext Context,FCreateFieldCacheCase Cache)
```

AST · строки 41–57

```
43 Выбор ветви — switch (Cache.Kind)
45   Ветка FCreateFieldCacheCase::EKind::ValueObjectField
47     Объявляет — bool bNewField = EmergentTypeOffset != Cache.NextEmergentTypeOffset;
48     Если (bNewField)
50       Вызывает SetEmergentType(Context, FHeap::EmergentTypeOffsetToPtr(Cache.NextEmergentTypeOffset))
52     Возвращает bNewField
54   Ветка default
55     Возвращает false
```

<a id="sym-1261999"></a>

## Verse::VValueObject::CreateField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMValueObjectInline.h, строка 59 · function

```
bool Verse::VValueObject::CreateField(FAllocationContext Context,VUniqueString & Name,FCreateFieldCacheCase * OutCacheCase)
```

AST · строки 59–127

```
65 Объявляет — VEmergentType* EmergentType = GetEmergentType();
66 Вызывает V_DIE_UNLESS(EmergentType)
67 Объявляет — const VShape* Shape = EmergentType->Shape.Get();
68 Вызывает V_DIE_UNLESS(Shape)
69 Объявляет — int32 FieldIndex = Shape->GetFieldIndex(Name);
70 Вызывает V_DIE_UNLESS(FieldIndex != INDEX_NONE)
71 Объявляет — const VShape::VEntry& Field = Shape->GetField(FieldIndex);
74 Вызывает V_DIE_IF_MSG(Field.IsProperty(), "`VValueObject::CreateField` was called for a native property: %s! This should be done through `VNativeConstructorWrapper::CreateField` instead!", *Name.AsString())
76 Если (Field.Type == EFieldType::Constant)
78   Вызывает V_DIE_IF(Field.Value.Get().IsUninitialized())
79   Если (Field.Value.Get().IsCellOfType<VAccessor>())
82     Если (!EmergentType->IsFieldCreated(FieldIndex))
84       Объявляет — VEmergentType* NewType = EmergentType->MarkFieldAsCreated(Context, FieldIndex);
85       Вызывает SetEmergentType(Context, NewType)
86       Если (OutCacheCase)
88         Записывает в OutCacheCase->Kind значение FCreateFieldCacheCase::EKind::ValueObjectField
89         Записывает в OutCacheCase->FieldIndex значение FieldIndex
90         Записывает в OutCacheCase->NextEmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(NewType)
92       Возвращает true
95   Если (OutCacheCase)
97     Записывает в OutCacheCase->Kind значение FCreateFieldCacheCase::EKind::ValueObjectConstant
99   Возвращает false
102 Если (Field.Type == EFieldType::Offset)
104   Если (EmergentType->IsFieldCreated(FieldIndex))
106     Если (OutCacheCase)
108       Записывает в OutCacheCase->Kind значение FCreateFieldCacheCase::EKind::ValueObjectField
109       Записывает в OutCacheCase->FieldIndex значение FieldIndex
110       Записывает в OutCacheCase->NextEmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(EmergentType)
112     Возвращает false
115   Объявляет — VEmergentType* NewType = EmergentType->MarkFieldAsCreated(Context, FieldIndex);
116   Вызывает SetEmergentType(Context, NewType)
117   Если (OutCacheCase)
119     Записывает в OutCacheCase->Kind значение FCreateFieldCacheCase::EKind::ValueObjectField
120     Записывает в OutCacheCase->FieldIndex значение FieldIndex
121     Записывает в OutCacheCase->NextEmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(NewType)
123   Возвращает true
126 Вызывает V_DIE("%s has an unsupported field type!", *Name.AsString())
```

<a id="sym-1262000"></a>

## UVerseClass::GetVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMVerseClassInline.h, строка 8 · function

```
Verse::VClass * UVerseClass::GetVerseClass(Verse::FAllocationContext Context,UClass * Class)
```

AST · строки 8–23

```
10 Объявляет — using namespace Verse;
11 Если (UVerseClass* VerseClass = Cast<UVerseClass>(Class))
13   Возвращает VerseClass->Class.Get()
15 Иначе
15   Если (VNamedType* Type = GlobalProgram->LookupImport(Context, Class))
17     Возвращает &Type->StaticCast<VClass>()
19   Иначе
21     Возвращает nullptr
```


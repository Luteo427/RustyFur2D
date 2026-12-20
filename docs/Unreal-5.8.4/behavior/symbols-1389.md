# Записи 1388001–1389000

[По модулям](README.md) · [Предыдущий том](symbols-1388.md) · [Следующий том](symbols-1390.md)

<a id="sym-1388001"></a>

## TLocklessGrowingStorage::GetAllocatedSize

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 50 · function

```
uint32 TLocklessGrowingStorage::GetAllocatedSize() const
```

AST · строки 50–61

```
58 Объявляет — constexpr uint32 PerItemBytes = sizeof(T) + sizeof(void*);
59 Объявляет — const int32 ClampedItemCount = FMath::Max<int32>(0, ItemCount.load(std::memory_order_relaxed));
60 Возвращает static_cast<uint32>(ClampedItemCount) * PerItemBytes
```

<a id="sym-1388002"></a>

## FSimpleStreamableAssetManager::FScopedLock::FScopedLock

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 92 · function

```
FSimpleStreamableAssetManager::FScopedLock::FScopedLock(FCriticalSection * InCriticalSection,bool bInShouldLock)
```

AST · строки 92–102

```
93 Инициализирует — : CriticalSection(InCriticalSection) // GetCriticalSection() returns nullptr while Instance is null (pre-Init / post-Shutdown); // fold the null check into bShouldLock so Lock/Unlock are only issued on a live CS. , bShouldLock(bInShouldLock && InCriticalSection != nullptr)
98 Если (bShouldLock)
100   Вызывает CriticalSection->Lock()
```

<a id="sym-1388003"></a>

## FSimpleStreamableAssetManager::FScopedLock::~FScopedLock

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 103 · function

```
FSimpleStreamableAssetManager::FScopedLock::~FScopedLock()
```

AST · строки 103–109

```
105 Если (bShouldLock)
107   Вызывает CriticalSection->Unlock()
```

<a id="sym-1388004"></a>

## FSimpleStreamableAssetManager::FUnregister::FUnregister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 135 · prototype

```
FSimpleStreamableAssetManager::FUnregister::FUnregister()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388005"></a>

## FSimpleStreamableAssetManager::FUnregister::FUnregister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 136 · prototype

```
FSimpleStreamableAssetManager::FUnregister::FUnregister(const FUnregister &)
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388006"></a>

## FSimpleStreamableAssetManager::FUnregister::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 137 · prototype

```
FUnregister & FSimpleStreamableAssetManager::FUnregister::operator =(const FUnregister &)
```

Явное объявление · строки 137–137

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388007"></a>

## FSimpleStreamableAssetManager::FUnregister::FUnregister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 138 · prototype

```
FSimpleStreamableAssetManager::FUnregister::FUnregister(FUnregister &&)
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388008"></a>

## FSimpleStreamableAssetManager::FUnregister::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 139 · prototype

```
FUnregister & FSimpleStreamableAssetManager::FUnregister::operator =(FUnregister &&)
```

Явное объявление · строки 139–139

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388009"></a>

## FSimpleStreamableAssetManager::FUnregister::FUnregister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 141 · function

```
FSimpleStreamableAssetManager::FUnregister::FUnregister(FSSAMPrimitiveHandle InPrimitiveHandle,const void * InDebugObject=nullptr)
```

AST · строки 141–146

```
142 Инициализирует — : PrimitiveHandle(InPrimitiveHandle) #if SIMPLE_STREAMABLE_ASSET_MANAGER_ALLOW_DEBUG_POINTER , ObjectKey(reinterpret_cast<UPTRINT>(InDebugObject))
146 Пустое тело функции.
```

<a id="sym-1388010"></a>

## FSimpleStreamableAssetManager::FUpdateLastRenderTime::FUpdateLastRenderTime

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 161 · prototype

```
FSimpleStreamableAssetManager::FUpdateLastRenderTime::FUpdateLastRenderTime()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388011"></a>

## FSimpleStreamableAssetManager::FUpdateLastRenderTime::FUpdateLastRenderTime

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 162 · prototype

```
FSimpleStreamableAssetManager::FUpdateLastRenderTime::FUpdateLastRenderTime(const FUpdateLastRenderTime &)
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388012"></a>

## FSimpleStreamableAssetManager::FUpdateLastRenderTime::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 163 · prototype

```
FUpdateLastRenderTime & FSimpleStreamableAssetManager::FUpdateLastRenderTime::operator =(const FUpdateLastRenderTime &)
```

Явное объявление · строки 163–163

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388013"></a>

## FSimpleStreamableAssetManager::FUpdateLastRenderTime::FUpdateLastRenderTime

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 164 · prototype

```
FSimpleStreamableAssetManager::FUpdateLastRenderTime::FUpdateLastRenderTime(FUpdateLastRenderTime &&)
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388014"></a>

## FSimpleStreamableAssetManager::FUpdateLastRenderTime::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 165 · prototype

```
FUpdateLastRenderTime & FSimpleStreamableAssetManager::FUpdateLastRenderTime::operator =(FUpdateLastRenderTime &&)
```

Явное объявление · строки 165–165

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388015"></a>

## FSimpleStreamableAssetManager::FUpdateLastRenderTime::FUpdateLastRenderTime

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 168 · function

```
FSimpleStreamableAssetManager::FUpdateLastRenderTime::FUpdateLastRenderTime(const T * InObject,const float InLastRenderedTime)
```

AST · строки 168–174

```
169 Инициализирует — : PrimitiveHandle(InObject->GetSSAMPrimitiveHandle()) #if SIMPLE_STREAMABLE_ASSET_MANAGER_ALLOW_DEBUG_POINTER , ObjectKey(reinterpret_cast<UPTRINT>(InObject)) #endif , LastRenderedTime(InLastRenderedTime)
174 Пустое тело функции.
```

<a id="sym-1388016"></a>

## FSimpleStreamableAssetManager::FUpdate::FUpdate

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 195 · prototype

```
FSimpleStreamableAssetManager::FUpdate::FUpdate()
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388017"></a>

## FSimpleStreamableAssetManager::FUpdate::FUpdate

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 196 · prototype

```
FSimpleStreamableAssetManager::FUpdate::FUpdate(const FUpdate &)
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388018"></a>

## FSimpleStreamableAssetManager::FUpdate::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 197 · prototype

```
FUpdate & FSimpleStreamableAssetManager::FUpdate::operator =(const FUpdate &)
```

Явное объявление · строки 197–197

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388019"></a>

## FSimpleStreamableAssetManager::FUpdate::FUpdate

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 198 · prototype

```
FSimpleStreamableAssetManager::FUpdate::FUpdate(FUpdate &&)
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388020"></a>

## FSimpleStreamableAssetManager::FUpdate::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 199 · prototype

```
FUpdate & FSimpleStreamableAssetManager::FUpdate::operator =(FUpdate &&)
```

Явное объявление · строки 199–199

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388021"></a>

## FSimpleStreamableAssetManager::FUpdate::FUpdate

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 202 · function

```
FSimpleStreamableAssetManager::FUpdate::FUpdate(const T * InObject,const FBoxSphereBounds & InBounds,float InStreamingScaleFactor,const float InMinDistance,const float InMaxDistance,const float InLastRenderedTime,bool InForceMipStreaming)
```

AST · строки 202–217

```
207 Инициализирует — : PrimitiveHandle(InObject->GetSSAMPrimitiveHandle()) , ObjectBounds(InBounds) #if SIMPLE_STREAMABLE_ASSET_MANAGER_ALLOW_DEBUG_POINTER , ObjectKey(reinterpret_cast<UPTRINT>(InObject)) #endif , StreamingScaleFactor(InStreamingScaleFactor) , MinDistance(InMinDistance) , MaxDistance(InMaxDistance) , LastRenderedTime(InLastRenderedTime) , bForceMipStreaming(InForceMipStreaming)
217 Пустое тело функции.
```

<a id="sym-1388022"></a>

## FSimpleStreamableAssetManager::FRegister::FRegister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 230 · prototype

```
FSimpleStreamableAssetManager::FRegister::FRegister()
```

Явное объявление · строки 230–230

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388023"></a>

## FSimpleStreamableAssetManager::FRegister::FRegister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 231 · prototype

```
FSimpleStreamableAssetManager::FRegister::FRegister(const FRegister &)
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388024"></a>

## FSimpleStreamableAssetManager::FRegister::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 232 · prototype

```
FRegister & FSimpleStreamableAssetManager::FRegister::operator =(const FRegister &)
```

Явное объявление · строки 232–232

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388025"></a>

## FSimpleStreamableAssetManager::FRegister::FRegister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 233 · prototype

```
FSimpleStreamableAssetManager::FRegister::FRegister(FRegister &&)
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388026"></a>

## FSimpleStreamableAssetManager::FRegister::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 234 · prototype

```
FRegister & FSimpleStreamableAssetManager::FRegister::operator =(FRegister &&)
```

Явное объявление · строки 234–234

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388027"></a>

## FSimpleStreamableAssetManager::FRegister::FRegister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 235 · prototype

```
FSimpleStreamableAssetManager::FRegister::FRegister(const FPrimitiveSceneProxy *,const FMatrix & InRenderMatrix,const FBoxSphereBounds & InBounds)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354851)

<a id="sym-1388028"></a>

## FSimpleStreamableAssetManager::FRegister::FRegister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 236 · prototype

```
FSimpleStreamableAssetManager::FRegister::FRegister(const UPrimitiveComponent *,const TArray<FStreamingRenderAssetPrimitiveInfo> & Assets)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354852)

<a id="sym-1388029"></a>

## FSimpleStreamableAssetManager::operator ==

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 264 · function

```
bool FSimpleStreamableAssetManager::operator ==(const FAssetRecord & A,const FAssetRecord & B)
```

Результат определяет оператор == для левого операнда A.AssetHandle и правого операнда B.AssetHandle.

AST · строки 264–264

```
264 Возвращает A.AssetHandle == B.AssetHandle
```

<a id="sym-1388030"></a>

## FSimpleStreamableAssetManager::GetTypeHash

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 265 · function

```
uint32 FSimpleStreamableAssetManager::GetTypeHash(const FAssetRecord & Object)
```

Возвращает результат GetTypeHash с аргументами Object.AssetHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает GetTypeHash(Object.AssetHandle)
```

<a id="sym-1388031"></a>

## FSimpleStreamableAssetManager::operator ==

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 277 · function

```
bool FSimpleStreamableAssetManager::operator ==(const FRemovedAssetRecord & A,const FRemovedAssetRecord & B)
```

Результат определяет оператор == для левого операнда A.AssetHandle и правого операнда B.AssetHandle.

AST · строки 277–277

```
277 Возвращает A.AssetHandle == B.AssetHandle
```

<a id="sym-1388032"></a>

## FSimpleStreamableAssetManager::TSimpleSparseArray::Add

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 288 · function

```
int32 FSimpleStreamableAssetManager::TSimpleSparseArray::Add(T && InElement)
```

AST · строки 288–301

```
290 Если (UsedElementsCount == UsedElements.Num())
292   Вызывает UsedElements.Add(false, GSimpleStreamableAssetManagerSparseArrayGrowSize)
293   Вызывает Elements.AddDefaulted(GSimpleStreamableAssetManagerSparseArrayGrowSize)
295 Объявляет — const int32 Index = UsedElements.FindAndSetFirstZeroBit(FreeElementIndexHint);
296 Вызывает check(Index != INDEX_NONE)
297 Записывает в FreeElementIndexHint значение Index + 1
298 Операция — ++UsedElementsCount
299 Записывает в Elements[Index] значение MoveTemp(InElement)
300 Возвращает Index
```

<a id="sym-1388033"></a>

## FSimpleStreamableAssetManager::TSimpleSparseArray::Reset

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 303 · function

```
void FSimpleStreamableAssetManager::TSimpleSparseArray::Reset(int32 Index)
```

AST · строки 303–312

```
305 Если (UsedElements.Num() > Index && UsedElements[Index])
307   Записывает в UsedElements[Index] значение false
308   Записывает в FreeElementIndexHint значение FMath::Min(FreeElementIndexHint, Index)
309   Записывает в Elements[Index] значение T{}
310   Операция — --UsedElementsCount
```

<a id="sym-1388034"></a>

## FSimpleStreamableAssetManager::TSimpleSparseArray::Empty

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 314 · function

```
void FSimpleStreamableAssetManager::TSimpleSparseArray::Empty()
```

AST · строки 314–320

```
316 Записывает в FreeElementIndexHint значение 0
317 Записывает в UsedElementsCount значение 0
318 Вызывает UsedElements.Empty()
319 Вызывает Elements.Empty()
```

<a id="sym-1388035"></a>

## FSimpleStreamableAssetManager::TSimpleSparseArray::Num

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 322 · function

```
int32 FSimpleStreamableAssetManager::TSimpleSparseArray::Num() const
```

AST · строки 322–322

```
322 Возвращает UsedElementsCount
```

<a id="sym-1388036"></a>

## FSimpleStreamableAssetManager::TSimpleSparseArray::GetAllocatedSize

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 324 · function

```
SIZE_T FSimpleStreamableAssetManager::TSimpleSparseArray::GetAllocatedSize(void) const
```

AST · строки 324–329

```
326 Возвращает sizeof(TSimpleSparseArray) + UsedElements.GetAllocatedSize() + Elements.GetAllocatedSize()
```

<a id="sym-1388037"></a>

## FSimpleStreamableAssetManager::TSimpleSparseArray::GetSparseView

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 340 · function

```
TConstArrayView<T> FSimpleStreamableAssetManager::TSimpleSparseArray::GetSparseView() const
```

AST · строки 340–344

```
342 Объявляет — const int32 Max = UsedElements.FindLast(true);
343 Возвращает TConstArrayView<T>{ Elements.GetData(), Max + 1}
```

<a id="sym-1388038"></a>

## FSimpleStreamableAssetManager::AllocatePrimitiveHandle

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 379 · function

```
FSSAMPrimitiveHandle FSimpleStreamableAssetManager::AllocatePrimitiveHandle()
```

Возвращает результат PrimitiveHandleTable.Allocate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает PrimitiveHandleTable.Allocate()
```

<a id="sym-1388039"></a>

## FSimpleStreamableAssetManager::GetPrimitiveRegistrationIndex

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 380 · function

```
int32 FSimpleStreamableAssetManager::GetPrimitiveRegistrationIndex(FSSAMPrimitiveHandle Handle) const
```

Возвращает результат PrimitiveHandleTable.GetIndex с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает PrimitiveHandleTable.GetIndex(Handle)
```

<a id="sym-1388040"></a>

## FSimpleStreamableAssetManager::SetPrimitiveRegistrationIndex

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 381 · function

```
void FSimpleStreamableAssetManager::SetPrimitiveRegistrationIndex(FSSAMPrimitiveHandle Handle,int32 Index)
```

Передаёт управление PrimitiveHandleTable.SetIndex с аргументами Handle, Index. Сам вызов записан как отдельная инструкция.

AST · строки 381–381

```
381 Вызывает PrimitiveHandleTable.SetIndex(Handle, Index)
```

<a id="sym-1388041"></a>

## FSimpleStreamableAssetManager::ReleasePrimitiveHandle

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 382 · function

```
int32 FSimpleStreamableAssetManager::ReleasePrimitiveHandle(FSSAMPrimitiveHandle Handle)
```

Возвращает результат PrimitiveHandleTable.Release с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–382

```
382 Возвращает PrimitiveHandleTable.Release(Handle)
```

<a id="sym-1388042"></a>

## FSimpleStreamableAssetManager::IsPrimitiveHandleLive

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 383 · function

```
bool FSimpleStreamableAssetManager::IsPrimitiveHandleLive(FSSAMPrimitiveHandle Handle) const
```

Возвращает результат PrimitiveHandleTable.IsValid с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает PrimitiveHandleTable.IsValid(Handle)
```

<a id="sym-1388043"></a>

## FSimpleStreamableAssetManager::AssignPrimitiveHandle

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 388 · prototype

```
void FSimpleStreamableAssetManager::AssignPrimitiveHandle(FPrimitiveSceneProxy * Proxy,UPrimitiveComponent * Component,FSSAMPrimitiveHandle PrimitiveHandle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354856)

Комментарий исходника

```
Primitive-handle field sync between proxy and component. Private because only SSAM's own
 Register / Unregister drive this -- external code never directly stamps or
 clears the handle field on a proxy/component.
```

<a id="sym-1388044"></a>

## FSimpleStreamableAssetManager::ClearPrimitiveHandle

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 389 · prototype

```
FSSAMPrimitiveHandle FSimpleStreamableAssetManager::ClearPrimitiveHandle(FPrimitiveSceneProxy * Proxy,UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354857)

<a id="sym-1388045"></a>

## FSimpleStreamableAssetManager::RegisterRecord

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 422 · prototype

```
void FSimpleStreamableAssetManager::RegisterRecord(FRegister & Record)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354867)

<a id="sym-1388046"></a>

## FSimpleStreamableAssetManager::UpdateRecord

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 423 · prototype

```
void FSimpleStreamableAssetManager::UpdateRecord(FUpdate & Record)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354869)

<a id="sym-1388047"></a>

## FSimpleStreamableAssetManager::UpdateRecord

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 424 · prototype

```
void FSimpleStreamableAssetManager::UpdateRecord(FUpdateLastRenderTime & Record)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354870)

<a id="sym-1388048"></a>

## FSimpleStreamableAssetManager::UnregisterRecord

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 425 · prototype

```
void FSimpleStreamableAssetManager::UnregisterRecord(FUnregister & Record)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354871)

<a id="sym-1388049"></a>

## FSimpleStreamableAssetManager::PushRegisterRecord

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 429 · prototype

```
void FSimpleStreamableAssetManager::PushRegisterRecord(FRegister && Record)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354858)

Комментарий исходника

```
Low-level record-queue primitives. Direct callers bypass the fallback-queueing logic in
Register() and the handle-clearing logic in Unregister() -- internal SSAM use only.
```

<a id="sym-1388050"></a>

## FSimpleStreamableAssetManager::PushUnregisterRecord

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 430 · prototype

```
void FSimpleStreamableAssetManager::PushUnregisterRecord(FUnregister && Record)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354859)

<a id="sym-1388051"></a>

## FSimpleStreamableAssetManager::PushUpdateRecord

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 431 · prototype

```
void FSimpleStreamableAssetManager::PushUpdateRecord(FUpdate && Record)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354860)

<a id="sym-1388052"></a>

## FSimpleStreamableAssetManager::PushUpdateLastRenderTimeRecord

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 432 · prototype

```
void FSimpleStreamableAssetManager::PushUpdateLastRenderTimeRecord(FUpdateLastRenderTime && Record)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354861)

<a id="sym-1388053"></a>

## FSimpleStreamableAssetManager::SetBounds

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 435 · prototype

```
void FSimpleStreamableAssetManager::SetBounds(int32 BoundsIndex,const FBoxSphereBounds & Bounds,uint32 PackedRelativeBox,float StreamingScaleFactor,float LastRenderTime,const FVector4 & RangeOrigin,float MinDistanceSq,float MinRangeSq,float MaxRangeSq)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354873)

Комментарий исходника

```
** Variables to manage Bounds registration ** //
```

<a id="sym-1388054"></a>

## FSimpleStreamableAssetManager::GetBounds

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 436 · prototype

```
FBoxSphereBounds FSimpleStreamableAssetManager::GetBounds(int32 BoundsIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354874)

<a id="sym-1388055"></a>

## FSimpleStreamableAssetManager::AddRenderAssetElements

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 447 · prototype

```
void FSimpleStreamableAssetManager::AddRenderAssetElements(const TArrayView<FRegisteredAsset> & RegisteredAssets,int32 ObjectRegistrationIndex,bool bForceMipStreaming)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354875)

<a id="sym-1388056"></a>

## FSimpleStreamableAssetManager::RemoveRenderAssetElements

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 448 · prototype

```
void FSimpleStreamableAssetManager::RemoveRenderAssetElements(int32 ObjectRegistrationIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354877)

<a id="sym-1388057"></a>

## FSimpleStreamableAssetManager::TrySetLastRenderTime

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 451 · prototype

```
void FSimpleStreamableAssetManager::TrySetLastRenderTime(int32 BoundsIndex,float LastRenderTime)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354872)

Комментарий исходника

```
Used to update last render time
```

<a id="sym-1388058"></a>

## FSimpleStreamableAssetManager::GetRenderAssetScreenSize_Impl

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 456 · prototype

```
void FSimpleStreamableAssetManager::GetRenderAssetScreenSize_Impl(EStreamableRenderAssetType AssetType,const int32 InAssetIndex,float & MaxSize,float & MaxSize_VisibleOnly,int32 & MaxNumForcedLODs,const float MaxAssetSize,const int32 MaxAllowedMip,const TCHAR * LogPrefix) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354878)

<a id="sym-1388059"></a>

## FSimpleStreamableAssetManager::UpdateBoundSizes_Impl

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 466 · prototype

```
void FSimpleStreamableAssetManager::UpdateBoundSizes_Impl(const TArray<FStreamingViewInfo> & ViewInfos,const TArray<FStreamingViewInfoExtra,TInlineAllocator<4>> & ViewInfoExtras,float LastUpdateTime,const FRenderAssetStreamingSettings & Settings)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354879)

<a id="sym-1388060"></a>

## FSimpleStreamableAssetManager::GetDistanceAndRange

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 472 · prototype

```
void FSimpleStreamableAssetManager::GetDistanceAndRange(const FUpdate & Record,float & MinDistanceSq,float & MinRangeSq,float & MaxRangeSq)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354850)

<a id="sym-1388061"></a>

## FSimpleStreamableAssetManager::UpdateTask_Async

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 476 · prototype

```
void FSimpleStreamableAssetManager::UpdateTask_Async()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354866)

<a id="sym-1388062"></a>

## FSimpleStreamableAssetManager::GetAssetReferenceBounds_Impl

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 478 · prototype

```
void FSimpleStreamableAssetManager::GetAssetReferenceBounds_Impl(const UStreamableRenderAsset * Asset,TArray<FBox> & AssetBoxes) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354864)

<a id="sym-1388063"></a>

## FSimpleStreamableAssetManager::GetAllocatedSize_Impl

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 479 · prototype

```
uint32 FSimpleStreamableAssetManager::GetAllocatedSize_Impl() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354865)

<a id="sym-1388064"></a>

## FSimpleStreamableAssetManager::EnqueueOrReleaseCapturedHandle

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 481 · prototype

```
void FSimpleStreamableAssetManager::EnqueueOrReleaseCapturedHandle(FSSAMAssetHandle CapturedHandle,UStreamableRenderAsset * DebugAsset)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354842)

<a id="sym-1388065"></a>

## FSimpleStreamableAssetManager::GetCriticalSection

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 483 · function

```
FCriticalSection * FSimpleStreamableAssetManager::GetCriticalSection()
```

AST · строки 483–483

```
483 Возвращает Instance ? &Instance->CriticalSection : nullptr
```

<a id="sym-1388066"></a>

## FSimpleStreamableAssetManager::AllocateAssetHandle

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 487 · prototype

```
FSSAMAssetHandle FSimpleStreamableAssetManager::AllocateAssetHandle()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354835)

Комментарий исходника

```
Asset handle lifecycle. Callable from any thread, including before Init and after Shutdown.
 The asset table is a process-lifetime singleton so there is no "no instance" failure mode.
```

<a id="sym-1388067"></a>

## FSimpleStreamableAssetManager::ReleaseAssetHandle

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 488 · prototype

```
int32 FSimpleStreamableAssetManager::ReleaseAssetHandle(FSSAMAssetHandle Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354838)

<a id="sym-1388068"></a>

## FSimpleStreamableAssetManager::QueueRegisteredAssetHandleRelease

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 496 · prototype

```
void FSimpleStreamableAssetManager::QueueRegisteredAssetHandleRelease(FSSAMAssetHandle Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354844)

Комментарий исходника

```
Queue a captured asset handle for release through the standard RemovedAssetsRecords drain.
 Use this instead of ReleaseAssetHandle when the caller owns a handle that may have an
 active AssetIndex with bound elements -- the drain is what clears AssetUsedIndices /
 AssetIndexToBounds4Index / AssetIndexToHandle. Releasing such a handle directly orphans
 the FAssetBoundElement rows and permanently pins the AssetIndex slot.
 Falls back to direct release when Instance is null (no drain to process the record).
```

<a id="sym-1388069"></a>

## FSimpleStreamableAssetManager::IsAssetRegistered

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 500 · prototype

```
bool FSimpleStreamableAssetManager::IsAssetRegistered(FSSAMAssetHandle Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354839)

Комментарий исходника

```
Cheap predicate for "is this asset tracked by SSAM". Hides the INDEX_NONE sentinel from
 external callers; returns false for default-constructed or stale handles.
```

<a id="sym-1388070"></a>

## FSimpleStreamableAssetManager::GetAssetRegistrationIndex

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 505 · prototype

```
int32 FSimpleStreamableAssetManager::GetAssetRegistrationIndex(FSSAMAssetHandle Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354836)

Комментарий исходника

```
Asset registration index accessors. Module-internal (no ENGINE_API export): the raw index
 is an implementation detail of SSAM's arrays. Tests in Engine/Private/Tests call these
 directly; other modules should use the handle-taking operations above.
```

<a id="sym-1388071"></a>

## FSimpleStreamableAssetManager::SetAssetRegistrationIndex

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 506 · prototype

```
void FSimpleStreamableAssetManager::SetAssetRegistrationIndex(FSSAMAssetHandle Handle,int32 NewIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354837)

<a id="sym-1388072"></a>

## FSimpleStreamableAssetManager::Register

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 512 · prototype

```
void FSimpleStreamableAssetManager::Register(IPrimitiveComponent * ComponentInterface,FPrimitiveSceneProxy * SceneProxy,const FMatrix & RenderMatrix,const FBoxSphereBounds & WorldBounds)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354853)

Комментарий исходника

```
Primary registration entry point. Safe to call from GT, ParallelGT, and from true worker
 threads (FastGeo). True-worker callers must guarantee that every UStreamableRenderAsset
 reached via FPrimitiveSceneProxy::GetStreamableRenderAssetInfo remains GC-reachable for
 the full lifetime of this call -- see the block comment at FRegister::FRegister in the .cpp.
```

<a id="sym-1388073"></a>

## FSimpleStreamableAssetManager::Unregister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 513 · prototype

```
void FSimpleStreamableAssetManager::Unregister(IPrimitiveComponent * ComponentInterface,FPrimitiveSceneProxy * SceneProxy)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354854)

<a id="sym-1388074"></a>

## FSimpleStreamableAssetManager::UpdateStreamingState

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 525 · prototype

```
void FSimpleStreamableAssetManager::UpdateStreamingState(const FPrimitiveSceneProxy * Proxy,const FMatrix & LocalToWorld,const FBoxSphereBounds & WorldBounds)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354862)

Комментарий исходника

```
Refresh the streaming-relevant state for a registered primitive: bounds, streaming scale
 factor (derived from LocalToWorld), MinDrawDistance, MaxDrawDistance, on-screen
 LastRenderTime, and ForceMipStreaming. Callers only supply transform + bounds; everything
 else is pulled from the proxy. No-op if SSAM is disabled or the proxy isn't registered.

 Does NOT re-walk GetStreamableRenderAssetInfo -- the registered asset set is fixed at
 Register time. If the proxy's asset set has changed (different materials, swapped meshes,
 etc.), the caller must Unregister and Register again; UpdateStreamingState alone will
 leave SSAM tracking the original asset set. The normal proxy-recreation path
 (RecreateRenderState_Concurrent) handles this implicitly via Unregister + Register.
```

<a id="sym-1388075"></a>

## FSimpleStreamableAssetManager::UpdateLastRenderTime

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 529 · prototype

```
void FSimpleStreamableAssetManager::UpdateLastRenderTime(const FPrimitiveSceneProxy * Proxy,float CurrentWorldTime)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354863)

Комментарий исходника

```
Last-rendered-time update. No-op if SSAM is disabled, visibility tracking is off, or the
 proxy isn't registered.
```

<a id="sym-1388076"></a>

## FSimpleStreamableAssetManager::RecoverMissedUnregister

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 534 · prototype

```
void FSimpleStreamableAssetManager::RecoverMissedUnregister(FSSAMPrimitiveHandle Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354855)

Комментарий исходника

```
Recovery path for component / proxy teardown that discovers a still-live SSAM handle
 (a missed Unregister). The caller has already cleared its handle field; this queues an
 unregister so the streaming arrays drop their references and the slot is reclaimed.
```

<a id="sym-1388077"></a>

## FSimpleStreamableAssetManager::IsEnabled

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 536 · function

```
bool FSimpleStreamableAssetManager::IsEnabled()
```

Результат определяет оператор != для левого операнда GUseSimpleStreamableAssetManager и правого операнда 0.

AST · строки 536–536

```
536 Возвращает GUseSimpleStreamableAssetManager != 0
```

<a id="sym-1388078"></a>

## FSimpleStreamableAssetManager::ShouldConsiderVisibility

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 537 · function

```
bool FSimpleStreamableAssetManager::ShouldConsiderVisibility()
```

Результат определяет оператор != для левого операнда GSimpleStreamableAssetManagerConsiderVisibility и правого операнда 0.

AST · строки 537–537

```
537 Возвращает GSimpleStreamableAssetManagerConsiderVisibility != 0
```

<a id="sym-1388079"></a>

## FSimpleStreamableAssetManager::Init

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 538 · prototype

```
void FSimpleStreamableAssetManager::Init()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354833)

<a id="sym-1388080"></a>

## FSimpleStreamableAssetManager::Shutdown

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 539 · prototype

```
void FSimpleStreamableAssetManager::Shutdown()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354834)

<a id="sym-1388081"></a>

## FSimpleStreamableAssetManager::Process

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 540 · prototype

```
void FSimpleStreamableAssetManager::Process()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354840)

<a id="sym-1388082"></a>

## FSimpleStreamableAssetManager::ProcessFallbackRegistrations_GameThread

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 541 · prototype

```
void FSimpleStreamableAssetManager::ProcessFallbackRegistrations_GameThread()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354841)

<a id="sym-1388083"></a>

## FSimpleStreamableAssetManager::UnregisterAsset

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 543 · prototype

```
void FSimpleStreamableAssetManager::UnregisterAsset(UStreamableRenderAsset * InAsset)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354843)

<a id="sym-1388084"></a>

## FSimpleStreamableAssetManager::GetAllocatedSize

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 545 · prototype

```
uint32 FSimpleStreamableAssetManager::GetAllocatedSize()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354845)

<a id="sym-1388085"></a>

## FSimpleStreamableAssetManager::UpdateBoundSizes

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 547 · prototype

```
void FSimpleStreamableAssetManager::UpdateBoundSizes(const TArray<FStreamingViewInfo> & ViewInfos,const TArray<FStreamingViewInfoExtra,TInlineAllocator<4>> & ViewInfoExtras,float LastUpdateTime,const FRenderAssetStreamingSettings & Settings)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354848)

<a id="sym-1388086"></a>

## FSimpleStreamableAssetManager::GetRenderAssetScreenSize

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 556 · prototype

```
void FSimpleStreamableAssetManager::GetRenderAssetScreenSize(EStreamableRenderAssetType AssetType,FSSAMAssetHandle Handle,float & MaxSize,float & MaxSize_VisibleOnly,int32 & MaxNumForcedLODs,const float MaxAssetSize,const int32 MaxAllowedMip,const TCHAR * LogPrefix)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354849)

Комментарий исходника

```
Screen-size query for a tracked asset. Takes a handle so callers never touch the internal
 registration index. No-op (leaves out-params unchanged) when the handle is invalid, stale,
 or unregistered.
```

<a id="sym-1388087"></a>

## FSimpleStreamableAssetManager::GetAssetReferenceBounds

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 566 · prototype

```
void FSimpleStreamableAssetManager::GetAssetReferenceBounds(const UStreamableRenderAsset * Asset,TArray<FBox> & AssetBoxes)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354846)

<a id="sym-1388088"></a>

## FSimpleStreamableAssetManager::GetStreamingScaleFactor

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 568 · prototype

```
float FSimpleStreamableAssetManager::GetStreamingScaleFactor(const FPrimitiveSceneProxy * Object,const FMatrix & LocalToWorld)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354847)

<a id="sym-1388089"></a>

## TSSAMHandle::IsStale

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 574 · function

```
bool TSSAMHandle::IsStale() const
```

AST · строки 574–577

```
576 Возвращает IsValid() && !FSimpleStreamableAssetManager::AssetHandleTable.IsValid(*this)
```

<a id="sym-1388090"></a>

## TSSAMHandle::IsStale

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 580 · function

```
bool TSSAMHandle::IsStale() const
```

AST · строки 580–592

```
582 Если (!IsValid())
584   Возвращает false
587 Если (!FSimpleStreamableAssetManager::Instance)
589   Возвращает true
591 Возвращает !FSimpleStreamableAssetManager::Instance->PrimitiveHandleTable.IsValid(*this)
```

<a id="sym-1388091"></a>

## TSSAMHandle::IsValid

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 26 · function

```
bool TSSAMHandle::IsValid() const
```

Результат определяет оператор != для левого операнда SlotIndex и правого операнда INVALID_SLOT.

AST · строки 26–26

```
26 Возвращает SlotIndex != INVALID_SLOT
```

<a id="sym-1388092"></a>

## TSSAMHandle::IsStale

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 29 · prototype

```
bool TSSAMHandle::IsStale() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1389.md#sym-1388089) · [вариант 2](symbols-1389.md#sym-1388090)

Комментарий исходника

```
True when the handle's slot was released since the handle was minted (generation mismatch).
 Returns false when !IsValid().
```

<a id="sym-1388093"></a>

## TSSAMHandle::Reset

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 31 · function

```
void TSSAMHandle::Reset()
```

AST · строки 31–31

```
31 Записывает в *this значение TSSAMHandle{}
```

<a id="sym-1388094"></a>

## TSSAMHandle::operator ==

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 32 · prototype

```
bool TSSAMHandle::operator ==(const TSSAMHandle &) const
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388095"></a>

## TSSAMHandle::operator !=

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 33 · prototype

```
bool TSSAMHandle::operator !=(const TSSAMHandle &) const
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388096"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 44 · function

```
uint32 GetTypeHash(const TSSAMHandle & Handle)
```

AST · строки 44–47

```
46 Возвращает HashCombineFast(::GetTypeHash(Handle.SlotIndex), ::GetTypeHash(Handle.Generation))
```

<a id="sym-1388097"></a>

## TSSAMAtomicHandle::TSSAMAtomicHandle

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 72 · prototype

```
TSSAMAtomicHandle::TSSAMAtomicHandle()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388098"></a>

## TSSAMAtomicHandle::TSSAMAtomicHandle

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 85 · function

```
TSSAMAtomicHandle::TSSAMAtomicHandle(const TSSAMAtomicHandle &)
```

Передаёт управление Storage.store с аргументами DefaultStorage, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Storage.store(DefaultStorage, std::memory_order_relaxed)
```

<a id="sym-1388099"></a>

## TSSAMAtomicHandle::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 89 · function

```
TSSAMAtomicHandle & TSSAMAtomicHandle::operator =(const TSSAMAtomicHandle &)
```

Границы Ctags · строки 89–93

```
91 Вызывает Storage.store(DefaultStorage, std::memory_order_relaxed)
92 Возвращает *this
```

<a id="sym-1388100"></a>

## TSSAMAtomicHandle::TSSAMAtomicHandle

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 94 · function

```
TSSAMAtomicHandle::TSSAMAtomicHandle(TSSAMAtomicHandle && Other)
```

AST · строки 94–98

```
96 Объявляет — const uint64 Bits = Other.Storage.exchange(DefaultStorage, std::memory_order_relaxed);
97 Вызывает Storage.store(Bits, std::memory_order_relaxed)
```

<a id="sym-1388101"></a>

## TSSAMAtomicHandle::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 99 · function

```
TSSAMAtomicHandle & TSSAMAtomicHandle::operator =(TSSAMAtomicHandle && Other)
```

Границы Ctags · строки 99–104

```
101 Объявляет — const uint64 Bits = Other.Storage.exchange(DefaultStorage, std::memory_order_relaxed);
102 Вызывает Storage.store(Bits, std::memory_order_relaxed)
103 Возвращает *this
```

<a id="sym-1388102"></a>

## TSSAMAtomicHandle::Load

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 106 · function

```
HandleT TSSAMAtomicHandle::Load(std::memory_order Order=std::memory_order_acquire) const
```

AST · строки 106–110

```
108 Объявляет — const uint64 Bits = Storage.load(Order);
109 Возвращает HandleT{ static_cast<uint32>(Bits & 0xFFFFFFFFu), static_cast<uint32>(Bits >> 32) }
```

<a id="sym-1388103"></a>

## TSSAMAtomicHandle::Store

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 111 · function

```
void TSSAMAtomicHandle::Store(HandleT Handle,std::memory_order Order=std::memory_order_release)
```

AST · строки 111–116

```
113 Объявляет — const uint64 Bits = static_cast<uint64>(Handle.SlotIndex) | (static_cast<uint64>(Handle.Generation) << 32);
115 Вызывает Storage.store(Bits, Order)
```

<a id="sym-1388104"></a>

## TSSAMAtomicHandle::Exchange

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 117 · function

```
HandleT TSSAMAtomicHandle::Exchange(HandleT Desired,std::memory_order Order=std::memory_order_acq_rel)
```

AST · строки 117–123

```
119 Объявляет — const uint64 Bits = static_cast<uint64>(Desired.SlotIndex) | (static_cast<uint64>(Desired.Generation) << 32);
121 Объявляет — const uint64 Old = Storage.exchange(Bits, Order);
122 Возвращает HandleT{ static_cast<uint32>(Old & 0xFFFFFFFFu), static_cast<uint32>(Old >> 32) }
```

<a id="sym-1388105"></a>

## TSSAMAtomicHandle::operator HandleT

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 125 · function

```
TSSAMAtomicHandle::operator HandleT() const
```

Возвращает результат Load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–125

```
125 Возвращает Load()
```

<a id="sym-1388106"></a>

## TSSAMAtomicHandle::operator =

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 126 · function

```
TSSAMAtomicHandle & TSSAMAtomicHandle::operator =(HandleT Handle)
```

Границы Ctags · строки 126–126

```
126 Вызывает Store(Handle)
126 Возвращает *this
```

<a id="sym-1388107"></a>

## TSSAMAtomicHandle::operator ==

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 127 · function

```
bool TSSAMAtomicHandle::operator ==(HandleT Other) const
```

AST · строки 127–127

```
127 Возвращает Load() == Other
```

<a id="sym-1388108"></a>

## TSSAMAtomicHandle::operator !=

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 128 · function

```
bool TSSAMAtomicHandle::operator !=(HandleT Other) const
```

AST · строки 128–128

```
128 Возвращает Load() != Other
```

<a id="sym-1388109"></a>

## TSSAMAtomicHandle::IsValid

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 130 · function

```
bool TSSAMAtomicHandle::IsValid() const
```

AST · строки 130–130

```
130 Возвращает Load().IsValid()
```

<a id="sym-1388110"></a>

## TSSAMAtomicHandle::IsStale

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 131 · function

```
bool TSSAMAtomicHandle::IsStale() const
```

AST · строки 131–131

```
131 Возвращает Load().IsStale()
```

<a id="sym-1388111"></a>

## TSSAMAtomicHandle::Reset

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 132 · function

```
void TSSAMAtomicHandle::Reset()
```

Передаёт управление Store с аргументами HandleT{}. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает Store(HandleT{})
```

<a id="sym-1388112"></a>

## TSSAMHandleTable::Allocate

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 182 · function

```
HandleT TSSAMHandleTable::Allocate()
```

AST · строки 182–223

```
184 Объявляет — UE::TUniqueLock Lock(Mutex);
186 Объявляет — uint32 SlotIndex;
187 Объявляет — bool bAllocatedFreshIndex = false;
188 Если (FreeList.Num() > 0)
190   Записывает в SlotIndex значение FreeList.Pop(EAllowShrinking::No)
192 Иначе
197   Записывает в SlotIndex значение NextIndex.load(std::memory_order_relaxed)
198   Записывает в bAllocatedFreshIndex значение true
204 Цикл с условием — while (NextMaterializedItem <= SlotIndex + 1)
206   Вызывает SlotStorage.Alloc(1)
207   Операция — ++NextMaterializedItem
210 Объявляет — FSSAMSlot& Slot = *SlotStorage.GetItem(SlotIndex + 1);
211 Объявляет — const uint32 Generation = Slot.Generation.load(std::memory_order_relaxed);
212 Вызывает Slot.RegistrationIndex.store(INDEX_NONE, std::memory_order_relaxed)
214 Если (bAllocatedFreshIndex)
220   Вызывает NextIndex.store(SlotIndex + 1, std::memory_order_release)
222 Возвращает HandleT{ SlotIndex, Generation }
```

<a id="sym-1388113"></a>

## TSSAMHandleTable::Release

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 233 · function

```
int32 TSSAMHandleTable::Release(HandleT SSAMHandle)
```

AST · строки 233–257

```
235 Если (!SSAMHandle.IsValid())
235   Возвращает INDEX_NONE
236 Объявляет — FSSAMSlot& Slot = *SlotStorage.GetItem(SSAMHandle.SlotIndex + 1);
242 Объявляет — uint32 Expected = SSAMHandle.Generation;
243 Если (!Slot.Generation.compare_exchange_strong(Expected, Expected + 1, std::memory_order_acq_rel, std::memory_order_acquire))
245   Возвращает INDEX_NONE
252 Объявляет — const int32 OldIndex = Slot.RegistrationIndex.exchange(INDEX_NONE, std::memory_order_acq_rel);
254 Объявляет — UE::TUniqueLock Lock(Mutex);
255 Вызывает FreeList.Push(SSAMHandle.SlotIndex)
256 Возвращает OldIndex
```

<a id="sym-1388114"></a>

## TSSAMHandleTable::GetIndex

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 259 · function

```
int32 TSSAMHandleTable::GetIndex(HandleT SSAMHandle) const
```

AST · строки 259–289

```
261 Если (!SSAMHandle.IsValid())
263   Возвращает INDEX_NONE
271 Если (SSAMHandle.SlotIndex >= NextIndex.load(std::memory_order_acquire))
273   Возвращает INDEX_NONE
276 Объявляет — const FSSAMSlot* Slot = SlotStorage.GetItem(SSAMHandle.SlotIndex + 1);
277 Если (!Slot)
279   Возвращает INDEX_NONE
282 Объявляет — const uint32 CurrentGen = Slot->Generation.load(std::memory_order_acquire);
283 Если (CurrentGen != SSAMHandle.Generation)
285   Возвращает INDEX_NONE
288 Возвращает Slot->RegistrationIndex.load(std::memory_order_acquire)
```

<a id="sym-1388115"></a>

## TSSAMHandleTable::SetIndex

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 294 · function

```
void TSSAMHandleTable::SetIndex(HandleT SSAMHandle,int32 NewIndex)
```

AST · строки 294–309

```
296 Если (!SSAMHandle.IsValid())
298   Завершает вызов без значения
301 Объявляет — FSSAMSlot& Slot = *SlotStorage.GetItem(SSAMHandle.SlotIndex + 1);
302 Объявляет — const uint32 CurrentGen = Slot.Generation.load(std::memory_order_acquire);
303 Если (CurrentGen != SSAMHandle.Generation)
305   Завершает вызов без значения
308 Вызывает Slot.RegistrationIndex.store(NewIndex, std::memory_order_release)
```

<a id="sym-1388116"></a>

## TSSAMHandleTable::IsValid

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 311 · function

```
bool TSSAMHandleTable::IsValid(HandleT SSAMHandle) const
```

AST · строки 311–320

```
313 Если (!SSAMHandle.IsValid())
315   Возвращает false
318 Объявляет — const FSSAMSlot* Slot = SlotStorage.GetItem(SSAMHandle.SlotIndex + 1);
319 Возвращает Slot && Slot->Generation.load(std::memory_order_acquire) == SSAMHandle.Generation
```

<a id="sym-1388117"></a>

## TSSAMHandleTable::GetAllocatedSize

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManagerHandle.h, строка 322 · function

```
uint32 TSSAMHandleTable::GetAllocatedSize() const
```

AST · строки 322–326

```
324 Объявляет — UE::TUniqueLock Lock(Mutex);
325 Возвращает static_cast<uint32>((NextIndex.load(std::memory_order_relaxed) - static_cast<uint32>(FreeList.Num())) * sizeof(FSSAMSlot))
```

<a id="sym-1388118"></a>

## FStreamableRenderResourceState::FStreamableRenderResourceState

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 27 · function

```
FStreamableRenderResourceState::FStreamableRenderResourceState()
```

AST · строки 27–27

```
27 Инициализирует — : Data(0)
27 Пустое тело функции.
```

<a id="sym-1388119"></a>

## FStreamableRenderResourceState::FStreamableRenderResourceState

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 31 · function

```
FStreamableRenderResourceState::FStreamableRenderResourceState(const FStreamableRenderResourceState & Other)
```

AST · строки 31–34

```
32 Инициализирует — : Data(Other.Data)
33 Пустое тело функции.
```

<a id="sym-1388120"></a>

## FStreamableRenderResourceState::operator =

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 35 · function

```
void FStreamableRenderResourceState::operator =(const FStreamableRenderResourceState & Other)
```

Выполняет присваивание Data из Other.Data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Data значение Other.Data
```

<a id="sym-1388121"></a>

## FStreamableRenderResourceState::LODCountToAssetFirstLODIdx

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 75 · function

```
int32 FStreamableRenderResourceState::LODCountToAssetFirstLODIdx(int32 InLODCount) const
```

AST · строки 75–78

```
77 Возвращает AssetLODBias + MaxNumLODs - InLODCount
```

<a id="sym-1388122"></a>

## FStreamableRenderResourceState::LODCountToFirstLODIdx

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 81 · function

```
int32 FStreamableRenderResourceState::LODCountToFirstLODIdx(int32 InLODCount) const
```

AST · строки 81–84

```
83 Возвращает MaxNumLODs - InLODCount
```

<a id="sym-1388123"></a>

## FStreamableRenderResourceState::ResidentFirstLODIdx

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 87 · function

```
int32 FStreamableRenderResourceState::ResidentFirstLODIdx() const
```

Возвращает результат LODCountToFirstLODIdx с аргументами NumResidentLODs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает LODCountToFirstLODIdx(NumResidentLODs)
```

<a id="sym-1388124"></a>

## FStreamableRenderResourceState::RequestedFirstLODIdx

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 93 · function

```
int32 FStreamableRenderResourceState::RequestedFirstLODIdx() const
```

Возвращает результат LODCountToFirstLODIdx с аргументами NumRequestedLODs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает LODCountToFirstLODIdx(NumRequestedLODs)
```

<a id="sym-1388125"></a>

## FStreamableRenderResourceState::IsValid

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 99 · function

```
bool FStreamableRenderResourceState::IsValid() const
```

Результат определяет оператор != для левого операнда Data и правого операнда 0.

AST · строки 99–99

```
99 Возвращает Data != 0
```

<a id="sym-1388126"></a>

## FStreamableRenderResourceState::Clear

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 101 · function

```
void FStreamableRenderResourceState::Clear()
```

Выполняет присваивание Data из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в Data значение 0
```

<a id="sym-1388127"></a>

## FStreamableRenderResourceState::IsValidForStreamingRequest

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 104 · function

```
bool FStreamableRenderResourceState::IsValidForStreamingRequest() const
```

AST · строки 104–111

```
106 Возвращает bSupportsStreaming && NumNonStreamingLODs <= NumNonOptionalLODs && NumNonOptionalLODs <= MaxNumLODs && MaxNumLODs <= MAX_LOD_COUNT && FMath::IsWithinInclusive(NumResidentLODs, NumNonStreamingLODs, MaxNumLODs) && FMath::IsWithinInclusive(NumRequestedLODs, NumNonStreamingLODs, MaxNumLODs) && NumResidentLODs != NumRequestedLODs
```

<a id="sym-1388128"></a>

## FStreamableRenderResourceState::StreamIn

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 114 · function

```
bool FStreamableRenderResourceState::StreamIn(int32 InLODCount)
```

AST · строки 114–126

```
117 Если (bSupportsStreaming && InLODCount > NumResidentLODs && NumResidentLODs < MaxNumLODs && NumRequestedLODs == NumResidentLODs)
119   Записывает в NumRequestedLODs значение (uint8)FMath::Min<int32>(InLODCount, MaxNumLODs)
120   Возвращает true
122 Иначе
124   Возвращает false
```

<a id="sym-1388129"></a>

## FStreamableRenderResourceState::StreamOut

Source/Runtime/Engine/Public/Streaming/StreamableRenderResourceState.h, строка 128 · function

```
bool FStreamableRenderResourceState::StreamOut(int32 InLODCount)
```

AST · строки 128–140

```
131 Если (bSupportsStreaming && InLODCount < NumResidentLODs && NumResidentLODs > NumNonStreamingLODs && NumRequestedLODs == NumResidentLODs)
133   Записывает в NumRequestedLODs значение (uint8)FMath::Max<int32>(InLODCount, NumNonStreamingLODs)
134   Возвращает true
136 Иначе
138   Возвращает false
```

<a id="sym-1388130"></a>

## IStreamingWorldSubsystemInterface::OnUpdateStreamingState

Source/Runtime/Engine/Public/Streaming/StreamingWorldSubsystemInterface.h, строка 21 · function

```
void IStreamingWorldSubsystemInterface::OnUpdateStreamingState()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1388131"></a>

## IStreamingWorldSubsystemInterface::OnFlushStreaming

Source/Runtime/Engine/Public/Streaming/StreamingWorldSubsystemInterface.h, строка 22 · function

```
void IStreamingWorldSubsystemInterface::OnFlushStreaming()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1388132"></a>

## FTextureUpdateContext::FTextureUpdateContext

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 68 · prototype

```
FTextureUpdateContext::FTextureUpdateContext(const UTexture * InTexture,EThreadType InCurrentThread)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355814)

<a id="sym-1388133"></a>

## FTextureUpdateContext::FTextureUpdateContext

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 69 · prototype

```
FTextureUpdateContext::FTextureUpdateContext(const UStreamableRenderAsset * InTexture,EThreadType InCurrentThread)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355815)

<a id="sym-1388134"></a>

## FTextureUpdateContext::GetCurrentThread

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 71 · function

```
EThreadType FTextureUpdateContext::GetCurrentThread() const
```

AST · строки 71–71

```
71 Возвращает CurrentThread
```

<a id="sym-1388135"></a>

## FTextureMipDataProvider::FTextureMipDataProvider

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 113 · prototype

```
FTextureMipDataProvider::FTextureMipDataProvider(const UTexture * Texture,ETickState InTickState,ETickThread InTickThread)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355816)

Комментарий исходника

```
Constructor, defining the first tick step and thread.
```

<a id="sym-1388136"></a>

## FTextureMipDataProvider::~FTextureMipDataProvider

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 115 · prototype

```
FTextureMipDataProvider::~FTextureMipDataProvider()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388137"></a>

## FTextureMipDataProvider::GetNextTickState

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 118 · function

```
ETickState FTextureMipDataProvider::GetNextTickState() const
```

AST · строки 118–118

```
118 Возвращает NextTickState
```

<a id="sym-1388138"></a>

## FTextureMipDataProvider::GetNextTickThread

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 119 · function

```
ETickThread FTextureMipDataProvider::GetNextTickThread() const
```

AST · строки 119–119

```
119 Возвращает NextTickThread
```

<a id="sym-1388139"></a>

## FTextureMipDataProvider::Init

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 129 · prototype

```
void FTextureMipDataProvider::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388140"></a>

## FTextureMipDataProvider::GetMips

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 142 · prototype

```
int32 FTextureMipDataProvider::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388141"></a>

## FTextureMipDataProvider::PollMips

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 151 · prototype

```
bool FTextureMipDataProvider::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388142"></a>

## FTextureMipDataProvider::PostprocessGPUMipData

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 158 · function

```
bool FTextureMipDataProvider::PostprocessGPUMipData(const FTextureUpdateContext & Context,const FTextureRHIRef & NewTextureRHI,const FTextureUpdateSyncOptions & SyncOptions)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–158

```
158 Возвращает true
```

<a id="sym-1388143"></a>

## FTextureMipDataProvider::PostprocessGPUMipData

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 164 · prototype

```
bool FTextureMipDataProvider::PostprocessGPUMipData(const FTextureUpdateContext & Context,const FTextureRHIRef & TextureRHI,int32 FirstMip,int32 NumMips,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355817)

Комментарий исходника

```
Once the texture has been uploaded to the GPU, the mip provider has the opportunity to perform any modifications necessary
before the texture is finalized and applied to the texture resource.
```

<a id="sym-1388144"></a>

## FTextureMipDataProvider::AbortPollMips

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 173 · function

```
void FTextureMipDataProvider::AbortPollMips()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1388145"></a>

## FTextureMipDataProvider::AbortPostprocessGPUMipData

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 182 · function

```
void FTextureMipDataProvider::AbortPostprocessGPUMipData()
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1388146"></a>

## FTextureMipDataProvider::CleanUp

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 189 · prototype

```
void FTextureMipDataProvider::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388147"></a>

## FTextureMipDataProvider::Cancel

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 198 · prototype

```
void FTextureMipDataProvider::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388148"></a>

## FTextureMipDataProvider::GetCancelThread

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 201 · prototype

```
ETickThread FTextureMipDataProvider::GetCancelThread() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388149"></a>

## FTextureMipDataProvider::AdvanceTo

Source/Runtime/Engine/Public/Streaming/TextureMipDataProvider.h, строка 206 · function

```
void FTextureMipDataProvider::AdvanceTo(ETickState InState,ETickThread InThread)
```

AST · строки 206–215

```
209 Вызывает check((uint32)NextTickState <= (uint32)InState)
211 Вызывает check((InState == ETickState::Done) == (InThread == ETickThread::None))
213 Записывает в NextTickState значение InState
214 Записывает в NextTickThread значение InThread
```

<a id="sym-1388150"></a>

## FOptionalStringNull::FOptionalStringNull

Source/Runtime/Engine/Public/StringDev.h, строка 10 · function

```
FOptionalStringNull::FOptionalStringNull()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-1388151"></a>

## FOptionalStringNull::FOptionalStringNull

Source/Runtime/Engine/Public/StringDev.h, строка 13 · function

```
FOptionalStringNull::FOptionalStringNull(const FString & InString)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-1388152"></a>

## FOptionalStringNull::GetString

Source/Runtime/Engine/Public/StringDev.h, строка 16 · function

```
const FString & FOptionalStringNull::GetString() const
```

Границы Ctags · строки 16–20

```
18 Объявляет — static FString String;
19 Возвращает String
```

<a id="sym-1388153"></a>

## FOptionalStringNull::SetString

Source/Runtime/Engine/Public/StringDev.h, строка 22 · function

```
void FOptionalStringNull::SetString(const FString & InString)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1388154"></a>

## operator <<

Source/Runtime/Engine/Public/StringDev.h, строка 25 · function

```
FArchive & operator <<(FArchive & Ar,FOptionalStringNull & InString)
```

Границы Ctags · строки 25–29

```
27 Объявляет — FString String;
28 Возвращает Ar << String
```

<a id="sym-1388155"></a>

## FOptionalStringNonNull::FOptionalStringNonNull

Source/Runtime/Engine/Public/StringDev.h, строка 37 · function

```
FOptionalStringNonNull::FOptionalStringNonNull()
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-1388156"></a>

## FOptionalStringNonNull::FOptionalStringNonNull

Source/Runtime/Engine/Public/StringDev.h, строка 40 · function

```
FOptionalStringNonNull::FOptionalStringNonNull(const FString & InString)
```

Передаёт управление SetString с аргументами InString. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SetString(InString)
```

<a id="sym-1388157"></a>

## FOptionalStringNonNull::GetString

Source/Runtime/Engine/Public/StringDev.h, строка 45 · function

```
const FString & FOptionalStringNonNull::GetString() const
```

Границы Ctags · строки 45–48

```
47 Возвращает String
```

<a id="sym-1388158"></a>

## FOptionalStringNonNull::SetString

Source/Runtime/Engine/Public/StringDev.h, строка 50 · function

```
void FOptionalStringNonNull::SetString(const FString & InString)
```

Выполняет присваивание String из InString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в String значение InString
```

<a id="sym-1388159"></a>

## operator <<

Source/Runtime/Engine/Public/StringDev.h, строка 55 · function

```
FArchive & operator <<(FArchive & Ar,FOptionalStringNonNull & InString)
```

Границы Ctags · строки 55–58

```
57 Возвращает Ar << InString.String
```

<a id="sym-1388160"></a>

## FSubstrateVisualizationData::FSubstrateVisualizationData

Source/Runtime/Engine/Public/SubstrateVisualizationData.h, строка 44 · function

```
FSubstrateVisualizationData::FSubstrateVisualizationData()
```

AST · строки 44–47

```
45 Инициализирует — : bIsInitialized(false)
46 Пустое тело функции.
```

<a id="sym-1388161"></a>

## FSubstrateVisualizationData::Initialize

Source/Runtime/Engine/Public/SubstrateVisualizationData.h, строка 50 · prototype

```
void FSubstrateVisualizationData::Initialize()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355972)

Комментарий исходника

```
Initialize the system.
```

<a id="sym-1388162"></a>

## FSubstrateVisualizationData::IsInitialized

Source/Runtime/Engine/Public/SubstrateVisualizationData.h, строка 53 · function

```
bool FSubstrateVisualizationData::IsInitialized() const
```

AST · строки 53–53

```
53 Возвращает bIsInitialized
```

<a id="sym-1388163"></a>

## FSubstrateVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Public/SubstrateVisualizationData.h, строка 56 · prototype

```
FText FSubstrateVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355973)

Комментарий исходника

```
Get the display name of a named mode from the available mode map. *
```

<a id="sym-1388164"></a>

## FSubstrateVisualizationData::GetViewMode

Source/Runtime/Engine/Public/SubstrateVisualizationData.h, строка 58 · prototype

```
FSubstrateViewMode FSubstrateVisualizationData::GetViewMode(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355974)

<a id="sym-1388165"></a>

## FSubstrateVisualizationData::GetViewMode

Source/Runtime/Engine/Public/SubstrateVisualizationData.h, строка 60 · prototype

```
uint32 FSubstrateVisualizationData::GetViewMode()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355975)

<a id="sym-1388166"></a>

## FSubstrateVisualizationData::GetModeDefaultComposited

Source/Runtime/Engine/Public/SubstrateVisualizationData.h, строка 62 · prototype

```
bool FSubstrateVisualizationData::GetModeDefaultComposited(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355976)

<a id="sym-1388167"></a>

## FSubstrateVisualizationData::GetModeMap

Source/Runtime/Engine/Public/SubstrateVisualizationData.h, строка 64 · function

```
const TModeMap & FSubstrateVisualizationData::GetModeMap() const
```

Границы Ctags · строки 64–67

```
66 Возвращает ModeMap
```

<a id="sym-1388168"></a>

## FSubstrateVisualizationData::GetVisualizeConsoleCommandName

Source/Runtime/Engine/Public/SubstrateVisualizationData.h, строка 70 · function

```
const TCHAR * FSubstrateVisualizationData::GetVisualizeConsoleCommandName()
```

Возвращает результат TEXT с аргументами "r.Substrate.ViewMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TEXT("r.Substrate.ViewMode")
```

<a id="sym-1388169"></a>

## GetSubstrateVisualizationData

Source/Runtime/Engine/Public/SubstrateVisualizationData.h, строка 90 · prototype

```
FSubstrateVisualizationData & GetSubstrateVisualizationData()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355977)

<a id="sym-1388170"></a>

## UAudioSubsystemCollectionRoot::SetAudioDeviceID

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 30 · function

```
void UAudioSubsystemCollectionRoot::SetAudioDeviceID(Audio::FDeviceId DeviceID)
```

Выполняет присваивание OwningDeviceID из DeviceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в OwningDeviceID значение DeviceID
```

<a id="sym-1388171"></a>

## UAudioSubsystemCollectionRoot::GetAudioDeviceID

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 33 · function

```
Audio::FDeviceId UAudioSubsystemCollectionRoot::GetAudioDeviceID() const
```

AST · строки 33–33

```
33 Возвращает OwningDeviceID
```

<a id="sym-1388172"></a>

## UAudioEngineSubsystem::UAudioEngineSubsystem

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 51 · prototype

```
UAudioEngineSubsystem::UAudioEngineSubsystem()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355978)

<a id="sym-1388173"></a>

## UAudioEngineSubsystem::Update

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 57 · function

```
void UAudioEngineSubsystem::Update()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1388174"></a>

## UAudioEngineSubsystem::GetAudioDeviceId

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 60 · prototype

```
Audio::FDeviceId UAudioEngineSubsystem::GetAudioDeviceId() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355979)

Комментарий исходника

```
Returns the owning audio device Id
```

<a id="sym-1388175"></a>

## UAudioEngineSubsystem::GetAudioDeviceHandle

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 63 · prototype

```
FAudioDeviceHandle UAudioEngineSubsystem::GetAudioDeviceHandle() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355980)

Комментарий исходника

```
Returns the owning audio device handle
```

<a id="sym-1388176"></a>

## UAudioEngineSubsystem::GetMutableSourceManager

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 66 · prototype

```
Audio::FMixerSourceManager * UAudioEngineSubsystem::GetMutableSourceManager()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355981)

Комментарий исходника

```
Return a mutable version of the source manager associated with the owning device handle
```

<a id="sym-1388177"></a>

## UAudioEngineSubsystem::GetSourceManager

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 69 · prototype

```
const Audio::FMixerSourceManager * UAudioEngineSubsystem::GetSourceManager() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355982)

Комментарий исходника

```
Return the source manager associated with the owning device handle
```

<a id="sym-1388178"></a>

## UAudioEngineSubsystem::GetMutableMixerDevice

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 72 · prototype

```
Audio::FMixerDevice * UAudioEngineSubsystem::GetMutableMixerDevice()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355983)

Комментарий исходника

```
Return a mutable version of the mixer device from the owning device handle
```

<a id="sym-1388179"></a>

## UAudioEngineSubsystem::GetMixerDevice

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 75 · prototype

```
const Audio::FMixerDevice * UAudioEngineSubsystem::GetMixerDevice() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355984)

Комментарий исходника

```
Return the mixer device from the owning device handle
```

<a id="sym-1388180"></a>

## FAudioSubsystemCollection::ForEachSubsystem

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 86 · function

```
void FAudioSubsystemCollection::ForEachSubsystem(TFunctionRef<bool (ArgType *)> InFunction) const
```

AST · строки 86–102

```
88 Объявляет — UClass* ArgClass = nullptr;
89 Если (TIsIInterface<ArgType>::Value)
91   Записывает в ArgClass значение ArgType::UClassType::StaticClass()
93 Иначе
95   Записывает в ArgClass значение ArgType::StaticClass()
98 Вызывает ForEachSubsystemOfClass(ArgClass, [Function=MoveTemp(InFunction)](USubsystem* Subsystem) { Function(CastChecked<ArgType>(Subsystem)); })
```

<a id="sym-1388181"></a>

## FAudioSubsystemCollection::ForEachSubsystem::__anond3b2bca90102

Source/Runtime/Engine/Public/Subsystems/AudioEngineSubsystem.h, строка 99 · function

```
FAudioSubsystemCollection::ForEachSubsystem::__anond3b2bca90102(USubsystem* Subsystem)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [Function=MoveTemp(InFunction)]
100 Вызывает Function(CastChecked<ArgType>(Subsystem))
```

<a id="sym-1388182"></a>

## UGameInstanceSubsystem::GetGameInstance

Source/Runtime/Engine/Public/Subsystems/GameInstanceSubsystem.h, строка 25 · prototype

```
UGameInstance * UGameInstanceSubsystem::GetGameInstance() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355985)

Комментарий исходника

```
Returns a pointer to the UGameInstance this subsystem is contained within.
@note This will return null for default objects
```

<a id="sym-1388183"></a>

## ULocalPlayerSubsystem::GetLocalPlayer

Source/Runtime/Engine/Public/Subsystems/LocalPlayerSubsystem.h, строка 23 · function

```
LocalPlayerType * ULocalPlayerSubsystem::GetLocalPlayer() const
```

AST · строки 23–26

```
25 Возвращает Cast<LocalPlayerType>(GetOuter())
```

<a id="sym-1388184"></a>

## ULocalPlayerSubsystem::GetLocalPlayerChecked

Source/Runtime/Engine/Public/Subsystems/LocalPlayerSubsystem.h, строка 29 · function

```
LocalPlayerType * ULocalPlayerSubsystem::GetLocalPlayerChecked() const
```

AST · строки 29–32

```
31 Возвращает CastChecked<LocalPlayerType>(GetOuter())
```

<a id="sym-1388185"></a>

## ULocalPlayerSubsystem::PlayerControllerChanged

Source/Runtime/Engine/Public/Subsystems/LocalPlayerSubsystem.h, строка 35 · function

```
void ULocalPlayerSubsystem::PlayerControllerChanged(APlayerController * NewPlayerController)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1388186"></a>

## USubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Public/Subsystems/Subsystem.h, строка 56 · function

```
bool USubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1388187"></a>

## USubsystem::Initialize

Source/Runtime/Engine/Public/Subsystems/Subsystem.h, строка 59 · function

```
void USubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1388188"></a>

## USubsystem::Deinitialize

Source/Runtime/Engine/Public/Subsystems/Subsystem.h, строка 62 · function

```
void USubsystem::Deinitialize()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1388189"></a>

## USubsystem::GetFunctionCallspace

Source/Runtime/Engine/Public/Subsystems/Subsystem.h, строка 65 · prototype

```
int32 USubsystem::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355986)

Комментарий исходника

```
Overridden to check global network context
```

<a id="sym-1388190"></a>

## USubsystemBlueprintLibrary::GetEngineSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemBlueprintLibrary.h, строка 23 · prototype

```
UEngineSubsystem * USubsystemBlueprintLibrary::GetEngineSubsystem(TSubclassOf<UEngineSubsystem> Class)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355987)

Комментарий исходника

```
Get a Game Instance Subsystem from the Game Instance associated with the provided context
```

<a id="sym-1388191"></a>

## USubsystemBlueprintLibrary::GetGameInstanceSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemBlueprintLibrary.h, строка 27 · prototype

```
UGameInstanceSubsystem * USubsystemBlueprintLibrary::GetGameInstanceSubsystem(UObject * ContextObject,TSubclassOf<UGameInstanceSubsystem> Class)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355988)

Комментарий исходника

```
Get a Game Instance Subsystem from the Game Instance associated with the provided context
```

<a id="sym-1388192"></a>

## USubsystemBlueprintLibrary::GetLocalPlayerSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemBlueprintLibrary.h, строка 31 · prototype

```
ULocalPlayerSubsystem * USubsystemBlueprintLibrary::GetLocalPlayerSubsystem(UObject * ContextObject,TSubclassOf<ULocalPlayerSubsystem> Class)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355989)

Комментарий исходника

```
Get a Local Player Subsystem from the Local Player associated with the provided context
```

<a id="sym-1388193"></a>

## USubsystemBlueprintLibrary::GetWorldSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemBlueprintLibrary.h, строка 35 · prototype

```
UWorldSubsystem * USubsystemBlueprintLibrary::GetWorldSubsystem(UObject * ContextObject,TSubclassOf<UWorldSubsystem> Class)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355990)

Комментарий исходника

```
Get a World Subsystem from the World associated with the provided context
```

<a id="sym-1388194"></a>

## USubsystemBlueprintLibrary::GetAudioEngineSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemBlueprintLibrary.h, строка 39 · prototype

```
UAudioEngineSubsystem * USubsystemBlueprintLibrary::GetAudioEngineSubsystem(UObject * ContextObject,TSubclassOf<UAudioEngineSubsystem> Class)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355991)

Комментарий исходника

```
Get an AudioEngine Subsystem from the AudioDevice associated with the provided context
```

<a id="sym-1388195"></a>

## USubsystemBlueprintLibrary::GetLocalPlayerSubSystemFromPlayerController

Source/Runtime/Engine/Public/Subsystems/SubsystemBlueprintLibrary.h, строка 46 · prototype

```
ULocalPlayerSubsystem * USubsystemBlueprintLibrary::GetLocalPlayerSubSystemFromPlayerController(APlayerController * PlayerController,TSubclassOf<ULocalPlayerSubsystem> Class)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355992)

Комментарий исходника

```
Get a Local Player Subsystem from the LocalPlayer associated with the provided context
If the player controller isn't associated to a LocalPlayer nullptr is returned
```

<a id="sym-1388196"></a>

## USubsystemBlueprintLibrary::GetWorldFrom

Source/Runtime/Engine/Public/Subsystems/SubsystemBlueprintLibrary.h, строка 49 · prototype

```
UWorld * USubsystemBlueprintLibrary::GetWorldFrom(UObject * ContextObject)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355993)

<a id="sym-1388197"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSubsystemCollection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1388198"></a>

## FSubsystemCollectionBase::Initialize

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 20 · prototype

```
void FSubsystemCollectionBase::Initialize(UObject * NewOuter)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356008)

Комментарий исходника

```
Initialize the collection of systems, systems will be created and initialized
```

<a id="sym-1388199"></a>

## FSubsystemCollectionBase::Deinitialize

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 23 · prototype

```
void FSubsystemCollectionBase::Deinitialize()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356011)

Комментарий исходника

```
Clears the collection, while deinitializing the systems
```

<a id="sym-1388200"></a>

## FSubsystemCollectionBase::IsInitialized

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 26 · function

```
bool FSubsystemCollectionBase::IsInitialized() const
```

Результат определяет оператор != для левого операнда Outer и правого операнда nullptr.

AST · строки 26–26

```
26 Возвращает Outer != nullptr
```

<a id="sym-1388201"></a>

## FSubsystemCollectionBase::GetBaseType

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 29 · function

```
const UClass * FSubsystemCollectionBase::GetBaseType() const
```

AST · строки 29–29

```
29 Возвращает BaseType
```

<a id="sym-1388202"></a>

## FSubsystemCollectionBase::InitializeDependency

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 35 · prototype

```
USubsystem * FSubsystemCollectionBase::InitializeDependency(TSubclassOf<USubsystem> SubsystemClass)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356012)

Комментарий исходника

```
Only call from Initialize() of Systems to ensure initialization order
Note: Dependencies only work within a collection
```

<a id="sym-1388203"></a>

## FSubsystemCollectionBase::InitializeDependency

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 42 · function

```
TSubsystemClass * FSubsystemCollectionBase::InitializeDependency()
```

AST · строки 42–45

```
44 Возвращает Cast<TSubsystemClass>(InitializeDependency(TSubsystemClass::StaticClass()))
```

<a id="sym-1388204"></a>

## FSubsystemCollectionBase::ActivateExternalSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 50 · prototype

```
void FSubsystemCollectionBase::ActivateExternalSubsystem(UClass * SubsystemClass)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356018)

Комментарий исходника

```
Registers and adds instances of the specified Subsystem class to all existing SubsystemCollections of the correct type.
 Should be used by specific subsystems in plug ins when plugin is activated.
```

<a id="sym-1388205"></a>

## FSubsystemCollectionBase::DeactivateExternalSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 55 · prototype

```
void FSubsystemCollectionBase::DeactivateExternalSubsystem(UClass * SubsystemClass)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356019)

Комментарий исходника

```
Unregisters and removed instances of the specified Subsystem class from all existing SubsystemCollections of the correct type.
 Should be used by specific subsystems in plug ins when plugin is deactivated.
```

<a id="sym-1388206"></a>

## FSubsystemCollectionBase::AddReferencedObjects

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 58 · prototype

```
void FSubsystemCollectionBase::AddReferencedObjects(UObject * Referencer,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356013)

Комментарий исходника

```
Collect references held by this collection
```

<a id="sym-1388207"></a>

## FSubsystemCollectionBase::FSubsystemCollectionBase

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 67 · prototype

```
FSubsystemCollectionBase::FSubsystemCollectionBase(UClass * InBaseType)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356001)

Комментарий исходника

```
protected constructor - for use by the template only(FSubsystemCollection<TBaseType>)
```

<a id="sym-1388208"></a>

## FSubsystemCollectionBase::FSubsystemCollectionBase

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 70 · prototype

```
FSubsystemCollectionBase::FSubsystemCollectionBase()
```

[Разбор связанной реализации](symbols-1356.md#sym-1356000)

Комментарий исходника

```
protected constructor - Use the FSubsystemCollection<TBaseType> class
```

<a id="sym-1388209"></a>

## FSubsystemCollectionBase::~FSubsystemCollectionBase

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 73 · prototype

```
FSubsystemCollectionBase::~FSubsystemCollectionBase()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356009)

Комментарий исходника

```
destructor will be called from virtual ~FGCObject in GC cleanup *
```

<a id="sym-1388210"></a>

## FSubsystemCollectionBase::GetSubsystemInternal

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 76 · prototype

```
USubsystem * FSubsystemCollectionBase::GetSubsystemInternal(UClass * SubsystemClass) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356002)

Комментарий исходника

```
Get a Subsystem by type
```

<a id="sym-1388211"></a>

## FSubsystemCollectionBase::FindAndPopulateSubsystemArrayInternal

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 80 · prototype

```
FSubsystemArray & FSubsystemCollectionBase::FindAndPopulateSubsystemArrayInternal(UClass * SubsystemClass) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356004)

Комментарий исходника

```
Fetch a list of subsystems that derive from the given class, populating the cache if necessary
```

<a id="sym-1388212"></a>

## FSubsystemCollectionBase::GetSubsystemArrayCopy

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 83 · function

```
TArray<USubsystem * > FSubsystemCollectionBase::GetSubsystemArrayCopy(UClass * SubsystemClass) const
```

AST · строки 83–86

```
85 Возвращает GetSubsystemArrayCopy<USubsystem>(SubsystemClass)
```

<a id="sym-1388213"></a>

## FSubsystemCollectionBase::GetSubsystemArrayCopy

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 90 · function

```
TArray<SubsystemType * > FSubsystemCollectionBase::GetSubsystemArrayCopy(UClass * SubsystemClass) const
```

AST · строки 90–97

```
92 Если (const FSubsystemArray* Referenced = FindAndPopulateSubsystemArray(SubsystemClass))
94   Возвращает TArray<SubsystemType*>(reinterpret_cast<SubsystemType* const*>(Referenced->Subsystems.GetData()), Referenced->Subsystems.Num())
96 Возвращает {}
```

<a id="sym-1388214"></a>

## FSubsystemCollectionBase::ForEachSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 104 · prototype

```
void FSubsystemCollectionBase::ForEachSubsystem(TFunctionRef<void (USubsystem *)> Operation) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356003)

Комментарий исходника

```
Run the given operation on each registered subsystem.
 Any new subsystems registered during this operation will also be visited.
 It is not permitted to remove subsystems (e.g. by calling DeactivateExternalSubsystem) during this operation.
```

<a id="sym-1388215"></a>

## FSubsystemCollectionBase::ForEachSubsystemOfClass

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 107 · prototype

```
void FSubsystemCollectionBase::ForEachSubsystemOfClass(UClass * SubsystemClass,TFunctionRef<void (USubsystem *)> Operation) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356006)

Комментарий исходника

```
Perform an operation on all subsystems that derive from the given class
```

<a id="sym-1388216"></a>

## FSubsystemCollectionBase::RemoveSubsystemsInPackages

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 110 · prototype

```
void FSubsystemCollectionBase::RemoveSubsystemsInPackages(TConstArrayView<UPackage * > Packages)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356007)

Комментарий исходника

```
Remove all subsystems in this list of packages
```

<a id="sym-1388217"></a>

## FSubsystemCollectionBase::GetOuter

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 113 · function

```
UObject * FSubsystemCollectionBase::GetOuter() const
```

AST · строки 113–113

```
113 Возвращает Outer
```

<a id="sym-1388218"></a>

## FSubsystemCollectionBase::AddAndInitializeSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 116 · prototype

```
USubsystem * FSubsystemCollectionBase::AddAndInitializeSubsystem(UClass * SubsystemClass)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356015)

Комментарий исходника

```
Adds a subsystem to the collection and initializes it
```

<a id="sym-1388219"></a>

## FSubsystemCollectionBase::AddAndInitializeSubsystems

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 119 · prototype

```
void FSubsystemCollectionBase::AddAndInitializeSubsystems(TConstArrayView<UClass * > SubsystemClasses)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356014)

Комментарий исходника

```
Add and initialize many subsystems at once, handling dependencies between them as with Initialize
```

<a id="sym-1388220"></a>

## FSubsystemCollectionBase::RemoveAndDeinitializeSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 122 · prototype

```
void FSubsystemCollectionBase::RemoveAndDeinitializeSubsystem(USubsystem * Subsystem)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356017)

Комментарий исходника

```
Removes a subsystem to the collection and deinitializes it
```

<a id="sym-1388221"></a>

## FSubsystemCollectionBase::IsPopulating

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 125 · prototype

```
bool FSubsystemCollectionBase::IsPopulating() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356010)

Комментарий исходника

```
True if we're adding subsystems either from Initialize or piecemeal
```

<a id="sym-1388222"></a>

## FSubsystemCollectionBase::OnSubsystemAdded

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 129 · function

```
void FSubsystemCollectionBase::OnSubsystemAdded(TNonNullPtr<USubsystem> Subsystem)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1388223"></a>

## FSubsystemCollectionBase::OnPreRemoveSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 132 · function

```
void FSubsystemCollectionBase::OnPreRemoveSubsystem(TNonNullPtr<USubsystem> Subsystem)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1388224"></a>

## FSubsystemCollectionBase::AddAndInitializeValidatedSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 158 · prototype

```
USubsystem * FSubsystemCollectionBase::AddAndInitializeValidatedSubsystem(UClass * SubsystemClass)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356016)

Комментарий исходника

```
For a class which has already been validated as something we should create, initialize the subsystem and add it to the collection
```

<a id="sym-1388225"></a>

## FSubsystemCollectionBase::FindAndPopulateSubsystemArray

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 164 · prototype

```
const FSubsystemArray * FSubsystemCollectionBase::FindAndPopulateSubsystemArray(UClass * SubsystemClass) const
```

Комментарий исходника

```
Private to keep space for making this threadsafe in future as it returns a reference
If this returns a non-null pointer, there will be at least one element in the array
```

<a id="sym-1388226"></a>

## FSubsystemCollectionBase::AddAllInstances

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 167 · prototype

```
void FSubsystemCollectionBase::AddAllInstances(TConstArrayView<UClass * > SubsystemClasses)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356020)

Комментарий исходника

```
Add Instances of the specified Subsystem classes to all existing SubsystemCollections of the correct type
```

<a id="sym-1388227"></a>

## FSubsystemCollectionBase::RemoveAllInstances

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 170 · prototype

```
void FSubsystemCollectionBase::RemoveAllInstances(TConstArrayView<UClass * > SubsystemClasses)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356021)

Комментарий исходника

```
Remove Instances of the specified Subsystem classes from all existing SubsystemCollections of the correct type
```

<a id="sym-1388228"></a>

## FSubsystemCollection::GetSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 179 · function

```
TSubsystemClass * FSubsystemCollection::GetSubsystem(const TSubclassOf<TSubsystemClass> & SubsystemClass) const
```

AST · строки 179–185

```
181 Операция — static_assert(TIsDerivedFrom<TSubsystemClass, TBaseType>::IsDerived, "TSubsystemClass must be derived from TBaseType");
184 Возвращает static_cast<TSubsystemClass*>(GetSubsystemInternal(SubsystemClass))
```

<a id="sym-1388229"></a>

## FSubsystemCollection::GetSubsystemArrayCopy

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 189 · function

```
TArray<TSubsystemClass * > FSubsystemCollection::GetSubsystemArrayCopy(const TSubclassOf<TSubsystemClass> & SubsystemClass) const
```

AST · строки 189–194

```
192 Объявляет — TSubclassOf<TBaseType> SubsystemBaseClass = SubsystemClass;
193 Возвращает FSubsystemCollectionBase::GetSubsystemArrayCopy<TSubsystemClass>(SubsystemBaseClass)
```

<a id="sym-1388230"></a>

## FSubsystemCollection::ForEachSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 197 · function

```
void FSubsystemCollection::ForEachSubsystem(TFunctionRef<void (TBaseType *)> Operation,const TSubclassOf<TBaseType> & SubsystemClass={}) const
```

AST · строки 197–203

```
200 Вызывает ForEachSubsystemOfClass(SubsystemClass , [Operation=MoveTemp(Operation)](USubsystem* Subsystem){ Operation(CastChecked<TBaseType>(Subsystem)); })
```

<a id="sym-1388231"></a>

## FSubsystemCollection::ForEachSubsystem::__anona52cb10d0102

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 200 · function

```
FSubsystemCollection::ForEachSubsystem::__anona52cb10d0102(USubsystem* Subsystem)
```

Лямбда AST · строки 200–202

```
200 Захват лямбды — [Operation=MoveTemp(Operation)]
201 Вызывает Operation(CastChecked<TBaseType>(Subsystem))
```

<a id="sym-1388232"></a>

## FSubsystemCollection::AddReferencedObjects

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 206 · function

```
void FSubsystemCollection::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление FSubsystemCollectionBase::AddReferencedObjects с аргументами nullptr, Collector. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает FSubsystemCollectionBase::AddReferencedObjects(nullptr, Collector)
```

<a id="sym-1388233"></a>

## FSubsystemCollection::GetReferencerName

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 211 · function

```
FString FSubsystemCollection::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSubsystemCollection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает TEXT("FSubsystemCollection")
```

<a id="sym-1388234"></a>

## FSubsystemCollection::FSubsystemCollection

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 219 · function

```
FSubsystemCollection::FSubsystemCollection()
```

AST · строки 219–222

```
220 Инициализирует — : FSubsystemCollectionBase(TBaseType::StaticClass())
221 Пустое тело функции.
```

<a id="sym-1388235"></a>

## FObjectSubsystemCollection::GetSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 232 · function

```
TSubsystemClass * FObjectSubsystemCollection::GetSubsystem(const TSubclassOf<TSubsystemClass> & SubsystemClass) const
```

AST · строки 232–238

```
234 Операция — static_assert(TIsDerivedFrom<TSubsystemClass, TBaseType>::IsDerived, "TSubsystemClass must be derived from TBaseType");
237 Возвращает static_cast<TSubsystemClass*>(GetSubsystemInternal(SubsystemClass))
```

<a id="sym-1388236"></a>

## FObjectSubsystemCollection::GetSubsystemArrayCopy

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 242 · function

```
TArray<TSubsystemClass * > FObjectSubsystemCollection::GetSubsystemArrayCopy(const TSubclassOf<TSubsystemClass> & SubsystemClass) const
```

AST · строки 242–247

```
245 Объявляет — TSubclassOf<TBaseType> SubsystemBaseClass = SubsystemClass;
246 Возвращает FSubsystemCollectionBase::GetSubsystemArrayCopy<TSubsystemClass>(SubsystemBaseClass)
```

<a id="sym-1388237"></a>

## FObjectSubsystemCollection::ForEachSubsystem

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 250 · function

```
void FObjectSubsystemCollection::ForEachSubsystem(TFunctionRef<void (TBaseType *)> Operation,const TSubclassOf<TBaseType> & SubsystemClass={}) const
```

AST · строки 250–255

```
252 Вызывает ForEachSubsystemOfClass(SubsystemClass, [Operation=MoveTemp(Operation)](USubsystem* Subsystem){ Operation(CastChecked<TBaseType>(Subsystem)); })
```

<a id="sym-1388238"></a>

## FObjectSubsystemCollection::ForEachSubsystem::__anona52cb10d0202

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 252 · function

```
FObjectSubsystemCollection::ForEachSubsystem::__anona52cb10d0202(USubsystem* Subsystem)
```

Лямбда AST · строки 252–254

```
252 Захват лямбды — [Operation=MoveTemp(Operation)]
253 Вызывает Operation(CastChecked<TBaseType>(Subsystem))
```

<a id="sym-1388239"></a>

## FObjectSubsystemCollection::ForEachSubsystemWithInterface

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 258 · function

```
void FObjectSubsystemCollection::ForEachSubsystemWithInterface(TFunctionRef<void (TBaseType *)> Operation) const
```

AST · строки 258–265

```
260 Объявляет — UClass* SubsystemInterfaceClass = TSubsystemInterface::StaticClass();
261 Вызывает ForEachSubsystemOfClass(SubsystemInterfaceClass, [Operation = MoveTemp(Operation)](USubsystem* Subsystem) { Operation(CastChecked<TBaseType>(Subsystem)); })
```

<a id="sym-1388240"></a>

## FObjectSubsystemCollection::ForEachSubsystemWithInterface::__anona52cb10d0302

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 262 · function

```
FObjectSubsystemCollection::ForEachSubsystemWithInterface::__anona52cb10d0302(USubsystem* Subsystem)
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [Operation = MoveTemp(Operation)]
263 Вызывает Operation(CastChecked<TBaseType>(Subsystem))
```

<a id="sym-1388241"></a>

## FObjectSubsystemCollection::FObjectSubsystemCollection

Source/Runtime/Engine/Public/Subsystems/SubsystemCollection.h, строка 270 · function

```
FObjectSubsystemCollection::FObjectSubsystemCollection()
```

AST · строки 270–273

```
271 Инициализирует — : FSubsystemCollectionBase(TBaseType::StaticClass())
272 Пустое тело функции.
```

<a id="sym-1388242"></a>

## UWorldSubsystem::GetWorld

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 25 · prototype

```
UWorld * UWorldSubsystem::GetWorld() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356028)

Комментарий исходника

```
Returns a pointer to the UWorld this subsystem is contained within.
@note This will return null for default objects
```

<a id="sym-1388243"></a>

## UWorldSubsystem::GetWorldRef

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 31 · prototype

```
UWorld & UWorldSubsystem::GetWorldRef() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356027)

Комментарий исходника

```
Returns a reference to the UWorld this subsystem is contained within.
@note This should not be called on default object since the method assumes a valid outer world.
```

<a id="sym-1388244"></a>

## UWorldSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 34 · prototype

```
bool UWorldSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356029)

Комментарий исходника

```
Calls DoesSupportWorldType to check if this subsystem should be created
```

<a id="sym-1388245"></a>

## UWorldSubsystem::PostInitialize

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 37 · prototype

```
void UWorldSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356031)

Комментарий исходника

```
Called once all UWorldSubsystems have been initialized
```

<a id="sym-1388246"></a>

## UWorldSubsystem::PreDeinitialize

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 40 · function

```
void UWorldSubsystem::PreDeinitialize()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1388247"></a>

## UWorldSubsystem::OnWorldBeginPlay

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 43 · prototype

```
void UWorldSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356032)

Комментарий исходника

```
Called when world is ready to start gameplay before the game mode transitions to the correct state and call BeginPlay on all actors
```

<a id="sym-1388248"></a>

## UWorldSubsystem::OnWorldEndPlay

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 46 · function

```
void UWorldSubsystem::OnWorldEndPlay(UWorld & InWorld)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1388249"></a>

## UWorldSubsystem::OnWorldComponentsUpdated

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 49 · function

```
void UWorldSubsystem::OnWorldComponentsUpdated(UWorld & World)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1388250"></a>

## UWorldSubsystem::HasCalledPostInitialize

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 52 · function

```
bool UWorldSubsystem::HasCalledPostInitialize() const
```

AST · строки 52–52

```
52 Возвращает bHasCalledPostInitialize
```

<a id="sym-1388251"></a>

## UWorldSubsystem::HasCalledBeginPlay

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 55 · function

```
bool UWorldSubsystem::HasCalledBeginPlay() const
```

AST · строки 55–55

```
55 Возвращает bHasCalledBeginPlay
```

<a id="sym-1388252"></a>

## UWorldSubsystem::EnsureHasCalledPostInitialize

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 58 · prototype

```
void UWorldSubsystem::EnsureHasCalledPostInitialize() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356033)

Комментарий исходника

```
Called during initialization to ensure the correct callbacks have happened
```

<a id="sym-1388253"></a>

## UWorldSubsystem::EnsureHasCalledBeginPlay

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 59 · prototype

```
void UWorldSubsystem::EnsureHasCalledBeginPlay() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356034)

<a id="sym-1388254"></a>

## UWorldSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 66 · prototype

```
bool UWorldSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356030)

Комментарий исходника

```
Override this to change what types of worlds support this subsystem.
By default, world subsystems support game, PIE, and editor worlds but not preview worlds.
```

<a id="sym-1388255"></a>

## UTickableWorldSubsystem::UTickableWorldSubsystem

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 85 · prototype

```
UTickableWorldSubsystem::UTickableWorldSubsystem()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356035)

<a id="sym-1388256"></a>

## UTickableWorldSubsystem::GetTickableGameObjectWorld

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 88 · prototype

```
UWorld * UTickableWorldSubsystem::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356036)

Комментарий исходника

```
FTickableGameObject implementation Begin
```

<a id="sym-1388257"></a>

## UTickableWorldSubsystem::GetTickableTickType

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 89 · prototype

```
ETickableTickType UTickableWorldSubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356037)

<a id="sym-1388258"></a>

## UTickableWorldSubsystem::IsAllowedToTick

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 90 · prototype

```
bool UTickableWorldSubsystem::IsAllowedToTick() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356038)

<a id="sym-1388259"></a>

## UTickableWorldSubsystem::Tick

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 91 · prototype

```
void UTickableWorldSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356039)

<a id="sym-1388260"></a>

## UTickableWorldSubsystem::GetStatId

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 92 · prototype

```
TStatId UTickableWorldSubsystem::GetStatId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1388261"></a>

## UTickableWorldSubsystem::Initialize

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 96 · prototype

```
void UTickableWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356040)

Комментарий исходника

```
USubsystem implementation Begin
```

<a id="sym-1388262"></a>

## UTickableWorldSubsystem::Deinitialize

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 97 · prototype

```
void UTickableWorldSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356041)

<a id="sym-1388263"></a>

## UTickableWorldSubsystem::BeginDestroy

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 98 · prototype

```
void UTickableWorldSubsystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356042)

<a id="sym-1388264"></a>

## UTickableWorldSubsystem::IsInitialized

Source/Runtime/Engine/Public/Subsystems/WorldSubsystem.h, строка 102 · function

```
bool UTickableWorldSubsystem::IsInitialized() const
```

AST · строки 102–102

```
102 Возвращает bInitialized
```

<a id="sym-1388265"></a>

## FActiveSubtitle::FActiveSubtitle

Source/Runtime/Engine/Public/SubtitleManager.h, строка 23 · function

```
FActiveSubtitle::FActiveSubtitle(int32 InIndex,float InPriority,bool InbSplit,bool InbSingleLine,TArray<FSubtitleCue> InSubtitles)
```

AST · строки 23–29

```
24 Инициализирует — : Index(InIndex) , Priority(InPriority) , bSplit(InbSplit) , bSingleLine(InbSingleLine) , Subtitles(MoveTemp(InSubtitles))
29 Пустое тело функции.
```

<a id="sym-1388266"></a>

## FQueueSubtitleParams::FQueueSubtitleParams

Source/Runtime/Engine/Public/SubtitleManager.h, строка 50 · function

```
FQueueSubtitleParams::FQueueSubtitleParams(const TArray<FSubtitleCue> & InSubtitles)
```

AST · строки 50–52

```
51 Инициализирует — : Subtitles(InSubtitles)
52 Пустое тело функции.
```

<a id="sym-1388267"></a>

## FSubtitleManager::KillAllSubtitles

Source/Runtime/Engine/Public/SubtitleManager.h, строка 74 · prototype

```
void FSubtitleManager::KillAllSubtitles(void)
```

Комментарий исходника

```
Kill all the subtitles.
```

<a id="sym-1388268"></a>

## FSubtitleManager::KillSubtitles

Source/Runtime/Engine/Public/SubtitleManager.h, строка 81 · prototype

```
void FSubtitleManager::KillSubtitles(PTRINT SubtitleID)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356045)

Комментарий исходника

```
Kill specified subtitles.

@param SubtitleId Identifier of the subtitles to kill.
```

<a id="sym-1388269"></a>

## FSubtitleManager::TrimRegionToSafeZone

Source/Runtime/Engine/Public/SubtitleManager.h, строка 89 · prototype

```
void FSubtitleManager::TrimRegionToSafeZone(FCanvas * Canvas,FIntRect & InOutSubtitleRegion)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356053)

Комментарий исходника

```
Trim the SubtitleRegion to the safe 80% of the canvas.

@param Canvas The canvas to trim to.
@param InOutSubtitleRegion The trim region.
```

<a id="sym-1388270"></a>

## FSubtitleManager::SplitLinesToSafeZone

Source/Runtime/Engine/Public/SubtitleManager.h, строка 96 · prototype

```
void FSubtitleManager::SplitLinesToSafeZone(FCanvas * Canvas,FIntRect & SubtitleRegion)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356052)

Комментарий исходника

```
If any of the active subtitles need to be split into multiple lines, do so now.

Note: This assumes the width of the subtitle region does not change while the subtitle is active.
```

<a id="sym-1388271"></a>

## FSubtitleManager::FindHighestPrioritySubtitle

Source/Runtime/Engine/Public/SubtitleManager.h, строка 104 · prototype

```
PTRINT FSubtitleManager::FindHighestPrioritySubtitle(float CurrentTime)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356054)

Комментарий исходника

```
Find the highest priority subtitle from the list of currently active ones.

@param CurrentTime The time at which to find the subtitle.
@return Found subtitle identifier.
```

<a id="sym-1388272"></a>

## FSubtitleManager::QueueSubtitles

Source/Runtime/Engine/Public/SubtitleManager.h, строка 115 · prototype

```
void FSubtitleManager::QueueSubtitles(PTRINT SubtitleID,float Priority,bool bManualWordWrap,bool bSingleLine,float SoundDuration,const TArray<FSubtitleCue> & Subtitles,float InStartTime,float InCurrentTime)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356048)

Комментарий исходника

```
Add an array of subtitles to the active list

@param SubTitleID The controlling id that groups sets of subtitles together.
@param Priority Used to prioritize subtitles; higher values have higher priority.  Subtitles with a priority 0.0f are not displayed.
@param StartTime Time at which the subtitles start (in seconds).
@param SoundDuration Time  after which the subtitles do not display (in seconds).
@param Subtitles Collection of lines of subtitle and time offset to play them.
```

<a id="sym-1388273"></a>

## FSubtitleManager::QueueSubtitles

Source/Runtime/Engine/Public/SubtitleManager.h, строка 117 · prototype

```
void FSubtitleManager::QueueSubtitles(const FQueueSubtitleParams & QueueSubtitlesParams)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356046)

<a id="sym-1388274"></a>

## FSubtitleManager::DisplaySubtitle

Source/Runtime/Engine/Public/SubtitleManager.h, строка 122 · prototype

```
void FSubtitleManager::DisplaySubtitle(FCanvas * Canvas,FActiveSubtitle * Subtitle,FIntRect & Parms,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356049)

Комментарий исходника

```
Draws a subtitle at the specified pixel location.
```

<a id="sym-1388275"></a>

## FSubtitleManager::DisplaySubtitles

Source/Runtime/Engine/Public/SubtitleManager.h, строка 130 · prototype

```
void FSubtitleManager::DisplaySubtitles(FCanvas * InCanvas,FIntRect & SubtitleRegion,float InAudioTimeSeconds)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356055)

Комментарий исходника

```
Display the currently queued subtitles and cleanup after they have finished rendering.

@param Canvas Where to render the subtitles.
@param CurrentTime Current world time.
```

<a id="sym-1388276"></a>

## FSubtitleManager::HasSubtitles

Source/Runtime/Engine/Public/SubtitleManager.h, строка 137 · function

```
bool FSubtitleManager::HasSubtitles()
```

AST · строки 137–140

```
139 Возвращает (ActiveSubtitles.Num() > 0)
```

<a id="sym-1388277"></a>

## FSubtitleManager::GetCurrentSubtitlesHeight

Source/Runtime/Engine/Public/SubtitleManager.h, строка 147 · function

```
float FSubtitleManager::GetCurrentSubtitlesHeight()
```

AST · строки 147–150

```
149 Возвращает CurrentSubtitleHeight
```

<a id="sym-1388278"></a>

## FSubtitleManager::GetSubtitleManager

Source/Runtime/Engine/Public/SubtitleManager.h, строка 157 · prototype

```
FSubtitleManager * FSubtitleManager::GetSubtitleManager()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356056)

Комментарий исходника

```
Get the subtitle manager singleton instance.

@return Subtitle manager.
```

<a id="sym-1388279"></a>

## FSubtitleManager::OnSetSubtitleText

Source/Runtime/Engine/Public/SubtitleManager.h, строка 160 · function

```
FSubtitleManagerSetSubtitleText & FSubtitleManager::OnSetSubtitleText()
```

Границы Ctags · строки 160–160

```
160 Возвращает OnSetSubtitleTextDelegate
```

<a id="sym-1388280"></a>

## FSubtitleManager::SetMovieSubtitle

Source/Runtime/Engine/Public/SubtitleManager.h, строка 169 · prototype

```
void FSubtitleManager::SetMovieSubtitle(UObject * SubtitleOwner,const TArray<FString> & Subtitles)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356057)

Комментарий исходника

```
HACK: Accept a movie subtitle and display it to all currently registered displays. This will not
work with the old Canvas drawing system.

@param SubtitleOwner		The owner of the movie subtitle. If this is null, the subtitle will not be set
@param MovieSubtitles	The subtitle text to display to all currently active displays
```

<a id="sym-1388281"></a>

## FSubtitleManager::DisplaySubtitle_ToDisplays

Source/Runtime/Engine/Public/SubtitleManager.h, строка 174 · prototype

```
void FSubtitleManager::DisplaySubtitle_ToDisplays(FActiveSubtitle * Subtitle)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356051)

Комментарий исходника

```
HACK: Displays a subtitle through objects that are bound to the delegate
```

<a id="sym-1388282"></a>

## FSubtitleManager::SubtitleCuesToString

Source/Runtime/Engine/Public/SubtitleManager.h, строка 177 · prototype

```
FString FSubtitleManager::SubtitleCuesToString(FActiveSubtitle * Subtitle)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356050)

Комментарий исходника

```
HACK: Builds a subtitle string from all cues in the supplied subtitle
```

<a id="sym-1388283"></a>

## ISubtitlesAndClosedCaptionsModule::GetModularFeatureName

Source/Runtime/Engine/Public/Subtitles/ISubtitlesAndClosedCaptionsModule.h, строка 14 · function

```
FName ISubtitlesAndClosedCaptionsModule::GetModularFeatureName()
```

AST · строки 14–18

```
16 Объявляет — static const FName FeatureName = FName("SubtitlesAndClosedCaptions");
17 Возвращает FeatureName
```

<a id="sym-1388284"></a>

## ISubtitlesAndClosedCaptionsModule::GetAssetUserDataClass

Source/Runtime/Engine/Public/Subtitles/ISubtitlesAndClosedCaptionsModule.h, строка 20 · prototype

```
TSubclassOf<UAssetUserData> ISubtitlesAndClosedCaptionsModule::GetAssetUserDataClass() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388285"></a>

## FSubtitleAssetData::operator ==

Source/Runtime/Engine/Public/Subtitles/SubtitlesAndClosedCaptionsTypes.h, строка 99 · function

```
const bool FSubtitleAssetData::operator ==(const FSubtitleAssetData & Other) const
```

AST · строки 99–103

```
101 Возвращает ((Text.EqualTo(Other.Text) && (SubtitleDurationType == Other.SubtitleDurationType) && (Duration == Other.Duration) && (StartOffset == Other.StartOffset) && (Priority == Other.Priority) && (SubtitleType == Other.SubtitleType)))
```

<a id="sym-1388286"></a>

## USubtitleAssetUserData::GetMaximumDuration

Source/Runtime/Engine/Public/Subtitles/SubtitlesAndClosedCaptionsTypes.h, строка 119 · function

```
float USubtitleAssetUserData::GetMaximumDuration() const
```

AST · строки 119–129

```
121 Объявляет — float Duration = 0.f;
122 Перебор — for (const FSubtitleAssetData& Entry : Subtitles)
124   Объявляет — const float EntryDuration = Entry.Duration + Entry.StartOffset;
125   Записывает в Duration значение FMath::Max(Duration, EntryDuration)
128 Возвращает Duration
```

<a id="sym-1388287"></a>

## USubtitleAssetUserData::PostEditChangeProperty

Source/Runtime/Engine/Public/Subtitles/SubtitlesAndClosedCaptionsTypes.h, строка 133 · prototype

```
void USubtitleAssetUserData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356058)

<a id="sym-1388288"></a>

## USubtitleAssetUserData::PostInitProperties

Source/Runtime/Engine/Public/Subtitles/SubtitlesAndClosedCaptionsTypes.h, строка 134 · prototype

```
void USubtitleAssetUserData::PostInitProperties()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356059)

<a id="sym-1388289"></a>

## USubtitleAssetUserData::PostLoad

Source/Runtime/Engine/Public/Subtitles/SubtitlesAndClosedCaptionsTypes.h, строка 135 · prototype

```
void USubtitleAssetUserData::PostLoad()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356060)

<a id="sym-1388290"></a>

## FAllSurfaceLevelFilter::IsSuitable

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 26 · function

```
bool FAllSurfaceLevelFilter::IsSuitable(const ULevel * Level)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-1388291"></a>

## FCurrentLevelSurfaceLevelFilter::IsSuitable

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 38 · function

```
bool FCurrentLevelSurfaceLevelFilter::IsSuitable(const ULevel * Level)
```

Возвращает результат Level->IsCurrentLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Level->IsCurrentLevel()
```

<a id="sym-1388292"></a>

## TSurfaceIteratorBase::operator *

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 64 · function

```
FBspSurf * TSurfaceIteratorBase::operator *()
```

AST · строки 64–68

```
66 Вызывает check( CurrentSurface )
67 Возвращает CurrentSurface
```

<a id="sym-1388293"></a>

## TSurfaceIteratorBase::operator ->

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 69 · function

```
FBspSurf * TSurfaceIteratorBase::operator ->()
```

AST · строки 69–73

```
71 Вызывает check( CurrentSurface )
72 Возвращает CurrentSurface
```

<a id="sym-1388294"></a>

## TSurfaceIteratorBase::operator bool

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 74 · function

```
TSurfaceIteratorBase::operator bool() const
```

Возвращает результат применения оператора ! к bReachedEnd.

Границы Ctags · строки 74–77

```
76 Возвращает !bReachedEnd
```

<a id="sym-1388295"></a>

## TSurfaceIteratorBase::GetModel

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 79 · function

```
UModel * TSurfaceIteratorBase::GetModel()
```

AST · строки 79–83

```
81 Вызывает check( !bReachedEnd )
82 Возвращает World->GetLevel(LevelIndex)->Model
```

<a id="sym-1388296"></a>

## TSurfaceIteratorBase::GetSurfaceIndex

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 85 · function

```
int32 TSurfaceIteratorBase::GetSurfaceIndex() const
```

AST · строки 85–89

```
87 Вызывает check( !bReachedEnd )
88 Возвращает SurfaceIndex
```

<a id="sym-1388297"></a>

## TSurfaceIteratorBase::GetLevelIndex

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 91 · function

```
int32 TSurfaceIteratorBase::GetLevelIndex() const
```

AST · строки 91–95

```
93 Вызывает check( !bReachedEnd )
94 Возвращает LevelIndex
```

<a id="sym-1388298"></a>

## TSurfaceIteratorBase::GetWorld

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 97 · function

```
UWorld * TSurfaceIteratorBase::GetWorld()
```

AST · строки 97–101

```
99 Вызывает check( !bReachedEnd )
100 Возвращает World
```

<a id="sym-1388299"></a>

## TSurfaceIteratorBase::GetLevel

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 102 · function

```
ULevel * TSurfaceIteratorBase::GetLevel() const
```

AST · строки 102–106

```
104 Вызывает check( !bReachedEnd )
105 Возвращает World->GetLevel(LevelIndex)
```

<a id="sym-1388300"></a>

## TSurfaceIteratorBase::operator ++

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 107 · function

```
void TSurfaceIteratorBase::operator ++()
```

AST · строки 107–149

```
109 Записывает в CurrentSurface значение NULL
111 Объявляет — ULevel* Level = World->GetLevel(LevelIndex);
112 Цикл с условием — while ( !bReachedEnd && !CurrentSurface )
115   Если ( !LevelFilter::IsSuitable( Level ) || ++SurfaceIndex >= Level->Model->Surfs.Num() )
117     Если ( ++LevelIndex >= World->GetNumLevels() )
120       Записывает в bReachedEnd значение true
121       Записывает в LevelIndex значение 0
122       Записывает в SurfaceIndex значение 0
123       Записывает в CurrentSurface значение NULL
124       Выходит из ближайшего цикла или switch — break;
126     Иначе
129       Записывает в Level значение World->GetLevel(LevelIndex)
130       Если ( !LevelFilter::IsSuitable( Level ) )
132         Переходит к следующей итерации — continue;
135       Записывает в SurfaceIndex значение 0
137       Если ( SurfaceIndex >= Level->Model->Surfs.Num() )
139         Переходит к следующей итерации — continue;
143   Записывает в CurrentSurface значение &Level->Model->Surfs[SurfaceIndex]
144   Если ( !SurfaceFilterType::IsSuitable( CurrentSurface ) )
146     Записывает в CurrentSurface значение NULL
```

<a id="sym-1388301"></a>

## TSurfaceIteratorBase::TSurfaceIteratorBase

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 152 · function

```
TSurfaceIteratorBase::TSurfaceIteratorBase(UWorld * InWorld)
```

AST · строки 152–158

```
153 Инициализирует — : bReachedEnd( false ) , World( InWorld ) , LevelIndex( 0 ) , SurfaceIndex( -1 ) , CurrentSurface( NULL )
158 Пустое тело функции.
```

<a id="sym-1388302"></a>

## FAllSurfaceFilter::IsSuitable

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 189 · function

```
bool FAllSurfaceFilter::IsSuitable(const FBspSurf * Surface)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 189–192

```
191 Возвращает true
```

<a id="sym-1388303"></a>

## TSurfaceIterator::TSurfaceIterator

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 204 · function

```
TSurfaceIterator::TSurfaceIterator(UWorld * InWorld)
```

AST · строки 204–209

```
205 Инициализирует — : Super( InWorld )
208 Операция — ++(*this)
```

<a id="sym-1388304"></a>

## FSelectedSurfaceFilter::IsSuitable

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 224 · function

```
bool FSelectedSurfaceFilter::IsSuitable(const FBspSurf * Surface)
```

AST · строки 224–227

```
226 Возвращает (Surface->PolyFlags & PF_Selected) ? true : false
```

<a id="sym-1388305"></a>

## TSelectedSurfaceIterator::TSelectedSurfaceIterator

Source/Runtime/Engine/Public/SurfaceIterators.h, строка 239 · function

```
TSelectedSurfaceIterator::TSelectedSurfaceIterator(UWorld * InWorld)
```

AST · строки 239–244

```
240 Инициализирует — : Super( InWorld )
243 Операция — ++(*this)
```

<a id="sym-1388306"></a>

## FSystemSettingsData::FSystemSettingsData

Source/Runtime/Engine/Public/SystemSettings.h, строка 20 · prototype

```
FSystemSettingsData::FSystemSettingsData()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356063)

Комментарий исходника

```
ctor
```

<a id="sym-1388307"></a>

## FSystemSettingsData::LoadFromIni

Source/Runtime/Engine/Public/SystemSettings.h, строка 23 · prototype

```
void FSystemSettingsData::LoadFromIni(const TCHAR * IniSection,const FString & IniFilename=GEngineIni,bool bAllowMissingValues=true,bool * FoundValues=NULL)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356066)

Комментарий исходника

```
loads settings from the given section in the given ini
```

<a id="sym-1388308"></a>

## OnSetCVarFromIniEntry

Source/Runtime/Engine/Public/SystemSettings.h, строка 27 · prototype

```
void OnSetCVarFromIniEntry(const TCHAR * IniFile,const TCHAR * Key,const TCHAR * Value,uint32 SetBy,bool bAllowCheating=false)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356078)

<a id="sym-1388309"></a>

## FSystemSettings::FSystemSettings

Source/Runtime/Engine/Public/SystemSettings.h, строка 37 · prototype

```
FSystemSettings::FSystemSettings()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356067)

Комментарий исходника

```
Constructor, initializing all member variables.
```

<a id="sym-1388310"></a>

## FSystemSettings::Initialize

Source/Runtime/Engine/Public/SystemSettings.h, строка 44 · prototype

```
void FSystemSettings::Initialize(bool bSetupForEditor)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356073)

Комментарий исходника

```
Initializes system settings and included texture LOD settings.

@param bSetupForEditor	Whether to initialize settings for Editor
```

<a id="sym-1388311"></a>

## FSystemSettings::ApplyOverrides

Source/Runtime/Engine/Public/SystemSettings.h, строка 47 · prototype

```
void FSystemSettings::ApplyOverrides()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356077)

Комментарий исходника

```
Applies setting overrides based on command line options.
```

<a id="sym-1388312"></a>

## FSystemSettings::Exec

Source/Runtime/Engine/Public/SystemSettings.h, строка 51 · prototype

```
bool FSystemSettings::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356075)

<a id="sym-1388313"></a>

## FSystemSettings::GetForce0Mask

Source/Runtime/Engine/Public/SystemSettings.h, строка 56 · function

```
const FEngineShowFlags & FSystemSettings::GetForce0Mask() const
```

Границы Ctags · строки 56–56

```
56 Возвращает Force0Mask
```

<a id="sym-1388314"></a>

## FSystemSettings::GetForce1Mask

Source/Runtime/Engine/Public/SystemSettings.h, строка 58 · function

```
const FEngineShowFlags & FSystemSettings::GetForce1Mask() const
```

Границы Ctags · строки 58–58

```
58 Возвращает Force1Mask
```

<a id="sym-1388315"></a>

## FSystemSettings::LoadFromIni

Source/Runtime/Engine/Public/SystemSettings.h, строка 72 · prototype

```
void FSystemSettings::LoadFromIni()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356076)

Комментарий исходника

```
Loads settings from the ini. (purposely override the inherited name so people can't accidentally call it.)
```

<a id="sym-1388316"></a>

## FSystemSettings::RegisterShowFlagConsoleVariables

Source/Runtime/Engine/Public/SystemSettings.h, строка 77 · prototype

```
void FSystemSettings::RegisterShowFlagConsoleVariables()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356068)

Комментарий исходника

```
Makes System Settings take effect on the rendering thread
```

<a id="sym-1388317"></a>

## FSystemSettings::CVarSink

Source/Runtime/Engine/Public/SystemSettings.h, строка 82 · prototype

```
void FSystemSettings::CVarSink()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356074)

Комментарий исходника

```
Console variable sink - called when cvars have changed
```

<a id="sym-1388318"></a>

## UE::Tick::FSyncPointDescription::IsValid

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 96 · function

```
bool UE::Tick::FSyncPointDescription::IsValid() const
```

AST · строки 96–99

```
98 Возвращает !RegisteredName.IsNone()
```

<a id="sym-1388319"></a>

## UE::Tick::FSyncPointDescription::WasLoadedFromSettings

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 102 · function

```
bool UE::Tick::FSyncPointDescription::WasLoadedFromSettings() const
```

Возвращает результат SourceName.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает SourceName.IsNone()
```

<a id="sym-1388320"></a>

## UE::Tick::UTaskSyncManagerSettings::PostEditChangeProperty

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 115 · prototype

```
void UE::Tick::UTaskSyncManagerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356084)

<a id="sym-1388321"></a>

## UE::Tick::UTaskSyncManagerSettings::SupportsAutoRegistration

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 116 · prototype

```
bool UE::Tick::UTaskSyncManagerSettings::SupportsAutoRegistration() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356085)

<a id="sym-1388322"></a>

## UE::Tick::FTaskSyncResult::FTaskSyncResult

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 203 · function

```
UE::Tick::FTaskSyncResult::FTaskSyncResult()
```

AST · строки 203–206

```
204 Инициализирует — : OperationResult(ESyncOperationResult::Invalid) , SyncStatus(ESyncPointStatus::Unknown)
206 Пустое тело функции.
```

<a id="sym-1388323"></a>

## UE::Tick::FTaskSyncResult::FTaskSyncResult

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 209 · function

```
UE::Tick::FTaskSyncResult::FTaskSyncResult(ESyncOperationResult Result,ESyncPointStatus Status=ESyncPointStatus::Unknown)
```

AST · строки 209–212

```
210 Инициализирует — : OperationResult(Result) , SyncStatus(Status)
212 Пустое тело функции.
```

<a id="sym-1388324"></a>

## UE::Tick::FTaskSyncResult::IsValid

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 215 · function

```
bool UE::Tick::FTaskSyncResult::IsValid() const
```

Результат определяет оператор != для левого операнда OperationResult и правого операнда ESyncOperationResult::Invalid.

AST · строки 215–218

```
217 Возвращает OperationResult != ESyncOperationResult::Invalid
```

<a id="sym-1388325"></a>

## UE::Tick::FTaskSyncResult::WasSuccessful

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 221 · function

```
bool UE::Tick::FTaskSyncResult::WasSuccessful() const
```

Результат определяет оператор == для левого операнда OperationResult и правого операнда ESyncOperationResult::Success.

AST · строки 221–224

```
223 Возвращает OperationResult == ESyncOperationResult::Success
```

<a id="sym-1388326"></a>

## UE::Tick::FTaskSyncResult::operator bool

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 227 · function

```
UE::Tick::FTaskSyncResult::operator bool() const
```

Возвращает результат WasSuccessful без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 227–230

```
229 Возвращает WasSuccessful()
```

<a id="sym-1388327"></a>

## UE::Tick::FTaskSyncResult::WasTaskCreatedForFrame

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 233 · function

```
bool UE::Tick::FTaskSyncResult::WasTaskCreatedForFrame() const
```

Результат определяет оператор >= для левого операнда SyncStatus и правого операнда ESyncPointStatus::TaskCreated.

AST · строки 233–236

```
235 Возвращает SyncStatus >= ESyncPointStatus::TaskCreated
```

<a id="sym-1388328"></a>

## UE::Tick::FTaskSyncResult::WasActivatedForFrame

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 239 · function

```
bool UE::Tick::FTaskSyncResult::WasActivatedForFrame() const
```

Результат определяет оператор >= для левого операнда SyncStatus и правого операнда ESyncPointStatus::Dispatched.

AST · строки 239–242

```
241 Возвращает SyncStatus >= ESyncPointStatus::Dispatched
```

<a id="sym-1388329"></a>

## UE::Tick::FWorldContextId::GetContextIdForWorld

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 258 · prototype

```
FWorldContextId UE::Tick::FWorldContextId::GetContextIdForWorld(const UWorld * World)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356086)

Комментарий исходника

```
Construct from a world pointer, if it is null or not part of a tickable world context it will return an invalid id
```

<a id="sym-1388330"></a>

## UE::Tick::FWorldContextId::FWorldContextId

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 261 · function

```
UE::Tick::FWorldContextId::FWorldContextId()
```

AST · строки 261–263

```
262 Инициализирует — : WorldId(InvalidWorldContextId)
263 Пустое тело функции.
```

<a id="sym-1388331"></a>

## UE::Tick::FWorldContextId::FWorldContextId

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 266 · function

```
UE::Tick::FWorldContextId::FWorldContextId(FInternalId InWorldId)
```

AST · строки 266–268

```
267 Инициализирует — : WorldId(InWorldId)
268 Пустое тело функции.
```

<a id="sym-1388332"></a>

## UE::Tick::FWorldContextId::FWorldContextId

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 271 · function

```
UE::Tick::FWorldContextId::FWorldContextId(const UWorld * InWorld)
```

AST · строки 271–274

```
273 Записывает в WorldId значение GetContextIdForWorld(InWorld).WorldId
```

<a id="sym-1388333"></a>

## UE::Tick::FWorldContextId::IsValid

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 277 · function

```
bool UE::Tick::FWorldContextId::IsValid() const
```

Результат определяет оператор > для левого операнда WorldId и правого операнда InvalidWorldContextId.

AST · строки 277–280

```
279 Возвращает WorldId > InvalidWorldContextId
```

<a id="sym-1388334"></a>

## UE::Tick::FWorldContextId::operator ==

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 282 · function

```
bool UE::Tick::FWorldContextId::operator ==(const FWorldContextId & Other) const
```

Результат определяет оператор == для левого операнда WorldId и правого операнда Other.WorldId.

AST · строки 282–285

```
284 Возвращает WorldId == Other.WorldId
```

<a id="sym-1388335"></a>

## UE::Tick::FWorldContextId::operator !=

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 287 · function

```
bool UE::Tick::FWorldContextId::operator !=(const FWorldContextId & Other) const
```

AST · строки 287–290

```
289 Возвращает !(*this == Other)
```

<a id="sym-1388336"></a>

## UE::Tick::GetTypeHash

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 292 · function

```
uint32 UE::Tick::GetTypeHash(const FWorldContextId & Context)
```

AST · строки 292–295

```
294 Возвращает static_cast<uint32>(Context.WorldId)
```

<a id="sym-1388337"></a>

## UE::Tick::FBatchContextId::FBatchContextId

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 309 · function

```
UE::Tick::FBatchContextId::FBatchContextId()
```

AST · строки 309–311

```
310 Инициализирует — : BatchId(InvalidBatch)
311 Пустое тело функции.
```

<a id="sym-1388338"></a>

## UE::Tick::FBatchContextId::FBatchContextId

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 314 · function

```
UE::Tick::FBatchContextId::FBatchContextId(FInternalId InBatchId)
```

AST · строки 314–316

```
315 Инициализирует — : BatchId(InBatchId)
316 Пустое тело функции.
```

<a id="sym-1388339"></a>

## UE::Tick::FBatchContextId::IsValid

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 319 · function

```
bool UE::Tick::FBatchContextId::IsValid() const
```

Результат определяет оператор > для левого операнда BatchId и правого операнда InvalidBatch.

AST · строки 319–322

```
321 Возвращает BatchId > InvalidBatch
```

<a id="sym-1388340"></a>

## UE::Tick::FBatchContextId::operator ==

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 324 · function

```
bool UE::Tick::FBatchContextId::operator ==(const FBatchContextId & Other) const
```

Результат определяет оператор == для левого операнда BatchId и правого операнда Other.BatchId.

AST · строки 324–327

```
326 Возвращает BatchId == Other.BatchId
```

<a id="sym-1388341"></a>

## UE::Tick::FBatchContextId::operator !=

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 329 · function

```
bool UE::Tick::FBatchContextId::operator !=(const FBatchContextId & Other) const
```

AST · строки 329–332

```
331 Возвращает !(*this == Other)
```

<a id="sym-1388342"></a>

## UE::Tick::GetTypeHash

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 334 · function

```
uint32 UE::Tick::GetTypeHash(const FBatchContextId & Context)
```

AST · строки 334–337

```
336 Возвращает static_cast<uint32>(Context.BatchId)
```

<a id="sym-1388343"></a>

## UE::Tick::FSyncPointId::FSyncPointId

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 351 · function

```
UE::Tick::FSyncPointId::FSyncPointId()
```

AST · строки 351–353

```
352 Инициализирует — : SyncId(InvalidSyncPoint)
353 Пустое тело функции.
```

<a id="sym-1388344"></a>

## UE::Tick::FSyncPointId::FSyncPointId

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 356 · function

```
UE::Tick::FSyncPointId::FSyncPointId(FInternalId InSyncId,FBatchContextId InBatchContext)
```

AST · строки 356–359

```
357 Инициализирует — : SyncId(InSyncId) , BatchContext(InBatchContext)
359 Пустое тело функции.
```

<a id="sym-1388345"></a>

## UE::Tick::FSyncPointId::IsValid

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 362 · function

```
bool UE::Tick::FSyncPointId::IsValid() const
```

Результат определяет оператор > для левого операнда SyncId и правого операнда InvalidSyncPoint.

AST · строки 362–365

```
364 Возвращает SyncId > InvalidSyncPoint
```

<a id="sym-1388346"></a>

## UE::Tick::FSyncPointId::GetBatchContext

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 368 · function

```
FBatchContextId UE::Tick::FSyncPointId::GetBatchContext() const
```

AST · строки 368–371

```
370 Возвращает BatchContext
```

<a id="sym-1388347"></a>

## UE::Tick::FSyncPointId::operator ==

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 373 · function

```
bool UE::Tick::FSyncPointId::operator ==(const FSyncPointId & Other) const
```

AST · строки 373–376

```
375 Возвращает BatchContext == Other.BatchContext && SyncId == Other.SyncId
```

<a id="sym-1388348"></a>

## UE::Tick::FSyncPointId::operator !=

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 378 · function

```
bool UE::Tick::FSyncPointId::operator !=(const FSyncPointId & Other) const
```

AST · строки 378–381

```
380 Возвращает !(*this == Other)
```

<a id="sym-1388349"></a>

## UE::Tick::GetTypeHash

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 383 · function

```
uint32 UE::Tick::GetTypeHash(const FSyncPointId & SyncPoint)
```

AST · строки 383–386

```
385 Возвращает GetTypeHash(SyncPoint.BatchContext) + SyncPoint.SyncId
```

<a id="sym-1388350"></a>

## UE::Tick::FActiveSyncWorkHandle::FActiveSyncWorkHandle

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 411 · prototype

```
UE::Tick::FActiveSyncWorkHandle::FActiveSyncWorkHandle()
```

Явное объявление · строки 411–411

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388351"></a>

## UE::Tick::FActiveSyncWorkHandle::~FActiveSyncWorkHandle

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 412 · prototype

```
UE::Tick::FActiveSyncWorkHandle::~FActiveSyncWorkHandle()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356087)

<a id="sym-1388352"></a>

## UE::Tick::FActiveSyncWorkHandle::FActiveSyncWorkHandle

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 414 · prototype

```
UE::Tick::FActiveSyncWorkHandle::FActiveSyncWorkHandle(FActiveSyncWorkHandle &&)
```

Явное объявление · строки 414–414

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388353"></a>

## UE::Tick::FActiveSyncWorkHandle::operator =

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 415 · prototype

```
FActiveSyncWorkHandle & UE::Tick::FActiveSyncWorkHandle::operator =(FActiveSyncWorkHandle &&)
```

Явное объявление · строки 415–415

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388354"></a>

## UE::Tick::FActiveSyncWorkHandle::FActiveSyncWorkHandle

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 418 · prototype

```
UE::Tick::FActiveSyncWorkHandle::FActiveSyncWorkHandle(const FActiveSyncWorkHandle &)
```

Явное объявление · строки 418–418

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388355"></a>

## UE::Tick::FActiveSyncWorkHandle::operator =

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 419 · prototype

```
FActiveSyncWorkHandle & UE::Tick::FActiveSyncWorkHandle::operator =(const FActiveSyncWorkHandle &)
```

Явное объявление · строки 419–419

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388356"></a>

## UE::Tick::FActiveSyncWorkHandle::IsValid

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 422 · prototype

```
bool UE::Tick::FActiveSyncWorkHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356088)

Комментарий исходника

```
True if this points to a real sync point
```

<a id="sym-1388357"></a>

## UE::Tick::FActiveSyncWorkHandle::GetDependencyTickFunction

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 428 · prototype

```
FTickFunction * UE::Tick::FActiveSyncWorkHandle::GetDependencyTickFunction()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356089)

Комментарий исходника

```
Returns a raw pointer to the tick function that implements this handle which can be passed into AddPrerequisite. 
This is only valid to call on the game thread and should not be cached.
```

<a id="sym-1388358"></a>

## UE::Tick::FActiveSyncWorkHandle::HasReservedWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 431 · prototype

```
bool UE::Tick::FActiveSyncWorkHandle::HasReservedWork() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356090)

Комментарий исходника

```
True if this handle has been used to reserve work. This will still be true until work is abandoned
```

<a id="sym-1388359"></a>

## UE::Tick::FActiveSyncWorkHandle::HasRequestedWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 434 · prototype

```
bool UE::Tick::FActiveSyncWorkHandle::HasRequestedWork() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356091)

Комментарий исходника

```
True if this handle has been used to request work. This will still be true until work is abandoned
```

<a id="sym-1388360"></a>

## UE::Tick::FActiveSyncWorkHandle::HasWorkQueue

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 437 · prototype

```
bool UE::Tick::FActiveSyncWorkHandle::HasWorkQueue() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356092)

Комментарий исходника

```
True if this handle is associated with a work queue that can be added to
```

<a id="sym-1388361"></a>

## UE::Tick::FActiveSyncWorkHandle::ReserveFutureWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 443 · prototype

```
bool UE::Tick::FActiveSyncWorkHandle::ReserveFutureWork(ESyncWorkRepetition Repeat)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356095)

Комментарий исходника

```
Request to reserve work using this handle, which must be filled to complete the frame's tasks. 
If EveryFrame is passed in, it will reserve work at the start of every frame that must be requested or abandoned.
```

<a id="sym-1388362"></a>

## UE::Tick::FActiveSyncWorkHandle::RequestWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 449 · prototype

```
bool UE::Tick::FActiveSyncWorkHandle::RequestWork(FTickFunction * FunctionToExecute,ESyncWorkRepetition Repeat)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356096)

Комментарий исходника

```
Requests that a tick function be executed by the sync point, this fills any reservations and may trigger tasks.
If EveryFrame is passed in, it will request the same function every frame until it is abandoned.
```

<a id="sym-1388363"></a>

## UE::Tick::FActiveSyncWorkHandle::QueueWorkFunction

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 452 · prototype

```
bool UE::Tick::FActiveSyncWorkHandle::QueueWorkFunction(FWorkFunction && WorkFunction)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356097)

Комментарий исходника

```
Adds an arbitrary work function to the queue of work to execute later, this will fail if work has already been requested or reserved
```

<a id="sym-1388364"></a>

## UE::Tick::FActiveSyncWorkHandle::SendQueuedWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 455 · prototype

```
bool UE::Tick::FActiveSyncWorkHandle::SendQueuedWork(FGraphEventRef * TaskToExtend=nullptr)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356098)

Комментарий исходника

```
Sends any previously queued work to be executed as part of the sync point. Will call DontCompleteUntil on passed in TaskToExtend if valid
```

<a id="sym-1388365"></a>

## UE::Tick::FActiveSyncWorkHandle::AbandonWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 462 · prototype

```
bool UE::Tick::FActiveSyncWorkHandle::AbandonWork()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356093)

Комментарий исходника

```
Abandon any requested or reserved work and return to how it was at initial registration.
This clears HasReserved/HasRequested, but does not invalidate the handle.
Return true if there was any requested/reserved work to abandon.
```

<a id="sym-1388366"></a>

## UE::Tick::FActiveSyncWorkHandle::Reset

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 465 · prototype

```
bool UE::Tick::FActiveSyncWorkHandle::Reset()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356094)

Комментарий исходника

```
Completely reset this handle, which will abandon work and prevent any future use. This returns true if it was valid before
```

<a id="sym-1388367"></a>

## UE::Tick::FActiveSyncWorkHandle::GetIndex

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 487 · function

```
int32 UE::Tick::FActiveSyncWorkHandle::GetIndex() const
```

AST · строки 487–490

```
489 Возвращает static_cast<int32>(WorkIndex)
```

<a id="sym-1388368"></a>

## UE::Tick::FActiveSyncWorkHandle::ResetInternal

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 493 · function

```
void UE::Tick::FActiveSyncWorkHandle::ResetInternal()
```

AST · строки 493–500

```
495 Вызывает SyncPoint.Reset()
496 Записывает в WorkIndex значение 0
497 Записывает в bWorkReserved значение false
498 Записывает в bWorkRequested значение false
499 Записывает в bHasWorkQueue значение false
```

<a id="sym-1388369"></a>

## UE::Tick::FWorkQueueTickFunction::FWorkQueueTickFunction

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 512 · prototype

```
UE::Tick::FWorkQueueTickFunction::FWorkQueueTickFunction()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356099)

<a id="sym-1388370"></a>

## UE::Tick::FWorkQueueTickFunction::~FWorkQueueTickFunction

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 513 · prototype

```
UE::Tick::FWorkQueueTickFunction::~FWorkQueueTickFunction()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356100)

<a id="sym-1388371"></a>

## UE::Tick::FWorkQueueTickFunction::IsWorkExecuting

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 516 · function

```
bool UE::Tick::FWorkQueueTickFunction::IsWorkExecuting() const
```

Результат определяет оператор != для левого операнда WorkExecutionIndex и правого операнда INDEX_NONE.

AST · строки 516–519

```
518 Возвращает WorkExecutionIndex != INDEX_NONE
```

<a id="sym-1388372"></a>

## UE::Tick::FWorkQueueTickFunction::HasQueuedWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 522 · function

```
bool UE::Tick::FWorkQueueTickFunction::HasQueuedWork() const
```

AST · строки 522–525

```
524 Возвращает IsWorkExecuting() || QueuedWork.Num() > 0
```

<a id="sym-1388373"></a>

## UE::Tick::FWorkQueueTickFunction::IsQueueOpen

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 528 · function

```
bool UE::Tick::FWorkQueueTickFunction::IsQueueOpen() const
```

AST · строки 528–531

```
530 Возвращает !IsWorkExecuting() && bSetAsOpen
```

<a id="sym-1388374"></a>

## UE::Tick::FWorkQueueTickFunction::SetQueueOpen

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 534 · prototype

```
void UE::Tick::FWorkQueueTickFunction::SetQueueOpen(bool bShouldBeOpen)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356101)

Комментарий исходника

```
Explicitly close or open the queue, can be used to finalize before execution
```

<a id="sym-1388375"></a>

## UE::Tick::FWorkQueueTickFunction::AddWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 537 · prototype

```
bool UE::Tick::FWorkQueueTickFunction::AddWork(FWorkFunction && Work)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356102)

Комментарий исходника

```
Try to add a new function to the queue
```

<a id="sym-1388376"></a>

## UE::Tick::FWorkQueueTickFunction::ClearWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 540 · prototype

```
void UE::Tick::FWorkQueueTickFunction::ClearWork()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356103)

Комментарий исходника

```
Clear the queue, not allowed if execution has started
```

<a id="sym-1388377"></a>

## UE::Tick::FWorkQueueTickFunction::ExecuteWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 543 · prototype

```
void UE::Tick::FWorkQueueTickFunction::ExecuteWork()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356104)

Комментарий исходника

```
Actually execute the work, also called by execute tick if this scheduled as a normal tick
```

<a id="sym-1388378"></a>

## UE::Tick::FWorkQueueTickFunction::SetDebugName

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 546 · prototype

```
void UE::Tick::FWorkQueueTickFunction::SetDebugName(FName InDebugName,const FString & InDetailString=FString ())
```

[Разбор связанной реализации](symbols-1357.md#sym-1356105)

Комментарий исходника

```
Sets the debug name used by DiagnosticContext
```

<a id="sym-1388379"></a>

## UE::Tick::FWorkQueueTickFunction::SetClearAfterExecute

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 549 · prototype

```
void UE::Tick::FWorkQueueTickFunction::SetClearAfterExecute(bool bShouldClear)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356109)

Комментарий исходника

```
Sets if it should clear the queue after every execution (default behavior)
```

<a id="sym-1388380"></a>

## UE::Tick::FWorkQueueTickFunction::SetOpenAfterExecute

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 552 · prototype

```
void UE::Tick::FWorkQueueTickFunction::SetOpenAfterExecute(bool bShouldOpen)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356110)

Комментарий исходника

```
Sets if it should reopen a closed queue after every execution (default behavior)
```

<a id="sym-1388381"></a>

## UE::Tick::FWorkQueueTickFunction::ExecuteTick

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 557 · prototype

```
void UE::Tick::FWorkQueueTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356106)

Комментарий исходника

```
FTickFunction interface
```

<a id="sym-1388382"></a>

## UE::Tick::FWorkQueueTickFunction::DiagnosticMessage

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 558 · prototype

```
FString UE::Tick::FWorkQueueTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356107)

<a id="sym-1388383"></a>

## UE::Tick::FWorkQueueTickFunction::DiagnosticContext

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 559 · prototype

```
FName UE::Tick::FWorkQueueTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356108)

<a id="sym-1388384"></a>

## UE::Tick::FActiveSyncPoint::FActiveSyncPoint

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 577 · prototype

```
UE::Tick::FActiveSyncPoint::FActiveSyncPoint()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356116)

<a id="sym-1388385"></a>

## UE::Tick::FActiveSyncPoint::GetDescription

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 580 · function

```
const FSyncPointDescription & UE::Tick::FActiveSyncPoint::GetDescription() const
```

Границы Ctags · строки 580–580

```
580 Возвращает SyncPointDescription
```

<a id="sym-1388386"></a>

## UE::Tick::FActiveSyncPoint::GetSyncPointId

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 583 · function

```
const FSyncPointId & UE::Tick::FActiveSyncPoint::GetSyncPointId() const
```

Границы Ctags · строки 583–583

```
583 Возвращает SyncPointId
```

<a id="sym-1388387"></a>

## UE::Tick::FActiveSyncPoint::GetWorldContextId

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 586 · function

```
const FWorldContextId & UE::Tick::FActiveSyncPoint::GetWorldContextId() const
```

Границы Ctags · строки 586–586

```
586 Возвращает WorldContextId
```

<a id="sym-1388388"></a>

## UE::Tick::FActiveSyncPoint::GetFrameStatus

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 589 · function

```
ESyncPointStatus UE::Tick::FActiveSyncPoint::GetFrameStatus() const
```

AST · строки 589–589

```
589 Возвращает FrameStatus
```

<a id="sym-1388389"></a>

## UE::Tick::FActiveSyncPoint::IsTickGroupWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 592 · function

```
bool UE::Tick::FActiveSyncPoint::IsTickGroupWork() const
```

AST · строки 592–592

```
592 Возвращает !SyncPointId.IsValid()
```

<a id="sym-1388390"></a>

## UE::Tick::FActiveSyncPoint::RegisterWorkHandle

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 595 · prototype

```
FActiveSyncWorkHandle UE::Tick::FActiveSyncPoint::RegisterWorkHandle()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356128)

Комментарий исходника

```
Registers a new work handle that can be used to reserve and request work
```

<a id="sym-1388391"></a>

## UE::Tick::FActiveSyncPoint::ReserveFutureWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 598 · prototype

```
bool UE::Tick::FActiveSyncPoint::ReserveFutureWork(FActiveSyncWorkHandle & Handle,ESyncWorkRepetition Repeat)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356129)

Комментарий исходника

```
Uses handle to reserve work for later, that can be requested when ready
```

<a id="sym-1388392"></a>

## UE::Tick::FActiveSyncPoint::RequestWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 601 · prototype

```
bool UE::Tick::FActiveSyncPoint::RequestWork(FActiveSyncWorkHandle & Handle,FTickFunction * WorkFunction,ESyncWorkRepetition Repeat)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356130)

Комментарий исходника

```
Creates a new item of work bound to a specific function
```

<a id="sym-1388393"></a>

## UE::Tick::FActiveSyncPoint::QueueWorkFunction

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 604 · prototype

```
bool UE::Tick::FActiveSyncPoint::QueueWorkFunction(FActiveSyncWorkHandle & Handle,FWorkFunction && WorkFunction)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356131)

Комментарий исходника

```
Adds an arbitrary work function to the queue of work to execute later, this will fail if work has already been requested or reserved
```

<a id="sym-1388394"></a>

## UE::Tick::FActiveSyncPoint::SendQueuedWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 607 · prototype

```
bool UE::Tick::FActiveSyncPoint::SendQueuedWork(FActiveSyncWorkHandle & Handle,FGraphEventRef * TaskToExtend=nullptr)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356132)

Комментарий исходника

```
Sends any previously queued work to be executed as part of the sync point. Will call DontCompleteUntil on passed in TaskToExtend if valid
```

<a id="sym-1388395"></a>

## UE::Tick::FActiveSyncPoint::AbandonWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 610 · prototype

```
bool UE::Tick::FActiveSyncPoint::AbandonWork(FActiveSyncWorkHandle & Handle)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356133)

Комментарий исходника

```
Abandons requested or reserved work, which could trigger other work to start
```

<a id="sym-1388396"></a>

## UE::Tick::FActiveSyncPoint::ResetWorkHandle

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 613 · prototype

```
bool UE::Tick::FActiveSyncPoint::ResetWorkHandle(FActiveSyncWorkHandle & Handle)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356134)

Комментарий исходника

```
Resets a handle
```

<a id="sym-1388397"></a>

## UE::Tick::FActiveSyncPoint::FActiveSyncWork::FActiveSyncWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 662 · function

```
UE::Tick::FActiveSyncPoint::FActiveSyncWork::FActiveSyncWork()
```

AST · строки 662–666

```
663 Инициализирует — : StateValue(0) , TickFunction(nullptr)
665 Пустое тело функции.
```

<a id="sym-1388398"></a>

## UE::Tick::FActiveSyncPoint::FActiveSyncWork::~FActiveSyncWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 668 · function

```
UE::Tick::FActiveSyncPoint::FActiveSyncWork::~FActiveSyncWork()
```

AST · строки 668–674

```
670 Если (bAllocatedTickFunction && TickFunction)
672   Операция — delete TickFunction
```

<a id="sym-1388399"></a>

## UE::Tick::FActiveSyncPoint::FActiveSyncWork::SetTickFunction

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 676 · function

```
void UE::Tick::FActiveSyncPoint::FActiveSyncWork::SetTickFunction(FTickFunction * InTickFunction,bool bWasAllocatedInternally)
```

AST · строки 676–684

```
678 Если (bAllocatedTickFunction && TickFunction)
680   Операция — delete TickFunction
682 Записывает в TickFunction значение InTickFunction
683 Записывает в bAllocatedTickFunction значение bWasAllocatedInternally
```

<a id="sym-1388400"></a>

## UE::Tick::FActiveSyncPoint::FActiveSyncWork::Reset

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 686 · function

```
void UE::Tick::FActiveSyncPoint::FActiveSyncWork::Reset()
```

AST · строки 686–690

```
688 Вызывает SetTickFunction(nullptr, false)
689 Записывает в StateValue значение 0
```

<a id="sym-1388401"></a>

## UE::Tick::FActiveSyncPoint::FActiveSyncWork::IsInitialized

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 692 · function

```
bool UE::Tick::FActiveSyncPoint::FActiveSyncWork::IsInitialized() const
```

Результат определяет оператор != для левого операнда StateValue и правого операнда 0.

AST · строки 692–695

```
694 Возвращает StateValue != 0
```

<a id="sym-1388402"></a>

## UE::Tick::FActiveSyncPoint::FActiveSyncWork::FActiveSyncWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 697 · prototype

```
UE::Tick::FActiveSyncPoint::FActiveSyncWork::FActiveSyncWork(const FActiveSyncWork &)
```

Явное объявление · строки 697–697

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388403"></a>

## UE::Tick::FActiveSyncPoint::FActiveSyncWork::operator =

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 698 · prototype

```
FActiveSyncWork & UE::Tick::FActiveSyncPoint::FActiveSyncWork::operator =(const FActiveSyncWork &)
```

Явное объявление · строки 698–698

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388404"></a>

## UE::Tick::FActiveSyncPoint::FExecutingSyncWork::FExecutingSyncWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 710 · function

```
UE::Tick::FActiveSyncPoint::FExecutingSyncWork::FExecutingSyncWork(int32 InIndex,const FActiveSyncWork & InWork)
```

AST · строки 710–713

```
711 Инициализирует — : ActiveWorkIndex(InIndex), TickFunction(InWork.TickFunction)
713 Пустое тело функции.
```

<a id="sym-1388405"></a>

## UE::Tick::FActiveSyncPoint::FExecutingSyncWork::IsValid

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 715 · function

```
bool UE::Tick::FActiveSyncPoint::FExecutingSyncWork::IsValid() const
```

Результат определяет оператор != для левого операнда TickFunction и правого операнда nullptr.

AST · строки 715–718

```
717 Возвращает TickFunction != nullptr
```

<a id="sym-1388406"></a>

## UE::Tick::FActiveSyncPoint::FExecutingSyncWork::Invalidate

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 721 · function

```
void UE::Tick::FActiveSyncPoint::FExecutingSyncWork::Invalidate()
```

Выполняет присваивание TickFunction из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 721–724

```
723 Записывает в TickFunction значение nullptr
```

<a id="sym-1388407"></a>

## UE::Tick::FActiveSyncPoint::ExecuteTick

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 728 · prototype

```
void UE::Tick::FActiveSyncPoint::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356124)

Комментарий исходника

```
FTickFunction interface
```

<a id="sym-1388408"></a>

## UE::Tick::FActiveSyncPoint::DiagnosticMessage

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 729 · prototype

```
FString UE::Tick::FActiveSyncPoint::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356125)

<a id="sym-1388409"></a>

## UE::Tick::FActiveSyncPoint::DiagnosticContext

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 730 · prototype

```
FName UE::Tick::FActiveSyncPoint::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356126)

<a id="sym-1388410"></a>

## UE::Tick::FActiveSyncPoint::DispatchManually

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 731 · prototype

```
bool UE::Tick::FActiveSyncPoint::DispatchManually()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356127)

<a id="sym-1388411"></a>

## UE::Tick::FActiveSyncPoint::ExecuteFromGameThread

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 734 · prototype

```
void UE::Tick::FActiveSyncPoint::ExecuteFromGameThread(float DeltaTime,ELevelTick TickType)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356123)

Комментарий исходника

```
Execute work from the game thread instead of from task graph
```

<a id="sym-1388412"></a>

## UE::Tick::FActiveSyncPoint::ResetWorkForFrame

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 737 · prototype

```
void UE::Tick::FActiveSyncPoint::ResetWorkForFrame()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356117)

Комментарий исходника

```
Resets tick function at start of frame, this can automatically reserve/request work
```

<a id="sym-1388413"></a>

## UE::Tick::FActiveSyncPoint::HandleFirstTickGroup

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 740 · prototype

```
bool UE::Tick::FActiveSyncPoint::HandleFirstTickGroup()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356118)

Комментарий исходника

```
Called on the first tick group to set status properly. Returns true if this function should be dispatched immediately
```

<a id="sym-1388414"></a>

## UE::Tick::FActiveSyncPoint::IsReadyToProcessWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 743 · prototype

```
bool UE::Tick::FActiveSyncPoint::IsReadyToProcessWork() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356119)

Комментарий исходника

```
Returns true if this sync point is ready to trigger due to work
```

<a id="sym-1388415"></a>

## UE::Tick::FActiveSyncPoint::IsTooLateToAddWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 746 · prototype

```
bool UE::Tick::FActiveSyncPoint::IsTooLateToAddWork(bool bWorkReserved) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356120)

Комментарий исходника

```
Returns true if we're too late in execution to schedule work directly
```

<a id="sym-1388416"></a>

## UE::Tick::FActiveSyncPoint::GetWorkToExecute

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 749 · prototype

```
bool UE::Tick::FActiveSyncPoint::GetWorkToExecute(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356121)

Комментарий исходника

```
Handle copying of work into / out of ExecutingWork array, returns true if there is anything to do
```

<a id="sym-1388417"></a>

## UE::Tick::FActiveSyncPoint::CancelRequestedWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 752 · prototype

```
void UE::Tick::FActiveSyncPoint::CancelRequestedWork(int32 ActiveWorkIndex,FActiveSyncWork & CurrentWork)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356122)

Комментарий исходника

```
Cancels work that may already be in the execution queue
```

<a id="sym-1388418"></a>

## UE::Tick::FActiveSyncPoint::AllocateActiveWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 755 · prototype

```
uint32 UE::Tick::FActiveSyncPoint::AllocateActiveWork()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356135)

Комментарий исходника

```
Gets index of new work slot, could resize array so must be called locked and not during iteration
```

<a id="sym-1388419"></a>

## UE::Tick::FActiveSyncPoint::DispatchWorkTask

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 758 · prototype

```
void UE::Tick::FActiveSyncPoint::DispatchWorkTask(FGraphEventRef * TaskToExtend=nullptr)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356136)

Комментарий исходника

```
Dispatches the task to handle work, this should be called outside the work lock
```

<a id="sym-1388420"></a>

## UE::Tick::FTaskSyncManager::FTaskSyncManager

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 796 · prototype

```
UE::Tick::FTaskSyncManager::FTaskSyncManager()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356138)

<a id="sym-1388421"></a>

## UE::Tick::FTaskSyncManager::~FTaskSyncManager

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 797 · prototype

```
UE::Tick::FTaskSyncManager::~FTaskSyncManager()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356139)

<a id="sym-1388422"></a>

## UE::Tick::FTaskSyncManager::Get

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 803 · prototype

```
FTaskSyncManager * UE::Tick::FTaskSyncManager::Get()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356137)

Комментарий исходника

```
Return the global singleton if it exists
```

<a id="sym-1388423"></a>

## UE::Tick::FTaskSyncManager::FindDefaultBatch

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 806 · prototype

```
FBatchContextId UE::Tick::FTaskSyncManager::FindDefaultBatch(FWorldContextId WorldContext) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356160)

Комментарий исходника

```
Gets the default batch for a world context. This will return an invalid id if the world context is not set up for ticking
```

<a id="sym-1388424"></a>

## UE::Tick::FTaskSyncManager::FindSyncPoint

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 813 · prototype

```
FSyncPointId UE::Tick::FTaskSyncManager::FindSyncPoint(FBatchContextId Batch,FName RegisteredName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356162)

Комментарий исходника

```
Initializes a sync point id that can be passed between threads and used in the functions below.
This will return an invalid id if the name is not currently registered.
This function does not check that the sync point is enabled for the specific batch, that is handled in the other functions below.
```

<a id="sym-1388425"></a>

## UE::Tick::FTaskSyncManager::FindSyncPoint

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 816 · prototype

```
FSyncPointId UE::Tick::FTaskSyncManager::FindSyncPoint(FWorldContextId WorldContext,FName RegisteredName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356163)

Комментарий исходника

```
Same as above, but using the default batch for the world context
```

<a id="sym-1388426"></a>

## UE::Tick::FTaskSyncManager::GetTaskGraphEvent

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 825 · prototype

```
FTaskSyncResult UE::Tick::FTaskSyncManager::GetTaskGraphEvent(FSyncPointId SyncPoint,FGraphEventRef & OutEventRef)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356165)

Комментарий исходника

```
Attempts to return the current frame's task graph event for this sync point, to pass as a dependency to other tasks.
This will fail if the task has not yet been created this frame or it has finished executing.
```

<a id="sym-1388427"></a>

## UE::Tick::FTaskSyncManager::TriggerSyncPoint

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 828 · prototype

```
FTaskSyncResult UE::Tick::FTaskSyncManager::TriggerSyncPoint(FSyncPointId SyncPoint)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356166)

Комментарий исходника

```
Manually triggers a sync point, this can only be called once per frame
```

<a id="sym-1388428"></a>

## UE::Tick::FTaskSyncManager::TriggerSyncPointAfterEvent

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 831 · prototype

```
FTaskSyncResult UE::Tick::FTaskSyncManager::TriggerSyncPointAfterEvent(FSyncPointId SyncPoint,FGraphEventRef EventToWairFor)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356167)

Комментарий исходника

```
Tells the sync point to trigger at the completion of the passed in event/task, this is only possible if it hasn't already been triggered
```

<a id="sym-1388429"></a>

## UE::Tick::FTaskSyncManager::RegisterWorkHandle

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 837 · prototype

```
FTaskSyncResult UE::Tick::FTaskSyncManager::RegisterWorkHandle(FSyncPointId SyncPoint,FActiveSyncWorkHandle & OutWorkHandle)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356168)

Комментарий исходника

```
Tries to creates a new sync work handle that can be used to reserve or request work to happen as part of a sync point.
If it was successful, OutWorkHandle will be set to a handle you can pass between threads and later fulfill or abandon.
```

<a id="sym-1388430"></a>

## UE::Tick::FTaskSyncManager::RegisterTickGroupWorkHandle

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 843 · prototype

```
FTaskSyncResult UE::Tick::FTaskSyncManager::RegisterTickGroupWorkHandle(FWorldContextId WorldContext,ETickingGroup TickGroup,FActiveSyncWorkHandle & OutWorkHandle)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356169)

Комментарий исходника

```
Tries to creates a new sync work handle that can be used to reserve or request work to happen on the game thread during a tick group.
If it was successful, OutWorkHandle will be set to a handle you can use to request work for this frame or every frame (but not reserve).
```

<a id="sym-1388431"></a>

## UE::Tick::FTaskSyncManager::CreateManualTickTask

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 851 · prototype

```
FGraphEventRef UE::Tick::FTaskSyncManager::CreateManualTickTask(FWorldContextId WorldContext,FTickFunction * TickFunction,float DeltaTime=-1.0f,ELevelTick TickType=LEVELTICK_All)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356173)

Комментарий исходника

```
Creates (but does not dispatch) a simple task that will execute a tick function. 
The caller is responsible for dispatching the task and must keep the tick function valid until the task completes.
This is useful for cases where you want to spawn a tick halfway through a tick group
If default delta time is passed, it will try to use the currently ticking world's info
```

<a id="sym-1388432"></a>

## UE::Tick::FTaskSyncManager::ReloadRegisteredData

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 857 · prototype

```
void UE::Tick::FTaskSyncManager::ReloadRegisteredData()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356141)

Комментарий исходника

```
Refresh the registered data from settings
```

<a id="sym-1388433"></a>

## UE::Tick::FTaskSyncManager::GetSyncPointDescription

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 860 · prototype

```
bool UE::Tick::FTaskSyncManager::GetSyncPointDescription(FName RegisteredName,FSyncPointDescription & OutDescription) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356142)

Комментарий исходника

```
Searches for a registered sync point, if ones is foundw ith that name it will return true and fill in OutDescription
```

<a id="sym-1388434"></a>

## UE::Tick::FTaskSyncManager::RegisterNewSyncPoint

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 863 · prototype

```
bool UE::Tick::FTaskSyncManager::RegisterNewSyncPoint(const FSyncPointDescription & NewDescription)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356143)

Комментарий исходника

```
Registers a new sync point at runtime. RegisteredName and SourceName must be filled out
```

<a id="sym-1388435"></a>

## UE::Tick::FTaskSyncManager::UnregisterSyncPoint

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 866 · prototype

```
bool UE::Tick::FTaskSyncManager::UnregisterSyncPoint(FName RegisteredName,FName SourceName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356144)

Комментарий исходника

```
Unregisters a sync point, this will only delete if if both the registered and source names match
```

<a id="sym-1388436"></a>

## UE::Tick::FTaskSyncManager::CreateNewBatch

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 869 · prototype

```
FBatchContextId UE::Tick::FTaskSyncManager::CreateNewBatch(FWorldContextId WorldContext)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356161)

Комментарий исходника

```
Allocates a new batch for the specified world, this will duplicate the events
```

<a id="sym-1388437"></a>

## UE::Tick::FTaskSyncManager::GetCurrentWorldContext

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 872 · prototype

```
FWorldContextId UE::Tick::FTaskSyncManager::GetCurrentWorldContext() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356159)

Комментарий исходника

```
Gets the correct task world context for the current thread context. This will return an invalid context if called on worker threads
```

<a id="sym-1388438"></a>

## UE::Tick::FTaskSyncManager::GetTickFunctionForSyncPoint

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 875 · prototype

```
FTickFunction * UE::Tick::FTaskSyncManager::GetTickFunctionForSyncPoint(FSyncPointId SyncPoint)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356164)

Комментарий исходника

```
Returns the tick function representing the specified event, if this returns a valid pointer you can use it for setting dependencies but it should not be modified or stored
```

<a id="sym-1388439"></a>

## UE::Tick::FTaskSyncManager::StartFrame

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 878 · prototype

```
void UE::Tick::FTaskSyncManager::StartFrame(const UWorld * InWorld,float InDeltaSeconds,ELevelTick InTickType)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356145)

Комментарий исходника

```
Tells the manager that it is the start of a frame, which will register the appropriate events
```

<a id="sym-1388440"></a>

## UE::Tick::FTaskSyncManager::StartTickGroup

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 881 · prototype

```
void UE::Tick::FTaskSyncManager::StartTickGroup(const UWorld * InWorld,ETickingGroup TickGroup,TArray<FTickFunction * > & TicksToManualDispatch)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356150)

Комментарий исходника

```
Tells the manager that a tick group is starting for a specific world
```

<a id="sym-1388441"></a>

## UE::Tick::FTaskSyncManager::EndTickGroup

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 884 · prototype

```
void UE::Tick::FTaskSyncManager::EndTickGroup(const UWorld * InWorld,ETickingGroup TickGroup)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356151)

Комментарий исходника

```
Tells the manager that a tick group is complete for a specific world, which could trigger events
```

<a id="sym-1388442"></a>

## UE::Tick::FTaskSyncManager::EndFrame

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 887 · prototype

```
void UE::Tick::FTaskSyncManager::EndFrame(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356152)

Комментарий исходника

```
Tells the manager that it is the end of a frame and it will not start/end any more tick groups
```

<a id="sym-1388443"></a>

## UE::Tick::FTaskSyncManager::ReleaseWorldContext

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 890 · prototype

```
void UE::Tick::FTaskSyncManager::ReleaseWorldContext(FWorldContextId WorldContext)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356156)

Комментарий исходника

```
Tells the manager that it should destroy all tracking info for a world context. This only needs to be called when destroying a test or preview world
```

<a id="sym-1388444"></a>

## UE::Tick::FTaskSyncManager::FTemporaryWorkRequest::FTemporaryWorkRequest

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 895 · function

```
UE::Tick::FTaskSyncManager::FTemporaryWorkRequest::FTemporaryWorkRequest(FActiveSyncPoint * InRequestingSyncPoint,int32 InRequestingHandle)
```

AST · строки 895–898

```
896 Инициализирует — : RequestingSyncPoint(InRequestingSyncPoint) , RequestingHandle(InRequestingHandle)
898 Пустое тело функции.
```

<a id="sym-1388445"></a>

## UE::Tick::FTaskSyncManager::FBatchData::Reset

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 925 · function

```
void UE::Tick::FTaskSyncManager::FBatchData::Reset()
```

AST · строки 925–933

```
927 Вызывает SyncPointData.Reset()
928 Вызывает TickGroupWork.Reset()
929 Вызывает SyncPointsToDelete.Reset()
930 Вызывает TemporaryWorkRequests.Reset()
931 Записывает в BatchContext значение FBatchContextId()
932 Записывает в WorldContext значение FWorldContextId()
```

<a id="sym-1388446"></a>

## UE::Tick::FTaskSyncManager::IsTicking

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 959 · function

```
bool UE::Tick::FTaskSyncManager::IsTicking() const
```

Результат определяет оператор != для левого операнда CurrentTickWorld и правого операнда nullptr.

AST · строки 959–959

```
959 Возвращает CurrentTickWorld != nullptr
```

<a id="sym-1388447"></a>

## UE::Tick::FTaskSyncManager::FindActiveSyncPoint

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 962 · prototype

```
FTaskSyncResult UE::Tick::FTaskSyncManager::FindActiveSyncPoint(FSyncPointId SyncPoint,TSharedPtr<FActiveSyncPoint> & OutData)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356170)

Комментарий исходника

```
Internal accessor to get a tick function's raw data, does not lock
```

<a id="sym-1388448"></a>

## UE::Tick::FTaskSyncManager::HandleLateWorkRequest

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 965 · prototype

```
bool UE::Tick::FTaskSyncManager::HandleLateWorkRequest(FActiveSyncPoint * RequestedSyncPoint,int32 RequestingHandle,FTickFunction * TickFunction)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356171)

Комментарий исходника

```
Try to handle forwarded work from a SyncPoint, will add to TickGroupWork if it makes sense
```

<a id="sym-1388449"></a>

## UE::Tick::FTaskSyncManager::CancelTemporaryWorkRequest

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 968 · prototype

```
void UE::Tick::FTaskSyncManager::CancelTemporaryWorkRequest(FActiveSyncPoint * RequestedSyncPoint,int32 RequestingHandle)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356172)

Комментарий исходника

```
Cancels any scheduled temporary work requests matching the point and handle
```

<a id="sym-1388450"></a>

## UE::Tick::FTaskSyncManager::RegisterSyncPointInternal

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 970 · prototype

```
void UE::Tick::FTaskSyncManager::RegisterSyncPointInternal(const FSyncPointDescription & InDescription)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356140)

<a id="sym-1388451"></a>

## UE::Tick::FTaskSyncManager::OnWorldContextRemove

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 971 · prototype

```
void UE::Tick::FTaskSyncManager::OnWorldContextRemove(FWorldContext & InWorldContext)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356157)

<a id="sym-1388452"></a>

## UE::Tick::FTaskSyncManager::InitializeBatchForFrame

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 972 · prototype

```
void UE::Tick::FTaskSyncManager::InitializeBatchForFrame(FBatchData & BatchData,ULevel * PersistentLevel)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356146)

<a id="sym-1388453"></a>

## UE::Tick::FTaskSyncManager::InitializeForWorld

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 973 · prototype

```
void UE::Tick::FTaskSyncManager::InitializeForWorld(FWorldContextId WorldContext)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356153)

<a id="sym-1388454"></a>

## UE::Tick::FTaskSyncManager::OnPostWorldInitialization

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 974 · prototype

```
void UE::Tick::FTaskSyncManager::OnPostWorldInitialization(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356155)

<a id="sym-1388455"></a>

## UE::Tick::FTaskSyncManager::InitializeBatchForNewWorld

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 975 · prototype

```
void UE::Tick::FTaskSyncManager::InitializeBatchForNewWorld(FBatchData & BatchData)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356154)

<a id="sym-1388456"></a>

## UE::Tick::FTaskSyncManager::EndPIE

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 977 · prototype

```
void UE::Tick::FTaskSyncManager::EndPIE(bool bStartSimulate)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356158)

<a id="sym-1388457"></a>

## UE::Tick::FTaskSyncManager::GetOrCreateSyncPoint

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 980 · prototype

```
FActiveSyncPoint * UE::Tick::FTaskSyncManager::GetOrCreateSyncPoint(FBatchData & BatchData,FRegisteredSyncPointData & SyncData)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356147)

<a id="sym-1388458"></a>

## UE::Tick::FTaskSyncManager::DestroySyncPointIfValid

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 981 · prototype

```
bool UE::Tick::FTaskSyncManager::DestroySyncPointIfValid(FBatchData & BatchData,FSyncPointId::FInternalId SyncId)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356148)

<a id="sym-1388459"></a>

## UE::Tick::FTaskSyncManager::GetOrCreateTickGroupWork

Source/Runtime/Engine/Public/TaskSyncManager.h, строка 982 · prototype

```
FActiveSyncPoint * UE::Tick::FTaskSyncManager::GetOrCreateTickGroupWork(FBatchData & BatchData,ETickingGroup TickGroup)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356149)

<a id="sym-1388460"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEditorAutomationTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1388461"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEngineAutomationTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1388462"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnEditorAutomationMapLoad,const FString &,bool,FString *)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorAutomationMapLoad,const FString &,bool,FString *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1388463"></a>

## FTestWorldWrapper::~FTestWorldWrapper

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 33 · prototype

```
FTestWorldWrapper::~FTestWorldWrapper()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356481)

Комментарий исходника

```
This will properly shut down and destroy the test world as needed
```

<a id="sym-1388464"></a>

## FTestWorldWrapper::GetTestWorld

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 36 · function

```
UWorld * FTestWorldWrapper::GetTestWorld() const
```

AST · строки 36–36

```
36 Возвращает TestWorld
```

<a id="sym-1388465"></a>

## FTestWorldWrapper::CreateTestWorld

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 39 · prototype

```
bool FTestWorldWrapper::CreateTestWorld(EWorldType::Type WorldType)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356482)

Комментарий исходника

```
Creates a world of the appropriate world type, returns false on failure
```

<a id="sym-1388466"></a>

## FTestWorldWrapper::DestroyTestWorld

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 42 · prototype

```
bool FTestWorldWrapper::DestroyTestWorld(bool bForceGarbageCollect)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356483)

Комментарий исходника

```
Destroys the test world and handles any required cleanup
```

<a id="sym-1388467"></a>

## FTestWorldWrapper::BeginPlayInTestWorld

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 45 · prototype

```
bool FTestWorldWrapper::BeginPlayInTestWorld()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356484)

Комментарий исходника

```
Starts play in the test world to simulate gameplay
```

<a id="sym-1388468"></a>

## FTestWorldWrapper::TickTestWorld

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 48 · prototype

```
bool FTestWorldWrapper::TickTestWorld(float DeltaTime=0.01f)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356486)

Комментарий исходника

```
Ticks the test world for one frame, defaults to 100 fps
```

<a id="sym-1388469"></a>

## FTestWorldWrapper::EndPlayInTestWorld

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 51 · prototype

```
bool FTestWorldWrapper::EndPlayInTestWorld()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356485)

Комментарий исходника

```
Stops play properly
```

<a id="sym-1388470"></a>

## FTestWorldWrapper::ReportFailure

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 54 · prototype

```
void FTestWorldWrapper::ReportFailure(const TCHAR * ErrorMessage)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356487)

Комментарий исходника

```
Registers an error message and marks test as failed, called by the functions above
```

<a id="sym-1388471"></a>

## FTestWorldWrapper::ClearFailureState

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 57 · prototype

```
void FTestWorldWrapper::ClearFailureState()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356488)

Комментарий исходника

```
Clears any failures and initial state
```

<a id="sym-1388472"></a>

## FTestWorldWrapper::HasFailed

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 60 · prototype

```
bool FTestWorldWrapper::HasFailed() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356489)

Комментарий исходника

```
Returns true if there are any errors that should stop further execution
```

<a id="sym-1388473"></a>

## FTestWorldWrapper::AppendErrorMessages

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 63 · prototype

```
void FTestWorldWrapper::AppendErrorMessages(TArray<FString> & OutErrorMessages) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356490)

Комментарий исходника

```
Gets the actual error messages for reporting to the automation framework
```

<a id="sym-1388474"></a>

## FTestWorldWrapper::ForwardErrorMessages

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 66 · prototype

```
void FTestWorldWrapper::ForwardErrorMessages(FAutomationTestBase * AutomationTest) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356491)

Комментарий исходника

```
Reports error messages to a passed in automation test
```

<a id="sym-1388475"></a>

## FTestConsoleVariable::FTestConsoleVariable

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 82 · prototype

```
FTestConsoleVariable::FTestConsoleVariable(const FString & InConsoleVariableName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356492)

<a id="sym-1388476"></a>

## FTestConsoleVariable::FTestConsoleVariable

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 83 · prototype

```
FTestConsoleVariable::FTestConsoleVariable(FTestConsoleVariable && Other)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356493)

<a id="sym-1388477"></a>

## FTestConsoleVariable::~FTestConsoleVariable

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 85 · prototype

```
FTestConsoleVariable::~FTestConsoleVariable()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356494)

<a id="sym-1388478"></a>

## FTestConsoleVariable::Set

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 91 · prototype

```
void FTestConsoleVariable::Set(const FString & Value)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356495)

Комментарий исходника

```
Sets a Console Variable to the specified value. Will keep a reference to the original value regardless of how many times the value has been set.
@param Value		Value to set on the Console Variable
```

<a id="sym-1388479"></a>

## FTestConsoleVariable::Get

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 94 · prototype

```
FString FTestConsoleVariable::Get()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356496)

Комментарий исходника

```
Returns the current value of the Console Variable
```

<a id="sym-1388480"></a>

## FTestConsoleVariable::Restore

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 97 · prototype

```
void FTestConsoleVariable::Restore()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356497)

Комментарий исходника

```
Returns the Console Variable to the original value
```

<a id="sym-1388481"></a>

## FScopedTestEnvironment::~FScopedTestEnvironment

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 112 · prototype

```
FScopedTestEnvironment::~FScopedTestEnvironment()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356498)

Комментарий исходника

```
Restores all set Console Variables back to the original value
```

<a id="sym-1388482"></a>

## FScopedTestEnvironment::Get

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 118 · prototype

```
TSharedPtr<FScopedTestEnvironment> FScopedTestEnvironment::Get()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356499)

Комментарий исходника

```
Returns a shared pointer to current instance of the scoped test environment. Will create an instance if current instance is invalid.
@return the shared pointer to the instance
```

<a id="sym-1388483"></a>

## FScopedTestEnvironment::SetConsoleVariableValue

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 125 · prototype

```
void FScopedTestEnvironment::SetConsoleVariableValue(const FString & ConsoleVariableName,const FString & Value)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356500)

Комментарий исходника

```
Sets a Console Variable to the specified value. Will keep a reference to the original value regardless of how many times the value has been set.
@param VariableName	Name of the Console Variable to set
@param Value			Value to be applied
```

<a id="sym-1388484"></a>

## FScopedTestEnvironment::TryGetConsoleVariableValue

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 133 · prototype

```
bool FScopedTestEnvironment::TryGetConsoleVariableValue(const FString & ConsoleVariableName,FString * OutValue)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356501)

Комментарий исходника

```
Gets the current overridden value for the specified Console Variable
@param VariableName	Name of the Console Variable to fetch the current value from
@param OutValue		Current value of the Console Variable if it was overridden.
@return true if the Console Variable was overridden.
```

<a id="sym-1388485"></a>

## FScopedTestEnvironment::Restore

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 136 · prototype

```
void FScopedTestEnvironment::Restore()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356502)

Комментарий исходника

```
Restores all set Console Variables back to the original value
```

<a id="sym-1388486"></a>

## FScopedTestEnvironment::FScopedTestEnvironment

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 139 · prototype

```
FScopedTestEnvironment::FScopedTestEnvironment()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388487"></a>

## FScopedTestEnvironment::FScopedTestEnvironment

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 141 · prototype

```
FScopedTestEnvironment::FScopedTestEnvironment(FScopedTestEnvironment &&)
```

Явное объявление · строки 141–141

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388488"></a>

## FScopedTestEnvironment::FScopedTestEnvironment

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 142 · prototype

```
FScopedTestEnvironment::FScopedTestEnvironment(const FScopedTestEnvironment &)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388489"></a>

## FScopedTestEnvironment::operator =

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 143 · prototype

```
FScopedTestEnvironment & FScopedTestEnvironment::operator =(FScopedTestEnvironment &&)
```

Явное объявление · строки 143–143

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388490"></a>

## FScopedTestEnvironment::operator =

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 144 · prototype

```
FScopedTestEnvironment & FScopedTestEnvironment::operator =(const FScopedTestEnvironment &)
```

Явное объявление · строки 144–144

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388491"></a>

## AutomationCommon::GetRenderDetailsString

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 157 · prototype

```
FString AutomationCommon::GetRenderDetailsString()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356503)

Комментарий исходника

```
Get a string contains the render mode we are currently in
```

<a id="sym-1388492"></a>

## AutomationCommon::GetScreenshotPath

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 164 · prototype

```
FString AutomationCommon::GetScreenshotPath(const FString & TestName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356504)

Комментарий исходника

```
Gets a name to be used for this screenshot.  This will return something like 
TestName/PlatformName/DeviceName.png. It's important to understand that a screenshot
generated on a device will likely have a different absolute path than the editor so this
name should be used with
```

<a id="sym-1388493"></a>

## AutomationCommon::GetLocalPathForScreenshot

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 171 · prototype

```
FString AutomationCommon::GetLocalPathForScreenshot(const FString & InScreenshotName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356505)

Комментарий исходника

```
This function takes the result of GetScreenshotName and will return the complete path to where a
screenshot can/should be found on the local device. This cannot reliably be used when communicating between
the editor and a test worker!
```

<a id="sym-1388494"></a>

## AutomationCommon::BuildScreenshotData

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 173 · prototype

```
FAutomationScreenshotData AutomationCommon::BuildScreenshotData(const FString & MapOrContext,const FString & TestName,const FString & ScreenShotName,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356506)

<a id="sym-1388495"></a>

## AutomationCommon::OnEditorAutomationMapLoadDelegate

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 176 · function

```
FOnEditorAutomationMapLoad & AutomationCommon::OnEditorAutomationMapLoadDelegate()
```

Границы Ctags · строки 176–179

```
178 Возвращает OnEditorAutomationMapLoad
```

<a id="sym-1388496"></a>

## AutomationCommon::CaptureFrameTrace

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 181 · prototype

```
TArray<uint8> AutomationCommon::CaptureFrameTrace(const FString & MapOrContext,const FString & TestName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356507)

<a id="sym-1388497"></a>

## AutomationCommon::FindWidgetByTag

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 188 · prototype

```
SWidget * AutomationCommon::FindWidgetByTag(const FName Tag)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356508)

Комментарий исходника

```
Given the FName of a FTagMetaData will find all the corresponding widgets.
@param Tag the meta data tag searched for
@return the found widget or nullptr
```

<a id="sym-1388498"></a>

## AutomationCommon::GetAnyGameWorld

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 190 · prototype

```
UWorld * AutomationCommon::GetAnyGameWorld()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356515)

<a id="sym-1388499"></a>

## AutomationCommon::GetAnyGameViewportClient

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 193 · prototype

```
UGameViewportClient * AutomationCommon::GetAnyGameViewportClient()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356516)

<a id="sym-1388500"></a>

## AutomationCommon::GetWorldContext

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 196 · prototype

```
FString AutomationCommon::GetWorldContext(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356517)

Комментарий исходника

```
Get the adjusted World name to use for screenshot paths
```

<a id="sym-1388501"></a>

## AutomationOpenMap

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 213 · prototype

```
bool AutomationOpenMap(const FString & MapName,bool bForceReload=false)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356518)

Комментарий исходника

```
If Editor, Opens map and PIES.  If Game, transitions to map and waits for load
```

<a id="sym-1388502"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 218 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitLatentCommand,float,Duration)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Wait for the given amount of time
```

<a id="sym-1388503"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 223 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FEditorAutomationLogCommand,FString,LogText)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Write a string to editor automation tests log
```

<a id="sym-1388504"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 229 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FTakeActiveEditorScreenshotCommand,FString,ScreenshotName)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Take a screenshot of the active window
```

<a id="sym-1388505"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 234 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FTakeEditorScreenshotCommand,WindowScreenshotParameters,ScreenshotParameters)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Take a screenshot of the active window
```

<a id="sym-1388506"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 239 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FLoadGameMapCommand,FString,MapName)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Latent command to load a map in game
```

<a id="sym-1388507"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 244 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND(FExitGameCommand)
```

[Одноимённые определения макроса](macros.md#macro-400)

Комментарий исходника

```
Latent command to exit the current game
```

<a id="sym-1388508"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 249 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND(FRequestExitCommand)
```

[Одноимённые определения макроса](macros.md#macro-400)

Комментарий исходника

```
Latent command that requests exit
```

<a id="sym-1388509"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 254 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND(FWaitForMapToLoadCommand)
```

[Одноимённые определения макроса](macros.md#macro-400)

Комментарий исходника

```
Latent command to wait for map to complete loading
```

<a id="sym-1388510"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 259 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitForSpecifiedMapToLoadCommand,FString,MapName)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Latent command to wait for map to complete loading
```

<a id="sym-1388511"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 265 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FExecStringLatentCommand,FString,ExecCommand)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Execute command string
```

<a id="sym-1388512"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 271 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FEngineWaitLatentCommand,float,Duration)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Wait for the given amount of time
```

<a id="sym-1388513"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 276 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FStreamAllResourcesLatentCommand,float,Duration)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Wait until data is streamed in
```

<a id="sym-1388514"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 282 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FExecWorldStringLatentCommand,FString,ExecCommand)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Latent command to run an exec command that also requires a UWorld.
```

<a id="sym-1388515"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 288 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND(FWaitForShadersToFinishCompilingInGame)
```

[Одноимённые определения макроса](macros.md#macro-400)

Комментарий исходника

```
Waits for shaders to finish compiling before moving on to the next thing.
```

<a id="sym-1388516"></a>

## FWaitForInteractiveFrameRate::FWaitForInteractiveFrameRate

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 301 · prototype

```
FWaitForInteractiveFrameRate::FWaitForInteractiveFrameRate(float InDesiredFrameRate=0,float InDuration=0,float InMaxWaitTime=0)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356532)

<a id="sym-1388517"></a>

## FWaitForInteractiveFrameRate::Update

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 303 · prototype

```
bool FWaitForInteractiveFrameRate::Update()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356535)

<a id="sym-1388518"></a>

## FWaitForInteractiveFrameRate::AddTickRateSample

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 319 · prototype

```
void FWaitForInteractiveFrameRate::AddTickRateSample(const double Value)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356533)

Комментарий исходника

```
Add a sample to the rolling buffer where we hold tick rate
```

<a id="sym-1388519"></a>

## FWaitForInteractiveFrameRate::CurrentAverageTickRate

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 322 · prototype

```
double FWaitForInteractiveFrameRate::CurrentAverageTickRate() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356534)

Комментарий исходника

```
return the average tick rate
```

<a id="sym-1388520"></a>

## FWaitForNextEngineFrameCommand::Update

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 356 · prototype

```
bool FWaitForNextEngineFrameCommand::Update()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356536)

<a id="sym-1388521"></a>

## FWaitForEngineFramesCommand::FWaitForEngineFramesCommand

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 370 · prototype

```
FWaitForEngineFramesCommand::FWaitForEngineFramesCommand(int32 InFramesToWait=1)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356537)

<a id="sym-1388522"></a>

## FWaitForEngineFramesCommand::Update

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 372 · prototype

```
bool FWaitForEngineFramesCommand::Update()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356538)

<a id="sym-1388523"></a>

## RequestImageComparison

Source/Runtime/Engine/Public/Tests/AutomationCommon.h, строка 385 · prototype

```
void RequestImageComparison(const FString & InImageName,int32 InWidth,int32 InHeight,const TArray<FColor> & InImageData,EAutomationComparisonToleranceLevel InTolerance=EAutomationComparisonToleranceLevel::Low,const FString & InContext=TEXT (""),const FString & InNotes=TEXT (""))
```

[Разбор связанной реализации](symbols-1357.md#sym-1356544)

Комментарий исходника

```
Request an Image Comparison and queue the result to the test report
@param InImageName	Name used to identify the comparison
@param InContext		Optional context used to identify the comparison, by default the full name of the test is used
```

<a id="sym-1388524"></a>

## UE::Net::FScopedNetEmulationOverride::FScopedNetEmulationOverride

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 31 · prototype

```
UE::Net::FScopedNetEmulationOverride::FScopedNetEmulationOverride(UNetDriver * InNetDriver,const FPacketSimulationSettings & InSettings)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356807)

<a id="sym-1388525"></a>

## UE::Net::FScopedNetEmulationOverride::~FScopedNetEmulationOverride

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 32 · prototype

```
UE::Net::FScopedNetEmulationOverride::~FScopedNetEmulationOverride()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356808)

<a id="sym-1388526"></a>

## UE::Net::NumActors

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 43 · function

```
int32 UE::Net::NumActors(UWorld * World)
```

AST · строки 43–48

```
45 Объявляет — TArray<AActor*> Actors;
46 Вызывает UGameplayStatics::GetAllActorsOfClass(Cast<UObject>(World), T::StaticClass(), Actors)
47 Возвращает Actors.Num()
```

<a id="sym-1388527"></a>

## UE::Net::NumObjects

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 51 · function

```
int32 UE::Net::NumObjects(UWorld * World)
```

AST · строки 51–63

```
53 Объявляет — int32 Count = 0;
54 Цикл — for (TObjectIterator<T> It; It; ++It)
56   Если (IsValid(*It) && It->GetWorld() == World)
58     Операция — Count++
62 Возвращает Count
```

<a id="sym-1388528"></a>

## UE::Net::FScopedCVarOverrideInt::FScopedCVarOverrideInt

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 71 · prototype

```
UE::Net::FScopedCVarOverrideInt::FScopedCVarOverrideInt(const TCHAR * VariableName,int32 Value)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356852)

<a id="sym-1388529"></a>

## UE::Net::FScopedCVarOverrideInt::~FScopedCVarOverrideInt

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 72 · prototype

```
UE::Net::FScopedCVarOverrideInt::~FScopedCVarOverrideInt()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356853)

<a id="sym-1388530"></a>

## UE::Net::FScopedCVarOverrideInt::FScopedCVarOverrideInt

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 74 · prototype

```
UE::Net::FScopedCVarOverrideInt::FScopedCVarOverrideInt(FScopedCVarOverrideInt &&)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388531"></a>

## UE::Net::FScopedCVarOverrideInt::FScopedCVarOverrideInt

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 75 · prototype

```
UE::Net::FScopedCVarOverrideInt::FScopedCVarOverrideInt(const FScopedCVarOverrideInt &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388532"></a>

## UE::Net::FScopedCVarOverrideInt::operator =

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 76 · prototype

```
FScopedCVarOverrideInt & UE::Net::FScopedCVarOverrideInt::operator =(FScopedCVarOverrideInt &&)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388533"></a>

## UE::Net::FScopedCVarOverrideInt::operator =

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 77 · prototype

```
FScopedCVarOverrideInt & UE::Net::FScopedCVarOverrideInt::operator =(const FScopedCVarOverrideInt &)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388534"></a>

## UE::Net::FScopedCVarOverrideFloat::FScopedCVarOverrideFloat

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 87 · prototype

```
UE::Net::FScopedCVarOverrideFloat::FScopedCVarOverrideFloat(const TCHAR * VariableName,float Value)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356854)

<a id="sym-1388535"></a>

## UE::Net::FScopedCVarOverrideFloat::~FScopedCVarOverrideFloat

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 88 · prototype

```
UE::Net::FScopedCVarOverrideFloat::~FScopedCVarOverrideFloat()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356855)

<a id="sym-1388536"></a>

## UE::Net::FScopedCVarOverrideFloat::FScopedCVarOverrideFloat

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 90 · prototype

```
UE::Net::FScopedCVarOverrideFloat::FScopedCVarOverrideFloat(FScopedCVarOverrideFloat &&)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388537"></a>

## UE::Net::FScopedCVarOverrideFloat::FScopedCVarOverrideFloat

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 91 · prototype

```
UE::Net::FScopedCVarOverrideFloat::FScopedCVarOverrideFloat(const FScopedCVarOverrideFloat &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388538"></a>

## UE::Net::FScopedCVarOverrideFloat::operator =

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 92 · prototype

```
FScopedCVarOverrideFloat & UE::Net::FScopedCVarOverrideFloat::operator =(FScopedCVarOverrideFloat &&)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388539"></a>

## UE::Net::FScopedCVarOverrideFloat::operator =

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 93 · prototype

```
FScopedCVarOverrideFloat & UE::Net::FScopedCVarOverrideFloat::operator =(const FScopedCVarOverrideFloat &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388540"></a>

## UE::Net::FScopedTestSettings::FScopedTestSettings

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 107 · prototype

```
UE::Net::FScopedTestSettings::FScopedTestSettings()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356856)

<a id="sym-1388541"></a>

## UE::Net::FScopedTestSettings::~FScopedTestSettings

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 108 · prototype

```
UE::Net::FScopedTestSettings::~FScopedTestSettings()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356858)

<a id="sym-1388542"></a>

## UE::Net::FScopedTestSettings::FScopedTestSettings

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 110 · prototype

```
UE::Net::FScopedTestSettings::FScopedTestSettings(FScopedTestSettings &&)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388543"></a>

## UE::Net::FScopedTestSettings::FScopedTestSettings

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 111 · prototype

```
UE::Net::FScopedTestSettings::FScopedTestSettings(const FScopedTestSettings &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388544"></a>

## UE::Net::FScopedTestSettings::operator =

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 112 · prototype

```
FScopedTestSettings & UE::Net::FScopedTestSettings::operator =(FScopedTestSettings &&)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388545"></a>

## UE::Net::FScopedTestSettings::operator =

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 113 · prototype

```
FScopedTestSettings & UE::Net::FScopedTestSettings::operator =(const FScopedTestSettings &)
```

Явное объявление · строки 113–113

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388546"></a>

## UE::Net::FScopedNetTestPIERestoration::FScopedNetTestPIERestoration

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 135 · prototype

```
UE::Net::FScopedNetTestPIERestoration::FScopedNetTestPIERestoration()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356859)

<a id="sym-1388547"></a>

## UE::Net::FScopedNetTestPIERestoration::~FScopedNetTestPIERestoration

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 136 · prototype

```
UE::Net::FScopedNetTestPIERestoration::~FScopedNetTestPIERestoration()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356860)

<a id="sym-1388548"></a>

## UE::Net::FScopedNetTestPIERestoration::FScopedNetTestPIERestoration

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 138 · prototype

```
UE::Net::FScopedNetTestPIERestoration::FScopedNetTestPIERestoration(FScopedNetTestPIERestoration &&)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388549"></a>

## UE::Net::FScopedNetTestPIERestoration::FScopedNetTestPIERestoration

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 139 · prototype

```
UE::Net::FScopedNetTestPIERestoration::FScopedNetTestPIERestoration(const FScopedNetTestPIERestoration &)
```

Явное объявление · строки 139–139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388550"></a>

## UE::Net::FScopedNetTestPIERestoration::operator =

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 140 · prototype

```
FScopedNetTestPIERestoration & UE::Net::FScopedNetTestPIERestoration::operator =(FScopedNetTestPIERestoration &&)
```

Явное объявление · строки 140–140

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388551"></a>

## UE::Net::FScopedNetTestPIERestoration::operator =

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 141 · prototype

```
FScopedNetTestPIERestoration & UE::Net::FScopedNetTestPIERestoration::operator =(const FScopedNetTestPIERestoration &)
```

Явное объявление · строки 141–141

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388552"></a>

## UE::Net::FNetTestEnsureScope::FNetTestEnsureScope

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 160 · function

```
UE::Net::FNetTestEnsureScope::FNetTestEnsureScope()
```

AST · строки 160–165

```
161 Инициализирует — : FEnsureScope() , bIgnoreDebugger(GIgnoreDebugger)
164 Записывает в GIgnoreDebugger значение true
```

<a id="sym-1388553"></a>

## UE::Net::FNetTestEnsureScope::~FNetTestEnsureScope

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 167 · function

```
UE::Net::FNetTestEnsureScope::~FNetTestEnsureScope()
```

Выполняет присваивание GIgnoreDebugger из bIgnoreDebugger. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в GIgnoreDebugger значение bIgnoreDebugger
```

<a id="sym-1388554"></a>

## UE::Net::FTestWorldInstance::CreateServer

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 191 · prototype

```
FTestWorldInstance UE::Net::FTestWorldInstance::CreateServer(const TCHAR * InURL,const EReplicationSystem ReplicationSystem=EReplicationSystem::Default)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356811)

<a id="sym-1388555"></a>

## UE::Net::FTestWorldInstance::CreateClient

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 192 · prototype

```
FTestWorldInstance UE::Net::FTestWorldInstance::CreateClient(int32 ServerPort,int32 NumLocalPlayers=1)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356812)

<a id="sym-1388556"></a>

## UE::Net::FTestWorldInstance::CreateProxy

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 193 · prototype

```
FTestWorldInstance UE::Net::FTestWorldInstance::CreateProxy()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356813)

<a id="sym-1388557"></a>

## UE::Net::FTestWorldInstance::~FTestWorldInstance

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 195 · prototype

```
UE::Net::FTestWorldInstance::~FTestWorldInstance()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356816)

<a id="sym-1388558"></a>

## UE::Net::FTestWorldInstance::FTestWorldInstance

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 197 · prototype

```
UE::Net::FTestWorldInstance::FTestWorldInstance(const FTestWorldInstance &)
```

Явное объявление · строки 197–197

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388559"></a>

## UE::Net::FTestWorldInstance::operator =

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 198 · prototype

```
FTestWorldInstance & UE::Net::FTestWorldInstance::operator =(const FTestWorldInstance &)
```

Явное объявление · строки 198–198

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388560"></a>

## UE::Net::FTestWorldInstance::FTestWorldInstance

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 200 · function

```
UE::Net::FTestWorldInstance::FTestWorldInstance(bool bDelayedInit)
```

AST · строки 200–203

```
201 Пустое тело функции.
```

<a id="sym-1388561"></a>

## UE::Net::FTestWorldInstance::FTestWorldInstance

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 205 · function

```
UE::Net::FTestWorldInstance::FTestWorldInstance(FTestWorldInstance && Other)
```

AST · строки 205–211

```
206 Инициализирует — : GameInstance(Other.GameInstance) , bIsLoaded(Other.bIsLoaded)
209 Записывает в Other.GameInstance значение nullptr
210 Записывает в Other.bIsLoaded значение false
```

<a id="sym-1388562"></a>

## UE::Net::FTestWorldInstance::operator =

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 213 · prototype

```
FTestWorldInstance & UE::Net::FTestWorldInstance::operator =(FTestWorldInstance && Other)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356815)

<a id="sym-1388563"></a>

## UE::Net::FTestWorldInstance::GetWorldContext

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 215 · prototype

```
FWorldContext * UE::Net::FTestWorldInstance::GetWorldContext() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356821)

<a id="sym-1388564"></a>

## UE::Net::FTestWorldInstance::GetTestContext

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 217 · prototype

```
FContext UE::Net::FTestWorldInstance::GetTestContext() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356819)

<a id="sym-1388565"></a>

## UE::Net::FTestWorldInstance::GetWorld

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 219 · prototype

```
UWorld * UE::Net::FTestWorldInstance::GetWorld() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356820)

<a id="sym-1388566"></a>

## UE::Net::FTestWorldInstance::GetNetDriver

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 220 · prototype

```
UNetDriver * UE::Net::FTestWorldInstance::GetNetDriver() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356822)

<a id="sym-1388567"></a>

## UE::Net::FTestWorldInstance::GetPort

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 222 · prototype

```
int32 UE::Net::FTestWorldInstance::GetPort() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356824)

<a id="sym-1388568"></a>

## UE::Net::FTestWorldInstance::Tick

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 224 · prototype

```
void UE::Net::FTestWorldInstance::Tick(float DeltaSeconds=0.0166f)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356823)

<a id="sym-1388569"></a>

## UE::Net::FTestWorldInstance::LoadStreamingLevel

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 226 · prototype

```
void UE::Net::FTestWorldInstance::LoadStreamingLevel(FName LevelName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356825)

<a id="sym-1388570"></a>

## UE::Net::FTestWorldInstance::UnloadStreamingLevel

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 227 · prototype

```
void UE::Net::FTestWorldInstance::UnloadStreamingLevel(FName LevelName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356826)

<a id="sym-1388571"></a>

## UE::Net::FTestWorldInstance::IsLoaded

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 230 · function

```
bool UE::Net::FTestWorldInstance::IsLoaded() const
```

AST · строки 230–233

```
232 Возвращает bIsLoaded
```

<a id="sym-1388572"></a>

## UE::Net::FTestWorldInstance::FContext::IsValid

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 244 · function

```
bool UE::Net::FTestWorldInstance::FContext::IsValid() const
```

AST · строки 244–247

```
246 Возвращает World && NetDriver && IrisRepSystem && IrisRepBridge
```

<a id="sym-1388573"></a>

## UE::Net::FTestWorldInstance::FTestWorldInstance

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 256 · prototype

```
UE::Net::FTestWorldInstance::FTestWorldInstance(const FGameInstancePIEParameters & InstanceParams)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356814)

<a id="sym-1388574"></a>

## UE::Net::FTestWorldInstance::Shutdown

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 258 · prototype

```
void UE::Net::FTestWorldInstance::Shutdown()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356817)

<a id="sym-1388575"></a>

## UE::Net::FTestWorldInstance::FindUnusedPIEInstance

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 260 · prototype

```
int32 UE::Net::FTestWorldInstance::FindUnusedPIEInstance()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356818)

<a id="sym-1388576"></a>

## UE::Net::FTestWorlds::FTestWorlds

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 272 · prototype

```
UE::Net::FTestWorlds::FTestWorlds(const EReplicationSystem ReplicationSystem=EReplicationSystem::Default)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356827)

Комментарий исходника

```
Creates a server world using the default map (Entry) and default GameMode class (GameMode)
```

<a id="sym-1388577"></a>

## UE::Net::FTestWorlds::FTestWorlds

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 279 · prototype

```
UE::Net::FTestWorlds::FTestWorlds(const FString & MapName,const FString & GameModeName,const EReplicationSystem ReplicationSystem=EReplicationSystem::Default)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356828)

Комментарий исходника

```
Creates a server world using a specific map name and GameMode class
@param MapName Full path name of the map. ex: /Engine/Maps/Entry
@param GameModeName Full path name of the game mode. ex: /Script/EngineTest.MyGameMode
```

<a id="sym-1388578"></a>

## UE::Net::FTestWorlds::FTestWorlds

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 282 · prototype

```
UE::Net::FTestWorlds::FTestWorlds(const TCHAR * ServerURL,const EReplicationSystem ReplicationSystem=EReplicationSystem::Default)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356829)

Комментарий исходника

```
Creates a server world using the given URL.
```

<a id="sym-1388579"></a>

## UE::Net::FTestWorlds::~FTestWorlds

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 284 · prototype

```
UE::Net::FTestWorlds::~FTestWorlds()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356830)

<a id="sym-1388580"></a>

## UE::Net::FTestWorlds::SetDescription

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 286 · prototype

```
void UE::Net::FTestWorlds::SetDescription(const FString & Description)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356839)

<a id="sym-1388581"></a>

## UE::Net::FTestWorlds::GetDescription

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 287 · function

```
FString UE::Net::FTestWorlds::GetDescription() const
```

AST · строки 287–287

```
287 Возвращает Description
```

<a id="sym-1388582"></a>

## UE::Net::FTestWorlds::SetTickInSeconds

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 289 · prototype

```
void UE::Net::FTestWorlds::SetTickInSeconds(float TickInSeconds)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356831)

<a id="sym-1388583"></a>

## UE::Net::FTestWorlds::GetTickDeltaSeconds

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 290 · function

```
float UE::Net::FTestWorlds::GetTickDeltaSeconds() const
```

AST · строки 290–290

```
290 Возвращает TickDeltaSeconds
```

<a id="sym-1388584"></a>

## UE::Net::FTestWorlds::CreateAndConnectClient

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 293 · prototype

```
bool UE::Net::FTestWorlds::CreateAndConnectClient()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356832)

Комментарий исходника

```
Create a client and fully connect it to the server. Returns true if the connection succeeded
```

<a id="sym-1388585"></a>

## UE::Net::FTestWorlds::ConnectNewClient

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 296 · prototype

```
int32 UE::Net::FTestWorlds::ConnectNewClient()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356833)

Комментарий исходника

```
Create a new client and connect it to the server. Returns the ClientID of the new client or INDEX_NONE if it failed to connect.
```

<a id="sym-1388586"></a>

## UE::Net::FTestWorlds::FindClientIdFromWorld

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 299 · prototype

```
int32 UE::Net::FTestWorlds::FindClientIdFromWorld(const UWorld * ClientWorld) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356834)

Комментарий исходника

```
Returns the ClientId associated with the passed world or INDEX_NONE if it's not a known client world.
```

<a id="sym-1388587"></a>

## UE::Net::FTestWorlds::GetClientContext

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 302 · prototype

```
FTestWorldInstance::FContext UE::Net::FTestWorlds::GetClientContext(int32 ClientId) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356836)

Комментарий исходника

```
Returns the world context data for an existing client.
```

<a id="sym-1388588"></a>

## UE::Net::FTestWorlds::TickAll

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 305 · prototype

```
void UE::Net::FTestWorlds::TickAll(int32 NumTicks=1)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356840)

Комментарий исходника

```
Ticks all server & client worlds NumTick times synchronously.
```

<a id="sym-1388589"></a>

## UE::Net::FTestWorlds::TickServer

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 306 · prototype

```
void UE::Net::FTestWorlds::TickServer()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356841)

<a id="sym-1388590"></a>

## UE::Net::FTestWorlds::TickClients

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 307 · prototype

```
void UE::Net::FTestWorlds::TickClients()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356842)

<a id="sym-1388591"></a>

## UE::Net::FTestWorlds::TickServerAndDrop

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 310 · prototype

```
void UE::Net::FTestWorlds::TickServerAndDrop()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356843)

Комментарий исходника

```
Tick the world and drop all outgoing packets
```

<a id="sym-1388592"></a>

## UE::Net::FTestWorlds::TickClientsAndDrop

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 311 · prototype

```
void UE::Net::FTestWorlds::TickClientsAndDrop()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356844)

<a id="sym-1388593"></a>

## UE::Net::FTestWorlds::TickServerAndDelay

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 314 · prototype

```
void UE::Net::FTestWorlds::TickServerAndDelay(uint32 NumFramesToDelay=1)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356845)

Комментарий исходника

```
Tick the world but delay the packets that would be sent
```

<a id="sym-1388594"></a>

## UE::Net::FTestWorlds::TickClientsAndDelay

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 315 · prototype

```
void UE::Net::FTestWorlds::TickClientsAndDelay(uint32 NumFramesToDelay=1)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356846)

<a id="sym-1388595"></a>

## UE::Net::FTestWorlds::TickAllUntil

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 322 · prototype

```
bool UE::Net::FTestWorlds::TickAllUntil(const PredicateT & Predicate,float DeltaSeconds=0.0166f,int32 MaxTicks=60)
```

[Разбор связанной реализации](symbols-1389.md#sym-1388606)

Комментарий исходника

```
Ticks all server & client worlds until Predicate returns true, or MaxTicks is reached.
Returns true if Predicate did, false if it didn't within MaxTicks.
```

<a id="sym-1388596"></a>

## UE::Net::FTestWorlds::TickUntil

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 329 · prototype

```
bool UE::Net::FTestWorlds::TickUntil(const PredicateT & Predicate,int32 MaxTicks=60)
```

[Разбор связанной реализации](symbols-1389.md#sym-1388607)

Комментарий исходника

```
Ticks all server & client worlds until Predicate returns true, or MaxTicks is reached using the default Delta
Returns true if Predicate did, false if it didn't within MaxTicks.
```

<a id="sym-1388597"></a>

## UE::Net::FTestWorlds::WaitForClientConnect

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 332 · prototype

```
bool UE::Net::FTestWorlds::WaitForClientConnect(FTestWorldInstance & Client)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356837)

Комментарий исходника

```
Ticks all server & client worlds until the passed in client world has a valid client PlayerController.
```

<a id="sym-1388598"></a>

## UE::Net::FTestWorlds::GetServerPlayerControllerOfClient

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 335 · prototype

```
APlayerController * UE::Net::FTestWorlds::GetServerPlayerControllerOfClient(uint32 ClientIndex)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356847)

Комментарий исходника

```
Return the Server's player state corresponding to a specific client
```

<a id="sym-1388599"></a>

## UE::Net::FTestWorlds::MovePlayerToLocation

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 338 · prototype

```
void UE::Net::FTestWorlds::MovePlayerToLocation(uint32 ClientIndex,const FVector & Location)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356848)

Комментарий исходника

```
Move a client's PlayerController to a location on the server
```

<a id="sym-1388600"></a>

## UE::Net::FTestWorlds::FindReplicatedObjectOnClient

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 346 · prototype

```
UObject * UE::Net::FTestWorlds::FindReplicatedObjectOnClient(UObject * ServerObject,uint32 ClientIndex=UINT32_MAX) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356849)

Комментарий исходника

```
Find the remote instance of a replicated object and ensures if it can't find it
@param ServerObject The server object that you want the remote version of.
@param ClientIndex The client you want a remote instance of. If not set the function will use the first client available.
@return Return the remote (client) instance of the same object if it exists.
```

<a id="sym-1388601"></a>

## UE::Net::FTestWorlds::FindReplicatedObjectOnClient

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 349 · function

```
T * UE::Net::FTestWorlds::FindReplicatedObjectOnClient(T * ServerObject,uint32 ClientIndex=UINT32_MAX) const
```

AST · строки 349–352

```
351 Возвращает Cast<T>(FindReplicatedObjectOnClient(Cast<UObject>(ServerObject), ClientIndex))
```

<a id="sym-1388602"></a>

## UE::Net::FTestWorlds::DoesReplicatedObjectExistOnClient

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 359 · prototype

```
bool UE::Net::FTestWorlds::DoesReplicatedObjectExistOnClient(UObject * ServerObject,uint32 ClientIndex=UINT32_MAX) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356850)

Комментарий исходника

```
Returns if the remote instance of a replicated object exists on the client or not.
@param ServerObject The server object you want to see if it is replicated
@param ClientIndex The client you want to test on. If not set the function will use the first client available.
```

<a id="sym-1388603"></a>

## UE::Net::FTestWorlds::IsServerObjectReplicated

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 365 · prototype

```
bool UE::Net::FTestWorlds::IsServerObjectReplicated(const UObject * ServerObject) const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356851)

Комментарий исходника

```
Returns if the object is registered for replication on the server.
@param ServerObject The server object you want to see if it is replicated
```

<a id="sym-1388604"></a>

## UE::Net::FTestWorlds::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 370 · prototype

```
UE::Net::FTestWorlds::DECLARE_MULTICAST_DELEGATE(FPreTickAll)
```

Явное объявление · строки 370–370

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreTickAll). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1388605"></a>

## UE::Net::FTestWorlds::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 374 · prototype

```
UE::Net::FTestWorlds::DECLARE_MULTICAST_DELEGATE_OneParam(FOnClientConnected,const FTestWorldInstance & Client)
```

Явное объявление · строки 374–374

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClientConnected,const FTestWorldInstance & Client). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1388606"></a>

## UE::Net::FTestWorlds::TickAllUntil

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 402 · function

```
bool UE::Net::FTestWorlds::TickAllUntil(const PredicateT & Predicate,float DeltaSeconds,int32 MaxTicks)
```

AST · строки 402–422

```
404 Вызывает PreTickAllDelegate.Broadcast()
406 Объявляет — int32 TickCount = 0;
407 Объявляет — bool bPredicateResult = Predicate();
409 Цикл с условием — while (!bPredicateResult && TickCount < MaxTicks)
411   Вызывает Server.Tick(DeltaSeconds)
412   Перебор — for (FTestWorldInstance& Client : Clients)
414     Вызывает Client.Tick(DeltaSeconds)
416   Операция — TickCount++
417   Операция — GFrameCounter++
418   Записывает в bPredicateResult значение Predicate()
421 Возвращает bPredicateResult
```

<a id="sym-1388607"></a>

## UE::Net::FTestWorlds::TickUntil

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 425 · function

```
bool UE::Net::FTestWorlds::TickUntil(const PredicateT & Predicate,int32 MaxTicks)
```

AST · строки 425–442

```
427 Вызывает PreTickAllDelegate.Broadcast()
429 Объявляет — int32 TickCount = 0;
430 Объявляет — bool bPredicateResult = Predicate();
432 Цикл с условием — while (!bPredicateResult && TickCount < MaxTicks)
434   Вызывает TickServer()
435   Вызывает TickClients()
436   Операция — TickCount++
437   Операция — GFrameCounter++
438   Записывает в bPredicateResult значение Predicate()
441 Возвращает bPredicateResult
```

<a id="sym-1388608"></a>

## UE::Net::IsClientConnected

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 444 · prototype

```
bool UE::Net::IsClientConnected(FTestWorldInstance & Instance)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356809)

<a id="sym-1388609"></a>

## UE::Net::IsServerConnected

Source/Runtime/Engine/Public/Tests/NetTestHelpers.h, строка 445 · prototype

```
bool UE::Net::IsServerConnected(FTestWorldInstance & Instance)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356810)

<a id="sym-1388610"></a>

## FTextImportTestStruct::operator ==

Source/Runtime/Engine/Public/Tests/TextImportTest.h, строка 36 · function

```
bool FTextImportTestStruct::operator ==(const FTextImportTestStruct & OtherStruct)
```

AST · строки 36–39

```
38 Возвращает EmbeddedFlags == OtherStruct.EmbeddedFlags && TestInt == OtherStruct.TestInt && TestString == OtherStruct.TestString
```

<a id="sym-1388611"></a>

## FTextImportTestStruct::ToString

Source/Runtime/Engine/Public/Tests/TextImportTest.h, строка 41 · function

```
FString FTextImportTestStruct::ToString() const
```

AST · строки 41–44

```
43 Возвращает FString::Printf(TEXT("EmbeddedFlags: %d TestInt: %d TestString: %s"), static_cast<int32>(EmbeddedFlags), TestInt, *TestString)
```

<a id="sym-1388612"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/TextureCompiler.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FTexturePostCompileEvent,const TArrayView<UTexture * const> &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FTexturePostCompileEvent,const TArrayView<UTexture * const> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1388613"></a>

## FTextureCompilingManager::Get

Source/Runtime/Engine/Public/TextureCompiler.h, строка 21 · prototype

```
FTextureCompilingManager & FTextureCompilingManager::Get()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357410)

<a id="sym-1388614"></a>

## FTextureCompilingManager::IsAsyncTextureCompilationEnabled

Source/Runtime/Engine/Public/TextureCompiler.h, строка 26 · prototype

```
bool FTextureCompilingManager::IsAsyncTextureCompilationEnabled() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357406)

Комментарий исходника

```
Returns true if the feature is currently activated.
```

<a id="sym-1388615"></a>

## FTextureCompilingManager::IsAsyncCompilationCancelable

Source/Runtime/Engine/Public/TextureCompiler.h, строка 31 · prototype

```
bool FTextureCompilingManager::IsAsyncCompilationCancelable() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357396)

Комментарий исходника

```
Returns true if the cancelation feature is currently activated.
```

<a id="sym-1388616"></a>

## FTextureCompilingManager::GetNumRemainingTextures

Source/Runtime/Engine/Public/TextureCompiler.h, строка 36 · prototype

```
int32 FTextureCompilingManager::GetNumRemainingTextures() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357411)

Комментарий исходника

```
Returns the number of outstanding texture compilations.
```

<a id="sym-1388617"></a>

## FTextureCompilingManager::AddTextures

Source/Runtime/Engine/Public/TextureCompiler.h, строка 41 · prototype

```
void FTextureCompilingManager::AddTextures(TArrayView<UTexture * const> InTextures)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357413)

Комментарий исходника

```
Adds textures compiled asynchronously so they are monitored.
```

<a id="sym-1388618"></a>

## FTextureCompilingManager::ForceDeferredTextureRebuildAnyThread

Source/Runtime/Engine/Public/TextureCompiler.h, строка 46 · prototype

```
void FTextureCompilingManager::ForceDeferredTextureRebuildAnyThread(TArrayView<const TWeakObjectPtr<UTexture>> InTextures)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357414)

Комментарий исходника

```
Forces textures to be recompiled asynchronously later.
```

<a id="sym-1388619"></a>

## FTextureCompilingManager::FinishCompilation

Source/Runtime/Engine/Public/TextureCompiler.h, строка 51 · prototype

```
void FTextureCompilingManager::FinishCompilation(TArrayView<UTexture * const> InTextures)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357418)

Комментарий исходника

```
Blocks until completion of the requested textures.
```

<a id="sym-1388620"></a>

## FTextureCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Public/TextureCompiler.h, строка 56 · prototype

```
void FTextureCompilingManager::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357428)

Комментарий исходника

```
Blocks until completion of all async texture compilation.
```

<a id="sym-1388621"></a>

## FTextureCompilingManager::IsAsyncCompilationAllowed

Source/Runtime/Engine/Public/TextureCompiler.h, строка 61 · prototype

```
bool FTextureCompilingManager::IsAsyncCompilationAllowed(UTexture * InTexture) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357409)

Комментарий исходника

```
Returns if asynchronous compilation is allowed for this texture.
```

<a id="sym-1388622"></a>

## FTextureCompilingManager::RequestPriorityChange

Source/Runtime/Engine/Public/TextureCompiler.h, строка 66 · prototype

```
bool FTextureCompilingManager::RequestPriorityChange(UTexture * InTexture,EQueuedWorkPriority Priority)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357430)

Комментарий исходника

```
Request that the texture be processed at the specified priority.
```

<a id="sym-1388623"></a>

## FTextureCompilingManager::GetBasePriority

Source/Runtime/Engine/Public/TextureCompiler.h, строка 71 · prototype

```
EQueuedWorkPriority FTextureCompilingManager::GetBasePriority(UTexture * InTexture) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357402)

Комментарий исходника

```
Returns the priority at which the given texture should be scheduled.
```

<a id="sym-1388624"></a>

## FTextureCompilingManager::GetThreadPool

Source/Runtime/Engine/Public/TextureCompiler.h, строка 76 · prototype

```
FQueuedThreadPool * FTextureCompilingManager::GetThreadPool() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357403)

Комментарий исходника

```
Returns the threadpool where texture compilation should be scheduled.
```

<a id="sym-1388625"></a>

## FTextureCompilingManager::Shutdown

Source/Runtime/Engine/Public/TextureCompiler.h, строка 81 · prototype

```
void FTextureCompilingManager::Shutdown()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357405)

Комментарий исходника

```
Cancel any pending work and blocks until it is safe to shut down.
```

<a id="sym-1388626"></a>

## FTextureCompilingManager::GetStaticAssetTypeName

Source/Runtime/Engine/Public/TextureCompiler.h, строка 84 · prototype

```
FName FTextureCompilingManager::GetStaticAssetTypeName()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357397)

Комментарий исходника

```
Get the name of the asset type this compiler handles
```

<a id="sym-1388627"></a>

## FTextureCompilingManager::IsCompilingTexture

Source/Runtime/Engine/Public/TextureCompiler.h, строка 87 · prototype

```
bool FTextureCompilingManager::IsCompilingTexture(UTexture * InTexture) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357398)

Комментарий исходника

```
Return true if the texture is currently compiled
```

<a id="sym-1388628"></a>

## FTextureCompilingManager::OnTexturePostCompileEvent

Source/Runtime/Engine/Public/TextureCompiler.h, строка 89 · function

```
FTexturePostCompileEvent & FTextureCompilingManager::OnTexturePostCompileEvent()
```

Границы Ctags · строки 89–89

```
89 Возвращает TexturePostCompileEvent
```

<a id="sym-1388629"></a>

## FTextureCompilingManager::FTextureCompilingManager

Source/Runtime/Engine/Public/TextureCompiler.h, строка 94 · prototype

```
FTextureCompilingManager::FTextureCompilingManager()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357395)

<a id="sym-1388630"></a>

## FTextureCompilingManager::FinishCompilationForObjects

Source/Runtime/Engine/Public/TextureCompiler.h, строка 97 · prototype

```
void FTextureCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357415)

Комментарий исходника

```
Handle generic finish compilation
```

<a id="sym-1388631"></a>

## FTextureCompilingManager::MarkCompilationAsCanceled

Source/Runtime/Engine/Public/TextureCompiler.h, строка 100 · prototype

```
void FTextureCompilingManager::MarkCompilationAsCanceled(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357416)

Комментарий исходника

```
Mark compilation of the provided static meshes as canceled.
```

<a id="sym-1388632"></a>

## FTextureCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Public/TextureCompiler.h, строка 102 · prototype

```
FName FTextureCompilingManager::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357399)

<a id="sym-1388633"></a>

## FTextureCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Public/TextureCompiler.h, строка 103 · prototype

```
FTextFormat FTextureCompilingManager::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357401)

<a id="sym-1388634"></a>

## FTextureCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Public/TextureCompiler.h, строка 104 · prototype

```
TArrayView<FName> FTextureCompilingManager::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357400)

<a id="sym-1388635"></a>

## FTextureCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Public/TextureCompiler.h, строка 105 · prototype

```
int32 FTextureCompilingManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357412)

<a id="sym-1388636"></a>

## FTextureCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Public/TextureCompiler.h, строка 106 · prototype

```
void FTextureCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357434)

<a id="sym-1388637"></a>

## FTextureCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Public/TextureCompiler.h, строка 107 · prototype

```
void FTextureCompilingManager::ProcessAsyncTasks(const AssetCompilation::FProcessAsyncTaskParams & Params)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357435)

<a id="sym-1388638"></a>

## FTextureCompilingManager::FinishCompilationsForGame

Source/Runtime/Engine/Public/TextureCompiler.h, строка 109 · prototype

```
void FTextureCompilingManager::FinishCompilationsForGame()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357433)

<a id="sym-1388639"></a>

## FTextureCompilingManager::ProcessTextures

Source/Runtime/Engine/Public/TextureCompiler.h, строка 110 · prototype

```
void FTextureCompilingManager::ProcessTextures(bool bLimitExecutionTime,int32 MaximumPriority=-1)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357431)

<a id="sym-1388640"></a>

## FTextureCompilingManager::UpdateCompilationNotification

Source/Runtime/Engine/Public/TextureCompiler.h, строка 111 · prototype

```
void FTextureCompilingManager::UpdateCompilationNotification()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357407)

<a id="sym-1388641"></a>

## FTextureCompilingManager::GetCurrentPriority

Source/Runtime/Engine/Public/TextureCompiler.h, строка 113 · prototype

```
bool FTextureCompilingManager::GetCurrentPriority(UTexture * InTexture,EQueuedWorkPriority & OutPriority)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357429)

<a id="sym-1388642"></a>

## FTextureCompilingManager::PostCompilation

Source/Runtime/Engine/Public/TextureCompiler.h, строка 114 · prototype

```
bool FTextureCompilingManager::PostCompilation(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357408)

<a id="sym-1388643"></a>

## FTextureCompilingManager::PostCompilation

Source/Runtime/Engine/Public/TextureCompiler.h, строка 115 · prototype

```
void FTextureCompilingManager::PostCompilation(TArrayView<UTexture * const> InCompiledTextures)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357426)

<a id="sym-1388644"></a>

## FTextureCompilingManager::ProcessDeferredRequests

Source/Runtime/Engine/Public/TextureCompiler.h, строка 117 · prototype

```
void FTextureCompilingManager::ProcessDeferredRequests()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357436)

<a id="sym-1388645"></a>

## FResolvedTextureEncodingSettings::Get

Source/Runtime/Engine/Public/TextureEncodingSettings.h, строка 77 · prototype

```
FResolvedTextureEncodingSettings const & FResolvedTextureEncodingSettings::Get()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357745)

<a id="sym-1388646"></a>

## FTextureLayout::FTextureLayout

Source/Runtime/Engine/Public/TextureLayout.h, строка 37 · function

```
FTextureLayout::FTextureLayout(uint32 InMinSizeX,uint32 InMinSizeY,uint32 MaxSizeX,uint32 MaxSizeY,bool bInPowerOfTwoSize=false,ETextureLayoutAspectRatio InAspect=ETextureLayoutAspectRatio::None,bool bInAlignByFour=true)
```

AST · строки 37–47

```
37 Инициализирует — : MinSizeX(InMinSizeX), MinSizeY(InMinSizeY), SizeX(InMinSizeX), SizeY(InMinSizeY), AspectRatio(InAspect), bPowerOfTwoSize(bInPowerOfTwoSize), bAlignByFour(bInAlignByFour)
46 Вызывает Nodes.Emplace(0, 0, IntCastChecked<uint16>(MaxSizeX), IntCastChecked<uint16>(MaxSizeY))
```

<a id="sym-1388647"></a>

## FTextureLayout::AddElement

Source/Runtime/Engine/Public/TextureLayout.h, строка 60 · function

```
bool FTextureLayout::AddElement(uint32 & OutBaseX,uint32 & OutBaseY,uint32 ElementSizeX,uint32 ElementSizeY)
```

AST · строки 60–98

```
62 Если (ElementSizeX == 0 || ElementSizeY == 0)
64   Записывает в OutBaseX значение 0
65   Записывает в OutBaseY значение 0
66   Возвращает true
69 Если (bAlignByFour)
72   Записывает в ElementSizeX значение (ElementSizeX + 3) & ~3
73   Записывает в ElementSizeY значение (ElementSizeY + 3) & ~3
77 Объявляет — int32 NodeIndex = AddSurfaceInner(0, ElementSizeX, ElementSizeY, false);
78 Если (NodeIndex == INDEX_NONE)
81   Записывает в NodeIndex значение AddSurfaceInner(0, ElementSizeX, ElementSizeY, true)
84 Если (NodeIndex != INDEX_NONE)
86   Объявляет — FTextureLayoutNode& Node = Nodes[NodeIndex];
87   Записывает в Node.bUsed значение true
88   Записывает в OutBaseX значение Node.MinX
89   Записывает в OutBaseY значение Node.MinY
91   Вызывает UpdateSize(Node.MinX + ElementSizeX, Node.MinY + ElementSizeY)
92   Возвращает true
94 Иначе
96   Возвращает false
```

<a id="sym-1388648"></a>

## FTextureLayout::RemoveElement

Source/Runtime/Engine/Public/TextureLayout.h, строка 105 · function

```
bool FTextureLayout::RemoveElement(uint32 ElementBaseX,uint32 ElementBaseY,uint32 ElementSizeX,uint32 ElementSizeY)
```

AST · строки 105–176

```
107 Если (bAlignByFour)
110   Записывает в ElementSizeX значение (ElementSizeX + 3) & ~3
111   Записывает в ElementSizeY значение (ElementSizeY + 3) & ~3
114 Объявляет — int32 FoundNodeIndex = INDEX_NONE;
117 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
119   Объявляет — FTextureLayoutNode& Node = Nodes[NodeIndex];
121   Если (Node.MinX == ElementBaseX && Node.MinY == ElementBaseY && Node.SizeX == ElementSizeX && Node.SizeY == ElementSizeY)
126     Записывает в FoundNodeIndex значение NodeIndex
127     Выходит из ближайшего цикла или switch — break;
131 Если (FoundNodeIndex != INDEX_NONE)
134   Записывает в Nodes[FoundNodeIndex].bUsed значение false
137   Объявляет — int32 ParentNodeIndex = FindParentNode(FoundNodeIndex);
138   Записывает в ParentNodeIndex значение (ParentNodeIndex != INDEX_NONE && IsNodeUsed(ParentNodeIndex)) ? INDEX_NONE : ParentNodeIndex
139   Объявляет — int32 LastParentNodeIndex = ParentNodeIndex;
140   Цикл с условием — while (ParentNodeIndex != INDEX_NONE && !IsNodeUsed(Nodes[ParentNodeIndex].ChildA) && !IsNodeUsed(Nodes[ParentNodeIndex].ChildB))
144     Записывает в LastParentNodeIndex значение ParentNodeIndex
145     Записывает в ParentNodeIndex значение FindParentNode(ParentNodeIndex)
151   Если (LastParentNodeIndex != INDEX_NONE)
153     Вызывает RemoveChildren(LastParentNodeIndex)
158   Записывает в SizeX значение MinSizeX
159   Записывает в SizeY значение MinSizeY
161   Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
163     Объявляет — const FTextureLayoutNode& Node = Nodes[NodeIndex];
165     Если (Node.bUsed)
167       Вызывает UpdateSize(Node.MinX + Node.SizeX, Node.MinY + Node.SizeY)
172   Возвращает true
175 Возвращает false
```

<a id="sym-1388649"></a>

## FTextureLayout::GetSizeX

Source/Runtime/Engine/Public/TextureLayout.h, строка 181 · function

```
uint32 FTextureLayout::GetSizeX() const
```

AST · строки 181–181

```
181 Возвращает SizeX
```

<a id="sym-1388650"></a>

## FTextureLayout::GetSizeY

Source/Runtime/Engine/Public/TextureLayout.h, строка 186 · function

```
uint32 FTextureLayout::GetSizeY() const
```

AST · строки 186–186

```
186 Возвращает SizeY
```

<a id="sym-1388651"></a>

## FTextureLayout::FTextureLayoutNode::FTextureLayoutNode

Source/Runtime/Engine/Public/TextureLayout.h, строка 200 · function

```
FTextureLayout::FTextureLayoutNode::FTextureLayoutNode()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1388652"></a>

## FTextureLayout::FTextureLayoutNode::FTextureLayoutNode

Source/Runtime/Engine/Public/TextureLayout.h, строка 202 · function

```
FTextureLayout::FTextureLayoutNode::FTextureLayoutNode(uint16 InMinX,uint16 InMinY,uint16 InSizeX,uint16 InSizeY)
```

AST · строки 202–210

```
202 Инициализирует — : ChildA(INDEX_NONE), ChildB(INDEX_NONE), MinX(InMinX), MinY(InMinY), SizeX(InSizeX), SizeY(InSizeY), bUsed(false)
210 Пустое тело функции.
```

<a id="sym-1388653"></a>

## FTextureLayout::AddSurfaceInner

Source/Runtime/Engine/Public/TextureLayout.h, строка 223 · function

```
int32 FTextureLayout::AddSurfaceInner(int32 NodeIndex,uint32 ElementSizeX,uint32 ElementSizeY,bool bAllowTextureEnlargement)
```

AST · строки 223–365

```
225 Вызывает checkSlow(NodeIndex != INDEX_NONE)
228 Объявляет — const FTextureLayoutNode CurrentNode = Nodes[NodeIndex];
230 Объявляет — const FTextureLayoutNode* CurrentNodePtr = &Nodes[NodeIndex];
231 Если (CurrentNodePtr->ChildA != INDEX_NONE)
234   Вызывает checkSlow(CurrentNodePtr->ChildB != INDEX_NONE)
237   Объявляет — const int32 Result = AddSurfaceInner(CurrentNodePtr->ChildA, ElementSizeX, ElementSizeY, bAllowTextureEnlargement);
240   Записывает в CurrentNodePtr значение 0
242   Если (Result != INDEX_NONE)
244     Возвращает Result
247   Возвращает AddSurfaceInner(CurrentNode.ChildB, ElementSizeX, ElementSizeY, bAllowTextureEnlargement)
250 Иначе
253   Если (CurrentNodePtr->bUsed)
255     Возвращает INDEX_NONE
259   Если (CurrentNodePtr->SizeX < ElementSizeX || CurrentNodePtr->SizeY < ElementSizeY)
261     Возвращает INDEX_NONE
264   Если (!bAllowTextureEnlargement)
268     Если (CurrentNodePtr->MinX + ElementSizeX > SizeX || CurrentNodePtr->MinY + ElementSizeY > SizeY)
270       Возвращает INDEX_NONE
273   Иначе
275     Объявляет — const int32 MaxTextureSize = (1 << (MAX_TEXTURE_MIP_COUNT - 1));
276     Объявляет — int32 ExpectedSizeX = CurrentNodePtr->MinX + ElementSizeX;
277     Объявляет — int32 ExpectedSizeY = CurrentNodePtr->MinY + ElementSizeY;
278     Если (bPowerOfTwoSize)
280       Записывает в ExpectedSizeX значение FMath::RoundUpToPowerOfTwo(ExpectedSizeX)
281       Записывает в ExpectedSizeY значение FMath::RoundUpToPowerOfTwo(ExpectedSizeY)
283       Выбор ветви — switch (AspectRatio)
285         Ветка ETextureLayoutAspectRatio::None
286           Выходит из ближайшего цикла или switch — break;
287         Ветка ETextureLayoutAspectRatio::ForceSquare
288           Записывает в ExpectedSizeX значение FMath::Max(ExpectedSizeX, ExpectedSizeY)
289           Записывает в ExpectedSizeY значение ExpectedSizeX
290           Выходит из ближайшего цикла или switch — break;
291         Ветка ETextureLayoutAspectRatio::Force2To1
292           Записывает в ExpectedSizeX значение FMath::Max(ExpectedSizeX, ExpectedSizeY * 2)
293           Записывает в ExpectedSizeY значение FMath::Max(ExpectedSizeY, ExpectedSizeX / 2)
294           Выходит из ближайшего цикла или switch — break;
295         Ветка default
296           Вызывает checkNoEntry()
297           Выходит из ближайшего цикла или switch — break;
301     Если (ExpectedSizeX > MaxTextureSize ||ExpectedSizeY > MaxTextureSize)
303       Возвращает INDEX_NONE
308   Если (CurrentNodePtr->SizeX == ElementSizeX && CurrentNodePtr->SizeY == ElementSizeY)
310     Возвращает NodeIndex
313   Объявляет — const uint32 ExcessWidth = CurrentNodePtr->SizeX - ElementSizeX;
314   Объявляет — const uint32 ExcessHeight = CurrentNodePtr->SizeY - ElementSizeY;
317   Записывает в CurrentNodePtr значение 0
320   Если (ExcessWidth > ExcessHeight)
323     Записывает в Nodes[NodeIndex].ChildA значение Nodes.Num()
327     Вызывает Nodes.Emplace( CurrentNode.MinX, CurrentNode.MinY, IntCastChecked<uint16>(ElementSizeX), CurrentNode.SizeY )
335     Записывает в Nodes[NodeIndex].ChildB значение Nodes.Num()
336     Вызывает Nodes.Emplace( IntCastChecked<uint16>(CurrentNode.MinX + ElementSizeX), CurrentNode.MinY, IntCastChecked<uint16>(CurrentNode.SizeX - ElementSizeX), CurrentNode.SizeY )
343   Иначе
345     Записывает в Nodes[NodeIndex].ChildA значение Nodes.Num()
346     Вызывает Nodes.Emplace( CurrentNode.MinX, CurrentNode.MinY, CurrentNode.SizeX, IntCastChecked<uint16>(ElementSizeY) )
353     Записывает в Nodes[NodeIndex].ChildB значение Nodes.Num()
354     Вызывает Nodes.Emplace( CurrentNode.MinX, IntCastChecked<uint16>(CurrentNode.MinY + ElementSizeY), CurrentNode.SizeX, IntCastChecked<uint16>(CurrentNode.SizeY - ElementSizeY) )
363   Возвращает AddSurfaceInner(Nodes[NodeIndex].ChildA, ElementSizeX, ElementSizeY, bAllowTextureEnlargement)
```

<a id="sym-1388654"></a>

## FTextureLayout::UpdateSize

Source/Runtime/Engine/Public/TextureLayout.h, строка 367 · function

```
void FTextureLayout::UpdateSize(uint32 ElementMaxX,uint32 ElementMaxY)
```

AST · строки 367–396

```
369 Если (bPowerOfTwoSize)
371   Записывает в SizeX значение FMath::Max<uint32>(SizeX, FMath::RoundUpToPowerOfTwo(ElementMaxX))
372   Записывает в SizeY значение FMath::Max<uint32>(SizeY, FMath::RoundUpToPowerOfTwo(ElementMaxY))
374   Выбор ветви — switch(AspectRatio)
376     Ветка ETextureLayoutAspectRatio::None
377       Выходит из ближайшего цикла или switch — break;
378     Ветка ETextureLayoutAspectRatio::ForceSquare
379       Записывает в SizeX значение FMath::Max(SizeX, SizeY)
380       Записывает в SizeY значение SizeX
381       Выходит из ближайшего цикла или switch — break;
382     Ветка ETextureLayoutAspectRatio::Force2To1
383       Записывает в SizeX значение FMath::Max( SizeX, SizeY * 2 )
384       Записывает в SizeY значение FMath::Max( SizeY, SizeX / 2 )
385       Выходит из ближайшего цикла или switch — break;
386     Ветка default
387       Вызывает checkNoEntry()
388       Выходит из ближайшего цикла или switch — break;
391 Иначе
393   Записывает в SizeX значение FMath::Max<uint32>(SizeX, ElementMaxX)
394   Записывает в SizeY значение FMath::Max<uint32>(SizeY, ElementMaxY)
```

<a id="sym-1388655"></a>

## FTextureLayout::FindParentNode

Source/Runtime/Engine/Public/TextureLayout.h, строка 399 · function

```
int32 FTextureLayout::FindParentNode(int32 SearchNodeIndex)
```

AST · строки 399–411

```
402 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
404   Объявляет — FTextureLayoutNode& Node = Nodes[NodeIndex];
405   Если (Node.ChildA == SearchNodeIndex || Node.ChildB == SearchNodeIndex)
407     Возвращает NodeIndex
410 Возвращает INDEX_NONE
```

<a id="sym-1388656"></a>

## FTextureLayout::IsNodeUsed

Source/Runtime/Engine/Public/TextureLayout.h, строка 414 · function

```
bool FTextureLayout::IsNodeUsed(int32 NodeIndex)
```

AST · строки 414–423

```
416 Объявляет — bool bChildrenUsed = false;
417 Если (Nodes[NodeIndex].ChildA != INDEX_NONE)
419   Вызывает checkSlow(Nodes[NodeIndex].ChildB != INDEX_NONE)
420   Записывает в bChildrenUsed значение IsNodeUsed(Nodes[NodeIndex].ChildA) || IsNodeUsed(Nodes[NodeIndex].ChildB)
422 Возвращает Nodes[NodeIndex].bUsed || bChildrenUsed
```

<a id="sym-1388657"></a>

## FTextureLayout::RemoveChildren

Source/Runtime/Engine/Public/TextureLayout.h, строка 426 · function

```
void FTextureLayout::RemoveChildren(int32 NodeIndex)
```

AST · строки 426–479

```
429 Если (Nodes[NodeIndex].ChildA != INDEX_NONE)
431   Вызывает RemoveChildren(Nodes[NodeIndex].ChildA)
433 Если (Nodes[NodeIndex].ChildB != INDEX_NONE)
435   Вызывает RemoveChildren(Nodes[NodeIndex].ChildB)
438 Если (Nodes[NodeIndex].ChildA != INDEX_NONE)
441   Объявляет — const int32 OldChildA = Nodes[NodeIndex].ChildA;
444   Вызывает Nodes.RemoveAt(OldChildA)
447   Цикл — for (int32 OtherNodeIndex = 0; OtherNodeIndex < Nodes.Num(); OtherNodeIndex++)
449     Если (Nodes[OtherNodeIndex].ChildA >= OldChildA)
451       Операция — Nodes[OtherNodeIndex].ChildA--
453     Если (Nodes[OtherNodeIndex].ChildB >= OldChildA)
455       Операция — Nodes[OtherNodeIndex].ChildB--
459   Записывает в Nodes[NodeIndex].ChildA значение INDEX_NONE
462 Если (Nodes[NodeIndex].ChildB != INDEX_NONE)
464   Объявляет — const int32 OldChildB = Nodes[NodeIndex].ChildB;
465   Вызывает Nodes.RemoveAt(OldChildB)
466   Цикл — for (int32 OtherNodeIndex = 0; OtherNodeIndex < Nodes.Num(); OtherNodeIndex++)
468     Если (Nodes[OtherNodeIndex].ChildA >= OldChildB)
470       Операция — Nodes[OtherNodeIndex].ChildA--
472     Если (Nodes[OtherNodeIndex].ChildB >= OldChildB)
474       Операция — Nodes[OtherNodeIndex].ChildB--
477   Записывает в Nodes[NodeIndex].ChildB значение INDEX_NONE
```

<a id="sym-1388658"></a>

## FBinnedTextureLayout::FBinnedTextureLayout

Source/Runtime/Engine/Public/TextureLayout.h, строка 492 · function

```
FBinnedTextureLayout::FBinnedTextureLayout(FIntPoint InMaxSize,int32 InBinSizeTexels)
```

AST · строки 492–496

```
492 Инициализирует — : BinSizeTexels(InBinSizeTexels), MaxSize(InMaxSize), Layout(0, 0, InMaxSize.X, InMaxSize.Y, false, ETextureLayoutAspectRatio::None, false)
496 Пустое тело функции.
```

<a id="sym-1388659"></a>

## FBinnedTextureLayout::AddElement

Source/Runtime/Engine/Public/TextureLayout.h, строка 502 · prototype

```
bool FBinnedTextureLayout::AddElement(FIntPoint ElementSize,FIntPoint & OutElementMin)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357767)

Комментарий исходника

```
Allocates an element from the atlas layout.  Returns true if allocation succeeds.
Note: Sort allocations by descending size for best packing.
```

<a id="sym-1388660"></a>

## FBinnedTextureLayout::RemoveElement

Source/Runtime/Engine/Public/TextureLayout.h, строка 505 · prototype

```
void FBinnedTextureLayout::RemoveElement(FIntRect Element)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357768)

Комментарий исходника

```
Removes an element which was previously added.
```

<a id="sym-1388661"></a>

## FBinnedTextureLayout::FBin::FBin

Source/Runtime/Engine/Public/TextureLayout.h, строка 520 · function

```
FBinnedTextureLayout::FBin::FBin(FIntPoint InElementSize)
```

AST · строки 520–524

```
522 Записывает в ElementSize значение InElementSize
523 Записывает в bOutOfSpace значение false
```

<a id="sym-1388662"></a>

## TextureLayoutTools::ComputeDifferenceArray

Source/Runtime/Engine/Public/TextureLayout.h, строка 548 · function

```
void TextureLayoutTools::ComputeDifferenceArray(const ValueType * ValuesA,const ValueType * ValuesB,const int32 ValueCount,TArray<double> & OutValueDifferences)
```

AST · строки 548–560

```
550 Вызывает OutValueDifferences.Reset()
551 Вызывает OutValueDifferences.AddUninitialized(ValueCount)
552 Цикл — for (int32 CurValueIndex = 0; CurValueIndex < ValueCount; ++CurValueIndex)
554   Объявляет — const ValueType CurValueA = ValuesA[CurValueIndex];
555   Объявляет — const ValueType CurValueB = ValuesB[CurValueIndex];
557   Объявляет — const double Difference = (double)CurValueA - (double)CurValueB;
558   Записывает в OutValueDifferences[CurValueIndex] значение Difference
```

<a id="sym-1388663"></a>

## TextureLayoutTools::ComputeRootMeanSquareDeviation

Source/Runtime/Engine/Public/TextureLayout.h, строка 572 · function

```
double TextureLayoutTools::ComputeRootMeanSquareDeviation(const ValueType * Values,const int32 ValueCount)
```

AST · строки 572–599

```
575 Объявляет — double ValuesSum = 0.0;
576 Цикл — for (int32 CurValueIndex = 0; CurValueIndex < ValueCount; ++CurValueIndex)
578   Объявляет — const ValueType CurValue = Values[CurValueIndex];
579   Обновляет ValuesSum операцией += с (double)CurValue
583 Объявляет — const double ValuesMean = (double)ValuesSum / (double)ValueCount;
586 Объявляет — double ValuesSquaredDifferenceSum = 0;
587 Цикл — for (int32 CurValueIndex = 0; CurValueIndex < ValueCount; ++CurValueIndex)
589   Объявляет — const ValueType CurValue = Values[CurValueIndex];
590   Объявляет — const double MeanDifference = (double)CurValue - ValuesMean;
591   Обновляет ValuesSquaredDifferenceSum операцией += с (MeanDifference * MeanDifference)
595 Объявляет — const double ValuesMeanSquaredDifference = ValuesSquaredDifferenceSum / (double)ValueCount;
596 Объявляет — const double ValuesRootMeanSquareDeviation = sqrt( ValuesMeanSquaredDifference );
598 Возвращает ValuesRootMeanSquareDeviation
```

<a id="sym-1388664"></a>

## FTextureLayout3d::FTextureLayout3d

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 27 · function

```
FTextureLayout3d::FTextureLayout3d(uint32 InMinSizeX,uint32 InMinSizeY,uint32 InMinSizeZ,uint32 MaxSizeX,uint32 MaxSizeY,uint32 MaxSizeZ,bool bInPowerOfTwoSize=false,bool bInAlignByFour=true,bool bInAllowShrink=true)
```

AST · строки 27–41

```
27 Инициализирует — : MinSizeX(InMinSizeX), MinSizeY(InMinSizeY), MinSizeZ(InMinSizeZ), SizeX(InMinSizeX), SizeY(InMinSizeY), SizeZ(InMinSizeZ), bPowerOfTwoSize(bInPowerOfTwoSize), bAlignByFour(bInAlignByFour), bAllowShrink(bInAllowShrink)
38 Вызывает check(MaxSizeX < USHRT_MAX && MaxSizeY < USHRT_MAX && MaxSizeZ < USHRT_MAX)
39 Вызывает Nodes.Emplace(static_cast<uint16>(0), static_cast<uint16>(0), static_cast<uint16>(0), IntCastChecked<uint16>(MaxSizeX), IntCastChecked<uint16>(MaxSizeY), IntCastChecked<uint16>(MaxSizeZ), INDEX_NONE)
40 Вызывает UnusedLeaves.Emplace(static_cast<uint16>(0), static_cast<uint16>(0), static_cast<uint16>(0), IntCastChecked<uint16>(MaxSizeX), IntCastChecked<uint16>(MaxSizeY), IntCastChecked<uint16>(MaxSizeZ), 0)
```

<a id="sym-1388665"></a>

## FTextureLayout3d::AddElement

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 54 · function

```
bool FTextureLayout3d::AddElement(uint32 & OutBaseX,uint32 & OutBaseY,uint32 & OutBaseZ,uint32 ElementSizeX,uint32 ElementSizeY,uint32 ElementSizeZ)
```

AST · строки 54–129

```
56 Если (ElementSizeX == 0 || ElementSizeY == 0 || ElementSizeZ == 0)
58   Записывает в OutBaseX значение 0
59   Записывает в OutBaseY значение 0
60   Записывает в OutBaseZ значение 0
61   Возвращает true
64 Если (bAlignByFour)
67   Записывает в ElementSizeX значение (ElementSizeX + 3) & ~3
68   Записывает в ElementSizeY значение (ElementSizeY + 3) & ~3
69   Записывает в ElementSizeZ значение (ElementSizeZ + 3) & ~3
72 Объявляет — int32 IdealNodeIndex = INDEX_NONE;
73 Объявляет — int32 ContainingNodeIndex = INDEX_NONE;
74 Объявляет — int32 RemoveIndex = INDEX_NONE;
75 Цикл — for (int32 Index = 0; Index < UnusedLeaves.Num(); ++Index)
77   Если (ElementSizeX <= UnusedLeaves[Index].SizeX && ElementSizeY <= UnusedLeaves[Index].SizeY && ElementSizeZ <= UnusedLeaves[Index].SizeZ)
79     Если (ContainingNodeIndex == INDEX_NONE)
81       Записывает в ContainingNodeIndex значение UnusedLeaves[Index].NodeIndex
82       Записывает в RemoveIndex значение Index
85     Если (UnusedLeaves[Index].MinX + ElementSizeX <= SizeX && UnusedLeaves[Index].MinY + ElementSizeY <= SizeY && UnusedLeaves[Index].MinZ + ElementSizeZ <= SizeZ)
87       Записывает в IdealNodeIndex значение UnusedLeaves[Index].NodeIndex
88       Записывает в RemoveIndex значение Index
89       Выходит из ближайшего цикла или switch — break;
94 Если (RemoveIndex != INDEX_NONE)
96   Вызывает UnusedLeaves.RemoveAtSwap(RemoveIndex)
100 Объявляет — int32 NodeIndex = INDEX_NONE;
101 Если (IdealNodeIndex != INDEX_NONE)
103   Записывает в NodeIndex значение AddSurfaceInner(IdealNodeIndex, ElementSizeX, ElementSizeY, ElementSizeZ, false)
104   Вызывает check(NodeIndex != INDEX_NONE)
106 Иначе
106   Если (ContainingNodeIndex != INDEX_NONE)
109     Записывает в NodeIndex значение AddSurfaceInner(ContainingNodeIndex, ElementSizeX, ElementSizeY, ElementSizeZ, true)
112 Если (NodeIndex != INDEX_NONE)
114   Объявляет — FTextureLayoutNode3d& Node = Nodes[NodeIndex];
115   Записывает в Node.bUsed значение true
116   Записывает в OutBaseX значение Node.MinX
117   Записывает в OutBaseY значение Node.MinY
118   Записывает в OutBaseZ значение Node.MinZ
120   Вызывает UsedLeaves.Add(FIntVector(OutBaseX, OutBaseY, OutBaseZ), NodeIndex)
122   Вызывает UpdateSize(OutBaseX + ElementSizeX, OutBaseY + ElementSizeY, OutBaseZ + ElementSizeZ)
123   Возвращает true
125 Иначе
127   Возвращает false
```

<a id="sym-1388666"></a>

## FTextureLayout3d::RemoveElement

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 136 · function

```
bool FTextureLayout3d::RemoveElement(uint32 ElementBaseX,uint32 ElementBaseY,uint32 ElementBaseZ,uint32 ElementSizeX,uint32 ElementSizeY,uint32 ElementSizeZ)
```

AST · строки 136–204

```
138 Объявляет — int32 FoundNodeIndex = INDEX_NONE;
141 Вызывает UsedLeaves.RemoveAndCopyValue(FIntVector(ElementBaseX, ElementBaseY, ElementBaseZ), FoundNodeIndex)
143 Если (FoundNodeIndex != INDEX_NONE)
145   Вызывает check(Nodes[FoundNodeIndex].SizeX == (bAlignByFour ? ((ElementSizeX + 3u) & ~3u) : ElementSizeX) && Nodes[FoundNodeIndex].SizeY == (bAlignByFour ? ((ElementSizeY + 3u) & ~3u) : ElementSizeY) && Nodes[FoundNodeIndex].SizeZ == (bAlignByFour ? ((ElementSizeZ + 3u) & ~3u) : ElementSizeZ))
150   Записывает в Nodes[FoundNodeIndex].bUsed значение false
153   Объявляет — int32 ParentNodeIndex = FindParentNode(FoundNodeIndex);
154   Объявляет — int32 LastParentNodeIndex = INDEX_NONE;
156   Цикл с условием — while (ParentNodeIndex != INDEX_NONE && !IsNodeUsed(Nodes[ParentNodeIndex].ChildA) && !IsNodeUsed(Nodes[ParentNodeIndex].ChildB))
160     Записывает в LastParentNodeIndex значение ParentNodeIndex
161     Записывает в ParentNodeIndex значение FindParentNode(ParentNodeIndex)
167   Если (LastParentNodeIndex != INDEX_NONE)
169     Вызывает RemoveChildren(LastParentNodeIndex)
170     Записывает в FoundNodeIndex значение LastParentNodeIndex
173   Вызывает UnusedLeaves.Emplace( Nodes[FoundNodeIndex].MinX, Nodes[FoundNodeIndex].MinY, Nodes[FoundNodeIndex].MinZ, Nodes[FoundNodeIndex].SizeX, Nodes[FoundNodeIndex].SizeY, Nodes[FoundNodeIndex].SizeZ, FoundNodeIndex)
183   Если (bAllowShrink)
185     Записывает в SizeX значение MinSizeX
186     Записывает в SizeY значение MinSizeY
187     Записывает в SizeZ значение MinSizeZ
189     Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
191       Объявляет — const FTextureLayoutNode3d& Node = Nodes[NodeIndex];
193       Если (Node.bUsed)
195         Вызывает UpdateSize(Node.MinX + Node.SizeX, Node.MinY + Node.SizeY, Node.MinZ + Node.SizeZ)
200   Возвращает true
203 Возвращает false
```

<a id="sym-1388667"></a>

## FTextureLayout3d::GetSizeX

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 209 · function

```
uint32 FTextureLayout3d::GetSizeX() const
```

AST · строки 209–209

```
209 Возвращает SizeX
```

<a id="sym-1388668"></a>

## FTextureLayout3d::GetSizeY

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 214 · function

```
uint32 FTextureLayout3d::GetSizeY() const
```

AST · строки 214–214

```
214 Возвращает SizeY
```

<a id="sym-1388669"></a>

## FTextureLayout3d::GetSizeZ

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 216 · function

```
uint32 FTextureLayout3d::GetSizeZ() const
```

AST · строки 216–216

```
216 Возвращает SizeZ
```

<a id="sym-1388670"></a>

## FTextureLayout3d::GetSize

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 218 · function

```
FIntVector FTextureLayout3d::GetSize() const
```

Возвращает результат FIntVector с аргументами SizeX, SizeY, SizeZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает FIntVector(SizeX, SizeY, SizeZ)
```

<a id="sym-1388671"></a>

## FTextureLayout3d::GetMaxSizeX

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 220 · function

```
uint32 FTextureLayout3d::GetMaxSizeX() const
```

AST · строки 220–223

```
222 Возвращает Nodes[0].SizeX
```

<a id="sym-1388672"></a>

## FTextureLayout3d::GetMaxSizeY

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 225 · function

```
uint32 FTextureLayout3d::GetMaxSizeY() const
```

AST · строки 225–228

```
227 Возвращает Nodes[0].SizeY
```

<a id="sym-1388673"></a>

## FTextureLayout3d::GetMaxSizeZ

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 230 · function

```
uint32 FTextureLayout3d::GetMaxSizeZ() const
```

AST · строки 230–233

```
232 Возвращает Nodes[0].SizeZ
```

<a id="sym-1388674"></a>

## FTextureLayout3d::FTextureLayoutNode3d::FTextureLayoutNode3d

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 250 · function

```
FTextureLayout3d::FTextureLayoutNode3d::FTextureLayoutNode3d(uint16 InMinX,uint16 InMinY,uint16 InMinZ,uint16 InSizeX,uint16 InSizeY,uint16 InSizeZ,int32 InParent)
```

AST · строки 250–261

```
250 Инициализирует — : ChildA(INDEX_NONE), ChildB(INDEX_NONE), Parent(InParent), MinX(InMinX), MinY(InMinY), MinZ(InMinZ), SizeX(InSizeX), SizeY(InSizeY), SizeZ(InSizeZ), bUsed(false)
261 Пустое тело функции.
```

<a id="sym-1388675"></a>

## FTextureLayout3d::FUnusedLeaf::FUnusedLeaf

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 270 · function

```
FTextureLayout3d::FUnusedLeaf::FUnusedLeaf(uint16 InMinX,uint16 InMinY,uint16 InMinZ,uint16 InSizeX,uint16 InSizeY,uint16 InSizeZ,int32 InNodeIndex)
```

AST · строки 270–278

```
270 Инициализирует — : MinX(InMinX), MinY(InMinY), MinZ(InMinZ), SizeX(InSizeX), SizeY(InSizeY), SizeZ(InSizeZ), NodeIndex(InNodeIndex)
278 Пустое тело функции.
```

<a id="sym-1388676"></a>

## FTextureLayout3d::AddSurfaceInner

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 296 · function

```
int32 FTextureLayout3d::AddSurfaceInner(int32 NodeIndex,uint32 ElementSizeX,uint32 ElementSizeY,uint32 ElementSizeZ,bool bAllowTextureEnlargement)
```

AST · строки 296–466

```
298 Вызывает checkSlow(NodeIndex != INDEX_NONE)
300 Объявляет — const FTextureLayoutNode3d* CurrentNodePtr = &Nodes[NodeIndex];
301 Если (CurrentNodePtr->ChildA != INDEX_NONE)
304   Вызывает checkSlow(CurrentNodePtr->ChildB != INDEX_NONE)
307   Объявляет — const int32 Result = AddSurfaceInner(CurrentNodePtr->ChildA, ElementSizeX, ElementSizeY, ElementSizeZ, bAllowTextureEnlargement);
310   Записывает в CurrentNodePtr значение 0
312   Если (Result != INDEX_NONE)
314     Возвращает Result
317   Возвращает AddSurfaceInner(Nodes[NodeIndex].ChildB, ElementSizeX, ElementSizeY, ElementSizeZ, bAllowTextureEnlargement)
320 Иначе
323   Если (CurrentNodePtr->bUsed)
325     Возвращает INDEX_NONE
329   Если (CurrentNodePtr->SizeX < ElementSizeX || CurrentNodePtr->SizeY < ElementSizeY || CurrentNodePtr->SizeZ < ElementSizeZ)
331     Возвращает INDEX_NONE
334   Если (!bAllowTextureEnlargement)
338     Если (CurrentNodePtr->MinX + ElementSizeX > SizeX || CurrentNodePtr->MinY + ElementSizeY > SizeY || CurrentNodePtr->MinZ + ElementSizeZ > SizeZ)
340       Возвращает INDEX_NONE
345   Если (CurrentNodePtr->SizeX == ElementSizeX && CurrentNodePtr->SizeY == ElementSizeY && CurrentNodePtr->SizeZ == ElementSizeZ)
347     Возвращает NodeIndex
350   Объявляет — const uint32 ExcessWidth = CurrentNodePtr->SizeX - ElementSizeX;
351   Объявляет — const uint32 ExcessHeight = CurrentNodePtr->SizeY - ElementSizeY;
352   Объявляет — const uint32 ExcessDepth = CurrentNodePtr->SizeZ - ElementSizeZ;
355   Записывает в CurrentNodePtr значение 0
359   Объявляет — const FTextureLayoutNode3d CurrentNode = Nodes[NodeIndex];
362   Объявляет — int32 ChildANodeIndex = FreeNodeIndices.Num() ? FreeNodeIndices.Pop() : Nodes.AddUninitialized();
363   Объявляет — int32 ChildBNodeIndex = FreeNodeIndices.Num() ? FreeNodeIndices.Pop() : Nodes.AddUninitialized();
365   Записывает в Nodes[NodeIndex].ChildA значение ChildANodeIndex
366   Записывает в Nodes[NodeIndex].ChildB значение ChildBNodeIndex
369   Если (ExcessWidth > ExcessHeight)
371     Если (ExcessWidth > ExcessDepth)
375       Операция — new(&Nodes[ChildANodeIndex]) FTextureLayoutNode3d( CurrentNode.MinX, CurrentNode.MinY, CurrentNode.MinZ, IntCastChecked<uint16>(ElementSizeX), CurrentNode.SizeY, CurrentNode.SizeZ, NodeIndex)
385       Операция — new(&Nodes[ChildBNodeIndex]) FTextureLayoutNode3d( IntCastChecked<uint16>(CurrentNode.MinX + ElementSizeX), CurrentNode.MinY, CurrentNode.MinZ, IntCastChecked<uint16>(CurrentNode.SizeX - ElementSizeX), CurrentNode.SizeY, CurrentNode.SizeZ, NodeIndex)
394     Иначе
396       Операция — new(&Nodes[ChildANodeIndex]) FTextureLayoutNode3d( CurrentNode.MinX, CurrentNode.MinY, CurrentNode.MinZ, CurrentNode.SizeX, CurrentNode.SizeY, IntCastChecked<uint16>(ElementSizeZ), NodeIndex)
405       Операция — new(&Nodes[ChildBNodeIndex]) FTextureLayoutNode3d( CurrentNode.MinX, CurrentNode.MinY, IntCastChecked<uint16>(CurrentNode.MinZ + ElementSizeZ), CurrentNode.SizeX, CurrentNode.SizeY, IntCastChecked<uint16>(CurrentNode.SizeZ - ElementSizeZ), NodeIndex)
415   Иначе
417     Если (ExcessHeight > ExcessDepth)
419       Операция — new(&Nodes[ChildANodeIndex]) FTextureLayoutNode3d( CurrentNode.MinX, CurrentNode.MinY, CurrentNode.MinZ, CurrentNode.SizeX, IntCastChecked<uint16>(ElementSizeY), CurrentNode.SizeZ, NodeIndex)
428       Операция — new(&Nodes[ChildBNodeIndex]) FTextureLayoutNode3d( CurrentNode.MinX, IntCastChecked<uint16>(CurrentNode.MinY + ElementSizeY), CurrentNode.MinZ, CurrentNode.SizeX, IntCastChecked<uint16>(CurrentNode.SizeY - ElementSizeY), CurrentNode.SizeZ, NodeIndex)
437     Иначе
439       Операция — new(&Nodes[ChildANodeIndex]) FTextureLayoutNode3d( CurrentNode.MinX, CurrentNode.MinY, CurrentNode.MinZ, CurrentNode.SizeX, CurrentNode.SizeY, IntCastChecked<uint16>(ElementSizeZ), NodeIndex)
448       Операция — new(&Nodes[ChildBNodeIndex]) FTextureLayoutNode3d( CurrentNode.MinX, CurrentNode.MinY, IntCastChecked<uint16>(CurrentNode.MinZ + ElementSizeZ), CurrentNode.SizeX, CurrentNode.SizeY, IntCastChecked<uint16>(CurrentNode.SizeZ - ElementSizeZ), NodeIndex)
459   Объявляет — const FTextureLayoutNode3d& ChildBNode = Nodes[ChildBNodeIndex];
461   Вызывает UnusedLeaves.Emplace(ChildBNode.MinX, ChildBNode.MinY, ChildBNode.MinZ, ChildBNode.SizeX, ChildBNode.SizeY, ChildBNode.SizeZ, ChildBNodeIndex)
464   Возвращает AddSurfaceInner(ChildANodeIndex, ElementSizeX, ElementSizeY, ElementSizeZ, bAllowTextureEnlargement)
```

<a id="sym-1388677"></a>

## FTextureLayout3d::UpdateSize

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 468 · function

```
void FTextureLayout3d::UpdateSize(uint32 ElementMaxX,uint32 ElementMaxY,uint32 ElementMaxZ)
```

AST · строки 468–482

```
470 Если (bPowerOfTwoSize)
472   Записывает в SizeX значение FMath::Max<uint32>(SizeX, FMath::RoundUpToPowerOfTwo(ElementMaxX))
473   Записывает в SizeY значение FMath::Max<uint32>(SizeY, FMath::RoundUpToPowerOfTwo(ElementMaxY))
474   Записывает в SizeZ значение FMath::Max<uint32>(SizeZ, FMath::RoundUpToPowerOfTwo(ElementMaxZ))
476 Иначе
478   Записывает в SizeX значение FMath::Max<uint32>(SizeX, ElementMaxX)
479   Записывает в SizeY значение FMath::Max<uint32>(SizeY, ElementMaxY)
480   Записывает в SizeZ значение FMath::Max<uint32>(SizeZ, ElementMaxZ)
```

<a id="sym-1388678"></a>

## FTextureLayout3d::FindParentNode

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 485 · function

```
int32 FTextureLayout3d::FindParentNode(int32 SearchNodeIndex)
```

AST · строки 485–488

```
487 Возвращает Nodes[SearchNodeIndex].Parent
```

<a id="sym-1388679"></a>

## FTextureLayout3d::IsNodeUsed

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 491 · function

```
bool FTextureLayout3d::IsNodeUsed(int32 NodeIndex)
```

AST · строки 491–500

```
493 Объявляет — bool bChildrenUsed = false;
494 Если (Nodes[NodeIndex].ChildA != INDEX_NONE)
496   Вызывает checkSlow(Nodes[NodeIndex].ChildB != INDEX_NONE)
497   Записывает в bChildrenUsed значение IsNodeUsed(Nodes[NodeIndex].ChildA) || IsNodeUsed(Nodes[NodeIndex].ChildB)
499 Возвращает bChildrenUsed || Nodes[NodeIndex].bUsed
```

<a id="sym-1388680"></a>

## FTextureLayout3d::RemoveChildren

Source/Runtime/Engine/Public/TextureLayout3d.h, строка 503 · function

```
void FTextureLayout3d::RemoveChildren(int32 NodeIndex)
```

AST · строки 503–550

```
506 Если (Nodes[NodeIndex].ChildA == INDEX_NONE)
508   Вызывает check(Nodes[NodeIndex].ChildB == INDEX_NONE)
509   Завершает вызов без значения
512 Вызывает check(Nodes[NodeIndex].ChildB != INDEX_NONE)
515 Вызывает RemoveChildren(Nodes[NodeIndex].ChildA)
516 Вызывает RemoveChildren(Nodes[NodeIndex].ChildB)
519 Объявляет — const int32 ChildNodeIndex = Nodes[NodeIndex].ChildA;
522 Вызывает FreeNodeIndices.Add(ChildNodeIndex)
524 Цикл — for (int32 Index = 0; Index < UnusedLeaves.Num(); ++Index)
526   Если (UnusedLeaves[Index].NodeIndex == ChildNodeIndex)
528     Вызывает UnusedLeaves.RemoveAtSwap(Index)
529     Выходит из ближайшего цикла или switch — break;
535 Объявляет — const int32 ChildNodeIndex = Nodes[NodeIndex].ChildB;
536 Вызывает FreeNodeIndices.Add(ChildNodeIndex)
538 Цикл — for (int32 Index = 0; Index < UnusedLeaves.Num(); ++Index)
540   Если (UnusedLeaves[Index].NodeIndex == ChildNodeIndex)
542     Вызывает UnusedLeaves.RemoveAtSwap(Index)
543     Выходит из ближайшего цикла или switch — break;
548 Записывает в Nodes[NodeIndex].ChildA значение INDEX_NONE
549 Записывает в Nodes[NodeIndex].ChildB значение INDEX_NONE
```

<a id="sym-1388681"></a>

## FTextureReferenceReplacer::FTextureReferenceReplacer

Source/Runtime/Engine/Public/TextureReferenceResolver.h, строка 18 · function

```
FTextureReferenceReplacer::FTextureReferenceReplacer(UTexture * OriginalTexture)
```

AST · строки 18–29

```
20 Если (OriginalTexture)
22   Вызывает OriginalTexture->ReleaseResource()
23   Записывает в OriginalRef значение OriginalTexture->TextureReference.TextureReferenceRHI
25 Иначе
27   Записывает в OriginalRef значение nullptr
```

<a id="sym-1388682"></a>

## FTextureReferenceReplacer::Replace

Source/Runtime/Engine/Public/TextureReferenceResolver.h, строка 31 · function

```
void FTextureReferenceReplacer::Replace(UTexture * NewTexture)
```

AST · строки 31–37

```
33 Если (OriginalRef)
35   Записывает в NewTexture->TextureReference.TextureReferenceRHI значение OriginalRef
```

<a id="sym-1388683"></a>

## FTextureRenderTarget2DArrayResource::FTextureRenderTarget2DArrayResource

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 20 · function

```
FTextureRenderTarget2DArrayResource::FTextureRenderTarget2DArrayResource(const class UTextureRenderTarget2DArray * InOwner)
```

AST · строки 20–23

```
21 Инициализирует — : Owner(InOwner)
22 Пустое тело функции.
```

<a id="sym-1388684"></a>

## FTextureRenderTarget2DArrayResource::GetTextureRenderTarget2DArrayResource

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 28 · function

```
class:FTextureRenderTarget2DArrayResource * FTextureRenderTarget2DArrayResource::GetTextureRenderTarget2DArrayResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 28–31

```
30 Возвращает this
```

<a id="sym-1388685"></a>

## FTextureRenderTarget2DArrayResource::InitRHI

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 39 · prototype

```
void FTextureRenderTarget2DArrayResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357847)

Комментарий исходника

```
Initializes the dynamic RHI resource and/or RHI render target used by this resource.
Called when the resource is initialized, or when reseting all RHI resources.
Resources that need to initialize after a D3D device reset must implement this function.
This is only called by the rendering thread.
```

<a id="sym-1388686"></a>

## FTextureRenderTarget2DArrayResource::ReleaseRHI

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 47 · prototype

```
void FTextureRenderTarget2DArrayResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357848)

Комментарий исходника

```
Releases the dynamic RHI resource and/or RHI render target resources used by this resource.
Called when the resource is released, or when reseting all RHI resources.
Resources that need to release before a D3D device reset must implement this function.
This is only called by the rendering thread.
```

<a id="sym-1388687"></a>

## FTextureRenderTarget2DArrayResource::GetSizeX

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 54 · prototype

```
uint32 FTextureRenderTarget2DArrayResource::GetSizeX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357850)

Комментарий исходника

```
@return width of the target
```

<a id="sym-1388688"></a>

## FTextureRenderTarget2DArrayResource::GetSizeY

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 59 · prototype

```
uint32 FTextureRenderTarget2DArrayResource::GetSizeY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357851)

Комментарий исходника

```
@return height of the target
```

<a id="sym-1388689"></a>

## FTextureRenderTarget2DArrayResource::GetSizeXY

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 64 · prototype

```
FIntPoint FTextureRenderTarget2DArrayResource::GetSizeXY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357852)

Комментарий исходника

```
@return dimensions of the target
```

<a id="sym-1388690"></a>

## FTextureRenderTarget2DArrayResource::GetUnorderedAccessViewRHI

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 69 · function

```
FUnorderedAccessViewRHIRef FTextureRenderTarget2DArrayResource::GetUnorderedAccessViewRHI()
```

AST · строки 69–69

```
69 Возвращает UnorderedAccessViewRHI
```

<a id="sym-1388691"></a>

## FTextureRenderTarget2DArrayResource::GetDisplayGamma

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 76 · prototype

```
float FTextureRenderTarget2DArrayResource::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357854)

Комментарий исходника

```
Render target resource should be sampled in linear color space

@return display gamma expected for rendering to this render target
```

<a id="sym-1388692"></a>

## FTextureRenderTarget2DArrayResource::ReadPixels

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 89 · prototype

```
bool FTextureRenderTarget2DArrayResource::ReadPixels(TArray<FColor> & OutImageData,int32 InDepthSlice,FIntRect InRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1358.md#sym-1357855)

Комментарий исходника

```
Copy the texels of a single depth slice of the 2d array into an array.
@param OutImageData - float16 values will be stored in this array.
@param InDepthSlice - which depth slice to read.
@param InRect - Rectangle of texels to copy.
@return true if the read succeeded.
```

<a id="sym-1388693"></a>

## FTextureRenderTarget2DArrayResource::ReadPixels

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 99 · prototype

```
bool FTextureRenderTarget2DArrayResource::ReadPixels(TArray<FFloat16Color> & OutImageData,int32 InDepthSlice,FIntRect InRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1358.md#sym-1357856)

Комментарий исходника

```
Copy the texels of a single depth slice of the cube into an array.
@param OutImageData - float16 values will be stored in this array.
@param InDepthSlice - which depth slice to read.
@param InRect - Rectangle of texels to copy.
@return true if the read succeeded.
```

<a id="sym-1388694"></a>

## FTextureRenderTarget2DArrayResource::UpdateDeferredResource

Source/Runtime/Engine/Public/TextureRenderTarget2DArrayResource.h, строка 107 · prototype

```
void FTextureRenderTarget2DArrayResource::UpdateDeferredResource(FRHICommandListImmediate & RHICmdList,bool bClearRenderTarget=true)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357849)

Комментарий исходника

```
Updates (resolves) the render target texture.
Optionally clears each face of the render target to green.
This is only called by the rendering thread.
```

<a id="sym-1388695"></a>

## FTextureRenderTargetVolumeResource::FTextureRenderTargetVolumeResource

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 20 · function

```
FTextureRenderTargetVolumeResource::FTextureRenderTargetVolumeResource(const class UTextureRenderTargetVolume * InOwner)
```

AST · строки 20–23

```
21 Инициализирует — : Owner(InOwner)
22 Пустое тело функции.
```

<a id="sym-1388696"></a>

## FTextureRenderTargetVolumeResource::GetTextureRenderTargetVolumeResource

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 28 · function

```
class:FTextureRenderTargetVolumeResource * FTextureRenderTargetVolumeResource::GetTextureRenderTargetVolumeResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 28–31

```
30 Возвращает this
```

<a id="sym-1388697"></a>

## FTextureRenderTargetVolumeResource::InitRHI

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 39 · prototype

```
void FTextureRenderTargetVolumeResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357899)

Комментарий исходника

```
Initializes the dynamic RHI resource and/or RHI render target used by this resource.
Called when the resource is initialized, or when reseting all RHI resources.
Resources that need to initialize after a D3D device reset must implement this function.
This is only called by the rendering thread.
```

<a id="sym-1388698"></a>

## FTextureRenderTargetVolumeResource::ReleaseRHI

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 47 · prototype

```
void FTextureRenderTargetVolumeResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357900)

Комментарий исходника

```
Releases the dynamic RHI resource and/or RHI render target resources used by this resource.
Called when the resource is released, or when reseting all RHI resources.
Resources that need to release before a D3D device reset must implement this function.
This is only called by the rendering thread.
```

<a id="sym-1388699"></a>

## FTextureRenderTargetVolumeResource::GetSizeX

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 52 · prototype

```
uint32 FTextureRenderTargetVolumeResource::GetSizeX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357902)

Комментарий исходника

```
FTexture interface :
```

<a id="sym-1388700"></a>

## FTextureRenderTargetVolumeResource::GetSizeY

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 53 · prototype

```
uint32 FTextureRenderTargetVolumeResource::GetSizeY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357903)

<a id="sym-1388701"></a>

## FTextureRenderTargetVolumeResource::GetSizeZ

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 54 · prototype

```
uint32 FTextureRenderTargetVolumeResource::GetSizeZ() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357904)

<a id="sym-1388702"></a>

## FTextureRenderTargetVolumeResource::GetSizeXY

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 57 · prototype

```
FIntPoint FTextureRenderTargetVolumeResource::GetSizeXY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357905)

Комментарий исходника

```
FRenderTarget interface:
```

<a id="sym-1388703"></a>

## FTextureRenderTargetVolumeResource::GetUnorderedAccessViewRHI

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 62 · function

```
FUnorderedAccessViewRHIRef FTextureRenderTargetVolumeResource::GetUnorderedAccessViewRHI()
```

AST · строки 62–62

```
62 Возвращает UnorderedAccessViewRHI
```

<a id="sym-1388704"></a>

## FTextureRenderTargetVolumeResource::GetDisplayGamma

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 69 · prototype

```
float FTextureRenderTargetVolumeResource::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357907)

Комментарий исходника

```
Render target resource should be sampled in linear color space

@return display gamma expected for rendering to this render target
```

<a id="sym-1388705"></a>

## FTextureRenderTargetVolumeResource::ReadPixels

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 71 · prototype

```
bool FTextureRenderTargetVolumeResource::ReadPixels(TArray<FColor> & OutImageData,FReadSurfaceDataFlags InFlags=FReadSurfaceDataFlags (RCM_UNorm,CubeFace_MAX),FIntRect InSrcRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1358.md#sym-1357908)

<a id="sym-1388706"></a>

## FTextureRenderTargetVolumeResource::ReadFloat16Pixels

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 73 · prototype

```
bool FTextureRenderTargetVolumeResource::ReadFloat16Pixels(TArray<FFloat16Color> & OutImageData,FReadSurfaceDataFlags InFlags=FReadSurfaceDataFlags (RCM_UNorm,CubeFace_MAX),FIntRect InSrcRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1358.md#sym-1357909)

<a id="sym-1388707"></a>

## FTextureRenderTargetVolumeResource::ReadLinearColorPixels

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 75 · prototype

```
bool FTextureRenderTargetVolumeResource::ReadLinearColorPixels(TArray<FLinearColor> & OutImageData,FReadSurfaceDataFlags InFlags=FReadSurfaceDataFlags (RCM_UNorm,CubeFace_MAX),FIntRect InSrcRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1358.md#sym-1357911)

<a id="sym-1388708"></a>

## FTextureRenderTargetVolumeResource::ReadPixels

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 85 · prototype

```
bool FTextureRenderTargetVolumeResource::ReadPixels(TArray<FColor> & OutImageData,int32 InDepthSlice,FIntRect InRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1358.md#sym-1357912)

Комментарий исходника

```
Copy the texels of a single depth slice of the volume into an array.
@param OutImageData - float16 values will be stored in this array.
@param InDepthSlice - which depth slice to read.
@param InRect - Rectangle of texels to copy.
@return true if the read succeeded.
```

<a id="sym-1388709"></a>

## FTextureRenderTargetVolumeResource::ReadPixels

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 95 · prototype

```
bool FTextureRenderTargetVolumeResource::ReadPixels(TArray<FFloat16Color> & OutImageData,int32 InDepthSlice,FIntRect InRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1358.md#sym-1357913)

Комментарий исходника

```
Copy the texels of a single depth slice of the cube into an array.
@param OutImageData - float16 values will be stored in this array.
@param InDepthSlice - which depth slice to read.
@param InRect - Rectangle of texels to copy.
@return true if the read succeeded.
```

<a id="sym-1388710"></a>

## FTextureRenderTargetVolumeResource::UpdateDeferredResource

Source/Runtime/Engine/Public/TextureRenderTargetVolumeResource.h, строка 103 · prototype

```
void FTextureRenderTargetVolumeResource::UpdateDeferredResource(FRHICommandListImmediate & RHICmdList,bool bClearRenderTarget=true)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357901)

Комментарий исходника

```
Updates (resolves) the render target texture.
Optionally clears each face of the render target to green.
This is only called by the rendering thread.
```

<a id="sym-1388711"></a>

## FTexture2DMipMap::FTexture2DMipMap

Source/Runtime/Engine/Public/TextureResource.h, строка 60 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTexture2DMipMap::FTexture2DMipMap()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388712"></a>

## FTexture2DMipMap::FTexture2DMipMap

Source/Runtime/Engine/Public/TextureResource.h, строка 61 · function

```
FTexture2DMipMap::FTexture2DMipMap(uint32 InSizeX,uint32 InSizeY,uint32 InSizeZ=0)
```

AST · строки 61–68

```
62 Инициализирует — : SizeX((uint16)InSizeX), SizeY((uint16)InSizeY), SizeZ((uint16)InSizeZ)
64 Если (InSizeX > 0xFFFF || InSizeY > 0xFFFF || InSizeZ > 0xFFFF)
66   Вызывает LowLevelFatalError(TEXT("texture mip size doesn't fit in 16 bits! %ux%ux%u"), InSizeX, InSizeY, InSizeZ)
```

<a id="sym-1388713"></a>

## FTexture2DMipMap::FTexture2DMipMap

Source/Runtime/Engine/Public/TextureResource.h, строка 69 · prototype

```
FTexture2DMipMap::FTexture2DMipMap(FTexture2DMipMap &&)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388714"></a>

## FTexture2DMipMap::FTexture2DMipMap

Source/Runtime/Engine/Public/TextureResource.h, строка 70 · prototype

```
FTexture2DMipMap::FTexture2DMipMap(const FTexture2DMipMap &)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388715"></a>

## FTexture2DMipMap::operator =

Source/Runtime/Engine/Public/TextureResource.h, строка 71 · prototype

```
FTexture2DMipMap & FTexture2DMipMap::operator =(FTexture2DMipMap &&)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388716"></a>

## FTexture2DMipMap::operator =

Source/Runtime/Engine/Public/TextureResource.h, строка 72 · prototype

```
FTexture2DMipMap & FTexture2DMipMap::operator =(const FTexture2DMipMap &)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388717"></a>

## FTexture2DMipMap::~FTexture2DMipMap

Source/Runtime/Engine/Public/TextureResource.h, строка 73 · prototype

```
FTexture2DMipMap::~FTexture2DMipMap()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388718"></a>

## FTexture2DMipMap::Serialize

Source/Runtime/Engine/Public/TextureResource.h, строка 77 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FTexture2DMipMap::Serialize(FArchive & Ar,UObject * Owner,int32 MipIndex,bool bSerializeMipData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357277)

Комментарий исходника

```
Serialization.
```

<a id="sym-1388719"></a>

## FTexture2DMipMap::IsPagedToDerivedData

Source/Runtime/Engine/Public/TextureResource.h, строка 87 · function

```
bool FTexture2DMipMap::IsPagedToDerivedData() const
```

Возвращает результат DerivedData.HasData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает DerivedData.HasData()
```

<a id="sym-1388720"></a>

## FTexture2DMipMap::SetPagedToDerivedData

Source/Runtime/Engine/Public/TextureResource.h, строка 90 · function

```
void FTexture2DMipMap::SetPagedToDerivedData(bool InValue)
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-1388721"></a>

## FTexture2DMipMap::StoreInDerivedDataCache

Source/Runtime/Engine/Public/TextureResource.h, строка 95 · prototype

```
int64 FTexture2DMipMap::StoreInDerivedDataCache(FStringView Key,FStringView Name,bool bReplaceExisting)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357278)

Комментарий исходника

```
Place mip-map data in the derived data cache associated with the provided key.
```

<a id="sym-1388722"></a>

## FTextureResource::FTextureResource

Source/Runtime/Engine/Public/TextureResource.h, строка 106 · function

```
FTextureResource::FTextureResource()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1388723"></a>

## FTextureResource::~FTextureResource

Source/Runtime/Engine/Public/TextureResource.h, строка 107 · prototype

```
FTextureResource::~FTextureResource()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388724"></a>

## FTextureResource::IsProxy

Source/Runtime/Engine/Public/TextureResource.h, строка 112 · function

```
bool FTextureResource::IsProxy() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-1388725"></a>

## FTextureResource::GetTexture2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 115 · function

```
FTexture2DResource * FTextureResource::GetTexture2DResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 115–115

```
115 Возвращает nullptr
```

<a id="sym-1388726"></a>

## FTextureResource::GetTexture3DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 116 · function

```
FTexture3DResource * FTextureResource::GetTexture3DResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 116–116

```
116 Возвращает nullptr
```

<a id="sym-1388727"></a>

## FTextureResource::GetTexture2DArrayResource

Source/Runtime/Engine/Public/TextureResource.h, строка 117 · function

```
FTexture2DArrayResource * FTextureResource::GetTexture2DArrayResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 117–117

```
117 Возвращает nullptr
```

<a id="sym-1388728"></a>

## FTextureResource::GetStreamableTextureResource

Source/Runtime/Engine/Public/TextureResource.h, строка 118 · function

```
FStreamableTextureResource * FTextureResource::GetStreamableTextureResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 118–118

```
118 Возвращает nullptr
```

<a id="sym-1388729"></a>

## FTextureResource::GetVirtualTexture2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 119 · function

```
FVirtualTexture2DResource * FTextureResource::GetVirtualTexture2DResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 119–119

```
119 Возвращает nullptr
```

<a id="sym-1388730"></a>

## FTextureResource::GetTexture2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 121 · function

```
const FTexture2DResource * FTextureResource::GetTexture2DResource() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 121–121

```
121 Возвращает nullptr
```

<a id="sym-1388731"></a>

## FTextureResource::GetTexture3DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 122 · function

```
const FTexture3DResource * FTextureResource::GetTexture3DResource() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 122–122

```
122 Возвращает nullptr
```

<a id="sym-1388732"></a>

## FTextureResource::GetTexture2DArrayResource

Source/Runtime/Engine/Public/TextureResource.h, строка 123 · function

```
const FTexture2DArrayResource * FTextureResource::GetTexture2DArrayResource() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 123–123

```
123 Возвращает nullptr
```

<a id="sym-1388733"></a>

## FTextureResource::GetStreamableTextureResource

Source/Runtime/Engine/Public/TextureResource.h, строка 124 · function

```
const FStreamableTextureResource * FTextureResource::GetStreamableTextureResource() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 124–124

```
124 Возвращает nullptr
```

<a id="sym-1388734"></a>

## FTextureResource::GetVirtualTexture2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 125 · function

```
const FVirtualTexture2DResource * FTextureResource::GetVirtualTexture2DResource() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 125–125

```
125 Возвращает nullptr
```

<a id="sym-1388735"></a>

## FTextureResource::GetCurrentMipCount

Source/Runtime/Engine/Public/TextureResource.h, строка 128 · function

```
int32 FTextureResource::GetCurrentMipCount() const
```

AST · строки 128–131

```
130 Возвращает TextureRHI.IsValid() ? TextureRHI->GetNumMips() : 0
```

<a id="sym-1388736"></a>

## FTextureResource::IsTextureRHIPartiallyResident

Source/Runtime/Engine/Public/TextureResource.h, строка 133 · function

```
bool FTextureResource::IsTextureRHIPartiallyResident() const
```

AST · строки 133–136

```
135 Возвращает TextureRHI.IsValid() && !!(TextureRHI->GetFlags() & TexCreate_Virtual)
```

<a id="sym-1388737"></a>

## FTextureResource::GetTexture2DRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 138 · function

```
FRHITexture * FTextureResource::GetTexture2DRHI() const
```

AST · строки 138–141

```
140 Возвращает TextureRHI.IsValid() ? TextureRHI->GetTexture2D() : nullptr
```

<a id="sym-1388738"></a>

## FTextureResource::GetTexture3DRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 143 · function

```
FRHITexture * FTextureResource::GetTexture3DRHI() const
```

AST · строки 143–146

```
145 Возвращает TextureRHI.IsValid() ? TextureRHI->GetTexture3D() : nullptr
```

<a id="sym-1388739"></a>

## FTextureResource::GetTexture2DArrayRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 148 · function

```
FRHITexture * FTextureResource::GetTexture2DArrayRHI() const
```

AST · строки 148–151

```
150 Возвращает TextureRHI.IsValid() ? TextureRHI->GetTexture2DArray() : nullptr
```

<a id="sym-1388740"></a>

## FTextureResource::SetTextureReference

Source/Runtime/Engine/Public/TextureResource.h, строка 153 · function

```
void FTextureResource::SetTextureReference(FRHITextureReference * TextureReference)
```

Выполняет присваивание TextureReferenceRHI из TextureReference. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в TextureReferenceRHI значение TextureReference
```

<a id="sym-1388741"></a>

## FTextureResource::GetTextureReference

Source/Runtime/Engine/Public/TextureResource.h, строка 158 · function

```
FRHITextureReference * FTextureResource::GetTextureReference() const
```

AST · строки 158–161

```
160 Возвращает TextureReferenceRHI
```

<a id="sym-1388742"></a>

## FVirtualTexture2DResource::FVirtualTexture2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 177 · prototype

```
FVirtualTexture2DResource::FVirtualTexture2DResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357334)

<a id="sym-1388743"></a>

## FVirtualTexture2DResource::FVirtualTexture2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 178 · prototype

```
FVirtualTexture2DResource::FVirtualTexture2DResource(const UTexture2D * InOwner,struct FVirtualTextureBuiltData * InVTData,int32 FirstMipToUse)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357335)

<a id="sym-1388744"></a>

## FVirtualTexture2DResource::~FVirtualTexture2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 179 · prototype

```
FVirtualTexture2DResource::~FVirtualTexture2DResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357336)

<a id="sym-1388745"></a>

## FVirtualTexture2DResource::InitRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 181 · prototype

```
void FVirtualTexture2DResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357337)

<a id="sym-1388746"></a>

## FVirtualTexture2DResource::ReleaseRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 182 · prototype

```
void FVirtualTexture2DResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357339)

<a id="sym-1388747"></a>

## FVirtualTexture2DResource::GetVirtualTexture2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 185 · function

```
FVirtualTexture2DResource * FVirtualTexture2DResource::GetVirtualTexture2DResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 185–185

```
185 Возвращает this
```

<a id="sym-1388748"></a>

## FVirtualTexture2DResource::GetVirtualTexture2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 187 · function

```
const FVirtualTexture2DResource * FVirtualTexture2DResource::GetVirtualTexture2DResource() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 187–187

```
187 Возвращает this
```

<a id="sym-1388749"></a>

## FVirtualTexture2DResource::InitializeEditorResources

Source/Runtime/Engine/Public/TextureResource.h, строка 190 · prototype

```
void FVirtualTexture2DResource::InitializeEditorResources(FRHICommandListBase & RHICmdList,IVirtualTexture * InVirtualTexture)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357338)

<a id="sym-1388750"></a>

## FVirtualTexture2DResource::GetSizeX

Source/Runtime/Engine/Public/TextureResource.h, строка 193 · prototype

```
uint32 FVirtualTexture2DResource::GetSizeX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357342)

<a id="sym-1388751"></a>

## FVirtualTexture2DResource::GetSizeY

Source/Runtime/Engine/Public/TextureResource.h, строка 194 · prototype

```
uint32 FVirtualTexture2DResource::GetSizeY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357343)

<a id="sym-1388752"></a>

## FVirtualTexture2DResource::GetProducerHandle

Source/Runtime/Engine/Public/TextureResource.h, строка 196 · function

```
const FVirtualTextureProducerHandle & FVirtualTexture2DResource::GetProducerHandle() const
```

Границы Ctags · строки 196–196

```
196 Возвращает ProducerHandle
```

<a id="sym-1388753"></a>

## FVirtualTexture2DResource::GetAllocatedVT

Source/Runtime/Engine/Public/TextureResource.h, строка 206 · function

```
class:IAllocatedVirtualTexture * FVirtualTexture2DResource::GetAllocatedVT() const
```

AST · строки 206–206

```
206 Возвращает AllocatedVT
```

<a id="sym-1388754"></a>

## FVirtualTexture2DResource::AcquireAllocatedVT

Source/Runtime/Engine/Public/TextureResource.h, строка 207 · prototype

```
class:IAllocatedVirtualTexture * FVirtualTexture2DResource::AcquireAllocatedVT()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357340)

<a id="sym-1388755"></a>

## FVirtualTexture2DResource::ReleaseAllocatedVT

Source/Runtime/Engine/Public/TextureResource.h, строка 208 · prototype

```
void FVirtualTexture2DResource::ReleaseAllocatedVT()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357341)

<a id="sym-1388756"></a>

## FVirtualTexture2DResource::GetFormat

Source/Runtime/Engine/Public/TextureResource.h, строка 210 · prototype

```
EPixelFormat FVirtualTexture2DResource::GetFormat(uint32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357344)

<a id="sym-1388757"></a>

## FVirtualTexture2DResource::GetSizeInBlocks

Source/Runtime/Engine/Public/TextureResource.h, строка 211 · prototype

```
FIntPoint FVirtualTexture2DResource::GetSizeInBlocks() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357345)

<a id="sym-1388758"></a>

## FVirtualTexture2DResource::GetNumTilesX

Source/Runtime/Engine/Public/TextureResource.h, строка 212 · prototype

```
uint32 FVirtualTexture2DResource::GetNumTilesX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357346)

<a id="sym-1388759"></a>

## FVirtualTexture2DResource::GetNumTilesY

Source/Runtime/Engine/Public/TextureResource.h, строка 213 · prototype

```
uint32 FVirtualTexture2DResource::GetNumTilesY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357347)

<a id="sym-1388760"></a>

## FVirtualTexture2DResource::GetNumMips

Source/Runtime/Engine/Public/TextureResource.h, строка 214 · prototype

```
uint32 FVirtualTexture2DResource::GetNumMips() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357349)

<a id="sym-1388761"></a>

## FVirtualTexture2DResource::GetNumLayers

Source/Runtime/Engine/Public/TextureResource.h, строка 215 · prototype

```
uint32 FVirtualTexture2DResource::GetNumLayers() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357350)

<a id="sym-1388762"></a>

## FVirtualTexture2DResource::GetTileSize

Source/Runtime/Engine/Public/TextureResource.h, строка 216 · prototype

```
uint32 FVirtualTexture2DResource::GetTileSize() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357351)

<a id="sym-1388763"></a>

## FVirtualTexture2DResource::GetBorderSize

Source/Runtime/Engine/Public/TextureResource.h, строка 217 · prototype

```
uint32 FVirtualTexture2DResource::GetBorderSize() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357348)

<a id="sym-1388764"></a>

## FVirtualTexture2DResource::GetAllocatedvAddress

Source/Runtime/Engine/Public/TextureResource.h, строка 218 · prototype

```
uint32 FVirtualTexture2DResource::GetAllocatedvAddress() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357352)

<a id="sym-1388765"></a>

## FVirtualTexture2DResource::GetPhysicalTextureSize

Source/Runtime/Engine/Public/TextureResource.h, строка 220 · prototype

```
FIntPoint FVirtualTexture2DResource::GetPhysicalTextureSize(uint32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357353)

<a id="sym-1388766"></a>

## FTexture2DDynamicResource::FTexture2DDynamicResource

Source/Runtime/Engine/Public/TextureResource.h, строка 253 · prototype

```
FTexture2DDynamicResource::FTexture2DDynamicResource(class UTexture2DDynamic * InOwner)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357359)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1388767"></a>

## FTexture2DDynamicResource::GetSizeX

Source/Runtime/Engine/Public/TextureResource.h, строка 256 · prototype

```
uint32 FTexture2DDynamicResource::GetSizeX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357360)

Комментарий исходника

```
Returns the width of the texture in pixels.
```

<a id="sym-1388768"></a>

## FTexture2DDynamicResource::GetSizeY

Source/Runtime/Engine/Public/TextureResource.h, строка 259 · prototype

```
uint32 FTexture2DDynamicResource::GetSizeY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357361)

Комментарий исходника

```
Returns the height of the texture in pixels.
```

<a id="sym-1388769"></a>

## FTexture2DDynamicResource::InitRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 262 · prototype

```
void FTexture2DDynamicResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357362)

Комментарий исходника

```
Called when the resource is initialized. This is only called by the rendering thread.
```

<a id="sym-1388770"></a>

## FTexture2DDynamicResource::ReleaseRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 265 · prototype

```
void FTexture2DDynamicResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357363)

Комментарий исходника

```
Called when the resource is released. This is only called by the rendering thread.
```

<a id="sym-1388771"></a>

## FTexture2DDynamicResource::GetTexture2DRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 268 · prototype

```
FTextureRHIRef FTexture2DDynamicResource::GetTexture2DRHI()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357364)

Комментарий исходника

```
Returns the Texture2DRHI, which can be used for locking/unlocking the mips.
```

<a id="sym-1388772"></a>

## FTexture2DDynamicResource::WriteRawToTexture_RenderThread

Source/Runtime/Engine/Public/TextureResource.h, строка 271 · prototype

```
void FTexture2DDynamicResource::WriteRawToTexture_RenderThread(TArrayView64<const uint8> RawData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357365)

<a id="sym-1388773"></a>

## FDeferredUpdateResource::FDeferredUpdateResource

Source/Runtime/Engine/Public/TextureResource.h, строка 292 · function

```
FDeferredUpdateResource::FDeferredUpdateResource()
```

AST · строки 292–295

```
293 Инициализирует — : UpdateListLink(NULL) , bOnlyUpdateOnce(false)
295 Пустое тело функции.
```

<a id="sym-1388774"></a>

## FDeferredUpdateResource::UpdateResources

Source/Runtime/Engine/Public/TextureResource.h, строка 303 · prototype

```
void FDeferredUpdateResource::UpdateResources(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357788)

Комментарий исходника

```
Iterate over the global list of resources that need to
be updated and call UpdateResource on each one.
```

<a id="sym-1388775"></a>

## FDeferredUpdateResource::FlushDeferredResourceUpdate

Source/Runtime/Engine/Public/TextureResource.h, строка 308 · prototype

```
void FDeferredUpdateResource::FlushDeferredResourceUpdate(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357789)

Комментарий исходника

```
Performs a deferred resource update on this resource if it exists in the UpdateList.
```

<a id="sym-1388776"></a>

## FDeferredUpdateResource::ResetNeedsUpdate

Source/Runtime/Engine/Public/TextureResource.h, строка 313 · function

```
void FDeferredUpdateResource::ResetNeedsUpdate()
```

Выполняет присваивание bNeedsUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–316

```
315 Записывает в bNeedsUpdate значение true
```

<a id="sym-1388777"></a>

## FDeferredUpdateResource::IsUpdateNeeded

Source/Runtime/Engine/Public/TextureResource.h, строка 318 · function

```
bool FDeferredUpdateResource::IsUpdateNeeded()
```

AST · строки 318–321

```
320 Возвращает bNeedsUpdate
```

<a id="sym-1388778"></a>

## FDeferredUpdateResource::ResetSceneTextureExtentsHistory

Source/Runtime/Engine/Public/TextureResource.h, строка 323 · prototype

```
void FDeferredUpdateResource::ResetSceneTextureExtentsHistory()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357792)

<a id="sym-1388779"></a>

## FDeferredUpdateResource::UpdateDeferredResource

Source/Runtime/Engine/Public/TextureResource.h, строка 331 · prototype

```
void FDeferredUpdateResource::UpdateDeferredResource(FRHICommandListImmediate & RHICmdList,bool bClearRenderTarget=true)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388780"></a>

## FDeferredUpdateResource::AddToDeferredUpdateList

Source/Runtime/Engine/Public/TextureResource.h, строка 337 · prototype

```
void FDeferredUpdateResource::AddToDeferredUpdateList(bool OnlyUpdateOnce)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357790)

Комментарий исходника

```
Add this resource to deferred update list
@param OnlyUpdateOnce - flag this resource for a single update if true
```

<a id="sym-1388781"></a>

## FDeferredUpdateResource::RemoveFromDeferredUpdateList

Source/Runtime/Engine/Public/TextureResource.h, строка 342 · prototype

```
void FDeferredUpdateResource::RemoveFromDeferredUpdateList()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357791)

Комментарий исходника

```
Remove this resource from deferred update list
```

<a id="sym-1388782"></a>

## FDeferredUpdateResource::GetUpdateList

Source/Runtime/Engine/Public/TextureResource.h, строка 350 · prototype

```
TLinkedList<FDeferredUpdateResource * > * & FDeferredUpdateResource::GetUpdateList()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357787)

Комментарий исходника

```
Resources can be added to this list if they need a deferred update during scene rendering.
@return global list of resource that need to be updated.
```

<a id="sym-1388783"></a>

## FTextureRenderTargetResource::FTextureRenderTargetResource

Source/Runtime/Engine/Public/TextureResource.h, строка 368 · function

```
FTextureRenderTargetResource::FTextureRenderTargetResource()
```

AST · строки 368–369

```
369 Пустое тело функции.
```

<a id="sym-1388784"></a>

## FTextureRenderTargetResource::IsSupportedFormat

Source/Runtime/Engine/Public/TextureResource.h, строка 375 · prototype

```
bool FTextureRenderTargetResource::IsSupportedFormat(EPixelFormat Format)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357783)

Комментарий исходника

```
Return true if a render target of the given format is allowed
for creation
```

<a id="sym-1388785"></a>

## FTextureRenderTargetResource::GetShaderResourceTexture

Source/Runtime/Engine/Public/TextureResource.h, строка 378 · prototype

```
const FTextureRHIRef & FTextureRenderTargetResource::GetShaderResourceTexture() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357784)

Комментарий исходника

```
FRenderTarget implementation
```

<a id="sym-1388786"></a>

## FTextureRenderTargetResource::GetTextureRenderTarget2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 382 · function

```
class:FTextureRenderTarget2DResource * FTextureRenderTargetResource::GetTextureRenderTarget2DResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 382–382

```
382 Возвращает nullptr
```

<a id="sym-1388787"></a>

## FTextureRenderTargetResource::GetTextureRenderTarget2DArrayResource

Source/Runtime/Engine/Public/TextureResource.h, строка 383 · function

```
class:FTextureRenderTarget2DArrayResource * FTextureRenderTargetResource::GetTextureRenderTarget2DArrayResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 383–383

```
383 Возвращает nullptr
```

<a id="sym-1388788"></a>

## FTextureRenderTargetResource::GetTextureRenderTargetVolumeResource

Source/Runtime/Engine/Public/TextureResource.h, строка 384 · function

```
class:FTextureRenderTargetVolumeResource * FTextureRenderTargetResource::GetTextureRenderTargetVolumeResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 384–384

```
384 Возвращает nullptr
```

<a id="sym-1388789"></a>

## FTextureRenderTargetResource::GetTextureRenderTargetCubeResource

Source/Runtime/Engine/Public/TextureResource.h, строка 385 · function

```
class:FTextureRenderTargetCubeResource * FTextureRenderTargetResource::GetTextureRenderTargetCubeResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 385–385

```
385 Возвращает nullptr
```

<a id="sym-1388790"></a>

## FTextureRenderTargetResource::ClampSize

Source/Runtime/Engine/Public/TextureResource.h, строка 387 · function

```
void FTextureRenderTargetResource::ClampSize(int32 SizeX,int32 SizeY)
```

AST · строки 387–387

```
387 Пустое тело функции.
```

<a id="sym-1388791"></a>

## FTextureRenderTargetResource::GetSizeX

Source/Runtime/Engine/Public/TextureResource.h, строка 391 · prototype

```
uint32 FTextureRenderTargetResource::GetSizeX() const
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388792"></a>

## FTextureRenderTargetResource::GetSizeY

Source/Runtime/Engine/Public/TextureResource.h, строка 392 · prototype

```
uint32 FTextureRenderTargetResource::GetSizeY() const
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388793"></a>

## FTextureRenderTargetResource::GetDisplayGamma

Source/Runtime/Engine/Public/TextureResource.h, строка 402 · prototype

```
float FTextureRenderTargetResource::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357786)

Комментарий исходника

```
Render target resource should be sampled in linear color space

@return display gamma expected for rendering to this render target
```

<a id="sym-1388794"></a>

## FTextureRenderTargetResource::GetGPUMask

Source/Runtime/Engine/Public/TextureResource.h, строка 404 · function

```
FRHIGPUMask FTextureRenderTargetResource::GetGPUMask(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 404–407

```
406 Возвращает GPUMask & ActiveGPUMask
```

<a id="sym-1388795"></a>

## FTextureRenderTargetResource::SetActiveGPUMask

Source/Runtime/Engine/Public/TextureResource.h, строка 410 · function

```
void FTextureRenderTargetResource::SetActiveGPUMask(FRHIGPUMask InGPUMask)
```

AST · строки 410–415

```
412 Вызывает check(IsInRenderingThread())
413 Вызывает check(GPUMask.ContainsAll(InGPUMask))
414 Записывает в ActiveGPUMask значение InGPUMask
```

<a id="sym-1388796"></a>

## FTextureRenderTargetResource::SetGPUMask

Source/Runtime/Engine/Public/TextureResource.h, строка 418 · function

```
void FTextureRenderTargetResource::SetGPUMask(FRHIGPUMask InGPUMask)
```

AST · строки 418–422

```
420 Вызывает check(IsInRenderingThread())
421 Записывает в ActiveGPUMask значение GPUMask = InGPUMask
```

<a id="sym-1388797"></a>

## FTextureRenderTarget2DResource::FTextureRenderTarget2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 440 · prototype

```
FTextureRenderTarget2DResource::FTextureRenderTarget2DResource(const class UTextureRenderTarget2D * InOwner)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357818)

Комментарий исходника

```
Constructor
@param InOwner - 2d texture object to create a resource for
```

<a id="sym-1388798"></a>

## FTextureRenderTarget2DResource::~FTextureRenderTarget2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 441 · prototype

```
FTextureRenderTarget2DResource::~FTextureRenderTarget2DResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357819)

<a id="sym-1388799"></a>

## FTextureRenderTarget2DResource::GetClearColor

Source/Runtime/Engine/Public/TextureResource.h, строка 443 · function

```
FLinearColor FTextureRenderTarget2DResource::GetClearColor()
```

AST · строки 443–446

```
445 Возвращает ClearColor
```

<a id="sym-1388800"></a>

## FTextureRenderTarget2DResource::GetFormat

Source/Runtime/Engine/Public/TextureResource.h, строка 448 · function

```
EPixelFormat FTextureRenderTarget2DResource::GetFormat() const
```

AST · строки 448–451

```
450 Возвращает Format
```

<a id="sym-1388801"></a>

## FTextureRenderTarget2DResource::GetCreateFlags

Source/Runtime/Engine/Public/TextureResource.h, строка 453 · prototype

```
ETextureCreateFlags FTextureRenderTarget2DResource::GetCreateFlags()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357821)

<a id="sym-1388802"></a>

## FTextureRenderTarget2DResource::GetTextureRenderTarget2DResource

Source/Runtime/Engine/Public/TextureResource.h, строка 460 · function

```
class:FTextureRenderTarget2DResource * FTextureRenderTarget2DResource::GetTextureRenderTarget2DResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 460–463

```
462 Возвращает this
```

<a id="sym-1388803"></a>

## FTextureRenderTarget2DResource::ClampSize

Source/Runtime/Engine/Public/TextureResource.h, строка 471 · prototype

```
void FTextureRenderTarget2DResource::ClampSize(int32 SizeX,int32 SizeY)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357820)

Комментарий исходника

```
Clamp size of the render target resource to max values

@param MaxSizeX max allowed width
@param MaxSizeY max allowed height
```

<a id="sym-1388804"></a>

## FTextureRenderTarget2DResource::InitRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 481 · prototype

```
void FTextureRenderTarget2DResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357822)

Комментарий исходника

```
Initializes the dynamic RHI resource and/or RHI render target used by this resource.
Called when the resource is initialized, or when reseting all RHI resources.
Resources that need to initialize after a D3D device reset must implement this function.
This is only called by the rendering thread.
```

<a id="sym-1388805"></a>

## FTextureRenderTarget2DResource::ReleaseRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 489 · prototype

```
void FTextureRenderTarget2DResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357823)

Комментарий исходника

```
Releases the dynamic RHI resource and/or RHI render target resources used by this resource.
Called when the resource is released, or when reseting all RHI resources.
Resources that need to release before a D3D device reset must implement this function.
This is only called by the rendering thread.
```

<a id="sym-1388806"></a>

## FTextureRenderTarget2DResource::GetSizeX

Source/Runtime/Engine/Public/TextureResource.h, строка 497 · prototype

```
uint32 FTextureRenderTarget2DResource::GetSizeX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357826)

Комментарий исходника

```
@return width of the target
```

<a id="sym-1388807"></a>

## FTextureRenderTarget2DResource::GetSizeY

Source/Runtime/Engine/Public/TextureResource.h, строка 502 · prototype

```
uint32 FTextureRenderTarget2DResource::GetSizeY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357827)

Комментарий исходника

```
@return height of the target
```

<a id="sym-1388808"></a>

## FTextureRenderTarget2DResource::GetSizeXY

Source/Runtime/Engine/Public/TextureResource.h, строка 507 · prototype

```
FIntPoint FTextureRenderTarget2DResource::GetSizeXY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357828)

Комментарий исходника

```
@return dimensions of the target
```

<a id="sym-1388809"></a>

## FTextureRenderTarget2DResource::GetDisplayGamma

Source/Runtime/Engine/Public/TextureResource.h, строка 514 · prototype

```
float FTextureRenderTarget2DResource::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357830)

Комментарий исходника

```
Render target resource should be sampled in linear color space

@return display gamma expected for rendering to this render target
```

<a id="sym-1388810"></a>

## FTextureRenderTarget2DResource::GetUnorderedAccessViewRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 519 · function

```
FUnorderedAccessViewRHIRef FTextureRenderTarget2DResource::GetUnorderedAccessViewRHI()
```

AST · строки 519–519

```
519 Возвращает UnorderedAccessViewRHI
```

<a id="sym-1388811"></a>

## FTextureRenderTarget2DResource::UpdateDeferredResource

Source/Runtime/Engine/Public/TextureResource.h, строка 528 · prototype

```
void FTextureRenderTarget2DResource::UpdateDeferredResource(FRHICommandListImmediate & RHICmdList,bool bClearRenderTarget=true)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357824)

<a id="sym-1388812"></a>

## FTextureRenderTarget2DResource::Resize

Source/Runtime/Engine/Public/TextureResource.h, строка 529 · prototype

```
void FTextureRenderTarget2DResource::Resize(int32 NewSizeX,int32 NewSizeY,int32 NewNumMips)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357825)

<a id="sym-1388813"></a>

## FTextureRenderTarget2DResource::Resize

Source/Runtime/Engine/Public/TextureResource.h, строка 534 · function

```
void FTextureRenderTarget2DResource::Resize(FRHICommandListBase & RHICmdList,int32 NewSizeX,int32 NewSizeY,bool bAutoGenerateMips)
```

AST · строки 534–544

```
536 Объявляет — int32 NewNumMips = bAutoGenerateMips ? FMath::FloorLog2(FMath::Max(NewSizeX, NewSizeY)) + 1 : 1;
537 Если (TargetSizeX != NewSizeX || TargetSizeY != NewSizeY || TargetNumMips != NewNumMips)
539   Записывает в TargetSizeX значение NewSizeX
540   Записывает в TargetSizeY значение NewSizeY
541   Записывает в TargetNumMips значение NewNumMips
542   Вызывает UpdateRHI(RHICmdList)
```

<a id="sym-1388814"></a>

## FTextureRenderTargetCubeResource::FTextureRenderTargetCubeResource

Source/Runtime/Engine/Public/TextureResource.h, строка 573 · function

```
FTextureRenderTargetCubeResource::FTextureRenderTargetCubeResource(const class UTextureRenderTargetCube * InOwner)
```

AST · строки 573–576

```
574 Инициализирует — : Owner(InOwner)
575 Пустое тело функции.
```

<a id="sym-1388815"></a>

## FTextureRenderTargetCubeResource::GetTextureRenderTargetCubeResource

Source/Runtime/Engine/Public/TextureResource.h, строка 581 · function

```
class:FTextureRenderTargetCubeResource * FTextureRenderTargetCubeResource::GetTextureRenderTargetCubeResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 581–584

```
583 Возвращает this
```

<a id="sym-1388816"></a>

## FTextureRenderTargetCubeResource::InitRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 592 · prototype

```
void FTextureRenderTargetCubeResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357873)

Комментарий исходника

```
Initializes the dynamic RHI resource and/or RHI render target used by this resource.
Called when the resource is initialized, or when reseting all RHI resources.
Resources that need to initialize after a D3D device reset must implement this function.
This is only called by the rendering thread.
```

<a id="sym-1388817"></a>

## FTextureRenderTargetCubeResource::ReleaseRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 600 · prototype

```
void FTextureRenderTargetCubeResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357874)

Комментарий исходника

```
Releases the dynamic RHI resource and/or RHI render target resources used by this resource.
Called when the resource is released, or when reseting all RHI resources.
Resources that need to release before a D3D device reset must implement this function.
This is only called by the rendering thread.
```

<a id="sym-1388818"></a>

## FTextureRenderTargetCubeResource::GetSizeX

Source/Runtime/Engine/Public/TextureResource.h, строка 607 · prototype

```
uint32 FTextureRenderTargetCubeResource::GetSizeX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357876)

Комментарий исходника

```
@return width of the target
```

<a id="sym-1388819"></a>

## FTextureRenderTargetCubeResource::GetSizeY

Source/Runtime/Engine/Public/TextureResource.h, строка 612 · prototype

```
uint32 FTextureRenderTargetCubeResource::GetSizeY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357877)

Комментарий исходника

```
@return height of the target
```

<a id="sym-1388820"></a>

## FTextureRenderTargetCubeResource::GetSizeXY

Source/Runtime/Engine/Public/TextureResource.h, строка 617 · prototype

```
FIntPoint FTextureRenderTargetCubeResource::GetSizeXY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357878)

Комментарий исходника

```
@return dimensions of the target
```

<a id="sym-1388821"></a>

## FTextureRenderTargetCubeResource::GetUnorderedAccessViewRHI

Source/Runtime/Engine/Public/TextureResource.h, строка 622 · function

```
FUnorderedAccessViewRHIRef FTextureRenderTargetCubeResource::GetUnorderedAccessViewRHI()
```

AST · строки 622–622

```
622 Возвращает UnorderedAccessViewRHI
```

<a id="sym-1388822"></a>

## FTextureRenderTargetCubeResource::GetDisplayGamma

Source/Runtime/Engine/Public/TextureResource.h, строка 629 · prototype

```
float FTextureRenderTargetCubeResource::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357880)

Комментарий исходника

```
Render target resource should be sampled in linear color space

@return display gamma expected for rendering to this render target
```

<a id="sym-1388823"></a>

## FTextureRenderTargetCubeResource::ReadPixels

Source/Runtime/Engine/Public/TextureResource.h, строка 639 · prototype

```
bool FTextureRenderTargetCubeResource::ReadPixels(TArray<FColor> & OutImageData,FReadSurfaceDataFlags InFlags,FIntRect InRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1358.md#sym-1357881)

Комментарий исходника

```
Copy the texels of a single face of the cube into an array.
@param OutImageData - float16 values will be stored in this array.
@param InFlags - read flags. ensure cubeface member has been set.
@param InRect - Rectangle of texels to copy.
@return true if the read succeeded.
```

<a id="sym-1388824"></a>

## FTextureRenderTargetCubeResource::ReadPixels

Source/Runtime/Engine/Public/TextureResource.h, строка 649 · prototype

```
bool FTextureRenderTargetCubeResource::ReadPixels(TArray<FFloat16Color> & OutImageData,FReadSurfaceDataFlags InFlags,FIntRect InRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1358.md#sym-1357882)

Комментарий исходника

```
Copy the texels of a single face of the cube into an array.
@param OutImageData - float16 values will be stored in this array.
@param InFlags - read flags. ensure cubeface member has been set.
@param InRect - Rectangle of texels to copy.
@return true if the read succeeded.
```

<a id="sym-1388825"></a>

## FTextureRenderTargetCubeResource::UpdateDeferredResource

Source/Runtime/Engine/Public/TextureResource.h, строка 658 · prototype

```
void FTextureRenderTargetCubeResource::UpdateDeferredResource(FRHICommandListImmediate & RHICmdList,bool bClearRenderTarget=true)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357875)

<a id="sym-1388826"></a>

## GetDefaultTextureFormatName

Source/Runtime/Engine/Public/TextureResource.h, строка 686 · prototype

```
FName GetDefaultTextureFormatName(const class ITargetPlatform * TargetPlatform,const class UTexture * Texture,int32 LayerIndex,bool bSupportCompressedVolumeTexture,int32 Unused_BlockSize,bool bSupportFilteredFloat32Textures)
```

Комментарий исходника

```
Gets the name of a format for the given LayerIndex
```

<a id="sym-1388827"></a>

## GetDefaultTextureFormatName

Source/Runtime/Engine/Public/TextureResource.h, строка 687 · prototype

```
FName GetDefaultTextureFormatName(const class ITargetPlatformSettings * TargetPlatformSettings,const class ITargetPlatformControls * TargetPlatformControls,const class UTexture * Texture,int32 LayerIndex,bool bSupportCompressedVolumeTexture,int32 Unused_BlockSize,bool bSupportFilteredFloat32Textures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1388828"></a>

## GetDefaultTextureFormatNamePerLayer

Source/Runtime/Engine/Public/TextureResource.h, строка 690 · prototype

```
void GetDefaultTextureFormatNamePerLayer(TArray<FName> & OutFormatNames,const class ITargetPlatform * TargetPlatform,const class UTexture * Texture,bool bSupportCompressedVolumeTexture,int32 Unused_BlockSize,bool bSupportFilteredFloat32Textures)
```

Комментарий исходника

```
Gets an array of format names for each layer in the texture
```

<a id="sym-1388829"></a>

## GetDefaultTextureFormatNamePerLayer

Source/Runtime/Engine/Public/TextureResource.h, строка 691 · prototype

```
void GetDefaultTextureFormatNamePerLayer(TArray<FName> & OutFormatNames,const class ITargetPlatformSettings * TargetPlatformSettings,const class ITargetPlatformControls * TargetPlatformControls,const class UTexture * Texture,bool bSupportCompressedVolumeTexture,int32 Unused_BlockSize,bool bSupportFilteredFloat32Textures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1388830"></a>

## GetAllDefaultTextureFormats

Source/Runtime/Engine/Public/TextureResource.h, строка 694 · prototype

```
void GetAllDefaultTextureFormats(const class ITargetPlatform * TargetPlatform,TArray<FName> & OutFormats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1388831"></a>

## GetAllDefaultTextureFormats

Source/Runtime/Engine/Public/TextureResource.h, строка 697 · prototype

```
void GetAllDefaultTextureFormats(const class ITargetPlatformSettings * TargetPlatformSettings,TArray<FName> & OutFormats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1388832"></a>

## FTickTaskManagerInterface::~FTickTaskManagerInterface

Source/Runtime/Engine/Public/TickTaskManagerInterface.h, строка 23 · prototype

```
FTickTaskManagerInterface::~FTickTaskManagerInterface()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388833"></a>

## FTickTaskManagerInterface::AllocateTickTaskLevel

Source/Runtime/Engine/Public/TickTaskManagerInterface.h, строка 26 · prototype

```
FTickTaskLevel * FTickTaskManagerInterface::AllocateTickTaskLevel()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388834"></a>

## FTickTaskManagerInterface::FreeTickTaskLevel

Source/Runtime/Engine/Public/TickTaskManagerInterface.h, строка 29 · prototype

```
void FTickTaskManagerInterface::FreeTickTaskLevel(FTickTaskLevel * TickTaskLevel)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388835"></a>

## FTickTaskManagerInterface::StartFrame

Source/Runtime/Engine/Public/TickTaskManagerInterface.h, строка 38 · prototype

```
void FTickTaskManagerInterface::StartFrame(UWorld * InWorld,float DeltaSeconds,ELevelTick TickType,const TArray<ULevel * > & LevelsToTick)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388836"></a>

## FTickTaskManagerInterface::RunPauseFrame

Source/Runtime/Engine/Public/TickTaskManagerInterface.h, строка 47 · prototype

```
void FTickTaskManagerInterface::RunPauseFrame(UWorld * InWorld,float DeltaSeconds,ELevelTick TickType,const TArray<ULevel * > & LevelsToTick)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388837"></a>

## FTickTaskManagerInterface::RunTickGroup

Source/Runtime/Engine/Public/TickTaskManagerInterface.h, строка 54 · prototype

```
void FTickTaskManagerInterface::RunTickGroup(ETickingGroup Group,bool bBlockTillComplete)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388838"></a>

## FTickTaskManagerInterface::EndFrame

Source/Runtime/Engine/Public/TickTaskManagerInterface.h, строка 57 · prototype

```
void FTickTaskManagerInterface::EndFrame()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388839"></a>

## FTickTaskManagerInterface::DumpAllTickFunctions

Source/Runtime/Engine/Public/TickTaskManagerInterface.h, строка 60 · prototype

```
void FTickTaskManagerInterface::DumpAllTickFunctions(FOutputDevice & Ar,UWorld * InWorld,bool bEnabled,bool bDisabled,bool bGrouped)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388840"></a>

## FTickTaskManagerInterface::GetEnabledTickFunctionCounts

Source/Runtime/Engine/Public/TickTaskManagerInterface.h, строка 63 · prototype

```
void FTickTaskManagerInterface::GetEnabledTickFunctionCounts(UWorld * InWorld,TSortedMap<FName,int32,FDefaultAllocator,FNameFastLess> & TickContextToCountMap,int32 & EnabledCount,bool bDetailed,bool bFilterCoolingDown=false)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388841"></a>

## FTickTaskManagerInterface::Get

Source/Runtime/Engine/Public/TickTaskManagerInterface.h, строка 66 · prototype

```
FTickTaskManagerInterface & FTickTaskManagerInterface::Get()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358048)

Комментарий исходника

```
Accessor for the singleton global tick task manager.
```

<a id="sym-1388842"></a>

## FTickableObjectBase::FTickableObjectEntry::operator ==

Source/Runtime/Engine/Public/Tickable.h, строка 46 · function

```
bool FTickableObjectBase::FTickableObjectEntry::operator ==(FTickableObjectBase * OtherObject) const
```

Результат определяет оператор == для левого операнда TickableObject и правого операнда OtherObject.

AST · строки 46–46

```
46 Возвращает TickableObject == OtherObject
```

<a id="sym-1388843"></a>

## FTickableObjectBase::FTickableStatics::QueueTickableObjectForAdd

Source/Runtime/Engine/Public/Tickable.h, строка 72 · prototype

```
void FTickableObjectBase::FTickableStatics::QueueTickableObjectForAdd(FTickableObjectBase * InTickable,ETickableTickType NewTickType=ETickableTickType::NewObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358056)

Комментарий исходника

```
Call from anywhere to lock and add to the new objects list
```

<a id="sym-1388844"></a>

## FTickableObjectBase::FTickableStatics::SetTickTypeForTickableObject

Source/Runtime/Engine/Public/Tickable.h, строка 75 · prototype

```
void FTickableObjectBase::FTickableStatics::SetTickTypeForTickableObject(FTickableObjectBase * TickableObject,ETickableTickType NewTickType)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358057)

Комментарий исходника

```
Call from anywhere to lock critical sections and set the tick type for an object which could modify both arrays
```

<a id="sym-1388845"></a>

## FTickableObjectBase::FTickableStatics::StartTicking

Source/Runtime/Engine/Public/Tickable.h, строка 79 · prototype

```
void FTickableObjectBase::FTickableStatics::StartTicking()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358058)

Комментарий исходника

```
Call after locking TickableObjectsCritical to process the NewTickableObjects array and prepare for tick
```

<a id="sym-1388846"></a>

## FTickableObjectBase::FTickableStatics::FinishTicking

Source/Runtime/Engine/Public/Tickable.h, строка 82 · prototype

```
void FTickableObjectBase::FTickableStatics::FinishTicking()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358059)

Комментарий исходника

```
Finishes ticking and handle cleanup for entries that were invalidated
```

<a id="sym-1388847"></a>

## FTickableObjectBase::SimpleTickObjects

Source/Runtime/Engine/Public/Tickable.h, строка 86 · prototype

```
void FTickableObjectBase::SimpleTickObjects(FTickableStatics & Statics,TFunctionRef<void (FTickableObjectBase *)> TickFunc)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358061)

Комментарий исходника

```
Perform a simple tick using a class-specific statics struct and a function ref
```

<a id="sym-1388848"></a>

## FTickableObjectBase::Tick

Source/Runtime/Engine/Public/Tickable.h, строка 95 · prototype

```
void FTickableObjectBase::Tick(float DeltaTime)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388849"></a>

## FTickableObjectBase::GetTickableTickType

Source/Runtime/Engine/Public/Tickable.h, строка 106 · function

```
ETickableTickType FTickableObjectBase::GetTickableTickType() const
```

AST · строки 106–106

```
106 Возвращает ETickableTickType::Conditional
```

<a id="sym-1388850"></a>

## FTickableObjectBase::IsTickable

Source/Runtime/Engine/Public/Tickable.h, строка 114 · function

```
bool FTickableObjectBase::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-1388851"></a>

## FTickableObjectBase::IsAllowedToTick

Source/Runtime/Engine/Public/Tickable.h, строка 122 · function

```
bool FTickableObjectBase::IsAllowedToTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–122

```
122 Возвращает true
```

<a id="sym-1388852"></a>

## FTickableObjectBase::GetStatId

Source/Runtime/Engine/Public/Tickable.h, строка 125 · prototype

```
TStatId FTickableObjectBase::GetStatId() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1388853"></a>

## FTickableGameObject::GetStatics

Source/Runtime/Engine/Public/Tickable.h, строка 143 · prototype

```
FTickableStatics & FTickableGameObject::GetStatics()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358065)

Комментарий исходника

```
Returns the tracking struct for this type
```

<a id="sym-1388854"></a>

## FTickableGameObject::UE_NONCOPYABLE

Source/Runtime/Engine/Public/Tickable.h, строка 147 · prototype

```
FTickableGameObject::UE_NONCOPYABLE(FTickableGameObject)
```

[Одноимённые определения макроса](macros.md#macro-1969)

Комментарий исходника

```
Tickable objects cannot be copied safely due to the auto registration
```

<a id="sym-1388855"></a>

## FTickableGameObject::FTickableGameObject

Source/Runtime/Engine/Public/Tickable.h, строка 158 · prototype

```
FTickableGameObject::FTickableGameObject(ETickableTickType StartingTickType=ETickableTickType::NewObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358062)

Комментарий исходника

```
Registers this instance with the static array of tickable objects, if it can ever tick.
By default this function can only be called on the game thread, to make sure it doesn't call functions before initialization is complete.
With the default NewObject tick type, it will call GetTickableTickType at the start of the next tick to determine the desired type.
NOTE: This is not threadsafe with the default tick type! 
For UObjects and other classes that can be constructed on worker threads, you must construct with ETickableTickType::Never and enable ticking later.

@param StartingTickType The initial ticking state of this object, override it to start disabled or skip the call to GetTickableTickType
```

<a id="sym-1388856"></a>

## FTickableGameObject::~FTickableGameObject

Source/Runtime/Engine/Public/Tickable.h, строка 163 · prototype

```
FTickableGameObject::~FTickableGameObject()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358063)

Комментарий исходника

```
Removes this instance from the static array of tickable objects.
```

<a id="sym-1388857"></a>

## FTickableGameObject::IsTickableWhenPaused

Source/Runtime/Engine/Public/Tickable.h, строка 171 · function

```
bool FTickableGameObject::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 171–174

```
173 Возвращает false
```

<a id="sym-1388858"></a>

## FTickableGameObject::IsTickableInEditor

Source/Runtime/Engine/Public/Tickable.h, строка 182 · function

```
bool FTickableGameObject::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–185

```
184 Возвращает false
```

<a id="sym-1388859"></a>

## FTickableGameObject::GetTickableGameObjectWorld

Source/Runtime/Engine/Public/Tickable.h, строка 194 · function

```
UWorld * FTickableGameObject::GetTickableGameObjectWorld() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 194–197

```
196 Возвращает nullptr
```

<a id="sym-1388860"></a>

## FTickableGameObject::SetTickableTickType

Source/Runtime/Engine/Public/Tickable.h, строка 206 · prototype

```
void FTickableGameObject::SetTickableTickType(ETickableTickType NewTickType)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358064)

Комментарий исходника

```
Call to modify the tickable type of this instance. 
This can be used to enable or disable tick even if GetTickableTickType has already been called.
If this is a UObject that could be destroyed on a different thread, call this with Never during BeginDestroy (or earlier).

@param NewTickType	The new tick type of this instance
```

<a id="sym-1388861"></a>

## FTickableGameObject::TickObjects

Source/Runtime/Engine/Public/Tickable.h, строка 216 · prototype

```
void FTickableGameObject::TickObjects(UWorld * World,ELevelTick LevelTickType,bool bIsPaused,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358066)

Комментарий исходника

```
Tick all FTickableGameObject instances that match the parameters.

@param World			Specific world that is ticking, must match GetTickableGameObjectWorld to tick.
@param LevelTickType	The type of tick where LEVELTICK_All is treated like a gameplay tick.
@param bIsPaused		True if the gameplay world is paused, if this is false IsTickableWhenPaused must return true to tick.
@param DeltaTime		Game time passed since the last call.
```

<a id="sym-1388862"></a>

## FTimerUnifiedDelegate::FTimerUnifiedDelegate

Source/Runtime/Engine/Public/TimerManager.h, строка 37 · function

```
FTimerUnifiedDelegate::FTimerUnifiedDelegate()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1388863"></a>

## FTimerUnifiedDelegate::FTimerUnifiedDelegate

Source/Runtime/Engine/Public/TimerManager.h, строка 39 · function

```
FTimerUnifiedDelegate::FTimerUnifiedDelegate(FTimerDelegate const & D)
```

AST · строки 39–39

```
39 Инициализирует — : VariantDelegate(TInPlaceType<FTimerDelegate>(), D)
39 Пустое тело функции.
```

<a id="sym-1388864"></a>

## FTimerUnifiedDelegate::FTimerUnifiedDelegate

Source/Runtime/Engine/Public/TimerManager.h, строка 40 · function

```
FTimerUnifiedDelegate::FTimerUnifiedDelegate(FTimerDynamicDelegate const & D)
```

AST · строки 40–40

```
40 Инициализирует — : VariantDelegate(TInPlaceType<FTimerDynamicDelegate>(), D)
40 Пустое тело функции.
```

<a id="sym-1388865"></a>

## FTimerUnifiedDelegate::FTimerUnifiedDelegate

Source/Runtime/Engine/Public/TimerManager.h, строка 41 · function

```
FTimerUnifiedDelegate::FTimerUnifiedDelegate(FTimerFunction && Callback)
```

AST · строки 41–41

```
41 Инициализирует — : VariantDelegate(TInPlaceType<FTimerFunction>(), MoveTemp(Callback))
41 Пустое тело функции.
```

<a id="sym-1388866"></a>

## FTimerUnifiedDelegate::Execute

Source/Runtime/Engine/Public/TimerManager.h, строка 43 · prototype

```
void FTimerUnifiedDelegate::Execute() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358220)

<a id="sym-1388867"></a>

## FTimerUnifiedDelegate::IsBound

Source/Runtime/Engine/Public/TimerManager.h, строка 45 · prototype

```
bool FTimerUnifiedDelegate::IsBound() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358221)

<a id="sym-1388868"></a>

## FTimerUnifiedDelegate::GetBoundObject

Source/Runtime/Engine/Public/TimerManager.h, строка 47 · prototype

```
const void * FTimerUnifiedDelegate::GetBoundObject() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358222)

<a id="sym-1388869"></a>

## FTimerUnifiedDelegate::Unbind

Source/Runtime/Engine/Public/TimerManager.h, строка 49 · function

```
void FTimerUnifiedDelegate::Unbind()
```

AST · строки 49–52

```
51 Вызывает VariantDelegate.Set<TYPE_OF_NULLPTR>(nullptr)
```

<a id="sym-1388870"></a>

## FTimerUnifiedDelegate::ToString

Source/Runtime/Engine/Public/TimerManager.h, строка 55 · prototype

```
FString FTimerUnifiedDelegate::ToString() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358223)

Комментарий исходника

```
Utility to output info about delegate as a string.
```

<a id="sym-1388871"></a>

## FTimerUnifiedDelegate::FTimerUnifiedDelegate

Source/Runtime/Engine/Public/TimerManager.h, строка 58 · prototype

```
FTimerUnifiedDelegate::FTimerUnifiedDelegate(FTimerUnifiedDelegate &&)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388872"></a>

## FTimerUnifiedDelegate::FTimerUnifiedDelegate

Source/Runtime/Engine/Public/TimerManager.h, строка 59 · prototype

```
FTimerUnifiedDelegate::FTimerUnifiedDelegate(const FTimerUnifiedDelegate &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388873"></a>

## FTimerUnifiedDelegate::operator =

Source/Runtime/Engine/Public/TimerManager.h, строка 60 · prototype

```
FTimerUnifiedDelegate & FTimerUnifiedDelegate::operator =(FTimerUnifiedDelegate &&)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388874"></a>

## FTimerUnifiedDelegate::operator =

Source/Runtime/Engine/Public/TimerManager.h, строка 61 · prototype

```
FTimerUnifiedDelegate & FTimerUnifiedDelegate::operator =(const FTimerUnifiedDelegate &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388875"></a>

## FTimerData::FTimerData

Source/Runtime/Engine/Public/TimerManager.h, строка 112 · prototype

```
FTimerData::FTimerData()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358237)

<a id="sym-1388876"></a>

## FTimerData::FTimerData

Source/Runtime/Engine/Public/TimerManager.h, строка 115 · prototype

```
FTimerData::FTimerData(FTimerData &&)
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388877"></a>

## FTimerData::FTimerData

Source/Runtime/Engine/Public/TimerManager.h, строка 116 · prototype

```
FTimerData::FTimerData(const FTimerData &)
```

Явное объявление · строки 116–116

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1388878"></a>

## FTimerData::operator =

Source/Runtime/Engine/Public/TimerManager.h, строка 117 · prototype

```
FTimerData & FTimerData::operator =(FTimerData &&)
```

Явное объявление · строки 117–117

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1388879"></a>

## FTimerData::operator =

Source/Runtime/Engine/Public/TimerManager.h, строка 118 · prototype

```
FTimerData & FTimerData::operator =(const FTimerData &)
```

Явное объявление · строки 118–118

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1388880"></a>

## FTimerManager::Tick

Source/Runtime/Engine/Public/TimerManager.h, строка 141 · prototype

```
void FTimerManager::Tick(float DeltaTime)
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358238)

<a id="sym-1388881"></a>

## FTimerManager::GetStatId

Source/Runtime/Engine/Public/TimerManager.h, строка 142 · prototype

```
TStatId FTimerManager::GetStatId() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358242)

<a id="sym-1388882"></a>

## FTimerManager::FTimerManager

Source/Runtime/Engine/Public/TimerManager.h, строка 147 · prototype

```
FTimerManager::FTimerManager(UGameInstance * GameInstance=nullptr)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358217)

<a id="sym-1388883"></a>

## FTimerManager::~FTimerManager

Source/Runtime/Engine/Public/TimerManager.h, строка 148 · prototype

```
FTimerManager::~FTimerManager()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358218)

<a id="sym-1388884"></a>

## FTimerManager::OnCrash

Source/Runtime/Engine/Public/TimerManager.h, строка 153 · prototype

```
void FTimerManager::OnCrash()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358219)

Комментарий исходника

```
Called from crash handler to provide more debug information.
```

<a id="sym-1388885"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 167 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,UserClass * InObj,typename FTimerDelegate::TMethodPtr<UserClass> InTimerMethod,float InRate,bool InbLoop=false,float InFirstDelay=-1.f)
```

AST · строки 167–170

```
169 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate( FTimerDelegate::CreateUObject(InObj, InTimerMethod) ), InRate, InbLoop, InFirstDelay)
```

<a id="sym-1388886"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 172 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,UserClass * InObj,typename FTimerDelegate::TConstMethodPtr<UserClass> InTimerMethod,float InRate,bool InbLoop=false,float InFirstDelay=-1.f)
```

AST · строки 172–175

```
174 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate( FTimerDelegate::CreateUObject(InObj, InTimerMethod) ), InRate, InbLoop, InFirstDelay)
```

<a id="sym-1388887"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 178 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,FTimerDelegate const & InDelegate,float InRate,bool InbLoop,float InFirstDelay=-1.f)
```

AST · строки 178–181

```
180 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate(InDelegate), InRate, InbLoop, InFirstDelay)
```

<a id="sym-1388888"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 183 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,FTimerDynamicDelegate const & InDynDelegate,float InRate,bool InbLoop,float InFirstDelay=-1.f)
```

AST · строки 183–186

```
185 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate(InDynDelegate), InRate, InbLoop, InFirstDelay)
```

<a id="sym-1388889"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 188 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,float InRate,bool InbLoop,float InFirstDelay=-1.f)
```

AST · строки 188–191

```
190 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate(), InRate, InbLoop, InFirstDelay)
```

<a id="sym-1388890"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 193 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,TFunction<void (void)> && Callback,float InRate,bool InbLoop,float InFirstDelay=-1.f)
```

AST · строки 193–196

```
195 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate(MoveTemp(Callback)), InRate, InbLoop, InFirstDelay)
```

<a id="sym-1388891"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 211 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,UserClass * InObj,typename FTimerDelegate::TMethodPtr<UserClass> InTimerMethod,float InRate,const FTimerManagerTimerParameters & InTimerParameters)
```

AST · строки 211–214

```
213 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate(FTimerDelegate::CreateUObject(InObj, InTimerMethod)), InRate, InTimerParameters)
```

<a id="sym-1388892"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 216 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,UserClass * InObj,typename FTimerDelegate::TConstMethodPtr<UserClass> InTimerMethod,float InRate,const FTimerManagerTimerParameters & InTimerParameters)
```

AST · строки 216–219

```
218 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate(FTimerDelegate::CreateUObject(InObj, InTimerMethod)), InRate, InTimerParameters)
```

<a id="sym-1388893"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 222 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,FTimerDelegate const & InDelegate,float InRate,const FTimerManagerTimerParameters & InTimerParameters)
```

AST · строки 222–225

```
224 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate(InDelegate), InRate, InTimerParameters)
```

<a id="sym-1388894"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 227 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,FTimerDynamicDelegate const & InDynDelegate,float InRate,const FTimerManagerTimerParameters & InTimerParameters)
```

AST · строки 227–230

```
229 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate(InDynDelegate), InRate, InTimerParameters)
```

<a id="sym-1388895"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 232 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,float InRate,const FTimerManagerTimerParameters & InTimerParameters)
```

AST · строки 232–235

```
234 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate(), InRate, InTimerParameters)
```

<a id="sym-1388896"></a>

## FTimerManager::SetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 237 · function

```
void FTimerManager::SetTimer(FTimerHandle & InOutHandle,TFunction<void (void)> && Callback,float InRate,const FTimerManagerTimerParameters & InTimerParameters)
```

AST · строки 237–240

```
239 Вызывает InternalSetTimer(InOutHandle, FTimerUnifiedDelegate(MoveTemp(Callback)), InRate, InTimerParameters)
```

<a id="sym-1388897"></a>

## FTimerManager::SetTimerForNextTick

Source/Runtime/Engine/Public/TimerManager.h, строка 249 · function

```
FTimerHandle FTimerManager::SetTimerForNextTick(UserClass * inObj,typename FTimerDelegate::TMethodPtr<UserClass> inTimerMethod)
```

AST · строки 249–252

```
251 Возвращает InternalSetTimerForNextTick(FTimerUnifiedDelegate(FTimerDelegate::CreateUObject(inObj, inTimerMethod)))
```

<a id="sym-1388898"></a>

## FTimerManager::SetTimerForNextTick

Source/Runtime/Engine/Public/TimerManager.h, строка 254 · function

```
FTimerHandle FTimerManager::SetTimerForNextTick(UserClass * inObj,typename FTimerDelegate::TConstMethodPtr<UserClass> inTimerMethod)
```

AST · строки 254–257

```
256 Возвращает InternalSetTimerForNextTick(FTimerUnifiedDelegate(FTimerDelegate::CreateUObject(inObj, inTimerMethod)))
```

<a id="sym-1388899"></a>

## FTimerManager::SetTimerForNextTick

Source/Runtime/Engine/Public/TimerManager.h, строка 260 · function

```
FTimerHandle FTimerManager::SetTimerForNextTick(FTimerDelegate const & InDelegate)
```

AST · строки 260–263

```
262 Возвращает InternalSetTimerForNextTick(FTimerUnifiedDelegate(InDelegate))
```

<a id="sym-1388900"></a>

## FTimerManager::SetTimerForNextTick

Source/Runtime/Engine/Public/TimerManager.h, строка 265 · function

```
FTimerHandle FTimerManager::SetTimerForNextTick(FTimerDynamicDelegate const & InDynDelegate)
```

AST · строки 265–268

```
267 Возвращает InternalSetTimerForNextTick(FTimerUnifiedDelegate(InDynDelegate))
```

<a id="sym-1388901"></a>

## FTimerManager::SetTimerForNextTick

Source/Runtime/Engine/Public/TimerManager.h, строка 270 · function

```
FTimerHandle FTimerManager::SetTimerForNextTick(TFunction<void (void)> && Callback)
```

AST · строки 270–273

```
272 Возвращает InternalSetTimerForNextTick(FTimerUnifiedDelegate(MoveTemp(Callback)))
```

<a id="sym-1388902"></a>

## FTimerManager::ClearTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 281 · function

```
void FTimerManager::ClearTimer(FTimerHandle & InHandle)
```

AST · строки 281–288

```
283 Если (const FTimerData* TimerData = FindTimer(InHandle))
285   Вызывает InternalClearTimer(InHandle)
287 Вызывает InHandle.Invalidate()
```

<a id="sym-1388903"></a>

## FTimerManager::ClearAllTimersForObject

Source/Runtime/Engine/Public/TimerManager.h, строка 291 · function

```
void FTimerManager::ClearAllTimersForObject(void const * Object)
```

AST · строки 291–297

```
293 Если (Object)
295   Вызывает InternalClearAllTimers( Object )
```

<a id="sym-1388904"></a>

## FTimerManager::PauseTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 304 · prototype

```
void FTimerManager::PauseTimer(FTimerHandle InHandle)
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358235)

Комментарий исходника

```
Pauses a previously set timer.

@param InHandle The handle of the timer to pause.
```

<a id="sym-1388905"></a>

## FTimerManager::UnPauseTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 311 · prototype

```
void FTimerManager::UnPauseTimer(FTimerHandle InHandle)
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358236)

Комментарий исходника

```
Unpauses a previously set timer

@param InHandle The handle of the timer to unpause.
```

<a id="sym-1388906"></a>

## FTimerManager::GetTimerRate

Source/Runtime/Engine/Public/TimerManager.h, строка 319 · function

```
float FTimerManager::GetTimerRate(FTimerHandle InHandle) const
```

AST · строки 319–323

```
321 Объявляет — FTimerData const* const TimerData = FindTimer(InHandle);
322 Возвращает InternalGetTimerRate(TimerData)
```

<a id="sym-1388907"></a>

## FTimerManager::IsTimerActive

Source/Runtime/Engine/Public/TimerManager.h, строка 331 · function

```
bool FTimerManager::IsTimerActive(FTimerHandle InHandle) const
```

AST · строки 331–346

```
333 Ветка препроцессора — #if UE_AUTORTFM
334   Если (AutoRTFM::IsClosed())
336     Если (const FTransactionalTimer* Timer = TransactionalTimers.Find(InHandle))
338       Возвращает Timer->Status == FTransactionalTimer::Active || Timer->Status == FTransactionalTimer::Pending
344 Объявляет — FTimerData const* const TimerData = FindTimer( InHandle );
345 Возвращает TimerData && TimerData->Status != ETimerStatus::Paused
```

<a id="sym-1388908"></a>

## FTimerManager::IsTimerPaused

Source/Runtime/Engine/Public/TimerManager.h, строка 354 · function

```
bool FTimerManager::IsTimerPaused(FTimerHandle InHandle) const
```

AST · строки 354–368

```
356 Ветка препроцессора — #if UE_AUTORTFM
357   Если (AutoRTFM::IsClosed())
359     Если (const FTransactionalTimer* Timer = TransactionalTimers.Find(InHandle))
361       Возвращает Timer->Status == FTransactionalTimer::Paused
366 Объявляет — FTimerData const* const TimerData = FindTimer(InHandle);
367 Возвращает TimerData && TimerData->Status == ETimerStatus::Paused
```

<a id="sym-1388909"></a>

## FTimerManager::IsTimerPending

Source/Runtime/Engine/Public/TimerManager.h, строка 376 · function

```
bool FTimerManager::IsTimerPending(FTimerHandle InHandle) const
```

AST · строки 376–390

```
378 Ветка препроцессора — #if UE_AUTORTFM
379   Если (AutoRTFM::IsClosed())
381     Если (const FTransactionalTimer* Timer = TransactionalTimers.Find(InHandle))
383       Возвращает Timer->Status == FTransactionalTimer::Pending
388 Объявляет — FTimerData const* const TimerData = FindTimer(InHandle);
389 Возвращает TimerData && TimerData->Status == ETimerStatus::Pending
```

<a id="sym-1388910"></a>

## FTimerManager::TimerExists

Source/Runtime/Engine/Public/TimerManager.h, строка 398 · function

```
bool FTimerManager::TimerExists(FTimerHandle InHandle) const
```

AST · строки 398–411

```
400 Ветка препроцессора — #if UE_AUTORTFM
401   Если (AutoRTFM::IsClosed())
403     Если (const FTransactionalTimer* Timer = TransactionalTimers.Find(InHandle))
405       Возвращает Timer->Status != FTransactionalTimer::Canceled
410 Возвращает FindTimer(InHandle) != nullptr
```

<a id="sym-1388911"></a>

## FTimerManager::GetTimerElapsed

Source/Runtime/Engine/Public/TimerManager.h, строка 419 · function

```
float FTimerManager::GetTimerElapsed(FTimerHandle InHandle) const
```

AST · строки 419–436

```
421 Ветка препроцессора — #if UE_AUTORTFM
422   Если (AutoRTFM::IsClosed())
424     Если (const FTransactionalTimer* Timer = TransactionalTimers.Find(InHandle))
430       Возвращает Timer->Status == FTransactionalTimer::Canceled ? -1.0f : 0.0f
434 Объявляет — FTimerData const* const TimerData = FindTimer(InHandle);
435 Возвращает InternalGetTimerElapsed(TimerData)
```

<a id="sym-1388912"></a>

## FTimerManager::GetTimerRemaining

Source/Runtime/Engine/Public/TimerManager.h, строка 444 · function

```
float FTimerManager::GetTimerRemaining(FTimerHandle InHandle) const
```

AST · строки 444–464

```
446 Ветка препроцессора — #if UE_AUTORTFM
447   Если (AutoRTFM::IsClosed())
449     Если (const FTransactionalTimer* Timer = TransactionalTimers.Find(InHandle))
451       Если (Timer->NewData.IsSet())
453         Возвращает static_cast<float>(Timer->NewData->ExpireTime)
455       Иначе
455         Если (Timer->Status == FTransactionalTimer::Canceled)
457           Возвращает -1.0f
462 Объявляет — FTimerData const* const TimerData = FindTimer(InHandle);
463 Возвращает InternalGetTimerRemaining(TimerData)
```

<a id="sym-1388913"></a>

## FTimerManager::HasBeenTickedThisFrame

Source/Runtime/Engine/Public/TimerManager.h, строка 466 · function

```
bool FTimerManager::HasBeenTickedThisFrame() const
```

AST · строки 466–469

```
468 Возвращает (LastTickedFrame == GFrameCounter)
```

<a id="sym-1388914"></a>

## FTimerManager::K2_FindDynamicTimerHandle

Source/Runtime/Engine/Public/TimerManager.h, строка 479 · prototype

```
FTimerHandle FTimerManager::K2_FindDynamicTimerHandle(FTimerDynamicDelegate InDynamicDelegate) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358226)

Комментарий исходника

```
Finds a handle to a timer bound to a particular dynamic delegate.
This function is intended to be used only by the K2 system.

@param  InDynamicDelegate  The dynamic delegate to search for.

@return A handle to the found timer - !IsValid() if no such timer was found.
```

<a id="sym-1388915"></a>

## FTimerManager::ListTimers

Source/Runtime/Engine/Public/TimerManager.h, строка 482 · prototype

```
void FTimerManager::ListTimers() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358244)

Комментарий исходника

```
Debug command to output info on all timers currently set to the log.
```

<a id="sym-1388916"></a>

## FTimerManager::SetGameInstance

Source/Runtime/Engine/Public/TimerManager.h, строка 485 · prototype

```
void FTimerManager::SetGameInstance(UGameInstance * InGameInstance)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358243)

<a id="sym-1388917"></a>

## FTimerManager::GenerateHandle

Source/Runtime/Engine/Public/TimerManager.h, строка 490 · prototype

```
FTimerHandle FTimerManager::GenerateHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358250)

Комментарий исходника

```
Generates a handle for a timer at a given index
```

<a id="sym-1388918"></a>

## FTimerManager::FindTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 495 · function

```
FTimerData const * FTimerManager::FindTimer(FTimerHandle const & InHandle) const
```

[Подробный разбор функции](../Таймеры-по-коду.md)

AST · строки 495–498

```
497 Возвращает const_cast<FTimerManager*>(this)->FindTimer(InHandle)
```

<a id="sym-1388919"></a>

## FTimerManager::FindTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 499 · prototype

```
FTimerData * FTimerManager::FindTimer(FTimerHandle const & InHandle)
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358225)

<a id="sym-1388920"></a>

## FTimerManager::InternalSetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 502 · prototype

```
void FTimerManager::InternalSetTimer(FTimerHandle & InOutHandle,FTimerUnifiedDelegate && InDelegate,float InRate,bool bInLoop,float InFirstDelay)
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358227)

<a id="sym-1388921"></a>

## FTimerManager::InternalSetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 503 · prototype

```
void FTimerManager::InternalSetTimer(FTimerHandle & InOutHandle,FTimerUnifiedDelegate && InDelegate,float InRate,const FTimerManagerTimerParameters & InTimerParameters)
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358228)

<a id="sym-1388922"></a>

## FTimerManager::InternalSetTimerForNextTick

Source/Runtime/Engine/Public/TimerManager.h, строка 504 · prototype

```
FTimerHandle FTimerManager::InternalSetTimerForNextTick(FTimerUnifiedDelegate && InDelegate)
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358229)

<a id="sym-1388923"></a>

## FTimerManager::InternalClearTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 505 · prototype

```
void FTimerManager::InternalClearTimer(FTimerHandle InDelegate)
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358230)

<a id="sym-1388924"></a>

## FTimerManager::InternalClearAllTimers

Source/Runtime/Engine/Public/TimerManager.h, строка 506 · prototype

```
void FTimerManager::InternalClearAllTimers(void const * Object)
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358231)

<a id="sym-1388925"></a>

## FTimerManager::InternalGetTimerRate

Source/Runtime/Engine/Public/TimerManager.h, строка 507 · prototype

```
float FTimerManager::InternalGetTimerRate(FTimerData const * const TimerData) const
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358234)

<a id="sym-1388926"></a>

## FTimerManager::InternalGetTimerElapsed

Source/Runtime/Engine/Public/TimerManager.h, строка 508 · prototype

```
float FTimerManager::InternalGetTimerElapsed(FTimerData const * const TimerData) const
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358233)

<a id="sym-1388927"></a>

## FTimerManager::InternalGetTimerRemaining

Source/Runtime/Engine/Public/TimerManager.h, строка 509 · prototype

```
float FTimerManager::InternalGetTimerRemaining(FTimerData const * const TimerData) const
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358232)

<a id="sym-1388928"></a>

## FTimerManager::GetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 512 · function

```
const FTimerData & FTimerManager::GetTimer(const FTimerHandle & InHandle) const
```

[Подробный разбор функции](../Таймеры-по-коду.md)

Границы Ctags · строки 512–515

```
514 Возвращает const_cast<FTimerManager*>(this)->GetTimer(InHandle)
```

<a id="sym-1388929"></a>

## FTimerManager::GetTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 516 · prototype

```
FTimerData & FTimerManager::GetTimer(FTimerHandle const & InHandle)
```

[Подробный разбор функции](../Таймеры-по-коду.md)

[Разбор связанной реализации](symbols-1359.md#sym-1358224)

<a id="sym-1388930"></a>

## FTimerManager::AddTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 519 · prototype

```
FTimerHandle FTimerManager::AddTimer(FTimerData && TimerData)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358245)

Комментарий исходника

```
Adds a timer from the Timers list, also updating the TimerIndicesByObject map.  Returns the insertion index.
```

<a id="sym-1388931"></a>

## FTimerManager::AddObjectToTimers

Source/Runtime/Engine/Public/TimerManager.h, строка 521 · prototype

```
void FTimerManager::AddObjectToTimers(FTimerHandle TimerHandle,const void * TimerIndicesByObjectKey)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358246)

Комментарий исходника

```
Adds TimerHandle to the handle set of ObjectToTimers with the key TimerIndicesByObjectKey
```

<a id="sym-1388932"></a>

## FTimerManager::RemoveTimer

Source/Runtime/Engine/Public/TimerManager.h, строка 524 · prototype

```
void FTimerManager::RemoveTimer(FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358247)

Комментарий исходника

```
Removes a timer from the Timers list at the given index, also cleaning up the TimerIndicesByObject map
```

<a id="sym-1388933"></a>

## FTimerManager::WillRemoveTimerAssert

Source/Runtime/Engine/Public/TimerManager.h, строка 525 · prototype

```
bool FTimerManager::WillRemoveTimerAssert(FTimerHandle Handle) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358248)

<a id="sym-1388934"></a>

## FTimerManager::RemoveExpiredTimers

Source/Runtime/Engine/Public/TimerManager.h, строка 528 · prototype

```
void FTimerManager::RemoveExpiredTimers()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358249)

Комментарий исходника

```
Check for expired timers that are pending destruction, and destroy them
```

<a id="sym-1388935"></a>

## FTimerManager::MaybeRegisterTransactionalCallbacks

Source/Runtime/Engine/Public/TimerManager.h, строка 536 · prototype

```
void FTimerManager::MaybeRegisterTransactionalCallbacks()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358251)

Комментарий исходника

```
Registers an on-commit and on-abort handler to transactionally commit or
revert the transactional timers in TransactionalTimers, if these handlers
have not already been registered.
```

<a id="sym-1388936"></a>

## FTimerManager::GenerateReservedHandleForTransaction

Source/Runtime/Engine/Public/TimerManager.h, строка 538 · prototype

```
AUTORTFM_OPEN FTimerHandle FTimerManager::GenerateReservedHandleForTransaction()
```

Комментарий исходника

```
Adds a new FTimerData with the ReservedForTransaction status, returning its unique handle
```

<a id="sym-1388937"></a>

## FTraceFilter::TObjectFilter::CanTrace

Source/Runtime/Engine/Public/TraceFilter.h, строка 28 · function

```
TEnableIf<TPointerIsConvertibleFromTo<typename TRemovePointer<T>::Type,UWorld>::Value,bool>::Type FTraceFilter::TObjectFilter::CanTrace(const T * Object)
```

AST · строки 28–32

```
30 Объявляет — const UWorld* World = (const UWorld*)Object;
31 Возвращает IsObjectTraceable(World)
```

<a id="sym-1388938"></a>

## FTraceFilter::TObjectFilter::CanTrace

Source/Runtime/Engine/Public/TraceFilter.h, строка 35 · function

```
TEnableIf<TPointerIsConvertibleFromTo<typename TRemovePointer<T>::Type,AActor>::Value,bool>::Type FTraceFilter::TObjectFilter::CanTrace(const T * Object)
```

AST · строки 35–40

```
38 Объявляет — const AActor* Actor = (const AActor*)Object;
39 Возвращает (IsObjectTraceable(Cast<UObject>(Actor)) && (Actor && CanTrace(Actor->GetWorld())))
```

<a id="sym-1388939"></a>

## FTraceFilter::TObjectFilter::CanTrace

Source/Runtime/Engine/Public/TraceFilter.h, строка 43 · function

```
TEnableIf<TPointerIsConvertibleFromTo<typename TRemovePointer<T>::Type,UActorComponent>::Value,bool>::Type FTraceFilter::TObjectFilter::CanTrace(const T * Object)
```

AST · строки 43–48

```
46 Объявляет — const UActorComponent* ActorComponent = (const UActorComponent*)Object;
47 Возвращает IsObjectTraceable(ActorComponent) || (ActorComponent && CanTrace(ActorComponent->GetOwner()))
```

<a id="sym-1388940"></a>

## FTraceFilter::TObjectFilter::CanTrace

Source/Runtime/Engine/Public/TraceFilter.h, строка 51 · function

```
TEnableIf<TPointerIsConvertibleFromTo<typename TRemovePointer<T>::Type,UAnimInstance>::Value,bool>::Type FTraceFilter::TObjectFilter::CanTrace(const T * Object)
```

AST · строки 51–56

```
54 Объявляет — const UAnimInstance* AnimInstance = (const UAnimInstance*)Object;
55 Возвращает IsObjectTraceable(AnimInstance) || (AnimInstance && CanTrace(AnimInstance->GetOwningComponent()))
```

<a id="sym-1388941"></a>

## FTraceFilter::TObjectFilter::CanTrace

Source/Runtime/Engine/Public/TraceFilter.h, строка 63 · function

```
TEnableIf<(!TPointerIsConvertibleFromTo<typename TRemovePointer<T>::Type,UActorComponent>::Value &&!TPointerIsConvertibleFromTo<typename TRemovePointer<T>::Type,AActor>::Value &&!TPointerIsConvertibleFromTo<typename TRemovePointer<T>::Type,UWorld>::Value &&!TPointerIsConvertibleFromTo<typename TRemovePointer<T>::Type,UAnimInstance>::Value && TPointerIsConvertibleFromTo<typename TRemovePointer<T>::Type,UObject>::Value),bool>::Type FTraceFilter::TObjectFilter::CanTrace(const T * Object)
```

AST · строки 63–68

```
66 Объявляет — const UObject* BaseObject = (const UObject*)Object;
67 Возвращает FTraceFilter::IsObjectTraceable(Object) || (BaseObject && IsObjectTraceable(BaseObject->GetWorld()))
```

<a id="sym-1388942"></a>

## FTraceFilter::SetObjectIsTraceable

Source/Runtime/Engine/Public/TraceFilter.h, строка 73 · prototype

```
void FTraceFilter::SetObjectIsTraceable(const UObject * InObject,bool bIsTraceable)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358292)

Комментарий исходника

```
Set whether an Object is Traceable, and eligible for outputting Trace Data
```

<a id="sym-1388943"></a>

## FTraceFilter::MarkObjectTraceable

Source/Runtime/Engine/Public/TraceFilter.h, строка 77 · prototype

```
void FTraceFilter::MarkObjectTraceable(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358295)

Комментарий исходника

```
Mark an Object as Traceable, and eligible for outputting Trace Data
```

<a id="sym-1388944"></a>

## FTraceFilter::Init

Source/Runtime/Engine/Public/TraceFilter.h, строка 80 · prototype

```
void FTraceFilter::Init()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358298)

Комментарий исходника

```
Initializes any of the Filters which are part of the Engine
```

<a id="sym-1388945"></a>

## FTraceFilter::Destroy

Source/Runtime/Engine/Public/TraceFilter.h, строка 83 · prototype

```
void FTraceFilter::Destroy()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358299)

Комментарий исходника

```
Destroys any of the Filters which are part of the Engine
```

<a id="sym-1388946"></a>

## FTraceFilter::IsObjectTraceable

Source/Runtime/Engine/Public/TraceFilter.h, строка 87 · prototype

```
bool FTraceFilter::IsObjectTraceable(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358289)

Комментарий исходника

```
Returns whether an object is eligible to be outputted (output trace data)
```

<a id="sym-1388947"></a>

## FTraceFilter::Lock

Source/Runtime/Engine/Public/TraceFilter.h, строка 89 · prototype

```
void FTraceFilter::Lock()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358300)

<a id="sym-1388948"></a>

## FTraceFilter::Unlock

Source/Runtime/Engine/Public/TraceFilter.h, строка 90 · prototype

```
void FTraceFilter::Unlock()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358301)

<a id="sym-1388949"></a>

## FTraceFilter::SetObjectIsTraceable

Source/Runtime/Engine/Public/TraceFilter.h, строка 93 · prototype

```
void FTraceFilter::SetObjectIsTraceable(const UObject * InObject,bool bIsTraceable)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358292)

<a id="sym-1388950"></a>

## FTraceFilter::SetObjectIsTraceable

Source/Runtime/Engine/Public/TraceFilter.h, строка 94 · prototype

```
void FTraceFilter::SetObjectIsTraceable(const UObject * InObject,bool bIsTraceable)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358292)

<a id="sym-1388951"></a>

## FTraceFilter::MarkObjectTraceable

Source/Runtime/Engine/Public/TraceFilter.h, строка 95 · prototype

```
void FTraceFilter::MarkObjectTraceable(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358295)

<a id="sym-1388952"></a>

## FTraceFilter::MarkObjectTraceable

Source/Runtime/Engine/Public/TraceFilter.h, строка 96 · prototype

```
void FTraceFilter::MarkObjectTraceable(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358295)

<a id="sym-1388953"></a>

## FTraceFilter::IsObjectTraceable

Source/Runtime/Engine/Public/TraceFilter.h, строка 97 · prototype

```
bool FTraceFilter::IsObjectTraceable(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358289)

<a id="sym-1388954"></a>

## FTraceFilter::IsObjectTraceable

Source/Runtime/Engine/Public/TraceFilter.h, строка 98 · prototype

```
bool FTraceFilter::IsObjectTraceable(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358289)

<a id="sym-1388955"></a>

## FTraceActorFilter::Initialize

Source/Runtime/Engine/Public/TraceFilters.h, строка 12 · prototype

```
void FTraceActorFilter::Initialize()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358302)

<a id="sym-1388956"></a>

## FTraceActorFilter::Destroy

Source/Runtime/Engine/Public/TraceFilters.h, строка 13 · prototype

```
void FTraceActorFilter::Destroy()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358303)

<a id="sym-1388957"></a>

## FTraceActorFilter::OnPreWorldInit

Source/Runtime/Engine/Public/TraceFilters.h, строка 18 · prototype

```
void FTraceActorFilter::OnPreWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358304)

<a id="sym-1388958"></a>

## FTraceActorFilter::OnPostWorldInit

Source/Runtime/Engine/Public/TraceFilters.h, строка 19 · prototype

```
void FTraceActorFilter::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358305)

<a id="sym-1388959"></a>

## FTraceActorFilter::OnActorSpawned

Source/Runtime/Engine/Public/TraceFilters.h, строка 20 · prototype

```
void FTraceActorFilter::OnActorSpawned(AActor * Actor)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358306)

<a id="sym-1388960"></a>

## FTraceWorldFilter::Initialize

Source/Runtime/Engine/Public/TraceFilters.h, строка 26 · prototype

```
void FTraceWorldFilter::Initialize()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358307)

<a id="sym-1388961"></a>

## FTraceWorldFilter::Destroy

Source/Runtime/Engine/Public/TraceFilters.h, строка 27 · prototype

```
void FTraceWorldFilter::Destroy()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358308)

<a id="sym-1388962"></a>

## FTraceWorldFilter::OnWorldInit

Source/Runtime/Engine/Public/TraceFilters.h, строка 29 · prototype

```
void FTraceWorldFilter::OnWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358309)

<a id="sym-1388963"></a>

## FTraceService::FTraceService

Source/Runtime/Engine/Public/TraceService.h, строка 14 · prototype

```
FTraceService::FTraceService()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358310)

<a id="sym-1388964"></a>

## FTraceService::FTraceService

Source/Runtime/Engine/Public/TraceService.h, строка 15 · prototype

```
FTraceService::FTraceService(const TSharedPtr<IMessageBus> &)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358311)

<a id="sym-1388965"></a>

## FTraceService::~FTraceService

Source/Runtime/Engine/Public/TraceService.h, строка 16 · prototype

```
FTraceService::~FTraceService()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1388966"></a>

## FTraceService::OnStatusPing

Source/Runtime/Engine/Public/TraceService.h, строка 19 · prototype

```
void FTraceService::OnStatusPing(const FTraceControlStatusPing & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358325)

<a id="sym-1388967"></a>

## FTraceService::OnChannelsPing

Source/Runtime/Engine/Public/TraceService.h, строка 20 · prototype

```
void FTraceService::OnChannelsPing(const FTraceControlChannelsPing & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358326)

<a id="sym-1388968"></a>

## FTraceService::OnSettingsPing

Source/Runtime/Engine/Public/TraceService.h, строка 21 · prototype

```
void FTraceService::OnSettingsPing(const FTraceControlSettingsPing & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358328)

<a id="sym-1388969"></a>

## FTraceService::OnDiscoveryPing

Source/Runtime/Engine/Public/TraceService.h, строка 22 · prototype

```
void FTraceService::OnDiscoveryPing(const FTraceControlDiscoveryPing & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358330)

<a id="sym-1388970"></a>

## FTraceService::OnStop

Source/Runtime/Engine/Public/TraceService.h, строка 23 · prototype

```
void FTraceService::OnStop(const FTraceControlStop & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358314)

<a id="sym-1388971"></a>

## FTraceService::OnSend

Source/Runtime/Engine/Public/TraceService.h, строка 24 · prototype

```
void FTraceService::OnSend(const FTraceControlSend & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358315)

<a id="sym-1388972"></a>

## FTraceService::OnChannelSet

Source/Runtime/Engine/Public/TraceService.h, строка 25 · prototype

```
void FTraceService::OnChannelSet(const FTraceControlChannelsSet & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358313)

<a id="sym-1388973"></a>

## FTraceService::OnFile

Source/Runtime/Engine/Public/TraceService.h, строка 26 · prototype

```
void FTraceService::OnFile(const FTraceControlFile & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358316)

<a id="sym-1388974"></a>

## FTraceService::OnSnapshotSend

Source/Runtime/Engine/Public/TraceService.h, строка 27 · prototype

```
void FTraceService::OnSnapshotSend(const FTraceControlSnapshotSend & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358317)

<a id="sym-1388975"></a>

## FTraceService::OnSnapshotFile

Source/Runtime/Engine/Public/TraceService.h, строка 28 · prototype

```
void FTraceService::OnSnapshotFile(const FTraceControlSnapshotFile & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358318)

<a id="sym-1388976"></a>

## FTraceService::OnPause

Source/Runtime/Engine/Public/TraceService.h, строка 29 · prototype

```
void FTraceService::OnPause(const FTraceControlPause & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358319)

<a id="sym-1388977"></a>

## FTraceService::OnResume

Source/Runtime/Engine/Public/TraceService.h, строка 30 · prototype

```
void FTraceService::OnResume(const FTraceControlResume & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358320)

<a id="sym-1388978"></a>

## FTraceService::OnBookmark

Source/Runtime/Engine/Public/TraceService.h, строка 31 · prototype

```
void FTraceService::OnBookmark(const FTraceControlBookmark & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358321)

<a id="sym-1388979"></a>

## FTraceService::OnScreenshot

Source/Runtime/Engine/Public/TraceService.h, строка 32 · prototype

```
void FTraceService::OnScreenshot(const FTraceControlScreenshot & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358322)

<a id="sym-1388980"></a>

## FTraceService::OnSetStatNamedEvents

Source/Runtime/Engine/Public/TraceService.h, строка 33 · prototype

```
void FTraceService::OnSetStatNamedEvents(const FTraceControlSetStatNamedEvents & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358323)

<a id="sym-1388981"></a>

## FTraceService::OnSecure

Source/Runtime/Engine/Public/TraceService.h, строка 34 · prototype

```
void FTraceService::OnSecure(const FTraceControlSecure & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358331)

<a id="sym-1388982"></a>

## FTraceService::HandleSendUri

Source/Runtime/Engine/Public/TraceService.h, строка 42 · prototype

```
void FTraceService::HandleSendUri(const FTraceControlSend & Message)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358324)

Комментарий исходника

```
Allows for overriding handling of how to connect when a send message is received. Default implementation
assumes uri is a valid host name and tries to establish a regular socket connection.
@param Message Request that was received
```

<a id="sym-1388983"></a>

## FTraceService::FillTraceStatusMessage

Source/Runtime/Engine/Public/TraceService.h, строка 46 · prototype

```
void FTraceService::FillTraceStatusMessage(FTraceControlStatus * Message)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358312)

<a id="sym-1388984"></a>

## UE::FTreeParser::Parse

Source/Runtime/Engine/Public/TreeParser.h, строка 28 · function

```
EParseAction UE::FTreeParser::Parse(TNodeType InNode,TGetNumChildren GetNumChildren,TGetChild GetChild,TEnterFunc EnterFunc,TExitFunc ExitFunc)
```

AST · строки 28–54

```
30 Объявляет — TOverrideVoidReturnInvoker EnterFuncInvoker(EParseAction::Continue, EnterFunc);
31 Объявляет — const EParseAction EnterParseAction = EnterFuncInvoker(InNode);
33 Если (EnterParseAction == EParseAction::Break)
35   Возвращает EParseAction::Break
38 Если (EnterParseAction == EParseAction::Continue)
40   Цикл — for (int32 ChildIndex = 0; ChildIndex < GetNumChildren(InNode); ChildIndex++)
42     Объявляет — TNodeType ChildNode = GetChild(InNode, ChildIndex);
43     Если (Parse(ChildNode, GetNumChildren, GetChild, EnterFunc, ExitFunc) == EParseAction::Break)
45       Возвращает EParseAction::Break
49   Объявляет — TOverrideVoidReturnInvoker ExitFuncInvoker(EParseAction::Continue, ExitFunc);
50   Возвращает ExitFuncInvoker(InNode)
53 Возвращает EParseAction::Continue
```

<a id="sym-1388985"></a>

## UE::FTreeParser::ParseRooted

Source/Runtime/Engine/Public/TreeParser.h, строка 67 · function

```
EParseAction UE::FTreeParser::ParseRooted(TNodeType InRootNode,TGetNumChildren GetNumChildren,TGetChild GetChild,TEnterFunc EnterFunc,TExitFunc ExitFunc)
```

AST · строки 67–70

```
69 Возвращает Parse<TNodeType>(InRootNode, GetNumChildren, GetChild, EnterFunc, ExitFunc)
```

<a id="sym-1388986"></a>

## UE::FTreeParser::ParseRooted

Source/Runtime/Engine/Public/TreeParser.h, строка 73 · function

```
EParseAction UE::FTreeParser::ParseRooted(TProfile::TNodeType InRootNode,TProfile & InProfile,TEnterFunc EnterFunc,TExitFunc ExitFunc)
```

AST · строки 73–87

```
75 Возвращает ParseRooted( InRootNode, [&InProfile](TProfile::TNodeType InNodeIndex) { return InProfile.GetNumChildren(InNodeIndex); }, [&InProfile](TProfile::TNodeType InNodeIndex, TProfile::TNodeType InChildNodeIndex) { return InProfile.GetChild(InNodeIndex, InChildNodeIndex); }, EnterFunc, ExitFunc)
```

<a id="sym-1388987"></a>

## UE::FTreeParser::ParseRooted::__anonfcfda95e0102

Source/Runtime/Engine/Public/TreeParser.h, строка 78 · function

```
UE::FTreeParser::ParseRooted::__anonfcfda95e0102(TProfile::TNodeType InNodeIndex)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [&InProfile]
79 Возвращает InProfile.GetNumChildren(InNodeIndex)
```

<a id="sym-1388988"></a>

## UE::FTreeParser::ParseRooted::__anonfcfda95e0202

Source/Runtime/Engine/Public/TreeParser.h, строка 82 · function

```
UE::FTreeParser::ParseRooted::__anonfcfda95e0202(TProfile::TNodeType InNodeIndex, TProfile::TNodeType InChildNodeIndex)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [&InProfile]
83 Возвращает InProfile.GetChild(InNodeIndex, InChildNodeIndex)
```

<a id="sym-1388989"></a>

## UE::FTreeParser::ParseDirectedAcyclic

Source/Runtime/Engine/Public/TreeParser.h, строка 100 · function

```
EParseAction UE::FTreeParser::ParseDirectedAcyclic(TNodeType InRootNode,TGetNumChildren GetNumChildren,TGetChild GetChild,TEnterFunc EnterFunc,TExitFunc ExitFunc)
```

AST · строки 100–118

```
102 Объявляет — TSet<TNodeType> VisitedNodes;
103 Возвращает ParseRooted<TNodeType>( InRootNode, GetNumChildren, GetChild, [&EnterFunc, &VisitedNodes](TNodeType Node) { bool bWasAlreadyInSet; VisitedNodes.Add(Node, &bWasAlreadyInSet); if (!bWasAlreadyInSet) { EnterFunc(Node); return EParseAction::Continue; } return EParseAction::Skip; }, ExitFunc)
```

<a id="sym-1388990"></a>

## UE::FTreeParser::ParseDirectedAcyclic::__anonfcfda95e0302

Source/Runtime/Engine/Public/TreeParser.h, строка 106 · function

```
UE::FTreeParser::ParseDirectedAcyclic::__anonfcfda95e0302(TNodeType Node)
```

Лямбда AST · строки 106–117

```
105 Захват лямбды — [&EnterFunc, &VisitedNodes]
107 Объявляет — bool bWasAlreadyInSet;
108 Вызывает VisitedNodes.Add(Node, &bWasAlreadyInSet)
110 Если (!bWasAlreadyInSet)
112   Вызывает EnterFunc(Node)
113   Возвращает EParseAction::Continue
116 Возвращает EParseAction::Skip
```

<a id="sym-1388991"></a>

## UE::FTreeParser::ParseDirectedAcyclic

Source/Runtime/Engine/Public/TreeParser.h, строка 121 · function

```
EParseAction UE::FTreeParser::ParseDirectedAcyclic(TProfile::TNodeType InRootNode,TProfile & InProfile,TEnterFunc EnterFunc,TExitFunc ExitFunc)
```

AST · строки 121–135

```
123 Возвращает ParseDirectedAcyclic( InRootNode, [&InProfile](TProfile::TNodeType InNodeIndex) { return InProfile.GetNumChildren(InNodeIndex); }, [&InProfile](TProfile::TNodeType InNodeIndex, TProfile::TNodeType InChildNodeIndex) { return InProfile.GetChild(InNodeIndex, InChildNodeIndex); }, EnterFunc, ExitFunc)
```

<a id="sym-1388992"></a>

## UE::FTreeParser::ParseDirectedAcyclic::__anonfcfda95e0402

Source/Runtime/Engine/Public/TreeParser.h, строка 126 · function

```
UE::FTreeParser::ParseDirectedAcyclic::__anonfcfda95e0402(TProfile::TNodeType InNodeIndex)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [&InProfile]
127 Возвращает InProfile.GetNumChildren(InNodeIndex)
```

<a id="sym-1388993"></a>

## UE::FTreeParser::ParseDirectedAcyclic::__anonfcfda95e0502

Source/Runtime/Engine/Public/TreeParser.h, строка 130 · function

```
UE::FTreeParser::ParseDirectedAcyclic::__anonfcfda95e0502(TProfile::TNodeType InNodeIndex, TProfile::TNodeType InChildNodeIndex)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [&InProfile]
131 Возвращает InProfile.GetChild(InNodeIndex, InChildNodeIndex)
```

<a id="sym-1388994"></a>

## GetTypeHash

Source/Runtime/Engine/Public/UniversalObjectLocators/ActorLocatorFragment.h, строка 44 · function

```
uint32 GetTypeHash(const FActorLocatorFragment & A)
```

Возвращает результат GetTypeHash с аргументами A.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает GetTypeHash(A.Path)
```

<a id="sym-1388995"></a>

## operator ==

Source/Runtime/Engine/Public/UniversalObjectLocators/ActorLocatorFragment.h, строка 49 · function

```
bool operator ==(const FActorLocatorFragment & A,const FActorLocatorFragment & B)
```

Результат определяет оператор == для левого операнда A.Path и правого операнда B.Path.

AST · строки 49–52

```
51 Возвращает A.Path == B.Path
```

<a id="sym-1388996"></a>

## FActorLocatorFragment::Resolve

Source/Runtime/Engine/Public/UniversalObjectLocators/ActorLocatorFragment.h, строка 54 · prototype

```
UE::UniversalObjectLocator::FResolveResult FActorLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358386)

<a id="sym-1388997"></a>

## FActorLocatorFragment::Initialize

Source/Runtime/Engine/Public/UniversalObjectLocators/ActorLocatorFragment.h, строка 55 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FActorLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358390)

<a id="sym-1388998"></a>

## FActorLocatorFragment::ToString

Source/Runtime/Engine/Public/UniversalObjectLocators/ActorLocatorFragment.h, строка 57 · prototype

```
void FActorLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358388)

<a id="sym-1388999"></a>

## FActorLocatorFragment::TryParseString

Source/Runtime/Engine/Public/UniversalObjectLocators/ActorLocatorFragment.h, строка 58 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FActorLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358389)

<a id="sym-1389000"></a>

## FActorLocatorFragment::ComputePriority

Source/Runtime/Engine/Public/UniversalObjectLocators/ActorLocatorFragment.h, строка 60 · prototype

```
uint32 FActorLocatorFragment::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358391)


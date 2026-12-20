# Записи 1290001–1291000

[По модулям](README.md) · [Предыдущий том](symbols-1290.md) · [Следующий том](symbols-1292.md)

<a id="sym-1290001"></a>

## FCurveOwnerInterface::GetClampedLinearColorValue

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 65 · function

```
FLinearColor FCurveOwnerInterface::GetClampedLinearColorValue(float InTime) const
```

AST · строки 65–68

```
67 Возвращает FLinearColor::Black
```

<a id="sym-1290002"></a>

## FCurveOwnerInterface::HasAnyAlphaKeys

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 71 · function

```
bool FCurveOwnerInterface::HasAnyAlphaKeys() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-1290003"></a>

## FCurveOwnerInterface::IsValidCurve

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 77 · prototype

```
bool FCurveOwnerInterface::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1290004"></a>

## FCurveOwnerInterface::GetCurveColor

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 80 · prototype

```
FLinearColor FCurveOwnerInterface::GetCurveColor(FRichCurveEditInfo CurveInfo) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324032)

Комментарий исходника

```
@return Color for this curve
```

<a id="sym-1290005"></a>

## FCurveOwnerInterface::RepointCurveOwner

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 83 · function

```
bool FCurveOwnerInterface::RepointCurveOwner(const FPackageReloadedEvent & InPackageReloadedEvent,FCurveOwnerInterface * & OutNewCurveOwner) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-1290006"></a>

## FCurveOwnerInterface::RepointCurveOwnerAsset

Source/Runtime/Engine/Classes/Curves/CurveOwnerInterface.h, строка 91 · function

```
bool FCurveOwnerInterface::RepointCurveOwnerAsset(const FPackageReloadedEvent & InPackageReloadedEvent,const AssetType * InCurveOwnerAsset,FCurveOwnerInterface * & OutNewCurveOwner)
```

AST · строки 91–97

```
93 Объявляет — AssetType* NewCurveOwnerAsset = nullptr;
94 Объявляет — const bool bDidRepoint = InPackageReloadedEvent.GetRepointedObject(InCurveOwnerAsset, NewCurveOwnerAsset);
95 Записывает в OutNewCurveOwner значение NewCurveOwnerAsset
96 Возвращает bDidRepoint
```

<a id="sym-1290007"></a>

## FRuntimeVectorCurve::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/CurveVector.h, строка 14 · prototype

```
FRuntimeVectorCurve::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290008"></a>

## FRuntimeVectorCurve::GetValue

Source/Runtime/Engine/Classes/Curves/CurveVector.h, строка 22 · prototype

```
FVector FRuntimeVectorCurve::GetValue(float InTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324033)

<a id="sym-1290009"></a>

## FRuntimeVectorCurve::GetRichCurve

Source/Runtime/Engine/Classes/Curves/CurveVector.h, строка 25 · prototype

```
FRichCurve * FRuntimeVectorCurve::GetRichCurve(int32 Index)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324034)

Комментарий исходника

```
Get the current curve struct
```

<a id="sym-1290010"></a>

## FRuntimeVectorCurve::GetRichCurveConst

Source/Runtime/Engine/Classes/Curves/CurveVector.h, строка 26 · prototype

```
const FRichCurve * FRuntimeVectorCurve::GetRichCurveConst(int32 Index) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324035)

<a id="sym-1290011"></a>

## UCurveVector::GetVectorValue

Source/Runtime/Engine/Classes/Curves/CurveVector.h, строка 40 · prototype

```
FVector UCurveVector::GetVectorValue(float InTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324037)

Комментарий исходника

```
Evaluate this float curve at the specified time
```

<a id="sym-1290012"></a>

## UCurveVector::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveVector.h, строка 44 · prototype

```
TArray<FRichCurveEditInfoConst> UCurveVector::GetCurves() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324038)

Комментарий исходника

```
Begin FCurveOwnerInterface
```

<a id="sym-1290013"></a>

## UCurveVector::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveVector.h, строка 45 · prototype

```
void UCurveVector::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324039)

<a id="sym-1290014"></a>

## UCurveVector::GetCurves

Source/Runtime/Engine/Classes/Curves/CurveVector.h, строка 46 · prototype

```
TArray<FRichCurveEditInfo> UCurveVector::GetCurves()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324040)

<a id="sym-1290015"></a>

## UCurveVector::operator ==

Source/Runtime/Engine/Classes/Curves/CurveVector.h, строка 49 · prototype

```
bool UCurveVector::operator ==(const UCurveVector & Curve) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324041)

Комментарий исходника

```
Determine if Curve is the same
```

<a id="sym-1290016"></a>

## UCurveVector::IsValidCurve

Source/Runtime/Engine/Classes/Curves/CurveVector.h, строка 51 · prototype

```
bool UCurveVector::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324042)

<a id="sym-1290017"></a>

## FIndexedCurve::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 19 · function

```
FIndexedCurve::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 19–24

```
24 Пустое тело функции.
```

<a id="sym-1290018"></a>

## FIndexedCurve::~FIndexedCurve

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 26 · prototype

```
FIndexedCurve::~FIndexedCurve()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1290019"></a>

## FIndexedCurve::GetIndexSafe

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 31 · prototype

```
int32 FIndexedCurve::GetIndexSafe(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324043)

Комментарий исходника

```
Gets the index of a handle, checks if the key handle is valid first.
```

<a id="sym-1290020"></a>

## FIndexedCurve::GetKeyHandleIterator

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 34 · function

```
TArray<FKeyHandle>::TConstIterator FIndexedCurve::GetKeyHandleIterator() const
```

AST · строки 34–38

```
36 Вызывает EnsureAllIndicesHaveHandles()
37 Возвращает KeyHandlesToIndices.CreateConstIterator()
```

<a id="sym-1290021"></a>

## FIndexedCurve::GetNumKeys

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 41 · prototype

```
int32 FIndexedCurve::GetNumKeys() const
```

Явное объявление · строки 41–41

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290022"></a>

## FIndexedCurve::SetKeyTime

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 44 · prototype

```
void FIndexedCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

Явное объявление · строки 44–44

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290023"></a>

## FIndexedCurve::GetKeyTime

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 47 · prototype

```
float FIndexedCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

Явное объявление · строки 47–47

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290024"></a>

## FIndexedCurve::Duplicate

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 50 · prototype

```
FIndexedCurve * FIndexedCurve::Duplicate() const
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290025"></a>

## FIndexedCurve::IsKeyHandleValid

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 53 · prototype

```
bool FIndexedCurve::IsKeyHandleValid(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324044)

Комментарий исходника

```
Checks to see if the key handle is valid for this curve.
```

<a id="sym-1290026"></a>

## FIndexedCurve::GetFirstKeyHandle

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 56 · function

```
FKeyHandle FIndexedCurve::GetFirstKeyHandle() const
```

AST · строки 56–56

```
56 Возвращает (GetNumKeys() > 0 ? GetKeyHandle(0) : FKeyHandle::Invalid())
```

<a id="sym-1290027"></a>

## FIndexedCurve::GetLastKeyHandle

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 59 · function

```
FKeyHandle FIndexedCurve::GetLastKeyHandle() const
```

AST · строки 59–59

```
59 Объявляет — const int32 NumKeys = GetNumKeys();
59 Возвращает (NumKeys > 0 ? GetKeyHandle(NumKeys-1) : FKeyHandle::Invalid())
```

<a id="sym-1290028"></a>

## FIndexedCurve::GetNextKey

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 62 · prototype

```
FKeyHandle FIndexedCurve::GetNextKey(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324046)

Комментарий исходника

```
Get the next key given the key handle
```

<a id="sym-1290029"></a>

## FIndexedCurve::GetPreviousKey

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 65 · prototype

```
FKeyHandle FIndexedCurve::GetPreviousKey(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324047)

Комментарий исходника

```
Get the previous key given the key handle
```

<a id="sym-1290030"></a>

## FIndexedCurve::ShiftCurve

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 68 · prototype

```
void FIndexedCurve::ShiftCurve(float DeltaTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324050)

Комментарий исходника

```
Shifts all keys forwards or backwards in time by an even amount, preserving order
```

<a id="sym-1290031"></a>

## FIndexedCurve::ShiftCurve

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 69 · prototype

```
void FIndexedCurve::ShiftCurve(float DeltaTime,const TSet<FKeyHandle> & KeyHandles)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324051)

<a id="sym-1290032"></a>

## FIndexedCurve::ScaleCurve

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 72 · prototype

```
void FIndexedCurve::ScaleCurve(float ScaleOrigin,float ScaleFactor)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324052)

Комментарий исходника

```
Scales all keys about an origin, preserving order
```

<a id="sym-1290033"></a>

## FIndexedCurve::ScaleCurve

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 73 · prototype

```
void FIndexedCurve::ScaleCurve(float ScaleOrigin,float ScaleFactor,const TSet<FKeyHandle> & KeyHandles)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324053)

<a id="sym-1290034"></a>

## FIndexedCurve::EnsureAllIndicesHaveHandles

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 78 · function

```
void FIndexedCurve::EnsureAllIndicesHaveHandles() const
```

AST · строки 78–78

```
78 Вызывает EnsureAllIndicesHaveHandles_Internal(GetNumKeys())
```

<a id="sym-1290035"></a>

## FIndexedCurve::EnsureIndexHasAHandle

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 79 · function

```
void FIndexedCurve::EnsureIndexHasAHandle(int32 KeyIndex) const
```

Передаёт управление KeyHandlesToIndices.EnsureIndexHasAHandle с аргументами KeyIndex. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает KeyHandlesToIndices.EnsureIndexHasAHandle(KeyIndex)
```

<a id="sym-1290036"></a>

## FIndexedCurve::EnsureAllIndicesHaveHandles_Internal

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 82 · prototype

```
void FIndexedCurve::EnsureAllIndicesHaveHandles_Internal(int32 NumKeys) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324045)

<a id="sym-1290037"></a>

## FIndexedCurve::FindIndex

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 87 · function

```
const int32 * FIndexedCurve::FindIndex(FKeyHandle KeyHandle) const
```

Возвращает результат KeyHandlesToIndices.Find с аргументами KeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает KeyHandlesToIndices.Find(KeyHandle)
```

<a id="sym-1290038"></a>

## FIndexedCurve::GetIndex

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 90 · prototype

```
int32 FIndexedCurve::GetIndex(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324048)

Комментарий исходника

```
Gets the index of a handle.
```

<a id="sym-1290039"></a>

## FIndexedCurve::GetKeyHandle

Source/Runtime/Engine/Classes/Curves/IndexedCurve.h, строка 93 · prototype

```
FKeyHandle FIndexedCurve::GetKeyHandle(int32 KeyIndex) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324049)

Комментарий исходника

```
Internal tool to get a handle from an index.
```

<a id="sym-1290040"></a>

## FIntegralKey::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 16 · function

```
FIntegralKey::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 16–22

```
22 Пустое тело функции.
```

<a id="sym-1290041"></a>

## FIntegralCurve::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 39 · function

```
FIntegralCurve::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 39–48

```
48 Пустое тело функции.
```

<a id="sym-1290042"></a>

## FIntegralCurve::~FIntegralCurve

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 51 · prototype

```
FIntegralCurve::~FIntegralCurve()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1290043"></a>

## FIntegralCurve::GetNumKeys

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 54 · function

```
int32 FIntegralCurve::GetNumKeys() const
```

Возвращает результат Keys.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает Keys.Num()
```

<a id="sym-1290044"></a>

## FIntegralCurve::Duplicate

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 57 · function

```
FIndexedCurve * FIntegralCurve::Duplicate() const
```

AST · строки 57–57

```
57 Возвращает new FIntegralCurve(*this)
```

<a id="sym-1290045"></a>

## FIntegralCurve::Evaluate

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 60 · prototype

```
int32 FIntegralCurve::Evaluate(float Time,int32 InDefaultValue=0) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324054)

Комментарий исходника

```
Evaluates the value of an array of keys at a time
```

<a id="sym-1290046"></a>

## FIntegralCurve::HasAnyData

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 65 · function

```
bool FIntegralCurve::HasAnyData() const
```

AST · строки 65–68

```
67 Возвращает DefaultValue != MAX_int32 || Keys.Num()
```

<a id="sym-1290047"></a>

## FIntegralCurve::GetKeyIterator

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 71 · prototype

```
TArray<FIntegralKey>::TConstIterator FIntegralCurve::GetKeyIterator() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324055)

Комментарий исходника

```
Const iterator for the keys, so the indices and handles stay valid
```

<a id="sym-1290048"></a>

## FIntegralCurve::AddKey

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 79 · prototype

```
FKeyHandle FIntegralCurve::AddKey(float InTime,int32 InValue,FKeyHandle KeyHandle=FKeyHandle ())
```

[Разбор связанной реализации](symbols-1325.md#sym-1324056)

Комментарий исходника

```
Add a new key to the curve with the supplied Time and Value.

@param KeyHandle Optionally can specify what handle this new key should have, otherwise, it'll make a new one
@return The handle of the new key
```

<a id="sym-1290049"></a>

## FIntegralCurve::DeleteKey

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 82 · prototype

```
void FIntegralCurve::DeleteKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324057)

Комментарий исходника

```
Remove the specified key from the curve.
```

<a id="sym-1290050"></a>

## FIntegralCurve::UpdateOrAddKey

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 85 · prototype

```
FKeyHandle FIntegralCurve::UpdateOrAddKey(float InTime,int32 Value,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324058)

Комментарий исходника

```
Finds the key at InTime, and updates its value. If it can't find the key within the KeyTimeTolerance, it adds one at that time
```

<a id="sym-1290051"></a>

## FIntegralCurve::SetKeyTime

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 88 · prototype

```
void FIntegralCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324059)

Комментарий исходника

```
Move a key to a new time.
```

<a id="sym-1290052"></a>

## FIntegralCurve::GetKeyTime

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 91 · prototype

```
float FIntegralCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324060)

Комментарий исходника

```
Get the time for the Key with the specified index.
```

<a id="sym-1290053"></a>

## FIntegralCurve::SetKeyValue

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 94 · prototype

```
void FIntegralCurve::SetKeyValue(FKeyHandle KeyHandle,int32 NewValue)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324061)

Комментарий исходника

```
Set the value of the key with the specified index.
```

<a id="sym-1290054"></a>

## FIntegralCurve::GetKeyValue

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 97 · prototype

```
int32 FIntegralCurve::GetKeyValue(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324062)

Комментарий исходника

```
Get the value for the Key with the specified index.
```

<a id="sym-1290055"></a>

## FIntegralCurve::SetDefaultValue

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 100 · function

```
void FIntegralCurve::SetDefaultValue(int32 InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1290056"></a>

## FIntegralCurve::GetDefaultValue

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 103 · function

```
int32 FIntegralCurve::GetDefaultValue() const
```

AST · строки 103–103

```
103 Возвращает DefaultValue
```

<a id="sym-1290057"></a>

## FIntegralCurve::ClearDefaultValue

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 106 · function

```
void FIntegralCurve::ClearDefaultValue()
```

Выполняет присваивание DefaultValue из MAX_int32. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в DefaultValue значение MAX_int32
```

<a id="sym-1290058"></a>

## FIntegralCurve::SetUseDefaultValueBeforeFirstKey

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 109 · function

```
void FIntegralCurve::SetUseDefaultValueBeforeFirstKey(bool InbUseDefaultValueBeforeFirstKey)
```

Выполняет присваивание bUseDefaultValueBeforeFirstKey из InbUseDefaultValueBeforeFirstKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в bUseDefaultValueBeforeFirstKey значение InbUseDefaultValueBeforeFirstKey
```

<a id="sym-1290059"></a>

## FIntegralCurve::GetUseDefaultValueBeforeFirstKey

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 112 · function

```
bool FIntegralCurve::GetUseDefaultValueBeforeFirstKey() const
```

AST · строки 112–112

```
112 Возвращает bUseDefaultValueBeforeFirstKey
```

<a id="sym-1290060"></a>

## FIntegralCurve::GetKey

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 115 · prototype

```
FIntegralKey & FIntegralCurve::GetKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324063)

Комментарий исходника

```
Functions for getting keys based on handles
```

<a id="sym-1290061"></a>

## FIntegralCurve::GetKey

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 116 · prototype

```
FIntegralKey FIntegralCurve::GetKey(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324064)

<a id="sym-1290062"></a>

## FIntegralCurve::FindKey

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 118 · prototype

```
FKeyHandle FIntegralCurve::FindKey(float KeyTime,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324065)

<a id="sym-1290063"></a>

## FIntegralCurve::FindKeyBeforeOrAt

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 121 · prototype

```
FKeyHandle FIntegralCurve::FindKeyBeforeOrAt(float KeyTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324066)

Комментарий исходника

```
Gets the handle for the last key which is at or before the time requested.  If there are no keys at or before the requested time, an invalid handle is returned.
```

<a id="sym-1290064"></a>

## FIntegralCurve::RemoveRedundantKeys

Source/Runtime/Engine/Classes/Curves/IntegralCurve.h, строка 124 · prototype

```
void FIntegralCurve::RemoveRedundantKeys()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324067)

Комментарий исходника

```
Tries to reduce the number of keys required for accurate evaluation (zero error threshold)
```

<a id="sym-1290065"></a>

## FKeyHandle::FKeyHandle

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 16 · prototype

```
FKeyHandle::FKeyHandle()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 39](symbols-1325.md#sym-1324070)

<a id="sym-1290066"></a>

## FKeyHandle::Invalid

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 18 · prototype

```
FKeyHandle FKeyHandle::Invalid()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324070)

<a id="sym-1290067"></a>

## FKeyHandle::IsValid

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 20 · prototype

```
bool FKeyHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324071)

<a id="sym-1290068"></a>

## FKeyHandle::operator bool

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 22 · function

```
FKeyHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–22

```
22 Возвращает IsValid()
```

<a id="sym-1290069"></a>

## FKeyHandle::operator ==

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 24 · function

```
bool FKeyHandle::operator ==(const FKeyHandle & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 24–27

```
26 Возвращает Index == Other.Index
```

<a id="sym-1290070"></a>

## FKeyHandle::operator !=

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 29 · function

```
bool FKeyHandle::operator !=(const FKeyHandle & Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

AST · строки 29–32

```
31 Возвращает Index != Other.Index
```

<a id="sym-1290071"></a>

## operator <

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 34 · function

```
bool operator <(FKeyHandle A,FKeyHandle B)
```

Результат определяет оператор < для левого операнда A.Index и правого операнда B.Index.

AST · строки 34–37

```
36 Возвращает A.Index < B.Index
```

<a id="sym-1290072"></a>

## operator >

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 39 · function

```
bool operator >(FKeyHandle A,FKeyHandle B)
```

Результат определяет оператор > для левого операнда A.Index и правого операнда B.Index.

AST · строки 39–42

```
41 Возвращает A.Index > B.Index
```

<a id="sym-1290073"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 44 · function

```
uint32 GetTypeHash(const FKeyHandle & Handle)
```

Возвращает результат GetTypeHash с аргументами Handle.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает GetTypeHash(Handle.Index)
```

<a id="sym-1290074"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 49 · function

```
FArchive & operator <<(FArchive & Ar,FKeyHandle & Handle)
```

Границы Ctags · строки 49–53

```
51 Операция — Ar << Handle.Index
52 Возвращает Ar
```

<a id="sym-1290075"></a>

## FKeyHandle::FKeyHandle

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 58 · prototype

```
FKeyHandle::FKeyHandle(uint32 SpecificIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324069)

Комментарий исходника

```
Private constructor from a specific index - only for use in FKeyHandle::Invalid to avoid allocating new handles unnecessarily
```

<a id="sym-1290076"></a>

## FKeyHandleMap::FKeyHandleMap

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 72 · function

```
FKeyHandleMap::FKeyHandleMap()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1290077"></a>

## FKeyHandleMap::FKeyHandleMap

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 75 · function

```
FKeyHandleMap::FKeyHandleMap(const FKeyHandleMap & Other)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1290078"></a>

## FKeyHandleMap::operator =

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 76 · function

```
void FKeyHandleMap::operator =(const FKeyHandleMap & Other)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1290079"></a>

## FKeyHandleMap::Initialize

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 79 · prototype

```
void FKeyHandleMap::Initialize(TArrayView<const FKeyHandle> InKeyHandles)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324072)

Комментарий исходника

```
Quickly initializes this map by clearing it and filling with KeyHandles in O(n) time, instead of O(n^2) if Add() was used in a loop.
```

<a id="sym-1290080"></a>

## FKeyHandleMap::Add

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 82 · prototype

```
void FKeyHandleMap::Add(const FKeyHandle & InHandle,int32 InIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324073)

Комментарий исходника

```
TMap functionality
```

<a id="sym-1290081"></a>

## FKeyHandleMap::Empty

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 83 · prototype

```
void FKeyHandleMap::Empty(int32 ExpectedNumElements=0)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324075)

<a id="sym-1290082"></a>

## FKeyHandleMap::Remove

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 84 · prototype

```
void FKeyHandleMap::Remove(const FKeyHandle & InHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324077)

<a id="sym-1290083"></a>

## FKeyHandleMap::Reserve

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 85 · prototype

```
void FKeyHandleMap::Reserve(int32 NumElements)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324076)

<a id="sym-1290084"></a>

## FKeyHandleMap::Find

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 86 · function

```
const int32 * FKeyHandleMap::Find(const FKeyHandle & InHandle) const
```

Возвращает результат KeyHandlesToIndices.Find с аргументами InHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает KeyHandlesToIndices.Find(InHandle)
```

<a id="sym-1290085"></a>

## FKeyHandleMap::FindKey

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 87 · prototype

```
const FKeyHandle * FKeyHandleMap::FindKey(int32 KeyIndex) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324078)

<a id="sym-1290086"></a>

## FKeyHandleMap::Num

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 88 · function

```
int32 FKeyHandleMap::Num() const
```

Возвращает результат KeyHandlesToIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает KeyHandlesToIndices.Num()
```

<a id="sym-1290087"></a>

## FKeyHandleMap::CreateConstIterator

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 89 · function

```
TArray<FKeyHandle>::TConstIterator FKeyHandleMap::CreateConstIterator() const
```

Возвращает результат KeyHandles.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает KeyHandles.CreateConstIterator()
```

<a id="sym-1290088"></a>

## FKeyHandleMap::GetMap

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 90 · function

```
const TMap<FKeyHandle,int32> & FKeyHandleMap::GetMap() const
```

Границы Ctags · строки 90–90

```
90 Возвращает KeyHandlesToIndices
```

<a id="sym-1290089"></a>

## FKeyHandleMap::SetKeyHandles

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 92 · prototype

```
void FKeyHandleMap::SetKeyHandles(int32 Num)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324074)

<a id="sym-1290090"></a>

## FKeyHandleMap::Serialize

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 95 · prototype

```
bool FKeyHandleMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324079)

Комментарий исходника

```
ICPPStructOps implementation
```

<a id="sym-1290091"></a>

## FKeyHandleMap::operator ==

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 96 · function

```
bool FKeyHandleMap::operator ==(const FKeyHandleMap & Other) const
```

Результат определяет оператор == для левого операнда KeyHandles и правого операнда Other.KeyHandles.

AST · строки 96–96

```
96 Возвращает KeyHandles == Other.KeyHandles
```

<a id="sym-1290092"></a>

## FKeyHandleMap::operator !=

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 97 · function

```
bool FKeyHandleMap::operator !=(const FKeyHandleMap & Other) const
```

AST · строки 97–97

```
97 Возвращает !(*this==Other)
```

<a id="sym-1290093"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 99 · function

```
FArchive & operator <<(FArchive & Ar,FKeyHandleMap & P)
```

Границы Ctags · строки 99–103

```
101 Вызывает P.Serialize(Ar)
102 Возвращает Ar
```

<a id="sym-1290094"></a>

## FKeyHandleMap::EnsureAllIndicesHaveHandles

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 106 · prototype

```
void FKeyHandleMap::EnsureAllIndicesHaveHandles(int32 NumIndices)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324080)

Комментарий исходника

```
Ensures that all indices have a valid handle and that there are no handles left to invalid indices
```

<a id="sym-1290095"></a>

## FKeyHandleMap::EnsureIndexHasAHandle

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 109 · prototype

```
void FKeyHandleMap::EnsureIndexHasAHandle(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324081)

Комментарий исходника

```
Ensures a handle exists for the specified Index
```

<a id="sym-1290096"></a>

## FKeyHandleLookupTable::GetIndex

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 147 · prototype

```
int32 FKeyHandleLookupTable::GetIndex(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324082)

Комментарий исходника

```
Get the index that corresponds to the specified key handle

@param KeyHandle		The key handle to retrieve an up to date index for
@return The index that corresponds to this key handle, or INDEX_NONE if the key handle is invalid
```

<a id="sym-1290097"></a>

## FKeyHandleLookupTable::FindOrAddKeyHandle

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 155 · prototype

```
FKeyHandle FKeyHandleLookupTable::FindOrAddKeyHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324083)

Комментарий исходника

```
Attempt to find the handle for the specified index, or allocate a new one if it doesn't have one

@param Index			The index to find or allocate a handle for
@return A valid key handle for the specified index
```

<a id="sym-1290098"></a>

## FKeyHandleLookupTable::MoveHandle

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 163 · prototype

```
void FKeyHandleLookupTable::MoveHandle(int32 OldIndex,int32 NewIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324084)

Комментарий исходника

```
Move the specified handle from its previous index, to its new index

@param OldIndex		The previous index of the handle
@param NewIndex		The new index of the handle
```

<a id="sym-1290099"></a>

## FKeyHandleLookupTable::AllocateHandle

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 171 · prototype

```
FKeyHandle FKeyHandleLookupTable::AllocateHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324085)

Комментарий исходника

```
Allocate a new handle for the specified index

@param Index			The index to associate a handle with
@return A new key handle that corresponds to the specified index
```

<a id="sym-1290100"></a>

## FKeyHandleLookupTable::DeallocateHandle

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 178 · prototype

```
void FKeyHandleLookupTable::DeallocateHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324086)

Комментарий исходника

```
Deallocate the specified index

@param Index			The index to invalidate a handle for
```

<a id="sym-1290101"></a>

## FKeyHandleLookupTable::ReplaceHandle

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 186 · prototype

```
void FKeyHandleLookupTable::ReplaceHandle(int32 Index,FKeyHandle HandleToReplace)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324087)

Комментарий исходника

```
Replaces the key handle at Index with HandleToReplace.
 
@param Index				The index at which to replace the handle
@param HandleToReplace	The key handle to set at the index. Fails if this handle already is in the table.
```

<a id="sym-1290102"></a>

## FKeyHandleLookupTable::Reset

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 191 · prototype

```
void FKeyHandleLookupTable::Reset()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324088)

Комментарий исходника

```
Reset this lookup table, forgetting all key handles and indices
```

<a id="sym-1290103"></a>

## FKeyHandleLookupTable::Serialize

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 194 · prototype

```
bool FKeyHandleLookupTable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324089)

Комментарий исходника

```
ICPPStructOps implementation
```

<a id="sym-1290104"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 195 · function

```
FArchive & operator <<(FArchive & Ar,FKeyHandleLookupTable & P)
```

Границы Ctags · строки 195–199

```
197 Вызывает P.Serialize(Ar)
198 Возвращает Ar
```

<a id="sym-1290105"></a>

## FKeyHandleLookupTable::RelocateKeyHandles

Source/Runtime/Engine/Classes/Curves/KeyHandle.h, строка 204 · prototype

```
void FKeyHandleLookupTable::RelocateKeyHandles(int32 StartAtIndex,int32 DeltaIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324090)

Комментарий исходника

```
Relocate key handles and indices proceeding the specified index by shifting them forwards or backwards
```

<a id="sym-1290106"></a>

## FLinearColorRamp::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 18 · prototype

```
FLinearColorRamp::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290107"></a>

## FLinearColorRamp::IsEmpty

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 22 · prototype

```
UE_API bool FLinearColorRamp::IsEmpty() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324092)

<a id="sym-1290108"></a>

## FLinearColorRamp::Reset

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 23 · prototype

```
UE_API void FLinearColorRamp::Reset()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324093)

<a id="sym-1290109"></a>

## FLinearColorRamp::SetFrom

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 24 · prototype

```
UE_API void FLinearColorRamp::SetFrom(const FLinearColorRamp & Other)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324091)

<a id="sym-1290110"></a>

## FLinearColorRamp::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 26 · prototype

```
FLinearColorRamp::DECLARE_MULTICAST_DELEGATE_OneParam(FOnColorCurveChanged,TArray<FRichCurve * >)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnColorCurveChanged,TArray<FRichCurve * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1290111"></a>

## FLinearColorRamp::GetCurves

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 30 · prototype

```
UE_API TArray<FRichCurveEditInfoConst> FLinearColorRamp::GetCurves() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324095)

Комментарий исходника

```
~ Begin FCurveOwnerInterface interface
```

<a id="sym-1290112"></a>

## FLinearColorRamp::GetCurves

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 31 · prototype

```
UE_API void FLinearColorRamp::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324096)

<a id="sym-1290113"></a>

## FLinearColorRamp::GetCurves

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 32 · prototype

```
UE_API TArray<FRichCurveEditInfo> FLinearColorRamp::GetCurves()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324097)

<a id="sym-1290114"></a>

## FLinearColorRamp::ModifyOwner

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 33 · prototype

```
UE_API void FLinearColorRamp::ModifyOwner()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324098)

<a id="sym-1290115"></a>

## FLinearColorRamp::GetOwners

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 34 · prototype

```
UE_API TArray<const UObject * > FLinearColorRamp::GetOwners() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324099)

<a id="sym-1290116"></a>

## FLinearColorRamp::MakeTransactional

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 35 · prototype

```
UE_API void FLinearColorRamp::MakeTransactional()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324100)

<a id="sym-1290117"></a>

## FLinearColorRamp::OnCurveChanged

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 36 · prototype

```
UE_API void FLinearColorRamp::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324101)

<a id="sym-1290118"></a>

## FLinearColorRamp::IsLinearColorCurve

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 37 · prototype

```
UE_API bool FLinearColorRamp::IsLinearColorCurve() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324102)

<a id="sym-1290119"></a>

## FLinearColorRamp::GetLinearColorValue

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 38 · prototype

```
UE_API FLinearColor FLinearColorRamp::GetLinearColorValue(float InTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324103)

<a id="sym-1290120"></a>

## FLinearColorRamp::HasAnyAlphaKeys

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 39 · prototype

```
UE_API bool FLinearColorRamp::HasAnyAlphaKeys() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324104)

<a id="sym-1290121"></a>

## FLinearColorRamp::IsValidCurve

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 40 · prototype

```
UE_API bool FLinearColorRamp::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324105)

<a id="sym-1290122"></a>

## FLinearColorRamp::GetCurveColor

Source/Runtime/Engine/Classes/Curves/LinearColorRamp.h, строка 41 · prototype

```
UE_API FLinearColor FLinearColorRamp::GetCurveColor(FRichCurveEditInfo CurveInfo) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324106)

<a id="sym-1290123"></a>

## FNameCurveKey::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 18 · prototype

```
FNameCurveKey::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290124"></a>

## FNameCurveKey::FNameCurveKey

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 29 · function

```
FNameCurveKey::FNameCurveKey()
```

AST · строки 29–32

```
30 Инициализирует — : Time(0.0f) , Value(NAME_None)
32 Пустое тело функции.
```

<a id="sym-1290125"></a>

## FNameCurveKey::FNameCurveKey

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 35 · function

```
FNameCurveKey::FNameCurveKey(float InTime,const FName & InValue)
```

AST · строки 35–38

```
36 Инициализирует — : Time(InTime) , Value(InValue)
38 Пустое тело функции.
```

<a id="sym-1290126"></a>

## FNameCurveKey::operator ==

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 44 · prototype

```
bool FNameCurveKey::operator ==(const FNameCurveKey & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324107)

<a id="sym-1290127"></a>

## FNameCurveKey::operator !=

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 45 · prototype

```
bool FNameCurveKey::operator !=(const FNameCurveKey & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324108)

<a id="sym-1290128"></a>

## FNameCurveKey::Serialize

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 46 · prototype

```
bool FNameCurveKey::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324109)

<a id="sym-1290129"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 49 · function

```
FArchive & operator <<(FArchive & Ar,FNameCurveKey & Key)
```

Границы Ctags · строки 49–53

```
51 Вызывает Key.Serialize(Ar)
52 Возвращает Ar
```

<a id="sym-1290130"></a>

## FNameCurve::~FNameCurve

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 88 · prototype

```
GENERATED_USTRUCT_BODY () FNameCurve::~FNameCurve()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1290131"></a>

## FNameCurve::AddKey

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 99 · prototype

```
FKeyHandle FNameCurve::AddKey(float InTime,const FName & InValue,FKeyHandle KeyHandle=FKeyHandle ())
```

[Разбор связанной реализации](symbols-1325.md#sym-1324110)

Комментарий исходника

```
Add a new key to the curve with the supplied Time and Value. Returns the handle of the new key.

@param InTime The time at which to add the key.
@param InValue The value of the key.
@param KeyHandle Optional handle for the new key.
```

<a id="sym-1290132"></a>

## FNameCurve::DeleteKey

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 106 · prototype

```
void FNameCurve::DeleteKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324111)

Комментарий исходника

```
Remove the specified key from the curve.

@param KeyHandle Handle to the key to remove.
```

<a id="sym-1290133"></a>

## FNameCurve::FindKey

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 115 · prototype

```
FKeyHandle FNameCurve::FindKey(float KeyTime,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324112)

Комментарий исходника

```
Finds a key a the specified time.

@param KeyTime The time at which to find the key.
@param KeyTimeTolerance The key time tolerance to use for equality.
@return A handle to the key, or invalid key handle if not found.
```

<a id="sym-1290134"></a>

## FNameCurve::GetKey

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 123 · prototype

```
FNameCurveKey & FNameCurve::GetKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324113)

Комментарий исходника

```
Get a key.

@param KeyHandle The handle of the key to get.
@return The key.
```

<a id="sym-1290135"></a>

## FNameCurve::GetKey

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 124 · prototype

```
FNameCurveKey FNameCurve::GetKey(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324114)

<a id="sym-1290136"></a>

## FNameCurve::GetKeys

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 131 · function

```
const TArray<FNameCurveKey> & FNameCurve::GetKeys() const
```

Границы Ctags · строки 131–134

```
133 Возвращает Keys
```

<a id="sym-1290137"></a>

## FNameCurve::GetKeyTime

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 142 · prototype

```
float FNameCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324115)

Комментарий исходника

```
Get the time for the Key with the specified index.

@param KeyHandle Handle to the key whose time to get.
@return The key's time.
```

<a id="sym-1290138"></a>

## FNameCurve::SetKeyTime

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 150 · prototype

```
void FNameCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324116)

Комментарий исходника

```
Move a key to a new time.

@param KeyHandle The handle of the key to change.
@param NewTime The new time to set on the key.
```

<a id="sym-1290139"></a>

## FNameCurve::UpdateOrAddKey

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 159 · prototype

```
FKeyHandle FNameCurve::UpdateOrAddKey(float InTime,const FName & InValue,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324117)

Комментарий исходника

```
Finds the key at InTime, and updates its value. If it can't find the key within the KeyTimeTolerance, it adds one at that time.

@param InTime The time at which the key should be added or updated.
@param InValue The value of the key.
@param KeyTimeTolerance The tolerance used for key time equality.
```

<a id="sym-1290140"></a>

## FNameCurve::GetNumKeys

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 165 · function

```
int32 FNameCurve::GetNumKeys() const
```

Возвращает результат Keys.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает Keys.Num()
```

<a id="sym-1290141"></a>

## FNameCurve::Duplicate

Source/Runtime/Engine/Classes/Curves/NameCurve.h, строка 168 · function

```
FIndexedCurve * FNameCurve::Duplicate() const
```

AST · строки 168–168

```
168 Возвращает new FNameCurve(*this)
```

<a id="sym-1290142"></a>

## FCurveAttributes::FCurveAttributes

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 48 · function

```
FCurveAttributes::FCurveAttributes()
```

AST · строки 48–54

```
50 Записывает в bHasPreExtrapolation значение 0
51 Записывает в bHasPostExtrapolation значение 0
52 Записывает в PreExtrapolation значение ERichCurveExtrapolation::RCCE_None
53 Записывает в PostExtrapolation значение ERichCurveExtrapolation::RCCE_None
```

<a id="sym-1290143"></a>

## FCurveAttributes::HasPreExtrapolation

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 59 · function

```
bool FCurveAttributes::HasPreExtrapolation() const
```

AST · строки 59–59

```
59 Возвращает bHasPreExtrapolation
```

<a id="sym-1290144"></a>

## FCurveAttributes::HasPostExtrapolation

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 60 · function

```
bool FCurveAttributes::HasPostExtrapolation() const
```

AST · строки 60–60

```
60 Возвращает bHasPostExtrapolation
```

<a id="sym-1290145"></a>

## FCurveAttributes::GetPreExtrapolation

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 65 · function

```
ERichCurveExtrapolation FCurveAttributes::GetPreExtrapolation() const
```

AST · строки 65–65

```
65 Вызывает check(bHasPreExtrapolation)
65 Возвращает PreExtrapolation
```

<a id="sym-1290146"></a>

## FCurveAttributes::GetPostExtrapolation

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 66 · function

```
ERichCurveExtrapolation FCurveAttributes::GetPostExtrapolation() const
```

AST · строки 66–66

```
66 Вызывает check(bHasPostExtrapolation)
66 Возвращает PostExtrapolation
```

<a id="sym-1290147"></a>

## FCurveAttributes::SetPreExtrapolation

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 71 · function

```
FCurveAttributes & FCurveAttributes::SetPreExtrapolation(ERichCurveExtrapolation InPreExtrapolation)
```

Границы Ctags · строки 71–71

```
71 Записывает в bHasPreExtrapolation значение 1
71 Записывает в PreExtrapolation значение InPreExtrapolation
71 Возвращает *this
```

<a id="sym-1290148"></a>

## FCurveAttributes::SetPostExtrapolation

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 72 · function

```
FCurveAttributes & FCurveAttributes::SetPostExtrapolation(ERichCurveExtrapolation InPostExtrapolation)
```

Границы Ctags · строки 72–72

```
72 Записывает в bHasPostExtrapolation значение 1
72 Записывает в PostExtrapolation значение InPostExtrapolation
72 Возвращает *this
```

<a id="sym-1290149"></a>

## FCurveAttributes::UnsetPreExtrapolation

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 76 · function

```
void FCurveAttributes::UnsetPreExtrapolation()
```

Выполняет присваивание bHasPreExtrapolation из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в bHasPreExtrapolation значение 0
```

<a id="sym-1290150"></a>

## FCurveAttributes::UnsetPostExtrapolation

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 77 · function

```
void FCurveAttributes::UnsetPostExtrapolation()
```

Выполняет присваивание bHasPostExtrapolation из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в bHasPostExtrapolation значение 0
```

<a id="sym-1290151"></a>

## FCurveAttributes::MaskCommon

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 82 · function

```
FCurveAttributes FCurveAttributes::MaskCommon(const FCurveAttributes & A,const FCurveAttributes & B)
```

AST · строки 82–97

```
84 Объявляет — FCurveAttributes NewAttributes;
86 Если (A.bHasPreExtrapolation && B.bHasPreExtrapolation && A.PreExtrapolation == B.PreExtrapolation)
88   Вызывает NewAttributes.SetPreExtrapolation(A.PreExtrapolation)
91 Если (A.bHasPostExtrapolation && B.bHasPostExtrapolation && A.PostExtrapolation == B.PostExtrapolation)
93   Вызывает NewAttributes.SetPostExtrapolation(A.PostExtrapolation)
96 Возвращает NewAttributes
```

<a id="sym-1290152"></a>

## operator ==

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 99 · function

```
bool operator ==(const FCurveAttributes & Left,const FCurveAttributes & Right)
```

AST · строки 99–105

```
101 Возвращает Left.bHasPreExtrapolation == Right.bHasPreExtrapolation && Left.bHasPostExtrapolation == Right.bHasPostExtrapolation && (!Left.bHasPreExtrapolation || Left.PreExtrapolation == Right.PreExtrapolation) && (!Left.bHasPostExtrapolation || Left.PostExtrapolation == Right.PostExtrapolation)
```

<a id="sym-1290153"></a>

## operator !=

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 106 · function

```
bool operator !=(const FCurveAttributes & Left,const FCurveAttributes & Right)
```

AST · строки 106–106

```
106 Возвращает !(Left == Right)
```

<a id="sym-1290154"></a>

## FRealCurve::FRealCurve

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 128 · function

```
GENERATED_USTRUCT_BODY () FRealCurve::FRealCurve()
```

AST · строки 128–133

```
129 Инициализирует — : FIndexedCurve() , DefaultValue(MAX_flt) , PreInfinityExtrap(RCCE_Constant) , PostInfinityExtrap(RCCE_Constant)
133 Пустое тело функции.
```

<a id="sym-1290155"></a>

## FRealCurve::HasAnyData

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 140 · function

```
bool FRealCurve::HasAnyData() const
```

AST · строки 140–143

```
142 Возвращает DefaultValue != MAX_flt || GetNumKeys()
```

<a id="sym-1290156"></a>

## FRealCurve::AddKey

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 151 · prototype

```
FKeyHandle FRealCurve::AddKey(float InTime,float InValue,const bool bUnwindRotation=false,FKeyHandle KeyHandle=FKeyHandle ())
```

Явное объявление · строки 151–151

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290157"></a>

## FRealCurve::DeleteKey

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 159 · prototype

```
void FRealCurve::DeleteKey(FKeyHandle KeyHandle)
```

Явное объявление · строки 159–159

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290158"></a>

## FRealCurve::UpdateOrAddKey

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 162 · prototype

```
FKeyHandle FRealCurve::UpdateOrAddKey(float InTime,float InValue,const bool bUnwindRotation=false,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER)
```

Явное объявление · строки 162–162

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290159"></a>

## FRealCurve::FindKey

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 165 · prototype

```
FKeyHandle FRealCurve::FindKey(float KeyTime,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324119)

Комментарий исходника

```
Finds a key a the specified time
```

<a id="sym-1290160"></a>

## FRealCurve::KeyExistsAtTime

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 168 · prototype

```
bool FRealCurve::KeyExistsAtTime(float KeyTime,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324120)

Комментарий исходника

```
True if a key exists already, false otherwise
```

<a id="sym-1290161"></a>

## FRealCurve::SetKeyValue

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 171 · prototype

```
void FRealCurve::SetKeyValue(FKeyHandle KeyHandle,float NewValue,bool bAutoSetTangents=true)
```

Явное объявление · строки 171–171

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290162"></a>

## FRealCurve::GetKeyValue

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 174 · prototype

```
float FRealCurve::GetKeyValue(FKeyHandle KeyHandle) const
```

Явное объявление · строки 174–174

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290163"></a>

## FRealCurve::GetKeyTimeValuePair

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 177 · prototype

```
TPair<float,float> FRealCurve::GetKeyTimeValuePair(FKeyHandle KeyHandle) const
```

Явное объявление · строки 177–177

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290164"></a>

## FRealCurve::SetKeyInterpMode

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 179 · prototype

```
void FRealCurve::SetKeyInterpMode(FKeyHandle KeyHandle,ERichCurveInterpMode NewInterpMode)
```

Явное объявление · строки 179–179

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290165"></a>

## FRealCurve::SetDefaultValue

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 182 · function

```
void FRealCurve::SetDefaultValue(float InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1290166"></a>

## FRealCurve::GetDefaultValue

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 185 · function

```
float FRealCurve::GetDefaultValue() const
```

AST · строки 185–185

```
185 Возвращает DefaultValue
```

<a id="sym-1290167"></a>

## FRealCurve::ClearDefaultValue

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 188 · function

```
void FRealCurve::ClearDefaultValue()
```

Выполняет присваивание DefaultValue из MAX_flt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–188

```
188 Записывает в DefaultValue значение MAX_flt
```

<a id="sym-1290168"></a>

## FRealCurve::GetKeyInterpMode

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 190 · prototype

```
ERichCurveInterpMode FRealCurve::GetKeyInterpMode(FKeyHandle KeyHandle) const
```

Явное объявление · строки 190–190

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290169"></a>

## FRealCurve::GetTimeRange

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 193 · prototype

```
void FRealCurve::GetTimeRange(float & MinTime,float & MaxTime) const
```

Явное объявление · строки 193–193

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290170"></a>

## FRealCurve::GetValueRange

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 196 · prototype

```
void FRealCurve::GetValueRange(float & MinValue,float & MaxValue) const
```

Явное объявление · строки 196–196

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290171"></a>

## FRealCurve::Reset

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 199 · prototype

```
void FRealCurve::Reset()
```

Явное объявление · строки 199–199

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290172"></a>

## FRealCurve::RemapTimeValue

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 202 · prototype

```
void FRealCurve::RemapTimeValue(float & InTime,float & CycleValueOffset) const
```

Явное объявление · строки 202–202

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290173"></a>

## FRealCurve::Eval

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 205 · prototype

```
float FRealCurve::Eval(float InTime,float InDefaultValue=0.0f) const
```

Явное объявление · строки 205–205

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290174"></a>

## FRealCurve::ReadjustTimeRange

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 208 · prototype

```
void FRealCurve::ReadjustTimeRange(float NewMinTimeRange,float NewMaxTimeRange,bool bInsert,float OldStartTime,float OldEndTime)
```

Явное объявление · строки 208–208

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290175"></a>

## FRealCurve::BakeCurve

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 211 · prototype

```
void FRealCurve::BakeCurve(float SampleRate)
```

Явное объявление · строки 211–211

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290176"></a>

## FRealCurve::BakeCurve

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 212 · prototype

```
void FRealCurve::BakeCurve(float SampleRate,float FirstKeyTime,float LastKeyTime)
```

Явное объявление · строки 212–212

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290177"></a>

## FRealCurve::RemoveRedundantKeys

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 215 · prototype

```
void FRealCurve::RemoveRedundantKeys(float Tolerance,FFrameRate SampleRate=FFrameRate (0,0))
```

Явное объявление · строки 215–215

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290178"></a>

## FRealCurve::RemoveRedundantKeys

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 216 · prototype

```
void FRealCurve::RemoveRedundantKeys(float Tolerance,float FirstKeyTime,float LastKeyTime,FFrameRate SampleRate=FFrameRate (0,0))
```

Явное объявление · строки 216–216

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290179"></a>

## FRealCurve::CycleTime

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 219 · prototype

```
void FRealCurve::CycleTime(float MinTime,float MaxTime,float & InTime,int & CycleCount)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324118)

<a id="sym-1290180"></a>

## FRealCurve::GetKeyIndex

Source/Runtime/Engine/Classes/Curves/RealCurve.h, строка 220 · prototype

```
int32 FRealCurve::GetKeyIndex(float KeyTime,float KeyTimeTolerance) const
```

Явное объявление · строки 220–220

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1290181"></a>

## FRichCurveKey::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 82 · prototype

```
FRichCurveKey::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290182"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 120 · function

```
FRichCurveKey::FRichCurveKey()
```

AST · строки 120–130

```
121 Инициализирует — : InterpMode(RCIM_Linear) , TangentMode(RCTM_Auto) , TangentWeightMode(RCTWM_WeightedNone) , Time(0.f) , Value(0.f) , ArriveTangent(0.f) , ArriveTangentWeight(0.f) , LeaveTangent(0.f) , LeaveTangentWeight(0.f)
130 Пустое тело функции.
```

<a id="sym-1290183"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 132 · function

```
FRichCurveKey::FRichCurveKey(float InTime,float InValue)
```

AST · строки 132–142

```
133 Инициализирует — : InterpMode(RCIM_Linear) , TangentMode(RCTM_Auto) , TangentWeightMode(RCTWM_WeightedNone) , Time(InTime) , Value(InValue) , ArriveTangent(0.f) , ArriveTangentWeight(0.f) , LeaveTangent(0.f) , LeaveTangentWeight(0.f)
142 Пустое тело функции.
```

<a id="sym-1290184"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 144 · function

```
FRichCurveKey::FRichCurveKey(float InTime,float InValue,float InArriveTangent,const float InLeaveTangent,ERichCurveInterpMode InInterpMode)
```

AST · строки 144–154

```
145 Инициализирует — : InterpMode(InInterpMode) , TangentMode(RCTM_Auto) , TangentWeightMode(RCTWM_WeightedNone) , Time(InTime) , Value(InValue) , ArriveTangent(InArriveTangent) , ArriveTangentWeight(0.f) , LeaveTangent(InLeaveTangent) , LeaveTangentWeight(0.f)
154 Пустое тело функции.
```

<a id="sym-1290185"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 157 · prototype

```
FRichCurveKey::FRichCurveKey(const FInterpCurvePoint<float> & InPoint)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324122)

Комментарий исходника

```
Conversion constructor
```

<a id="sym-1290186"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 158 · prototype

```
FRichCurveKey::FRichCurveKey(const FInterpCurvePoint<FVector2D> & InPoint,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324123)

<a id="sym-1290187"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 159 · prototype

```
FRichCurveKey::FRichCurveKey(const FInterpCurvePoint<FVector> & InPoint,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324124)

<a id="sym-1290188"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 160 · prototype

```
FRichCurveKey::FRichCurveKey(const FInterpCurvePoint<FTwoVectors> & InPoint,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324125)

<a id="sym-1290189"></a>

## FRichCurveKey::Serialize

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 163 · prototype

```
bool FRichCurveKey::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324126)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1290190"></a>

## FRichCurveKey::operator ==

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 164 · prototype

```
bool FRichCurveKey::operator ==(const FRichCurveKey & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324127)

<a id="sym-1290191"></a>

## FRichCurveKey::operator !=

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 165 · prototype

```
bool FRichCurveKey::operator !=(const FRichCurveKey & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324128)

<a id="sym-1290192"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 167 · function

```
FArchive & operator <<(FArchive & Ar,FRichCurveKey & P)
```

Границы Ctags · строки 167–171

```
169 Вызывает P.Serialize(Ar)
170 Возвращает Ar
```

<a id="sym-1290193"></a>

## FRichCurve::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 201 · prototype

```
FRichCurve::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290194"></a>

## FRichCurve::GetConstRefOfKeys

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 209 · prototype

```
const TArray<FRichCurveKey> & FRichCurve::GetConstRefOfKeys() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324130)

Комментарий исходника

```
Gets a const reference of the keys, so indices and handles can't be meddled with
```

<a id="sym-1290195"></a>

## FRichCurve::GetKeyIterator

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 212 · prototype

```
TArray<FRichCurveKey>::TConstIterator FRichCurve::GetKeyIterator() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324131)

Комментарий исходника

```
Const iterator for the keys, so the indices and handles stay valid
```

<a id="sym-1290196"></a>

## FRichCurve::GetKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 215 · prototype

```
FRichCurveKey & FRichCurve::GetKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324132)

Комментарий исходника

```
Functions for getting keys based on handles
```

<a id="sym-1290197"></a>

## FRichCurve::GetKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 216 · prototype

```
FRichCurveKey FRichCurve::GetKey(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324133)

<a id="sym-1290198"></a>

## FRichCurve::GetKeyRef

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 217 · prototype

```
const FRichCurveKey & FRichCurve::GetKeyRef(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324134)

<a id="sym-1290199"></a>

## FRichCurve::GetFirstKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 220 · prototype

```
FRichCurveKey FRichCurve::GetFirstKey() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324135)

Комментарий исходника

```
Quick accessors for the first and last keys
```

<a id="sym-1290200"></a>

## FRichCurve::GetLastKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 221 · prototype

```
FRichCurveKey FRichCurve::GetLastKey() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324136)

<a id="sym-1290201"></a>

## FRichCurve::GetFirstMatchingKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 224 · prototype

```
FRichCurveKey * FRichCurve::GetFirstMatchingKey(const TArray<FKeyHandle> & KeyHandles)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324137)

Комментарий исходника

```
Get the first key that matches any of the given key handles.
```

<a id="sym-1290202"></a>

## FRichCurve::AddKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 232 · prototype

```
FKeyHandle FRichCurve::AddKey(float InTime,float InValue,const bool bUnwindRotation=false,FKeyHandle KeyHandle=FKeyHandle ())
```

[Разбор связанной реализации](symbols-1325.md#sym-1324138)

Комментарий исходника

```
Add a new key to the curve with the supplied Time and Value. Returns the handle of the new key.

@param	bUnwindRotation		When true, the value will be treated like a rotation value in degrees, and will automatically be unwound to prevent flipping 360 degrees from the previous key 
@param  KeyHandle			Optionally can specify what handle this new key should have, otherwise, it'll make a new one
```

<a id="sym-1290203"></a>

## FRichCurve::ReserveKeys

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 239 · prototype

```
void FRichCurve::ReserveKeys(const int32 Number)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324139)

Комментарий исходника

```
Reserves keys to be added by AddKey.

@see AddKey
```

<a id="sym-1290204"></a>

## FRichCurve::SetKeys

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 248 · prototype

```
void FRichCurve::SetKeys(const TArray<FRichCurveKey> & InKeys)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324140)

Комментарий исходника

```
Sets the keys with the keys.

Expects that the keys are already sorted.

@see AddKey, DeleteKey
```

<a id="sym-1290205"></a>

## FRichCurve::DeleteKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 256 · prototype

```
void FRichCurve::DeleteKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324141)

Комментарий исходника

```
Remove the specified key from the curve.

@param KeyHandle The handle of the key to remove.
@see AddKey, SetKeys
```

<a id="sym-1290206"></a>

## FRichCurve::UpdateOrAddKey

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 259 · prototype

```
FKeyHandle FRichCurve::UpdateOrAddKey(float InTime,float InValue,const bool bUnwindRotation=false,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324142)

Комментарий исходника

```
Finds the key at InTime, and updates its value. If it can't find the key within the KeyTimeTolerance, it adds one at that time
```

<a id="sym-1290207"></a>

## FRichCurve::SetKeyTime

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 262 · prototype

```
void FRichCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324143)

Комментарий исходника

```
Move a key to a new time.
```

<a id="sym-1290208"></a>

## FRichCurve::GetKeyTime

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 265 · prototype

```
float FRichCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324144)

Комментарий исходника

```
Get the time for the Key with the specified index.
```

<a id="sym-1290209"></a>

## FRichCurve::SetKeyValue

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 268 · prototype

```
void FRichCurve::SetKeyValue(FKeyHandle KeyHandle,float NewValue,bool bAutoSetTangents=true)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324146)

Комментарий исходника

```
Set the value of the specified key
```

<a id="sym-1290210"></a>

## FRichCurve::GetKeyValue

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 271 · prototype

```
float FRichCurve::GetKeyValue(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324147)

Комментарий исходника

```
Returns the value of the specified key
```

<a id="sym-1290211"></a>

## FRichCurve::GetKeyTimeValuePair

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 274 · prototype

```
TPair<float,float> FRichCurve::GetKeyTimeValuePair(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324149)

Комментарий исходника

```
Returns a <Time, Value> pair for the specified key
```

<a id="sym-1290212"></a>

## FRichCurve::IsConstant

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 277 · prototype

```
bool FRichCurve::IsConstant(float Tolerance=UE_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324148)

Комментарий исходника

```
Returns whether the curve is constant or not
```

<a id="sym-1290213"></a>

## FRichCurve::IsEmpty

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 280 · function

```
bool FRichCurve::IsEmpty() const
```

AST · строки 280–280

```
280 Возвращает Keys.Num() == 0
```

<a id="sym-1290214"></a>

## FRichCurve::SetKeyInterpMode

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 283 · prototype

```
void FRichCurve::SetKeyInterpMode(FKeyHandle KeyHandle,ERichCurveInterpMode NewInterpMode)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324150)

Комментарий исходника

```
Set the interp mode of the specified key
```

<a id="sym-1290215"></a>

## FRichCurve::SetKeyInterpMode

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 284 · prototype

```
void FRichCurve::SetKeyInterpMode(FKeyHandle KeyHandle,ERichCurveInterpMode NewInterpMode,bool bAutoSetTangents)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324151)

<a id="sym-1290216"></a>

## FRichCurve::SetKeyTangentMode

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 287 · prototype

```
void FRichCurve::SetKeyTangentMode(FKeyHandle KeyHandle,ERichCurveTangentMode NewTangentMode,bool bAutoSetTangents=true)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324152)

Комментарий исходника

```
Set the tangent mode of the specified key
```

<a id="sym-1290217"></a>

## FRichCurve::SetKeyTangentWeightMode

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 290 · prototype

```
void FRichCurve::SetKeyTangentWeightMode(FKeyHandle KeyHandle,ERichCurveTangentWeightMode NewTangentWeightMode,bool bAutoSetTangents=true)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324153)

Комментарий исходника

```
Set the tangent weight mode of the specified key
```

<a id="sym-1290218"></a>

## FRichCurve::GetKeyInterpMode

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 293 · prototype

```
ERichCurveInterpMode FRichCurve::GetKeyInterpMode(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324154)

Комментарий исходника

```
Get the interp mode of the specified key
```

<a id="sym-1290219"></a>

## FRichCurve::GetKeyTangentMode

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 296 · prototype

```
ERichCurveTangentMode FRichCurve::GetKeyTangentMode(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324155)

Комментарий исходника

```
Get the tangent mode of the specified key
```

<a id="sym-1290220"></a>

## FRichCurve::GetTimeRange

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 299 · prototype

```
void FRichCurve::GetTimeRange(float & MinTime,float & MaxTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324156)

Комментарий исходника

```
Get range of input time values. Outside this region curve continues constantly the start/end values.
```

<a id="sym-1290221"></a>

## FRichCurve::GetValueRange

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 302 · prototype

```
void FRichCurve::GetValueRange(float & MinValue,float & MaxValue) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324158)

Комментарий исходника

```
Get range of output values.
```

<a id="sym-1290222"></a>

## FRichCurve::Reset

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 305 · prototype

```
void FRichCurve::Reset()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324159)

Комментарий исходника

```
Clear all keys.
```

<a id="sym-1290223"></a>

## FRichCurve::RemapTimeValue

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 308 · prototype

```
void FRichCurve::RemapTimeValue(float & InTime,float & CycleValueOffset) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324170)

Комментарий исходника

```
Remap InTime based on pre and post infinity extrapolation values
```

<a id="sym-1290224"></a>

## FRichCurve::Eval

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 311 · prototype

```
float FRichCurve::Eval(float InTime,float InDefaultValue=0.0f) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324171)

Комментарий исходника

```
Evaluate this rich curve at the specified time
```

<a id="sym-1290225"></a>

## FRichCurve::AutoSetTangents

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 314 · prototype

```
void FRichCurve::AutoSetTangents(float Tension=0.f)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324160)

Комментарий исходника

```
Auto set tangents for any 'auto' keys in curve
```

<a id="sym-1290226"></a>

## FRichCurve::ReadjustTimeRange

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 317 · prototype

```
void FRichCurve::ReadjustTimeRange(float NewMinTimeRange,float NewMaxTimeRange,bool bInsert,float OldStartTime,float OldEndTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324161)

Комментарий исходника

```
Resize curve length to the [MinTimeRange, MaxTimeRange]
```

<a id="sym-1290227"></a>

## FRichCurve::operator ==

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 320 · prototype

```
bool FRichCurve::operator ==(const FRichCurve & Curve) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324172)

Комментарий исходника

```
Determine if two RichCurves are the same
```

<a id="sym-1290228"></a>

## FRichCurve::BakeCurve

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 323 · prototype

```
void FRichCurve::BakeCurve(float SampleRate)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324162)

Комментарий исходника

```
Bake curve given the sample rate
```

<a id="sym-1290229"></a>

## FRichCurve::BakeCurve

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 324 · prototype

```
void FRichCurve::BakeCurve(float SampleRate,float FirstKeyTime,float LastKeyTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324163)

<a id="sym-1290230"></a>

## FRichCurve::RemoveRedundantAutoTangentKeys

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 327 · prototype

```
void FRichCurve::RemoveRedundantAutoTangentKeys(float Tolerance)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324164)

Комментарий исходника

```
Remove redundant keys, comparing against Tolerance
```

<a id="sym-1290231"></a>

## FRichCurve::RemoveRedundantKeys

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 328 · prototype

```
void FRichCurve::RemoveRedundantKeys(float Tolerance,FFrameRate SampleRate)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324165)

<a id="sym-1290232"></a>

## FRichCurve::RemoveRedundantAutoTangentKeys

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 330 · prototype

```
void FRichCurve::RemoveRedundantAutoTangentKeys(float Tolerance,float FirstKeyTime,float LastKeyTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324166)

<a id="sym-1290233"></a>

## FRichCurve::RemoveRedundantKeys

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 331 · prototype

```
void FRichCurve::RemoveRedundantKeys(float Tolerance,float FirstKeyTime,float LastKeyTime,FFrameRate SampleRate)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324167)

<a id="sym-1290234"></a>

## FRichCurve::CompressCurve

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 334 · prototype

```
void FRichCurve::CompressCurve(struct FCompressedRichCurve & OutCurve,float ErrorThreshold=0.0001f,float SampleRate=120.0) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324177)

Комментарий исходника

```
Compresses a rich curve for efficient runtime storage and evaluation
```

<a id="sym-1290235"></a>

## FRichCurve::Duplicate

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 337 · function

```
FIndexedCurve * FRichCurve::Duplicate() const
```

AST · строки 337–337

```
337 Возвращает new FRichCurve(*this)
```

<a id="sym-1290236"></a>

## FRichCurve::ConvertToChaosCurve

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 340 · prototype

```
void FRichCurve::ConvertToChaosCurve(Chaos::FLinearCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324178)

Комментарий исходника

```
Convert a rich curve to Chaos FLinearCurve
```

<a id="sym-1290237"></a>

## FRichCurve::RemoveRedundantKeysInternal

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 343 · prototype

```
void FRichCurve::RemoveRedundantKeysInternal(float Tolerance,int32 InStartKeepKey,int32 InEndKeepKey,FFrameRate SampleRate)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324168)

<a id="sym-1290238"></a>

## FRichCurve::GetKeyIndex

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 344 · prototype

```
int32 FRichCurve::GetKeyIndex(float KeyTime,float KeyTimeTolerance) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324145)

<a id="sym-1290239"></a>

## FRichCurve::GetNumKeys

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 350 · function

```
int32 FRichCurve::GetNumKeys() const
```

Возвращает результат Keys.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–350

```
350 Возвращает Keys.Num()
```

<a id="sym-1290240"></a>

## FCompressedRichCurve::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 365 · prototype

```
FCompressedRichCurve::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290241"></a>

## FCompressedRichCurve::TConstantValueNumKeys::TConstantValueNumKeys

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 384 · function

```
FCompressedRichCurve::TConstantValueNumKeys::TConstantValueNumKeys()
```

AST · строки 384–384

```
384 Инициализирует — : NumKeys(0)
384 Пустое тело функции.
```

<a id="sym-1290242"></a>

## FCompressedRichCurve::FCompressedRichCurve

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 397 · function

```
FCompressedRichCurve::FCompressedRichCurve()
```

AST · строки 397–404

```
398 Инициализирует — : CompressionFormat(RCCF_Empty) , KeyTimeCompressionFormat(RCKTCF_float32) , PreInfinityExtrap(RCCE_None) , PostInfinityExtrap(RCCE_None) , ConstantValueNumKeys() , CompressedKeys()
404 Пустое тело функции.
```

<a id="sym-1290243"></a>

## FCompressedRichCurve::Eval

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 407 · prototype

```
float FCompressedRichCurve::Eval(float InTime,float InDefaultValue=0.0f) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324239)

Комментарий исходника

```
Evaluate this rich curve at the specified time
```

<a id="sym-1290244"></a>

## FCompressedRichCurve::PopulateCurve

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 410 · prototype

```
void FCompressedRichCurve::PopulateCurve(FRichCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324238)

Комментарий исходника

```
Populate RichCurve with decompressed key-data
```

<a id="sym-1290245"></a>

## FCompressedRichCurve::StaticEval

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 431 · prototype

```
float FCompressedRichCurve::StaticEval(const FStaticEvalArgs & Args)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324241)

Комментарий исходника

```
Evaluate this rich curve at the specified time
```

<a id="sym-1290246"></a>

## FCompressedRichCurve::StaticEval

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 435 · prototype

```
float FCompressedRichCurve::StaticEval(ERichCurveCompressionFormat CompressionFormat,ERichCurveKeyTimeCompressionFormat KeyTimeCompressionFormat,ERichCurveExtrapolation PreInfinityExtrap,ERichCurveExtrapolation PostInfinityExtrap,TConstantValueNumKeys ConstantValueNumKeys,const uint8 * CompressedKeys,float InTime,float InDefaultValue=0.0f)
```

Комментарий исходника

```
Evaluate this rich curve at the specified time
```

<a id="sym-1290247"></a>

## FCompressedRichCurve::Serialize

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 438 · prototype

```
bool FCompressedRichCurve::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324242)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1290248"></a>

## FCompressedRichCurve::operator ==

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 439 · prototype

```
bool FCompressedRichCurve::operator ==(const FCompressedRichCurve & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324243)

<a id="sym-1290249"></a>

## FCompressedRichCurve::operator !=

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 440 · function

```
bool FCompressedRichCurve::operator !=(const FCompressedRichCurve & Other) const
```

AST · строки 440–440

```
440 Возвращает !(*this == Other)
```

<a id="sym-1290250"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 442 · function

```
FArchive & operator <<(FArchive & Ar,FCompressedRichCurve & Curve)
```

Границы Ctags · строки 442–446

```
444 Вызывает Curve.Serialize(Ar)
445 Возвращает Ar
```

<a id="sym-1290251"></a>

## FRichCurveEditInfoTemplate::FRichCurveEditInfoTemplate

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 477 · function

```
FRichCurveEditInfoTemplate::FRichCurveEditInfoTemplate()
```

AST · строки 477–480

```
478 Инициализирует — : CurveName(NAME_None) , CurveToEdit(nullptr)
480 Пустое тело функции.
```

<a id="sym-1290252"></a>

## FRichCurveEditInfoTemplate::FRichCurveEditInfoTemplate

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 482 · function

```
FRichCurveEditInfoTemplate::FRichCurveEditInfoTemplate(T InCurveToEdit)
```

AST · строки 482–485

```
483 Инициализирует — : CurveName(NAME_None) , CurveToEdit(InCurveToEdit)
485 Пустое тело функции.
```

<a id="sym-1290253"></a>

## FRichCurveEditInfoTemplate::FRichCurveEditInfoTemplate

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 487 · function

```
FRichCurveEditInfoTemplate::FRichCurveEditInfoTemplate(T InCurveToEdit,FName InCurveName)
```

AST · строки 487–490

```
488 Инициализирует — : CurveName(InCurveName) , CurveToEdit(InCurveToEdit)
490 Пустое тело функции.
```

<a id="sym-1290254"></a>

## FRichCurveEditInfoTemplate::operator ==

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 492 · function

```
bool FRichCurveEditInfoTemplate::operator ==(const FRichCurveEditInfoTemplate<T> & Other) const
```

AST · строки 492–495

```
494 Возвращает Other.CurveName.IsEqual(CurveName) && Other.CurveToEdit == CurveToEdit
```

<a id="sym-1290255"></a>

## FRichCurveEditInfoTemplate::GetTypeHash

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 497 · function

```
uint32 FRichCurveEditInfoTemplate::GetTypeHash() const
```

AST · строки 497–500

```
499 Возвращает HashCombine(GetTypeHashHelper(CurveName), PointerHash(CurveToEdit))
```

<a id="sym-1290256"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Curves/RichCurve.h, строка 502 · function

```
uint32 GetTypeHash(const FRichCurveEditInfoTemplate<T> & RichCurveEditInfo)
```

Возвращает результат RichCurveEditInfo.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает RichCurveEditInfo.GetTypeHash()
```

<a id="sym-1290257"></a>

## FSimpleCurveKey::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 13 · prototype

```
FSimpleCurveKey::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290258"></a>

## FSimpleCurveKey::FSimpleCurveKey

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 23 · function

```
FSimpleCurveKey::FSimpleCurveKey()
```

AST · строки 23–26

```
24 Инициализирует — : Time(0.f) , Value(0.f)
26 Пустое тело функции.
```

<a id="sym-1290259"></a>

## FSimpleCurveKey::FSimpleCurveKey

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 28 · function

```
FSimpleCurveKey::FSimpleCurveKey(float InTime,float InValue)
```

AST · строки 28–31

```
29 Инициализирует — : Time(InTime) , Value(InValue)
31 Пустое тело функции.
```

<a id="sym-1290260"></a>

## FSimpleCurveKey::Serialize

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 34 · prototype

```
bool FSimpleCurveKey::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324244)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1290261"></a>

## FSimpleCurveKey::operator ==

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 35 · prototype

```
bool FSimpleCurveKey::operator ==(const FSimpleCurveKey & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324245)

<a id="sym-1290262"></a>

## FSimpleCurveKey::operator !=

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 36 · prototype

```
bool FSimpleCurveKey::operator !=(const FSimpleCurveKey & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324246)

<a id="sym-1290263"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 38 · function

```
FArchive & operator <<(FArchive & Ar,FSimpleCurveKey & P)
```

Границы Ctags · строки 38–42

```
40 Вызывает P.Serialize(Ar)
41 Возвращает Ar
```

<a id="sym-1290264"></a>

## FSimpleCurve::FSimpleCurve

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 74 · function

```
GENERATED_USTRUCT_BODY () FSimpleCurve::FSimpleCurve()
```

AST · строки 74–77

```
75 Инициализирует — : FRealCurve() , InterpMode(RCIM_Linear)
77 Пустое тело функции.
```

<a id="sym-1290265"></a>

## FSimpleCurve::GetCopyOfKeys

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 82 · prototype

```
TArray<FSimpleCurveKey> FSimpleCurve::GetCopyOfKeys() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324247)

Комментарий исходника

```
Gets a copy of the keys, so indices and handles can't be meddled with
```

<a id="sym-1290266"></a>

## FSimpleCurve::GetConstRefOfKeys

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 85 · prototype

```
const TArray<FSimpleCurveKey> & FSimpleCurve::GetConstRefOfKeys() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324248)

Комментарий исходника

```
Gets a const reference of the keys, so indices and handles can't be meddled with
```

<a id="sym-1290267"></a>

## FSimpleCurve::GetKeyIterator

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 88 · prototype

```
TArray<FSimpleCurveKey>::TConstIterator FSimpleCurve::GetKeyIterator() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324249)

Комментарий исходника

```
Const iterator for the keys, so the indices and handles stay valid
```

<a id="sym-1290268"></a>

## FSimpleCurve::GetKey

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 91 · prototype

```
FSimpleCurveKey & FSimpleCurve::GetKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324250)

Комментарий исходника

```
Functions for getting keys based on handles
```

<a id="sym-1290269"></a>

## FSimpleCurve::GetKey

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 92 · prototype

```
FSimpleCurveKey FSimpleCurve::GetKey(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324251)

<a id="sym-1290270"></a>

## FSimpleCurve::GetFirstKey

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 95 · prototype

```
FSimpleCurveKey FSimpleCurve::GetFirstKey() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324252)

Комментарий исходника

```
Quick accessors for the first and last keys
```

<a id="sym-1290271"></a>

## FSimpleCurve::GetLastKey

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 96 · prototype

```
FSimpleCurveKey FSimpleCurve::GetLastKey() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324253)

<a id="sym-1290272"></a>

## FSimpleCurve::GetFirstMatchingKey

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 99 · prototype

```
FSimpleCurveKey * FSimpleCurve::GetFirstMatchingKey(const TArray<FKeyHandle> & KeyHandles)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324254)

Комментарий исходника

```
Get the first key that matches any of the given key handles.
```

<a id="sym-1290273"></a>

## FSimpleCurve::AddKey

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 107 · prototype

```
FKeyHandle FSimpleCurve::AddKey(float InTime,float InValue,const bool bUnwindRotation=false,FKeyHandle KeyHandle=FKeyHandle ())
```

[Разбор связанной реализации](symbols-1325.md#sym-1324255)

Комментарий исходника

```
Add a new key to the curve with the supplied Time and Value. Returns the handle of the new key.

@param	bUnwindRotation		When true, the value will be treated like a rotation value in degrees, and will automatically be unwound to prevent flipping 360 degrees from the previous key 
@param  KeyHandle			Optionally can specify what handle this new key should have, otherwise, it'll make a new one
```

<a id="sym-1290274"></a>

## FSimpleCurve::SetKeys

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 116 · prototype

```
void FSimpleCurve::SetKeys(const TArray<FSimpleCurveKey> & InKeys)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324256)

Комментарий исходника

```
Sets the keys with the keys.

Expects that the keys are already sorted.

@see AddKey, DeleteKey
```

<a id="sym-1290275"></a>

## FSimpleCurve::DeleteKey

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 124 · prototype

```
void FSimpleCurve::DeleteKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324257)

Комментарий исходника

```
Remove the specified key from the curve.

@param KeyHandle The handle of the key to remove.
@see AddKey, SetKeys
```

<a id="sym-1290276"></a>

## FSimpleCurve::UpdateOrAddKey

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 127 · prototype

```
FKeyHandle FSimpleCurve::UpdateOrAddKey(float InTime,float InValue,const bool bUnwindRotation=false,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324258)

Комментарий исходника

```
Finds the key at InTime, and updates its value. If it can't find the key within the KeyTimeTolerance, it adds one at that time
```

<a id="sym-1290277"></a>

## FSimpleCurve::SetKeyTime

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 130 · prototype

```
void FSimpleCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324259)

Комментарий исходника

```
Move a key to a new time.
```

<a id="sym-1290278"></a>

## FSimpleCurve::GetKeyTime

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 133 · prototype

```
float FSimpleCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324260)

Комментарий исходника

```
Get the time for the Key with the specified index.
```

<a id="sym-1290279"></a>

## FSimpleCurve::SetKeyValue

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 136 · prototype

```
void FSimpleCurve::SetKeyValue(FKeyHandle KeyHandle,float NewValue,bool bAutoSetTangents=true)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324262)

Комментарий исходника

```
Set the value of the specified key
```

<a id="sym-1290280"></a>

## FSimpleCurve::GetKeyValue

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 139 · prototype

```
float FSimpleCurve::GetKeyValue(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324263)

Комментарий исходника

```
Returns the value of the specified key
```

<a id="sym-1290281"></a>

## FSimpleCurve::GetKeyTimeValuePair

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 142 · prototype

```
TPair<float,float> FSimpleCurve::GetKeyTimeValuePair(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324264)

Комментарий исходника

```
Returns a <Time, Value> pair for the specified key
```

<a id="sym-1290282"></a>

## FSimpleCurve::SetKeyInterpMode

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 145 · function

```
void FSimpleCurve::SetKeyInterpMode(FKeyHandle,ERichCurveInterpMode NewInterpMode)
```

Передаёт управление SetKeyInterpMode с аргументами NewInterpMode. Сам вызов записан как отдельная инструкция.

AST · строки 145–145

```
145 Вызывает SetKeyInterpMode(NewInterpMode)
```

<a id="sym-1290283"></a>

## FSimpleCurve::SetKeyInterpMode

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 147 · function

```
void FSimpleCurve::SetKeyInterpMode(ERichCurveInterpMode NewInterpMode)
```

AST · строки 147–153

```
149 Если (ensureMsgf(NewInterpMode != RCIM_Cubic, TEXT("SimpleCurves cannot use cubic interpolation")))
151   Записывает в InterpMode значение NewInterpMode
```

<a id="sym-1290284"></a>

## FSimpleCurve::GetKeyInterpMode

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 156 · function

```
ERichCurveInterpMode FSimpleCurve::GetKeyInterpMode(FKeyHandle KeyHandle) const
```

Возвращает результат GetKeyInterpMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает GetKeyInterpMode()
```

<a id="sym-1290285"></a>

## FSimpleCurve::GetKeyInterpMode

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 159 · function

```
ERichCurveInterpMode FSimpleCurve::GetKeyInterpMode() const
```

AST · строки 159–159

```
159 Возвращает InterpMode
```

<a id="sym-1290286"></a>

## FSimpleCurve::GetTimeRange

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 162 · prototype

```
void FSimpleCurve::GetTimeRange(float & MinTime,float & MaxTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324265)

Комментарий исходника

```
Get range of input time values. Outside this region curve continues constantly the start/end values.
```

<a id="sym-1290287"></a>

## FSimpleCurve::GetValueRange

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 165 · prototype

```
void FSimpleCurve::GetValueRange(float & MinValue,float & MaxValue) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324266)

Комментарий исходника

```
Get range of output values.
```

<a id="sym-1290288"></a>

## FSimpleCurve::Reset

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 168 · prototype

```
void FSimpleCurve::Reset()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324267)

Комментарий исходника

```
Clear all keys.
```

<a id="sym-1290289"></a>

## FSimpleCurve::RemapTimeValue

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 171 · prototype

```
void FSimpleCurve::RemapTimeValue(float & InTime,float & CycleValueOffset) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324276)

Комментарий исходника

```
Remap InTime based on pre and post infinity extrapolation values
```

<a id="sym-1290290"></a>

## FSimpleCurve::Eval

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 174 · prototype

```
float FSimpleCurve::Eval(float InTime,float InDefaultValue=0.0f) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324277)

Комментарий исходника

```
Evaluate this curve at the specified time
```

<a id="sym-1290291"></a>

## FSimpleCurve::ReadjustTimeRange

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 177 · prototype

```
void FSimpleCurve::ReadjustTimeRange(float NewMinTimeRange,float NewMaxTimeRange,bool bInsert,float OldStartTime,float OldEndTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324268)

Комментарий исходника

```
Resize curve length to the [MinTimeRange, MaxTimeRange]
```

<a id="sym-1290292"></a>

## FSimpleCurve::operator ==

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 180 · prototype

```
bool FSimpleCurve::operator ==(const FSimpleCurve & Curve) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324278)

Комментарий исходника

```
Determine if two SimpleCurves are the same
```

<a id="sym-1290293"></a>

## FSimpleCurve::BakeCurve

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 183 · prototype

```
void FSimpleCurve::BakeCurve(float SampleRate)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324269)

Комментарий исходника

```
Bake curve given the sample rate
```

<a id="sym-1290294"></a>

## FSimpleCurve::BakeCurve

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 184 · prototype

```
void FSimpleCurve::BakeCurve(float SampleRate,float FirstKeyTime,float LastKeyTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324270)

<a id="sym-1290295"></a>

## FSimpleCurve::RemoveRedundantKeys

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 187 · prototype

```
void FSimpleCurve::RemoveRedundantKeys(float Tolerance,FFrameRate SampleRate=FFrameRate (0,0))
```

[Разбор связанной реализации](symbols-1325.md#sym-1324271)

Комментарий исходника

```
Remove redundant keys, comparing against Tolerance
```

<a id="sym-1290296"></a>

## FSimpleCurve::RemoveRedundantKeys

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 188 · prototype

```
void FSimpleCurve::RemoveRedundantKeys(float Tolerance,float FirstKeyTime,float LastKeyTime,FFrameRate SampleRate=FFrameRate (0,0))
```

[Разбор связанной реализации](symbols-1325.md#sym-1324272)

<a id="sym-1290297"></a>

## FSimpleCurve::Duplicate

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 191 · function

```
FIndexedCurve * FSimpleCurve::Duplicate() const
```

AST · строки 191–191

```
191 Возвращает new FSimpleCurve(*this)
```

<a id="sym-1290298"></a>

## FSimpleCurve::GetKeyIndex

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 194 · prototype

```
int32 FSimpleCurve::GetKeyIndex(float KeyTime,float KeyTimeTolerance) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324261)

<a id="sym-1290299"></a>

## FSimpleCurve::RemoveRedundantKeysInternal

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 197 · prototype

```
void FSimpleCurve::RemoveRedundantKeysInternal(float Tolerance,int32 InStartKeepKey,int32 InEndKeepKey)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324274)

<a id="sym-1290300"></a>

## FSimpleCurve::EvalForTwoKeys

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 199 · prototype

```
float FSimpleCurve::EvalForTwoKeys(const FSimpleCurveKey & Key1,const FSimpleCurveKey & Key2,const float InTime) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324273)

<a id="sym-1290301"></a>

## FSimpleCurve::GetNumKeys

Source/Runtime/Engine/Classes/Curves/SimpleCurve.h, строка 205 · function

```
int32 FSimpleCurve::GetNumKeys() const
```

Возвращает результат Keys.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает Keys.Num()
```

<a id="sym-1290302"></a>

## FSpline::FSpline

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 46 · prototype

```
FSpline::FSpline()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324281)

<a id="sym-1290303"></a>

## FSpline::FSpline

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 47 · prototype

```
FSpline::FSpline(UE::Spline::ESplineType InType)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324282)

<a id="sym-1290304"></a>

## FSpline::FSpline

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 49 · prototype

```
FSpline::FSpline(const FSpline & Other)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324283)

<a id="sym-1290305"></a>

## FSpline::operator =

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 50 · prototype

```
FSpline & FSpline::operator =(const FSpline & Other)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324284)

<a id="sym-1290306"></a>

## FSpline::FSpline

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 52 · prototype

```
FSpline::FSpline(FSpline && Other)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1290307"></a>

## FSpline::operator =

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 53 · prototype

```
FSpline & FSpline::operator =(FSpline && Other)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1290308"></a>

## FSpline::operator =

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 55 · prototype

```
FSpline & FSpline::operator =(const FSplineCurves & Other)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324285)

<a id="sym-1290309"></a>

## FSpline::Evaluate

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 57 · prototype

```
FVector FSpline::Evaluate(float Param) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324286)

<a id="sym-1290310"></a>

## FSpline::EvaluateDerivative

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 59 · prototype

```
FVector FSpline::EvaluateDerivative(float Param) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324287)

<a id="sym-1290311"></a>

## FSpline::GetParameterSpace

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 61 · prototype

```
UE::Geometry::FInterval1f FSpline::GetParameterSpace() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324288)

<a id="sym-1290312"></a>

## FSpline::GetNumberOfSegments

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 63 · prototype

```
int32 FSpline::GetNumberOfSegments() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324289)

<a id="sym-1290313"></a>

## FSpline::Reset

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 66 · prototype

```
void FSpline::Reset()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324290)

Комментарий исходника

```
Reset the spline to an empty spline. Preserves the current implementation.
```

<a id="sym-1290314"></a>

## FSpline::Get

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 81 · prototype

```
UE::Spline::TSplineTypeMap<Impl>::Type * FSpline::Get()
```

[Разбор связанной реализации](symbols-1291.md#sym-1290328)

Комментарий исходника

```
Fetch the underlying concrete spline implementation.

Pointers returned by Get<Impl>() are invalidated by:
- Serialize(FArchive&) when Ar.IsLoading() is true
- ImportTextItem(...)
- operator=(...)
- SetCurrentImplementation(...)
- destruction of this FSpline

@return A valid pointer if Impl == GetCurrentImplementation(), otherwise nullptr.
```

<a id="sym-1290315"></a>

## FSpline::Get

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 85 · prototype

```
const typename UE::Spline::TSplineTypeMap<Impl>::Type * FSpline::Get() const
```

[Разбор связанной реализации](symbols-1291.md#sym-1290329)

Комментарий исходника

```
A const version of Get<Impl>
```

<a id="sym-1290316"></a>

## FSpline::operator ==

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 87 · prototype

```
bool FSpline::operator ==(const FSpline & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324291)

<a id="sym-1290317"></a>

## FSpline::operator !=

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 88 · prototype

```
bool FSpline::operator !=(const FSpline & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324292)

<a id="sym-1290318"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 90 · function

```
FArchive & operator <<(FArchive & Ar,FSpline & Spline)
```

Границы Ctags · строки 90–94

```
92 Вызывает Spline.Serialize(Ar)
93 Возвращает Ar
```

<a id="sym-1290319"></a>

## FSpline::Serialize

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 96 · prototype

```
bool FSpline::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324293)

<a id="sym-1290320"></a>

## FSpline::ExportTextItem

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 97 · prototype

```
bool FSpline::ExportTextItem(FString & ValueStr,FSpline const & DefaultValue,class UObject * Parent,int32 PortFlags,class UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324296)

<a id="sym-1290321"></a>

## FSpline::ImportTextItem

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 98 · prototype

```
bool FSpline::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324297)

<a id="sym-1290322"></a>

## FSpline::GetCurrentImplementation

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 100 · prototype

```
UE::Spline::ESplineType FSpline::GetCurrentImplementation() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324298)

<a id="sym-1290323"></a>

## FSpline::GetPreviousImplementation

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 104 · prototype

```
UE::Spline::ESplineType FSpline::GetPreviousImplementation() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324299)

Комментарий исходника

```
Returns the implementation of this spline when when most recently loaded.
```

<a id="sym-1290324"></a>

## FSpline::GetDefaultImplementation

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 108 · prototype

```
UE::Spline::ESplineType FSpline::GetDefaultImplementation()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324300)

Комментарий исходника

```
Returns the default implementation for new spline.
```

<a id="sym-1290325"></a>

## FSpline::SetCurrentImplementation

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 113 · prototype

```
void FSpline::SetCurrentImplementation(UE::Spline::ESplineType Implementation)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324301)

Комментарий исходника

```
Sets the current implementation and performs any necessary allocation.
```

<a id="sym-1290326"></a>

## FSpline::SerializeLoad

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 115 · prototype

```
void FSpline::SerializeLoad(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324294)

<a id="sym-1290327"></a>

## FSpline::SerializeSave

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 116 · prototype

```
void FSpline::SerializeSave(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324295)

<a id="sym-1290328"></a>

## FSpline::Get

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 134 · function

```
UE::Spline::TSplineTypeMap<Impl>::Type * FSpline::Get()
```

AST · строки 134–149

```
136 Если (Impl != CurrentImplementation)
138   Возвращает nullptr
141 Если (Impl == UE::Spline::ESplineType::LegacyTangent)
143   Возвращает LegacySplineImpl.Get()
145 Иначе
147   Возвращает static_cast<typename UE::Spline::TSplineTypeMap<Impl>::Type*>(SplineImpl.Get())
```

<a id="sym-1290329"></a>

## FSpline::Get

Source/Runtime/Engine/Classes/Curves/Spline.h, строка 152 · function

```
const typename UE::Spline::TSplineTypeMap<Impl>::Type * FSpline::Get() const
```

AST · строки 152–167

```
154 Если (Impl != CurrentImplementation)
156   Возвращает nullptr
159 Если (Impl == UE::Spline::ESplineType::LegacyTangent)
161   Возвращает LegacySplineImpl.Get()
163 Иначе
165   Возвращает static_cast<const typename UE::Spline::TSplineTypeMap<Impl>::Type*>(SplineImpl.Get())
```

<a id="sym-1290330"></a>

## FTangentSpline::FTangentSpline

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 38 · prototype

```
UE_API FTangentSpline::FTangentSpline()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324306)

<a id="sym-1290331"></a>

## FTangentSpline::FTangentSpline

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 39 · prototype

```
UE_API FTangentSpline::FTangentSpline(const FTangentSpline & Other)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324307)

<a id="sym-1290332"></a>

## FTangentSpline::FTangentSpline

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 40 · prototype

```
UE_API FTangentSpline::FTangentSpline(const FLegacyTangentSpline & Other)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324308)

<a id="sym-1290333"></a>

## FTangentSpline::FTangentSpline

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 41 · prototype

```
UE_API FTangentSpline::FTangentSpline(const FSplineCurves & Other)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324309)

<a id="sym-1290334"></a>

## FTangentSpline::~FTangentSpline

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 42 · prototype

```
FTangentSpline::~FTangentSpline()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1290335"></a>

## FTangentSpline::operator =

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 43 · prototype

```
UE_API FTangentSpline & FTangentSpline::operator =(const FTangentSpline & Other)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324310)

<a id="sym-1290336"></a>

## FTangentSpline::operator !=

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 45 · prototype

```
UE_API bool FTangentSpline::operator !=(const FTangentSpline & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324311)

<a id="sym-1290337"></a>

## FTangentSpline::IsNearlyEqual

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 47 · prototype

```
UE_API bool FTangentSpline::IsNearlyEqual(const FTangentSpline & Other,const float RelativeTolerance,const float AbsoluteTolerance) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324312)

<a id="sym-1290338"></a>

## FTangentSpline::Serialize

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 49 · prototype

```
UE_API bool FTangentSpline::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324314)

<a id="sym-1290339"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 50 · function

```
FArchive & operator <<(FArchive & Ar,FTangentSpline & Spline)
```

Границы Ctags · строки 50–54

```
52 Вызывает Spline.Serialize(Ar)
53 Возвращает Ar
```

<a id="sym-1290340"></a>

## FTangentSpline::GetSegmentLength

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 56 · prototype

```
UE_API float FTangentSpline::GetSegmentLength(const int32 Index,const float Param,const FVector & Scale3D=FVector (1.0f)) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324315)

<a id="sym-1290341"></a>

## FTangentSpline::GetSplineLength

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 57 · prototype

```
UE_API float FTangentSpline::GetSplineLength() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324316)

<a id="sym-1290342"></a>

## FTangentSpline::SetClosedLoop

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 59 · prototype

```
UE_API void FTangentSpline::SetClosedLoop(bool bInClosedLoop)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324317)

<a id="sym-1290343"></a>

## FTangentSpline::SetClosedLoop

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 60 · prototype

```
UE_API void FTangentSpline::SetClosedLoop(bool bInClosedLoop,bool bUpdateSpline)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324318)

<a id="sym-1290344"></a>

## FTangentSpline::Reset

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 62 · prototype

```
UE_API void FTangentSpline::Reset()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324319)

<a id="sym-1290345"></a>

## FTangentSpline::ResetRotation

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 63 · prototype

```
UE_API void FTangentSpline::ResetRotation()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324320)

<a id="sym-1290346"></a>

## FTangentSpline::ResetScale

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 64 · prototype

```
UE_API void FTangentSpline::ResetScale()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324321)

<a id="sym-1290347"></a>

## FTangentSpline::AddPoint

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 66 · prototype

```
UE_API void FTangentSpline::AddPoint(const FSplinePoint & Point)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324322)

<a id="sym-1290348"></a>

## FTangentSpline::InsertPoint

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 67 · prototype

```
UE_API void FTangentSpline::InsertPoint(const FSplinePoint & Point,int32 Index)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324323)

<a id="sym-1290349"></a>

## FTangentSpline::GetPoint

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 68 · prototype

```
UE_API FSplinePoint FTangentSpline::GetPoint(int32 Index) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324324)

<a id="sym-1290350"></a>

## FTangentSpline::RemovePoint

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 69 · prototype

```
UE_API void FTangentSpline::RemovePoint(int32 Index)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324325)

<a id="sym-1290351"></a>

## FTangentSpline::GetNumberOfPoints

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 70 · prototype

```
UE_API int32 FTangentSpline::GetNumberOfPoints() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324326)

<a id="sym-1290352"></a>

## FTangentSpline::SetLocation

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 72 · prototype

```
UE_API void FTangentSpline::SetLocation(int32 Index,const FVector & InLocation)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324327)

<a id="sym-1290353"></a>

## FTangentSpline::GetLocation

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 73 · prototype

```
UE_API FVector FTangentSpline::GetLocation(const int32 Index) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324328)

<a id="sym-1290354"></a>

## FTangentSpline::SetInTangent

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 75 · prototype

```
UE_API void FTangentSpline::SetInTangent(const int32 Index,const FVector & InTangent)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324329)

<a id="sym-1290355"></a>

## FTangentSpline::GetInTangent

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 76 · prototype

```
UE_API FVector FTangentSpline::GetInTangent(const int32 Index) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324330)

<a id="sym-1290356"></a>

## FTangentSpline::SetOutTangent

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 78 · prototype

```
UE_API void FTangentSpline::SetOutTangent(const int32 Index,const FVector & OutTangent)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324331)

<a id="sym-1290357"></a>

## FTangentSpline::GetOutTangent

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 79 · prototype

```
UE_API FVector FTangentSpline::GetOutTangent(const int32 Index) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324332)

<a id="sym-1290358"></a>

## FTangentSpline::SetRotation

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 81 · prototype

```
UE_API void FTangentSpline::SetRotation(int32 Index,const FQuat & InRotation)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324333)

<a id="sym-1290359"></a>

## FTangentSpline::GetRotation

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 82 · prototype

```
UE_API FQuat FTangentSpline::GetRotation(const int32 Index) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324334)

<a id="sym-1290360"></a>

## FTangentSpline::SetScale

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 84 · prototype

```
UE_API void FTangentSpline::SetScale(int32 Index,const FVector & InScale)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324335)

<a id="sym-1290361"></a>

## FTangentSpline::GetScale

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 85 · prototype

```
UE_API FVector FTangentSpline::GetScale(const int32 Index) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324336)

<a id="sym-1290362"></a>

## FTangentSpline::SetSplinePointType

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 87 · prototype

```
UE_API void FTangentSpline::SetSplinePointType(int32 Index,EInterpCurveMode Type)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324337)

<a id="sym-1290363"></a>

## FTangentSpline::GetSplinePointType

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 88 · prototype

```
UE_API EInterpCurveMode FTangentSpline::GetSplinePointType(int32 Index) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324338)

<a id="sym-1290364"></a>

## FTangentSpline::Reparameterize

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 91 · prototype

```
UE_API void FTangentSpline::Reparameterize()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324339)

Комментарий исходника

```
Sets the parameters of all spline points according to the default policy (defined by the CVar 'TangentSpline.ParameterizationPolicy')
```

<a id="sym-1290365"></a>

## FTangentSpline::Reparameterize

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 94 · prototype

```
UE_API void FTangentSpline::Reparameterize(UE::Geometry::Spline::EParameterizationPolicy ParameterizationPolicy)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324340)

Комментарий исходника

```
Sets the parameters of all spline points according to the specified policy.
```

<a id="sym-1290366"></a>

## FTangentSpline::SetParameterAtIndex

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 105 · prototype

```
UE_API bool FTangentSpline::SetParameterAtIndex(int32 Index,float Parameter)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324341)

Комментарий исходника

```
Sets the parameter of a spline point.
Currently, this function disallows knot vector reordering, meaning the provided parameter
must not be greater than the parameter at Index + 1 or less than the parameter at Index - 1.

@param Index The index of the point to update.
@param Parameter The new parameter.
@return true if the operation was successful, otherwise false.
```

<a id="sym-1290367"></a>

## FTangentSpline::SetParameters

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 114 · prototype

```
UE_API bool FTangentSpline::SetParameters(const TArray<float> & InParameters)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324343)

Комментарий исходника

```
Sets the parameters of all spline points.
InParameters must have exactly as many points as this spline.

@param InParameters The list of new parameter values, 1:1 with the number of spline points.
@return true if the operation was successful, otherwise false.
```

<a id="sym-1290368"></a>

## FTangentSpline::GetParameterAtIndex

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 116 · prototype

```
UE_API float FTangentSpline::GetParameterAtIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324345)

<a id="sym-1290369"></a>

## FTangentSpline::GetParameterAtDistance

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 117 · prototype

```
UE_API float FTangentSpline::GetParameterAtDistance(float Distance) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324346)

<a id="sym-1290370"></a>

## FTangentSpline::GetDistanceAtParameter

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 118 · prototype

```
UE_API float FTangentSpline::GetDistanceAtParameter(float Parameter) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324347)

<a id="sym-1290371"></a>

## FTangentSpline::GetIndexAtParameter

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 119 · prototype

```
UE_API int32 FTangentSpline::GetIndexAtParameter(float Parameter) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324348)

<a id="sym-1290372"></a>

## FTangentSpline::GetOrientation

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 121 · prototype

```
UE_API FQuat FTangentSpline::GetOrientation(int32 Index) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324349)

<a id="sym-1290373"></a>

## FTangentSpline::GetOrientation

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 122 · prototype

```
UE_API FQuat FTangentSpline::GetOrientation(float Param) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324350)

<a id="sym-1290374"></a>

## FTangentSpline::SetOrientation

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 123 · prototype

```
UE_API void FTangentSpline::SetOrientation(int32 Index,const FQuat & InOrientation)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324351)

<a id="sym-1290375"></a>

## FTangentSpline::FindNearest

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 125 · prototype

```
UE_API float FTangentSpline::FindNearest(const FVector & InLocation,float & OutSquaredDistance) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324352)

<a id="sym-1290376"></a>

## FTangentSpline::FindNearestOnSegment

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 126 · prototype

```
UE_API float FTangentSpline::FindNearestOnSegment(const FVector & InLocation,int32 SegmentIndex,float & OutSquaredDistance) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324353)

<a id="sym-1290377"></a>

## FTangentSpline::EvaluatePosition

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 129 · prototype

```
UE_API FVector FTangentSpline::EvaluatePosition(float Parameter) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324354)

Комментарий исходника

```
Parameter based evaluation API.
```

<a id="sym-1290378"></a>

## FTangentSpline::EvaluateDerivative

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 130 · prototype

```
UE_API FVector FTangentSpline::EvaluateDerivative(float Parameter) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324355)

<a id="sym-1290379"></a>

## FTangentSpline::EvaluateRotation

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 131 · prototype

```
UE_API FQuat FTangentSpline::EvaluateRotation(float Parameter) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324356)

<a id="sym-1290380"></a>

## FTangentSpline::EvaluateScale

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 132 · prototype

```
UE_API FVector FTangentSpline::EvaluateScale(float Parameter) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324357)

<a id="sym-1290381"></a>

## FTangentSpline::EvaluateAttribute

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 134 · prototype

```
AttrType FTangentSpline::EvaluateAttribute(const FName & Name,float Parameter) const
```

[Разбор связанной реализации](symbols-1291.md#sym-1290412)

<a id="sym-1290382"></a>

## FTangentSpline::NumAttributeValues

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 137 · prototype

```
int32 FTangentSpline::NumAttributeValues(FName Name) const
```

[Разбор связанной реализации](symbols-1291.md#sym-1290417)

Комментарий исходника

```
Templated Channel Creation/Query functions
```

<a id="sym-1290383"></a>

## FTangentSpline::GetAttributeValue

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 140 · prototype

```
AttrType FTangentSpline::GetAttributeValue(const FName & Name,int32 Index) const
```

[Разбор связанной реализации](symbols-1291.md#sym-1290416)

Комментарий исходника

```
Templated Attribute Interaction by Index functions
```

<a id="sym-1290384"></a>

## FTangentSpline::SetAttributeValue

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 141 · prototype

```
void FTangentSpline::SetAttributeValue(FName Name,const AttrType & Value,int32 Index)
```

[Разбор связанной реализации](symbols-1291.md#sym-1290414)

Комментарий исходника

```
Templated Attribute Interaction by Index functions
```

<a id="sym-1290385"></a>

## FTangentSpline::RemoveAttributeValue

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 142 · prototype

```
void FTangentSpline::RemoveAttributeValue(FName Name,int32 Index)
```

[Разбор связанной реализации](symbols-1291.md#sym-1290415)

Комментарий исходника

```
Templated Attribute Interaction by Index functions
```

<a id="sym-1290386"></a>

## FTangentSpline::SetAttributeParameter

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 143 · prototype

```
int32 FTangentSpline::SetAttributeParameter(const FName & Name,int32 Index,float ParentSpaceParameter)
```

[Разбор связанной реализации](symbols-1291.md#sym-1290418)

Комментарий исходника

```
Templated Attribute Interaction by Index functions
```

<a id="sym-1290387"></a>

## FTangentSpline::GetAttributeParameter

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 144 · prototype

```
float FTangentSpline::GetAttributeParameter(const FName & Name,int32 Index) const
```

[Разбор связанной реализации](symbols-1291.md#sym-1290421)

Комментарий исходника

```
Templated Attribute Interaction by Index functions
```

<a id="sym-1290388"></a>

## FTangentSpline::AddAttributeValue

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 147 · prototype

```
int32 FTangentSpline::AddAttributeValue(FName Name,const AttrType & Value,float Parameter)
```

[Разбор связанной реализации](symbols-1291.md#sym-1290413)

Комментарий исходника

```
Templated Attribute Interaction by Parameter functions
```

<a id="sym-1290389"></a>

## FTangentSpline::UpdateSpline

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 160 · prototype

```
UE_API void FTangentSpline::UpdateSpline()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324358)

Комментарий исходника

```
Updates the spline using the current configuration.
```

<a id="sym-1290390"></a>

## FTangentSpline::UpdateSpline

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 163 · prototype

```
UE_API void FTangentSpline::UpdateSpline(const FUpdateSplineParams & Params)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324359)

Комментарий исходника

```
Updates the spline configuration, then updates the spline.
```

<a id="sym-1290391"></a>

## FTangentSpline::GetSplinePointsPosition

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 165 · function

```
const FInterpCurveVector & FTangentSpline::GetSplinePointsPosition() const
```

Границы Ctags · строки 165–165

```
165 Возвращает PositionCurve
```

<a id="sym-1290392"></a>

## FTangentSpline::GetSplinePointsRotation

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 166 · function

```
const FInterpCurveQuat & FTangentSpline::GetSplinePointsRotation() const
```

Границы Ctags · строки 166–166

```
166 Возвращает RotationCurve
```

<a id="sym-1290393"></a>

## FTangentSpline::GetSplinePointsScale

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 167 · function

```
const FInterpCurveVector & FTangentSpline::GetSplinePointsScale() const
```

Границы Ctags · строки 167–167

```
167 Возвращает ScaleCurve
```

<a id="sym-1290394"></a>

## FTangentSpline::GetVersion

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 169 · function

```
uint32 FTangentSpline::GetVersion() const
```

AST · строки 169–169

```
169 Возвращает Version
```

<a id="sym-1290395"></a>

## FTangentSpline::SetVersion

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 170 · function

```
void FTangentSpline::SetVersion(uint32 InVersion)
```

Выполняет присваивание Version из InVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–170

```
170 Записывает в Version значение InVersion
```

<a id="sym-1290396"></a>

## FTangentSpline::FChangeStamp::FChangeStamp

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 177 · function

```
FTangentSpline::FChangeStamp::FChangeStamp()
```

AST · строки 177–179

```
178 Пустое тело функции.
```

<a id="sym-1290397"></a>

## FTangentSpline::FChangeStamp::UE_NONCOPYABLE

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 181 · prototype

```
FTangentSpline::FChangeStamp::UE_NONCOPYABLE(FChangeStamp)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1290398"></a>

## FTangentSpline::FChangeStamp::Increment

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 184 · function

```
void FTangentSpline::FChangeStamp::Increment()
```

AST · строки 184–189

```
186 Вызывает Mutex.Lock()
187 Операция — ++Value
188 Вызывает Mutex.Unlock()
```

<a id="sym-1290399"></a>

## FTangentSpline::FChangeStamp::GetValue

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 192 · function

```
uint32 FTangentSpline::FChangeStamp::GetValue() const
```

AST · строки 192–199

```
194 Вызывает Mutex.Lock()
195 Объявляет — uint32 Result = Value;
196 Вызывает Mutex.Unlock()
198 Возвращает Result
```

<a id="sym-1290400"></a>

## FTangentSpline::UpdateTangents

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 233 · prototype

```
void FTangentSpline::UpdateTangents()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324360)

<a id="sym-1290401"></a>

## FTangentSpline::MarkReparamTableDirty

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 235 · prototype

```
void FTangentSpline::MarkReparamTableDirty()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324361)

<a id="sym-1290402"></a>

## FTangentSpline::UpdateReparamTable

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 238 · prototype

```
void FTangentSpline::UpdateReparamTable() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324362)

Комментарий исходника

```
Clears and repopulates reparameterization attribute channels.
```

<a id="sym-1290403"></a>

## FTangentSpline::MarkLegacyCurvesDirty

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 240 · prototype

```
void FTangentSpline::MarkLegacyCurvesDirty()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324364)

<a id="sym-1290404"></a>

## FTangentSpline::RebuildLegacyCurves

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 243 · prototype

```
void FTangentSpline::RebuildLegacyCurves() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324365)

Комментарий исходника

```
Clears and repopulates PositionCurve, RotationCurve, and ScaleCurve
```

<a id="sym-1290405"></a>

## FTangentSpline::ConvertToTangentBezierControlPoint

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 246 · prototype

```
FTangentBezierControlPoint FTangentSpline::ConvertToTangentBezierControlPoint(const FSplinePoint & Point) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324367)

Комментарий исходника

```
Converts FSplinePoint to FTangentBezierControlPoint
```

<a id="sym-1290406"></a>

## FTangentSpline::UpdatePointAttributes

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 253 · prototype

```
void FTangentSpline::UpdatePointAttributes(const FSplinePoint & Point,int32 PointIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324368)

Комментарий исходника

```
Updates the attributes of a point in the spline
@param Point
@param PointIndex
```

<a id="sym-1290407"></a>

## FTangentSpline::ConvertIndexToInternalParameter

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 258 · prototype

```
float FTangentSpline::ConvertIndexToInternalParameter(int32 Index,float Fraction=0.0f) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324369)

Комментарий исходника

```
Converts an index (possibly fractional) to a parameter value in internal spline space.
```

<a id="sym-1290408"></a>

## FTangentSpline::ConvertInternalParameterToNearestPointIndex

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 263 · prototype

```
int32 FTangentSpline::ConvertInternalParameterToNearestPointIndex(float Parameter) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324370)

Комментарий исходника

```
Converts an internal spline space parameter value to the closest index
```

<a id="sym-1290409"></a>

## FTangentSpline::ValidateRotScale

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 265 · prototype

```
void FTangentSpline::ValidateRotScale() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324371)

<a id="sym-1290410"></a>

## FTangentSpline::CacheChannelKnots

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 268 · prototype

```
TArray<AttrType> FTangentSpline::CacheChannelKnots(const FName & InName) const
```

[Разбор связанной реализации](symbols-1291.md#sym-1290422)

Комментарий исходника

```
Helper functions for keeping attribute channels stable when reparameterizing.
```

<a id="sym-1290411"></a>

## FTangentSpline::RestoreChannelKnots

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 269 · prototype

```
void FTangentSpline::RestoreChannelKnots(const FName & InName,const TArray<AttrType> & InKnots)
```

[Разбор связанной реализации](symbols-1291.md#sym-1290423)

Комментарий исходника

```
Helper functions for keeping attribute channels stable when reparameterizing.
```

<a id="sym-1290412"></a>

## FTangentSpline::EvaluateAttribute

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 273 · function

```
AttrType FTangentSpline::EvaluateAttribute(const FName & Name,float Parameter) const
```

AST · строки 273–276

```
275 Возвращает UE::Geometry::Spline::TMultiSpline<UE::Geometry::Spline::FTangentBezierSpline3d>::EvaluateAttribute<AttrType>(Name, Parameter)
```

<a id="sym-1290413"></a>

## FTangentSpline::AddAttributeValue

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 279 · function

```
int32 FTangentSpline::AddAttributeValue(FName Name,const AttrType & Value,float Parameter)
```

AST с фрагментами · строки 279–353

```
281 Операция — using AttrSplineType = UE::Geometry::Spline::TTangentBezierSpline<AttrType>;
282 Операция — using ControlPointType = UE::Geometry::Spline::TTangentBezierControlPoint<AttrType>;
283 Объявляет — using UE::Geometry::FInterval1f;
285 Если (AttrSplineType* Channel = GetTypedAttributeChannel<AttrSplineType>(Name))
287   Операция — ON_SCOPE_EXIT { Channel->UpdateTangents(); }
291   Объявляет — ControlPointType ControlPoint = ControlPointType(Value);
292   Объявляет — int32 NumPoints = Channel->GetNumPoints();
294   Объявляет — float ParentSpaceParameter = Parameter;
295   Объявляет — FInterval1f MappedChildSpace = GetMappedChildSpace(Name);
298   Если (NumPoints == 0)
300     Вызывает Channel->AppendPoint(ControlPoint, 0.f)
301     Вызывает SetAttributeChannelRange(Name, FInterval1f(ParentSpaceParameter, ParentSpaceParameter), EMappingRangeSpace::Parent)
302     Возвращает 0
305   Если (NumPoints == 1)
307     Если (ParentSpaceParameter > MappedChildSpace.Min)
309       Вызывает Channel->AppendPoint(ControlPoint, UE::Geometry::Spline::EParameterizationPolicy::Uniform)
310       Вызывает SetAttributeChannelRange(Name, FInterval1f(MappedChildSpace.Min, ParentSpaceParameter), EMappingRangeSpace::Parent)
311       Возвращает 1
313     Иначе
315       Вызывает Channel->PrependPoint(ControlPoint, UE::Geometry::Spline::EParameterizationPolicy::Uniform)
316       Вызывает SetAttributeChannelRange(Name, FInterval1f(ParentSpaceParameter, MappedChildSpace.Min), EMappingRangeSpace::Parent)
317       Возвращает 0
322   Если (ParentSpaceParameter > MappedChildSpace.Max)
325     Объявляет — float ChildSpaceParameter = MapParameterToChildSpace(Name, ParentSpaceParameter);
326     Вызывает Channel->AppendPoint(ControlPoint, ChildSpaceParameter)
329     Вызывает SetAttributeChannelRange(Name, FInterval1f(MappedChildSpace.Min, ParentSpaceParameter), EMappingRangeSpace::Parent)
331     Возвращает Channel->GetNumPoints() - 1
335   Если (ParentSpaceParameter < MappedChildSpace.Min)
338     Объявляет — float ChildSpaceParameter = MapParameterToChildSpace(Name, ParentSpaceParameter);
339     Вызывает Channel->PrependPoint(ControlPoint, ChildSpaceParameter)
342     Вызывает SetAttributeChannelRange(Name, FInterval1f(ParentSpaceParameter, MappedChildSpace.Max), EMappingRangeSpace::Parent)
344     Возвращает 0
347   Объявляет — float ChildSpaceParameter = MapParameterToChildSpace(Name, ParentSpaceParameter);
348   Объявляет — int NewPointIndex = Channel->InsertPoint(ControlPoint, ChildSpaceParameter);
349   Возвращает NewPointIndex
352 Возвращает INDEX_NONE
```

<a id="sym-1290414"></a>

## FTangentSpline::SetAttributeValue

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 356 · function

```
void FTangentSpline::SetAttributeValue(FName Name,const AttrType & Value,int32 Index)
```

AST · строки 356–365

```
358 Операция — using AttrSplineType = UE::Geometry::Spline::TTangentBezierSpline<AttrType>;
360 Если (AttrSplineType* Channel = GetTypedAttributeChannel<AttrSplineType>(Name))
362   Вызывает Channel->SetValue(Index, Value)
363   Вызывает Channel->UpdateTangents()
```

<a id="sym-1290415"></a>

## FTangentSpline::RemoveAttributeValue

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 368 · function

```
void FTangentSpline::RemoveAttributeValue(FName Name,int32 Index)
```

AST · строки 368–393

```
370 Операция — using AttrSplineType = UE::Geometry::Spline::TTangentBezierSpline<AttrType>;
371 Объявляет — using UE::Geometry::FInterval1f;
373 Если (AttrSplineType* Channel = GetTypedAttributeChannel<AttrSplineType>(Name))
375   Если (Channel->GetNumPoints() > 1)
377     Если (Index == 0)
379       Объявляет — FInterval1f NewMappingRange = GetMappedChildSpace(Name);
380       Записывает в NewMappingRange.Min значение GetAttributeParameter<AttrType>(Name, Index + 1)
381       Вызывает SetAttributeChannelRange(Name, NewMappingRange, EMappingRangeSpace::Parent)
383     Иначе
383       Если (Index == Channel->GetNumPoints() - 1)
385         Объявляет — FInterval1f NewMappingRange = GetMappedChildSpace(Name);
386         Записывает в NewMappingRange.Max значение GetAttributeParameter<AttrType>(Name, Index - 1)
387         Вызывает SetAttributeChannelRange(Name, NewMappingRange, EMappingRangeSpace::Parent)
391   Вызывает Channel->RemovePoint(Index)
```

<a id="sym-1290416"></a>

## FTangentSpline::GetAttributeValue

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 396 · function

```
AttrType FTangentSpline::GetAttributeValue(const FName & Name,int32 Index) const
```

AST · строки 396–406

```
398 Операция — using AttrSplineType = UE::Geometry::Spline::TTangentBezierSpline<AttrType>;
400 Если (AttrSplineType* Channel = GetTypedAttributeChannel<AttrSplineType>(Name))
402   Возвращает Channel->GetValue(Index)
405 Возвращает AttrType()
```

<a id="sym-1290417"></a>

## FTangentSpline::NumAttributeValues

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 409 · function

```
int32 FTangentSpline::NumAttributeValues(FName Name) const
```

AST · строки 409–419

```
411 Операция — using AttrSplineType = UE::Geometry::Spline::TTangentBezierSpline<AttrType>;
413 Если (AttrSplineType* Channel = GetTypedAttributeChannel<AttrSplineType>(Name))
415   Возвращает Channel->GetNumPoints()
418 Возвращает 0
```

<a id="sym-1290418"></a>

## FTangentSpline::SetAttributeParameter

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 422 · function

```
int32 FTangentSpline::SetAttributeParameter(const FName & Name,int32 Index,float Parameter)
```

AST с фрагментами · строки 422–626

```
424 Операция — using AttrSplineType = UE::Geometry::Spline::TTangentBezierSpline<AttrType>;
425 Объявляет — using UE::Geometry::FInterval1f;
427 Если (AttrSplineType* Channel = GetTypedAttributeChannel<AttrSplineType>(Name))
429   Операция — ON_SCOPE_EXIT { Channel->UpdateTangents(); }
433   Объявляет — float ParentSpaceParameter = Parameter;
436   Объявляет — auto SanitizeChannelSpace = [Channel]() { const FInterval1f ChannelSpace = Channel->GetParameterSpace(); if (!ensureAlwaysMsgf(ChannelSpace.Min < ChannelSpace.Max, TEXT("Degenerate attribute channel parameter space detected, cannot sanitize."))) { return; } const float KnotOffset = -1.f * ChannelSpace.Min; const float KnotScaleFactor = 1.f / (ChannelSpace.Max - ChannelSpace.Min); TArray<UE::Geometry::Spline::FKnot> Knots = Channel->GetKnotVector(); for (UE::Geometry::Spline::FKnot& Knot : Knots) { Knot.Value += KnotOffset; Knot.Value *= KnotScaleFactor; } Channel->SetKnotVector(Knots); };
458   Объявляет — auto SetParentSpaceParameter = [this, &ParentSpaceParameter, Name, Channel, &Index]() -> int32 { const float CurrentChildSpaceParameter = MapParameterToChildSpace(Name, GetAttributeParameter<AttrType>(Name, Index)); const float DesiredChildSpaceParameter = MapParameterToChildSpace(Name, ParentSpaceParameter); constexpr float MinStep = 2.f * UE_KINDA_SMALL_NUMBER; float NewChildSpaceParameter = DesiredChildSpaceParameter > CurrentChildSpaceParameter ? FMath::Max(DesiredChildSpaceParameter, CurrentChildSpaceParameter + MinStep) : FMath::Min(DesiredChildSpaceParameter, CurrentChildSpaceParameter - MinStep); return Channel->SetParameter(Index, NewChildSpaceParameter); };
480   Если (Channel->GetNumPoints() == 1)
482     Вызывает SetAttributeChannelRange(Name, FInterval1f(ParentSpaceParameter, ParentSpaceParameter), EMappingRangeSpace::Parent)
483     Возвращает Index
485   Иначе
485     Если (Channel->GetNumPoints() == 2)
487       Объявляет — FInterval1f MappedRange = GetMappedChildSpace(Name);
488       Объявляет — float& RangeBound = Index == 0 ? MappedRange.Min : MappedRange.Max;
489       Записывает в RangeBound значение ParentSpaceParameter
491       Если (MappedRange.Min > MappedRange.Max)
494         Вызывает Channel->SetParameter(1, Channel->GetParameter(0) - 1.f)
495         Вызывает SetAttributeChannelRange(Name, FInterval1f(MappedRange.Max, MappedRange.Min), EMappingRangeSpace::Parent)
496         Записывает в Index значение Index == 0 ? 1 : 0
498       Иначе
500         Вызывает SetAttributeChannelRange(Name, MappedRange, EMappingRangeSpace::Parent)
503       Возвращает Index
505     Иначе
505       Если (Index == 0)
508         Объявляет — TArray<float> InternalParameters = CacheChannelKnots<float>(Name);
510         Объявляет — float ParentSpaceUpperBound = GetMappedChildSpace(Name).Max;
511         Объявляет — const float NeighborParentSpaceParameter = GetAttributeParameter<AttrType>(Name, Index + 1);
512         Объявляет — const bool bAttributesWillReorder = ParentSpaceParameter > NeighborParentSpaceParameter;
515         Если (bAttributesWillReorder)
517           Записывает в Index значение SetParentSpaceParameter()
520           Объявляет — const int32 InvalidatedInternalParameterIdx = FMath::Clamp(Index - 1, 0, InternalParameters.Num() - 1);
521           Цикл — for (int InternalParameterIdx = 1; InternalParameterIdx <= InvalidatedInternalParameterIdx; ++InternalParameterIdx)
523             Записывает в InternalParameters[InternalParameterIdx - 1] значение InternalParameters[InternalParameterIdx]
527           Если (Index == Channel->GetNumPoints() - 1)
530             Записывает в InternalParameters[InvalidatedInternalParameterIdx] значение ParentSpaceUpperBound
532           Иначе
535             Записывает в InternalParameters[InvalidatedInternalParameterIdx] значение ParentSpaceParameter
540         Записывает в ParentSpaceUpperBound значение Index == Channel->GetNumPoints() - 1 ? ParentSpaceParameter : ParentSpaceUpperBound
541         Объявляет — const float ParentSpaceLowerBound = bAttributesWillReorder ? NeighborParentSpaceParameter : ParentSpaceParameter;
542         Вызывает SetAttributeChannelRange(Name, FInterval1f(ParentSpaceLowerBound, ParentSpaceUpperBound), EMappingRangeSpace::Parent)
545         Вызывает RestoreChannelKnots(Name, InternalParameters)
547         Если (bAttributesWillReorder)
549           Вызывает SanitizeChannelSpace()
552         Возвращает Index
554       Иначе
554         Если (Index == Channel->GetNumPoints() - 1)
557           Объявляет — TArray<float> InternalParameters = CacheChannelKnots<float>(Name);
559           Объявляет — float ParentSpaceLowerBound = GetMappedChildSpace(Name).Min;
560           Объявляет — const float NeighborParentSpaceParameter = GetAttributeParameter<AttrType>(Name, Index - 1);
561           Объявляет — const bool bAttributesWillReorder = ParentSpaceParameter < NeighborParentSpaceParameter;
564           Если (bAttributesWillReorder)
566             Записывает в Index значение SetParentSpaceParameter()
569             Объявляет — const int32 InvalidatedInternalParameterIdx = FMath::Clamp(Index - 1, 0, InternalParameters.Num() - 1);
570             Цикл — for (int InternalParameterIdx = InternalParameters.Num() - 2; InternalParameterIdx >= InvalidatedInternalParameterIdx; --InternalParameterIdx)
572               Записывает в InternalParameters[InternalParameterIdx + 1] значение InternalParameters[InternalParameterIdx]
576             Если (Index == 0)
579               Записывает в InternalParameters[InvalidatedInternalParameterIdx] значение ParentSpaceLowerBound
581             Иначе
584               Записывает в InternalParameters[InvalidatedInternalParameterIdx] значение ParentSpaceParameter
589           Записывает в ParentSpaceLowerBound значение Index == 0 ? ParentSpaceParameter : ParentSpaceLowerBound
590           Объявляет — float ParentSpaceUpperBound = bAttributesWillReorder ? NeighborParentSpaceParameter : ParentSpaceParameter;
591           Вызывает SetAttributeChannelRange(Name, FInterval1f(ParentSpaceLowerBound, ParentSpaceUpperBound), EMappingRangeSpace::Parent)
594           Вызывает RestoreChannelKnots(Name, InternalParameters)
596           Если (bAttributesWillReorder)
598             Вызывает SanitizeChannelSpace()
601           Возвращает Index
603         Иначе
605           Объявляет — FInterval1f MappedRange = GetMappedChildSpace(Name);
606           Записывает в Index значение SetParentSpaceParameter()
608           Если (Index == 0)
611             Записывает в MappedRange.Min значение ParentSpaceParameter
613           Иначе
613             Если (Index == Channel->GetNumPoints() - 1)
616               Записывает в MappedRange.Max значение ParentSpaceParameter
619           Вызывает SetAttributeChannelRange(Name, MappedRange, EMappingRangeSpace::Parent)
621           Возвращает Index
625 Возвращает INDEX_NONE
```

<a id="sym-1290419"></a>

## FTangentSpline::SetAttributeParameter::__anon21ccf4c00102

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 437 · function

```
FTangentSpline::SetAttributeParameter::__anon21ccf4c00102()
```

Лямбда AST · строки 437–454

```
436 Захват лямбды — [Channel]
438 Объявляет — const FInterval1f ChannelSpace = Channel->GetParameterSpace();
440 Если (!ensureAlwaysMsgf(ChannelSpace.Min < ChannelSpace.Max, TEXT("Degenerate attribute channel parameter space detected, cannot sanitize.")))
442   Завершает вызов без значения
445 Объявляет — const float KnotOffset = -1.f * ChannelSpace.Min;
446 Объявляет — const float KnotScaleFactor = 1.f / (ChannelSpace.Max - ChannelSpace.Min);
447 Объявляет — TArray<UE::Geometry::Spline::FKnot> Knots = Channel->GetKnotVector();
448 Перебор — for (UE::Geometry::Spline::FKnot& Knot : Knots)
450   Обновляет Knot.Value операцией += с KnotOffset
451   Обновляет Knot.Value операцией *= с KnotScaleFactor
453 Вызывает Channel->SetKnotVector(Knots)
```

<a id="sym-1290420"></a>

## FTangentSpline::SetAttributeParameter::__anon21ccf4c00202

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 459 · function

```
int32 FTangentSpline::SetAttributeParameter::__anon21ccf4c00202()
```

Лямбда AST · строки 459–469

```
458 Захват лямбды — [this, &ParentSpaceParameter, Name, Channel, &Index]
460 Объявляет — const float CurrentChildSpaceParameter = MapParameterToChildSpace(Name, GetAttributeParameter<AttrType>(Name, Index));
461 Объявляет — const float DesiredChildSpaceParameter = MapParameterToChildSpace(Name, ParentSpaceParameter);
463 Объявляет — constexpr float MinStep = 2.f * UE_KINDA_SMALL_NUMBER;
464 Объявляет — float NewChildSpaceParameter = DesiredChildSpaceParameter > CurrentChildSpaceParameter ? FMath::Max(DesiredChildSpaceParameter, CurrentChildSpaceParameter + MinStep) : FMath::Min(DesiredChildSpaceParameter, CurrentChildSpaceParameter - MinStep);
468 Возвращает Channel->SetParameter(Index, NewChildSpaceParameter)
```

<a id="sym-1290421"></a>

## FTangentSpline::GetAttributeParameter

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 629 · function

```
float FTangentSpline::GetAttributeParameter(const FName & Name,int32 Index) const
```

AST · строки 629–638

```
631 Операция — using AttrSplineType = UE::Geometry::Spline::TTangentBezierSpline<AttrType>;
633 Если (AttrSplineType* Channel = GetTypedAttributeChannel<AttrSplineType>(Name))
635   Возвращает MapParameterFromChildSpace(Name, Channel->GetParameter(Index))
637 Возвращает 0.0f
```

<a id="sym-1290422"></a>

## FTangentSpline::CacheChannelKnots

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 641 · function

```
TArray<AttrType> FTangentSpline::CacheChannelKnots(const FName & InName) const
```

AST · строки 641–656

```
643 Операция — using AttrSplineType = UE::Geometry::Spline::TTangentBezierSpline<AttrType>;
645 Объявляет — TArray<float> InternalParameters;
647 Если (AttrSplineType* Channel = GetTypedAttributeChannel<AttrSplineType>(InName))
649   Цикл — for (int InternalIdx = 1; InternalIdx < Channel->GetNumPoints() - 1; ++InternalIdx)
651     Вызывает InternalParameters.Add(MapParameterFromChildSpace(InName, Channel->GetParameter(InternalIdx)))
655 Возвращает InternalParameters
```

<a id="sym-1290423"></a>

## FTangentSpline::RestoreChannelKnots

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 659 · function

```
void FTangentSpline::RestoreChannelKnots(const FName & InName,const TArray<AttrType> & InKnots)
```

AST · строки 659–676

```
661 Операция — using AttrSplineType = UE::Geometry::Spline::TTangentBezierSpline<AttrType>;
663 Если (InKnots.Num() == 0)
663   Завершает вызов без значения
665 Если (AttrSplineType* Channel = GetTypedAttributeChannel<AttrSplineType>(InName))
668   Если (ensureAlwaysMsgf(InKnots.Num() == Channel->GetNumPoints() - 2, TEXT("Invalid number of knots!")))
670     Цикл — for (int InternalIdx = 1; InternalIdx < Channel->GetNumPoints() - 1; ++InternalIdx)
672       Вызывает Channel->SetParameter(InternalIdx, MapParameterToChildSpace(InName, InKnots[InternalIdx - 1]))
```

<a id="sym-1290424"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 689 · function

```
FArchive & operator <<(FArchive & Ar,FLegacyTangentSpline & Spline)
```

Границы Ctags · строки 689–693

```
691 Вызывает Spline.Serialize(Ar)
692 Возвращает Ar
```

<a id="sym-1290425"></a>

## FLegacyTangentSpline::Serialize

Source/Runtime/Engine/Classes/Curves/Splines/TangentSpline.h, строка 695 · prototype

```
UE_API bool FLegacyTangentSpline::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324372)

<a id="sym-1290426"></a>

## FStringCurveKey::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 18 · prototype

```
FStringCurveKey::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290427"></a>

## FStringCurveKey::FStringCurveKey

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 29 · function

```
FStringCurveKey::FStringCurveKey()
```

AST · строки 29–31

```
30 Инициализирует — : Time(0.0f)
31 Пустое тело функции.
```

<a id="sym-1290428"></a>

## FStringCurveKey::FStringCurveKey

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 34 · function

```
FStringCurveKey::FStringCurveKey(float InTime,const FString & InValue)
```

AST · строки 34–37

```
35 Инициализирует — : Time(InTime) , Value(InValue)
37 Пустое тело функции.
```

<a id="sym-1290429"></a>

## FStringCurveKey::operator ==

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 43 · prototype

```
bool FStringCurveKey::operator ==(const FStringCurveKey & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324373)

<a id="sym-1290430"></a>

## FStringCurveKey::operator !=

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 44 · prototype

```
bool FStringCurveKey::operator !=(const FStringCurveKey & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324374)

<a id="sym-1290431"></a>

## FStringCurveKey::Serialize

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 45 · prototype

```
bool FStringCurveKey::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324375)

<a id="sym-1290432"></a>

## operator <<

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 48 · function

```
FArchive & operator <<(FArchive & Ar,FStringCurveKey & Key)
```

Границы Ctags · строки 48–52

```
50 Вызывает Key.Serialize(Ar)
51 Возвращает Ar
```

<a id="sym-1290433"></a>

## FStringCurve::~FStringCurve

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 80 · prototype

```
GENERATED_USTRUCT_BODY () FStringCurve::~FStringCurve()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1290434"></a>

## FStringCurve::HasAnyData

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 87 · function

```
bool FStringCurve::HasAnyData() const
```

AST · строки 87–90

```
89 Возвращает DefaultValue.Len() || Keys.Num()
```

<a id="sym-1290435"></a>

## FStringCurve::AddKey

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 99 · prototype

```
FKeyHandle FStringCurve::AddKey(float InTime,const FString & InValue,FKeyHandle KeyHandle=FKeyHandle ())
```

[Разбор связанной реализации](symbols-1325.md#sym-1324376)

Комментарий исходника

```
Add a new key to the curve with the supplied Time and Value. Returns the handle of the new key.

@param InTime The time at which to add the key.
@param InValue The value of the key.
@param KeyHandle Optional handle for the new key.
```

<a id="sym-1290436"></a>

## FStringCurve::DeleteKey

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 106 · prototype

```
void FStringCurve::DeleteKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324377)

Комментарий исходника

```
Remove the specified key from the curve.

@param KeyHandle Handle to the key to remove.
```

<a id="sym-1290437"></a>

## FStringCurve::Eval

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 115 · prototype

```
FString FStringCurve::Eval(float Time,const FString & InDefaultValue) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324378)

Комментарий исходника

```
Evaluate the curve at the specified time.

@param Time The time to evaluate.
@param InDefaultValue The default value if no key exists.
@return The evaluated string.
```

<a id="sym-1290438"></a>

## FStringCurve::FindKey

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 124 · prototype

```
FKeyHandle FStringCurve::FindKey(float KeyTime,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324379)

Комментарий исходника

```
Finds a key a the specified time.

@param KeyTime The time at which to find the key.
@param KeyTimeTolerance The key time tolerance to use for equality.
@return A handle to the key, or invalid key handle if not found.
```

<a id="sym-1290439"></a>

## FStringCurve::GetDefaultValue

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 127 · function

```
FString FStringCurve::GetDefaultValue() const
```

AST · строки 127–130

```
129 Возвращает DefaultValue
```

<a id="sym-1290440"></a>

## FStringCurve::GetKey

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 138 · prototype

```
FStringCurveKey & FStringCurve::GetKey(FKeyHandle KeyHandle)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324380)

Комментарий исходника

```
Get a key.

@param KeyHandle The handle of the key to get.
@return The key.
```

<a id="sym-1290441"></a>

## FStringCurve::GetKey

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 139 · prototype

```
FStringCurveKey FStringCurve::GetKey(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324381)

<a id="sym-1290442"></a>

## FStringCurve::GetKeys

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 146 · function

```
const TArray<FStringCurveKey> & FStringCurve::GetKeys() const
```

Границы Ctags · строки 146–149

```
148 Возвращает Keys
```

<a id="sym-1290443"></a>

## FStringCurve::GetKeyTime

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 157 · prototype

```
float FStringCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324382)

Комментарий исходника

```
Get the time for the Key with the specified index.

@param KeyHandle Handle to the key whose time to get.
@return The key's time.
```

<a id="sym-1290444"></a>

## FStringCurve::GetKeyValue

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 165 · prototype

```
FString FStringCurve::GetKeyValue(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324383)

Комментарий исходника

```
Get the value for the Key with the specified index.

@param KeyHandle Handle to the key whose value to get.
@return The key's value.
```

<a id="sym-1290445"></a>

## FStringCurve::SetDefaultValue

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 172 · function

```
void FStringCurve::SetDefaultValue(const FString & InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1290446"></a>

## FStringCurve::ClearDefaultValue

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 180 · function

```
void FStringCurve::ClearDefaultValue()
```

Передаёт управление DefaultValue.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает DefaultValue.Empty()
```

<a id="sym-1290447"></a>

## FStringCurve::SetKeyTime

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 191 · prototype

```
void FStringCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324384)

Комментарий исходника

```
Move a key to a new time.

@param KeyHandle The handle of the key to change.
@param NewTime The new time to set on the key.
```

<a id="sym-1290448"></a>

## FStringCurve::SetKeyValue

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 199 · prototype

```
void FStringCurve::SetKeyValue(FKeyHandle KeyHandle,FString NewValue)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324385)

Комментарий исходника

```
Assign a new value to a key.

@param KeyHandle The handle of the key to change.
@param NewTime The new value to set on the key.
```

<a id="sym-1290449"></a>

## FStringCurve::UpdateOrAddKey

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 208 · prototype

```
FKeyHandle FStringCurve::UpdateOrAddKey(float InTime,const FString & InValue,float KeyTimeTolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324386)

Комментарий исходника

```
Finds the key at InTime, and updates its value. If it can't find the key within the KeyTimeTolerance, it adds one at that time.

@param InTime The time at which the key should be added or updated.
@param InValue The value of the key.
@param KeyTimeTolerance The tolerance used for key time equality.
```

<a id="sym-1290450"></a>

## FStringCurve::RemoveRedundantKeys

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 211 · prototype

```
void FStringCurve::RemoveRedundantKeys()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324387)

Комментарий исходника

```
Tries to reduce the number of keys required for accurate evaluation (removing duplicates)
```

<a id="sym-1290451"></a>

## FStringCurve::GetNumKeys

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 216 · function

```
int32 FStringCurve::GetNumKeys() const
```

Возвращает результат Keys.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает Keys.Num()
```

<a id="sym-1290452"></a>

## FStringCurve::Duplicate

Source/Runtime/Engine/Classes/Curves/StringCurve.h, строка 219 · function

```
FIndexedCurve * FStringCurve::Duplicate() const
```

AST · строки 219–219

```
219 Возвращает new FStringCurve(*this)
```

<a id="sym-1290453"></a>

## UDataDrivenCVarEngineSubsystem::UDataDrivenCVarEngineSubsystem

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 24 · function

```
UDataDrivenCVarEngineSubsystem::UDataDrivenCVarEngineSubsystem()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1290454"></a>

## UDataDrivenCVarEngineSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 26 · prototype

```
UDataDrivenCVarEngineSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnDataDrivenCVarChanged,FString,CVarName)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataDrivenCVarChanged,FString,CVarName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1290455"></a>

## FDataDrivenConsoleVariable::FDataDrivenConsoleVariable

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 48 · function

```
FDataDrivenConsoleVariable::FDataDrivenConsoleVariable()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1290456"></a>

## FDataDrivenConsoleVariable::~FDataDrivenConsoleVariable

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 49 · prototype

```
FDataDrivenConsoleVariable::~FDataDrivenConsoleVariable()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324575)

<a id="sym-1290457"></a>

## FDataDrivenConsoleVariable::Refresh

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 70 · prototype

```
void FDataDrivenConsoleVariable::Refresh()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324578)

<a id="sym-1290458"></a>

## FDataDrivenConsoleVariable::Register

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 73 · prototype

```
void FDataDrivenConsoleVariable::Register()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324576)

<a id="sym-1290459"></a>

## FDataDrivenConsoleVariable::UnRegister

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 74 · prototype

```
void FDataDrivenConsoleVariable::UnRegister(bool bUseShadowName=false)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324577)

<a id="sym-1290460"></a>

## UDataDrivenConsoleVariableSettings::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 93 · prototype

```
UDataDrivenConsoleVariableSettings::DECLARE_EVENT_OneParam(UDataDrivenConsoleVariableSettings,FOnStageChanged,const FString &)
```

Явное объявление · строки 93–93

```
Объявляет событие. Аргументы объявления — (UDataDrivenConsoleVariableSettings,FOnStageChanged,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1290461"></a>

## UDataDrivenConsoleVariableSettings::OnDataDrivenChange

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 99 · prototype

```
void UDataDrivenConsoleVariableSettings::OnDataDrivenChange(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324581)

<a id="sym-1290462"></a>

## UDataDrivenConsoleVariableSettings::PostInitProperties

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 102 · prototype

```
void UDataDrivenConsoleVariableSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324579)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1290463"></a>

## UDataDrivenConsoleVariableSettings::PostReloadConfig

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 103 · prototype

```
void UDataDrivenConsoleVariableSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324580)

<a id="sym-1290464"></a>

## UDataDrivenConsoleVariableSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 106 · prototype

```
void UDataDrivenConsoleVariableSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324582)

<a id="sym-1290465"></a>

## UDataDrivenConsoleVariableSettings::GetCategoryName

Source/Runtime/Engine/Classes/DataDrivenCVars/DataDrivenCVars.h, строка 109 · prototype

```
FName UDataDrivenConsoleVariableSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324583)

<a id="sym-1290466"></a>

## UDebugDrawComponent::CreateSceneProxy

Source/Runtime/Engine/Classes/Debug/DebugDrawComponent.h, строка 55 · prototype

```
FPrimitiveSceneProxy * UDebugDrawComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324830)

Комментарий исходника

```
Method overriden and marked as final since derived class should override `CreateDebugSceneProxy`
```

<a id="sym-1290467"></a>

## UDebugDrawComponent::CreateDebugSceneProxy

Source/Runtime/Engine/Classes/Debug/DebugDrawComponent.h, строка 58 · function

```
FDebugRenderSceneProxy * UDebugDrawComponent::CreateDebugSceneProxy()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 58–58

```
58 Возвращает nullptr
```

<a id="sym-1290468"></a>

## UDebugDrawComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/Debug/DebugDrawComponent.h, строка 60 · prototype

```
void UDebugDrawComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324831)

<a id="sym-1290469"></a>

## UDebugDrawComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/Debug/DebugDrawComponent.h, строка 61 · prototype

```
void UDebugDrawComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324832)

<a id="sym-1290470"></a>

## UDebugDrawComponent::GetDebugDrawDelegateHelper

Source/Runtime/Engine/Classes/Debug/DebugDrawComponent.h, строка 64 · function

```
FDebugDrawDelegateHelper & UDebugDrawComponent::GetDebugDrawDelegateHelper()
```

Границы Ctags · строки 64–64

```
64 Возвращает DebugDrawDelegateHelper
```

<a id="sym-1290471"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Debug/DebugDrawService.h, строка 18 · prototype

```
DECLARE_DELEGATE_TwoParams(FDebugDrawDelegate,UCanvas *,APlayerController *)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FDebugDrawDelegate,UCanvas *,APlayerController *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1290472"></a>

## UDebugDrawService::Register

Source/Runtime/Engine/Classes/Debug/DebugDrawService.h, строка 25 · prototype

```
FDelegateHandle UDebugDrawService::Register(const TCHAR * Name,const FDebugDrawDelegate & NewDelegate)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324835)

<a id="sym-1290473"></a>

## UDebugDrawService::Unregister

Source/Runtime/Engine/Classes/Debug/DebugDrawService.h, строка 26 · prototype

```
void UDebugDrawService::Unregister(FDelegateHandle HandleToRemove)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324836)

<a id="sym-1290474"></a>

## UDebugDrawService::Draw

Source/Runtime/Engine/Classes/Debug/DebugDrawService.h, строка 29 · prototype

```
void UDebugDrawService::Draw(const FEngineShowFlags Flags,UCanvas * Canvas,APlayerController * PlayerController=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324838)

Комментарий исходника

```
Draws debug canvas that has already been initialized to a viewport
```

<a id="sym-1290475"></a>

## UDebugDrawService::Draw

Source/Runtime/Engine/Classes/Debug/DebugDrawService.h, строка 32 · prototype

```
void UDebugDrawService::Draw(const FEngineShowFlags Flags,FViewport * Viewport,FSceneView * View,FCanvas * Canvas,UCanvas * CanvasObject=nullptr,APlayerController * PlayerController=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324837)

Комментарий исходника

```
Initialize a debug canvas object then calls above draw. If CanvasObject is null it will find/create it for you
```

<a id="sym-1290476"></a>

## UDebugDrawService::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Debug/DebugDrawService.h, строка 49 · prototype

```
UDebugDrawService::DECLARE_MULTICAST_DELEGATE_TwoParams(FDebugDrawMulticastDelegate,UCanvas *,APlayerController *)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FDebugDrawMulticastDelegate,UCanvas *,APlayerController *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1290477"></a>

## UReporterBase::Draw

Source/Runtime/Engine/Classes/Debug/ReporterBase.h, строка 33 · function

```
void UReporterBase::Draw(UCanvas * Canvas)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1290478"></a>

## UReporterBase::ToScreenSpace

Source/Runtime/Engine/Classes/Debug/ReporterBase.h, строка 43 · prototype

```
FVector2D UReporterBase::ToScreenSpace(const FVector2D & InVector,UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324840)

Комментарий исходника

```
Helper to convert vectors from normalized into screen space
@param InVector Normalized screen space coordinates to convert to screen space
@param Canvas The canvas we wish to use during the conversion
@return The screen space coordinates based on the size of the canvas
```

<a id="sym-1290479"></a>

## UReporterBase::DrawLine

Source/Runtime/Engine/Classes/Debug/ReporterBase.h, строка 52 · prototype

```
void UReporterBase::DrawLine(UCanvas * Canvas,const FVector2D & StartPos,const FVector2D & EndPos,const FLinearColor & Color,EReporterLineStyle::Type LineStyle=EReporterLineStyle::Line)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324841)

Комментарий исходника

```
Helper to draw a line from normalized to screen space
@param Canvas The canvas to draw to
@param StartPos The start position of the line, in normalized coordinates
@param EndPos The end position of the line, in normalized coordinates
@param Color The color to draw the line
@param LineStyle The style to draw the line
```

<a id="sym-1290480"></a>

## UReporterBase::DrawTriangle

Source/Runtime/Engine/Classes/Debug/ReporterBase.h, строка 61 · prototype

```
void UReporterBase::DrawTriangle(UCanvas * Canvas,const FVector2D & Vertex1,const FVector2D & Vertex2,const FVector2D & Vertex3,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324842)

Комментарий исходника

```
Helper to draw a triangle from normalized to screen space
@param Canvas The canvas to draw to
@param Vertex0 The position of the first vertex that makes up the triangle, in normalized coordinates
@param Vertex1 The position of the second vertex that makes up the triangle, in normalized coordinates
@param Vertex2 The position of the third vertex that makes up the triangle, in normalized coordinates
@param Color The color to draw the triangle
```

<a id="sym-1290481"></a>

## FGraphThreshold::FGraphThreshold

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 64 · function

```
FGraphThreshold::FGraphThreshold()
```

AST · строки 64–70

```
65 Инициализирует — : Threshold(0.0f), Color(FLinearColor::White), ThresholdName("UNDEFINED")
68 Пустое тело функции.
```

<a id="sym-1290482"></a>

## FGraphThreshold::FGraphThreshold

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 72 · function

```
FGraphThreshold::FGraphThreshold(float InThreshold,const FLinearColor & InColor,FString InName)
```

AST · строки 72–78

```
73 Инициализирует — : Threshold(InThreshold), Color(InColor), ThresholdName(InName)
76 Пустое тело функции.
```

<a id="sym-1290483"></a>

## UReporterGraph::SetStyles

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 111 · function

```
void UReporterGraph::SetStyles(EGraphAxisStyle::Type NewAxisStyle,EGraphDataStyle::Type NewDataStyle)
```

AST · строки 111–111

```
111 Записывает в AxisStyle значение NewAxisStyle
111 Записывает в DataStyle значение NewDataStyle
```

<a id="sym-1290484"></a>

## UReporterGraph::SetAxesColor

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 116 · function

```
void UReporterGraph::SetAxesColor(FLinearColor NewAxesColor)
```

Выполняет присваивание AxesColor из NewAxesColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в AxesColor значение NewAxesColor
```

<a id="sym-1290485"></a>

## UReporterGraph::SetGraphScreenSize

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 124 · prototype

```
void UReporterGraph::SetGraphScreenSize(float MinX,float MaxX,float MinY,float MaxY)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324844)

Комментарий исходника

```
Set The size of the graph.
@param MinX The normalized minimum X extent of the graph.
@param MaxX The normalized maximum X extent of the graph.
@param MinY The normalized minimum Y extent of the graph.
@param MaxY The normalized maximum Y extent of the graph.
```

<a id="sym-1290486"></a>

## UReporterGraph::SetGraphScreenSize

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 130 · prototype

```
void UReporterGraph::SetGraphScreenSize(const FVector2D & Min,const FVector2D & Max)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324845)

Комментарий исходника

```
Set The size of the graph.
@param Min The normalized minimum extent of the graph.
@param Max The normalized maximum extent of the graph.
```

<a id="sym-1290487"></a>

## UReporterGraph::Draw

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 135 · prototype

```
void UReporterGraph::Draw(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324846)

Комментарий исходника

```
Main draw call for the Graph.
@param Canvas The canvas to draw this graph to.
```

<a id="sym-1290488"></a>

## UReporterGraph::SetAxesMinMax

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 143 · prototype

```
void UReporterGraph::SetAxesMinMax(float MinX,float MaxX,float MinY,float MaxY)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324847)

Комментарий исходника

```
Set the axis min and max data for both axes.
@param MinX The normalized minimum X data.
@param MaxX The normalized maximum X data.
@param MinY The normalized minimum Y data.
@param MaxY The normalized maximum Y data.
```

<a id="sym-1290489"></a>

## UReporterGraph::SetAxesMinMax

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 149 · prototype

```
void UReporterGraph::SetAxesMinMax(const FVector2D & Min,const FVector2D & Max)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324848)

Комментарий исходника

```
Set the axis min and max data for both axes.
@param MinX The normalized minimum X data.
@param MinY The normalized minimum Y data.
```

<a id="sym-1290490"></a>

## UReporterGraph::SetNotchesPerAxis

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 155 · function

```
void UReporterGraph::SetNotchesPerAxis(int NewNumXNotches,int NewNumYNotches)
```

AST · строки 155–155

```
155 Записывает в NumXNotches значение NewNumXNotches
155 Записывает в NumYNotches значение NewNumYNotches
```

<a id="sym-1290491"></a>

## UReporterGraph::SetNumGraphLines

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 160 · prototype

```
void UReporterGraph::SetNumGraphLines(int32 NumDataLines)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324849)

Комментарий исходника

```
Set the number of graph lines.
@param NumDataLines The number of lines to plot on this graph.
```

<a id="sym-1290492"></a>

## UReporterGraph::GetGraphLine

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 166 · prototype

```
FGraphLine * UReporterGraph::GetGraphLine(int32 LineIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324850)

Комментарий исходника

```
Get a pointer to a graph line.
@param LineIndex Index of the graph line.
@return Pointer to the graph line. Do not cache. May return NULL.
```

<a id="sym-1290493"></a>

## UReporterGraph::SetNumThresholds

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 171 · prototype

```
void UReporterGraph::SetNumThresholds(int32 NumThresholds)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324851)

Комментарий исходника

```
Set the number of Thresholds to display on this graph.
@param NumThresholds The number of Thresholds.
```

<a id="sym-1290494"></a>

## UReporterGraph::GetThreshold

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 177 · prototype

```
FGraphThreshold * UReporterGraph::GetThreshold(int32 ThresholdIndex)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324852)

Комментарий исходника

```
Get a pointer to a threshold.
@param ThresholdIndex Index of the threshold.
@return Pointer to the threshold. Do not cache. May return NULL.
```

<a id="sym-1290495"></a>

## UReporterGraph::SetBackgroundColor

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 182 · prototype

```
void UReporterGraph::SetBackgroundColor(FColor Color)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324853)

Комментарий исходника

```
Sets background color.
@param Color Color to set as background.
```

<a id="sym-1290496"></a>

## UReporterGraph::SetLegendPosition

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 187 · prototype

```
void UReporterGraph::SetLegendPosition(ELegendPosition::Type Position)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324854)

Комментарий исходника

```
Sets position where to draw legend.
@param Position Actual position for legend.
```

<a id="sym-1290497"></a>

## UReporterGraph::OffsetDataSets

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 192 · function

```
void UReporterGraph::OffsetDataSets(bool Enable)
```

Выполняет присваивание bOffsetDataSets из Enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–192

```
192 Записывает в bOffsetDataSets значение Enable
```

<a id="sym-1290498"></a>

## UReporterGraph::IsOffsetForDataSetsEnabled

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 195 · function

```
bool UReporterGraph::IsOffsetForDataSetsEnabled()
```

AST · строки 195–195

```
195 Возвращает !!bOffsetDataSets
```

<a id="sym-1290499"></a>

## UReporterGraph::SetCursorLocation

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 198 · function

```
void UReporterGraph::SetCursorLocation(float InValue)
```

Выполняет присваивание CursorLocation из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–198

```
198 Записывает в CursorLocation значение InValue
```

<a id="sym-1290500"></a>

## UReporterGraph::UseTinyFont

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 201 · function

```
void UReporterGraph::UseTinyFont(bool InUseTinyFont)
```

Выполняет присваивание bUseTinyFont из InUseTinyFont. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–201

```
201 Записывает в bUseTinyFont значение InUseTinyFont
```

<a id="sym-1290501"></a>

## UReporterGraph::DrawCursorOnGraph

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 204 · function

```
void UReporterGraph::DrawCursorOnGraph(bool InDrawCursorOnGraph)
```

Выполняет присваивание bDrawCursorOnGraph из InDrawCursorOnGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–204

```
204 Записывает в bDrawCursorOnGraph значение InDrawCursorOnGraph
```

<a id="sym-1290502"></a>

## UReporterGraph::DrawExtremesOnGraph

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 206 · function

```
void UReporterGraph::DrawExtremesOnGraph(bool InDrawExtremes)
```

Выполняет присваивание bDrawExtremes из InDrawExtremes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–206

```
206 Записывает в bDrawExtremes значение InDrawExtremes
```

<a id="sym-1290503"></a>

## UReporterGraph::DrawBackground

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 211 · prototype

```
void UReporterGraph::DrawBackground(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324855)

Комментарий исходника

```
Draw background under graph.
@param Canvas The canvas to draw on.
```

<a id="sym-1290504"></a>

## UReporterGraph::DrawLegend

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 216 · prototype

```
void UReporterGraph::DrawLegend(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324856)

Комментарий исходника

```
Draw the Legend.
@param Canvas The canvas to draw on.
```

<a id="sym-1290505"></a>

## UReporterGraph::DrawAxes

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 221 · prototype

```
void UReporterGraph::DrawAxes(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324857)

Комментарий исходника

```
Draw the Axes.
@param Canvas The canvas to draw on.
```

<a id="sym-1290506"></a>

## UReporterGraph::DrawAxis

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 230 · prototype

```
void UReporterGraph::DrawAxis(UCanvas * Canvas,FVector2D Start,FVector2D End,float NumNotches,bool bIsVerticalAxis)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324858)

Комментарий исходника

```
Draw an individual axis.
@param Canvas The canvas to draw on.
@param Start Start position of the axis.
@param End End position of the axis.
@param NumNotches The number of notches to draw on this axis.
@param bIsVerticalAxis Is this the vertical axis of the graph?
```

<a id="sym-1290507"></a>

## UReporterGraph::DrawThresholds

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 235 · prototype

```
void UReporterGraph::DrawThresholds(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324859)

Комментарий исходника

```
Draw the thresholds.
@param Canvas The canvas to draw on.
```

<a id="sym-1290508"></a>

## UReporterGraph::DrawData

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 240 · prototype

```
void UReporterGraph::DrawData(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324860)

Комментарий исходника

```
Draw the data.
@param Canvas The canvas to draw on.
```

<a id="sym-1290509"></a>

## UReporterGraph::ToScreenSpace

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 247 · prototype

```
FVector2D UReporterGraph::ToScreenSpace(const FVector2D & InVector,UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324861)

Комментарий исходника

```
Helper to convert vectors from normalized into screen space.
@param InVector Normalized screen space coordinates to convert to screen space.
@param Canvas The canvas we wish to use during the conversion.
@return The screen space coordinates based on the size of the canvas.
```

<a id="sym-1290510"></a>

## UReporterGraph::DataToNormalized

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 253 · prototype

```
FVector2D UReporterGraph::DataToNormalized(const FVector2D & InVector)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324862)

Комментарий исходника

```
Helper to convert data from raw data into screen space.
@param InVector 2D plot point in data space.
@return The data space coordinate converted to normalized screen coordinates.
```

<a id="sym-1290511"></a>

## UReporterGraph::GetDefaultFont

Source/Runtime/Engine/Classes/Debug/ReporterGraph.h, строка 256 · prototype

```
UFont * UReporterGraph::GetDefaultFont()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324863)

Комментарий исходника

```
Returns default font used to print texts.
```

<a id="sym-1290512"></a>

## DECLARE_DELEGATE

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 17 · prototype

```
DECLARE_DELEGATE(FOnCVarsUpdated)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCVarsUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1290513"></a>

## UDeviceProfile::PostReloadConfig

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 58 · function

```
void UDeviceProfile::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

AST · строки 58–63

```
60 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
62 Вызывает ValidateTextureLODGroups()
```

<a id="sym-1290514"></a>

## UDeviceProfile::GetConfigOverridePlatform

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 74 · function

```
const TCHAR * UDeviceProfile::GetConfigOverridePlatform() const
```

AST · строки 74–77

```
76 Возвращает ConfigPlatform.Len() ? *ConfigPlatform : Super::GetConfigOverridePlatform()
```

<a id="sym-1290515"></a>

## UDeviceProfile::GatherParentCVarInformationRecursively

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 84 · prototype

```
void UDeviceProfile::GatherParentCVarInformationRecursively(OUT TMap<FString,FString> & CVarInformation) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325254)

Комментарий исходника

```
Get the collection of Console Variables that this profile inherits from its' parents

@param CVarInformation - The list of inherited CVars in the format of<key:CVarName,value:CVarCompleteString>
```

<a id="sym-1290516"></a>

## UDeviceProfile::OnCVarsUpdated

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 89 · function

```
FOnCVarsUpdated & UDeviceProfile::OnCVarsUpdated()
```

Границы Ctags · строки 89–92

```
91 Возвращает CVarsUpdatedDelegate
```

<a id="sym-1290517"></a>

## UDeviceProfile::GetFragmentByTag

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 99 · prototype

```
const FSelectedFragmentProperties * UDeviceProfile::GetFragmentByTag(FName & FragmentTag) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325253)

Комментарий исходника

```
Accessor to a fragment by tag.
@param FragmentTag the name of the tag to find
@return FSelectedFragmentProperties ptr or null if FragmentTag not found.
```

<a id="sym-1290518"></a>

## UDeviceProfile::IsVisibleForAssets

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 101 · function

```
bool UDeviceProfile::IsVisibleForAssets() const
```

AST · строки 101–101

```
101 Возвращает bIsVisibleForAssets
```

<a id="sym-1290519"></a>

## UDeviceProfile::GetTextureLODSettings

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 106 · prototype

```
UTextureLODSettings * UDeviceProfile::GetTextureLODSettings() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325256)

Комментарий исходника

```
Access to the device profiles Texture LOD Settings
```

<a id="sym-1290520"></a>

## UDeviceProfile::GetParentProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 111 · prototype

```
UDeviceProfile * UDeviceProfile::GetParentProfile(bool bIncludeDefaultObject=false) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325257)

Комментарий исходника

```
Returns the parent device profile, optionally including the default object
```

<a id="sym-1290521"></a>

## UDeviceProfile::ValidateTextureLODGroups

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 115 · prototype

```
void UDeviceProfile::ValidateTextureLODGroups()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325260)

Комментарий исходника

```
Make sure our TextureLODGroups array is sorted correctly and complete
```

<a id="sym-1290522"></a>

## UDeviceProfile::ValidateProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 126 · prototype

```
void UDeviceProfile::ValidateProfile()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325259)

Комментарий исходника

```
ValidateProfile()
Validate the Profile after changes by loading it's config (.ini)
```

<a id="sym-1290523"></a>

## UDeviceProfile::BeginDestroy

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 129 · prototype

```
void UDeviceProfile::BeginDestroy()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325258)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1290524"></a>

## UDeviceProfile::PostEditChangeProperty

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 134 · prototype

```
void UDeviceProfile::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325263)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1290525"></a>

## UDeviceProfile::ModifyCVarValue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 137 · prototype

```
bool UDeviceProfile::ModifyCVarValue(const FString & CVarName,const FString & CVarValue,bool bAddIfNonExistant=false)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325264)

<a id="sym-1290526"></a>

## UDeviceProfile::GetCVarValue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 138 · prototype

```
FString UDeviceProfile::GetCVarValue(const FString & CVarName) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325266)

<a id="sym-1290527"></a>

## UDeviceProfile::GetConsolidatedCVars

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 145 · prototype

```
const TMap<FString,FString> & UDeviceProfile::GetConsolidatedCVars() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325271)

Комментарий исходника

```
Lazily generate a consolidated list of CVars, recursing up the device profile hierarchy 
 This will not include any cvars from the device's selected fragments.
 This is _not_ thread-safe (for thread-safety use ForEachConsolidatedCVar or GetConsolidatedCVarValue API instead)
```

<a id="sym-1290528"></a>

## UDeviceProfile::ForEachConsolidatedCVar

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 151 · prototype

```
void UDeviceProfile::ForEachConsolidatedCVar(const TFunctionRef<bool (const FString &,const FString &)> & FuncRef) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325273)

Комментарий исходника

```
Iterates over all consolidated string key-value CVar pairs held in this device profile, or in any parent device profile.
@param	FuncRef		Iteration function (returning false will early out and stop subsequent calls)
```

<a id="sym-1290529"></a>

## UDeviceProfile::GetConsolidatedCVarValue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 160 · prototype

```
bool UDeviceProfile::GetConsolidatedCVarValue(const TCHAR * CVarName,FString & OutString,bool bCheckDefaults=false) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325268)

Комментарий исходника

```
Get the string value of a CVar that is held in this device profile, or in any parent device profile.
@param	CVarName		The name of the CVar to find
@param	OutString		The string value of the CVar, if found
@param	bCheckDefaults	Whether to also check the IConsoleManager for the global default value for the CVar
@return true if the CVar was found in this device profile
```

<a id="sym-1290530"></a>

## UDeviceProfile::GetConsolidatedCVarValue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 169 · prototype

```
bool UDeviceProfile::GetConsolidatedCVarValue(const TCHAR * CVarName,int32 & OutValue,bool bCheckDefaults=false) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325269)

Комментарий исходника

```
Get the int32 value of a CVar that is held in this device profile, or in any parent device profile.
@param	CVarName		The name of the CVar to find
@param	OutString		The int32 value of the CVar, if found
@param	bCheckDefaults	Whether to also check the IConsoleManager for the global default value for the CVar
@return true if the CVar was found in this device profile
```

<a id="sym-1290531"></a>

## UDeviceProfile::GetConsolidatedCVarValue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 178 · prototype

```
bool UDeviceProfile::GetConsolidatedCVarValue(const TCHAR * CVarName,float & OutValue,bool bCheckDefaults=false) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325270)

Комментарий исходника

```
Get the float value of a CVar that is held in this device profile, or in any parent device profile.
@param	CVarName		The name of the CVar to find
@param	OutString		The float value of the CVar, if found
@param	bCheckDefaults	Whether to also check the IConsoleManager for the global default value for the CVar
@return true if the CVar was found in this device profile
```

<a id="sym-1290532"></a>

## UDeviceProfile::HandleCVarsChanged

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 182 · prototype

```
void UDeviceProfile::HandleCVarsChanged()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325262)

Комментарий исходника

```
Helper function to broadcast when CVars change and clear consolidated map
```

<a id="sym-1290533"></a>

## UDeviceProfile::GetAllExpandedCVars

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 193 · prototype

```
const TMap<FString,FString> & UDeviceProfile::GetAllExpandedCVars()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325276)

<a id="sym-1290534"></a>

## UDeviceProfile::GetAllPreviewCVars

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 194 · prototype

```
const TMap<FString,FString> & UDeviceProfile::GetAllPreviewCVars()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325277)

<a id="sym-1290535"></a>

## UDeviceProfile::ClearAllExpandedCVars

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 195 · prototype

```
void UDeviceProfile::ClearAllExpandedCVars()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325278)

<a id="sym-1290536"></a>

## UDeviceProfile::SetPreviewMemorySizeBucket

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 197 · prototype

```
void UDeviceProfile::SetPreviewMemorySizeBucket(EPlatformMemorySizeBucket PreviewMemorySizeBucketIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325279)

Комментарий исходника

```
Set the memory size bucket to be used when previewing this DP, changing this will reset the expanded cvars.
```

<a id="sym-1290537"></a>

## UDeviceProfile::GetPreviewMemorySizeBucket

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 198 · prototype

```
EPlatformMemorySizeBucket UDeviceProfile::GetPreviewMemorySizeBucket() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325280)

<a id="sym-1290538"></a>

## UDeviceProfile::SetPreviewTextureGroupRedirect

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 200 · prototype

```
void UDeviceProfile::SetPreviewTextureGroupRedirect(const UTextureLODSettings * InPreviewTextureGroupRedirect)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325255)

<a id="sym-1290539"></a>

## UDeviceProfile::GetPreviewTextureGroupRedirect

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 202 · function

```
const UTextureLODSettings * UDeviceProfile::GetPreviewTextureGroupRedirect() const
```

AST · строки 202–205

```
204 Возвращает PreviewTextureGroupRedirect
```

<a id="sym-1290540"></a>

## UDeviceProfile::ExpandDeviceProfileCVars

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfile.h, строка 210 · prototype

```
void UDeviceProfile::ExpandDeviceProfileCVars()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325274)

Комментарий исходника

```
calculate the cvars for another platform's deviceprofile
```

<a id="sym-1290541"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnDeviceProfileManagerUpdated)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeviceProfileManagerUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1290542"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnActiveDeviceProfileChanged)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveDeviceProfileChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1290543"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 27 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnPreviewDeviceProfileChanged)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreviewDeviceProfileChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1290544"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 31 · prototype

```
DECLARE_MULTICAST_DELEGATE(FWillReapplyDeviceProfiles)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FWillReapplyDeviceProfiles). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1290545"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 33 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnReapplyDeviceProfiles)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReapplyDeviceProfiles). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1290546"></a>

## FPushedCVarSetting::FPushedCVarSetting

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 37 · function

```
FPushedCVarSetting::FPushedCVarSetting()
```

AST · строки 37–37

```
37 Инициализирует — : SetBy(ECVF_Default)
37 Пустое тело функции.
```

<a id="sym-1290547"></a>

## FPushedCVarSetting::FPushedCVarSetting

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 38 · function

```
FPushedCVarSetting::FPushedCVarSetting(const FString & InValue,EConsoleVariableFlags InFlags)
```

AST · строки 38–41

```
39 Инициализирует — : Value(InValue) , SetBy(EConsoleVariableFlags(InFlags & ECVF_SetByMask))
41 Пустое тело функции.
```

<a id="sym-1290548"></a>

## UDeviceProfileManager::InitializeCVarsForActiveDeviceProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 61 · prototype

```
void UDeviceProfileManager::InitializeCVarsForActiveDeviceProfile(bool bPushSettings=false,bool bIsDeviceProfilePreview=false,bool bForceReload=false)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325300)

Комментарий исходника

```
Startup and select the active device profile
Then Init the CVars from this profile and it's Device profile parent tree.
```

<a id="sym-1290549"></a>

## UDeviceProfileManager::ReapplyDeviceProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 67 · prototype

```
void UDeviceProfileManager::ReapplyDeviceProfile(bool bForceReload=false,TSet<FString> * ModifiedCVars=nullptr)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325303)

Комментарий исходника

```
Reapplies the device profile. Useful when configs have changed (i.e. hotfix)
Applies base and then any overridden device profile. If ModifiedCVars is specified, then only the given CVars will be updated
```

<a id="sym-1290550"></a>

## UDeviceProfileManager::DoActiveProfilesReference

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 75 · prototype

```
bool UDeviceProfileManager::DoActiveProfilesReference(const TSet<FString> & DeviceProfilesToQuery)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325301)

Комментарий исходника

```
Examine the currently active or overridden profile for references to entries in DeviceProfilesToQuery
@param DeviceProfilesToQuery - Collection of device profiles to check.

@return true if any profiles contained in DeviceProfilesToQuery are referenced by active or overridden profile.
```

<a id="sym-1290551"></a>

## UDeviceProfileManager::CreateProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 85 · prototype

```
UDeviceProfile * UDeviceProfileManager::CreateProfile(const FString & ProfileName,const FString & ProfileType,const FString & ParentName=TEXT (""),const TCHAR * ConfigPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325306)

Комментарий исходника

```
Create a copy of a device profile from a copy.

@param ProfileName - The profile name.
@param ProfileToCopy - The profile to copy name.

@return the created profile.
```

<a id="sym-1290552"></a>

## UDeviceProfileManager::HasLoadableProfileName

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 95 · prototype

```
bool UDeviceProfileManager::HasLoadableProfileName(const FString & ProfileName,FName OptionalPlatformName=FName ())
```

[Разбор связанной реализации](symbols-1326.md#sym-1325307)

Комментарий исходника

```
Tests to see if a named device profile is available to call CreateProfile with.

@param ProfileName - The profile name.
@param ProfileToCopy - The profile to copy name.

@return the created profile.
```

<a id="sym-1290553"></a>

## UDeviceProfileManager::GetLoadableProfileNames

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 104 · prototype

```
TArray<FString> UDeviceProfileManager::GetLoadableProfileNames(FName OptionalPlatformName=FName ()) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325308)

Комментарий исходника

```
Get a list of all a named device profiles that are available to call CreateProfile with.

@param OptionalPlatformName - The platform name to use for loading.

@return matching profiles.
```

<a id="sym-1290554"></a>

## UDeviceProfileManager::DeleteProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 111 · prototype

```
void UDeviceProfileManager::DeleteProfile(UDeviceProfile * Profile)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325309)

Комментарий исходника

```
Delete a profile.

@param Profile - The profile to delete.
```

<a id="sym-1290555"></a>

## UDeviceProfileManager::FindProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 124 · prototype

```
UDeviceProfile * UDeviceProfileManager::FindProfile(const FString & ProfileName,bool bCreateProfileOnFail=true,FName OptionalPlatformName=FName ())
```

[Разбор связанной реализации](symbols-1326.md#sym-1325310)

Комментарий исходника

```
Find a profile based on the name.

@param ProfileName - The profile name to find.
@param bCreateProfileOnFail - Whether to create the profile from config if the object doesn't exist yet.
@param OptionalPlatformName - The platform name to use for loading.
@return The found profile.

NOTE: when finding a profile for a TargetPlatform, use TargetPlatform->CookingDeviceProfileName()
  do NOT use TargetPlatform->PlatformName() or ->IniPlatformName()
```

<a id="sym-1290556"></a>

## UDeviceProfileManager::SetOverrideDeviceProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 129 · prototype

```
void UDeviceProfileManager::SetOverrideDeviceProfile(UDeviceProfile * DeviceProfile)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325320)

Комментарий исходника

```
Overrides the device profile. The original profile can be restored with RestoreDefaultDeviceProfile
```

<a id="sym-1290557"></a>

## UDeviceProfileManager::RestoreDefaultDeviceProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 134 · prototype

```
void UDeviceProfileManager::RestoreDefaultDeviceProfile()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325321)

Комментарий исходника

```
Restore the device profile to the default for this device
```

<a id="sym-1290558"></a>

## UDeviceProfileManager::SetPreviewDeviceProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 142 · prototype

```
void UDeviceProfileManager::SetPreviewDeviceProfile(UDeviceProfile * DeviceProfile,FName PreviewModeTag=NAME_None)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325318)

Комментарий исходника

```
Applies the requested device profile's cvars onto the currently active DP.
It does not change the actual DP. 
Use RestorePreviewDeviceProfile to revert.
```

<a id="sym-1290559"></a>

## UDeviceProfileManager::RestorePreviewDeviceProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 147 · prototype

```
void UDeviceProfileManager::RestorePreviewDeviceProfile(FName PreviewModeTag=NAME_None)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325319)

Комментарий исходника

```
Revert the preview state.
```

<a id="sym-1290560"></a>

## UDeviceProfileManager::OnPreviewDeviceProfileChanged

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 152 · function

```
FOnPreviewDeviceProfileChanged & UDeviceProfileManager::OnPreviewDeviceProfileChanged()
```

Границы Ctags · строки 152–152

```
152 Возвращает PreviewDeviceProfileChangedDelegate
```

<a id="sym-1290561"></a>

## UDeviceProfileManager::LoadProfiles

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 158 · prototype

```
void UDeviceProfileManager::LoadProfiles()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325316)

Комментарий исходника

```
Load the device profiles from the config file.
```

<a id="sym-1290562"></a>

## UDeviceProfileManager::OnManagerUpdated

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 165 · prototype

```
FOnDeviceProfileManagerUpdated & UDeviceProfileManager::OnManagerUpdated()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325311)

Комментарий исходника

```
Returns a delegate that is invoked when manager is updated.

@return The delegate.
```

<a id="sym-1290563"></a>

## UDeviceProfileManager::OnActiveDeviceProfileChanged

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 172 · prototype

```
FOnActiveDeviceProfileChanged & UDeviceProfileManager::OnActiveDeviceProfileChanged()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325312)

Комментарий исходника

```
Returns a delegate that is invoked when the active device profile changes

@return The delegate.
```

<a id="sym-1290564"></a>

## UDeviceProfileManager::WillReapplyDeviceProfiles

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 179 · prototype

```
FWillReapplyDeviceProfiles & UDeviceProfileManager::WillReapplyDeviceProfiles()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325313)

Комментарий исходника

```
Returns a delegate that is invoked pre reapply device profiles

@return The delegate.
```

<a id="sym-1290565"></a>

## UDeviceProfileManager::OnReapplyDeviceProfiles

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 186 · prototype

```
FOnReapplyDeviceProfiles & UDeviceProfileManager::OnReapplyDeviceProfiles()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325314)

Комментарий исходника

```
Returns a delegate that is invoked post reapply device profiles

@return The delegate.
```

<a id="sym-1290566"></a>

## UDeviceProfileManager::GetProfileConfigFiles

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 191 · prototype

```
void UDeviceProfileManager::GetProfileConfigFiles(OUT TArray<FString> & OutConfigFiles)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325315)

Комментарий исходника

```
Returns the config files for all loaded device profiles, this will include platform-specific ones
```

<a id="sym-1290567"></a>

## UDeviceProfileManager::SaveProfiles

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 196 · prototype

```
void UDeviceProfileManager::SaveProfiles(bool bSaveToDefaults=false)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325317)

Комментарий исходника

```
Save the device profiles.
```

<a id="sym-1290568"></a>

## UDeviceProfileManager::GetActiveProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 203 · prototype

```
UDeviceProfile * UDeviceProfileManager::GetActiveProfile() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325333)

Комментарий исходника

```
Get the selected device profile

@return The selected profile.
```

<a id="sym-1290569"></a>

## UDeviceProfileManager::GetPreviewDeviceProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 210 · prototype

```
UDeviceProfile * UDeviceProfileManager::GetPreviewDeviceProfile() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325334)

Комментарий исходника

```
Get the currently previewing device profile. Can be null.

@return The preview profile.
```

<a id="sym-1290570"></a>

## UDeviceProfileManager::GetAllPossibleParentProfiles

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 218 · prototype

```
void UDeviceProfileManager::GetAllPossibleParentProfiles(const UDeviceProfile * ChildProfile,OUT TArray<UDeviceProfile * > & PossibleParentProfiles) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325335)

Комментарий исходника

```
Get a list of all possible parent profiles for a given device profile

@param ChildProfile				- The profile we are looking for potential parents
@param PossibleParentProfiles	- The list of profiles which would be suitable as a parent for the given profile
```

<a id="sym-1290571"></a>

## UDeviceProfileManager::GetActiveDeviceProfileName

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 225 · prototype

```
const FString UDeviceProfileManager::GetActiveDeviceProfileName()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325328)

Комментарий исходника

```
Get the current active profile name.

@return The selected profile.
```

<a id="sym-1290572"></a>

## UDeviceProfileManager::GetActiveDeviceProfileMatchedFragmentsString

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 237 · prototype

```
const FString UDeviceProfileManager::GetActiveDeviceProfileMatchedFragmentsString(bool bEnabledOnly,bool bIncludeTags,bool bAlphaSort)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325336)

Комментарий исходника

```
Get a string containing the current matched fragment list.

e.g. "Fragment1,Fragment2,[tag]Fragment3"

@param bEnabledOnly				- Only Enabled fragments will be present in the returned string.
@param bIncludeTags				- If true the Fragment string will include the tag.
@param bAlphaSort					- If true the Fragments will be in alphabetical order as opposed to application order.
@return csv string of the current matched fragments.
```

<a id="sym-1290573"></a>

## UDeviceProfileManager::GetActiveProfileName

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 246 · prototype

```
const FString UDeviceProfileManager::GetActiveProfileName()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325329)

Комментарий исходника

```
Get the selected device profile name, either the platform name, or the name
provided by a Device Profile Selector Module.

@return The selected profile.
```

<a id="sym-1290574"></a>

## UDeviceProfileManager::GetPlatformDeviceProfileName

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 254 · prototype

```
const FString UDeviceProfileManager::GetPlatformDeviceProfileName()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325327)

Комментарий исходника

```
Get the selected device profile name, either the platform name, or the name
provided by a Device Profile Selector Module.

@return The selected profile.
```

<a id="sym-1290575"></a>

## UDeviceProfileManager::GetScalabilityCVar

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 257 · prototype

```
bool UDeviceProfileManager::GetScalabilityCVar(const FString & CvarName,int32 & OutValue)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325330)

Комментарий исходника

```
Retrieves the value of a scalability group cvar if it was set by the active device profile.
```

<a id="sym-1290576"></a>

## UDeviceProfileManager::GetScalabilityCVar

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 258 · prototype

```
bool UDeviceProfileManager::GetScalabilityCVar(const FString & CvarName,float & OutValue)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325331)

<a id="sym-1290577"></a>

## UDeviceProfileManager::ChangeTaggedFragmentState

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 264 · prototype

```
void UDeviceProfileManager::ChangeTaggedFragmentState(FName FragmentTag,bool bNewState)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325299)

Комментарий исходника

```
Enable/Disable a tagged fragment of the active device profile.
This unsets the entire cvar DP state, then re-sets the new DP+fragment state.
```

<a id="sym-1290578"></a>

## UDeviceProfileManager::GetActiveDeviceProfileFragmentByTag

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 270 · prototype

```
const FSelectedFragmentProperties * UDeviceProfileManager::GetActiveDeviceProfileFragmentByTag(FName & FragmentTag) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325298)

Комментарий исходника

```
Return the selected fragment property from the currently active device profile.
null if the tag is not found.
```

<a id="sym-1290579"></a>

## UDeviceProfileManager::GatherDeviceProfileCVars

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 285 · prototype

```
TMap<FName,FString> UDeviceProfileManager::GatherDeviceProfileCVars(const FString & DeviceProfileName,EDeviceProfileMode GatherMode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325294)

Комментарий исходника

```
Walk the device profile/fragment chain to get the final set ot CVars in a unified way
```

<a id="sym-1290580"></a>

## UDeviceProfileManager::GetAllReferencedDeviceProfileCVars

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 290 · prototype

```
TMap<FName,TSet<FString>> UDeviceProfileManager::GetAllReferencedDeviceProfileCVars(UDeviceProfile * DeviceProfile)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325295)

Комментарий исходника

```
Gather all the cvars from the static device profile and then add all of the possible cvars+values from the dynamic/matched rule fragments.
```

<a id="sym-1290581"></a>

## UDeviceProfileManager::GetDPChain

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 296 · prototype

```
TArray<TTuple<FName,FString>> UDeviceProfileManager::GetDPChain(const FString & DeviceProfileName,FConfigCacheIni * ConfigSystem)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325289)

Комментарий исходника

```
Gets the parent chain and fragment that make up the final DP settings
@return a list of pairs of DP/fragment name, along with the section name to look up in ConfigSystem
```

<a id="sym-1290582"></a>

## UDeviceProfileManager::SetActiveDeviceProfile

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 304 · prototype

```
void UDeviceProfileManager::SetActiveDeviceProfile(UDeviceProfile * DeviceProfile)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325332)

Комментарий исходника

```
Set the active device profile - set via the device profile blueprint.

@param DeviceProfileName - The profile name.
```

<a id="sym-1290583"></a>

## UDeviceProfileManager::HandleDeviceProfileOverrideChange

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 309 · prototype

```
void UDeviceProfileManager::HandleDeviceProfileOverrideChange()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325322)

Комментарий исходника

```
Override CVar value change callback
```

<a id="sym-1290584"></a>

## UDeviceProfileManager::AreProfilesTheSame

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 312 · prototype

```
bool UDeviceProfileManager::AreProfilesTheSame(UDeviceProfile * Profile1,UDeviceProfile * Profile2) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325323)

Комментарий исходника

```
Sees if two profiles are considered identical for saving
```

<a id="sym-1290585"></a>

## UDeviceProfileManager::AreTextureGroupsTheSame

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 315 · prototype

```
bool UDeviceProfileManager::AreTextureGroupsTheSame(UDeviceProfile * Profile1,UDeviceProfile * Profile2) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325324)

Комментарий исходника

```
Sees if the texture settings are the same between two profiles
```

<a id="sym-1290586"></a>

## UDeviceProfileManager::SetDeviceProfileCVars

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 321 · prototype

```
void UDeviceProfileManager::SetDeviceProfileCVars(const FString & DeviceProfileName)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325296)

Комментарий исходника

```
Perform the processing of ini sections, going up to parents, etc. Depending on runtime vs editor processing of another platform,
the Mode will control how the settings are handled
```

<a id="sym-1290587"></a>

## UDeviceProfileManager::FindMatchingFragments

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 325 · prototype

```
TArray<FSelectedFragmentProperties> UDeviceProfileManager::FindMatchingFragments(const FString & ParentDP,class FConfigCacheIni * PreviewConfigSystem)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325360)

Комментарий исходника

```
Read and process all of the fragment matching rules. Returns an array containing the names of fragments selected.
```

<a id="sym-1290588"></a>

## UDeviceProfileManager::FindAllReferencedFragmentsFromMatchedRules

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 328 · prototype

```
TArray<FString> UDeviceProfileManager::FindAllReferencedFragmentsFromMatchedRules(const FString & ParentDP,FConfigCacheIni * ConfigSystem)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325359)

Комментарий исходника

```
Read and discover all of the possible fragments referenced by the matching rules. Returns an array containing the names of fragments selected.
```

<a id="sym-1290589"></a>

## UDeviceProfileManager::FragmentPropertyArrayToFragmentString

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 331 · prototype

```
const FString UDeviceProfileManager::FragmentPropertyArrayToFragmentString(const TArray<FSelectedFragmentProperties> & FragmentProperties,bool bEnabledOnly,bool bIncludeTags,bool bAlphaSort)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325350)

Комментарий исходника

```
Convert a FSelectedFragmentProperties array to a string
```

<a id="sym-1290590"></a>

## UDeviceProfileManager::GetDeviceProfileSelectorModule

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 334 · prototype

```
class:IDeviceProfileSelectorModule * UDeviceProfileManager::GetDeviceProfileSelectorModule()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325326)

Комментарий исходника

```
Get the current platform's the selector module. Can return null
```

<a id="sym-1290591"></a>

## UDeviceProfileManager::GetPreviewDeviceProfileSelectorModule

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 338 · prototype

```
class:IDeviceProfileSelectorModule * UDeviceProfileManager::GetPreviewDeviceProfileSelectorModule(class FConfigCacheIni * PreviewConfigSystem)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325325)

Комментарий исходника

```
Get another platform's selector module. Can return null
```

<a id="sym-1290592"></a>

## UDeviceProfileManager::Get

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 343 · prototype

```
UDeviceProfileManager & UDeviceProfileManager::Get(bool bFromPostCDOContruct=false)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325285)

<a id="sym-1290593"></a>

## UDeviceProfileManager::PostCDOContruct

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileManager.h, строка 345 · function

```
void UDeviceProfileManager::PostCDOContruct()
```

Передаёт управление Get с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает Get(true)
```

<a id="sym-1290594"></a>

## FSelectedFragmentProperties::operator !=

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 23 · function

```
bool FSelectedFragmentProperties::operator !=(const FSelectedFragmentProperties & rhs) const
```

AST · строки 23–26

```
25 Возвращает !(*this == rhs)
```

<a id="sym-1290595"></a>

## FDPMatchingIfCondition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 44 · prototype

```
FDPMatchingIfCondition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290596"></a>

## FDPMatchingIfCondition::operator ==

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 55 · function

```
bool FDPMatchingIfCondition::operator ==(const FDPMatchingIfCondition & Other) const
```

AST · строки 55–60

```
57 Возвращает Operator == Other.Operator && Arg1.Equals(Other.Arg1, ESearchCase::CaseSensitive) && Arg2.Equals(Other.Arg2, ESearchCase::CaseSensitive)
```

<a id="sym-1290597"></a>

## FDPMatchingRulestructBase::~FDPMatchingRulestructBase

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 67 · prototype

```
GENERATED_USTRUCT_BODY () FDPMatchingRulestructBase::~FDPMatchingRulestructBase()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1290598"></a>

## FDPMatchingRulestructBase::GetOnTrue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 81 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructBase::GetOnTrue() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 81–81

```
81 Возвращает nullptr
```

<a id="sym-1290599"></a>

## FDPMatchingRulestructBase::GetOnFalse

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 82 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructBase::GetOnFalse() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 82–82

```
82 Возвращает nullptr
```

<a id="sym-1290600"></a>

## FDPMatchingRulestructBase::operator ==

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 84 · function

```
bool FDPMatchingRulestructBase::operator ==(const FDPMatchingRulestructBase & Other) const
```

AST · строки 84–90

```
86 Возвращает IfConditions == Other.IfConditions && RuleName.Equals(Other.RuleName, ESearchCase::CaseSensitive) && AppendFragments.Equals(Other.AppendFragments, ESearchCase::CaseSensitive) && SetUserVar.Equals(Other.SetUserVar, ESearchCase::CaseSensitive)
```

<a id="sym-1290601"></a>

## FDPMatchingRulestructA::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 96 · prototype

```
FDPMatchingRulestructA::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290602"></a>

## FDPMatchingRulestructA::GetOnTrue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 104 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructA::GetOnTrue() const
```

AST · строки 104–104

```
104 Возвращает OnTrue.Num() ? &OnTrue[0] : nullptr
```

<a id="sym-1290603"></a>

## FDPMatchingRulestructA::GetOnFalse

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 105 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructA::GetOnFalse() const
```

AST · строки 105–105

```
105 Возвращает OnFalse.Num() ? &OnFalse[0] : nullptr
```

<a id="sym-1290604"></a>

## FDPMatchingRulestructB::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 111 · prototype

```
FDPMatchingRulestructB::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290605"></a>

## FDPMatchingRulestructB::GetOnTrue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 118 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructB::GetOnTrue() const
```

AST · строки 118–118

```
118 Возвращает OnTrue.Num() ? &OnTrue[0] : nullptr
```

<a id="sym-1290606"></a>

## FDPMatchingRulestructB::GetOnFalse

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 119 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructB::GetOnFalse() const
```

AST · строки 119–119

```
119 Возвращает OnFalse.Num() ? &OnFalse[0] : nullptr
```

<a id="sym-1290607"></a>

## FDPMatchingRulestructC::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 125 · prototype

```
FDPMatchingRulestructC::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290608"></a>

## FDPMatchingRulestructC::GetOnTrue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 132 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructC::GetOnTrue() const
```

AST · строки 132–132

```
132 Возвращает OnTrue.Num() ? &OnTrue[0] : nullptr
```

<a id="sym-1290609"></a>

## FDPMatchingRulestructC::GetOnFalse

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 133 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructC::GetOnFalse() const
```

AST · строки 133–133

```
133 Возвращает OnFalse.Num() ? &OnFalse[0] : nullptr
```

<a id="sym-1290610"></a>

## FDPMatchingRulestructD::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 140 · prototype

```
FDPMatchingRulestructD::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290611"></a>

## FDPMatchingRulestructD::GetOnTrue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 148 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructD::GetOnTrue() const
```

AST · строки 148–148

```
148 Возвращает OnTrue.Num() ? &OnTrue[0] : nullptr
```

<a id="sym-1290612"></a>

## FDPMatchingRulestructD::GetOnFalse

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 149 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructD::GetOnFalse() const
```

AST · строки 149–149

```
149 Возвращает OnFalse.Num() ? &OnFalse[0] : nullptr
```

<a id="sym-1290613"></a>

## FDPMatchingRulestructE::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 155 · prototype

```
FDPMatchingRulestructE::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290614"></a>

## FDPMatchingRulestructE::GetOnTrue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 163 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructE::GetOnTrue() const
```

AST · строки 163–163

```
163 Возвращает OnTrue.Num() ? &OnTrue[0] : nullptr
```

<a id="sym-1290615"></a>

## FDPMatchingRulestructE::GetOnFalse

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 164 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestructE::GetOnFalse() const
```

AST · строки 164–164

```
164 Возвращает OnFalse.Num() ? &OnFalse[0] : nullptr
```

<a id="sym-1290616"></a>

## FDPMatchingRulestruct::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 170 · prototype

```
FDPMatchingRulestruct::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290617"></a>

## FDPMatchingRulestruct::GetOnTrue

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 178 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestruct::GetOnTrue() const
```

AST · строки 178–178

```
178 Возвращает OnTrue.Num() ? &OnTrue[0] : nullptr
```

<a id="sym-1290618"></a>

## FDPMatchingRulestruct::GetOnFalse

Source/Runtime/Engine/Classes/DeviceProfiles/DeviceProfileMatching.h, строка 179 · function

```
const FDPMatchingRulestructBase * FDPMatchingRulestruct::GetOnFalse() const
```

AST · строки 179–179

```
179 Возвращает OnFalse.Num() ? &OnFalse[0] : nullptr
```

<a id="sym-1290619"></a>

## UDistribution::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Distributions/Distribution.h, строка 73 · prototype

```
bool UDistribution::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325511)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1290620"></a>

## FRawDistributionFloat::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 29 · prototype

```
FRawDistributionFloat::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290621"></a>

## FRawDistributionFloat::FRawDistributionFloat

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 43 · function

```
FRawDistributionFloat::FRawDistributionFloat()
```

AST · строки 43–48

```
44 Инициализирует — : MinValue(0) , MaxValue(0) , Distribution(NULL)
47 Пустое тело функции.
```

<a id="sym-1290622"></a>

## FRawDistributionFloat::IsCreated

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 51 · prototype

```
bool FRawDistributionFloat::IsCreated()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325535)

Комментарий исходника

```
Whether the distribution data has been cooked or the object itself is available
```

<a id="sym-1290623"></a>

## FRawDistributionFloat::Initialize

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 57 · prototype

```
void FRawDistributionFloat::Initialize()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325534)

Комментарий исходника

```
`
Initialize a raw distribution from the original Unreal distribution
```

<a id="sym-1290624"></a>

## FRawDistributionFloat::GetFastRawDistribution

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 63 · prototype

```
const FRawDistribution * FRawDistributionFloat::GetFastRawDistribution()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325538)

Комментарий исходника

```
Gets a pointer to the raw distribution if you can just call FRawDistribution::GetValue1 on it, otherwise NULL
```

<a id="sym-1290625"></a>

## FRawDistributionFloat::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 68 · prototype

```
float FRawDistributionFloat::GetValue(float F=0.0f,UObject * Data=NULL,struct FRandomStream * InRandomStream=NULL)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325537)

Комментарий исходника

```
Get the value at the specified F
```

<a id="sym-1290626"></a>

## FRawDistributionFloat::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 73 · prototype

```
void FRawDistributionFloat::GetOutRange(float & MinOut,float & MaxOut)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325539)

Комментарий исходника

```
Get the min and max values
```

<a id="sym-1290627"></a>

## FRawDistributionFloat::IsUniform

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 78 · function

```
bool FRawDistributionFloat::IsUniform()
```

Результат определяет оператор != для левого операнда LookupTable.SubEntryStride и правого операнда 0.

AST · строки 78–78

```
78 Возвращает LookupTable.SubEntryStride != 0
```

<a id="sym-1290628"></a>

## FRawDistributionFloat::InitLookupTable

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 80 · prototype

```
void FRawDistributionFloat::InitLookupTable()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325540)

<a id="sym-1290629"></a>

## FRawDistributionFloat::HasLookupTable

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 82 · function

```
bool FRawDistributionFloat::HasLookupTable(bool bInitializeIfNeeded=true)
```

AST · строки 82–91

```
84 Ветка препроцессора — #if WITH_EDITOR
85   Если (bInitializeIfNeeded)
87     Вызывает InitLookupTable()
90 Возвращает GDistributionType != 0 && !LookupTable.IsEmpty()
```

<a id="sym-1290630"></a>

## FRawDistributionFloat::OkForParallel

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 93 · function

```
bool FRawDistributionFloat::OkForParallel()
```

AST · строки 93–98

```
95 Вызывает HasLookupTable()
96 Возвращает true
```

<a id="sym-1290631"></a>

## UDistributionFloat::GetFloatValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 119 · prototype

```
float UDistributionFloat::GetFloatValue(float F=0)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325548)

Комментарий исходника

```
Script-accessible way to query a float distribution
```

<a id="sym-1290632"></a>

## UDistributionFloat::UDistributionFloat

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 122 · function

```
UDistributionFloat::UDistributionFloat(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 122–127

```
123 Инициализирует — : Super(ObjectInitializer) , bCanBeBaked(true) , bIsDirty(true)
126 Пустое тело функции.
```

<a id="sym-1290633"></a>

## UDistributionFloat::GetOperation

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 133 · function

```
ERawDistributionOperation UDistributionFloat::GetOperation() const
```

AST · строки 133–133

```
133 Возвращает RDO_None
```

<a id="sym-1290634"></a>

## UDistributionFloat::GetLockFlag

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 138 · function

```
uint8 UDistributionFloat::GetLockFlag() const
```

AST · строки 138–138

```
138 Возвращает 0
```

<a id="sym-1290635"></a>

## UDistributionFloat::InitializeRawEntry

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 147 · prototype

```
uint32 UDistributionFloat::InitializeRawEntry(float Time,float * Values) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325551)

Комментарий исходника

```
Fill out an array of floats and return the number of elements in the entry

@param Time The time to evaluate the distribution
@param Values An array of values to be filled out, guaranteed to be big enough for 4 values
@return The number of elements (values) set in the array
```

<a id="sym-1290636"></a>

## UDistributionFloat::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 150 · prototype

```
float UDistributionFloat::GetValue(float F=0.f,UObject * Data=NULL,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325547)

Комментарий исходника

```
@todo document
```

<a id="sym-1290637"></a>

## UDistributionFloat::GetInRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 153 · prototype

```
void UDistributionFloat::GetInRange(float & MinIn,float & MaxIn) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325549)

Комментарий исходника

```
~ Begin FCurveEdInterface Interface
```

<a id="sym-1290638"></a>

## UDistributionFloat::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 154 · prototype

```
void UDistributionFloat::GetOutRange(float & MinOut,float & MaxOut) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325550)

<a id="sym-1290639"></a>

## UDistributionFloat::CanBeBaked

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 158 · function

```
bool UDistributionFloat::CanBeBaked() const
```

AST · строки 158–161

```
160 Возвращает bCanBeBaked
```

<a id="sym-1290640"></a>

## UDistributionFloat::HasBakedSuccesfully

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 163 · function

```
bool UDistributionFloat::HasBakedSuccesfully() const
```

AST · строки 163–166

```
165 Возвращает bBakedDataSuccesfully
```

<a id="sym-1290641"></a>

## UDistributionFloat::GetValueCount

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 171 · function

```
int32 UDistributionFloat::GetValueCount() const
```

AST · строки 171–174

```
173 Возвращает 1
```

<a id="sym-1290642"></a>

## UDistributionFloat::PostEditChangeProperty

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 178 · prototype

```
void UDistributionFloat::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325546)

<a id="sym-1290643"></a>

## UDistributionFloat::NeedsLoadForClient

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 180 · prototype

```
bool UDistributionFloat::NeedsLoadForClient() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325543)

<a id="sym-1290644"></a>

## UDistributionFloat::NeedsLoadForServer

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 181 · prototype

```
bool UDistributionFloat::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325544)

<a id="sym-1290645"></a>

## UDistributionFloat::NeedsLoadForEditorGame

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 182 · prototype

```
bool UDistributionFloat::NeedsLoadForEditorGame() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325545)

<a id="sym-1290646"></a>

## UDistributionFloat::Serialize

Source/Runtime/Engine/Classes/Distributions/DistributionFloat.h, строка 183 · prototype

```
void UDistributionFloat::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325542)

<a id="sym-1290647"></a>

## UDistributionFloatConstant::PostInitProperties

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 21 · prototype

```
void UDistributionFloatConstant::PostInitProperties()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325598)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1290648"></a>

## UDistributionFloatConstant::PostLoad

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 22 · prototype

```
void UDistributionFloatConstant::PostLoad()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325599)

<a id="sym-1290649"></a>

## UDistributionFloatConstant::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 26 · prototype

```
float UDistributionFloatConstant::GetValue(float F=0.f,UObject * Data=NULL,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325600)

Комментарий исходника

```
~ Begin UDistributionFloat Interface
```

<a id="sym-1290650"></a>

## UDistributionFloatConstant::GetNumKeys

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 31 · prototype

```
int32 UDistributionFloatConstant::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325601)

Комментарий исходника

```
~ Begin FCurveEdInterface Interface
```

<a id="sym-1290651"></a>

## UDistributionFloatConstant::GetNumSubCurves

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 32 · prototype

```
int32 UDistributionFloatConstant::GetNumSubCurves() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325602)

<a id="sym-1290652"></a>

## UDistributionFloatConstant::GetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 33 · prototype

```
float UDistributionFloatConstant::GetKeyIn(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325603)

<a id="sym-1290653"></a>

## UDistributionFloatConstant::GetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 34 · prototype

```
float UDistributionFloatConstant::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325604)

<a id="sym-1290654"></a>

## UDistributionFloatConstant::GetKeyColor

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 35 · prototype

```
FColor UDistributionFloatConstant::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325605)

<a id="sym-1290655"></a>

## UDistributionFloatConstant::GetInRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 36 · prototype

```
void UDistributionFloatConstant::GetInRange(float & MinIn,float & MaxIn) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325606)

<a id="sym-1290656"></a>

## UDistributionFloatConstant::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 37 · prototype

```
void UDistributionFloatConstant::GetOutRange(float & MinOut,float & MaxOut) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325607)

<a id="sym-1290657"></a>

## UDistributionFloatConstant::GetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 38 · prototype

```
EInterpCurveMode UDistributionFloatConstant::GetKeyInterpMode(int32 KeyIndex) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325608)

<a id="sym-1290658"></a>

## UDistributionFloatConstant::GetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 39 · prototype

```
void UDistributionFloatConstant::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325609)

<a id="sym-1290659"></a>

## UDistributionFloatConstant::EvalSub

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 40 · prototype

```
float UDistributionFloatConstant::EvalSub(int32 SubIndex,float InVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325610)

<a id="sym-1290660"></a>

## UDistributionFloatConstant::CreateNewKey

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 41 · prototype

```
int32 UDistributionFloatConstant::CreateNewKey(float KeyIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325611)

<a id="sym-1290661"></a>

## UDistributionFloatConstant::DeleteKey

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 42 · prototype

```
void UDistributionFloatConstant::DeleteKey(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325612)

<a id="sym-1290662"></a>

## UDistributionFloatConstant::SetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 43 · prototype

```
int32 UDistributionFloatConstant::SetKeyIn(int32 KeyIndex,float NewInVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325613)

<a id="sym-1290663"></a>

## UDistributionFloatConstant::SetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 44 · prototype

```
void UDistributionFloatConstant::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325614)

<a id="sym-1290664"></a>

## UDistributionFloatConstant::SetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 45 · prototype

```
void UDistributionFloatConstant::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325615)

<a id="sym-1290665"></a>

## UDistributionFloatConstant::SetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstant.h, строка 46 · prototype

```
void UDistributionFloatConstant::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325616)

<a id="sym-1290666"></a>

## UDistributionFloatConstantCurve::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 22 · prototype

```
float UDistributionFloatConstantCurve::GetValue(float F=0.f,UObject * Data=NULL,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325618)

Комментарий исходника

```
~ Begin UDistributionFloat Interface
```

<a id="sym-1290667"></a>

## UDistributionFloatConstantCurve::GetNumKeys

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 26 · prototype

```
int32 UDistributionFloatConstantCurve::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325619)

Комментарий исходника

```
~ Begin FCurveEdInterface Interface
```

<a id="sym-1290668"></a>

## UDistributionFloatConstantCurve::GetNumSubCurves

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 27 · prototype

```
int32 UDistributionFloatConstantCurve::GetNumSubCurves() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325620)

<a id="sym-1290669"></a>

## UDistributionFloatConstantCurve::GetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 28 · prototype

```
float UDistributionFloatConstantCurve::GetKeyIn(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325621)

<a id="sym-1290670"></a>

## UDistributionFloatConstantCurve::GetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 29 · prototype

```
float UDistributionFloatConstantCurve::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325622)

<a id="sym-1290671"></a>

## UDistributionFloatConstantCurve::GetKeyColor

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 30 · prototype

```
FColor UDistributionFloatConstantCurve::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325623)

<a id="sym-1290672"></a>

## UDistributionFloatConstantCurve::GetInRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 31 · prototype

```
void UDistributionFloatConstantCurve::GetInRange(float & MinIn,float & MaxIn) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325624)

<a id="sym-1290673"></a>

## UDistributionFloatConstantCurve::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 32 · prototype

```
void UDistributionFloatConstantCurve::GetOutRange(float & MinOut,float & MaxOut) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325625)

<a id="sym-1290674"></a>

## UDistributionFloatConstantCurve::GetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 33 · prototype

```
EInterpCurveMode UDistributionFloatConstantCurve::GetKeyInterpMode(int32 KeyIndex) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325626)

<a id="sym-1290675"></a>

## UDistributionFloatConstantCurve::GetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 34 · prototype

```
void UDistributionFloatConstantCurve::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325627)

<a id="sym-1290676"></a>

## UDistributionFloatConstantCurve::EvalSub

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 35 · prototype

```
float UDistributionFloatConstantCurve::EvalSub(int32 SubIndex,float InVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325628)

<a id="sym-1290677"></a>

## UDistributionFloatConstantCurve::CreateNewKey

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 36 · prototype

```
int32 UDistributionFloatConstantCurve::CreateNewKey(float KeyIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325629)

<a id="sym-1290678"></a>

## UDistributionFloatConstantCurve::DeleteKey

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 37 · prototype

```
void UDistributionFloatConstantCurve::DeleteKey(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325630)

<a id="sym-1290679"></a>

## UDistributionFloatConstantCurve::SetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 38 · prototype

```
int32 UDistributionFloatConstantCurve::SetKeyIn(int32 KeyIndex,float NewInVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325631)

<a id="sym-1290680"></a>

## UDistributionFloatConstantCurve::SetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 39 · prototype

```
void UDistributionFloatConstantCurve::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325632)

<a id="sym-1290681"></a>

## UDistributionFloatConstantCurve::SetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 40 · prototype

```
void UDistributionFloatConstantCurve::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325633)

<a id="sym-1290682"></a>

## UDistributionFloatConstantCurve::SetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionFloatConstantCurve.h, строка 41 · prototype

```
void UDistributionFloatConstantCurve::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325634)

<a id="sym-1290683"></a>

## UDistributionFloatParameterBase::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloatParameterBase.h, строка 42 · prototype

```
float UDistributionFloatParameterBase::GetValue(float F=0.f,UObject * Data=NULL,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325776)

Комментарий исходника

```
~ Begin UDistributionFloat Interface
```

<a id="sym-1290684"></a>

## UDistributionFloatParameterBase::GetParamValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloatParameterBase.h, строка 47 · function

```
bool UDistributionFloatParameterBase::GetParamValue(UObject * Data,FName ParamName,float & OutFloat) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1290685"></a>

## UDistributionFloatParameterBase::CanBeBaked

Source/Runtime/Engine/Classes/Distributions/DistributionFloatParameterBase.h, строка 51 · function

```
bool UDistributionFloatParameterBase::CanBeBaked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1290686"></a>

## UDistributionFloatParticleParameter::GetParamValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloatParticleParameter.h, строка 18 · prototype

```
bool UDistributionFloatParticleParameter::GetParamValue(UObject * Data,FName ParamName,float & OutFloat) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342560)

Комментарий исходника

```
~ Begin UDistributionFloatParameterBase Interface
```

<a id="sym-1290687"></a>

## UDistributionFloatUniform::PostInitProperties

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 25 · prototype

```
void UDistributionFloatUniform::PostInitProperties()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325636)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1290688"></a>

## UDistributionFloatUniform::PostLoad

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 26 · prototype

```
void UDistributionFloatUniform::PostLoad()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325637)

<a id="sym-1290689"></a>

## UDistributionFloatUniform::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 30 · prototype

```
float UDistributionFloatUniform::GetValue(float F=0.f,UObject * Data=NULL,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325638)

Комментарий исходника

```
~ Begin UDistributionFloat Interface
```

<a id="sym-1290690"></a>

## UDistributionFloatUniform::GetOperation

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 33 · prototype

```
ERawDistributionOperation UDistributionFloatUniform::GetOperation() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325639)

Комментарий исходника

```
@todo.CONSOLE: Currently, consoles need this? At least until we have some sort of cooking/packaging step!
```

<a id="sym-1290691"></a>

## UDistributionFloatUniform::InitializeRawEntry

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 34 · prototype

```
uint32 UDistributionFloatUniform::InitializeRawEntry(float Time,float * Values) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325640)

<a id="sym-1290692"></a>

## UDistributionFloatUniform::GetNumKeys

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 38 · prototype

```
int32 UDistributionFloatUniform::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325641)

Комментарий исходника

```
~ Begin FCurveEdInterface Interface
```

<a id="sym-1290693"></a>

## UDistributionFloatUniform::GetNumSubCurves

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 39 · prototype

```
int32 UDistributionFloatUniform::GetNumSubCurves() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325642)

<a id="sym-1290694"></a>

## UDistributionFloatUniform::GetSubCurveButtonColor

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 40 · prototype

```
FColor UDistributionFloatUniform::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325643)

<a id="sym-1290695"></a>

## UDistributionFloatUniform::GetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 41 · prototype

```
float UDistributionFloatUniform::GetKeyIn(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325644)

<a id="sym-1290696"></a>

## UDistributionFloatUniform::GetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 42 · prototype

```
float UDistributionFloatUniform::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325645)

<a id="sym-1290697"></a>

## UDistributionFloatUniform::GetKeyColor

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 43 · prototype

```
FColor UDistributionFloatUniform::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325646)

<a id="sym-1290698"></a>

## UDistributionFloatUniform::GetInRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 44 · prototype

```
void UDistributionFloatUniform::GetInRange(float & MinIn,float & MaxIn) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325647)

<a id="sym-1290699"></a>

## UDistributionFloatUniform::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 45 · prototype

```
void UDistributionFloatUniform::GetOutRange(float & MinOut,float & MaxOut) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325648)

<a id="sym-1290700"></a>

## UDistributionFloatUniform::GetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 46 · prototype

```
EInterpCurveMode UDistributionFloatUniform::GetKeyInterpMode(int32 KeyIndex) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325649)

<a id="sym-1290701"></a>

## UDistributionFloatUniform::GetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 47 · prototype

```
void UDistributionFloatUniform::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325650)

<a id="sym-1290702"></a>

## UDistributionFloatUniform::EvalSub

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 48 · prototype

```
float UDistributionFloatUniform::EvalSub(int32 SubIndex,float InVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325651)

<a id="sym-1290703"></a>

## UDistributionFloatUniform::CreateNewKey

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 49 · prototype

```
int32 UDistributionFloatUniform::CreateNewKey(float KeyIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325652)

<a id="sym-1290704"></a>

## UDistributionFloatUniform::DeleteKey

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 50 · prototype

```
void UDistributionFloatUniform::DeleteKey(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325653)

<a id="sym-1290705"></a>

## UDistributionFloatUniform::SetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 51 · prototype

```
int32 UDistributionFloatUniform::SetKeyIn(int32 KeyIndex,float NewInVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325654)

<a id="sym-1290706"></a>

## UDistributionFloatUniform::SetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 52 · prototype

```
void UDistributionFloatUniform::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325655)

<a id="sym-1290707"></a>

## UDistributionFloatUniform::SetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 53 · prototype

```
void UDistributionFloatUniform::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325656)

<a id="sym-1290708"></a>

## UDistributionFloatUniform::SetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniform.h, строка 54 · prototype

```
void UDistributionFloatUniform::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325657)

<a id="sym-1290709"></a>

## UDistributionFloatUniformCurve::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 22 · prototype

```
float UDistributionFloatUniformCurve::GetValue(float F=0.f,UObject * Data=NULL,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325659)

Комментарий исходника

```
~ Begin UDistributionFloat Interface
```

<a id="sym-1290710"></a>

## UDistributionFloatUniformCurve::GetOperation

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 24 · prototype

```
ERawDistributionOperation UDistributionFloatUniformCurve::GetOperation() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325660)

Комментарий исходника

```
@todo.CONSOLE: Currently, consoles need this? At least until we have some sort of cooking/packaging step!
```

<a id="sym-1290711"></a>

## UDistributionFloatUniformCurve::InitializeRawEntry

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 25 · prototype

```
uint32 UDistributionFloatUniformCurve::InitializeRawEntry(float Time,float * Values) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325661)

<a id="sym-1290712"></a>

## UDistributionFloatUniformCurve::GetMinMaxValue

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 31 · prototype

```
FVector2D UDistributionFloatUniformCurve::GetMinMaxValue(float F=0.f,UObject * Data=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325662)

Комментарий исходника

```
This function will retrieve the max and min values at the given time.
```

<a id="sym-1290713"></a>

## UDistributionFloatUniformCurve::GetNumKeys

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 34 · prototype

```
int32 UDistributionFloatUniformCurve::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325663)

Комментарий исходника

```
~ Begin FCurveEdInterface Interface
```

<a id="sym-1290714"></a>

## UDistributionFloatUniformCurve::GetNumSubCurves

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 35 · prototype

```
int32 UDistributionFloatUniformCurve::GetNumSubCurves() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325664)

<a id="sym-1290715"></a>

## UDistributionFloatUniformCurve::GetSubCurveButtonColor

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 36 · prototype

```
FColor UDistributionFloatUniformCurve::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325665)

<a id="sym-1290716"></a>

## UDistributionFloatUniformCurve::GetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 37 · prototype

```
float UDistributionFloatUniformCurve::GetKeyIn(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325666)

<a id="sym-1290717"></a>

## UDistributionFloatUniformCurve::GetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 38 · prototype

```
float UDistributionFloatUniformCurve::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325667)

<a id="sym-1290718"></a>

## UDistributionFloatUniformCurve::GetKeyColor

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 39 · prototype

```
FColor UDistributionFloatUniformCurve::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325668)

<a id="sym-1290719"></a>

## UDistributionFloatUniformCurve::GetInRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 40 · prototype

```
void UDistributionFloatUniformCurve::GetInRange(float & MinIn,float & MaxIn) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325669)

<a id="sym-1290720"></a>

## UDistributionFloatUniformCurve::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 41 · prototype

```
void UDistributionFloatUniformCurve::GetOutRange(float & MinOut,float & MaxOut) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325670)

<a id="sym-1290721"></a>

## UDistributionFloatUniformCurve::GetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 42 · prototype

```
EInterpCurveMode UDistributionFloatUniformCurve::GetKeyInterpMode(int32 KeyIndex) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325671)

<a id="sym-1290722"></a>

## UDistributionFloatUniformCurve::GetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 43 · prototype

```
void UDistributionFloatUniformCurve::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325672)

<a id="sym-1290723"></a>

## UDistributionFloatUniformCurve::EvalSub

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 44 · prototype

```
float UDistributionFloatUniformCurve::EvalSub(int32 SubIndex,float InVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325673)

<a id="sym-1290724"></a>

## UDistributionFloatUniformCurve::CreateNewKey

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 45 · prototype

```
int32 UDistributionFloatUniformCurve::CreateNewKey(float KeyIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325674)

<a id="sym-1290725"></a>

## UDistributionFloatUniformCurve::DeleteKey

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 46 · prototype

```
void UDistributionFloatUniformCurve::DeleteKey(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325675)

<a id="sym-1290726"></a>

## UDistributionFloatUniformCurve::SetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 47 · prototype

```
int32 UDistributionFloatUniformCurve::SetKeyIn(int32 KeyIndex,float NewInVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325676)

<a id="sym-1290727"></a>

## UDistributionFloatUniformCurve::SetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 48 · prototype

```
void UDistributionFloatUniformCurve::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325677)

<a id="sym-1290728"></a>

## UDistributionFloatUniformCurve::SetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 49 · prototype

```
void UDistributionFloatUniformCurve::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325678)

<a id="sym-1290729"></a>

## UDistributionFloatUniformCurve::SetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionFloatUniformCurve.h, строка 50 · prototype

```
void UDistributionFloatUniformCurve::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325679)

<a id="sym-1290730"></a>

## FRawDistributionVector::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 60 · prototype

```
FRawDistributionVector::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290731"></a>

## FRawDistributionVector::IsCreated

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 80 · prototype

```
bool FRawDistributionVector::IsCreated()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325536)

Комментарий исходника

```
Whether the distribution data has been cooked or the object itself is available
```

<a id="sym-1290732"></a>

## FRawDistributionVector::FRawDistributionVector

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 82 · function

```
FRawDistributionVector::FRawDistributionVector()
```

AST · строки 82–89

```
83 Инициализирует — : MinValue(0) , MaxValue(0) , MinValueVec(FVector::ZeroVector) , MaxValueVec(FVector::ZeroVector) , Distribution(NULL)
88 Пустое тело функции.
```

<a id="sym-1290733"></a>

## FRawDistributionVector::Initialize

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 96 · prototype

```
void FRawDistributionVector::Initialize()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325552)

Комментарий исходника

```
Initialize a raw distribution from the original Unreal distribution
```

<a id="sym-1290734"></a>

## FRawDistributionVector::GetFastRawDistribution

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 102 · prototype

```
const FRawDistribution * FRawDistributionVector::GetFastRawDistribution()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325554)

Комментарий исходника

```
Gets a pointer to the raw distribution if you can just call FRawDistribution::GetValue3 on it, otherwise NULL
```

<a id="sym-1290735"></a>

## FRawDistributionVector::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 107 · prototype

```
FVector FRawDistributionVector::GetValue(float F=0.0f,UObject * Data=NULL,int32 LastExtreme=0,struct FRandomStream * InRandomStream=NULL)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325553)

Комментарий исходника

```
Get the value at the specified F
```

<a id="sym-1290736"></a>

## FRawDistributionVector::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 112 · prototype

```
void FRawDistributionVector::GetOutRange(float & MinOut,float & MaxOut)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325555)

Комментарий исходника

```
Get the min and max values
```

<a id="sym-1290737"></a>

## FRawDistributionVector::GetRange

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 117 · prototype

```
void FRawDistributionVector::GetRange(FVector & MinOut,FVector & MaxOut)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325556)

Комментарий исходника

```
Get the min and max values
```

<a id="sym-1290738"></a>

## FRawDistributionVector::IsUniform

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 122 · function

```
bool FRawDistributionVector::IsUniform()
```

Результат определяет оператор != для левого операнда LookupTable.SubEntryStride и правого операнда 0.

AST · строки 122–122

```
122 Возвращает LookupTable.SubEntryStride != 0
```

<a id="sym-1290739"></a>

## FRawDistributionVector::InitLookupTable

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 124 · prototype

```
void FRawDistributionVector::InitLookupTable()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325557)

<a id="sym-1290740"></a>

## FRawDistributionVector::HasLookupTable

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 126 · function

```
bool FRawDistributionVector::HasLookupTable(bool bInitializeIfNeeded=true)
```

AST · строки 126–135

```
128 Ветка препроцессора — #if WITH_EDITOR
129   Если (bInitializeIfNeeded)
131     Вызывает InitLookupTable()
134 Возвращает GDistributionType != 0 && !LookupTable.IsEmpty()
```

<a id="sym-1290741"></a>

## FRawDistributionVector::OkForParallel

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 137 · function

```
bool FRawDistributionVector::OkForParallel()
```

AST · строки 137–142

```
139 Вызывает HasLookupTable()
140 Возвращает true
```

<a id="sym-1290742"></a>

## UDistributionVector::GetVectorValue

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 164 · prototype

```
FVector UDistributionVector::GetVectorValue(float F=0)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325564)

Комментарий исходника

```
Script-accessible way to query a FVector distribution
```

<a id="sym-1290743"></a>

## UDistributionVector::UDistributionVector

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 167 · function

```
UDistributionVector::UDistributionVector(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 167–172

```
168 Инициализирует — : Super(ObjectInitializer) , bCanBeBaked(true) , bIsDirty(true)
171 Пустое тело функции.
```

<a id="sym-1290744"></a>

## UDistributionVector::GetOperation

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 178 · function

```
ERawDistributionOperation UDistributionVector::GetOperation() const
```

AST · строки 178–178

```
178 Возвращает RDO_None
```

<a id="sym-1290745"></a>

## UDistributionVector::GetLockFlag

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 183 · function

```
uint8 UDistributionVector::GetLockFlag() const
```

AST · строки 183–183

```
183 Возвращает 0
```

<a id="sym-1290746"></a>

## UDistributionVector::InitializeRawEntry

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 192 · prototype

```
uint32 UDistributionVector::InitializeRawEntry(float Time,float * Values) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325568)

Комментарий исходника

```
Fill out an array of vectors and return the number of elements in the entry

@param Time The time to evaluate the distribution
@param Values An array of values to be filled out, guaranteed to be big enough for 2 vectors
@return The number of elements (values) set in the array
```

<a id="sym-1290747"></a>

## UDistributionVector::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 194 · prototype

```
FVector UDistributionVector::GetValue(float F=0.f,UObject * Data=NULL,int32 LastExtreme=0,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325563)

<a id="sym-1290748"></a>

## UDistributionVector::GetInRange

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 197 · prototype

```
void UDistributionVector::GetInRange(float & MinIn,float & MaxIn) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325565)

Комментарий исходника

```
~ Begin FCurveEdInterface Interface
```

<a id="sym-1290749"></a>

## UDistributionVector::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 198 · prototype

```
void UDistributionVector::GetOutRange(float & MinOut,float & MaxOut) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325566)

<a id="sym-1290750"></a>

## UDistributionVector::GetRange

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 199 · prototype

```
void UDistributionVector::GetRange(FVector & OutMin,FVector & OutMax) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325567)

<a id="sym-1290751"></a>

## UDistributionVector::CanBeBaked

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 203 · function

```
bool UDistributionVector::CanBeBaked() const
```

AST · строки 203–206

```
205 Возвращает bCanBeBaked
```

<a id="sym-1290752"></a>

## UDistributionVector::HasBakedSuccesfully

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 208 · function

```
bool UDistributionVector::HasBakedSuccesfully() const
```

AST · строки 208–211

```
210 Возвращает bBakedDataSuccesfully
```

<a id="sym-1290753"></a>

## UDistributionVector::GetValueCount

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 216 · function

```
int32 UDistributionVector::GetValueCount() const
```

AST · строки 216–219

```
218 Возвращает 3
```

<a id="sym-1290754"></a>

## UDistributionVector::PostEditChangeProperty

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 223 · prototype

```
void UDistributionVector::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325562)

<a id="sym-1290755"></a>

## UDistributionVector::NeedsLoadForClient

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 225 · prototype

```
bool UDistributionVector::NeedsLoadForClient() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325559)

<a id="sym-1290756"></a>

## UDistributionVector::NeedsLoadForServer

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 226 · prototype

```
bool UDistributionVector::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325560)

<a id="sym-1290757"></a>

## UDistributionVector::NeedsLoadForEditorGame

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 227 · prototype

```
bool UDistributionVector::NeedsLoadForEditorGame() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325561)

<a id="sym-1290758"></a>

## UDistributionVector::Serialize

Source/Runtime/Engine/Classes/Distributions/DistributionVector.h, строка 228 · prototype

```
void UDistributionVector::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325558)

<a id="sym-1290759"></a>

## UDistributionVectorConstant::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 29 · prototype

```
FVector UDistributionVectorConstant::GetValue(float F=0.f,UObject * Data=NULL,int32 LastExtreme=0,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325683)

Комментарий исходника

```
Begin UDistributionVector Interface
```

<a id="sym-1290760"></a>

## UDistributionVectorConstant::GetRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 30 · prototype

```
void UDistributionVectorConstant::GetRange(FVector & OutMin,FVector & OutMax) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325701)

<a id="sym-1290761"></a>

## UDistributionVectorConstant::PostInitProperties

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 34 · prototype

```
void UDistributionVectorConstant::PostInitProperties()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325681)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1290762"></a>

## UDistributionVectorConstant::PostLoad

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 35 · prototype

```
void UDistributionVectorConstant::PostLoad()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325682)

<a id="sym-1290763"></a>

## UDistributionVectorConstant::GetNumKeys

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 39 · prototype

```
int32 UDistributionVectorConstant::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325684)

Комментарий исходника

```
~ Begin FCurveEdInterface Interface
```

<a id="sym-1290764"></a>

## UDistributionVectorConstant::GetNumSubCurves

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 40 · prototype

```
int32 UDistributionVectorConstant::GetNumSubCurves() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325685)

<a id="sym-1290765"></a>

## UDistributionVectorConstant::GetSubCurveButtonColor

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 41 · prototype

```
FColor UDistributionVectorConstant::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325686)

<a id="sym-1290766"></a>

## UDistributionVectorConstant::GetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 42 · prototype

```
float UDistributionVectorConstant::GetKeyIn(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325687)

<a id="sym-1290767"></a>

## UDistributionVectorConstant::GetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 43 · prototype

```
float UDistributionVectorConstant::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325688)

<a id="sym-1290768"></a>

## UDistributionVectorConstant::GetKeyColor

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 44 · prototype

```
FColor UDistributionVectorConstant::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325689)

<a id="sym-1290769"></a>

## UDistributionVectorConstant::GetInRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 45 · prototype

```
void UDistributionVectorConstant::GetInRange(float & MinIn,float & MaxIn) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325690)

<a id="sym-1290770"></a>

## UDistributionVectorConstant::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 46 · prototype

```
void UDistributionVectorConstant::GetOutRange(float & MinOut,float & MaxOut) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325691)

<a id="sym-1290771"></a>

## UDistributionVectorConstant::GetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 47 · prototype

```
EInterpCurveMode UDistributionVectorConstant::GetKeyInterpMode(int32 KeyIndex) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325692)

<a id="sym-1290772"></a>

## UDistributionVectorConstant::GetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 48 · prototype

```
void UDistributionVectorConstant::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325693)

<a id="sym-1290773"></a>

## UDistributionVectorConstant::EvalSub

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 49 · prototype

```
float UDistributionVectorConstant::EvalSub(int32 SubIndex,float InVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325694)

<a id="sym-1290774"></a>

## UDistributionVectorConstant::CreateNewKey

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 50 · prototype

```
int32 UDistributionVectorConstant::CreateNewKey(float KeyIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325695)

<a id="sym-1290775"></a>

## UDistributionVectorConstant::DeleteKey

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 51 · prototype

```
void UDistributionVectorConstant::DeleteKey(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325696)

<a id="sym-1290776"></a>

## UDistributionVectorConstant::SetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 52 · prototype

```
int32 UDistributionVectorConstant::SetKeyIn(int32 KeyIndex,float NewInVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325697)

<a id="sym-1290777"></a>

## UDistributionVectorConstant::SetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 53 · prototype

```
void UDistributionVectorConstant::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325698)

<a id="sym-1290778"></a>

## UDistributionVectorConstant::SetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 54 · prototype

```
void UDistributionVectorConstant::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325699)

<a id="sym-1290779"></a>

## UDistributionVectorConstant::SetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstant.h, строка 55 · prototype

```
void UDistributionVectorConstant::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325700)

<a id="sym-1290780"></a>

## UDistributionVectorConstantCurve::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 29 · prototype

```
FVector UDistributionVectorConstantCurve::GetValue(float F=0.f,UObject * Data=NULL,int32 LastExtreme=0,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325703)

Комментарий исходника

```
Begin UDistributionVector Interface
```

<a id="sym-1290781"></a>

## UDistributionVectorConstantCurve::GetRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 30 · prototype

```
void UDistributionVectorConstantCurve::GetRange(FVector & OutMin,FVector & OutMax) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325721)

<a id="sym-1290782"></a>

## UDistributionVectorConstantCurve::GetNumKeys

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 34 · prototype

```
int32 UDistributionVectorConstantCurve::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325704)

Комментарий исходника

```
~ Begin FCurveEdInterface Interface
```

<a id="sym-1290783"></a>

## UDistributionVectorConstantCurve::GetNumSubCurves

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 35 · prototype

```
int32 UDistributionVectorConstantCurve::GetNumSubCurves() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325705)

<a id="sym-1290784"></a>

## UDistributionVectorConstantCurve::GetSubCurveButtonColor

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 36 · prototype

```
FColor UDistributionVectorConstantCurve::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325706)

<a id="sym-1290785"></a>

## UDistributionVectorConstantCurve::GetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 37 · prototype

```
float UDistributionVectorConstantCurve::GetKeyIn(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325707)

<a id="sym-1290786"></a>

## UDistributionVectorConstantCurve::GetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 38 · prototype

```
float UDistributionVectorConstantCurve::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325708)

<a id="sym-1290787"></a>

## UDistributionVectorConstantCurve::GetInRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 39 · prototype

```
void UDistributionVectorConstantCurve::GetInRange(float & MinIn,float & MaxIn) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325710)

<a id="sym-1290788"></a>

## UDistributionVectorConstantCurve::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 40 · prototype

```
void UDistributionVectorConstantCurve::GetOutRange(float & MinOut,float & MaxOut) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325711)

<a id="sym-1290789"></a>

## UDistributionVectorConstantCurve::GetKeyColor

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 41 · prototype

```
FColor UDistributionVectorConstantCurve::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325709)

<a id="sym-1290790"></a>

## UDistributionVectorConstantCurve::GetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 42 · prototype

```
EInterpCurveMode UDistributionVectorConstantCurve::GetKeyInterpMode(int32 KeyIndex) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325712)

<a id="sym-1290791"></a>

## UDistributionVectorConstantCurve::GetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 43 · prototype

```
void UDistributionVectorConstantCurve::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325713)

<a id="sym-1290792"></a>

## UDistributionVectorConstantCurve::EvalSub

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 44 · prototype

```
float UDistributionVectorConstantCurve::EvalSub(int32 SubIndex,float InVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325714)

<a id="sym-1290793"></a>

## UDistributionVectorConstantCurve::CreateNewKey

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 45 · prototype

```
int32 UDistributionVectorConstantCurve::CreateNewKey(float KeyIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325715)

<a id="sym-1290794"></a>

## UDistributionVectorConstantCurve::DeleteKey

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 46 · prototype

```
void UDistributionVectorConstantCurve::DeleteKey(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325716)

<a id="sym-1290795"></a>

## UDistributionVectorConstantCurve::SetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 47 · prototype

```
int32 UDistributionVectorConstantCurve::SetKeyIn(int32 KeyIndex,float NewInVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325717)

<a id="sym-1290796"></a>

## UDistributionVectorConstantCurve::SetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 48 · prototype

```
void UDistributionVectorConstantCurve::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325718)

<a id="sym-1290797"></a>

## UDistributionVectorConstantCurve::SetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 49 · prototype

```
void UDistributionVectorConstantCurve::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325719)

<a id="sym-1290798"></a>

## UDistributionVectorConstantCurve::SetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionVectorConstantCurve.h, строка 50 · prototype

```
void UDistributionVectorConstantCurve::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325720)

<a id="sym-1290799"></a>

## UDistributionVectorParameterBase::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorParameterBase.h, строка 36 · prototype

```
FVector UDistributionVectorParameterBase::GetValue(float F=0.f,UObject * Data=NULL,int32 Extreme=0,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325778)

Комментарий исходника

```
Begin UDistributionVector Interface
```

<a id="sym-1290800"></a>

## UDistributionVectorParameterBase::CanBeBaked

Source/Runtime/Engine/Classes/Distributions/DistributionVectorParameterBase.h, строка 37 · function

```
bool UDistributionVectorParameterBase::CanBeBaked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1290801"></a>

## UDistributionVectorParameterBase::GetParamValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorParameterBase.h, строка 41 · function

```
bool UDistributionVectorParameterBase::GetParamValue(UObject * Data,FName ParamName,FVector & OutVector) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1290802"></a>

## UDistributionVectorParticleParameter::GetParamValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorParticleParameter.h, строка 18 · prototype

```
bool UDistributionVectorParticleParameter::GetParamValue(UObject * Data,FName ParamName,FVector & OutVector) const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342561)

Комментарий исходника

```
~ Begin UDistributionVectorParameterBase Interface
```

<a id="sym-1290803"></a>

## UDistributionVectorUniform::PostInitProperties

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 39 · prototype

```
void UDistributionVectorUniform::PostInitProperties()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325723)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1290804"></a>

## UDistributionVectorUniform::PostLoad

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 40 · prototype

```
void UDistributionVectorUniform::PostLoad()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325724)

<a id="sym-1290805"></a>

## UDistributionVectorUniform::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 43 · prototype

```
FVector UDistributionVectorUniform::GetValue(float F=0.f,UObject * Data=NULL,int32 LastExtreme=0,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325725)

<a id="sym-1290806"></a>

## UDistributionVectorUniform::GetOperation

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 48 · prototype

```
ERawDistributionOperation UDistributionVectorUniform::GetOperation() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325726)

Комментарий исходника

```
@todo.CONSOLE: Currently, consoles need this? At least until we have some sort of cooking/packaging step!
```

<a id="sym-1290807"></a>

## UDistributionVectorUniform::GetLockFlag

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 49 · prototype

```
uint8 UDistributionVectorUniform::GetLockFlag() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325727)

<a id="sym-1290808"></a>

## UDistributionVectorUniform::InitializeRawEntry

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 50 · prototype

```
uint32 UDistributionVectorUniform::InitializeRawEntry(float Time,float * Values) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325728)

<a id="sym-1290809"></a>

## UDistributionVectorUniform::GetRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 51 · prototype

```
void UDistributionVectorUniform::GetRange(FVector & OutMin,FVector & OutMax) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325748)

<a id="sym-1290810"></a>

## UDistributionVectorUniform::GetMinValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 55 · prototype

```
FVector UDistributionVectorUniform::GetMinValue() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325729)

Комментарий исходника

```
These two functions will retrieve the Min/Max values respecting the Locked and Mirror flags.
```

<a id="sym-1290811"></a>

## UDistributionVectorUniform::GetMaxValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 56 · prototype

```
FVector UDistributionVectorUniform::GetMaxValue() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325730)

<a id="sym-1290812"></a>

## UDistributionVectorUniform::GetNumKeys

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 64 · prototype

```
int32 UDistributionVectorUniform::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325731)

Комментарий исходника

```
~ Begin FCurveEdInterface Interface
```

<a id="sym-1290813"></a>

## UDistributionVectorUniform::GetNumSubCurves

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 65 · prototype

```
int32 UDistributionVectorUniform::GetNumSubCurves() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325732)

<a id="sym-1290814"></a>

## UDistributionVectorUniform::GetSubCurveButtonColor

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 66 · prototype

```
FColor UDistributionVectorUniform::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325733)

<a id="sym-1290815"></a>

## UDistributionVectorUniform::GetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 67 · prototype

```
float UDistributionVectorUniform::GetKeyIn(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325734)

<a id="sym-1290816"></a>

## UDistributionVectorUniform::GetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 68 · prototype

```
float UDistributionVectorUniform::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325735)

<a id="sym-1290817"></a>

## UDistributionVectorUniform::GetKeyColor

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 69 · prototype

```
FColor UDistributionVectorUniform::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325736)

<a id="sym-1290818"></a>

## UDistributionVectorUniform::GetInRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 70 · prototype

```
void UDistributionVectorUniform::GetInRange(float & MinIn,float & MaxIn) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325737)

<a id="sym-1290819"></a>

## UDistributionVectorUniform::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 71 · prototype

```
void UDistributionVectorUniform::GetOutRange(float & MinOut,float & MaxOut) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325738)

<a id="sym-1290820"></a>

## UDistributionVectorUniform::GetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 72 · prototype

```
EInterpCurveMode UDistributionVectorUniform::GetKeyInterpMode(int32 KeyIndex) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325739)

<a id="sym-1290821"></a>

## UDistributionVectorUniform::GetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 73 · prototype

```
void UDistributionVectorUniform::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325740)

<a id="sym-1290822"></a>

## UDistributionVectorUniform::EvalSub

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 74 · prototype

```
float UDistributionVectorUniform::EvalSub(int32 SubIndex,float InVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325741)

<a id="sym-1290823"></a>

## UDistributionVectorUniform::CreateNewKey

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 75 · prototype

```
int32 UDistributionVectorUniform::CreateNewKey(float KeyIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325742)

<a id="sym-1290824"></a>

## UDistributionVectorUniform::DeleteKey

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 76 · prototype

```
void UDistributionVectorUniform::DeleteKey(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325743)

<a id="sym-1290825"></a>

## UDistributionVectorUniform::SetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 77 · prototype

```
int32 UDistributionVectorUniform::SetKeyIn(int32 KeyIndex,float NewInVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325744)

<a id="sym-1290826"></a>

## UDistributionVectorUniform::SetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 78 · prototype

```
void UDistributionVectorUniform::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325745)

<a id="sym-1290827"></a>

## UDistributionVectorUniform::SetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 79 · prototype

```
void UDistributionVectorUniform::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325746)

<a id="sym-1290828"></a>

## UDistributionVectorUniform::SetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniform.h, строка 80 · prototype

```
void UDistributionVectorUniform::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325747)

<a id="sym-1290829"></a>

## UDistributionVectorUniformCurve::GetValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 36 · prototype

```
FVector UDistributionVectorUniformCurve::GetValue(float F=0.f,UObject * Data=NULL,int32 LastExtreme=0,struct FRandomStream * InRandomStream=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325750)

<a id="sym-1290830"></a>

## UDistributionVectorUniformCurve::GetOperation

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 40 · prototype

```
ERawDistributionOperation UDistributionVectorUniformCurve::GetOperation() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325751)

Комментарий исходника

```
Begin UDistributionVector Interface
@todo.CONSOLE: Currently, consoles need this? At least until we have some sort of cooking/packaging step!
```

<a id="sym-1290831"></a>

## UDistributionVectorUniformCurve::InitializeRawEntry

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 41 · prototype

```
uint32 UDistributionVectorUniformCurve::InitializeRawEntry(float Time,float * Values) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325752)

<a id="sym-1290832"></a>

## UDistributionVectorUniformCurve::GetRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 42 · prototype

```
void UDistributionVectorUniformCurve::GetRange(FVector & OutMin,FVector & OutMax) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325774)

<a id="sym-1290833"></a>

## UDistributionVectorUniformCurve::GetMinValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 46 · prototype

```
FVector UDistributionVectorUniformCurve::GetMinValue() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325754)

Комментарий исходника

```
These two functions will retrieve the Min/Max values respecting the Locked and Mirror flags.
```

<a id="sym-1290834"></a>

## UDistributionVectorUniformCurve::GetMaxValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 47 · prototype

```
FVector UDistributionVectorUniformCurve::GetMaxValue() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325755)

<a id="sym-1290835"></a>

## UDistributionVectorUniformCurve::GetMinMaxValue

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 52 · prototype

```
FTwoVectors UDistributionVectorUniformCurve::GetMinMaxValue(float F=0.f,UObject * Data=NULL) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325753)

Комментарий исходника

```
This function will retrieve the max and min values at the given time.
```

<a id="sym-1290836"></a>

## UDistributionVectorUniformCurve::GetNumKeys

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 55 · prototype

```
int32 UDistributionVectorUniformCurve::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325756)

Комментарий исходника

```
~ Begin FCurveEdInterface Interface
```

<a id="sym-1290837"></a>

## UDistributionVectorUniformCurve::GetNumSubCurves

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 56 · prototype

```
int32 UDistributionVectorUniformCurve::GetNumSubCurves() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325757)

<a id="sym-1290838"></a>

## UDistributionVectorUniformCurve::GetSubCurveButtonColor

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 57 · prototype

```
FColor UDistributionVectorUniformCurve::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325758)

<a id="sym-1290839"></a>

## UDistributionVectorUniformCurve::GetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 58 · prototype

```
float UDistributionVectorUniformCurve::GetKeyIn(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325759)

<a id="sym-1290840"></a>

## UDistributionVectorUniformCurve::GetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 59 · prototype

```
float UDistributionVectorUniformCurve::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325760)

<a id="sym-1290841"></a>

## UDistributionVectorUniformCurve::GetKeyColor

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 60 · prototype

```
FColor UDistributionVectorUniformCurve::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325761)

<a id="sym-1290842"></a>

## UDistributionVectorUniformCurve::GetInRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 61 · prototype

```
void UDistributionVectorUniformCurve::GetInRange(float & MinIn,float & MaxIn) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325762)

<a id="sym-1290843"></a>

## UDistributionVectorUniformCurve::GetOutRange

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 62 · prototype

```
void UDistributionVectorUniformCurve::GetOutRange(float & MinOut,float & MaxOut) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325763)

<a id="sym-1290844"></a>

## UDistributionVectorUniformCurve::GetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 63 · prototype

```
EInterpCurveMode UDistributionVectorUniformCurve::GetKeyInterpMode(int32 KeyIndex) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325764)

<a id="sym-1290845"></a>

## UDistributionVectorUniformCurve::GetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 64 · prototype

```
void UDistributionVectorUniformCurve::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325765)

<a id="sym-1290846"></a>

## UDistributionVectorUniformCurve::EvalSub

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 65 · prototype

```
float UDistributionVectorUniformCurve::EvalSub(int32 SubIndex,float InVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325766)

<a id="sym-1290847"></a>

## UDistributionVectorUniformCurve::CreateNewKey

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 66 · prototype

```
int32 UDistributionVectorUniformCurve::CreateNewKey(float KeyIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325767)

<a id="sym-1290848"></a>

## UDistributionVectorUniformCurve::DeleteKey

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 67 · prototype

```
void UDistributionVectorUniformCurve::DeleteKey(int32 KeyIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325768)

<a id="sym-1290849"></a>

## UDistributionVectorUniformCurve::SetKeyIn

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 68 · prototype

```
int32 UDistributionVectorUniformCurve::SetKeyIn(int32 KeyIndex,float NewInVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325769)

<a id="sym-1290850"></a>

## UDistributionVectorUniformCurve::SetKeyOut

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 69 · prototype

```
void UDistributionVectorUniformCurve::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325770)

<a id="sym-1290851"></a>

## UDistributionVectorUniformCurve::SetKeyInterpMode

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 70 · prototype

```
void UDistributionVectorUniformCurve::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325771)

<a id="sym-1290852"></a>

## UDistributionVectorUniformCurve::SetTangents

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 71 · prototype

```
void UDistributionVectorUniformCurve::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325772)

<a id="sym-1290853"></a>

## UDistributionVectorUniformCurve::LockAndMirror

Source/Runtime/Engine/Classes/Distributions/DistributionVectorUniformCurve.h, строка 72 · prototype

```
void UDistributionVectorUniformCurve::LockAndMirror(FTwoVectors & Val) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325773)

<a id="sym-1290854"></a>

## FGraphReference::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 23 · prototype

```
FGraphReference::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1290855"></a>

## FGraphReference::FGraphReference

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 38 · function

```
FGraphReference::FGraphReference()
```

AST · строки 38–42

```
39 Инициализирует — : MacroGraph(NULL) , GraphBlueprint(NULL)
41 Пустое тело функции.
```

<a id="sym-1290856"></a>

## FGraphReference::PostSerialize

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 44 · prototype

```
void FGraphReference::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325951)

<a id="sym-1290857"></a>

## FGraphReference::GetBlueprint

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 46 · function

```
class:UBlueprint * FGraphReference::GetBlueprint() const
```

AST · строки 46–49

```
48 Возвращает GraphBlueprint
```

<a id="sym-1290858"></a>

## FGraphReference::SetGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 52 · prototype

```
void FGraphReference::SetGraph(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325952)

<a id="sym-1290859"></a>

## FGraphReference::GetGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 53 · prototype

```
UEdGraph * FGraphReference::GetGraph() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325953)

<a id="sym-1290860"></a>

## UEdGraph::GetSchema

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 115 · prototype

```
const class UEdGraphSchema * UEdGraph::GetSchema() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325960)

Комментарий исходника

```
Get the schema associated with this graph
```

<a id="sym-1290861"></a>

## UEdGraph::AddOnGraphChangedHandler

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 118 · prototype

```
FDelegateHandle UEdGraph::AddOnGraphChangedHandler(const FOnGraphChanged::FDelegate & InHandler)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325961)

Комментарий исходника

```
Add a listener for OnGraphChanged events
```

<a id="sym-1290862"></a>

## UEdGraph::RemoveOnGraphChangedHandler

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 121 · prototype

```
void UEdGraph::RemoveOnGraphChangedHandler(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325962)

Комментарий исходника

```
Remove a listener for OnGraphChanged events
```

<a id="sym-1290863"></a>

## UEdGraph::BuildSubobjectMapping

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 125 · prototype

```
void UEdGraph::BuildSubobjectMapping(UObject * OtherObject,TMap<UObject *,UObject * > & ObjectMapping) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325955)

<a id="sym-1290864"></a>

## UEdGraph::Serialize

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 126 · prototype

```
void UEdGraph::Serialize(FStructuredArchiveRecord Record)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325958)

<a id="sym-1290865"></a>

## UEdGraph::PostInitProperties

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 127 · prototype

```
void UEdGraph::PostInitProperties()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325957)

<a id="sym-1290866"></a>

## UEdGraph::PostLoad

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 128 · prototype

```
void UEdGraph::PostLoad()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325959)

<a id="sym-1290867"></a>

## UEdGraph::CreateIntermediateNode

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 135 · function

```
NodeClass * UEdGraph::CreateIntermediateNode()
```

AST · строки 135–140

```
137 Объявляет — NodeClass* Node = (NodeClass*)CreateNode(NodeClass::StaticClass());
138 Объявляет — FSetAsIntermediateNode SetAsIntermediate(Node);
139 Возвращает Node
```

<a id="sym-1290868"></a>

## UEdGraph::AddNode

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 148 · prototype

```
void UEdGraph::AddNode(UEdGraphNode * NodeToAdd,bool bUserAction=false,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325964)

Комментарий исходника

```
Add a node to the graph 
@param NodeToAdd	A graph node to add to the graph
@param bUserAction	true if the node was added as the result of a direct user action
@param bSelectNewNode	Whether or not to select the new node being created
```

<a id="sym-1290869"></a>

## UEdGraph::SelectNodeSet

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 156 · prototype

```
void UEdGraph::SelectNodeSet(TSet<const UEdGraphNode * > NodeSelection,bool bFromUI=false)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325965)

Комментарий исходника

```
Queues up a select operation for a series of nodes in this graph.

@param  NodeSelection	The group of nodes you want selected
@param  bFromUI			True if the node was added as the result of a direct user action.
```

<a id="sym-1290870"></a>

## UEdGraph::RemoveNode

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 167 · prototype

```
bool UEdGraph::RemoveNode(UEdGraphNode * NodeToRemove,bool bBreakAllLinks=true,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325966)

Комментарий исходника

```
Remove a node from this graph

@param NodeToRemove		The node to remove from this graph
@param bBreakAllLinks		If true, all links will be broken on the given node. Editor only. Useful for moving nodes to a different graph.
@param bAlwaysMarkDirty	(Optional) If true, marks graph as dirtied upon removal.

@return True if the node has been removed from the graph
```

<a id="sym-1290871"></a>

## UEdGraph::NotifyGraphChanged

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 170 · prototype

```
void UEdGraph::NotifyGraphChanged()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325967)

Комментарий исходника

```
Signal to listeners that the graph has changed - prefer to use NotifyNodeChanged when updating a single node
```

<a id="sym-1290872"></a>

## UEdGraph::NotifyNodeChanged

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 173 · prototype

```
void UEdGraph::NotifyNodeChanged(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325968)

Комментарий исходника

```
Signal to listeners that a node has changed in the graph - commonly used to get UI up to date with a data change
```

<a id="sym-1290873"></a>

## UEdGraph::MoveNodesToAnotherGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 181 · prototype

```
void UEdGraph::MoveNodesToAnotherGraph(UEdGraph * DestinationGraph,bool bIsLoading,bool bInIsCompiling)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325970)

Комментарий исходника

```
Move all nodes from this graph to another graph
@param DestinationGraph	The graph to move the nodes too 
@param bIsLoading		If true, the node move is occurring during a blueprint load
@param bInIsCompiling	TRUE if the function is being called during compilation, this will eliminate some nodes that will not be compiled
```

<a id="sym-1290874"></a>

## UEdGraph::GetNodesOfClassEx

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 185 · function

```
void UEdGraph::GetNodesOfClassEx(TArray<ArrayElementType * > & OutNodes) const
```

AST · строки 185–195

```
187 Цикл — for (int32 i = 0; i < Nodes.Num(); i++)
189   Объявляет — UEdGraphNode* Node = Nodes[i];
190   Если (MinRequiredType* TypedNode = Cast<MinRequiredType>(Node))
192     Вызывает OutNodes.Add(TypedNode)
```

<a id="sym-1290875"></a>

## UEdGraph::GetNodesOfClass

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 199 · function

```
void UEdGraph::GetNodesOfClass(TArray<MinRequiredType * > & OutNodes) const
```

AST · строки 199–202

```
201 Вызывает GetNodesOfClassEx<MinRequiredType, MinRequiredType>(OutNodes)
```

<a id="sym-1290876"></a>

## UEdGraph::GetAllChildrenGraphs

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 205 · prototype

```
void UEdGraph::GetAllChildrenGraphs(TArray<UEdGraph * > & Graphs) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325971)

Комментарий исходника

```
Get all children graphs in the specified graph
```

<a id="sym-1290877"></a>

## UEdGraph::GetOuterGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 208 · prototype

```
UEdGraph * UEdGraph::GetOuterGraph(UObject * Obj)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325972)

Комментарий исходника

```
Get parent outer graph, if it exists
```

<a id="sym-1290878"></a>

## UEdGraph::GetGoodPlaceForNewNode

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 211 · prototype

```
UE::Slate::FDeprecateVector2DResult UEdGraph::GetGoodPlaceForNewNode()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325973)

Комментарий исходника

```
Util to find a good place for a new node
```

<a id="sym-1290879"></a>

## UEdGraph::NotifyPreChange

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 215 · prototype

```
void UEdGraph::NotifyPreChange(const FString & PropertyName)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325974)

Комментарий исходника

```
Notify the graph and its associated listeners that a property is about to change
```

<a id="sym-1290880"></a>

## UEdGraph::NotifyPostChange

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 218 · prototype

```
void UEdGraph::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,const FString & PropertyName)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325975)

Комментарий исходника

```
Notify the graph and associated listeners that a property has changed
```

<a id="sym-1290881"></a>

## UEdGraph::AddPropertyChangedNotifier

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 221 · prototype

```
FDelegateHandle UEdGraph::AddPropertyChangedNotifier(const FOnPropertyChanged::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325976)

Комментарий исходника

```
Add a delegate listening for property change notifications
```

<a id="sym-1290882"></a>

## UEdGraph::RemovePropertyChangedNotifier

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 224 · prototype

```
void UEdGraph::RemovePropertyChangedNotifier(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325977)

Комментарий исходника

```
Remove a delegate listening for property changed notifications
```

<a id="sym-1290883"></a>

## UEdGraph::NotifyGraphChanged

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 228 · prototype

```
void UEdGraph::NotifyGraphChanged(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325969)

<a id="sym-1290884"></a>

## UEdGraph::CreateNode

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 239 · prototype

```
UEdGraphNode * UEdGraph::CreateNode(TSubclassOf<UEdGraphNode> NewNodeClass,bool bFromUI,bool bSelectNewNode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325963)

Комментарий исходника

```
Creates an empty node in this graph. Use FGraphNodeCreator above

@param NewNodeClass		The node class to create
@param bFromUI			Whether or not the node was created by the user via the UI
@param bSelectNewNode	Whether or not to select the new node being created

@return A new graph node of the given type
```

<a id="sym-1290885"></a>

## UEdGraph::CreateNode

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 241 · function

```
UEdGraphNode * UEdGraph::CreateNode(TSubclassOf<UEdGraphNode> NewNodeClass,bool bSelectNewNode=true)
```

Возвращает результат CreateNode с аргументами  NewNodeClass, false, bSelectNewNode . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает CreateNode( NewNodeClass, false, bSelectNewNode )
```

<a id="sym-1290886"></a>

## UEdGraph::CreateUserInvokedNode

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 246 · function

```
UEdGraphNode * UEdGraph::CreateUserInvokedNode(TSubclassOf<UEdGraphNode> NewNodeClass,bool bSelectNewNode=true)
```

Возвращает результат CreateNode с аргументами NewNodeClass, true, bSelectNewNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает CreateNode(NewNodeClass, true, bSelectNewNode)
```

<a id="sym-1290887"></a>

## FGraphNodeCreator::FGraphNodeCreator

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 277 · function

```
FGraphNodeCreator::FGraphNodeCreator(UEdGraph & InGraph)
```

AST · строки 277–280

```
278 Инициализирует — : Node(NULL), Graph(InGraph), bPlaced(false)
279 Пустое тело функции.
```

<a id="sym-1290888"></a>

## FGraphNodeCreator::CreateNode

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 283 · function

```
NodeType * FGraphNodeCreator::CreateNode(bool bSelectNewNode=true,TSubclassOf<NodeType> NodeClass=NodeType::StaticClass ())
```

AST · строки 283–287

```
285 Записывает в Node значение (NodeType*)Graph.CreateNode(NodeClass, bSelectNewNode)
286 Возвращает Node
```

<a id="sym-1290889"></a>

## FGraphNodeCreator::CreateUserInvokedNode

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 290 · function

```
NodeType * FGraphNodeCreator::CreateUserInvokedNode(bool bSelectNewNode=true,TSubclassOf<NodeType> NodeClass=NodeType::StaticClass ())
```

AST · строки 290–294

```
292 Записывает в Node значение (NodeType*)Graph.CreateUserInvokedNode(NodeClass, bSelectNewNode)
293 Возвращает Node
```

<a id="sym-1290890"></a>

## FGraphNodeCreator::Finalize

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 297 · function

```
void FGraphNodeCreator::Finalize()
```

AST · строки 297–307

```
299 Вызывает check(!bPlaced)
300 Вызывает Node->CreateNewGuid()
301 Вызывает Node->PostPlacedNewNode()
302 Записывает в bPlaced значение true
303 Если (Node->Pins.Num() == 0)
305   Вызывает Node->AllocateDefaultPins()
```

<a id="sym-1290891"></a>

## FGraphNodeCreator::~FGraphNodeCreator

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 310 · function

```
FGraphNodeCreator::~FGraphNodeCreator()
```

AST · строки 310–313

```
312 Вызывает checkf(bPlaced, TEXT("Created node was not finalized in a FGraphNodeCreator<%s>"), *NodeType::StaticClass()->GetName())
```

<a id="sym-1290892"></a>

## FGraphNodeCreator::FGraphNodeCreator

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 317 · prototype

```
FGraphNodeCreator::FGraphNodeCreator(const FGraphNodeCreator & rhs)
```

Комментарий исходника

```
Hide copy and assignment operator
```

<a id="sym-1290893"></a>

## FGraphNodeCreator::operator =

Source/Runtime/Engine/Classes/EdGraph/EdGraph.h, строка 318 · prototype

```
FGraphNodeCreator * FGraphNodeCreator::operator =(const FGraphNodeCreator & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1290894"></a>

## FEdGraphTerminalType::FEdGraphTerminalType

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 41 · function

```
GENERATED_USTRUCT_BODY () FEdGraphTerminalType::FEdGraphTerminalType()
```

AST · строки 41–49

```
42 Инициализирует — : TerminalCategory() , TerminalSubCategory() , TerminalSubCategoryObject(nullptr) , bTerminalIsConst(false) , bTerminalIsWeakPointer(false) , bTerminalIsUObjectWrapper(false)
48 Пустое тело функции.
```

<a id="sym-1290895"></a>

## FEdGraphTerminalType::FromPinType

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 76 · prototype

```
FEdGraphTerminalType FEdGraphTerminalType::FromPinType(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325978)

Комментарий исходника

```
Creates a TerminalType from the primary portion of the PinType
```

<a id="sym-1290896"></a>

## operator !=

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 80 · function

```
bool operator !=(const FEdGraphTerminalType & A,const FEdGraphTerminalType & B)
```

AST · строки 80–87

```
82 Возвращает A.TerminalCategory != B.TerminalCategory || A.TerminalSubCategory != B.TerminalSubCategory || A.TerminalSubCategoryObject != B.TerminalSubCategoryObject || A.bTerminalIsConst != B.bTerminalIsConst || A.bTerminalIsWeakPointer != B.bTerminalIsWeakPointer
```

<a id="sym-1290897"></a>

## operator ==

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 89 · function

```
bool operator ==(const FEdGraphTerminalType & A,const FEdGraphTerminalType & B)
```

AST · строки 89–92

```
91 Возвращает !(A != B)
```

<a id="sym-1290898"></a>

## LexToString

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 104 · function

```
const TCHAR * const LexToString(const EEdGraphPinDirection State)
```

AST · строки 104–119

```
106 Выбор ветви — switch (State)
108   Ветка EEdGraphPinDirection::EGPD_Input
109     Возвращает TEXT("Input")
110   Ветка EEdGraphPinDirection::EGPD_Output
111     Возвращает TEXT("Output")
112   Ветка EEdGraphPinDirection::EGPD_MAX
113   Ветка default
114     Выходит из ближайшего цикла или switch — break;
117 Вызывает checkf(false, TEXT("Missing EEdGraphPinDirection Type: %d"), static_cast<const int32>(State))
118 Возвращает TEXT("")
```

<a id="sym-1290899"></a>

## LexToString

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 177 · function

```
const TCHAR * const LexToString(const ENodeEnabledState State)
```

AST · строки 177–193

```
179 Выбор ветви — switch (State)
181   Ветка ENodeEnabledState::Enabled
182     Возвращает TEXT("Enabled")
183   Ветка ENodeEnabledState::Disabled
184     Возвращает TEXT("Disabled")
185   Ветка ENodeEnabledState::DevelopmentOnly
186     Возвращает TEXT("DevelopmentOnly")
187   Ветка default
188     Выходит из ближайшего цикла или switch — break;
191 Вызывает checkf(false, TEXT("Missing ENodeEnabledState Type: %d"), static_cast<const int32>(State))
192 Возвращает TEXT("")
```

<a id="sym-1290900"></a>

## FNodeMetadata::FNodeMetadata

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 209 · function

```
FNodeMetadata::FNodeMetadata()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1290901"></a>

## UGraphNodeContextMenuContext::UGraphNodeContextMenuContext

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 220 · prototype

```
UGraphNodeContextMenuContext::UGraphNodeContextMenuContext()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325981)

<a id="sym-1290902"></a>

## UGraphNodeContextMenuContext::Init

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 222 · prototype

```
void UGraphNodeContextMenuContext::Init(const UEdGraph * InGraph,const UEdGraphNode * InNode,const UEdGraphPin * InPin,bool bInDebuggingMode)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325982)

<a id="sym-1290903"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 285 · prototype

```
ENUM_CLASS_FLAGS(EGetFindReferenceSearchStringFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1290904"></a>

## UEdGraphNode::IsNodeEnabled

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 410 · function

```
bool UEdGraphNode::IsNodeEnabled() const
```

AST · строки 410–413

```
412 Возвращает (EnabledState == ENodeEnabledState::Enabled) || ((EnabledState == ENodeEnabledState::DevelopmentOnly) && IsInDevelopmentMode())
```

<a id="sym-1290905"></a>

## UEdGraphNode::GetCanRenameNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 416 · prototype

```
bool UEdGraphNode::GetCanRenameNode() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325988)

Комментарий исходника

```
If true, this node can be renamed in the editor
```

<a id="sym-1290906"></a>

## UEdGraphNode::GetDesiredEnabledState

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 419 · function

```
ENodeEnabledState UEdGraphNode::GetDesiredEnabledState() const
```

AST · строки 419–422

```
421 Возвращает EnabledState
```

<a id="sym-1290907"></a>

## UEdGraphNode::SetEnabledState

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 425 · function

```
void UEdGraphNode::SetEnabledState(ENodeEnabledState NewState,bool bUserAction=true)
```

AST · строки 425–429

```
427 Записывает в EnabledState значение NewState
428 Записывает в bUserSetEnabledState значение bUserAction
```

<a id="sym-1290908"></a>

## UEdGraphNode::SetForceDisplayAsDisabled

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 432 · function

```
void UEdGraphNode::SetForceDisplayAsDisabled(const bool bInNewDisplayState)
```

Выполняет присваивание bDisplayAsDisabled из bInNewDisplayState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 432–435

```
434 Записывает в bDisplayAsDisabled значение bInNewDisplayState
```

<a id="sym-1290909"></a>

## UEdGraphNode::IsDisplayAsDisabledForced

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 437 · function

```
bool UEdGraphNode::IsDisplayAsDisabledForced() const
```

AST · строки 437–440

```
439 Возвращает bDisplayAsDisabled
```

<a id="sym-1290910"></a>

## UEdGraphNode::HasUserSetTheEnabledState

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 443 · function

```
bool UEdGraphNode::HasUserSetTheEnabledState() const
```

AST · строки 443–446

```
445 Возвращает bUserSetEnabledState
```

<a id="sym-1290911"></a>

## UEdGraphNode::SetNodeUnrelated

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 450 · function

```
void UEdGraphNode::SetNodeUnrelated(bool bNodeUnrelated)
```

Выполняет присваивание bUnrelated из bNodeUnrelated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 450–453

```
452 Записывает в bUnrelated значение bNodeUnrelated
```

<a id="sym-1290912"></a>

## UEdGraphNode::IsNodeUnrelated

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 456 · function

```
bool UEdGraphNode::IsNodeUnrelated() const
```

AST · строки 456–459

```
458 Возвращает bUnrelated
```

<a id="sym-1290913"></a>

## UEdGraphNode::IsInDevelopmentMode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 463 · prototype

```
bool UEdGraphNode::IsInDevelopmentMode() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326062)

Комментарий исходника

```
Determines whether or not the node will compile in development mode.
```

<a id="sym-1290914"></a>

## UEdGraphNode::IsAutomaticallyPlacedGhostNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 466 · prototype

```
bool UEdGraphNode::IsAutomaticallyPlacedGhostNode() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326063)

Комментарий исходника

```
Returns true if this is a disabled automatically placed ghost node (see the DefaultEventNodes ini section)
```

<a id="sym-1290915"></a>

## UEdGraphNode::MakeAutomaticallyPlacedGhostNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 469 · prototype

```
void UEdGraphNode::MakeAutomaticallyPlacedGhostNode()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326064)

Комментарий исходника

```
Marks this node as an automatically placed ghost node (see the DefaultEventNodes ini section)
```

<a id="sym-1290916"></a>

## UEdGraphNode::Serialize

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 472 · prototype

```
void UEdGraphNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325986)

Комментарий исходника

```
UObject interface
```

<a id="sym-1290917"></a>

## UEdGraphNode::DeclareCustomVersions

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 474 · prototype

```
void UEdGraphNode::DeclareCustomVersions(FArchive & Ar,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325987)

<a id="sym-1290918"></a>

## UEdGraphNode::AddReferencedObjects

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 485 · prototype

```
void UEdGraphNode::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326022)

Комментарий исходника

```
UObject interface
```

<a id="sym-1290919"></a>

## UEdGraphNode::PreSave

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 486 · prototype

```
void UEdGraphNode::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326023)

<a id="sym-1290920"></a>

## UEdGraphNode::PostLoad

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 487 · prototype

```
void UEdGraphNode::PostLoad()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326024)

<a id="sym-1290921"></a>

## UEdGraphNode::PostEditChangeProperty

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 488 · prototype

```
void UEdGraphNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326025)

<a id="sym-1290922"></a>

## UEdGraphNode::PostEditUndo

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 489 · prototype

```
void UEdGraphNode::PostEditUndo()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326026)

<a id="sym-1290923"></a>

## UEdGraphNode::ExportCustomProperties

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 490 · prototype

```
void UEdGraphNode::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326027)

<a id="sym-1290924"></a>

## UEdGraphNode::ImportCustomProperties

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 491 · prototype

```
void UEdGraphNode::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326028)

<a id="sym-1290925"></a>

## UEdGraphNode::BeginDestroy

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 492 · prototype

```
void UEdGraphNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326029)

<a id="sym-1290926"></a>

## UEdGraphNode::GetWidth

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 496 · function

```
float UEdGraphNode::GetWidth() const
```

AST · строки 496–496

```
496 Возвращает static_cast<float>(NodeWidth)
```

<a id="sym-1290927"></a>

## UEdGraphNode::SetWidth

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 497 · function

```
void UEdGraphNode::SetWidth(float InWidth)
```

AST · строки 497–497

```
497 Записывает в NodeWidth значение UE::LWC::FloatToIntCastChecked<int32>(InWidth)
```

<a id="sym-1290928"></a>

## UEdGraphNode::GetHeight

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 498 · function

```
float UEdGraphNode::GetHeight() const
```

AST · строки 498–498

```
498 Возвращает static_cast<float>(NodeHeight)
```

<a id="sym-1290929"></a>

## UEdGraphNode::SetHeight

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 499 · function

```
void UEdGraphNode::SetHeight(float InHeight)
```

AST · строки 499–499

```
499 Записывает в NodeHeight значение UE::LWC::FloatToIntCastChecked<int32>(InHeight)
```

<a id="sym-1290930"></a>

## UEdGraphNode::GetNodePosX

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 500 · function

```
float UEdGraphNode::GetNodePosX() const
```

AST · строки 500–500

```
500 Возвращает static_cast<float>(NodePosX)
```

<a id="sym-1290931"></a>

## UEdGraphNode::SetNodePosX

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 501 · function

```
void UEdGraphNode::SetNodePosX(float InX)
```

AST · строки 501–501

```
501 Записывает в NodePosX значение UE::LWC::FloatToIntCastChecked<int32>(InX)
```

<a id="sym-1290932"></a>

## UEdGraphNode::GetNodePosY

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 502 · function

```
float UEdGraphNode::GetNodePosY() const
```

AST · строки 502–502

```
502 Возвращает static_cast<float>(NodePosY)
```

<a id="sym-1290933"></a>

## UEdGraphNode::SetNodePosY

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 503 · function

```
void UEdGraphNode::SetNodePosY(float InY)
```

AST · строки 503–503

```
503 Записывает в NodePosY значение UE::LWC::FloatToIntCastChecked<int32>(InY)
```

<a id="sym-1290934"></a>

## UEdGraphNode::GetSize

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 504 · function

```
FVector2f UEdGraphNode::GetSize() const
```

AST · строки 504–504

```
504 Возвращает FVector2f(GetWidth(), GetHeight())
```

<a id="sym-1290935"></a>

## UEdGraphNode::SetSize

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 505 · function

```
void UEdGraphNode::SetSize(const FVector2f & InSize)
```

AST · строки 505–505

```
505 Вызывает SetWidth(InSize.X)
505 Вызывает SetHeight(InSize.Y)
```

<a id="sym-1290936"></a>

## UEdGraphNode::GetPosition

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 506 · function

```
FVector2f UEdGraphNode::GetPosition() const
```

AST · строки 506–506

```
506 Возвращает FVector2f(GetNodePosX(), GetNodePosY())
```

<a id="sym-1290937"></a>

## UEdGraphNode::SetPosition

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 507 · function

```
void UEdGraphNode::SetPosition(const FVector2f & InPosition)
```

AST · строки 507–507

```
507 Вызывает SetNodePosX(InPosition.X)
507 Вызывает SetNodePosY(InPosition.Y)
```

<a id="sym-1290938"></a>

## UEdGraphNode::GetAllPins

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 513 · function

```
const TArray<UEdGraphPin * > & UEdGraphNode::GetAllPins() const
```

Границы Ctags · строки 513–513

```
513 Возвращает Pins
```

<a id="sym-1290939"></a>

## UEdGraphNode::FNameParameterHelper::FNameParameterHelper

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 517 · function

```
UEdGraphNode::FNameParameterHelper::FNameParameterHelper(const FName InNameParameter)
```

AST · строки 517–517

```
517 Инициализирует — : NameParameter(InNameParameter)
517 Пустое тело функции.
```

<a id="sym-1290940"></a>

## UEdGraphNode::FNameParameterHelper::FNameParameterHelper

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 518 · function

```
UEdGraphNode::FNameParameterHelper::FNameParameterHelper(const FString & InNameParameter)
```

AST · строки 518–518

```
518 Инициализирует — : NameParameter(*InNameParameter)
518 Пустое тело функции.
```

<a id="sym-1290941"></a>

## UEdGraphNode::FNameParameterHelper::FNameParameterHelper

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 519 · function

```
UEdGraphNode::FNameParameterHelper::FNameParameterHelper(const TCHAR * InNameParameter)
```

AST · строки 519–519

```
519 Инициализирует — : NameParameter(InNameParameter)
519 Пустое тело функции.
```

<a id="sym-1290942"></a>

## UEdGraphNode::FNameParameterHelper::operator *

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 521 · function

```
FName UEdGraphNode::FNameParameterHelper::operator *() const
```

AST · строки 521–521

```
521 Возвращает NameParameter
```

<a id="sym-1290943"></a>

## UEdGraphNode::FCreatePinParams::FCreatePinParams

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 530 · function

```
UEdGraphNode::FCreatePinParams::FCreatePinParams()
```

AST · строки 530–536

```
531 Инициализирует — : ContainerType(EPinContainerType::None) , bIsReference(false) , bIsConst(false) , Index(INDEX_NONE)
535 Пустое тело функции.
```

<a id="sym-1290944"></a>

## UEdGraphNode::FCreatePinParams::FCreatePinParams

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 538 · prototype

```
UEdGraphNode::FCreatePinParams::FCreatePinParams(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325980)

<a id="sym-1290945"></a>

## UEdGraphNode::CreatePin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 548 · function

```
UEdGraphPin * UEdGraphNode::CreatePin(EEdGraphPinDirection Dir,const FName PinCategory,const FName PinName,const FCreatePinParams & PinParams=FCreatePinParams ())
```

Возвращает результат CreatePin с аргументами Dir, PinCategory, NAME_None, nullptr, PinName, PinParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–551

```
550 Возвращает CreatePin(Dir, PinCategory, NAME_None, nullptr, PinName, PinParams)
```

<a id="sym-1290946"></a>

## UEdGraphNode::CreatePin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 553 · function

```
UEdGraphPin * UEdGraphNode::CreatePin(EEdGraphPinDirection Dir,const FName PinCategory,const FName PinSubCategory,const FName PinName,const FCreatePinParams & PinParams=FCreatePinParams ())
```

Возвращает результат CreatePin с аргументами Dir, PinCategory, PinSubCategory, nullptr, PinName, PinParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–556

```
555 Возвращает CreatePin(Dir, PinCategory, PinSubCategory, nullptr, PinName, PinParams)
```

<a id="sym-1290947"></a>

## UEdGraphNode::CreatePin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 558 · function

```
UEdGraphPin * UEdGraphNode::CreatePin(EEdGraphPinDirection Dir,const FName PinCategory,UObject * PinSubCategoryObject,const FName PinName,const FCreatePinParams & PinParams=FCreatePinParams ())
```

Возвращает результат CreatePin с аргументами Dir, PinCategory, NAME_None, PinSubCategoryObject, PinName, PinParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает CreatePin(Dir, PinCategory, NAME_None, PinSubCategoryObject, PinName, PinParams)
```

<a id="sym-1290948"></a>

## UEdGraphNode::CreatePin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 563 · prototype

```
UEdGraphPin * UEdGraphNode::CreatePin(EEdGraphPinDirection Dir,const FName PinCategory,const FName PinSubCategory,UObject * PinSubCategoryObject,const FName PinName,const FCreatePinParams & PinParams=FCreatePinParams ())
```

[Разбор связанной реализации](symbols-1326.md#sym-1325994)

<a id="sym-1290949"></a>

## UEdGraphNode::CreatePin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 566 · prototype

```
UEdGraphPin * UEdGraphNode::CreatePin(EEdGraphPinDirection Dir,const FEdGraphPinType & InPinType,const FName PinName,int32 Index=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325993)

Комментарий исходника

```
Create a new pin on this node using the supplied pin type, and return the new pin
```

<a id="sym-1290950"></a>

## UEdGraphNode::CreatePin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 571 · function

```
UEdGraphPin * UEdGraphNode::CreatePin(EEdGraphPinDirection Dir,const FEdGraphPinType & InPinType,const TCHAR * PinName,int32 Index=INDEX_NONE)
```

AST · строки 571–574

```
573 Возвращает CreatePin(Dir, InPinType, FName(PinName), Index)
```

<a id="sym-1290951"></a>

## UEdGraphNode::DestroyPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 577 · prototype

```
void UEdGraphNode::DestroyPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326033)

Комментарий исходника

```
Destroys the specified pin, does not modify its owning pin's Pins list
```

<a id="sym-1290952"></a>

## UEdGraphNode::FindPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 580 · prototype

```
UEdGraphPin * UEdGraphNode::FindPin(const FName PinName,const EEdGraphPinDirection Direction=EGPD_MAX) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325995)

Комментарий исходника

```
Find a pin on this node with the supplied name and optional direction
```

<a id="sym-1290953"></a>

## UEdGraphNode::FindPinChecked

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 583 · function

```
UEdGraphPin * UEdGraphNode::FindPinChecked(const FName PinName,const EEdGraphPinDirection Direction=EGPD_MAX) const
```

AST · строки 583–588

```
585 Объявляет — UEdGraphPin* Result = FindPin(PinName, Direction);
586 Вызывает check(Result)
587 Возвращает Result
```

<a id="sym-1290954"></a>

## UEdGraphNode::FindPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 591 · function

```
UEdGraphPin * UEdGraphNode::FindPin(const FString & PinName,const EEdGraphPinDirection Direction=EGPD_MAX) const
```

Возвращает результат FindPin с аргументами *PinName, Direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–594

```
593 Возвращает FindPin(*PinName, Direction)
```

<a id="sym-1290955"></a>

## UEdGraphNode::FindPinChecked

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 597 · function

```
UEdGraphPin * UEdGraphNode::FindPinChecked(const FString & PinName,const EEdGraphPinDirection Direction=EGPD_MAX) const
```

Возвращает результат FindPinChecked с аргументами *PinName, Direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает FindPinChecked(*PinName, Direction)
```

<a id="sym-1290956"></a>

## UEdGraphNode::FindPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 603 · prototype

```
UEdGraphPin * UEdGraphNode::FindPin(const TCHAR * PinName,const EEdGraphPinDirection Direction=EGPD_MAX) const
```

Комментарий исходника

```
Find a pin on this node with the supplied name and optional direction
```

<a id="sym-1290957"></a>

## UEdGraphNode::FindPinChecked

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 606 · function

```
UEdGraphPin * UEdGraphNode::FindPinChecked(const TCHAR * PinName,const EEdGraphPinDirection Direction=EGPD_MAX) const
```

AST · строки 606–611

```
608 Объявляет — UEdGraphPin* Result = FindPin(PinName, Direction);
609 Вызывает check(Result)
610 Возвращает Result
```

<a id="sym-1290958"></a>

## UEdGraphNode::FindPinById

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 614 · prototype

```
UEdGraphPin * UEdGraphNode::FindPinById(const FGuid PinId) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325997)

Комментарий исходника

```
Find the pin on this node with the supplied guid
```

<a id="sym-1290959"></a>

## UEdGraphNode::FindPinByIdChecked

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 617 · prototype

```
UEdGraphPin * UEdGraphNode::FindPinByIdChecked(const FGuid PinId) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325998)

Комментарий исходника

```
Find the pin on this node with the supplied guid and assert if it is not present
```

<a id="sym-1290960"></a>

## UEdGraphNode::FindPinByPredicate

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 620 · prototype

```
UEdGraphPin * UEdGraphNode::FindPinByPredicate(TFunctionRef<bool (UEdGraphPin * InPin)> InFunction) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325999)

Комментарий исходника

```
Find a pin using a user-defined predicate
```

<a id="sym-1290961"></a>

## UEdGraphNode::RemovePin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 623 · prototype

```
bool UEdGraphNode::RemovePin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1326.md#sym-1326000)

Комментарий исходника

```
Find a pin on this node with the supplied name and remove it, returns TRUE if successful
```

<a id="sym-1290962"></a>

## UEdGraphNode::IsIntermediateNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 626 · function

```
bool UEdGraphNode::IsIntermediateNode() const
```

AST · строки 626–626

```
626 Возвращает bIsIntermediateNode
```

<a id="sym-1290963"></a>

## UEdGraphNode::ShouldOverridePinNames

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 629 · function

```
bool UEdGraphNode::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 629–629

```
629 Возвращает false
```

<a id="sym-1290964"></a>

## UEdGraphNode::CanSplitPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 632 · function

```
bool UEdGraphNode::CanSplitPin(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 632–632

```
632 Возвращает false
```

<a id="sym-1290965"></a>

## UEdGraphNode::GetPinNameOverride

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 635 · function

```
FText UEdGraphNode::GetPinNameOverride(const UEdGraphPin & Pin) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–635

```
635 Возвращает FText::GetEmpty()
```

<a id="sym-1290966"></a>

## UEdGraphNode::GetPinDisplayName

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 638 · prototype

```
FText UEdGraphNode::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326042)

Комментарий исходника

```
Gets the display name for a pin
```

<a id="sym-1290967"></a>

## UEdGraphNode::GetPinHoverText

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 646 · prototype

```
void UEdGraphNode::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326002)

Комментарий исходника

```
Fetch the hover text for a pin when the graph is being edited.

@param   Pin				The pin to fetch hover text for (should belong to this node)
@param   HoverTextOut	This will get filled out with the requested text
```

<a id="sym-1290968"></a>

## UEdGraphNode::GetPinIndex

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 649 · prototype

```
int32 UEdGraphNode::GetPinIndex(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326043)

Комментарий исходника

```
Gets the index for a pin
```

<a id="sym-1290969"></a>

## UEdGraphNode::GetPinAt

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 655 · prototype

```
UEdGraphPin * UEdGraphNode::GetPinAt(int32 Index) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326045)

Комментарий исходника

```
Gets the pin at a given index 
@param Index The zero-based index of the pin to access.
@return The pin found at this location or nullptr if invalid index.
```

<a id="sym-1290970"></a>

## UEdGraphNode::GetPinWithDirectionAt

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 658 · prototype

```
UEdGraphPin * UEdGraphNode::GetPinWithDirectionAt(int32 Index,EEdGraphPinDirection PinDirection) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326046)

Комментарий исходника

```
Gets the pin with the given direction, at the given index. Pins of each direction are indexed separately for the purposes of this method
```

<a id="sym-1290971"></a>

## UEdGraphNode::BreakAllNodeLinks

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 661 · prototype

```
void UEdGraphNode::BreakAllNodeLinks(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326001)

Комментарий исходника

```
Break all links on this node
```

<a id="sym-1290972"></a>

## UEdGraphNode::SnapToGrid

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 664 · prototype

```
void UEdGraphNode::SnapToGrid(uint32 GridSnapSize)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326003)

Комментарий исходника

```
Snap this node to a specified grid size
```

<a id="sym-1290973"></a>

## UEdGraphNode::ClearCompilerMessage

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 667 · function

```
void UEdGraphNode::ClearCompilerMessage()
```

Выполняет присваивание bHasCompilerMessage из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 667–670

```
669 Записывает в bHasCompilerMessage значение false
```

<a id="sym-1290974"></a>

## UEdGraphNode::ShowVisualWarning

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 673 · prototype

```
bool UEdGraphNode::ShowVisualWarning() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326004)

Комментарий исходника

```
If true, this node whill show the Visual Warning message
```

<a id="sym-1290975"></a>

## UEdGraphNode::GetVisualWarningTooltipText

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 676 · prototype

```
FText UEdGraphNode::GetVisualWarningTooltipText() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326005)

Комментарий исходника

```
Visual Warning tooltip message to show
```

<a id="sym-1290976"></a>

## UEdGraphNode::CreateUniquePinName

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 679 · function

```
FName UEdGraphNode::CreateUniquePinName(FName SourcePinName) const
```

AST · строки 679–691

```
681 Объявляет — FName PinName(SourcePinName);
683 Объявляет — int32 Index = 1;
684 Цикл с условием — while (FindPin(PinName) != nullptr)
686   Операция — ++Index
687   Записывает в PinName значение *FString::Printf(TEXT("%s%d"),*SourcePinName.ToString(),Index)
690 Возвращает PinName
```

<a id="sym-1290977"></a>

## UEdGraphNode::GetGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 694 · prototype

```
class:UEdGraph * UEdGraphNode::GetGraph() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326006)

Комментарий исходника

```
Returns the graph that contains this node
```

<a id="sym-1290978"></a>

## UEdGraphNode::GetSubGraphs

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 697 · function

```
TArray<UEdGraph * > UEdGraphNode::GetSubGraphs() const
```

AST · строки 697–697

```
697 Возвращает TArray<UEdGraph*>()
```

<a id="sym-1290979"></a>

## UEdGraphNode::AllocateDefaultPins

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 704 · function

```
void UEdGraphNode::AllocateDefaultPins()
```

AST · строки 704–704

```
704 Пустое тело функции.
```

<a id="sym-1290980"></a>

## UEdGraphNode::DestroyNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 707 · prototype

```
void UEdGraphNode::DestroyNode()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326007)

Комментарий исходника

```
Destroy the specified node
```

<a id="sym-1290981"></a>

## UEdGraphNode::ReconstructNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 712 · function

```
void UEdGraphNode::ReconstructNode()
```

AST · строки 712–712

```
712 Пустое тело функции.
```

<a id="sym-1290982"></a>

## UEdGraphNode::RemovePinAt

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 717 · prototype

```
void UEdGraphNode::RemovePinAt(const int32 PinIndex,const EEdGraphPinDirection PinDirection)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326008)

Комментарий исходника

```
Removes the specified pin from the node, preserving remaining pin ordering.
```

<a id="sym-1290983"></a>

## UEdGraphNode::PrepareForCopying

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 722 · function

```
void UEdGraphNode::PrepareForCopying()
```

AST · строки 722–722

```
722 Пустое тело функции.
```

<a id="sym-1290984"></a>

## UEdGraphNode::CanPasteHere

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 727 · function

```
bool UEdGraphNode::CanPasteHere(const UEdGraph * TargetGraph) const
```

Возвращает результат IsCompatibleWithGraph с аргументами TargetGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает IsCompatibleWithGraph(TargetGraph)
```

<a id="sym-1290985"></a>

## UEdGraphNode::CanCreateUnderSpecifiedSchema

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 732 · function

```
bool UEdGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 732–732

```
732 Возвращает true
```

<a id="sym-1290986"></a>

## UEdGraphNode::IsCompatibleWithGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 737 · prototype

```
bool UEdGraphNode::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326010)

Комментарий исходника

```
Determine if a node of this type can be created for the specified graph.
```

<a id="sym-1290987"></a>

## UEdGraphNode::PostPasteNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 742 · function

```
void UEdGraphNode::PostPasteNode()
```

AST · строки 742–742

```
742 Пустое тело функции.
```

<a id="sym-1290988"></a>

## UEdGraphNode::GetNodeTitle

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 745 · prototype

```
FText UEdGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326036)

Комментарий исходника

```
Gets the name of this node, shown in title bar
```

<a id="sym-1290989"></a>

## UEdGraphNode::GetFindReferenceSearchString

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 749 · prototype

```
FString UEdGraphNode::GetFindReferenceSearchString() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326037)

Комментарий исходника

```
Gets the search string to find references to this node
```

<a id="sym-1290990"></a>

## UEdGraphNode::GetFindReferenceSearchString

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 755 · prototype

```
FString UEdGraphNode::GetFindReferenceSearchString(EGetFindReferenceSearchStringFlags InFlags) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326038)

Комментарий исходника

```
Gets the search string to find references to this node
@param InFlags Options for the requested search string, such as whether to use Find-in-Blueprints class member search syntax
```

<a id="sym-1290991"></a>

## UEdGraphNode::GetFindReferenceSearchString_Impl

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 758 · function

```
FString UEdGraphNode::GetFindReferenceSearchString_Impl(EGetFindReferenceSearchStringFlags InFlags) const
```

AST с фрагментами · строки 758–763

```
760 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetFindReferenceSearchString();
762 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1290992"></a>

## UEdGraphNode::GetNodeTitleColor

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 769 · prototype

```
FLinearColor UEdGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326011)

Комментарий исходника

```
Gets the draw color of a node's title bar
```

<a id="sym-1290993"></a>

## UEdGraphNode::GetNodeCommentColor

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 774 · prototype

```
FLinearColor UEdGraphNode::GetNodeCommentColor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326013)

Комментарий исходника

```
Get the draw color for a node's comment popup
```

<a id="sym-1290994"></a>

## UEdGraphNode::GetNodeTitleTextColor

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 779 · prototype

```
FLinearColor UEdGraphNode::GetNodeTitleTextColor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326012)

Комментарий исходника

```
Gets the  color of a node's title text
```

<a id="sym-1290995"></a>

## UEdGraphNode::GetNodeBodyTintColor

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 784 · prototype

```
FLinearColor UEdGraphNode::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326014)

Комментарий исходника

```
Gets the draw color of a node's body tine
```

<a id="sym-1290996"></a>

## UEdGraphNode::GetTooltipText

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 789 · prototype

```
FText UEdGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326015)

Комментарий исходника

```
Gets the tooltip to display when over the node
```

<a id="sym-1290997"></a>

## UEdGraphNode::GetKeywords

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 796 · prototype

```
FText UEdGraphNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326050)

Комментарий исходника

```
Returns the keywords that should be used when searching for this node

@TODO: Should search keywords be localized? Probably.
```

<a id="sym-1290998"></a>

## UEdGraphNode::GetDocumentationLink

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 801 · function

```
FString UEdGraphNode::GetDocumentationLink() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 801–801

```
801 Возвращает FString()
```

<a id="sym-1290999"></a>

## UEdGraphNode::GetDocumentationExcerptName

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 807 · prototype

```
FString UEdGraphNode::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326016)

Комментарий исходника

```
Returns the name of the excerpt to display from the specified external documentation link for the graph node
Default behavior is to return the class name (including prefix)
```

<a id="sym-1291000"></a>

## UEdGraphNode::GetIconAndTint

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 810 · prototype

```
FSlateIcon UEdGraphNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326017)

Комментарий исходника

```
@return Icon to use in menu or on node
```


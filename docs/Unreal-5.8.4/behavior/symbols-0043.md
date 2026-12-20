# Записи 42001–43000

[По модулям](README.md) · [Предыдущий том](symbols-0042.md) · [Следующий том](symbols-0044.md)

<a id="sym-42001"></a>

## FSampleTrackBase::AddAtlas

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 197 · prototype

```
bool FSampleTrackBase::AddAtlas(bool bForce=false,float InTolerance=KINDA_SMALL_NUMBER)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-42002"></a>

## FSampleTrackBase::RemoveAtlas

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 202 · prototype

```
bool FSampleTrackBase::RemoveAtlas()
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-42003"></a>

## FSampleTrackBase::ConvertToComplete

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 208 · prototype

```
bool FSampleTrackBase::ConvertToComplete(bool bForce=false)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-42004"></a>

## FSampleTrackBase::ConvertToSampled

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 213 · prototype

```
bool FSampleTrackBase::ConvertToSampled(bool bForce=false,float InTolerance=KINDA_SMALL_NUMBER)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-42005"></a>

## FSampleTrackBase::LocalizeValues

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 218 · prototype

```
UE_API bool FSampleTrackBase::LocalizeValues()
```

[Разбор связанной реализации](symbols-0038.md#sym-37318)

Комментарий исходника

```
Localizes values if this track is referenced
```

<a id="sym-42006"></a>

## FSampleTrackBase::CIsStruct::Requires

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 225 · prototype

```
decltype(Val=T::StaticStruct ()) FSampleTrackBase::CIsStruct::Requires(const UScriptStruct * & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-42007"></a>

## FSampleTrackBase::CIsStructArray::Requires

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 233 · prototype

```
decltype(Val=T::ElementType::StaticStruct ()) FSampleTrackBase::CIsStructArray::Requires(const UScriptStruct * & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-42008"></a>

## FSampleTrackBase::GetSingleValueHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 283 · function

```
uint32 FSampleTrackBase::GetSingleValueHash(const T & InValue)
```

Возвращает результат GetTypeHash с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает GetTypeHash(InValue)
```

<a id="sym-42009"></a>

## FSampleTrackBase::GetValueHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 289 · function

```
uint32 FSampleTrackBase::GetValueHash(const T & InValue)
```

AST · строки 289–292

```
291 Возвращает GetSingleValueHash<T>(InValue)
```

<a id="sym-42010"></a>

## FSampleTrackBase::GetValueHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 295 · function

```
uint32 FSampleTrackBase::GetValueHash(const TArray<T> & InValue)
```

AST · строки 295–303

```
297 Объявляет — uint32 Hash = GetTypeHash(InValue.Num());
298 Перебор — for(const T& Element : InValue)
300   Записывает в Hash значение HashCombine(GetSingleValueHash<T>(Element))
302 Возвращает Hash
```

<a id="sym-42011"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 327 · function

```
bool FSampleTrackBase::Equals(const float & InA,const float & InB,float InTolerance)
```

Возвращает результат FMath::IsNearlyEqual с аргументами InA, InB, InTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 327–330

```
329 Возвращает FMath::IsNearlyEqual(InA, InB, InTolerance)
```

<a id="sym-42012"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 333 · function

```
bool FSampleTrackBase::Equals(const FVector3f & InA,const FVector3f & InB,float InTolerance)
```

Возвращает результат InA.Equals с аргументами InB, InTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 333–336

```
335 Возвращает InA.Equals(InB, InTolerance)
```

<a id="sym-42013"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 339 · function

```
bool FSampleTrackBase::Equals(const FQuat4f & InA,const FQuat4f & InB,float InTolerance)
```

Возвращает результат InA.Equals с аргументами InB, InTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 339–342

```
341 Возвращает InA.Equals(InB, InTolerance)
```

<a id="sym-42014"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 345 · function

```
bool FSampleTrackBase::Equals(const FTransform3f & InA,const FTransform3f & InB,float InTolerance)
```

Возвращает результат InA.Equals с аргументами InB, InTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 345–348

```
347 Возвращает InA.Equals(InB, InTolerance)
```

<a id="sym-42015"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 351 · function

```
bool FSampleTrackBase::Equals(const FLinearColor & InA,const FLinearColor & InB,float InTolerance)
```

Возвращает результат InA.Equals с аргументами InB, InTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 351–354

```
353 Возвращает InA.Equals(InB, InTolerance)
```

<a id="sym-42016"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 357 · function

```
bool FSampleTrackBase::Equals(const FInstancedStruct & InA,const FInstancedStruct & InB,float InTolerance)
```

Возвращает результат InA.Identical с аргументами &InB, PPF_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 357–360

```
359 Возвращает InA.Identical(&InB, PPF_None)
```

<a id="sym-42017"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 363 · function

```
bool FSampleTrackBase::Equals(const TArray<bool> & InA,const TArray<bool> & InB,float InTolerance)
```

Границы Ctags · строки 363–366

```
365 Возвращает ArrayEquals<bool>(InA, InB, InTolerance)
```

<a id="sym-42018"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 369 · function

```
bool FSampleTrackBase::Equals(const TArray<int32> & InA,const TArray<int32> & InB,float InTolerance)
```

Границы Ctags · строки 369–372

```
371 Возвращает ArrayEquals<int32>(InA, InB, InTolerance)
```

<a id="sym-42019"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 375 · function

```
bool FSampleTrackBase::Equals(const TArray<uint32> & InA,const TArray<uint32> & InB,float InTolerance)
```

Границы Ctags · строки 375–378

```
377 Возвращает ArrayEquals<uint32>(InA, InB, InTolerance)
```

<a id="sym-42020"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 381 · function

```
bool FSampleTrackBase::Equals(const TArray<float> & InA,const TArray<float> & InB,float InTolerance)
```

Границы Ctags · строки 381–384

```
383 Возвращает ArrayEquals<float>(InA, InB, InTolerance)
```

<a id="sym-42021"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 387 · function

```
bool FSampleTrackBase::Equals(const TArray<FName> & InA,const TArray<FName> & InB,float InTolerance)
```

Границы Ctags · строки 387–390

```
389 Возвращает ArrayEquals<FName>(InA, InB, InTolerance)
```

<a id="sym-42022"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 393 · function

```
bool FSampleTrackBase::Equals(const TArray<FString> & InA,const TArray<FString> & InB,float InTolerance)
```

Границы Ctags · строки 393–396

```
395 Возвращает ArrayEquals<FString>(InA, InB, InTolerance)
```

<a id="sym-42023"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 399 · function

```
bool FSampleTrackBase::Equals(const TArray<FVector3f> & InA,const TArray<FVector3f> & InB,float InTolerance)
```

Границы Ctags · строки 399–402

```
401 Возвращает ArrayEquals<FVector3f>(InA, InB, InTolerance)
```

<a id="sym-42024"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 405 · function

```
bool FSampleTrackBase::Equals(const TArray<FQuat4f> & InA,const TArray<FQuat4f> & InB,float InTolerance)
```

Границы Ctags · строки 405–408

```
407 Возвращает ArrayEquals<FQuat4f>(InA, InB, InTolerance)
```

<a id="sym-42025"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 411 · function

```
bool FSampleTrackBase::Equals(const TArray<FTransform3f> & InA,const TArray<FTransform3f> & InB,float InTolerance)
```

Границы Ctags · строки 411–414

```
413 Возвращает ArrayEquals<FTransform3f>(InA, InB, InTolerance)
```

<a id="sym-42026"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 417 · function

```
bool FSampleTrackBase::Equals(const TArray<FLinearColor> & InA,const TArray<FLinearColor> & InB,float InTolerance)
```

Границы Ctags · строки 417–420

```
419 Возвращает ArrayEquals<FLinearColor>(InA, InB, InTolerance)
```

<a id="sym-42027"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 423 · function

```
bool FSampleTrackBase::Equals(const TArray<FRigElementKey> & InA,const TArray<FRigElementKey> & InB,float InTolerance)
```

Границы Ctags · строки 423–426

```
425 Возвращает ArrayEquals<FRigElementKey>(InA, InB, InTolerance)
```

<a id="sym-42028"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 429 · function

```
bool FSampleTrackBase::Equals(const TArray<FRigComponentKey> & InA,const TArray<FRigComponentKey> & InB,float InTolerance)
```

Границы Ctags · строки 429–432

```
431 Возвращает ArrayEquals<FRigComponentKey>(InA, InB, InTolerance)
```

<a id="sym-42029"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 435 · function

```
bool FSampleTrackBase::Equals(const TArray<FInstancedStruct> & InA,const TArray<FInstancedStruct> & InB,float InTolerance)
```

Границы Ctags · строки 435–438

```
437 Возвращает ArrayEquals<FInstancedStruct>(InA, InB, InTolerance)
```

<a id="sym-42030"></a>

## FSampleTrackBase::GetSingleValueHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 441 · function

```
uint32 FSampleTrackBase::GetSingleValueHash(const FInstancedStruct & InValue)
```

Границы Ctags · строки 441–454

```
443 Если (InValue.IsValid())
445   Объявляет — uint32 Hash = GetTypeHash(InValue.GetScriptStruct());
446   Объявляет — const int32 Size = InValue.GetScriptStruct()->GetStructureSize();
447   Цикл — for(int32 Index = 0; Index < Size; Index++)
449     Записывает в Hash значение HashCombine(Hash, GetTypeHash(InValue.GetMemory()[Index]))
451   Возвращает Hash
453 Возвращает 0
```

<a id="sym-42031"></a>

## FSampleTrackHost::FSampleTrackHost

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 19 · prototype

```
UE_API FSampleTrackHost::FSampleTrackHost()
```

[Разбор связанной реализации](symbols-0038.md#sym-37319)

<a id="sym-42032"></a>

## FSampleTrackHost::FSampleTrackHost

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 20 · prototype

```
UE_API FSampleTrackHost::FSampleTrackHost(const FSampleTrackHost & InOther)
```

[Разбор связанной реализации](symbols-0038.md#sym-37320)

<a id="sym-42033"></a>

## FSampleTrackHost::~FSampleTrackHost

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 21 · prototype

```
FSampleTrackHost::~FSampleTrackHost()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-42034"></a>

## FSampleTrackHost::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 23 · prototype

```
UE_API FSampleTrackHost & FSampleTrackHost::operator =(const FSampleTrackHost & InOther)
```

[Разбор связанной реализации](symbols-0038.md#sym-37321)

<a id="sym-42035"></a>

## FSampleTrackHost::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 25 · prototype

```
UE_API void FSampleTrackHost::Reset()
```

[Разбор связанной реализации](symbols-0038.md#sym-37322)

<a id="sym-42036"></a>

## FSampleTrackHost::Compact

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 26 · prototype

```
UE_API void FSampleTrackHost::Compact()
```

[Разбор связанной реализации](symbols-0038.md#sym-37323)

<a id="sym-42037"></a>

## FSampleTrackHost::Identical

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 29 · function

```
bool FSampleTrackHost::Identical(const FSampleTrackHost * Other,uint32 PortFlags) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-42038"></a>

## FSampleTrackHost::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 31 · prototype

```
UE_API bool FSampleTrackHost::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0038.md#sym-37324)

<a id="sym-42039"></a>

## FSampleTrackHost::GetContainer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 33 · prototype

```
UE_API const FSampleTrackContainer * FSampleTrackHost::GetContainer() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37325)

<a id="sym-42040"></a>

## FSampleTrackHost::GetContainer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 34 · prototype

```
UE_API FSampleTrackContainer * FSampleTrackHost::GetContainer()
```

[Разбор связанной реализации](symbols-0038.md#sym-37326)

<a id="sym-42041"></a>

## FSampleTrackHost::AddTimeSample

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 36 · prototype

```
UE_API int32 FSampleTrackHost::AddTimeSample(float InAbsoluteTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0038.md#sym-37327)

<a id="sym-42042"></a>

## FSampleTrackHost::AddTimeSampleFromDeltaTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 37 · prototype

```
UE_API int32 FSampleTrackHost::AddTimeSampleFromDeltaTime(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0038.md#sym-37328)

<a id="sym-42043"></a>

## FSampleTrackHost::GetNumTimes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 38 · prototype

```
UE_API int32 FSampleTrackHost::GetNumTimes() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37329)

<a id="sym-42044"></a>

## FSampleTrackHost::GetTimeRange

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 39 · prototype

```
UE_API FVector2f FSampleTrackHost::GetTimeRange() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37330)

<a id="sym-42045"></a>

## FSampleTrackHost::GetTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 40 · prototype

```
UE_API int32 FSampleTrackHost::GetTimeIndex(float InAbsoluteTime,FSampleTrackIndex & InOutTrackIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37331)

<a id="sym-42046"></a>

## FSampleTrackHost::GetAbsoluteTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 41 · prototype

```
UE_API float FSampleTrackHost::GetAbsoluteTime(int32 InTimeIndex,FSampleTrackIndex & InOutTrackIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37332)

<a id="sym-42047"></a>

## FSampleTrackHost::GetDeltaTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 42 · prototype

```
UE_API float FSampleTrackHost::GetDeltaTime(int32 InTimeIndex,FSampleTrackIndex & InOutTrackIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37333)

<a id="sym-42048"></a>

## FSampleTrackHost::GetAbsoluteTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 43 · prototype

```
UE_API float FSampleTrackHost::GetAbsoluteTime(int32 InTimeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37334)

<a id="sym-42049"></a>

## FSampleTrackHost::GetTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 44 · prototype

```
UE_API int32 FSampleTrackHost::GetTimeIndex(float InAbsoluteTime) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37335)

<a id="sym-42050"></a>

## FSampleTrackHost::GetDeltaTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 45 · prototype

```
UE_API float FSampleTrackHost::GetDeltaTime(int32 InTimeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37336)

<a id="sym-42051"></a>

## FSampleTrackHost::GetLastAbsoluteTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 46 · prototype

```
UE_API float FSampleTrackHost::GetLastAbsoluteTime() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37337)

<a id="sym-42052"></a>

## FSampleTrackHost::GetLastDeltaTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 47 · prototype

```
UE_API float FSampleTrackHost::GetLastDeltaTime() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37338)

<a id="sym-42053"></a>

## FSampleTrackContainer::FSampleTrackContainer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 68 · prototype

```
UE_API FSampleTrackContainer::FSampleTrackContainer()
```

[Разбор связанной реализации](symbols-0038.md#sym-37339)

<a id="sym-42054"></a>

## FSampleTrackContainer::~FSampleTrackContainer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 69 · prototype

```
UE_API FSampleTrackContainer::~FSampleTrackContainer()
```

[Разбор связанной реализации](symbols-0038.md#sym-37340)

<a id="sym-42055"></a>

## FSampleTrackContainer::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 71 · prototype

```
UE_API void FSampleTrackContainer::Reset()
```

[Разбор связанной реализации](symbols-0038.md#sym-37341)

<a id="sym-42056"></a>

## FSampleTrackContainer::Shrink

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 72 · prototype

```
UE_API void FSampleTrackContainer::Shrink()
```

[Разбор связанной реализации](symbols-0038.md#sym-37342)

<a id="sym-42057"></a>

## FSampleTrackContainer::Compact

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 73 · prototype

```
UE_API void FSampleTrackContainer::Compact(float InTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0038.md#sym-37343)

<a id="sym-42058"></a>

## FSampleTrackContainer::Reserve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 74 · prototype

```
UE_API void FSampleTrackContainer::Reserve(int32 InNum)
```

[Разбор связанной реализации](symbols-0038.md#sym-37344)

<a id="sym-42059"></a>

## FSampleTrackContainer::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 75 · prototype

```
UE_API bool FSampleTrackContainer::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0038.md#sym-37345)

<a id="sym-42060"></a>

## FSampleTrackContainer::SetForceToUseCompression

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 76 · prototype

```
UE_API void FSampleTrackContainer::SetForceToUseCompression(bool InForce=true)
```

[Разбор связанной реализации](symbols-0038.md#sym-37346)

<a id="sym-42061"></a>

## FSampleTrackContainer::AddTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 78 · prototype

```
UE_API TSharedPtr<FSampleTrackBase> FSampleTrackContainer::AddTrack(const FName & InName,FSampleTrackBase::ETrackType InTrackType,const UScriptStruct * InScriptStruct=nullptr)
```

[Разбор связанной реализации](symbols-0038.md#sym-37347)

<a id="sym-42062"></a>

## FSampleTrackContainer::FindOrAddTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 79 · prototype

```
UE_API TSharedPtr<FSampleTrackBase> FSampleTrackContainer::FindOrAddTrack(const FName & InName,FSampleTrackBase::ETrackType InTrackType,const UScriptStruct * InScriptStruct=nullptr)
```

[Разбор связанной реализации](symbols-0038.md#sym-37348)

<a id="sym-42063"></a>

## FSampleTrackContainer::AddTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 82 · function

```
TSharedPtr<FSampleTrack<T>> FSampleTrackContainer::AddTrack(const FName & InName,FSampleTrackBase::ETrackType InTrackType,const UScriptStruct * InScriptStruct=nullptr)
```

AST · строки 82–86

```
84 Вызывает check(FSampleTrack<T>().GetTrackType() == InTrackType)
85 Возвращает StaticCastSharedPtr<FSampleTrack<T>>(AddTrack(InName, InTrackType, InScriptStruct))
```

<a id="sym-42064"></a>

## FSampleTrackContainer::FindOrAddTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 89 · function

```
TSharedPtr<FSampleTrack<T>> FSampleTrackContainer::FindOrAddTrack(const FName & InName,FSampleTrackBase::ETrackType InTrackType,const UScriptStruct * InScriptStruct=nullptr)
```

AST · строки 89–93

```
91 Вызывает check(FSampleTrack<T>().GetTrackType() == InTrackType)
92 Возвращает StaticCastSharedPtr<FSampleTrack<T>>(FindOrAddTrack(InName, InTrackType, InScriptStruct))
```

<a id="sym-42065"></a>

## FSampleTrackContainer::AddBoolTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 95 · prototype

```
UE_API TSharedPtr<FSampleTrack<bool>> FSampleTrackContainer::AddBoolTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37349)

<a id="sym-42066"></a>

## FSampleTrackContainer::AddInt32Track

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 96 · prototype

```
UE_API TSharedPtr<FSampleTrack<int32>> FSampleTrackContainer::AddInt32Track(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37350)

<a id="sym-42067"></a>

## FSampleTrackContainer::AddUint32Track

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 97 · prototype

```
UE_API TSharedPtr<FSampleTrack<uint32>> FSampleTrackContainer::AddUint32Track(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37351)

<a id="sym-42068"></a>

## FSampleTrackContainer::AddFloatTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 98 · prototype

```
UE_API TSharedPtr<FSampleTrack<float>> FSampleTrackContainer::AddFloatTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37352)

<a id="sym-42069"></a>

## FSampleTrackContainer::AddNameTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 99 · prototype

```
UE_API TSharedPtr<FSampleTrack<FName>> FSampleTrackContainer::AddNameTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37353)

<a id="sym-42070"></a>

## FSampleTrackContainer::AddStringTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 100 · prototype

```
UE_API TSharedPtr<FSampleTrack<FString>> FSampleTrackContainer::AddStringTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37354)

<a id="sym-42071"></a>

## FSampleTrackContainer::AddVectorTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 101 · prototype

```
UE_API TSharedPtr<FSampleTrack<FVector3f>> FSampleTrackContainer::AddVectorTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37355)

<a id="sym-42072"></a>

## FSampleTrackContainer::AddQuatTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 102 · prototype

```
UE_API TSharedPtr<FSampleTrack<FQuat4f>> FSampleTrackContainer::AddQuatTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37356)

<a id="sym-42073"></a>

## FSampleTrackContainer::AddTransformTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 103 · prototype

```
UE_API TSharedPtr<FSampleTrack<FTransform3f>> FSampleTrackContainer::AddTransformTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37357)

<a id="sym-42074"></a>

## FSampleTrackContainer::AddLinearColorTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 104 · prototype

```
UE_API TSharedPtr<FSampleTrack<FLinearColor>> FSampleTrackContainer::AddLinearColorTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37358)

<a id="sym-42075"></a>

## FSampleTrackContainer::AddRigElementKeyTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 105 · prototype

```
UE_API TSharedPtr<FSampleTrack<FRigElementKey>> FSampleTrackContainer::AddRigElementKeyTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37359)

<a id="sym-42076"></a>

## FSampleTrackContainer::AddRigComponentKeyTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 106 · prototype

```
UE_API TSharedPtr<FSampleTrack<FRigComponentKey>> FSampleTrackContainer::AddRigComponentKeyTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37360)

<a id="sym-42077"></a>

## FSampleTrackContainer::AddStructTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 107 · prototype

```
UE_API TSharedPtr<FSampleTrack<FInstancedStruct>> FSampleTrackContainer::AddStructTrack(const FName & InName,const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0038.md#sym-37361)

<a id="sym-42078"></a>

## FSampleTrackContainer::AddBoolArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 108 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<bool>>> FSampleTrackContainer::AddBoolArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37362)

<a id="sym-42079"></a>

## FSampleTrackContainer::AddInt32ArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 109 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<int32>>> FSampleTrackContainer::AddInt32ArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37363)

<a id="sym-42080"></a>

## FSampleTrackContainer::AddUint32ArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 110 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<uint32>>> FSampleTrackContainer::AddUint32ArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37364)

<a id="sym-42081"></a>

## FSampleTrackContainer::AddFloatArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 111 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<float>>> FSampleTrackContainer::AddFloatArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37365)

<a id="sym-42082"></a>

## FSampleTrackContainer::AddNameArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 112 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<FName>>> FSampleTrackContainer::AddNameArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37366)

<a id="sym-42083"></a>

## FSampleTrackContainer::AddStringArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 113 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<FString>>> FSampleTrackContainer::AddStringArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37367)

<a id="sym-42084"></a>

## FSampleTrackContainer::AddVectorArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 114 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<FVector3f>>> FSampleTrackContainer::AddVectorArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37368)

<a id="sym-42085"></a>

## FSampleTrackContainer::AddQuatArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 115 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<FQuat4f>>> FSampleTrackContainer::AddQuatArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37369)

<a id="sym-42086"></a>

## FSampleTrackContainer::AddTransformArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 116 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<FTransform3f>>> FSampleTrackContainer::AddTransformArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37370)

<a id="sym-42087"></a>

## FSampleTrackContainer::AddLinearColorArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 117 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<FLinearColor>>> FSampleTrackContainer::AddLinearColorArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37371)

<a id="sym-42088"></a>

## FSampleTrackContainer::AddRigElementKeyArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 118 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<FRigElementKey>>> FSampleTrackContainer::AddRigElementKeyArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37372)

<a id="sym-42089"></a>

## FSampleTrackContainer::AddRigComponentKeyArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 119 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<FRigComponentKey>>> FSampleTrackContainer::AddRigComponentKeyArrayTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37373)

<a id="sym-42090"></a>

## FSampleTrackContainer::AddStructArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 120 · prototype

```
UE_API TSharedPtr<FSampleTrack<TArray<FInstancedStruct>>> FSampleTrackContainer::AddStructArrayTrack(const FName & InName,const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0038.md#sym-37374)

<a id="sym-42091"></a>

## FSampleTrackContainer::NumTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 122 · function

```
int32 FSampleTrackContainer::NumTracks() const
```

Возвращает результат Tracks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Tracks.Num()
```

<a id="sym-42092"></a>

## FSampleTrackContainer::GetNumTimes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 127 · prototype

```
UE_API int32 FSampleTrackContainer::GetNumTimes() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37376)

<a id="sym-42093"></a>

## FSampleTrackContainer::GetTimeRange

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 128 · prototype

```
UE_API FVector2f FSampleTrackContainer::GetTimeRange() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37375)

<a id="sym-42094"></a>

## FSampleTrackContainer::GetTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 129 · prototype

```
UE_API int32 FSampleTrackContainer::GetTimeIndex(float InAbsoluteTime,FSampleTrackIndex & InOutTrackIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37383)

<a id="sym-42095"></a>

## FSampleTrackContainer::GetTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 130 · prototype

```
UE_API int32 FSampleTrackContainer::GetTimeIndex(float InAbsoluteTime) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37384)

<a id="sym-42096"></a>

## FSampleTrackContainer::GetAbsoluteTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 131 · prototype

```
UE_API float FSampleTrackContainer::GetAbsoluteTime(int32 InTimeIndex,FSampleTrackIndex & InOutTrackIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37377)

<a id="sym-42097"></a>

## FSampleTrackContainer::GetDeltaTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 132 · prototype

```
UE_API float FSampleTrackContainer::GetDeltaTime(int32 InTimeIndex,FSampleTrackIndex & InOutTrackIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37378)

<a id="sym-42098"></a>

## FSampleTrackContainer::GetAbsoluteTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 133 · prototype

```
UE_API float FSampleTrackContainer::GetAbsoluteTime(int32 InTimeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37379)

<a id="sym-42099"></a>

## FSampleTrackContainer::GetDeltaTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 134 · prototype

```
UE_API float FSampleTrackContainer::GetDeltaTime(int32 InTimeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37380)

<a id="sym-42100"></a>

## FSampleTrackContainer::GetLastAbsoluteTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 135 · prototype

```
UE_API float FSampleTrackContainer::GetLastAbsoluteTime() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37381)

<a id="sym-42101"></a>

## FSampleTrackContainer::GetLastDeltaTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 136 · prototype

```
UE_API float FSampleTrackContainer::GetLastDeltaTime() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37382)

<a id="sym-42102"></a>

## FSampleTrackContainer::GetTrackIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 138 · prototype

```
UE_API int32 FSampleTrackContainer::GetTrackIndex(const FName & InName) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37385)

<a id="sym-42103"></a>

## FSampleTrackContainer::GetTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 139 · prototype

```
UE_API TSharedPtr<const FSampleTrackBase> FSampleTrackContainer::GetTrack(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37386)

<a id="sym-42104"></a>

## FSampleTrackContainer::GetTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 140 · prototype

```
UE_API TSharedPtr<FSampleTrackBase> FSampleTrackContainer::GetTrack(int32 InIndex)
```

[Разбор связанной реализации](symbols-0038.md#sym-37387)

<a id="sym-42105"></a>

## FSampleTrackContainer::FindTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 141 · prototype

```
UE_API TSharedPtr<const FSampleTrackBase> FSampleTrackContainer::FindTrack(const FName & InName) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37388)

<a id="sym-42106"></a>

## FSampleTrackContainer::FindTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 142 · prototype

```
UE_API TSharedPtr<FSampleTrackBase> FSampleTrackContainer::FindTrack(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37389)

<a id="sym-42107"></a>

## FSampleTrackContainer::GetTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 145 · function

```
TSharedPtr<const FSampleTrack<T>> FSampleTrackContainer::GetTrack(int32 InIndex) const
```

AST · строки 145–153

```
147 Объявляет — const TSharedPtr<const FSampleTrackBase> Track = GetTrack(InIndex);
148 Ветка препроцессора — #if WITH_EDITOR
149   Объявляет — static const FSampleTrack<T> TypeTestTrack;
150   Вызывает check(TypeTestTrack.GetTrackType() == Track->GetTrackType())
152 Возвращает StaticCastSharedPtr<const FSampleTrack<T>, const FSampleTrackBase>(Track)
```

<a id="sym-42108"></a>

## FSampleTrackContainer::GetTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 156 · function

```
TSharedPtr<FSampleTrack<T>> FSampleTrackContainer::GetTrack(int32 InIndex)
```

AST · строки 156–164

```
158 Объявляет — const TSharedPtr<FSampleTrackBase> Track = GetTrack(InIndex);
159 Ветка препроцессора — #if WITH_EDITOR
160   Объявляет — static const FSampleTrack<T> TypeTestTrack;
161   Вызывает check(TypeTestTrack.GetTrackType() == Track->GetTrackType())
163 Возвращает StaticCastSharedPtr<FSampleTrack<T>, FSampleTrackBase>(Track)
```

<a id="sym-42109"></a>

## FSampleTrackContainer::GetArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 167 · function

```
TSharedPtr<const FSampleTrack<TArray<T>>> FSampleTrackContainer::GetArrayTrack(int32 InIndex) const
```

AST · строки 167–170

```
169 Возвращает GetTrack<TArray<T>>(InIndex)
```

<a id="sym-42110"></a>

## FSampleTrackContainer::GetArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 173 · function

```
TSharedPtr<FSampleTrack<TArray<T>>> FSampleTrackContainer::GetArrayTrack(int32 InIndex)
```

AST · строки 173–176

```
175 Возвращает GetTrack<TArray<T>>(InIndex)
```

<a id="sym-42111"></a>

## FSampleTrackContainer::GetStructTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 178 · function

```
TSharedPtr<const FSampleTrack<FInstancedStruct>> FSampleTrackContainer::GetStructTrack(int32 InIndex) const
```

AST · строки 178–181

```
180 Возвращает GetTrack<FInstancedStruct>(InIndex)
```

<a id="sym-42112"></a>

## FSampleTrackContainer::GetStructTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 183 · function

```
TSharedPtr<FSampleTrack<FInstancedStruct>> FSampleTrackContainer::GetStructTrack(int32 InIndex)
```

AST · строки 183–186

```
185 Возвращает GetTrack<FInstancedStruct>(InIndex)
```

<a id="sym-42113"></a>

## FSampleTrackContainer::GetStructArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 188 · function

```
TSharedPtr<const FSampleTrack<TArray<FInstancedStruct>>> FSampleTrackContainer::GetStructArrayTrack(int32 InIndex) const
```

AST · строки 188–191

```
190 Возвращает GetArrayTrack<FInstancedStruct>(InIndex)
```

<a id="sym-42114"></a>

## FSampleTrackContainer::GetStructArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 193 · function

```
TSharedPtr<FSampleTrack<TArray<FInstancedStruct>>> FSampleTrackContainer::GetStructArrayTrack(int32 InIndex)
```

AST · строки 193–196

```
195 Возвращает GetArrayTrack<FInstancedStruct>(InIndex)
```

<a id="sym-42115"></a>

## FSampleTrackContainer::FindTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 199 · function

```
TSharedPtr<const FSampleTrack<T>> FSampleTrackContainer::FindTrack(const FName & InName) const
```

AST · строки 199–207

```
201 Объявляет — const int32 Index = GetTrackIndex(InName);
202 Если (Tracks.IsValidIndex(Index))
204   Возвращает GetTrack<T>(Index)
206 Возвращает nullptr
```

<a id="sym-42116"></a>

## FSampleTrackContainer::FindTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 210 · function

```
TSharedPtr<FSampleTrack<T>> FSampleTrackContainer::FindTrack(const FName & InName)
```

AST · строки 210–218

```
212 Объявляет — const int32 Index = GetTrackIndex(InName);
213 Если (Tracks.IsValidIndex(Index))
215   Возвращает GetTrack<T>(Index)
217 Возвращает nullptr
```

<a id="sym-42117"></a>

## FSampleTrackContainer::FindArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 221 · function

```
TSharedPtr<const FSampleTrack<TArray<T>>> FSampleTrackContainer::FindArrayTrack(const FName & InName) const
```

AST · строки 221–224

```
223 Возвращает FindTrack<TArray<T>>(InName)
```

<a id="sym-42118"></a>

## FSampleTrackContainer::FindArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 227 · function

```
TSharedPtr<FSampleTrack<TArray<T>>> FSampleTrackContainer::FindArrayTrack(const FName & InName)
```

AST · строки 227–230

```
229 Возвращает FindTrack<TArray<T>>(InName)
```

<a id="sym-42119"></a>

## FSampleTrackContainer::FindStructTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 232 · function

```
TSharedPtr<const FSampleTrack<FInstancedStruct>> FSampleTrackContainer::FindStructTrack(const FName & InName) const
```

AST · строки 232–235

```
234 Возвращает FindTrack<FInstancedStruct>(InName)
```

<a id="sym-42120"></a>

## FSampleTrackContainer::FindStructTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 237 · function

```
TSharedPtr<FSampleTrack<FInstancedStruct>> FSampleTrackContainer::FindStructTrack(const FName & InName)
```

AST · строки 237–240

```
239 Возвращает FindTrack<FInstancedStruct>(InName)
```

<a id="sym-42121"></a>

## FSampleTrackContainer::FindStructArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 242 · function

```
TSharedPtr<const FSampleTrack<TArray<FInstancedStruct>>> FSampleTrackContainer::FindStructArrayTrack(const FName & InName) const
```

AST · строки 242–245

```
244 Возвращает FindArrayTrack<FInstancedStruct>(InName)
```

<a id="sym-42122"></a>

## FSampleTrackContainer::FindStructArrayTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 247 · function

```
TSharedPtr<FSampleTrack<TArray<FInstancedStruct>>> FSampleTrackContainer::FindStructArrayTrack(const FName & InName)
```

AST · строки 247–250

```
249 Возвращает FindArrayTrack<FInstancedStruct>(InName)
```

<a id="sym-42123"></a>

## FSampleTrackContainer::AddTimeSample

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 252 · prototype

```
UE_API int32 FSampleTrackContainer::AddTimeSample(float InAbsoluteTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0038.md#sym-37406)

<a id="sym-42124"></a>

## FSampleTrackContainer::AddTimeSampleFromDeltaTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 253 · prototype

```
UE_API int32 FSampleTrackContainer::AddTimeSampleFromDeltaTime(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0038.md#sym-37407)

<a id="sym-42125"></a>

## FSampleTrackContainer::IsEditable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 257 · prototype

```
UE_API bool FSampleTrackContainer::IsEditable() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37408)

Комментарий исходника

```
returns true if all tracks are complete / singleton tracks
without references and without atlases
```

<a id="sym-42126"></a>

## FSampleTrackContainer::MakeEditable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 260 · prototype

```
UE_API bool FSampleTrackContainer::MakeEditable()
```

[Разбор связанной реализации](symbols-0038.md#sym-37409)

Комментарий исходника

```
makes this container editable, essentially the opposite of making it compact
```

<a id="sym-42127"></a>

## FSampleTrackContainer::AddTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 264 · prototype

```
UE_API void FSampleTrackContainer::AddTrack(TSharedPtr<FSampleTrackBase> InTrack,bool bCreateChildTracks=true)
```

[Разбор связанной реализации](symbols-0038.md#sym-37390)

<a id="sym-42128"></a>

## FSampleTrackContainer::MakeTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 265 · prototype

```
UE_API TSharedPtr<FSampleTrackBase> FSampleTrackContainer::MakeTrack(FSampleTrackBase::ETrackType InTrackType)
```

[Разбор связанной реализации](symbols-0038.md#sym-37391)

<a id="sym-42129"></a>

## FSampleTrackContainer::RemoveInvalidTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 270 · prototype

```
UE_API void FSampleTrackContainer::RemoveInvalidTracks(bool bUpdateNameToIndexMap=true)
```

[Разбор связанной реализации](symbols-0038.md#sym-37392)

Комментарий исходника

```
removes all tracks with no data in them or nullptr tracks
```

<a id="sym-42130"></a>

## FSampleTrackContainer::RemoveRedundantTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 273 · prototype

```
UE_API void FSampleTrackContainer::RemoveRedundantTracks(bool bUpdateNameToIndexMap=true,float InTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0038.md#sym-37394)

Комментарий исходника

```
combines tracks that have the exact same data in them
```

<a id="sym-42131"></a>

## FSampleTrackContainer::MergeTypedTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 277 · prototype

```
UE_API void FSampleTrackContainer::MergeTypedTracks(bool bUpdateNameToIndexMap=true,float InTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0038.md#sym-37396)

Комментарий исходника

```
combines tracks of the same type into a single, longer track and
spawns tracks referencing the larger one's sections
```

<a id="sym-42132"></a>

## FSampleTrackContainer::EnableTrackAtlas

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 282 · prototype

```
UE_API void FSampleTrackContainer::EnableTrackAtlas(float InTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0038.md#sym-37401)

Комментарий исходника

```
introduces a memory optimization to all tracks where necessary, by
which the value storage is moved to a unique store and an atlas index
array is stored (per sample index) to look up the unique value per sample.
```

<a id="sym-42133"></a>

## FSampleTrackContainer::ConvertTracksToComplete

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 288 · prototype

```
UE_API void FSampleTrackContainer::ConvertTracksToComplete()
```

[Разбор связанной реализации](symbols-0038.md#sym-37402)

Комментарий исходника

```
Analyses the memory footprint of a sample track (just complete values vs time indices + values)
and converts the track back to a complete representation for memory efficiency
```

<a id="sym-42134"></a>

## FSampleTrackContainer::ConvertTracksToSampled

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 293 · prototype

```
UE_API void FSampleTrackContainer::ConvertTracksToSampled(float InTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0038.md#sym-37403)

Комментарий исходника

```
After a track has been made editable - we can convert it back to sampled to save memory.
```

<a id="sym-42135"></a>

## FSampleTrackContainer::UpdateTrackIndices

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 300 · prototype

```
UE_API void FSampleTrackContainer::UpdateTrackIndices(const TArray<int32> & InNewTrackIndices)
```

[Разбор связанной реализации](symbols-0038.md#sym-37404)

Комментарий исходника

```
Updates referenced and child track indices given a list providing the new index for each track
```

<a id="sym-42136"></a>

## FSampleTrackContainer::UpdateNameToIndexMap

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackContainer.h, строка 303 · prototype

```
UE_API void FSampleTrackContainer::UpdateNameToIndexMap()
```

[Разбор связанной реализации](symbols-0038.md#sym-37405)

Комментарий исходника

```
Updates the name lookup after larger changes within the container
```

<a id="sym-42137"></a>

## RigUnit_AnimAttribute::GetAnimAttributeValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 63 · function

```
T * RigUnit_AnimAttribute::GetAnimAttributeValue(bool bAddIfNotFound,const FControlRigExecuteContext & Context,const FName & Name,const FName & BoneName,FName & CachedBoneName,int32 & CachedBoneIndex)
```

AST · строки 63–128

```
71 Если (Name.IsNone())
73   Возвращает nullptr
76 Если (!Context.UnitContext.AnimAttributeContainer)
78   Возвращает nullptr
81 Объявляет — const USkeletalMeshComponent* OwningComponent = Cast<USkeletalMeshComponent>(Context.GetOwningComponent());
82 Если (!OwningComponent)
84   Если (const UControlRigComponent* ControlRigComponent = Cast<UControlRigComponent>(Context.GetOwningComponent()))
86     Если (ControlRigComponent->MappedElements.Num() > 0)
88       Записывает в OwningComponent значение Cast<USkeletalMeshComponent>(ControlRigComponent->MappedElements[0].SceneComponent)
93 Если (!OwningComponent || !OwningComponent->GetSkeletalMeshAsset())
96   Возвращает nullptr
99 Если (BoneName == NAME_None)
102   Записывает в CachedBoneIndex значение 0
104 Иначе
107   Если (CachedBoneName != BoneName)
109     Записывает в CachedBoneIndex значение OwningComponent->GetSkeletalMeshAsset()->GetRefSkeleton().FindBoneIndex(BoneName)
113 Записывает в CachedBoneName значение BoneName
115 Если (CachedBoneIndex != INDEX_NONE)
117   Объявляет — const UE::Anim::FAttributeId Id = {Name, FCompactPoseBoneIndex(CachedBoneIndex)} ;
118   Объявляет — typename TAnimAttributeType<T>::Type* Attribute = bAddIfNotFound ? Context.UnitContext.AnimAttributeContainer->FindOrAdd<typename TAnimAttributeType<T>::Type>(Id) : Context.UnitContext.AnimAttributeContainer->Find<typename TAnimAttributeType<T>::Type>(Id);
121   Если (Attribute)
123     Возвращает &Attribute->Value
127 Возвращает nullptr
```

<a id="sym-42138"></a>

## FRigDispatch_AnimAttributeBase::RegisterDependencyTypes_NoLock

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 144 · prototype

```
UE_API void FRigDispatch_AnimAttributeBase::RegisterDependencyTypes_NoLock(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37415)

<a id="sym-42139"></a>

## FRigDispatch_AnimAttributeBase::GetNodeTitle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 147 · prototype

```
UE_API FString FRigDispatch_AnimAttributeBase::GetNodeTitle(const FRigVMTemplateTypeMap & InTypes) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37416)

<a id="sym-42140"></a>

## FRigDispatch_AnimAttributeBase::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 150 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_AnimAttributeBase::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37417)

<a id="sym-42141"></a>

## FRigDispatch_AnimAttributeBase::IsSet

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 151 · function

```
bool FRigDispatch_AnimAttributeBase::IsSet() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-42142"></a>

## FRigDispatch_AnimAttributeBase::GetArgumentTooltip

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 154 · prototype

```
UE_API FText FRigDispatch_AnimAttributeBase::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37418)

<a id="sym-42143"></a>

## FRigDispatch_AnimAttributeBase::IsTypeSupported

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 158 · prototype

```
UE_API bool FRigDispatch_AnimAttributeBase::IsTypeSupported(const TRigVMTypeIndex & InTypeIndex,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37410)

<a id="sym-42144"></a>

## FRigDispatch_AnimAttributeBase::GetValueTypeCategory

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 159 · prototype

```
UE_API const TArray<FRigVMTemplateArgument::ETypeCategory> & FRigDispatch_AnimAttributeBase::GetValueTypeCategory()
```

[Разбор связанной реализации](symbols-0038.md#sym-37411)

<a id="sym-42145"></a>

## FRigDispatch_GetAnimAttribute::FRigDispatch_GetAnimAttribute

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 197 · function

```
FRigDispatch_GetAnimAttribute::FRigDispatch_GetAnimAttribute()
```

AST · строки 197–200

```
199 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-42146"></a>

## FRigDispatch_GetAnimAttribute::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 202 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_GetAnimAttribute::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37419)

<a id="sym-42147"></a>

## FRigDispatch_GetAnimAttribute::OnNewArgumentType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 203 · prototype

```
UE_API FRigVMTemplateTypeMap FRigDispatch_GetAnimAttribute::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37422)

<a id="sym-42148"></a>

## FRigDispatch_GetAnimAttribute::GetDispatchFunctionImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 207 · prototype

```
UE_API FRigVMFunctionPtr FRigDispatch_GetAnimAttribute::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37423)

<a id="sym-42149"></a>

## FRigDispatch_GetAnimAttribute::CheckArgumentTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 211 · function

```
bool FRigDispatch_GetAnimAttribute::CheckArgumentTypes(FRigVMMemoryHandleArray Handles) const
```

AST · строки 211–220

```
213 Возвращает CheckArgumentType(Handles[NameArgIndex].IsType<FName>(), NameArgName) && CheckArgumentType(Handles[BoneNameArgIndex].IsType<FName>(), BoneNameArgName) && CheckArgumentType(Handles[CachedBoneNameArgIndex].IsType<FName>(true), CachedBoneNameArgName) && CheckArgumentType(Handles[CachedBoneIndexArgIndex].IsType<int32>(true), CachedBoneIndexArgName) && CheckArgumentType(Handles[DefaultArgIndex].IsType<ValueType>(), DefaultArgName) && CheckArgumentType(Handles[ValueArgIndex].IsType<ValueType>(), ValueArgName) && CheckArgumentType(Handles[FoundArgIndex].IsType<bool>(), FoundArgName)
```

<a id="sym-42150"></a>

## FRigDispatch_GetAnimAttribute::CheckArgumentTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 222 · function

```
bool FRigDispatch_GetAnimAttribute::CheckArgumentTypes(FRigVMMemoryHandleArray Handles) const
```

AST · строки 222–229

```
224 Возвращает CheckArgumentType(Handles[NameArgIndex].IsType<FName>(), NameArgName) && CheckArgumentType(Handles[BoneNameArgIndex].IsType<FName>(), BoneNameArgName) && CheckArgumentType(Handles[CachedBoneNameArgIndex].IsType<FName>(true), CachedBoneNameArgName) && CheckArgumentType(Handles[CachedBoneIndexArgIndex].IsType<int32>(true), CachedBoneIndexArgName) && CheckArgumentType(Handles[FoundArgIndex].IsType<bool>(), FoundArgName)
```

<a id="sym-42151"></a>

## FRigDispatch_GetAnimAttribute::GetAnimAttributeDispatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 234 · function

```
void FRigDispatch_GetAnimAttribute::GetAnimAttributeDispatch(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 234–261

```
236 Объявляет — const FRigDispatch_GetAnimAttribute* Factory = static_cast<const FRigDispatch_GetAnimAttribute*>(InContext.Factory);
238 Ветка препроцессора — #if WITH_EDITOR
239   Если (!Factory->CheckArgumentTypes<ValueType>(Handles))
241     Завершает вызов без значения
246 Объявляет — const FName& Name = *(const FName*)Handles[Factory->NameArgIndex].GetInputData();
247 Объявляет — const FName& BoneName = *(const FName*)Handles[Factory->BoneNameArgIndex].GetInputData();
248 Объявляет — const ValueType& Default = *(const ValueType*)Handles[Factory->DefaultArgIndex].GetInputData();
250 Объявляет — ValueType& Value = *(ValueType*)Handles[Factory->ValueArgIndex].GetOutputData();
251 Объявляет — bool& Found = *(bool*)Handles[Factory->FoundArgIndex].GetOutputData();
253 Объявляет — FName& CachedBoneName = *(FName*)Handles[Factory->CachedBoneNameArgIndex].GetPrivateData(InContext.GetSlice().GetIndex());
254 Объявляет — int32& CachedBoneIndex = *(int32*)Handles[Factory->CachedBoneIndexArgIndex].GetPrivateData(InContext.GetSlice().GetIndex());
257 Объявляет — const FControlRigExecuteContext& Context = InContext.GetPublicDataSafe<FControlRigExecuteContext>();
258 Объявляет — const ValueType* ValuePtr = RigUnit_AnimAttribute::GetAnimAttributeValue<ValueType>(false, Context, Name, BoneName, CachedBoneName, CachedBoneIndex);
259 Записывает в Found значение ValuePtr ? true : false
260 Записывает в Value значение ValuePtr ? *ValuePtr : Default
```

<a id="sym-42152"></a>

## FRigDispatch_GetAnimAttribute::GetAnimAttributeDispatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 264 · prototype

```
UE_API void FRigDispatch_GetAnimAttribute::GetAnimAttributeDispatch(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

[Разбор связанной реализации](symbols-0038.md#sym-37413)

Комментарий исходника

```
dispatch function for user/dev defined types
```

<a id="sym-42153"></a>

## FRigDispatch_SetAnimAttribute::FRigDispatch_SetAnimAttribute

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 276 · function

```
FRigDispatch_SetAnimAttribute::FRigDispatch_SetAnimAttribute()
```

AST · строки 276–279

```
278 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-42154"></a>

## FRigDispatch_SetAnimAttribute::IsSet

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 281 · function

```
bool FRigDispatch_SetAnimAttribute::IsSet() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–281

```
281 Возвращает true
```

<a id="sym-42155"></a>

## FRigDispatch_SetAnimAttribute::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 282 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_SetAnimAttribute::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37424)

<a id="sym-42156"></a>

## FRigDispatch_SetAnimAttribute::GetExecuteArguments_Impl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 283 · prototype

```
UE_API const TArray<FRigVMExecuteArgument> & FRigDispatch_SetAnimAttribute::GetExecuteArguments_Impl(const FRigVMDispatchContext & InContext) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37426)

<a id="sym-42157"></a>

## FRigDispatch_SetAnimAttribute::OnNewArgumentType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 284 · prototype

```
UE_API FRigVMTemplateTypeMap FRigDispatch_SetAnimAttribute::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37427)

<a id="sym-42158"></a>

## FRigDispatch_SetAnimAttribute::GetDispatchFunctionImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 287 · prototype

```
UE_API FRigVMFunctionPtr FRigDispatch_SetAnimAttribute::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37428)

<a id="sym-42159"></a>

## FRigDispatch_SetAnimAttribute::CheckArgumentTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 291 · function

```
bool FRigDispatch_SetAnimAttribute::CheckArgumentTypes(FRigVMMemoryHandleArray Handles) const
```

AST · строки 291–299

```
293 Возвращает CheckArgumentType(Handles[NameArgIndex].IsType<FName>(), NameArgName) && CheckArgumentType(Handles[BoneNameArgIndex].IsType<FName>(), BoneNameArgName) && CheckArgumentType(Handles[CachedBoneNameArgIndex].IsType<FName>(true), CachedBoneNameArgName) && CheckArgumentType(Handles[CachedBoneIndexArgIndex].IsType<int32>(true), CachedBoneIndexArgName) && CheckArgumentType(Handles[ValueArgIndex].IsType<ValueType>(), ValueArgName) && CheckArgumentType(Handles[SuccessArgIndex].IsType<bool>(), FoundArgName)
```

<a id="sym-42160"></a>

## FRigDispatch_SetAnimAttribute::CheckArgumentTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 301 · function

```
bool FRigDispatch_SetAnimAttribute::CheckArgumentTypes(FRigVMMemoryHandleArray Handles) const
```

AST · строки 301–308

```
303 Возвращает CheckArgumentType(Handles[NameArgIndex].IsType<FName>(), NameArgName) && CheckArgumentType(Handles[BoneNameArgIndex].IsType<FName>(), BoneNameArgName) && CheckArgumentType(Handles[CachedBoneNameArgIndex].IsType<FName>(true), CachedBoneNameArgName) && CheckArgumentType(Handles[CachedBoneIndexArgIndex].IsType<int32>(true), CachedBoneIndexArgName) && CheckArgumentType(Handles[SuccessArgIndex].IsType<bool>(), FoundArgName)
```

<a id="sym-42161"></a>

## FRigDispatch_SetAnimAttribute::SetAnimAttributeDispatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 313 · function

```
void FRigDispatch_SetAnimAttribute::SetAnimAttributeDispatch(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 313–343

```
315 Объявляет — const FRigDispatch_SetAnimAttribute* Factory = static_cast<const FRigDispatch_SetAnimAttribute*>(InContext.Factory);
317 Ветка препроцессора — #if WITH_EDITOR
318   Если (!Factory->CheckArgumentTypes<ValueType>(Handles))
320     Завершает вызов без значения
325 Объявляет — const FName& Name = *(const FName*)Handles[Factory->NameArgIndex].GetInputData();
326 Объявляет — const FName& BoneName = *(const FName*)Handles[Factory->BoneNameArgIndex].GetInputData();
327 Объявляет — const ValueType& Value = *(ValueType*)Handles[Factory->ValueArgIndex].GetInputData();
329 Объявляет — bool& Success = *(bool*)Handles[Factory->SuccessArgIndex].GetOutputData();
330 Записывает в Success значение false
332 Объявляет — FName& CachedBoneName = *(FName*)Handles[Factory->CachedBoneNameArgIndex].GetPrivateData(InContext.GetSlice().GetIndex());
333 Объявляет — int32& CachedBoneIndex = *(int32*)Handles[Factory->CachedBoneIndexArgIndex].GetPrivateData(InContext.GetSlice().GetIndex());
336 Объявляет — const FControlRigExecuteContext& Context = InContext.GetPublicDataSafe<FControlRigExecuteContext>();
337 Объявляет — ValueType* ValuePtr = RigUnit_AnimAttribute::GetAnimAttributeValue<ValueType>(true, Context, Name, BoneName, CachedBoneName, CachedBoneIndex);
338 Если (ValuePtr)
340   Записывает в Success значение true
341   Записывает в *ValuePtr значение Value
```

<a id="sym-42162"></a>

## FRigDispatch_SetAnimAttribute::SetAnimAttributeDispatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Animation/RigUnit_AnimAttribute.h, строка 346 · prototype

```
UE_API void FRigDispatch_SetAnimAttribute::SetAnimAttributeDispatch(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

[Разбор связанной реализации](symbols-0038.md#sym-37414)

Комментарий исходника

```
dispatch function for user/dev defined types
```

<a id="sym-42163"></a>

## FRigUnit_SphereTrace_WorkData::FRigUnit_SphereTrace_WorkData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 16 · function

```
FRigUnit_SphereTrace_WorkData::FRigUnit_SphereTrace_WorkData()
```

AST · строки 16–22

```
17 Инициализирует — : Hash(INDEX_NONE) , bHit(false) , HitLocation(EForceInit::ForceInitToZero) , HitNormal(FVector::UpVector)
21 Пустое тело функции.
```

<a id="sym-42164"></a>

## FRigUnit_SphereTrace_WorkData::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 24 · function

```
void FRigUnit_SphereTrace_WorkData::Reset()
```

Выполняет присваивание Hash из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в Hash значение INDEX_NONE
```

<a id="sym-42165"></a>

## FRigUnit_SphereTraceWorld::FRigUnit_SphereTraceWorld

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 50 · function

```
FRigUnit_SphereTraceWorld::FRigUnit_SphereTraceWorld()
```

AST · строки 50–60

```
51 Инициализирует — : Start(EForceInit::ForceInitToZero) , End(EForceInit::ForceInitToZero) , Channel(ECC_Visibility) , Radius(5.f) , bHit(false) , HitLocation(EForceInit::ForceInitToZero) , HitNormal(FVector::UpVector)
58 Пустое тело функции.
```

<a id="sym-42166"></a>

## FRigUnit_SphereTraceWorld::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 62 · prototype

```
FRigUnit_SphereTraceWorld::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42167"></a>

## FRigUnit_SphereTraceWorld::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 97 · prototype

```
FRigUnit_SphereTraceWorld::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42168"></a>

## FRigUnit_SphereTraceByTraceChannel::FRigUnit_SphereTraceByTraceChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 110 · function

```
FRigUnit_SphereTraceByTraceChannel::FRigUnit_SphereTraceByTraceChannel()
```

AST · строки 110–120

```
111 Инициализирует — : Start(EForceInit::ForceInitToZero) , End(EForceInit::ForceInitToZero) , TraceChannel(TraceTypeQuery1) , Radius(5.f) , bHit(false) , HitLocation(EForceInit::ForceInitToZero) , HitNormal(FVector::UpVector)
118 Пустое тело функции.
```

<a id="sym-42169"></a>

## FRigUnit_SphereTraceByTraceChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 122 · prototype

```
FRigUnit_SphereTraceByTraceChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42170"></a>

## FRigUnit_LineTraceByTraceChannel::FRigUnit_LineTraceByTraceChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 167 · function

```
FRigUnit_LineTraceByTraceChannel::FRigUnit_LineTraceByTraceChannel()
```

AST · строки 167–176

```
168 Инициализирует — : Start(EForceInit::ForceInitToZero) , End(EForceInit::ForceInitToZero) , TraceChannel(TraceTypeQuery1) , bHit(false) , HitLocation(EForceInit::ForceInitToZero) , HitNormal(FVector::UpVector)
174 Пустое тело функции.
```

<a id="sym-42171"></a>

## FRigUnit_LineTraceByTraceChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 178 · prototype

```
FRigUnit_LineTraceByTraceChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42172"></a>

## FRigUnit_SphereTraceByObjectTypes::FRigUnit_SphereTraceByObjectTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 219 · function

```
FRigUnit_SphereTraceByObjectTypes::FRigUnit_SphereTraceByObjectTypes()
```

AST · строки 219–229

```
220 Инициализирует — : Start(EForceInit::ForceInitToZero) , End(EForceInit::ForceInitToZero) , ObjectTypes() , Radius(5.f) , bHit(false) , HitLocation(EForceInit::ForceInitToZero) , HitNormal(FVector::UpVector)
227 Пустое тело функции.
```

<a id="sym-42173"></a>

## FRigUnit_SphereTraceByObjectTypes::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 231 · prototype

```
FRigUnit_SphereTraceByObjectTypes::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42174"></a>

## FRigUnit_LineTraceByObjectTypes::FRigUnit_LineTraceByObjectTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 276 · function

```
FRigUnit_LineTraceByObjectTypes::FRigUnit_LineTraceByObjectTypes()
```

AST · строки 276–285

```
277 Инициализирует — : Start(EForceInit::ForceInitToZero) , End(EForceInit::ForceInitToZero) , ObjectTypes() , bHit(false) , HitLocation(EForceInit::ForceInitToZero) , HitNormal(FVector::UpVector)
283 Пустое тело функции.
```

<a id="sym-42175"></a>

## FRigUnit_LineTraceByObjectTypes::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 287 · prototype

```
FRigUnit_LineTraceByObjectTypes::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42176"></a>

## FRigUnit_SphereTraceByProfile::FRigUnit_SphereTraceByProfile

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 327 · function

```
FRigUnit_SphereTraceByProfile::FRigUnit_SphereTraceByProfile()
```

AST · строки 327–336

```
328 Инициализирует — : Start(EForceInit::ForceInitToZero) , End(EForceInit::ForceInitToZero) , Radius(0.0f) , bHit(false) , HitLocation(EForceInit::ForceInitToZero) , HitNormal(FVector::UpVector)
334 Пустое тело функции.
```

<a id="sym-42177"></a>

## FRigUnit_SphereTraceByProfile::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 338 · prototype

```
FRigUnit_SphereTraceByProfile::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42178"></a>

## FRigUnit_LineTraceByProfile::FRigUnit_LineTraceByProfile

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 382 · function

```
FRigUnit_LineTraceByProfile::FRigUnit_LineTraceByProfile()
```

AST · строки 382–389

```
383 Инициализирует — : Start(EForceInit::ForceInitToZero) , End(EForceInit::ForceInitToZero) , bHit(false) , HitLocation(EForceInit::ForceInitToZero) , HitNormal(FVector::UpVector)
388 Пустое тело функции.
```

<a id="sym-42179"></a>

## FRigUnit_LineTraceByProfile::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Collision/RigUnit_WorldCollision.h, строка 391 · prototype

```
FRigUnit_LineTraceByProfile::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42180"></a>

## FRigUnit_Control::FRigUnit_Control

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 18 · function

```
FRigUnit_Control::FRigUnit_Control()
```

AST · строки 18–24

```
19 Инициализирует — : Transform(FEulerTransform::Identity) , Base(FTransform::Identity) , Result(FTransform::Identity) , bIsInitialized(false)
23 Пустое тело функции.
```

<a id="sym-42181"></a>

## FRigUnit_Control::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 26 · prototype

```
FRigUnit_Control::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42182"></a>

## FRigUnit_Control::GetResultantTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 30 · prototype

```
UE_API FTransform FRigUnit_Control::GetResultantTransform() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37438)

Комментарий исходника

```
Combine Transform and Base to make the resultant transform
```

<a id="sym-42183"></a>

## FRigUnit_Control::StaticGetResultantTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 31 · prototype

```
UE_API FTransform FRigUnit_Control::StaticGetResultantTransform(const FEulerTransform & InTransform,const FTransform & InBase,const FTransformFilter & InFilter)
```

[Разбор связанной реализации](symbols-0038.md#sym-37439)

<a id="sym-42184"></a>

## FRigUnit_Control::GetResultantMatrix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 34 · prototype

```
UE_API FMatrix FRigUnit_Control::GetResultantMatrix() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37440)

Комментарий исходника

```
Combine Transform and Base to make the resultant transform (as a matrix)
```

<a id="sym-42185"></a>

## FRigUnit_Control::StaticGetResultantMatrix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 35 · prototype

```
UE_API FMatrix FRigUnit_Control::StaticGetResultantMatrix(const FEulerTransform & InTransform,const FTransform & InBase,const FTransformFilter & InFilter)
```

[Разбор связанной реализации](symbols-0038.md#sym-37441)

<a id="sym-42186"></a>

## FRigUnit_Control::SetResultantTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 38 · prototype

```
UE_API void FRigUnit_Control::SetResultantTransform(const FTransform & InResultantTransform)
```

[Разбор связанной реализации](symbols-0038.md#sym-37442)

Комментарий исходника

```
Set the transform using a resultant transform (already incorporating Base)
```

<a id="sym-42187"></a>

## FRigUnit_Control::StaticSetResultantTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 39 · prototype

```
UE_API void FRigUnit_Control::StaticSetResultantTransform(const FTransform & InResultantTransform,const FTransform & InBase,FEulerTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0038.md#sym-37443)

<a id="sym-42188"></a>

## FRigUnit_Control::SetResultantMatrix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 42 · prototype

```
UE_API void FRigUnit_Control::SetResultantMatrix(const FMatrix & InResultantMatrix)
```

[Разбор связанной реализации](symbols-0038.md#sym-37444)

Комментарий исходника

```
Set the transform using a resultant matrix (already incorporating Base)
```

<a id="sym-42189"></a>

## FRigUnit_Control::StaticSetResultantMatrix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 43 · prototype

```
UE_API void FRigUnit_Control::StaticSetResultantMatrix(const FMatrix & InResultantMatrix,const FTransform & InBase,FEulerTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0038.md#sym-37445)

<a id="sym-42190"></a>

## FRigUnit_Control::GetFilteredTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 46 · prototype

```
UE_API FEulerTransform FRigUnit_Control::GetFilteredTransform() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37446)

Комментарий исходника

```
Get the local transform (i.e. without base) with filter applied
```

<a id="sym-42191"></a>

## FRigUnit_Control::StaticGetFilteredTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 47 · prototype

```
UE_API FEulerTransform FRigUnit_Control::StaticGetFilteredTransform(const FEulerTransform & InTransform,const FTransformFilter & InFilter)
```

[Разбор связанной реализации](symbols-0038.md#sym-37447)

<a id="sym-42192"></a>

## FRigUnit_Control::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control.h, строка 69 · prototype

```
FRigUnit_Control::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42193"></a>

## FRigUnit_Control_StaticMesh::FRigUnit_Control_StaticMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control_StaticMesh.h, строка 19 · prototype

```
UE_API FRigUnit_Control_StaticMesh::FRigUnit_Control_StaticMesh()
```

[Разбор связанной реализации](symbols-0038.md#sym-37449)

<a id="sym-42194"></a>

## FRigUnit_Control_StaticMesh::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control_StaticMesh.h, строка 21 · prototype

```
FRigUnit_Control_StaticMesh::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42195"></a>

## FRigUnit_Control_StaticMesh::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Control/RigUnit_Control_StaticMesh.h, строка 28 · prototype

```
FRigUnit_Control_StaticMesh::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42196"></a>

## UControlRigWorkflowOptions::EnsureAtLeastOneRigElementSelected

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/ControlRigNodeWorkflow.h, строка 25 · prototype

```
UE_API bool UControlRigWorkflowOptions::EnsureAtLeastOneRigElementSelected() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37452)

<a id="sym-42197"></a>

## UControlRigTransformWorkflowOptions::ProvideWorkflows

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/ControlRigNodeWorkflow.h, строка 40 · prototype

```
UE_API TArray<FRigVMUserWorkflow> UControlRigTransformWorkflowOptions::ProvideWorkflows(const UObject * InSubject)
```

[Разбор связанной реализации](symbols-0038.md#sym-37453)

<a id="sym-42198"></a>

## UControlRigTransformWorkflowOptions::PerformTransformWorkflow

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/ControlRigNodeWorkflow.h, строка 45 · prototype

```
UE_API bool UControlRigTransformWorkflowOptions::PerformTransformWorkflow(const URigVMUserWorkflowOptions * InOptions,UObject * InController)
```

[Разбор связанной реализации](symbols-0038.md#sym-37454)

<a id="sym-42199"></a>

## FRigDispatch_GetUserData::FRigDispatch_GetUserData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 20 · function

```
FRigDispatch_GetUserData::FRigDispatch_GetUserData()
```

AST · строки 20–23

```
22 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-42200"></a>

## FRigDispatch_GetUserData::GetArgumentMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 26 · prototype

```
FString FRigDispatch_GetUserData::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37455)

<a id="sym-42201"></a>

## FRigDispatch_GetUserData::GetArgumentTooltip

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 27 · prototype

```
FText FRigDispatch_GetUserData::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37456)

<a id="sym-42202"></a>

## FRigDispatch_GetUserData::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 29 · prototype

```
const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_GetUserData::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37457)

<a id="sym-42203"></a>

## FRigDispatch_GetUserData::OnNewArgumentType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 30 · prototype

```
FRigVMTemplateTypeMap FRigDispatch_GetUserData::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37458)

<a id="sym-42204"></a>

## FRigDispatch_GetUserData::GetDispatchFunctionImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 34 · prototype

```
FRigVMFunctionPtr FRigDispatch_GetUserData::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37459)

<a id="sym-42205"></a>

## FRigDispatch_GetUserData::Execute

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 35 · prototype

```
void FRigDispatch_GetUserData::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0038.md#sym-37460)

<a id="sym-42206"></a>

## FRigUnit_SetupShapeLibraryFromUserData::FRigUnit_SetupShapeLibraryFromUserData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 52 · function

```
FRigUnit_SetupShapeLibraryFromUserData::FRigUnit_SetupShapeLibraryFromUserData()
```

AST · строки 52–56

```
54 Записывает в LogShapeLibraries значение false
55 Записывает в bFound значение false
```

<a id="sym-42207"></a>

## FRigUnit_SetupShapeLibraryFromUserData::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 90 · prototype

```
FRigUnit_SetupShapeLibraryFromUserData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42208"></a>

## FRigUnit_ShapeExists::FRigUnit_ShapeExists

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 102 · function

```
FRigUnit_ShapeExists::FRigUnit_ShapeExists()
```

AST · строки 102–106

```
104 Записывает в ShapeName значение NAME_None
105 Записывает в Result значение false
```

<a id="sym-42209"></a>

## FRigUnit_ShapeExists::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Core/RigUnit_UserData.h, строка 120 · prototype

```
FRigUnit_ShapeExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42210"></a>

## FRigUnit_DebugBezier::FRigUnit_DebugBezier

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugBezier.h, строка 16 · function

```
FRigUnit_DebugBezier::FRigUnit_DebugBezier()
```

AST · строки 16–26

```
18 Записывает в Bezier значение FRigVMFourPointBezier()
19 Записывает в Color значение FLinearColor::Red
20 Записывает в MinimumU значение 0.f
21 Записывает в MaximumU значение 1.f
22 Записывает в Thickness значение 0.f
23 Записывает в Detail значение 16.f
24 Записывает в WorldOffset значение FTransform::Identity
25 Записывает в bEnabled значение true
```

<a id="sym-42211"></a>

## FRigUnit_DebugBezier::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugBezier.h, строка 28 · prototype

```
FRigUnit_DebugBezier::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42212"></a>

## FRigUnit_DebugBezier::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugBezier.h, строка 58 · prototype

```
FRigUnit_DebugBezier::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42213"></a>

## FRigUnit_DebugBezierItemSpace::FRigUnit_DebugBezierItemSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugBezier.h, строка 67 · function

```
FRigUnit_DebugBezierItemSpace::FRigUnit_DebugBezierItemSpace()
```

AST · строки 67–78

```
69 Записывает в Bezier значение FRigVMFourPointBezier()
70 Записывает в Color значение FLinearColor::Red
71 Записывает в MinimumU значение 0.f
72 Записывает в MaximumU значение 1.f
73 Записывает в Thickness значение 0.f
74 Записывает в Detail значение 16.f
75 Записывает в WorldOffset значение FTransform::Identity
76 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
77 Записывает в bEnabled значение true
```

<a id="sym-42214"></a>

## FRigUnit_DebugBezierItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugBezier.h, строка 80 · prototype

```
FRigUnit_DebugBezierItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42215"></a>

## FRigUnit_DebugBezierItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugBezier.h, строка 110 · prototype

```
FRigUnit_DebugBezierItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42216"></a>

## FRigUnit_DebugBezierItemSpace::DrawBezier

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugBezier.h, строка 113 · prototype

```
UE_API void FRigUnit_DebugBezierItemSpace::DrawBezier(const FRigVMExecuteContext & InContext,const FTransform & WorldOffset,const FRigVMFourPointBezier & InBezier,float MinimumU,float MaximumU,const FLinearColor & Color,float Thickness,int32 Detail)
```

[Разбор связанной реализации](symbols-0038.md#sym-37469)

<a id="sym-42217"></a>

## FRigUnit_DebugHierarchy::FRigUnit_DebugHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugHierarchy.h, строка 33 · function

```
FRigUnit_DebugHierarchy::FRigUnit_DebugHierarchy()
```

AST · строки 33–40

```
35 Записывает в Scale значение 10.f
36 Записывает в Color значение FLinearColor::White
37 Записывает в Thickness значение 0.f
38 Записывает в WorldOffset значение FTransform::Identity
39 Записывает в bEnabled значение true
```

<a id="sym-42218"></a>

## FRigUnit_DebugHierarchy::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugHierarchy.h, строка 42 · prototype

```
FRigUnit_DebugHierarchy::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42219"></a>

## FRigUnit_DebugHierarchy::DrawHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugHierarchy.h, строка 73 · prototype

```
UE_API void FRigUnit_DebugHierarchy::DrawHierarchy(const FRigVMExecuteContext & InContext,const FTransform & WorldOffset,URigHierarchy * Hierarchy,EControlRigDrawHierarchyMode::Type Mode,float Scale,const FLinearColor & Color,float Thickness,const FRigPose * InPose,const TArrayView<const FRigElementKey> * InItems,const FRigVMDebugDrawSettings & DebugDrawSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37472)

<a id="sym-42220"></a>

## FRigUnit_DebugPose::FRigUnit_DebugPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugHierarchy.h, строка 84 · function

```
FRigUnit_DebugPose::FRigUnit_DebugPose()
```

AST · строки 84–91

```
86 Записывает в Scale значение 10.f
87 Записывает в Color значение FLinearColor::White
88 Записывает в Thickness значение 0.f
89 Записывает в WorldOffset значение FTransform::Identity
90 Записывает в bEnabled значение true
```

<a id="sym-42221"></a>

## FRigUnit_DebugPose::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugHierarchy.h, строка 93 · prototype

```
FRigUnit_DebugPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42222"></a>

## FRigUnit_DebugLine::FRigUnit_DebugLine

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLine.h, строка 15 · function

```
FRigUnit_DebugLine::FRigUnit_DebugLine()
```

AST · строки 15–22

```
17 Записывает в A значение B = FVector::ZeroVector
18 Записывает в Color значение FLinearColor::Red
19 Записывает в Thickness значение 0.f
20 Записывает в WorldOffset значение FTransform::Identity
21 Записывает в bEnabled значение true
```

<a id="sym-42223"></a>

## FRigUnit_DebugLine::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLine.h, строка 24 · prototype

```
FRigUnit_DebugLine::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42224"></a>

## FRigUnit_DebugLine::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLine.h, строка 48 · prototype

```
FRigUnit_DebugLine::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42225"></a>

## FRigUnit_DebugLineItemSpace::FRigUnit_DebugLineItemSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLine.h, строка 60 · function

```
FRigUnit_DebugLineItemSpace::FRigUnit_DebugLineItemSpace()
```

AST · строки 60–68

```
62 Записывает в A значение B = FVector::ZeroVector
63 Записывает в Color значение FLinearColor::Red
64 Записывает в Thickness значение 0.f
65 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
66 Записывает в WorldOffset значение FTransform::Identity
67 Записывает в bEnabled значение true
```

<a id="sym-42226"></a>

## FRigUnit_DebugLineItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLine.h, строка 70 · prototype

```
FRigUnit_DebugLineItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42227"></a>

## FRigUnit_DebugLineItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLine.h, строка 94 · prototype

```
FRigUnit_DebugLineItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42228"></a>

## FRigUnit_DebugLineStrip::FRigUnit_DebugLineStrip

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLineStrip.h, строка 15 · function

```
FRigUnit_DebugLineStrip::FRigUnit_DebugLineStrip()
```

AST · строки 15–21

```
17 Записывает в Color значение FLinearColor::Red
18 Записывает в Thickness значение 0.f
19 Записывает в WorldOffset значение FTransform::Identity
20 Записывает в bEnabled значение true
```

<a id="sym-42229"></a>

## FRigUnit_DebugLineStrip::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLineStrip.h, строка 23 · prototype

```
FRigUnit_DebugLineStrip::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42230"></a>

## FRigUnit_DebugLineStrip::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLineStrip.h, строка 44 · prototype

```
FRigUnit_DebugLineStrip::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42231"></a>

## FRigUnit_DebugLineStripItemSpace::FRigUnit_DebugLineStripItemSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLineStrip.h, строка 56 · function

```
FRigUnit_DebugLineStripItemSpace::FRigUnit_DebugLineStripItemSpace()
```

AST · строки 56–63

```
58 Записывает в Color значение FLinearColor::Red
59 Записывает в Thickness значение 0.f
60 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
61 Записывает в WorldOffset значение FTransform::Identity
62 Записывает в bEnabled значение true
```

<a id="sym-42232"></a>

## FRigUnit_DebugLineStripItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLineStrip.h, строка 65 · prototype

```
FRigUnit_DebugLineStripItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42233"></a>

## FRigUnit_DebugLineStripItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugLineStrip.h, строка 86 · prototype

```
FRigUnit_DebugLineStripItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42234"></a>

## FRigUnit_DebugRectangle::FRigUnit_DebugRectangle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 15 · function

```
FRigUnit_DebugRectangle::FRigUnit_DebugRectangle()
```

AST · строки 15–23

```
17 Записывает в Transform значение WorldOffset = FTransform::Identity
18 Записывает в Color значение FLinearColor::Red
19 Записывает в Thickness значение 0.f
20 Записывает в Scale значение 10.f
21 Записывает в WorldOffset значение FTransform::Identity
22 Записывает в bEnabled значение true
```

<a id="sym-42235"></a>

## FRigUnit_DebugRectangle::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 25 · prototype

```
FRigUnit_DebugRectangle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42236"></a>

## FRigUnit_DebugRectangle::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 49 · prototype

```
FRigUnit_DebugRectangle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42237"></a>

## FRigUnit_DebugRectangleItemSpace::FRigUnit_DebugRectangleItemSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 61 · function

```
FRigUnit_DebugRectangleItemSpace::FRigUnit_DebugRectangleItemSpace()
```

AST · строки 61–70

```
63 Записывает в Transform значение WorldOffset = FTransform::Identity
64 Записывает в Color значение FLinearColor::Red
65 Записывает в Thickness значение 0.f
66 Записывает в Scale значение 10.f
67 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
68 Записывает в WorldOffset значение FTransform::Identity
69 Записывает в bEnabled значение true
```

<a id="sym-42238"></a>

## FRigUnit_DebugRectangleItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 72 · prototype

```
FRigUnit_DebugRectangleItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42239"></a>

## FRigUnit_DebugRectangleItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 96 · prototype

```
FRigUnit_DebugRectangleItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42240"></a>

## FRigUnit_DebugArc::FRigUnit_DebugArc

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 106 · function

```
FRigUnit_DebugArc::FRigUnit_DebugArc()
```

AST · строки 106–116

```
108 Записывает в Transform значение WorldOffset = FTransform::Identity
109 Записывает в Color значение FLinearColor::Red
110 Записывает в Thickness значение MinimumDegrees = 0.f
111 Записывает в Radius значение 10.f
112 Записывает в MaximumDegrees значение 360.f
113 Записывает в Detail значение 16
114 Записывает в WorldOffset значение FTransform::Identity
115 Записывает в bEnabled значение true
```

<a id="sym-42241"></a>

## FRigUnit_DebugArc::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 118 · prototype

```
FRigUnit_DebugArc::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42242"></a>

## FRigUnit_DebugArc::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 151 · prototype

```
FRigUnit_DebugArc::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42243"></a>

## FRigUnit_DebugArcItemSpace::FRigUnit_DebugArcItemSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 163 · function

```
FRigUnit_DebugArcItemSpace::FRigUnit_DebugArcItemSpace()
```

AST · строки 163–174

```
165 Записывает в Transform значение WorldOffset = FTransform::Identity
166 Записывает в Color значение FLinearColor::Red
167 Записывает в Thickness значение MinimumDegrees = 0.f
168 Записывает в Radius значение 10.f
169 Записывает в MaximumDegrees значение 360.f
170 Записывает в Detail значение 16
171 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
172 Записывает в WorldOffset значение FTransform::Identity
173 Записывает в bEnabled значение true
```

<a id="sym-42244"></a>

## FRigUnit_DebugArcItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 176 · prototype

```
FRigUnit_DebugArcItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42245"></a>

## FRigUnit_DebugArcItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugPrimitives.h, строка 209 · prototype

```
FRigUnit_DebugArcItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42246"></a>

## FRigUnit_DebugTransform::FRigUnit_DebugTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 16 · function

```
FRigUnit_DebugTransform::FRigUnit_DebugTransform()
```

AST · строки 16–24

```
18 Записывает в Transform значение WorldOffset = FTransform::Identity
19 Записывает в Mode значение ERigUnitDebugTransformMode::Axes
20 Записывает в Color значение FLinearColor::Red
21 Записывает в Thickness значение 0.f
22 Записывает в Scale значение 10.f
23 Записывает в bEnabled значение true
```

<a id="sym-42247"></a>

## FRigUnit_DebugTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 26 · prototype

```
FRigUnit_DebugTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42248"></a>

## FRigUnit_DebugTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 53 · prototype

```
FRigUnit_DebugTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42249"></a>

## FRigUnit_DebugTransformMutable::FRigUnit_DebugTransformMutable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 62 · function

```
FRigUnit_DebugTransformMutable::FRigUnit_DebugTransformMutable()
```

AST · строки 62–70

```
64 Записывает в Transform значение WorldOffset = FTransform::Identity
65 Записывает в Mode значение ERigUnitDebugTransformMode::Axes
66 Записывает в Color значение FLinearColor::Red
67 Записывает в Thickness значение 0.f
68 Записывает в Scale значение 10.f
69 Записывает в bEnabled значение true
```

<a id="sym-42250"></a>

## FRigUnit_DebugTransformMutable::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 72 · prototype

```
FRigUnit_DebugTransformMutable::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42251"></a>

## FRigUnit_DebugTransformMutable::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 99 · prototype

```
FRigUnit_DebugTransformMutable::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42252"></a>

## FRigUnit_DebugTransformMutableItemSpace::FRigUnit_DebugTransformMutableItemSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 111 · function

```
FRigUnit_DebugTransformMutableItemSpace::FRigUnit_DebugTransformMutableItemSpace()
```

AST · строки 111–120

```
113 Записывает в Transform значение WorldOffset = FTransform::Identity
114 Записывает в Mode значение ERigUnitDebugTransformMode::Axes
115 Записывает в Color значение FLinearColor::Red
116 Записывает в Thickness значение 0.f
117 Записывает в Scale значение 10.f
118 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
119 Записывает в bEnabled значение true
```

<a id="sym-42253"></a>

## FRigUnit_DebugTransformMutableItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 122 · prototype

```
FRigUnit_DebugTransformMutableItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42254"></a>

## FRigUnit_DebugTransformMutableItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 149 · prototype

```
FRigUnit_DebugTransformMutableItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42255"></a>

## FRigUnit_DebugTransformArrayMutable::FRigUnit_DebugTransformArrayMutable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 167 · function

```
FRigUnit_DebugTransformArrayMutable::FRigUnit_DebugTransformArrayMutable()
```

AST · строки 167–175

```
169 Записывает в Mode значение ERigUnitDebugTransformMode::Axes
170 Записывает в Color значение FLinearColor::Red
171 Записывает в Thickness значение 0.f
172 Записывает в Scale значение 10.f
173 Записывает в WorldOffset значение FTransform::Identity
174 Записывает в bEnabled значение true
```

<a id="sym-42256"></a>

## FRigUnit_DebugTransformArrayMutable::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 177 · prototype

```
FRigUnit_DebugTransformArrayMutable::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42257"></a>

## FRigUnit_DebugTransformArrayMutable::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 207 · prototype

```
FRigUnit_DebugTransformArrayMutable::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42258"></a>

## FRigUnit_DebugTransformArrayMutableItemSpace::FRigUnit_DebugTransformArrayMutableItemSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 219 · function

```
FRigUnit_DebugTransformArrayMutableItemSpace::FRigUnit_DebugTransformArrayMutableItemSpace()
```

AST · строки 219–228

```
221 Записывает в WorldOffset значение FTransform::Identity
222 Записывает в Mode значение ERigUnitDebugTransformMode::Axes
223 Записывает в Color значение FLinearColor::White
224 Записывает в Thickness значение 0.f
225 Записывает в Scale значение 10.f
226 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
227 Записывает в bEnabled значение true
```

<a id="sym-42259"></a>

## FRigUnit_DebugTransformArrayMutableItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 230 · prototype

```
FRigUnit_DebugTransformArrayMutableItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42260"></a>

## FRigUnit_DebugTransformArrayMutableItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_DebugTransform.h, строка 260 · prototype

```
FRigUnit_DebugTransformArrayMutableItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42261"></a>

## FRigUnit_StartProfilingTimer::FRigUnit_StartProfilingTimer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_ProfilingBracket.h, строка 18 · function

```
FRigUnit_StartProfilingTimer::FRigUnit_StartProfilingTimer()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-42262"></a>

## FRigUnit_StartProfilingTimer::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_ProfilingBracket.h, строка 22 · prototype

```
FRigUnit_StartProfilingTimer::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42263"></a>

## FRigUnit_EndProfilingTimer::FRigUnit_EndProfilingTimer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_ProfilingBracket.h, строка 34 · function

```
FRigUnit_EndProfilingTimer::FRigUnit_EndProfilingTimer()
```

AST · строки 34–41

```
36 Записывает в NumberOfMeasurements значение 1
37 Записывает в AccumulatedTime значение 0.f
38 Записывает в MeasurementsLeft значение 0
39 Записывает в Prefix значение TEXT("Timer")
40 Записывает в bIsInitialized значение false
```

<a id="sym-42264"></a>

## FRigUnit_EndProfilingTimer::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_ProfilingBracket.h, строка 43 · prototype

```
FRigUnit_EndProfilingTimer::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42265"></a>

## FRigUnit_VisualDebugVector::FRigUnit_VisualDebugVector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 16 · function

```
FRigUnit_VisualDebugVector::FRigUnit_VisualDebugVector()
```

AST · строки 16–25

```
18 Записывает в Value значение FVector::ZeroVector
19 Записывает в bEnabled значение true
20 Записывает в Mode значение ERigUnitVisualDebugPointMode::Point
21 Записывает в Color значение FLinearColor::Red
22 Записывает в Thickness значение 10.f
23 Записывает в Scale значение 1.f
24 Записывает в BoneSpace значение NAME_None
```

<a id="sym-42266"></a>

## FRigUnit_VisualDebugVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 27 · prototype

```
FRigUnit_VisualDebugVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42267"></a>

## FRigUnit_VisualDebugVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 51 · prototype

```
FRigUnit_VisualDebugVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42268"></a>

## FRigUnit_VisualDebugVectorItemSpace::FRigUnit_VisualDebugVectorItemSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 63 · function

```
FRigUnit_VisualDebugVectorItemSpace::FRigUnit_VisualDebugVectorItemSpace()
```

AST · строки 63–72

```
65 Записывает в Value значение FVector::ZeroVector
66 Записывает в bEnabled значение true
67 Записывает в Mode значение ERigUnitVisualDebugPointMode::Point
68 Записывает в Color значение FLinearColor::Red
69 Записывает в Thickness значение 10.f
70 Записывает в Scale значение 1.f
71 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
```

<a id="sym-42269"></a>

## FRigUnit_VisualDebugVectorItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 74 · prototype

```
FRigUnit_VisualDebugVectorItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42270"></a>

## FRigUnit_VisualDebugVectorItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 98 · prototype

```
FRigUnit_VisualDebugVectorItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42271"></a>

## FRigUnit_VisualDebugQuat::FRigUnit_VisualDebugQuat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 107 · function

```
FRigUnit_VisualDebugQuat::FRigUnit_VisualDebugQuat()
```

AST · строки 107–114

```
109 Записывает в Value значение FQuat::Identity
110 Записывает в bEnabled значение true
111 Записывает в Thickness значение 0.f
112 Записывает в Scale значение 10.f
113 Записывает в BoneSpace значение NAME_None
```

<a id="sym-42272"></a>

## FRigUnit_VisualDebugQuat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 116 · prototype

```
FRigUnit_VisualDebugQuat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42273"></a>

## FRigUnit_VisualDebugQuat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 134 · prototype

```
FRigUnit_VisualDebugQuat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42274"></a>

## FRigUnit_VisualDebugQuatItemSpace::FRigUnit_VisualDebugQuatItemSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 146 · function

```
FRigUnit_VisualDebugQuatItemSpace::FRigUnit_VisualDebugQuatItemSpace()
```

AST · строки 146–153

```
148 Записывает в Value значение FQuat::Identity
149 Записывает в bEnabled значение true
150 Записывает в Thickness значение 0.f
151 Записывает в Scale значение 10.f
152 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
```

<a id="sym-42275"></a>

## FRigUnit_VisualDebugQuatItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 155 · prototype

```
FRigUnit_VisualDebugQuatItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42276"></a>

## FRigUnit_VisualDebugQuatItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 173 · prototype

```
FRigUnit_VisualDebugQuatItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42277"></a>

## FRigUnit_VisualDebugTransform::FRigUnit_VisualDebugTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 182 · function

```
FRigUnit_VisualDebugTransform::FRigUnit_VisualDebugTransform()
```

AST · строки 182–189

```
184 Записывает в Value значение FTransform::Identity
185 Записывает в bEnabled значение true
186 Записывает в Thickness значение 0.f
187 Записывает в Scale значение 10.f
188 Записывает в BoneSpace значение NAME_None
```

<a id="sym-42278"></a>

## FRigUnit_VisualDebugTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 191 · prototype

```
FRigUnit_VisualDebugTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42279"></a>

## FRigUnit_VisualDebugTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 209 · prototype

```
FRigUnit_VisualDebugTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42280"></a>

## FRigUnit_VisualDebugTransformItemSpace::FRigUnit_VisualDebugTransformItemSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 221 · function

```
FRigUnit_VisualDebugTransformItemSpace::FRigUnit_VisualDebugTransformItemSpace()
```

AST · строки 221–228

```
223 Записывает в Value значение FTransform::Identity
224 Записывает в bEnabled значение true
225 Записывает в Thickness значение 0.f
226 Записывает в Scale значение 10.f
227 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
```

<a id="sym-42281"></a>

## FRigUnit_VisualDebugTransformItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 230 · prototype

```
FRigUnit_VisualDebugTransformItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42282"></a>

## FRigUnit_VisualDebugTransformItemSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Debug/RigUnit_VisualDebug.h, строка 248 · prototype

```
FRigUnit_VisualDebugTransformItemSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42283"></a>

## FRigMathLibrary::Multiply

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/MathLibrary.h, строка 10 · function

```
Type FRigMathLibrary::Multiply(const Type Argument0,const Type Argument1)
```

AST · строки 10–13

```
12 Возвращает Argument0 * Argument1
```

<a id="sym-42284"></a>

## FRigMathLibrary::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/MathLibrary.h, строка 16 · function

```
Type FRigMathLibrary::Add(const Type Argument0,const Type Argument1)
```

AST · строки 16–19

```
18 Возвращает Argument0 + Argument1
```

<a id="sym-42285"></a>

## FRigMathLibrary::Subtract

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/MathLibrary.h, строка 22 · function

```
Type FRigMathLibrary::Subtract(const Type Argument0,const Type Argument1)
```

AST · строки 22–25

```
24 Возвращает Argument0 - Argument1
```

<a id="sym-42286"></a>

## FRigMathLibrary::Divide

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/MathLibrary.h, строка 28 · function

```
Type FRigMathLibrary::Divide(const Type Argument0,const Type Argument1)
```

AST · строки 28–31

```
30 Возвращает Argument0 / Argument1
```

<a id="sym-42287"></a>

## FRigUnit_ConvertTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 22 · prototype

```
FRigUnit_ConvertTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42288"></a>

## FRigUnit_ConvertTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 25 · prototype

```
FRigUnit_ConvertTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42289"></a>

## FRigUnit_ConvertEulerTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 40 · prototype

```
FRigUnit_ConvertEulerTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42290"></a>

## FRigUnit_ConvertEulerTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 43 · prototype

```
FRigUnit_ConvertEulerTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42291"></a>

## FRigUnit_ConvertRotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 58 · prototype

```
FRigUnit_ConvertRotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42292"></a>

## FRigUnit_ConvertRotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 61 · prototype

```
FRigUnit_ConvertRotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42293"></a>

## FRigUnit_ConvertQuaternion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 82 · prototype

```
FRigUnit_ConvertQuaternion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42294"></a>

## FRigUnit_ConvertQuaternion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 85 · prototype

```
FRigUnit_ConvertQuaternion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42295"></a>

## FRigUnit_ConvertVectorToRotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 100 · prototype

```
FRigUnit_ConvertVectorToRotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42296"></a>

## FRigUnit_ConvertVectorToRotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 103 · prototype

```
FRigUnit_ConvertVectorToRotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42297"></a>

## FRigUnit_ConvertVectorToQuaternion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 118 · prototype

```
FRigUnit_ConvertVectorToQuaternion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42298"></a>

## FRigUnit_ConvertVectorToQuaternion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 121 · prototype

```
FRigUnit_ConvertVectorToQuaternion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42299"></a>

## FRigUnit_ConvertRotationToVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 136 · prototype

```
FRigUnit_ConvertRotationToVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42300"></a>

## FRigUnit_ConvertRotationToVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 139 · prototype

```
FRigUnit_ConvertRotationToVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42301"></a>

## FRigUnit_ConvertQuaternionToVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 154 · prototype

```
FRigUnit_ConvertQuaternionToVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42302"></a>

## FRigUnit_ConvertQuaternionToVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 157 · prototype

```
FRigUnit_ConvertQuaternionToVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42303"></a>

## FRigUnit_ToSwingAndTwist::FRigUnit_ToSwingAndTwist

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 178 · function

```
FRigUnit_ToSwingAndTwist::FRigUnit_ToSwingAndTwist()
```

AST · строки 178–184

```
179 Инициализирует — : Input(ForceInitToZero) , TwistAxis(FVector(1.f, 0.f, 0.f)) , Swing(ForceInitToZero) , Twist(ForceInitToZero)
183 Пустое тело функции.
```

<a id="sym-42304"></a>

## FRigUnit_ToSwingAndTwist::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 186 · prototype

```
FRigUnit_ToSwingAndTwist::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42305"></a>

## FRigUnit_ToSwingAndTwist::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Converter.h, строка 189 · prototype

```
FRigUnit_ToSwingAndTwist::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42306"></a>

## FRigUnit_Multiply_FloatFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 32 · prototype

```
FRigUnit_Multiply_FloatFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42307"></a>

## FRigUnit_Multiply_FloatFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 35 · prototype

```
FRigUnit_Multiply_FloatFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42308"></a>

## FRigUnit_Add_FloatFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 44 · prototype

```
FRigUnit_Add_FloatFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42309"></a>

## FRigUnit_Add_FloatFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 47 · prototype

```
FRigUnit_Add_FloatFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42310"></a>

## FRigUnit_Subtract_FloatFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 56 · prototype

```
FRigUnit_Subtract_FloatFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42311"></a>

## FRigUnit_Subtract_FloatFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 59 · prototype

```
FRigUnit_Subtract_FloatFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42312"></a>

## FRigUnit_Divide_FloatFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 68 · prototype

```
FRigUnit_Divide_FloatFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42313"></a>

## FRigUnit_Divide_FloatFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 71 · prototype

```
FRigUnit_Divide_FloatFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42314"></a>

## FRigUnit_Clamp_Float::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 93 · prototype

```
FRigUnit_Clamp_Float::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42315"></a>

## FRigUnit_Clamp_Float::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 96 · prototype

```
FRigUnit_Clamp_Float::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42316"></a>

## FRigUnit_MapRange_Float::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 124 · prototype

```
FRigUnit_MapRange_Float::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42317"></a>

## FRigUnit_MapRange_Float::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Float.h, строка 127 · prototype

```
FRigUnit_MapRange_Float::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42318"></a>

## FRigUnit_BinaryQuaternionOp::FRigUnit_BinaryQuaternionOp

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 17 · function

```
FRigUnit_BinaryQuaternionOp::FRigUnit_BinaryQuaternionOp()
```

AST · строки 17–21

```
18 Инициализирует — : Argument0(FQuat::Identity) , Argument1(FQuat::Identity) , Result(FQuat::Identity)
21 Пустое тело функции.
```

<a id="sym-42319"></a>

## FRigUnit_MultiplyQuaternion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 38 · prototype

```
FRigUnit_MultiplyQuaternion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42320"></a>

## FRigUnit_MultiplyQuaternion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 41 · prototype

```
FRigUnit_MultiplyQuaternion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42321"></a>

## FRigUnit_InverseQuaterion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 63 · prototype

```
FRigUnit_InverseQuaterion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42322"></a>

## FRigUnit_InverseQuaterion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 66 · prototype

```
FRigUnit_InverseQuaterion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42323"></a>

## FRigUnit_QuaternionToAxisAndAngle::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 84 · prototype

```
FRigUnit_QuaternionToAxisAndAngle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42324"></a>

## FRigUnit_QuaternionToAxisAndAngle::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 87 · prototype

```
FRigUnit_QuaternionToAxisAndAngle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42325"></a>

## FRigUnit_QuaternionFromAxisAndAngle::FRigUnit_QuaternionFromAxisAndAngle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 96 · function

```
FRigUnit_QuaternionFromAxisAndAngle::FRigUnit_QuaternionFromAxisAndAngle()
```

AST · строки 96–100

```
97 Инициализирует — : Axis(1.f, 0.f, 0.f) , Angle(0.f) , Result(ForceInitToZero)
100 Пустое тело функции.
```

<a id="sym-42326"></a>

## FRigUnit_QuaternionFromAxisAndAngle::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 111 · prototype

```
FRigUnit_QuaternionFromAxisAndAngle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42327"></a>

## FRigUnit_QuaternionFromAxisAndAngle::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 114 · prototype

```
FRigUnit_QuaternionFromAxisAndAngle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42328"></a>

## FRigUnit_QuaternionToAngle::FRigUnit_QuaternionToAngle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 123 · function

```
FRigUnit_QuaternionToAngle::FRigUnit_QuaternionToAngle()
```

AST · строки 123–127

```
124 Инициализирует — : Axis(1.f, 0.f, 0.f) , Argument(ForceInitToZero) , Angle(0.f)
127 Пустое тело функции.
```

<a id="sym-42329"></a>

## FRigUnit_QuaternionToAngle::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 138 · prototype

```
FRigUnit_QuaternionToAngle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42330"></a>

## FRigUnit_QuaternionToAngle::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Quaternion.h, строка 141 · prototype

```
FRigUnit_QuaternionToAngle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42331"></a>

## FRigUnit_MultiplyTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Transform.h, строка 32 · prototype

```
FRigUnit_MultiplyTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42332"></a>

## FRigUnit_MultiplyTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Transform.h, строка 35 · prototype

```
FRigUnit_MultiplyTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42333"></a>

## FRigUnit_GetRelativeTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Transform.h, строка 44 · prototype

```
FRigUnit_GetRelativeTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42334"></a>

## FRigUnit_GetRelativeTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Transform.h, строка 47 · prototype

```
FRigUnit_GetRelativeTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42335"></a>

## FRigUnit_Multiply_VectorVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Vector.h, строка 34 · prototype

```
FRigUnit_Multiply_VectorVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42336"></a>

## FRigUnit_Multiply_VectorVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Vector.h, строка 37 · prototype

```
FRigUnit_Multiply_VectorVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42337"></a>

## FRigUnit_Add_VectorVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Vector.h, строка 46 · prototype

```
FRigUnit_Add_VectorVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42338"></a>

## FRigUnit_Add_VectorVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Vector.h, строка 49 · prototype

```
FRigUnit_Add_VectorVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42339"></a>

## FRigUnit_Subtract_VectorVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Vector.h, строка 58 · prototype

```
FRigUnit_Subtract_VectorVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42340"></a>

## FRigUnit_Subtract_VectorVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Vector.h, строка 61 · prototype

```
FRigUnit_Subtract_VectorVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42341"></a>

## FRigUnit_Divide_VectorVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Vector.h, строка 70 · prototype

```
FRigUnit_Divide_VectorVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42342"></a>

## FRigUnit_Divide_VectorVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Vector.h, строка 73 · prototype

```
FRigUnit_Divide_VectorVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42343"></a>

## FRigUnit_Distance_VectorVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Vector.h, строка 91 · prototype

```
FRigUnit_Distance_VectorVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42344"></a>

## FRigUnit_Distance_VectorVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/Math/RigUnit_Vector.h, строка 94 · prototype

```
FRigUnit_Distance_VectorVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42345"></a>

## FRigUnit_AimConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_AimConstraint.h, строка 65 · prototype

```
FRigUnit_AimConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42346"></a>

## FRigUnit_AimConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_AimConstraint.h, строка 97 · prototype

```
FRigUnit_AimConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42347"></a>

## FRigUnit_ApplyFK::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_ApplyFK.h, строка 31 · prototype

```
FRigUnit_ApplyFK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42348"></a>

## FRigUnit_ApplyFK::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_ApplyFK.h, строка 58 · prototype

```
FRigUnit_ApplyFK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42349"></a>

## FBlendTarget::FBlendTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_BlendTransform.h, строка 21 · function

```
FBlendTarget::FBlendTarget()
```

AST · строки 21–23

```
22 Инициализирует — : Weight (1.f)
23 Пустое тело функции.
```

<a id="sym-42350"></a>

## FRigUnit_BlendTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_BlendTransform.h, строка 40 · prototype

```
FRigUnit_BlendTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42351"></a>

## FRigUnit_BlendTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_BlendTransform.h, строка 43 · prototype

```
FRigUnit_BlendTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42352"></a>

## FRigUnit_GetJointTransform::FRigUnit_GetJointTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_GetJointTransform.h, строка 18 · function

```
FRigUnit_GetJointTransform::FRigUnit_GetJointTransform()
```

AST · строки 18–21

```
19 Инициализирует — : Type(ETransformGetterType::Current) , TransformSpace(ETransformSpaceMode::GlobalSpace)
21 Пустое тело функции.
```

<a id="sym-42353"></a>

## FRigUnit_GetJointTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_GetJointTransform.h, строка 23 · prototype

```
FRigUnit_GetJointTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42354"></a>

## FRigUnit_GetJointTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_GetJointTransform.h, строка 47 · prototype

```
FRigUnit_GetJointTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42355"></a>

## FRigUnit_TwoBoneIKFK::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_TwoBoneIKFK.h, строка 18 · prototype

```
FRigUnit_TwoBoneIKFK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42356"></a>

## FRigUnit_TwoBoneIKFK::FRigUnit_TwoBoneIKFK

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_TwoBoneIKFK.h, строка 21 · function

```
FRigUnit_TwoBoneIKFK::FRigUnit_TwoBoneIKFK()
```

AST · строки 21–32

```
22 Инициализирует — : PoleTarget(ForceInitToZero) , Spin(0.f) , IKBlend(1.f) , PreviousFKIKBlend(1.f) , StartJointIndex(INDEX_NONE) , MidJointIndex(INDEX_NONE) , EndJointIndex(INDEX_NONE) , UpperLimbLength(0.f) , LowerLimbLength(0.f) , bIsInitialized(false)
32 Пустое тело функции.
```

<a id="sym-42357"></a>

## FRigUnit_TwoBoneIKFK::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Deprecated/RigUnit_TwoBoneIKFK.h, строка 100 · prototype

```
FRigUnit_TwoBoneIKFK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42358"></a>

## FRigUnit_DrawContainerGetInstruction::FRigUnit_DrawContainerGetInstruction

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 18 · function

```
FRigUnit_DrawContainerGetInstruction::FRigUnit_DrawContainerGetInstruction()
```

AST · строки 18–23

```
20 Записывает в InstructionName значение NAME_None
21 Записывает в Transform значение FTransform::Identity
22 Записывает в Color значение FLinearColor::Red
```

<a id="sym-42359"></a>

## FRigUnit_DrawContainerGetInstruction::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 25 · prototype

```
FRigUnit_DrawContainerGetInstruction::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42360"></a>

## FRigUnit_DrawContainerGetInstruction::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 37 · prototype

```
FRigUnit_DrawContainerGetInstruction::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42361"></a>

## FRigUnit_DrawContainerSetColor::FRigUnit_DrawContainerSetColor

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 49 · function

```
FRigUnit_DrawContainerSetColor::FRigUnit_DrawContainerSetColor()
```

AST · строки 49–53

```
51 Записывает в InstructionName значение NAME_None
52 Записывает в Color значение FLinearColor::Red
```

<a id="sym-42362"></a>

## FRigUnit_DrawContainerSetColor::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 55 · prototype

```
FRigUnit_DrawContainerSetColor::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42363"></a>

## FRigUnit_DrawContainerSetColor::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 64 · prototype

```
FRigUnit_DrawContainerSetColor::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42364"></a>

## FRigUnit_DrawContainerSetThickness::FRigUnit_DrawContainerSetThickness

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 76 · function

```
FRigUnit_DrawContainerSetThickness::FRigUnit_DrawContainerSetThickness()
```

AST · строки 76–80

```
78 Записывает в InstructionName значение NAME_None
79 Записывает в Thickness значение 0.f
```

<a id="sym-42365"></a>

## FRigUnit_DrawContainerSetThickness::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 82 · prototype

```
FRigUnit_DrawContainerSetThickness::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42366"></a>

## FRigUnit_DrawContainerSetThickness::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 91 · prototype

```
FRigUnit_DrawContainerSetThickness::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42367"></a>

## FRigUnit_DrawContainerSetTransform::FRigUnit_DrawContainerSetTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 103 · function

```
FRigUnit_DrawContainerSetTransform::FRigUnit_DrawContainerSetTransform()
```

AST · строки 103–107

```
105 Записывает в InstructionName значение NAME_None
106 Записывает в Transform значение FTransform::Identity
```

<a id="sym-42368"></a>

## FRigUnit_DrawContainerSetTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 109 · prototype

```
FRigUnit_DrawContainerSetTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42369"></a>

## FRigUnit_DrawContainerSetTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Drawing/RigUnit_DrawContainer.h, строка 118 · prototype

```
FRigUnit_DrawContainerSetTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42370"></a>

## FRigUnit_BeginExecution::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_BeginExecution.h, строка 19 · prototype

```
FRigUnit_BeginExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42371"></a>

## FRigUnit_BeginExecution::GetEventName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_BeginExecution.h, строка 22 · function

```
FName FRigUnit_BeginExecution::GetEventName() const
```

AST · строки 22–22

```
22 Возвращает EventName
```

<a id="sym-42372"></a>

## FRigUnit_BeginExecution::CanOnlyExistOnce

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_BeginExecution.h, строка 23 · function

```
bool FRigUnit_BeginExecution::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-42373"></a>

## FRigUnit_PreBeginExecution::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_BeginExecution.h, строка 40 · prototype

```
FRigUnit_PreBeginExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42374"></a>

## FRigUnit_PreBeginExecution::GetEventName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_BeginExecution.h, строка 43 · function

```
FName FRigUnit_PreBeginExecution::GetEventName() const
```

AST · строки 43–43

```
43 Возвращает EventName
```

<a id="sym-42375"></a>

## FRigUnit_PreBeginExecution::CanOnlyExistOnce

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_BeginExecution.h, строка 44 · function

```
bool FRigUnit_PreBeginExecution::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-42376"></a>

## FRigUnit_PostBeginExecution::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_BeginExecution.h, строка 61 · prototype

```
FRigUnit_PostBeginExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42377"></a>

## FRigUnit_PostBeginExecution::GetEventName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_BeginExecution.h, строка 64 · function

```
FName FRigUnit_PostBeginExecution::GetEventName() const
```

AST · строки 64–64

```
64 Возвращает EventName
```

<a id="sym-42378"></a>

## FRigUnit_PostBeginExecution::CanOnlyExistOnce

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_BeginExecution.h, строка 65 · function

```
bool FRigUnit_PostBeginExecution::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-42379"></a>

## FRigUnit_CollectionChain::FRigUnit_CollectionChain

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 38 · function

```
FRigUnit_CollectionChain::FRigUnit_CollectionChain()
```

AST · строки 38–42

```
40 Записывает в FirstItem значение LastItem = FRigElementKey(NAME_None, ERigElementType::Bone)
41 Записывает в Reverse значение false
```

<a id="sym-42380"></a>

## FRigUnit_CollectionChain::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 44 · prototype

```
FRigUnit_CollectionChain::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42381"></a>

## FRigUnit_CollectionChain::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 59 · prototype

```
FRigUnit_CollectionChain::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42382"></a>

## FRigUnit_CollectionChainArray::FRigUnit_CollectionChainArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 72 · function

```
FRigUnit_CollectionChainArray::FRigUnit_CollectionChainArray()
```

AST · строки 72–76

```
74 Записывает в FirstItem значение LastItem = FRigElementKey(NAME_None, ERigElementType::Bone)
75 Записывает в Reverse значение false
```

<a id="sym-42383"></a>

## FRigUnit_CollectionChainArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 78 · prototype

```
FRigUnit_CollectionChainArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42384"></a>

## FRigUnit_CollectionChainArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 93 · prototype

```
FRigUnit_CollectionChainArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42385"></a>

## FRigUnit_CollectionNameSearch::FRigUnit_CollectionNameSearch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 106 · function

```
FRigUnit_CollectionNameSearch::FRigUnit_CollectionNameSearch()
```

AST · строки 106–110

```
108 Записывает в PartialName значение NAME_None
109 Записывает в TypeToSearch значение ERigElementType::All
```

<a id="sym-42386"></a>

## FRigUnit_CollectionNameSearch::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 112 · prototype

```
FRigUnit_CollectionNameSearch::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42387"></a>

## FRigUnit_CollectionNameSearch::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 124 · prototype

```
FRigUnit_CollectionNameSearch::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42388"></a>

## FRigUnit_CollectionNameSearchArray::FRigUnit_CollectionNameSearchArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 137 · function

```
FRigUnit_CollectionNameSearchArray::FRigUnit_CollectionNameSearchArray()
```

AST · строки 137–141

```
139 Записывает в PartialName значение NAME_None
140 Записывает в TypeToSearch значение ERigElementType::All
```

<a id="sym-42389"></a>

## FRigUnit_CollectionNameSearchArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 143 · prototype

```
FRigUnit_CollectionNameSearchArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42390"></a>

## FRigUnit_CollectionChildren::FRigUnit_CollectionChildren

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 168 · function

```
FRigUnit_CollectionChildren::FRigUnit_CollectionChildren()
```

AST · строки 168–174

```
170 Записывает в Parent значение FRigElementKey(NAME_None, ERigElementType::Bone)
171 Записывает в bIncludeParent значение false
172 Записывает в bRecursive значение false
173 Записывает в TypeToSearch значение ERigElementType::All
```

<a id="sym-42391"></a>

## FRigUnit_CollectionChildren::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 176 · prototype

```
FRigUnit_CollectionChildren::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42392"></a>

## FRigUnit_CollectionChildren::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 194 · prototype

```
FRigUnit_CollectionChildren::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42393"></a>

## FRigUnit_CollectionChildrenArray::FRigUnit_CollectionChildrenArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 207 · function

```
FRigUnit_CollectionChildrenArray::FRigUnit_CollectionChildrenArray()
```

AST · строки 207–214

```
209 Записывает в Parent значение FRigElementKey(NAME_None, ERigElementType::Bone)
210 Записывает в bIncludeParent значение false
211 Записывает в bRecursive значение false
212 Записывает в bDefaultChildren значение true
213 Записывает в TypeToSearch значение ERigElementType::All
```

<a id="sym-42394"></a>

## FRigUnit_CollectionChildrenArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 216 · prototype

```
FRigUnit_CollectionChildrenArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42395"></a>

## FRigUnit_CollectionGetAll::FRigUnit_CollectionGetAll

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 253 · function

```
FRigUnit_CollectionGetAll::FRigUnit_CollectionGetAll()
```

Выполняет присваивание TypeToSearch из ERigElementType::All. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в TypeToSearch значение ERigElementType::All
```

<a id="sym-42396"></a>

## FRigUnit_CollectionGetAll::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 258 · prototype

```
FRigUnit_CollectionGetAll::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42397"></a>

## FRigUnit_CollectionReplaceItems::FRigUnit_CollectionReplaceItems

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 278 · function

```
FRigUnit_CollectionReplaceItems::FRigUnit_CollectionReplaceItems()
```

AST · строки 278–283

```
280 Записывает в Old значение New = NAME_None
281 Записывает в RemoveInvalidItems значение false
282 Записывает в bAllowDuplicates значение false
```

<a id="sym-42398"></a>

## FRigUnit_CollectionReplaceItems::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 285 · prototype

```
FRigUnit_CollectionReplaceItems::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42399"></a>

## FRigUnit_CollectionReplaceItems::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 306 · prototype

```
FRigUnit_CollectionReplaceItems::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42400"></a>

## FRigUnit_CollectionReplaceItemsArray::FRigUnit_CollectionReplaceItemsArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 318 · function

```
FRigUnit_CollectionReplaceItemsArray::FRigUnit_CollectionReplaceItemsArray()
```

AST · строки 318–323

```
320 Записывает в Old значение New = NAME_None
321 Записывает в RemoveInvalidItems значение false
322 Записывает в bAllowDuplicates значение false
```

<a id="sym-42401"></a>

## FRigUnit_CollectionReplaceItemsArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 325 · prototype

```
FRigUnit_CollectionReplaceItemsArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42402"></a>

## FRigUnit_CollectionItems::FRigUnit_CollectionItems

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 361 · function

```
FRigUnit_CollectionItems::FRigUnit_CollectionItems()
```

AST · строки 361–365

```
363 Вызывает Items.Add(FRigElementKey(NAME_None, ERigElementType::Bone))
364 Записывает в bAllowDuplicates значение false
```

<a id="sym-42403"></a>

## FRigUnit_CollectionItems::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 367 · prototype

```
FRigUnit_CollectionItems::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42404"></a>

## FRigUnit_CollectionGetItems::FRigUnit_CollectionGetItems

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 391 · function

```
FRigUnit_CollectionGetItems::FRigUnit_CollectionGetItems()
```

AST · строки 391–393

```
392 Пустое тело функции.
```

<a id="sym-42405"></a>

## FRigUnit_CollectionGetItems::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 395 · prototype

```
FRigUnit_CollectionGetItems::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42406"></a>

## FRigUnit_CollectionGetParentIndices::FRigUnit_CollectionGetParentIndices

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 418 · function

```
FRigUnit_CollectionGetParentIndices::FRigUnit_CollectionGetParentIndices()
```

AST · строки 418–420

```
419 Пустое тело функции.
```

<a id="sym-42407"></a>

## FRigUnit_CollectionGetParentIndices::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 422 · prototype

```
FRigUnit_CollectionGetParentIndices::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42408"></a>

## FRigUnit_CollectionGetParentIndices::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 433 · prototype

```
FRigUnit_CollectionGetParentIndices::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42409"></a>

## FRigUnit_CollectionGetParentIndicesItemArray::FRigUnit_CollectionGetParentIndicesItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 448 · function

```
FRigUnit_CollectionGetParentIndicesItemArray::FRigUnit_CollectionGetParentIndicesItemArray()
```

AST · строки 448–450

```
449 Пустое тело функции.
```

<a id="sym-42410"></a>

## FRigUnit_CollectionGetParentIndicesItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 452 · prototype

```
FRigUnit_CollectionGetParentIndicesItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42411"></a>

## FRigUnit_CollectionUnion::FRigUnit_CollectionUnion

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 473 · function

```
FRigUnit_CollectionUnion::FRigUnit_CollectionUnion()
```

Выполняет присваивание bAllowDuplicates из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 473–476

```
475 Записывает в bAllowDuplicates значение false
```

<a id="sym-42412"></a>

## FRigUnit_CollectionUnion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 478 · prototype

```
FRigUnit_CollectionUnion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42413"></a>

## FRigUnit_CollectionUnion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 493 · prototype

```
FRigUnit_CollectionUnion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42414"></a>

## FRigUnit_CollectionIntersection::FRigUnit_CollectionIntersection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 506 · function

```
FRigUnit_CollectionIntersection::FRigUnit_CollectionIntersection()
```

AST · строки 506–508

```
507 Пустое тело функции.
```

<a id="sym-42415"></a>

## FRigUnit_CollectionIntersection::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 510 · prototype

```
FRigUnit_CollectionIntersection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42416"></a>

## FRigUnit_CollectionIntersection::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 522 · prototype

```
FRigUnit_CollectionIntersection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42417"></a>

## FRigUnit_CollectionDifference::FRigUnit_CollectionDifference

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 535 · function

```
FRigUnit_CollectionDifference::FRigUnit_CollectionDifference()
```

AST · строки 535–537

```
536 Пустое тело функции.
```

<a id="sym-42418"></a>

## FRigUnit_CollectionDifference::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 539 · prototype

```
FRigUnit_CollectionDifference::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42419"></a>

## FRigUnit_CollectionDifference::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 551 · prototype

```
FRigUnit_CollectionDifference::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42420"></a>

## FRigUnit_CollectionReverse::FRigUnit_CollectionReverse

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 563 · function

```
FRigUnit_CollectionReverse::FRigUnit_CollectionReverse()
```

AST · строки 563–565

```
564 Пустое тело функции.
```

<a id="sym-42421"></a>

## FRigUnit_CollectionReverse::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 567 · prototype

```
FRigUnit_CollectionReverse::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42422"></a>

## FRigUnit_CollectionReverse::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 576 · prototype

```
FRigUnit_CollectionReverse::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42423"></a>

## FRigUnit_CollectionCount::FRigUnit_CollectionCount

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 588 · function

```
FRigUnit_CollectionCount::FRigUnit_CollectionCount()
```

AST · строки 588–592

```
590 Записывает в Collection значение FRigElementKeyCollection()
591 Записывает в Count значение 0
```

<a id="sym-42424"></a>

## FRigUnit_CollectionCount::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 594 · prototype

```
FRigUnit_CollectionCount::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42425"></a>

## FRigUnit_CollectionCount::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 603 · prototype

```
FRigUnit_CollectionCount::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42426"></a>

## FRigUnit_CollectionItemAtIndex::FRigUnit_CollectionItemAtIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 615 · function

```
FRigUnit_CollectionItemAtIndex::FRigUnit_CollectionItemAtIndex()
```

AST · строки 615–620

```
617 Записывает в Collection значение FRigElementKeyCollection()
618 Записывает в Index значение 0
619 Записывает в Item значение FRigElementKey()
```

<a id="sym-42427"></a>

## FRigUnit_CollectionItemAtIndex::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 622 · prototype

```
FRigUnit_CollectionItemAtIndex::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42428"></a>

## FRigUnit_CollectionItemAtIndex::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 634 · prototype

```
FRigUnit_CollectionItemAtIndex::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42429"></a>

## FRigUnit_CollectionLoop::FRigUnit_CollectionLoop

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 646 · function

```
FRigUnit_CollectionLoop::FRigUnit_CollectionLoop()
```

AST · строки 646–652

```
648 Записывает в BlockToRun значение NAME_None
649 Записывает в Count значение 0
650 Записывает в Index значение 0
651 Записывает в Ratio значение 0.f
```

<a id="sym-42430"></a>

## FRigUnit_CollectionLoop::GetControlFlowBlocks_Impl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 656 · function

```
const TArray<FName> & FRigUnit_CollectionLoop::GetControlFlowBlocks_Impl() const
```

Границы Ctags · строки 656–660

```
658 Объявляет — static const TArray<FName> Blocks = {ExecutePinName, ForLoopCompletedPinName};
659 Возвращает Blocks
```

<a id="sym-42431"></a>

## FRigUnit_CollectionLoop::IsControlFlowBlockSliced

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 662 · function

```
const bool FRigUnit_CollectionLoop::IsControlFlowBlockSliced(const FName & InBlockName) const
```

Результат определяет оператор == для левого операнда InBlockName и правого операнда ExecutePinName.

AST · строки 662–662

```
662 Возвращает InBlockName == ExecutePinName
```

<a id="sym-42432"></a>

## FRigUnit_CollectionLoop::GetNumSlices

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 663 · function

```
int32 FRigUnit_CollectionLoop::GetNumSlices() const
```

AST · строки 663–663

```
663 Возвращает Count
```

<a id="sym-42433"></a>

## FRigUnit_CollectionLoop::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 665 · prototype

```
FRigUnit_CollectionLoop::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42434"></a>

## FRigUnit_CollectionLoop::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 694 · prototype

```
FRigUnit_CollectionLoop::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42435"></a>

## FRigUnit_CollectionAddItem::FRigUnit_CollectionAddItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 706 · function

```
FRigUnit_CollectionAddItem::FRigUnit_CollectionAddItem()
```

AST · строки 706–710

```
708 Записывает в Collection значение Result = FRigElementKeyCollection()
709 Записывает в Item значение FRigElementKey()
```

<a id="sym-42436"></a>

## FRigUnit_CollectionAddItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 712 · prototype

```
FRigUnit_CollectionAddItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42437"></a>

## FRigUnit_CollectionAddItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Collection.h, строка 724 · prototype

```
FRigUnit_CollectionAddItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42438"></a>

## FRigUnit_DynamicHierarchyBase::IsValidToRunInContext

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 19 · prototype

```
UE_API bool FRigUnit_DynamicHierarchyBase::IsValidToRunInContext(const FControlRigExecuteContext & InExecuteContext,bool bAllowOnlyConstructionEvent,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0038.md#sym-37632)

<a id="sym-42439"></a>

## FRigUnit_AddParent::FRigUnit_AddParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 45 · function

```
FRigUnit_AddParent::FRigUnit_AddParent()
```

AST · строки 45–49

```
47 Записывает в Child значение Parent = FRigElementKey(NAME_None, ERigElementType::Control)
48 Записывает в DisplayLabel значение NAME_None
```

<a id="sym-42440"></a>

## FRigUnit_AddParent::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 51 · prototype

```
FRigUnit_AddParent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42441"></a>

## FRigUnit_SetDefaultParent::FRigUnit_SetDefaultParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 81 · function

```
FRigUnit_SetDefaultParent::FRigUnit_SetDefaultParent()
```

AST · строки 81–84

```
83 Записывает в Child значение Parent = FRigElementKey(NAME_None, ERigElementType::Control)
```

<a id="sym-42442"></a>

## FRigUnit_SetDefaultParent::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 86 · prototype

```
FRigUnit_SetDefaultParent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42443"></a>

## FRigUnit_AddAvailableSpaces::FRigUnit_AddAvailableSpaces

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 110 · function

```
FRigUnit_AddAvailableSpaces::FRigUnit_AddAvailableSpaces()
```

AST · строки 110–114

```
112 Записывает в Control значение FRigElementKey(NAME_None, ERigElementType::Control)
113 Записывает в Spaces значение { FRigElementKeyWithLabel(FRigElementKey(NAME_None, ERigElementType::Control), NAME_None)}
```

<a id="sym-42444"></a>

## FRigUnit_AddAvailableSpaces::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 116 · prototype

```
FRigUnit_AddAvailableSpaces::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42445"></a>

## FRigUnit_SetChannelHosts::FRigUnit_SetChannelHosts

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 140 · function

```
FRigUnit_SetChannelHosts::FRigUnit_SetChannelHosts()
```

AST · строки 140–143

```
142 Записывает в Channel значение FRigElementKey(NAME_None, ERigElementType::Control)
```

<a id="sym-42446"></a>

## FRigUnit_SetChannelHosts::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 145 · prototype

```
FRigUnit_SetChannelHosts::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42447"></a>

## FRigUnit_SwitchParent::FRigUnit_SwitchParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 182 · function

```
FRigUnit_SwitchParent::FRigUnit_SwitchParent()
```

AST · строки 182–187

```
184 Записывает в Mode значение ERigSwitchParentMode::ParentItem
185 Записывает в Child значение Parent = FRigElementKey(NAME_None, ERigElementType::Control)
186 Записывает в bMaintainGlobal значение true
```

<a id="sym-42448"></a>

## FRigUnit_SwitchParent::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 189 · prototype

```
FRigUnit_SwitchParent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42449"></a>

## FRigUnit_HierarchyGetParentWeights::FRigUnit_HierarchyGetParentWeights

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 221 · function

```
FRigUnit_HierarchyGetParentWeights::FRigUnit_HierarchyGetParentWeights()
```

AST · строки 221–224

```
223 Записывает в Child значение FRigElementKey(NAME_None, ERigElementType::Control)
```

<a id="sym-42450"></a>

## FRigUnit_HierarchyGetParentWeights::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 226 · prototype

```
FRigUnit_HierarchyGetParentWeights::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42451"></a>

## FRigUnit_HierarchyGetParentWeights::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 247 · prototype

```
FRigUnit_HierarchyGetParentWeights::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42452"></a>

## FRigUnit_HierarchyGetParentWeightsArray::FRigUnit_HierarchyGetParentWeightsArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 259 · function

```
FRigUnit_HierarchyGetParentWeightsArray::FRigUnit_HierarchyGetParentWeightsArray()
```

AST · строки 259–262

```
261 Записывает в Child значение FRigElementKey(NAME_None, ERigElementType::Control)
```

<a id="sym-42453"></a>

## FRigUnit_HierarchyGetParentWeightsArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 264 · prototype

```
FRigUnit_HierarchyGetParentWeightsArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42454"></a>

## FRigUnit_HierarchySetParentWeights::FRigUnit_HierarchySetParentWeights

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 294 · function

```
FRigUnit_HierarchySetParentWeights::FRigUnit_HierarchySetParentWeights()
```

AST · строки 294–297

```
296 Записывает в Child значение FRigElementKey(NAME_None, ERigElementType::Control)
```

<a id="sym-42455"></a>

## FRigUnit_HierarchySetParentWeights::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 299 · prototype

```
FRigUnit_HierarchySetParentWeights::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42456"></a>

## FRigUnit_HierarchyReset::FRigUnit_HierarchyReset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 325 · function

```
FRigUnit_HierarchyReset::FRigUnit_HierarchyReset()
```

AST · строки 325–327

```
326 Пустое тело функции.
```

<a id="sym-42457"></a>

## FRigUnit_HierarchyReset::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 329 · prototype

```
FRigUnit_HierarchyReset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42458"></a>

## FRigUnit_HierarchyImportFromSkeleton::FRigUnit_HierarchyImportFromSkeleton

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 342 · function

```
FRigUnit_HierarchyImportFromSkeleton::FRigUnit_HierarchyImportFromSkeleton()
```

AST · строки 342–347

```
344 Записывает в NameSpace значение NAME_None
345 Записывает в bIncludeCurves значение bIncludeMeshSockets = false
346 Записывает в bIncludeVirtualBones значение true
```

<a id="sym-42459"></a>

## FRigUnit_HierarchyImportFromSkeleton::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 349 · prototype

```
FRigUnit_HierarchyImportFromSkeleton::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42460"></a>

## FRigUnit_HierarchyRemoveElement::FRigUnit_HierarchyRemoveElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 382 · function

```
FRigUnit_HierarchyRemoveElement::FRigUnit_HierarchyRemoveElement()
```

AST · строки 382–386

```
384 Записывает в Item значение FRigElementKey(NAME_None, ERigElementType::Bone)
385 Записывает в bSuccess значение false
```

<a id="sym-42461"></a>

## FRigUnit_HierarchyRemoveElement::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 388 · prototype

```
FRigUnit_HierarchyRemoveElement::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42462"></a>

## FRigUnit_HierarchyAddElement::FRigUnit_HierarchyAddElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 412 · function

```
FRigUnit_HierarchyAddElement::FRigUnit_HierarchyAddElement()
```

AST · строки 412–416

```
414 Записывает в Parent значение Item = FRigElementKey(NAME_None, ERigElementType::Bone)
415 Записывает в Name значение NAME_None
```

<a id="sym-42463"></a>

## FRigUnit_HierarchyAddElement::GetElementTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 418 · function

```
ERigElementType FRigUnit_HierarchyAddElement::GetElementTypeToSpawn() const
```

AST · строки 418–418

```
418 Возвращает ERigElementType::None
```

<a id="sym-42464"></a>

## FRigUnit_HierarchyAddBone::FRigUnit_HierarchyAddBone

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 448 · function

```
FRigUnit_HierarchyAddBone::FRigUnit_HierarchyAddBone()
```

AST · строки 448–453

```
450 Записывает в Name значение TEXT("NewBone")
451 Записывает в Transform значение FTransform::Identity
452 Записывает в Space значение ERigVMTransformSpace::LocalSpace
```

<a id="sym-42465"></a>

## FRigUnit_HierarchyAddBone::GetElementTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 455 · function

```
ERigElementType FRigUnit_HierarchyAddBone::GetElementTypeToSpawn() const
```

AST · строки 455–455

```
455 Возвращает ERigElementType::Bone
```

<a id="sym-42466"></a>

## FRigUnit_HierarchyAddBone::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 469 · prototype

```
FRigUnit_HierarchyAddBone::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42467"></a>

## FRigUnit_HierarchyAddNull::FRigUnit_HierarchyAddNull

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 482 · function

```
FRigUnit_HierarchyAddNull::FRigUnit_HierarchyAddNull()
```

AST · строки 482–487

```
484 Записывает в Name значение TEXT("NewNull")
485 Записывает в Transform значение FTransform::Identity
486 Записывает в Space значение ERigVMTransformSpace::LocalSpace
```

<a id="sym-42468"></a>

## FRigUnit_HierarchyAddNull::GetElementTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 489 · function

```
ERigElementType FRigUnit_HierarchyAddNull::GetElementTypeToSpawn() const
```

AST · строки 489–489

```
489 Возвращает ERigElementType::Null
```

<a id="sym-42469"></a>

## FRigUnit_HierarchyAddNull::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 503 · prototype

```
FRigUnit_HierarchyAddNull::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42470"></a>

## FRigUnit_HierarchyAddControl_Settings::FRigUnit_HierarchyAddControl_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 512 · function

```
FRigUnit_HierarchyAddControl_Settings::FRigUnit_HierarchyAddControl_Settings()
```

AST · строки 512–514

```
513 Инициализирует — : DisplayName(NAME_None), bSelectable(true)
514 Пустое тело функции.
```

<a id="sym-42471"></a>

## FRigUnit_HierarchyAddControl_Settings::~FRigUnit_HierarchyAddControl_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 515 · prototype

```
FRigUnit_HierarchyAddControl_Settings::~FRigUnit_HierarchyAddControl_Settings()
```

Явное объявление · строки 515–515

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-42472"></a>

## FRigUnit_HierarchyAddControl_Settings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 517 · prototype

```
UE_API void FRigUnit_HierarchyAddControl_Settings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37648)

<a id="sym-42473"></a>

## FRigUnit_HierarchyAddControl_Settings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 518 · prototype

```
UE_API void FRigUnit_HierarchyAddControl_Settings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37649)

<a id="sym-42474"></a>

## FRigUnit_HierarchyAddControl_ShapeSettings::FRigUnit_HierarchyAddControl_ShapeSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 532 · function

```
FRigUnit_HierarchyAddControl_ShapeSettings::FRigUnit_HierarchyAddControl_ShapeSettings()
```

AST · строки 532–537

```
533 Инициализирует — : bVisible(true) , Name(TEXT("Default")) , Color(FLinearColor::Red) , Transform(FTransform::Identity)
537 Пустое тело функции.
```

<a id="sym-42475"></a>

## FRigUnit_HierarchyAddControl_ShapeSettings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 539 · prototype

```
UE_API void FRigUnit_HierarchyAddControl_ShapeSettings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37650)

<a id="sym-42476"></a>

## FRigUnit_HierarchyAddControl_ShapeSettings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 540 · prototype

```
UE_API void FRigUnit_HierarchyAddControl_ShapeSettings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37651)

<a id="sym-42477"></a>

## FRigUnit_HierarchyAddControl_ProxySettings::FRigUnit_HierarchyAddControl_ProxySettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 560 · function

```
FRigUnit_HierarchyAddControl_ProxySettings::FRigUnit_HierarchyAddControl_ProxySettings()
```

AST · строки 560–563

```
561 Инициализирует — : bIsProxy(false) , ShapeVisibility(ERigControlVisibility::BasedOnSelection)
563 Пустое тело функции.
```

<a id="sym-42478"></a>

## FRigUnit_HierarchyAddControl_ProxySettings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 565 · prototype

```
UE_API void FRigUnit_HierarchyAddControl_ProxySettings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37652)

<a id="sym-42479"></a>

## FRigUnit_HierarchyAddControl_ProxySettings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 566 · prototype

```
UE_API void FRigUnit_HierarchyAddControl_ProxySettings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37653)

<a id="sym-42480"></a>

## FRigUnit_HierarchyAddControlFloat_LimitSettings::FRigUnit_HierarchyAddControlFloat_LimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 583 · function

```
FRigUnit_HierarchyAddControlFloat_LimitSettings::FRigUnit_HierarchyAddControlFloat_LimitSettings()
```

AST · строки 583–588

```
584 Инициализирует — : Limit(true, true) , MinValue(0.f) , MaxValue(100.f) , bDrawLimits(true)
588 Пустое тело функции.
```

<a id="sym-42481"></a>

## FRigUnit_HierarchyAddControlFloat_LimitSettings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 590 · prototype

```
UE_API void FRigUnit_HierarchyAddControlFloat_LimitSettings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37654)

<a id="sym-42482"></a>

## FRigUnit_HierarchyAddControlFloat_LimitSettings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 591 · prototype

```
UE_API void FRigUnit_HierarchyAddControlFloat_LimitSettings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37655)

<a id="sym-42483"></a>

## FRigUnit_HierarchyAddControlFloat_Settings::FRigUnit_HierarchyAddControlFloat_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 611 · function

```
FRigUnit_HierarchyAddControlFloat_Settings::FRigUnit_HierarchyAddControlFloat_Settings()
```

AST · строки 611–615

```
612 Инициализирует — : FRigUnit_HierarchyAddControl_Settings() , PrimaryAxis(ERigControlAxis::X) , bIsScale(false)
615 Пустое тело функции.
```

<a id="sym-42484"></a>

## FRigUnit_HierarchyAddControlFloat_Settings::~FRigUnit_HierarchyAddControlFloat_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 616 · prototype

```
FRigUnit_HierarchyAddControlFloat_Settings::~FRigUnit_HierarchyAddControlFloat_Settings()
```

Явное объявление · строки 616–616

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-42485"></a>

## FRigUnit_HierarchyAddControlFloat_Settings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 618 · prototype

```
UE_API void FRigUnit_HierarchyAddControlFloat_Settings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37656)

<a id="sym-42486"></a>

## FRigUnit_HierarchyAddControlFloat_Settings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 619 · prototype

```
UE_API void FRigUnit_HierarchyAddControlFloat_Settings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37657)

<a id="sym-42487"></a>

## FRigUnit_HierarchyAddControlElement::FRigUnit_HierarchyAddControlElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 647 · function

```
FRigUnit_HierarchyAddControlElement::FRigUnit_HierarchyAddControlElement()
```

AST · строки 647–651

```
649 Записывает в Name значение TEXT("NewControl")
650 Записывает в OffsetSpace значение ERigVMTransformSpace::LocalSpace
```

<a id="sym-42488"></a>

## FRigUnit_HierarchyAddControlElement::GetElementTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 653 · function

```
ERigElementType FRigUnit_HierarchyAddControlElement::GetElementTypeToSpawn() const
```

AST · строки 653–653

```
653 Возвращает ERigElementType::Control
```

<a id="sym-42489"></a>

## FRigUnit_HierarchyAddControlElement::GetControlTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 654 · function

```
ERigControlType FRigUnit_HierarchyAddControlElement::GetControlTypeToSpawn() const
```

AST · строки 654–654

```
654 Возвращает ERigControlType::Bool
```

<a id="sym-42490"></a>

## FRigUnit_HierarchyAddControlElement::ProjectOffsetTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 670 · prototype

```
UE_API FTransform FRigUnit_HierarchyAddControlElement::ProjectOffsetTransform(const FTransform & InOffsetTransform,ERigVMTransformSpace InOffsetSpace,const FRigElementKey & InParent,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0038.md#sym-37647)

<a id="sym-42491"></a>

## FRigUnit_HierarchyAddControlFloat::FRigUnit_HierarchyAddControlFloat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 682 · function

```
FRigUnit_HierarchyAddControlFloat::FRigUnit_HierarchyAddControlFloat()
```

AST · строки 682–685

```
684 Записывает в InitialValue значение 0.f
```

<a id="sym-42492"></a>

## FRigUnit_HierarchyAddControlFloat::GetControlTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 687 · function

```
ERigControlType FRigUnit_HierarchyAddControlFloat::GetControlTypeToSpawn() const
```

Выбирает возвращаемое выражение по условию Settings.bIsScale. При истинном условии вычисляется ERigControlType::ScaleFloat, при ложном — ERigControlType::Float.

AST · строки 687–687

```
687 Возвращает Settings.bIsScale ? ERigControlType::ScaleFloat : ERigControlType::Float
```

<a id="sym-42493"></a>

## FRigUnit_HierarchyAddControlFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 701 · prototype

```
FRigUnit_HierarchyAddControlFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42494"></a>

## FRigUnit_HierarchyAddControlInteger_LimitSettings::FRigUnit_HierarchyAddControlInteger_LimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 710 · function

```
FRigUnit_HierarchyAddControlInteger_LimitSettings::FRigUnit_HierarchyAddControlInteger_LimitSettings()
```

AST · строки 710–715

```
711 Инициализирует — : Limit(true, true) , MinValue(0) , MaxValue(100) , bDrawLimits(true)
715 Пустое тело функции.
```

<a id="sym-42495"></a>

## FRigUnit_HierarchyAddControlInteger_LimitSettings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 717 · prototype

```
UE_API void FRigUnit_HierarchyAddControlInteger_LimitSettings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37659)

<a id="sym-42496"></a>

## FRigUnit_HierarchyAddControlInteger_LimitSettings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 718 · prototype

```
UE_API void FRigUnit_HierarchyAddControlInteger_LimitSettings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37660)

<a id="sym-42497"></a>

## FRigUnit_HierarchyAddControlInteger_Settings::FRigUnit_HierarchyAddControlInteger_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 738 · function

```
FRigUnit_HierarchyAddControlInteger_Settings::FRigUnit_HierarchyAddControlInteger_Settings()
```

AST · строки 738–741

```
739 Инициализирует — : FRigUnit_HierarchyAddControl_Settings() , PrimaryAxis(ERigControlAxis::X)
741 Пустое тело функции.
```

<a id="sym-42498"></a>

## FRigUnit_HierarchyAddControlInteger_Settings::~FRigUnit_HierarchyAddControlInteger_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 742 · prototype

```
FRigUnit_HierarchyAddControlInteger_Settings::~FRigUnit_HierarchyAddControlInteger_Settings()
```

Явное объявление · строки 742–742

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-42499"></a>

## FRigUnit_HierarchyAddControlInteger_Settings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 744 · prototype

```
UE_API void FRigUnit_HierarchyAddControlInteger_Settings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37661)

<a id="sym-42500"></a>

## FRigUnit_HierarchyAddControlInteger_Settings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 745 · prototype

```
UE_API void FRigUnit_HierarchyAddControlInteger_Settings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37662)

<a id="sym-42501"></a>

## FRigUnit_HierarchyAddControlInteger::FRigUnit_HierarchyAddControlInteger

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 772 · function

```
FRigUnit_HierarchyAddControlInteger::FRigUnit_HierarchyAddControlInteger()
```

Выполняет присваивание InitialValue из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 772–775

```
774 Записывает в InitialValue значение 0
```

<a id="sym-42502"></a>

## FRigUnit_HierarchyAddControlInteger::GetControlTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 777 · function

```
ERigControlType FRigUnit_HierarchyAddControlInteger::GetControlTypeToSpawn() const
```

AST · строки 777–777

```
777 Возвращает ERigControlType::Integer
```

<a id="sym-42503"></a>

## FRigUnit_HierarchyAddControlInteger::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 791 · prototype

```
FRigUnit_HierarchyAddControlInteger::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42504"></a>

## FRigUnit_HierarchyAddControlVector2D_LimitSettings::FRigUnit_HierarchyAddControlVector2D_LimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 800 · function

```
FRigUnit_HierarchyAddControlVector2D_LimitSettings::FRigUnit_HierarchyAddControlVector2D_LimitSettings()
```

AST · строки 800–806

```
801 Инициализирует — : LimitX(true, true) , LimitY(true, true) , MinValue(FVector2D::ZeroVector) , MaxValue(FVector2D(1.f, 1.f)) , bDrawLimits(true)
806 Пустое тело функции.
```

<a id="sym-42505"></a>

## FRigUnit_HierarchyAddControlVector2D_LimitSettings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 808 · prototype

```
UE_API void FRigUnit_HierarchyAddControlVector2D_LimitSettings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37664)

<a id="sym-42506"></a>

## FRigUnit_HierarchyAddControlVector2D_LimitSettings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 809 · prototype

```
UE_API void FRigUnit_HierarchyAddControlVector2D_LimitSettings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37665)

<a id="sym-42507"></a>

## FRigUnit_HierarchyAddControlVector2D_Settings::FRigUnit_HierarchyAddControlVector2D_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 832 · function

```
FRigUnit_HierarchyAddControlVector2D_Settings::FRigUnit_HierarchyAddControlVector2D_Settings()
```

AST · строки 832–837

```
833 Инициализирует — : FRigUnit_HierarchyAddControl_Settings() , PrimaryAxis(ERigControlAxis::X)
836 Вызывает FilteredChannels.Reset()
```

<a id="sym-42508"></a>

## FRigUnit_HierarchyAddControlVector2D_Settings::~FRigUnit_HierarchyAddControlVector2D_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 838 · prototype

```
FRigUnit_HierarchyAddControlVector2D_Settings::~FRigUnit_HierarchyAddControlVector2D_Settings()
```

Явное объявление · строки 838–838

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-42509"></a>

## FRigUnit_HierarchyAddControlVector2D_Settings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 840 · prototype

```
UE_API void FRigUnit_HierarchyAddControlVector2D_Settings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37666)

<a id="sym-42510"></a>

## FRigUnit_HierarchyAddControlVector2D_Settings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 841 · prototype

```
UE_API void FRigUnit_HierarchyAddControlVector2D_Settings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37667)

<a id="sym-42511"></a>

## FRigUnit_HierarchyAddControlVector2D::FRigUnit_HierarchyAddControlVector2D

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 868 · function

```
FRigUnit_HierarchyAddControlVector2D::FRigUnit_HierarchyAddControlVector2D()
```

Выполняет присваивание InitialValue из FVector2D::ZeroVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 868–871

```
870 Записывает в InitialValue значение FVector2D::ZeroVector
```

<a id="sym-42512"></a>

## FRigUnit_HierarchyAddControlVector2D::GetControlTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 873 · function

```
ERigControlType FRigUnit_HierarchyAddControlVector2D::GetControlTypeToSpawn() const
```

AST · строки 873–873

```
873 Возвращает ERigControlType::Vector2D
```

<a id="sym-42513"></a>

## FRigUnit_HierarchyAddControlVector2D::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 887 · prototype

```
FRigUnit_HierarchyAddControlVector2D::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42514"></a>

## FRigUnit_HierarchyAddControlVector_LimitSettings::FRigUnit_HierarchyAddControlVector_LimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 896 · function

```
FRigUnit_HierarchyAddControlVector_LimitSettings::FRigUnit_HierarchyAddControlVector_LimitSettings()
```

AST · строки 896–903

```
897 Инициализирует — : LimitX(false, false) , LimitY(false, false) , LimitZ(false, false) , MinValue(FVector::ZeroVector) , MaxValue(FVector::OneVector) , bDrawLimits(true)
903 Пустое тело функции.
```

<a id="sym-42515"></a>

## FRigUnit_HierarchyAddControlVector_LimitSettings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 905 · prototype

```
UE_API void FRigUnit_HierarchyAddControlVector_LimitSettings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37669)

<a id="sym-42516"></a>

## FRigUnit_HierarchyAddControlVector_LimitSettings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 906 · prototype

```
UE_API void FRigUnit_HierarchyAddControlVector_LimitSettings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37670)

<a id="sym-42517"></a>

## FRigUnit_HierarchyAddControlVector_Settings::FRigUnit_HierarchyAddControlVector_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 932 · function

```
FRigUnit_HierarchyAddControlVector_Settings::FRigUnit_HierarchyAddControlVector_Settings()
```

AST · строки 932–938

```
933 Инициализирует — : FRigUnit_HierarchyAddControl_Settings() , InitialSpace(ERigVMTransformSpace::LocalSpace) , bIsPosition(true)
937 Вызывает FilteredChannels.Reset()
```

<a id="sym-42518"></a>

## FRigUnit_HierarchyAddControlVector_Settings::~FRigUnit_HierarchyAddControlVector_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 939 · prototype

```
FRigUnit_HierarchyAddControlVector_Settings::~FRigUnit_HierarchyAddControlVector_Settings()
```

Явное объявление · строки 939–939

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-42519"></a>

## FRigUnit_HierarchyAddControlVector_Settings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 941 · prototype

```
UE_API void FRigUnit_HierarchyAddControlVector_Settings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37671)

<a id="sym-42520"></a>

## FRigUnit_HierarchyAddControlVector_Settings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 942 · prototype

```
UE_API void FRigUnit_HierarchyAddControlVector_Settings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37672)

<a id="sym-42521"></a>

## FRigUnit_HierarchyAddControlVector::FRigUnit_HierarchyAddControlVector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 972 · function

```
FRigUnit_HierarchyAddControlVector::FRigUnit_HierarchyAddControlVector()
```

Выполняет присваивание InitialValue из FVector::ZeroVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 972–975

```
974 Записывает в InitialValue значение FVector::ZeroVector
```

<a id="sym-42522"></a>

## FRigUnit_HierarchyAddControlVector::GetControlTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 977 · function

```
ERigControlType FRigUnit_HierarchyAddControlVector::GetControlTypeToSpawn() const
```

Выбирает возвращаемое выражение по условию Settings.bIsPosition. При истинном условии вычисляется ERigControlType::Position, при ложном — ERigControlType::Scale.

AST · строки 977–980

```
979 Возвращает Settings.bIsPosition ? ERigControlType::Position : ERigControlType::Scale
```

<a id="sym-42523"></a>

## FRigUnit_HierarchyAddControlVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 994 · prototype

```
FRigUnit_HierarchyAddControlVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42524"></a>

## FRigUnit_HierarchyAddControlRotator_LimitSettings::FRigUnit_HierarchyAddControlRotator_LimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1003 · function

```
FRigUnit_HierarchyAddControlRotator_LimitSettings::FRigUnit_HierarchyAddControlRotator_LimitSettings()
```

AST · строки 1003–1010

```
1004 Инициализирует — : LimitPitch(false, false) , LimitYaw(false, false) , LimitRoll(false, false) , MinValue(FRotator(-180.f, -180.f, -180.f)) , MaxValue(FRotator(180.f, 180.f, 180.f)) , bDrawLimits(true)
1010 Пустое тело функции.
```

<a id="sym-42525"></a>

## FRigUnit_HierarchyAddControlRotator_LimitSettings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1012 · prototype

```
UE_API void FRigUnit_HierarchyAddControlRotator_LimitSettings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37674)

<a id="sym-42526"></a>

## FRigUnit_HierarchyAddControlRotator_LimitSettings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1013 · prototype

```
UE_API void FRigUnit_HierarchyAddControlRotator_LimitSettings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37675)

<a id="sym-42527"></a>

## FRigUnit_HierarchyAddControlRotator_Settings::FRigUnit_HierarchyAddControlRotator_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1039 · function

```
FRigUnit_HierarchyAddControlRotator_Settings::FRigUnit_HierarchyAddControlRotator_Settings()
```

AST · строки 1039–1046

```
1040 Инициализирует — : FRigUnit_HierarchyAddControl_Settings() , InitialSpace(ERigVMTransformSpace::LocalSpace) , bUsePreferredRotationOrder(false) , PreferredRotationOrder(EEulerRotationOrder::YZX)
1045 Вызывает FilteredChannels.Reset()
```

<a id="sym-42528"></a>

## FRigUnit_HierarchyAddControlRotator_Settings::~FRigUnit_HierarchyAddControlRotator_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1047 · prototype

```
FRigUnit_HierarchyAddControlRotator_Settings::~FRigUnit_HierarchyAddControlRotator_Settings()
```

Явное объявление · строки 1047–1047

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-42529"></a>

## FRigUnit_HierarchyAddControlRotator_Settings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1049 · prototype

```
UE_API void FRigUnit_HierarchyAddControlRotator_Settings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37676)

<a id="sym-42530"></a>

## FRigUnit_HierarchyAddControlRotator_Settings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1050 · prototype

```
UE_API void FRigUnit_HierarchyAddControlRotator_Settings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37677)

<a id="sym-42531"></a>

## FRigUnit_HierarchyAddControlRotator::FRigUnit_HierarchyAddControlRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1083 · function

```
FRigUnit_HierarchyAddControlRotator::FRigUnit_HierarchyAddControlRotator()
```

Выполняет присваивание InitialValue из FRotator::ZeroRotator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1083–1086

```
1085 Записывает в InitialValue значение FRotator::ZeroRotator
```

<a id="sym-42532"></a>

## FRigUnit_HierarchyAddControlRotator::GetControlTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1088 · function

```
ERigControlType FRigUnit_HierarchyAddControlRotator::GetControlTypeToSpawn() const
```

AST · строки 1088–1088

```
1088 Возвращает ERigControlType::Rotator
```

<a id="sym-42533"></a>

## FRigUnit_HierarchyAddControlRotator::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1102 · prototype

```
FRigUnit_HierarchyAddControlRotator::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42534"></a>

## FRigUnit_HierarchyAddControlTransform_LimitSettings::FRigUnit_HierarchyAddControlTransform_LimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1111 · function

```
FRigUnit_HierarchyAddControlTransform_LimitSettings::FRigUnit_HierarchyAddControlTransform_LimitSettings()
```

AST · строки 1111–1124

```
1112 Инициализирует — : LimitTranslationX(false, false) , LimitTranslationY(false, false) , LimitTranslationZ(false, false) , LimitPitch(false, false) , LimitYaw(false, false) , LimitRoll(false, false) , LimitScaleX(false, false) , LimitScaleY(false, false) , LimitScaleZ(false, false) , MinValue(FEulerTransform(FVector(-100.f, -100.f, -100.f), FRotator(-180.f, -180.f, -180.f), FVector(0.f, 0.f, 0.f))) , MaxValue(FEulerTransform(FVector(100.f, 100.f, 100.f), FRotator(180.f, 180.f, 180.f), FVector(10.f, 10.f, 10.f))) , bDrawLimits(true)
1124 Пустое тело функции.
```

<a id="sym-42535"></a>

## FRigUnit_HierarchyAddControlTransform_LimitSettings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1126 · prototype

```
UE_API void FRigUnit_HierarchyAddControlTransform_LimitSettings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37679)

<a id="sym-42536"></a>

## FRigUnit_HierarchyAddControlTransform_LimitSettings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1127 · prototype

```
UE_API void FRigUnit_HierarchyAddControlTransform_LimitSettings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37680)

<a id="sym-42537"></a>

## FRigUnit_HierarchyAddControlTransform_Settings::FRigUnit_HierarchyAddControlTransform_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1172 · function

```
FRigUnit_HierarchyAddControlTransform_Settings::FRigUnit_HierarchyAddControlTransform_Settings()
```

AST · строки 1172–1179

```
1173 Инициализирует — : FRigUnit_HierarchyAddControl_Settings() , InitialSpace(ERigVMTransformSpace::LocalSpace) , bUsePreferredRotationOrder(false) , PreferredRotationOrder(EEulerRotationOrder::YZX)
1178 Вызывает FilteredChannels.Reset()
```

<a id="sym-42538"></a>

## FRigUnit_HierarchyAddControlTransform_Settings::~FRigUnit_HierarchyAddControlTransform_Settings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1180 · prototype

```
FRigUnit_HierarchyAddControlTransform_Settings::~FRigUnit_HierarchyAddControlTransform_Settings()
```

Явное объявление · строки 1180–1180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-42539"></a>

## FRigUnit_HierarchyAddControlTransform_Settings::ConfigureFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1182 · prototype

```
UE_API void FRigUnit_HierarchyAddControlTransform_Settings::ConfigureFrom(const FRigControlElement * InControlElement,const FRigControlSettings & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37681)

<a id="sym-42540"></a>

## FRigUnit_HierarchyAddControlTransform_Settings::Configure

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1183 · prototype

```
UE_API void FRigUnit_HierarchyAddControlTransform_Settings::Configure(FRigControlSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37682)

<a id="sym-42541"></a>

## FRigUnit_HierarchyAddControlTransform::FRigUnit_HierarchyAddControlTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1217 · function

```
FRigUnit_HierarchyAddControlTransform::FRigUnit_HierarchyAddControlTransform()
```

Выполняет присваивание InitialValue из FTransform::Identity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1217–1220

```
1219 Записывает в InitialValue значение FTransform::Identity
```

<a id="sym-42542"></a>

## FRigUnit_HierarchyAddControlTransform::GetControlTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1222 · function

```
ERigControlType FRigUnit_HierarchyAddControlTransform::GetControlTypeToSpawn() const
```

AST · строки 1222–1222

```
1222 Возвращает ERigControlType::EulerTransform
```

<a id="sym-42543"></a>

## FRigUnit_HierarchyAddControlTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1236 · prototype

```
FRigUnit_HierarchyAddControlTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42544"></a>

## FRigUnit_HierarchyAddAnimationChannelEmptyLimitSettings::FRigUnit_HierarchyAddAnimationChannelEmptyLimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1245 · function

```
FRigUnit_HierarchyAddAnimationChannelEmptyLimitSettings::FRigUnit_HierarchyAddAnimationChannelEmptyLimitSettings()
```

AST · строки 1245–1246

```
1246 Пустое тело функции.
```

<a id="sym-42545"></a>

## FRigUnit_HierarchyAddAnimationChannelBool::FRigUnit_HierarchyAddAnimationChannelBool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1258 · function

```
FRigUnit_HierarchyAddAnimationChannelBool::FRigUnit_HierarchyAddAnimationChannelBool()
```

AST · строки 1258–1264

```
1260 Записывает в Name значение TEXT("NewChannel")
1261 Записывает в InitialValue значение false
1262 Записывает в MinimumValue значение false
1263 Записывает в MaximumValue значение true
```

<a id="sym-42546"></a>

## FRigUnit_HierarchyAddAnimationChannelBool::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1290 · prototype

```
FRigUnit_HierarchyAddAnimationChannelBool::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42547"></a>

## FRigUnit_HierarchyAddAnimationChannelSingleLimitSettings::FRigUnit_HierarchyAddAnimationChannelSingleLimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1299 · function

```
FRigUnit_HierarchyAddAnimationChannelSingleLimitSettings::FRigUnit_HierarchyAddAnimationChannelSingleLimitSettings()
```

AST · строки 1299–1301

```
1300 Инициализирует — : Enabled(true)
1301 Пустое тело функции.
```

<a id="sym-42548"></a>

## FRigUnit_HierarchyAddAnimationChannelFloat::FRigUnit_HierarchyAddAnimationChannelFloat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1316 · function

```
FRigUnit_HierarchyAddAnimationChannelFloat::FRigUnit_HierarchyAddAnimationChannelFloat()
```

AST · строки 1316–1322

```
1318 Записывает в Name значение TEXT("NewChannel")
1319 Записывает в InitialValue значение 0.f
1320 Записывает в MinimumValue значение 0.f
1321 Записывает в MaximumValue значение 1.f
```

<a id="sym-42549"></a>

## FRigUnit_HierarchyAddAnimationChannelFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1348 · prototype

```
FRigUnit_HierarchyAddAnimationChannelFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42550"></a>

## FRigUnit_HierarchyAddAnimationChannelScaleFloat::FRigUnit_HierarchyAddAnimationChannelScaleFloat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1361 · function

```
FRigUnit_HierarchyAddAnimationChannelScaleFloat::FRigUnit_HierarchyAddAnimationChannelScaleFloat()
```

AST · строки 1361–1367

```
1363 Записывает в Name значение TEXT("NewChannel")
1364 Записывает в InitialValue значение 1.f
1365 Записывает в MinimumValue значение 0.f
1366 Записывает в MaximumValue значение 10.f
```

<a id="sym-42551"></a>

## FRigUnit_HierarchyAddAnimationChannelScaleFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1393 · prototype

```
FRigUnit_HierarchyAddAnimationChannelScaleFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42552"></a>

## FRigUnit_HierarchyAddAnimationChannelInteger::FRigUnit_HierarchyAddAnimationChannelInteger

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1406 · function

```
FRigUnit_HierarchyAddAnimationChannelInteger::FRigUnit_HierarchyAddAnimationChannelInteger()
```

AST · строки 1406–1412

```
1408 Записывает в Name значение TEXT("NewChannel")
1409 Записывает в InitialValue значение 0
1410 Записывает в MinimumValue значение 0
1411 Записывает в MaximumValue значение 100
```

<a id="sym-42553"></a>

## FRigUnit_HierarchyAddAnimationChannelInteger::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1444 · prototype

```
FRigUnit_HierarchyAddAnimationChannelInteger::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42554"></a>

## FRigUnit_HierarchyAddAnimationChannel2DLimitSettings::FRigUnit_HierarchyAddAnimationChannel2DLimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1453 · function

```
FRigUnit_HierarchyAddAnimationChannel2DLimitSettings::FRigUnit_HierarchyAddAnimationChannel2DLimitSettings()
```

AST · строки 1453–1456

```
1454 Инициализирует — : X(true) , Y(true)
1456 Пустое тело функции.
```

<a id="sym-42555"></a>

## FRigUnit_HierarchyAddAnimationChannelVector2D::FRigUnit_HierarchyAddAnimationChannelVector2D

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1474 · function

```
FRigUnit_HierarchyAddAnimationChannelVector2D::FRigUnit_HierarchyAddAnimationChannelVector2D()
```

AST · строки 1474–1480

```
1476 Записывает в Name значение TEXT("NewChannel")
1477 Записывает в InitialValue значение FVector2D::ZeroVector
1478 Записывает в MinimumValue значение FVector2D::ZeroVector
1479 Записывает в MaximumValue значение FVector2D(1.f, 1.f)
```

<a id="sym-42556"></a>

## FRigUnit_HierarchyAddAnimationChannelVector2D::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1506 · prototype

```
FRigUnit_HierarchyAddAnimationChannelVector2D::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42557"></a>

## FRigUnit_HierarchyAddAnimationChannelVectorLimitSettings::FRigUnit_HierarchyAddAnimationChannelVectorLimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1515 · function

```
FRigUnit_HierarchyAddAnimationChannelVectorLimitSettings::FRigUnit_HierarchyAddAnimationChannelVectorLimitSettings()
```

AST · строки 1515–1519

```
1516 Инициализирует — : X(true) , Y(true) , Z(true)
1519 Пустое тело функции.
```

<a id="sym-42558"></a>

## FRigUnit_HierarchyAddAnimationChannelVector::FRigUnit_HierarchyAddAnimationChannelVector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1540 · function

```
FRigUnit_HierarchyAddAnimationChannelVector::FRigUnit_HierarchyAddAnimationChannelVector()
```

AST · строки 1540–1546

```
1542 Записывает в Name значение TEXT("NewChannel")
1543 Записывает в InitialValue значение FVector::ZeroVector
1544 Записывает в MinimumValue значение FVector::ZeroVector
1545 Записывает в MaximumValue значение FVector(1.f, 1.f, 1.f)
```

<a id="sym-42559"></a>

## FRigUnit_HierarchyAddAnimationChannelVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1572 · prototype

```
FRigUnit_HierarchyAddAnimationChannelVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42560"></a>

## FRigUnit_HierarchyAddAnimationChannelScaleVector::FRigUnit_HierarchyAddAnimationChannelScaleVector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1585 · function

```
FRigUnit_HierarchyAddAnimationChannelScaleVector::FRigUnit_HierarchyAddAnimationChannelScaleVector()
```

AST · строки 1585–1591

```
1587 Записывает в Name значение TEXT("NewChannel")
1588 Записывает в InitialValue значение FVector::OneVector
1589 Записывает в MinimumValue значение FVector::ZeroVector
1590 Записывает в MaximumValue значение FVector(10.f, 10.f, 10.f)
```

<a id="sym-42561"></a>

## FRigUnit_HierarchyAddAnimationChannelScaleVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1617 · prototype

```
FRigUnit_HierarchyAddAnimationChannelScaleVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42562"></a>

## FRigUnit_HierarchyAddAnimationChannelRotatorLimitSettings::FRigUnit_HierarchyAddAnimationChannelRotatorLimitSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1627 · function

```
FRigUnit_HierarchyAddAnimationChannelRotatorLimitSettings::FRigUnit_HierarchyAddAnimationChannelRotatorLimitSettings()
```

AST · строки 1627–1631

```
1628 Инициализирует — : Pitch(true) , Yaw(true) , Roll(true)
1631 Пустое тело функции.
```

<a id="sym-42563"></a>

## FRigUnit_HierarchyAddAnimationChannelRotator::FRigUnit_HierarchyAddAnimationChannelRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1652 · function

```
FRigUnit_HierarchyAddAnimationChannelRotator::FRigUnit_HierarchyAddAnimationChannelRotator()
```

AST · строки 1652–1658

```
1654 Записывает в Name значение TEXT("NewChannel")
1655 Записывает в InitialValue значение FRotator::ZeroRotator
1656 Записывает в MinimumValue значение FRotator(-180.f, -180.f, -180.f)
1657 Записывает в MaximumValue значение FRotator(180.f, 180.f, 180.f)
```

<a id="sym-42564"></a>

## FRigUnit_HierarchyAddAnimationChannelRotator::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1684 · prototype

```
FRigUnit_HierarchyAddAnimationChannelRotator::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42565"></a>

## FRigUnit_HierarchyGetShapeSettings::FRigUnit_HierarchyGetShapeSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1696 · function

```
FRigUnit_HierarchyGetShapeSettings::FRigUnit_HierarchyGetShapeSettings()
```

AST · строки 1696–1699

```
1698 Записывает в Item значение FRigElementKey(NAME_None, ERigElementType::Control)
```

<a id="sym-42566"></a>

## FRigUnit_HierarchyGetShapeSettings::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1713 · prototype

```
FRigUnit_HierarchyGetShapeSettings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42567"></a>

## FRigUnit_HierarchySetShapeSettings::FRigUnit_HierarchySetShapeSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1726 · function

```
FRigUnit_HierarchySetShapeSettings::FRigUnit_HierarchySetShapeSettings()
```

AST · строки 1726–1729

```
1728 Записывает в Item значение FRigElementKey(NAME_None, ERigElementType::Control)
```

<a id="sym-42568"></a>

## FRigUnit_HierarchySetShapeSettings::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1743 · prototype

```
FRigUnit_HierarchySetShapeSettings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42569"></a>

## FRigUnit_HierarchyAddSocket::FRigUnit_HierarchyAddSocket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1756 · function

```
FRigUnit_HierarchyAddSocket::FRigUnit_HierarchyAddSocket()
```

AST · строки 1756–1763

```
1758 Записывает в Name значение TEXT("NewSocket")
1759 Записывает в Transform значение FTransform::Identity
1760 Записывает в Space значение ERigVMTransformSpace::LocalSpace
1761 Записывает в Color значение FLinearColor::White
1762 Записывает в Description значение FString()
```

<a id="sym-42570"></a>

## FRigUnit_HierarchyAddSocket::GetElementTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1765 · function

```
ERigElementType FRigUnit_HierarchyAddSocket::GetElementTypeToSpawn() const
```

AST · строки 1765–1765

```
1765 Возвращает ERigElementType::Socket
```

<a id="sym-42571"></a>

## FRigUnit_HierarchyAddSocket::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_DynamicHierarchy.h, строка 1791 · prototype

```
FRigUnit_HierarchyAddSocket::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42572"></a>

## FRigUnit_HierarchyGetParent::FRigUnit_HierarchyGetParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 37 · function

```
FRigUnit_HierarchyGetParent::FRigUnit_HierarchyGetParent()
```

AST · строки 37–42

```
39 Записывает в Child значение Parent = FRigElementKey(NAME_None, ERigElementType::Bone)
40 Записывает в bDefaultParent значение true
41 Записывает в CachedChild значение CachedParent = FCachedRigElement()
```

<a id="sym-42573"></a>

## FRigUnit_HierarchyGetParent::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 44 · prototype

```
FRigUnit_HierarchyGetParent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42574"></a>

## FRigUnit_HierarchyGetParents::FRigUnit_HierarchyGetParents

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 76 · function

```
FRigUnit_HierarchyGetParents::FRigUnit_HierarchyGetParents()
```

AST · строки 76–83

```
78 Записывает в Child значение FRigElementKey(NAME_None, ERigElementType::Bone)
79 Записывает в CachedChild значение FCachedRigElement()
80 Записывает в Parents значение CachedParents = FRigElementKeyCollection()
81 Записывает в bIncludeChild значение false
82 Записывает в bReverse значение false
```

<a id="sym-42575"></a>

## FRigUnit_HierarchyGetParents::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 85 · prototype

```
FRigUnit_HierarchyGetParents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42576"></a>

## FRigUnit_HierarchyGetParents::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 112 · prototype

```
FRigUnit_HierarchyGetParents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42577"></a>

## FRigUnit_HierarchyGetParentsItemArray::FRigUnit_HierarchyGetParentsItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 124 · function

```
FRigUnit_HierarchyGetParentsItemArray::FRigUnit_HierarchyGetParentsItemArray()
```

AST · строки 124–132

```
126 Записывает в Child значение FRigElementKey(NAME_None, ERigElementType::Bone)
127 Записывает в CachedChild значение FCachedRigElement()
128 Записывает в CachedParents значение FRigElementKeyCollection()
129 Записывает в bIncludeChild значение false
130 Записывает в bReverse значение false
131 Записывает в bDefaultParent значение true
```

<a id="sym-42578"></a>

## FRigUnit_HierarchyGetParentsItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 134 · prototype

```
FRigUnit_HierarchyGetParentsItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42579"></a>

## FRigUnit_HierarchyGetChildren::FRigUnit_HierarchyGetChildren

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 175 · function

```
FRigUnit_HierarchyGetChildren::FRigUnit_HierarchyGetChildren()
```

AST · строки 175–182

```
177 Записывает в Parent значение FRigElementKey(NAME_None, ERigElementType::Bone)
178 Записывает в CachedParent значение FCachedRigElement()
179 Записывает в Children значение CachedChildren = FRigElementKeyCollection()
180 Записывает в bIncludeParent значение false
181 Записывает в bRecursive значение false
```

<a id="sym-42580"></a>

## FRigUnit_HierarchyGetChildren::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 184 · prototype

```
FRigUnit_HierarchyGetChildren::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42581"></a>

## FRigUnit_HierarchyGetChildren::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 207 · prototype

```
FRigUnit_HierarchyGetChildren::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42582"></a>

## FRigUnit_HierarchyGetSiblings::FRigUnit_HierarchyGetSiblings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 219 · function

```
FRigUnit_HierarchyGetSiblings::FRigUnit_HierarchyGetSiblings()
```

AST · строки 219–225

```
221 Записывает в Item значение FRigElementKey(NAME_None, ERigElementType::Bone)
222 Записывает в CachedItem значение FCachedRigElement()
223 Записывает в Siblings значение CachedSiblings = FRigElementKeyCollection()
224 Записывает в bIncludeItem значение false
```

<a id="sym-42583"></a>

## FRigUnit_HierarchyGetSiblings::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 227 · prototype

```
FRigUnit_HierarchyGetSiblings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42584"></a>

## FRigUnit_HierarchyGetSiblings::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 247 · prototype

```
FRigUnit_HierarchyGetSiblings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42585"></a>

## FRigUnit_HierarchyGetSiblingsItemArray::FRigUnit_HierarchyGetSiblingsItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 259 · function

```
FRigUnit_HierarchyGetSiblingsItemArray::FRigUnit_HierarchyGetSiblingsItemArray()
```

AST · строки 259–266

```
261 Записывает в Item значение FRigElementKey(NAME_None, ERigElementType::Bone)
262 Записывает в CachedItem значение FCachedRigElement()
263 Записывает в CachedSiblings значение FRigElementKeyCollection()
264 Записывает в bIncludeItem значение false
265 Записывает в bDefaultSiblings значение true
```

<a id="sym-42586"></a>

## FRigUnit_HierarchyGetSiblingsItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 268 · prototype

```
FRigUnit_HierarchyGetSiblingsItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42587"></a>

## FRigUnit_HierarchyGetChainItemArray::FRigUnit_HierarchyGetChainItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 305 · function

```
FRigUnit_HierarchyGetChainItemArray::FRigUnit_HierarchyGetChainItemArray()
```

AST · строки 305–312

```
307 Записывает в Start значение End = FRigElementKey(NAME_None, ERigElementType::Bone)
308 Записывает в CachedStart значение CachedEnd = FCachedRigElement()
309 Записывает в CachedChain значение FRigElementKeyCollection()
310 Записывает в bIncludeStart значение bIncludeEnd = true
311 Записывает в bReverse значение false
```

<a id="sym-42588"></a>

## FRigUnit_HierarchyGetChainItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 314 · prototype

```
FRigUnit_HierarchyGetChainItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42589"></a>

## FRigUnit_HierarchyGetPose::FRigUnit_HierarchyGetPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 362 · function

```
FRigUnit_HierarchyGetPose::FRigUnit_HierarchyGetPose()
```

AST · строки 362–368

```
364 Записывает в Initial значение false
365 Записывает в ElementType значение ERigElementType::All
366 Записывает в ItemsToGet значение FRigElementKeyCollection()
367 Записывает в Pose значение FRigPose()
```

<a id="sym-42590"></a>

## FRigUnit_HierarchyGetPose::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 370 · prototype

```
FRigUnit_HierarchyGetPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42591"></a>

## FRigUnit_HierarchyGetPose::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 386 · prototype

```
FRigUnit_HierarchyGetPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42592"></a>

## FRigUnit_HierarchyGetPoseItemArray::FRigUnit_HierarchyGetPoseItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 398 · function

```
FRigUnit_HierarchyGetPoseItemArray::FRigUnit_HierarchyGetPoseItemArray()
```

AST · строки 398–403

```
400 Записывает в Initial значение false
401 Записывает в ElementType значение ERigElementType::All
402 Записывает в Pose значение FRigPose()
```

<a id="sym-42593"></a>

## FRigUnit_HierarchyGetPoseItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 405 · prototype

```
FRigUnit_HierarchyGetPoseItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42594"></a>

## FRigUnit_HierarchySetPose::FRigUnit_HierarchySetPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 434 · function

```
FRigUnit_HierarchySetPose::FRigUnit_HierarchySetPose()
```

AST · строки 434–441

```
436 Записывает в Pose значение FRigPose()
437 Записывает в ElementType значение ERigElementType::All
438 Записывает в Space значение ERigVMTransformSpace::LocalSpace
439 Записывает в ItemsToSet значение FRigElementKeyCollection()
440 Записывает в Weight значение 1.f
```

<a id="sym-42595"></a>

## FRigUnit_HierarchySetPose::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 443 · prototype

```
FRigUnit_HierarchySetPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42596"></a>

## FRigUnit_HierarchySetPose::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 462 · prototype

```
FRigUnit_HierarchySetPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42597"></a>

## FRigUnit_HierarchySetPoseItemArray::FRigUnit_HierarchySetPoseItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 474 · function

```
FRigUnit_HierarchySetPoseItemArray::FRigUnit_HierarchySetPoseItemArray()
```

AST · строки 474–480

```
476 Записывает в Pose значение FRigPose()
477 Записывает в ElementType значение ERigElementType::All
478 Записывает в Space значение ERigVMTransformSpace::LocalSpace
479 Записывает в Weight значение 1.f
```

<a id="sym-42598"></a>

## FRigUnit_HierarchySetPoseItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 482 · prototype

```
FRigUnit_HierarchySetPoseItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42599"></a>

## FRigUnit_PoseIsEmpty::FRigUnit_PoseIsEmpty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 514 · function

```
FRigUnit_PoseIsEmpty::FRigUnit_PoseIsEmpty()
```

AST · строки 514–518

```
516 Записывает в Pose значение FRigPose()
517 Записывает в IsEmpty значение true
```

<a id="sym-42600"></a>

## FRigUnit_PoseIsEmpty::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 520 · prototype

```
FRigUnit_PoseIsEmpty::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42601"></a>

## FRigUnit_PoseGetItems::FRigUnit_PoseGetItems

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 540 · function

```
FRigUnit_PoseGetItems::FRigUnit_PoseGetItems()
```

AST · строки 540–545

```
542 Записывает в Pose значение FRigPose()
543 Записывает в ElementType значение ERigElementType::All
544 Записывает в Items значение FRigElementKeyCollection()
```

<a id="sym-42602"></a>

## FRigUnit_PoseGetItems::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 547 · prototype

```
FRigUnit_PoseGetItems::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42603"></a>

## FRigUnit_PoseGetItems::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 559 · prototype

```
FRigUnit_PoseGetItems::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42604"></a>

## FRigUnit_PoseGetItemsItemArray::FRigUnit_PoseGetItemsItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 571 · function

```
FRigUnit_PoseGetItemsItemArray::FRigUnit_PoseGetItemsItemArray()
```

AST · строки 571–575

```
573 Записывает в Pose значение FRigPose()
574 Записывает в ElementType значение ERigElementType::All
```

<a id="sym-42605"></a>

## FRigUnit_PoseGetItemsItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 577 · prototype

```
FRigUnit_PoseGetItemsItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42606"></a>

## FRigUnit_PoseGetDelta::FRigUnit_PoseGetDelta

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 601 · function

```
FRigUnit_PoseGetDelta::FRigUnit_PoseGetDelta()
```

AST · строки 601–610

```
603 Записывает в PoseA значение PoseB = FRigPose()
604 Записывает в ElementType значение ERigElementType::All
605 Записывает в Space значение ERigVMTransformSpace::LocalSpace
606 Записывает в ItemsToCompare значение ItemsWithDelta = FRigElementKeyCollection()
607 Записывает в PositionThreshold значение 0.1f
608 Записывает в RotationThreshold значение ScaleThreshold = CurveThreshold = 0.f
609 Записывает в PosesAreEqual значение false
```

<a id="sym-42607"></a>

## FRigUnit_PoseGetDelta::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 612 · prototype

```
FRigUnit_PoseGetDelta::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42608"></a>

## FRigUnit_PoseGetDelta::ArePoseElementsEqual

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 659 · prototype

```
UE_API bool FRigUnit_PoseGetDelta::ArePoseElementsEqual(const FRigPoseElement & A,const FRigPoseElement & B,ERigVMTransformSpace Space,float PositionU,float RotationU,float ScaleU,float CurveU)
```

[Разбор связанной реализации](symbols-0038.md#sym-37717)

<a id="sym-42609"></a>

## FRigUnit_PoseGetDelta::AreTransformsEqual

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 668 · prototype

```
UE_API bool FRigUnit_PoseGetDelta::AreTransformsEqual(const FTransform & A,const FTransform & B,float PositionU,float RotationU,float ScaleU)
```

[Разбор связанной реализации](symbols-0038.md#sym-37718)

<a id="sym-42610"></a>

## FRigUnit_PoseGetDelta::AreCurvesEqual

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 675 · prototype

```
UE_API bool FRigUnit_PoseGetDelta::AreCurvesEqual(float A,float B,float CurveU)
```

[Разбор связанной реализации](symbols-0038.md#sym-37719)

<a id="sym-42611"></a>

## FRigUnit_PoseGetTransform::FRigUnit_PoseGetTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 689 · function

```
FRigUnit_PoseGetTransform::FRigUnit_PoseGetTransform()
```

AST · строки 689–698

```
691 Записывает в Pose значение FRigPose()
692 Записывает в Item значение FRigElementKey()
693 Записывает в Space значение ERigVMTransformSpace::GlobalSpace
694 Записывает в Valid значение false
695 Записывает в Transform значение FTransform::Identity
696 Записывает в CurveValue значение 0.f
697 Записывает в CachedPoseElementIndex значение CachedPoseHash = INDEX_NONE
```

<a id="sym-42612"></a>

## FRigUnit_PoseGetTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 700 · prototype

```
FRigUnit_PoseGetTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42613"></a>

## FRigUnit_PoseGetTransformArray::FRigUnit_PoseGetTransformArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 744 · function

```
FRigUnit_PoseGetTransformArray::FRigUnit_PoseGetTransformArray()
```

AST · строки 744–750

```
746 Записывает в Pose значение FRigPose()
747 Записывает в Space значение ERigVMTransformSpace::GlobalSpace
748 Записывает в Valid значение false
749 Вызывает Transforms.Reset()
```

<a id="sym-42614"></a>

## FRigUnit_PoseGetTransformArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 752 · prototype

```
FRigUnit_PoseGetTransformArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42615"></a>

## FRigUnit_PoseGetCurve::FRigUnit_PoseGetCurve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 782 · function

```
FRigUnit_PoseGetCurve::FRigUnit_PoseGetCurve()
```

AST · строки 782–789

```
784 Записывает в Pose значение FRigPose()
785 Записывает в Curve значение NAME_None
786 Записывает в Valid значение false
787 Записывает в CurveValue значение 0.f
788 Записывает в CachedPoseElementIndex значение CachedPoseHash = INDEX_NONE
```

<a id="sym-42616"></a>

## FRigUnit_PoseGetCurve::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 791 · prototype

```
FRigUnit_PoseGetCurve::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42617"></a>

## FRigUnit_PoseLoop::FRigUnit_PoseLoop

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 825 · function

```
FRigUnit_PoseLoop::FRigUnit_PoseLoop()
```

AST · строки 825–835

```
827 Записывает в BlockToRun значение NAME_None
828 Записывает в Pose значение FRigPose()
829 Записывает в Item значение FRigElementKey()
830 Записывает в GlobalTransform значение LocalTransform = FTransform::Identity
831 Записывает в CurveValue значение 0.f
832 Записывает в Count значение 0
833 Записывает в Index значение 0
834 Записывает в Ratio значение 0.f
```

<a id="sym-42618"></a>

## FRigUnit_PoseLoop::GetControlFlowBlocks_Impl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 839 · function

```
const TArray<FName> & FRigUnit_PoseLoop::GetControlFlowBlocks_Impl() const
```

Границы Ctags · строки 839–843

```
841 Объявляет — static const TArray<FName> Blocks = {ExecutePinName, ForLoopCompletedPinName};
842 Возвращает Blocks
```

<a id="sym-42619"></a>

## FRigUnit_PoseLoop::IsControlFlowBlockSliced

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 845 · function

```
const bool FRigUnit_PoseLoop::IsControlFlowBlockSliced(const FName & InBlockName) const
```

Результат определяет оператор == для левого операнда InBlockName и правого операнда ExecutePinName.

AST · строки 845–845

```
845 Возвращает InBlockName == ExecutePinName
```

<a id="sym-42620"></a>

## FRigUnit_PoseLoop::GetNumSlices

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 846 · function

```
int32 FRigUnit_PoseLoop::GetNumSlices() const
```

AST · строки 846–846

```
846 Возвращает Count
```

<a id="sym-42621"></a>

## FRigUnit_PoseLoop::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 848 · prototype

```
FRigUnit_PoseLoop::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42622"></a>

## FRigUnit_HierarchyCreatePoseItemArray_Entry::FRigUnit_HierarchyCreatePoseItemArray_Entry

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 900 · function

```
FRigUnit_HierarchyCreatePoseItemArray_Entry::FRigUnit_HierarchyCreatePoseItemArray_Entry()
```

AST · строки 900–908

```
901 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , LocalTransform(FTransform::Identity) , GlobalTransform(FTransform::Identity) , UseEulerAngles(false) , EulerAngles(FVector::ZeroVector) , CurveValue(0.f)
907 Пустое тело функции.
```

<a id="sym-42623"></a>

## FRigUnit_HierarchyCreatePoseItemArray::FRigUnit_HierarchyCreatePoseItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 941 · function

```
FRigUnit_HierarchyCreatePoseItemArray::FRigUnit_HierarchyCreatePoseItemArray()
```

AST · строки 941–944

```
943 Записывает в Pose значение FRigPose()
```

<a id="sym-42624"></a>

## FRigUnit_HierarchyCreatePoseItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Hierarchy.h, строка 946 · prototype

```
FRigUnit_HierarchyCreatePoseItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42625"></a>

## FRigUnit_InteractionExecution::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_InteractionExecution.h, строка 19 · prototype

```
FRigUnit_InteractionExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42626"></a>

## FRigUnit_InteractionExecution::GetEventName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_InteractionExecution.h, строка 22 · function

```
FName FRigUnit_InteractionExecution::GetEventName() const
```

AST · строки 22–22

```
22 Возвращает EventName
```

<a id="sym-42627"></a>

## FRigUnit_InverseExecution::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_InverseExecution.h, строка 19 · prototype

```
FRigUnit_InverseExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42628"></a>

## FRigUnit_InverseExecution::GetEventName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_InverseExecution.h, строка 22 · function

```
FName FRigUnit_InverseExecution::GetEventName() const
```

AST · строки 22–22

```
22 Возвращает EventName
```

<a id="sym-42629"></a>

## FRigUnit_InverseExecution::CanOnlyExistOnce

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_InverseExecution.h, строка 23 · function

```
bool FRigUnit_InverseExecution::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-42630"></a>

## FRigUnit_IsInteracting::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_IsInteracting.h, строка 19 · prototype

```
FRigUnit_IsInteracting::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42631"></a>

## FRigUnit_ItemExists::FRigUnit_ItemExists

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 37 · function

```
FRigUnit_ItemExists::FRigUnit_ItemExists()
```

AST · строки 37–42

```
39 Записывает в Item значение FRigElementKey()
40 Записывает в Exists значение false
41 Записывает в CachedIndex значение FCachedRigElement()
```

<a id="sym-42632"></a>

## FRigUnit_ItemExists::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 44 · prototype

```
FRigUnit_ItemExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42633"></a>

## FRigUnit_ItemReplace::FRigUnit_ItemReplace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 68 · function

```
FRigUnit_ItemReplace::FRigUnit_ItemReplace()
```

AST · строки 68–72

```
70 Записывает в Item значение Result = FRigElementKey()
71 Записывает в Old значение New = NAME_None
```

<a id="sym-42634"></a>

## FRigUnit_ItemReplace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 74 · prototype

```
FRigUnit_ItemReplace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42635"></a>

## FRigUnit_ItemEquals::FRigUnit_ItemEquals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 102 · function

```
FRigUnit_ItemEquals::FRigUnit_ItemEquals()
```

AST · строки 102–106

```
104 Записывает в A значение B = FRigElementKey()
105 Записывает в Result значение false
```

<a id="sym-42636"></a>

## FRigUnit_ItemEquals::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 108 · prototype

```
FRigUnit_ItemEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42637"></a>

## FRigUnit_ItemEquals::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 120 · prototype

```
FRigUnit_ItemEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42638"></a>

## FRigUnit_ItemNotEquals::FRigUnit_ItemNotEquals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 132 · function

```
FRigUnit_ItemNotEquals::FRigUnit_ItemNotEquals()
```

AST · строки 132–136

```
134 Записывает в A значение B = FRigElementKey()
135 Записывает в Result значение false
```

<a id="sym-42639"></a>

## FRigUnit_ItemNotEquals::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 138 · prototype

```
FRigUnit_ItemNotEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42640"></a>

## FRigUnit_ItemNotEquals::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 150 · prototype

```
FRigUnit_ItemNotEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42641"></a>

## FRigUnit_ItemTypeEquals::FRigUnit_ItemTypeEquals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 162 · function

```
FRigUnit_ItemTypeEquals::FRigUnit_ItemTypeEquals()
```

AST · строки 162–166

```
164 Записывает в A значение B = FRigElementKey()
165 Записывает в Result значение false
```

<a id="sym-42642"></a>

## FRigUnit_ItemTypeEquals::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 168 · prototype

```
FRigUnit_ItemTypeEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42643"></a>

## FRigUnit_ItemTypeNotEquals::FRigUnit_ItemTypeNotEquals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 192 · function

```
FRigUnit_ItemTypeNotEquals::FRigUnit_ItemTypeNotEquals()
```

AST · строки 192–196

```
194 Записывает в A значение B = FRigElementKey()
195 Записывает в Result значение false
```

<a id="sym-42644"></a>

## FRigUnit_ItemTypeNotEquals::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 198 · prototype

```
FRigUnit_ItemTypeNotEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42645"></a>

## FRigUnit_ItemToName::FRigUnit_ItemToName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 222 · function

```
FRigUnit_ItemToName::FRigUnit_ItemToName()
```

AST · строки 222–226

```
224 Записывает в Value значение FRigElementKey()
225 Записывает в Result значение NAME_None
```

<a id="sym-42646"></a>

## FRigUnit_ItemToName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Item.h, строка 228 · prototype

```
FRigUnit_ItemToName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42647"></a>

## FRigUnit_HierarchyAddPhysicsSolver::FRigUnit_HierarchyAddPhysicsSolver

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Physics.h, строка 16 · function

```
FRigUnit_HierarchyAddPhysicsSolver::FRigUnit_HierarchyAddPhysicsSolver()
```

AST · строки 16–20

```
18 Записывает в Name значение TEXT("Solver")
19 Записывает в Solver значение FRigPhysicsSolverID()
```

<a id="sym-42648"></a>

## FRigUnit_HierarchyAddPhysicsSolver::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Physics.h, строка 28 · prototype

```
FRigUnit_HierarchyAddPhysicsSolver::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42649"></a>

## FRigUnit_HierarchyAddPhysicsSolver::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Physics.h, строка 31 · prototype

```
FRigUnit_HierarchyAddPhysicsSolver::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42650"></a>

## FRigUnit_HierarchyAddPhysicsJoint::FRigUnit_HierarchyAddPhysicsJoint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Physics.h, строка 40 · function

```
FRigUnit_HierarchyAddPhysicsJoint::FRigUnit_HierarchyAddPhysicsJoint()
```

AST · строки 40–46

```
42 Записывает в Name значение TEXT("NewPhysicsJoint")
43 Записывает в Parent значение FRigElementKey(NAME_None, ERigElementType::Bone)
44 Записывает в Transform значение FTransform::Identity
45 Записывает в Solver значение FRigPhysicsSolverID()
```

<a id="sym-42651"></a>

## FRigUnit_HierarchyAddPhysicsJoint::GetElementTypeToSpawn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Physics.h, строка 48 · function

```
ERigElementType FRigUnit_HierarchyAddPhysicsJoint::GetElementTypeToSpawn() const
```

AST · строки 48–48

```
48 Возвращает ERigElementType::Physics
```

<a id="sym-42652"></a>

## FRigUnit_HierarchyAddPhysicsJoint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Physics.h, строка 51 · prototype

```
FRigUnit_HierarchyAddPhysicsJoint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42653"></a>

## FRigUnit_HierarchyAddPhysicsJoint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_Physics.h, строка 60 · prototype

```
FRigUnit_HierarchyAddPhysicsJoint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42654"></a>

## FRigUnit_PrepareForExecution::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_PrepareForExecution.h, строка 19 · prototype

```
FRigUnit_PrepareForExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42655"></a>

## FRigUnit_PrepareForExecution::GetEventName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_PrepareForExecution.h, строка 22 · function

```
FName FRigUnit_PrepareForExecution::GetEventName() const
```

AST · строки 22–22

```
22 Возвращает EventName
```

<a id="sym-42656"></a>

## FRigUnit_PrepareForExecution::CanOnlyExistOnce

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_PrepareForExecution.h, строка 23 · function

```
bool FRigUnit_PrepareForExecution::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-42657"></a>

## FRigUnit_PostPrepareForExecution::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_PrepareForExecution.h, строка 40 · prototype

```
FRigUnit_PostPrepareForExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42658"></a>

## FRigUnit_PostPrepareForExecution::GetEventName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_PrepareForExecution.h, строка 43 · function

```
FName FRigUnit_PostPrepareForExecution::GetEventName() const
```

AST · строки 43–43

```
43 Возвращает EventName
```

<a id="sym-42659"></a>

## FRigUnit_PostPrepareForExecution::CanOnlyExistOnce

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_PrepareForExecution.h, строка 44 · function

```
bool FRigUnit_PostPrepareForExecution::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-42660"></a>

## FRigUnit_ResolveConnector::FRigUnit_ResolveConnector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 37 · function

```
FRigUnit_ResolveConnector::FRigUnit_ResolveConnector()
```

AST · строки 37–42

```
39 Записывает в Connector значение Result = FRigElementKey(NAME_None, ERigElementType::Connector)
40 Записывает в SkipSocket значение false
41 Записывает в bIsConnected значение false
```

<a id="sym-42661"></a>

## FRigUnit_ResolveConnector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 44 · prototype

```
FRigUnit_ResolveConnector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42662"></a>

## FRigUnit_ResolveArrayConnector::FRigUnit_ResolveArrayConnector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 81 · function

```
FRigUnit_ResolveArrayConnector::FRigUnit_ResolveArrayConnector()
```

AST · строки 81–86

```
83 Записывает в Connector значение FRigElementKey(NAME_None, ERigElementType::Connector)
84 Записывает в SkipSocket значение false
85 Записывает в bIsConnected значение false
```

<a id="sym-42663"></a>

## FRigUnit_ResolveArrayConnector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 88 · prototype

```
FRigUnit_ResolveArrayConnector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42664"></a>

## FRigUnit_GetCurrentNameSpace::FRigUnit_GetCurrentNameSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 125 · function

```
FRigUnit_GetCurrentNameSpace::FRigUnit_GetCurrentNameSpace()
```

AST · строки 125–128

```
127 Записывает в NameSpace значение FString()
127 Операция — ;
```

<a id="sym-42665"></a>

## FRigUnit_GetCurrentNameSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 130 · prototype

```
FRigUnit_GetCurrentNameSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42666"></a>

## FRigUnit_GetCurrentNameSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 133 · prototype

```
FRigUnit_GetCurrentNameSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42667"></a>

## FRigUnit_GetItemShortName::FRigUnit_GetItemShortName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 151 · function

```
FRigUnit_GetItemShortName::FRigUnit_GetItemShortName()
```

AST · строки 151–155

```
153 Записывает в Item значение FRigElementKey()
154 Записывает в ShortName значение NAME_None
```

<a id="sym-42668"></a>

## FRigUnit_GetItemShortName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 157 · prototype

```
FRigUnit_GetItemShortName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42669"></a>

## FRigUnit_GetItemShortName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 160 · prototype

```
FRigUnit_GetItemShortName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42670"></a>

## FRigUnit_GetItemNameSpace::FRigUnit_GetItemNameSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 184 · function

```
FRigUnit_GetItemNameSpace::FRigUnit_GetItemNameSpace()
```

AST · строки 184–189

```
186 Записывает в Item значение FRigElementKey()
187 Записывает в HasNameSpace значение false
188 Записывает в NameSpace значение FString()
```

<a id="sym-42671"></a>

## FRigUnit_GetItemNameSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 191 · prototype

```
FRigUnit_GetItemNameSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42672"></a>

## FRigUnit_GetItemNameSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 194 · prototype

```
FRigUnit_GetItemNameSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42673"></a>

## FRigUnit_IsItemInCurrentNameSpace::FRigUnit_IsItemInCurrentNameSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 225 · function

```
FRigUnit_IsItemInCurrentNameSpace::FRigUnit_IsItemInCurrentNameSpace()
```

AST · строки 225–229

```
227 Записывает в Item значение FRigElementKey()
228 Записывает в Result значение false
```

<a id="sym-42674"></a>

## FRigUnit_IsItemInCurrentNameSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 231 · prototype

```
FRigUnit_IsItemInCurrentNameSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42675"></a>

## FRigUnit_IsItemInCurrentNameSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 234 · prototype

```
FRigUnit_IsItemInCurrentNameSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42676"></a>

## FRigUnit_GetItemsInNameSpace::FRigUnit_GetItemsInNameSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 258 · function

```
FRigUnit_GetItemsInNameSpace::FRigUnit_GetItemsInNameSpace()
```

AST · строки 258–262

```
260 Записывает в TypeToSearch значение ERigElementType::All
261 Вызывает Items.Reset()
```

<a id="sym-42677"></a>

## FRigUnit_GetItemsInNameSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 264 · prototype

```
FRigUnit_GetItemsInNameSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42678"></a>

## FRigUnit_GetItemsInNameSpace::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 267 · prototype

```
FRigUnit_GetItemsInNameSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42679"></a>

## FRigUnit_GetModuleName::FRigUnit_GetModuleName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 288 · function

```
FRigUnit_GetModuleName::FRigUnit_GetModuleName()
```

AST · строки 288–291

```
290 Записывает в Module значение FString()
```

<a id="sym-42680"></a>

## FRigUnit_GetModuleName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 293 · prototype

```
FRigUnit_GetModuleName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42681"></a>

## FRigUnit_GetItemModuleName::FRigUnit_GetItemModuleName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 311 · function

```
FRigUnit_GetItemModuleName::FRigUnit_GetItemModuleName()
```

AST · строки 311–316

```
313 Записывает в Item значение FRigElementKey()
314 Записывает в IsPartOfModule значение false
315 Записывает в Module значение FString()
```

<a id="sym-42682"></a>

## FRigUnit_GetItemModuleName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 318 · prototype

```
FRigUnit_GetItemModuleName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42683"></a>

## FRigUnit_IsItemInCurrentModule::FRigUnit_IsItemInCurrentModule

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 348 · function

```
FRigUnit_IsItemInCurrentModule::FRigUnit_IsItemInCurrentModule()
```

AST · строки 348–352

```
350 Записывает в Item значение FRigElementKey()
351 Записывает в Result значение false
```

<a id="sym-42684"></a>

## FRigUnit_IsItemInCurrentModule::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 354 · prototype

```
FRigUnit_IsItemInCurrentModule::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42685"></a>

## FRigUnit_GetItemsInModule::FRigUnit_GetItemsInModule

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 378 · function

```
FRigUnit_GetItemsInModule::FRigUnit_GetItemsInModule()
```

AST · строки 378–382

```
380 Записывает в TypeToSearch значение ERigElementType::All
381 Вызывает Items.Reset()
```

<a id="sym-42686"></a>

## FRigUnit_GetItemsInModule::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_RigModules.h, строка 384 · prototype

```
FRigUnit_GetItemsInModule::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42687"></a>

## FRigUnit_SequenceExecution::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_SequenceExecution.h, строка 19 · prototype

```
FRigUnit_SequenceExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42688"></a>

## FRigUnit_SequenceExecution::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Execution/RigUnit_SequenceExecution.h, строка 42 · prototype

```
FRigUnit_SequenceExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42689"></a>

## FRigUnit_AddBoneTransform::FRigUnit_AddBoneTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_AddBoneTransform.h, строка 17 · function

```
FRigUnit_AddBoneTransform::FRigUnit_AddBoneTransform()
```

AST · строки 17–22

```
18 Инициализирует — : Weight(1.f) , bPostMultiply(false) , bPropagateToChildren(true) , CachedBone()
22 Пустое тело функции.
```

<a id="sym-42690"></a>

## FRigUnit_AddBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_AddBoneTransform.h, строка 24 · prototype

```
FRigUnit_AddBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42691"></a>

## FRigUnit_AddBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_AddBoneTransform.h, строка 65 · prototype

```
FRigUnit_AddBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42692"></a>

## FRigUnit_Item::FRigUnit_Item

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 18 · function

```
FRigUnit_Item::FRigUnit_Item()
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-42693"></a>

## FRigUnit_Item::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 21 · prototype

```
FRigUnit_Item::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42694"></a>

## FRigUnit_ItemArray::FRigUnit_ItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 39 · function

```
FRigUnit_ItemArray::FRigUnit_ItemArray()
```

AST · строки 39–40

```
40 Пустое тело функции.
```

<a id="sym-42695"></a>

## FRigUnit_ItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 42 · prototype

```
FRigUnit_ItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42696"></a>

## FRigUnit_ItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 51 · prototype

```
FRigUnit_ItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42697"></a>

## FRigUnit_BoneName::FRigUnit_BoneName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 63 · function

```
FRigUnit_BoneName::FRigUnit_BoneName()
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-42698"></a>

## FRigUnit_BoneName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 66 · prototype

```
FRigUnit_BoneName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42699"></a>

## FRigUnit_BoneName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 75 · prototype

```
FRigUnit_BoneName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42700"></a>

## FRigUnit_SpaceName::FRigUnit_SpaceName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 87 · function

```
FRigUnit_SpaceName::FRigUnit_SpaceName()
```

AST · строки 87–88

```
88 Пустое тело функции.
```

<a id="sym-42701"></a>

## FRigUnit_SpaceName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 90 · prototype

```
FRigUnit_SpaceName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42702"></a>

## FRigUnit_SpaceName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 99 · prototype

```
FRigUnit_SpaceName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42703"></a>

## FRigUnit_ControlName::FRigUnit_ControlName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 111 · function

```
FRigUnit_ControlName::FRigUnit_ControlName()
```

AST · строки 111–112

```
112 Пустое тело функции.
```

<a id="sym-42704"></a>

## FRigUnit_ControlName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 114 · prototype

```
FRigUnit_ControlName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42705"></a>

## FRigUnit_ControlName::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_BoneName.h, строка 123 · prototype

```
FRigUnit_ControlName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42706"></a>

## FRigDispatch_ComponentBase::RegisterDependencyTypes_NoLock

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 15 · prototype

```
UE_API void FRigDispatch_ComponentBase::RegisterDependencyTypes_NoLock(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37777)

<a id="sym-42707"></a>

## FRigDispatch_ComponentBase::GetExecuteContextStruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 16 · function

```
UScriptStruct * FRigDispatch_ComponentBase::GetExecuteContextStruct() const
```

Возвращает результат FControlRigExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FControlRigExecuteContext::StaticStruct()
```

<a id="sym-42708"></a>

## FRigDispatch_ComponentBase::GetExecuteArguments_Impl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 17 · prototype

```
UE_API const TArray<FRigVMExecuteArgument> & FRigDispatch_ComponentBase::GetExecuteArguments_Impl(const FRigVMDispatchContext & InContext) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37778)

<a id="sym-42709"></a>

## FRigDispatch_ComponentBase::GetArgumentTooltip

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 20 · prototype

```
UE_API FText FRigDispatch_ComponentBase::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37779)

<a id="sym-42710"></a>

## FRigDispatch_ComponentBase::GetArgumentDefaultValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 21 · prototype

```
UE_API FString FRigDispatch_ComponentBase::GetArgumentDefaultValue(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37780)

<a id="sym-42711"></a>

## FRigDispatch_ComponentBase::OnNewArgumentType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 22 · prototype

```
UE_API FRigVMTemplateTypeMap FRigDispatch_ComponentBase::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37781)

<a id="sym-42712"></a>

## FRigDispatch_ComponentBase::IsMutable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 27 · function

```
bool FRigDispatch_ComponentBase::IsMutable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-42713"></a>

## FRigDispatch_ComponentBase::IsTypeSupported

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 28 · prototype

```
UE_API bool FRigDispatch_ComponentBase::IsTypeSupported(const TRigVMTypeIndex & InTypeIndex,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0038.md#sym-37774)

<a id="sym-42714"></a>

## FRigDispatch_ComponentBase::GetElementKeyType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 29 · prototype

```
UE_API const TRigVMTypeIndex & FRigDispatch_ComponentBase::GetElementKeyType(FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0038.md#sym-37775)

<a id="sym-42715"></a>

## FRigDispatch_ComponentBase::GetComponentKeyType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 30 · prototype

```
UE_API const TRigVMTypeIndex & FRigDispatch_ComponentBase::GetComponentKeyType(FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0038.md#sym-37776)

<a id="sym-42716"></a>

## FRigDispatch_SpawnComponent::FRigDispatch_SpawnComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 58 · function

```
FRigDispatch_SpawnComponent::FRigDispatch_SpawnComponent()
```

AST · строки 58–62

```
61 Записывает в FactoryScriptStruct значение FRigDispatch_SpawnComponent::StaticStruct()
```

<a id="sym-42717"></a>

## FRigDispatch_SpawnComponent::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 64 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_SpawnComponent::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37782)

<a id="sym-42718"></a>

## FRigDispatch_SpawnComponent::GetKeywords

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 66 · prototype

```
UE_API FString FRigDispatch_SpawnComponent::GetKeywords() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37783)

<a id="sym-42719"></a>

## FRigDispatch_SpawnComponent::IsMutable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 71 · function

```
bool FRigDispatch_SpawnComponent::IsMutable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-42720"></a>

## FRigDispatch_SpawnComponent::GetDispatchFunctionImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 73 · function

```
FRigVMFunctionPtr FRigDispatch_SpawnComponent::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к Execute и возвращает результат.

AST · строки 73–76

```
75 Возвращает &Execute
```

<a id="sym-42721"></a>

## FRigDispatch_SpawnComponent::Execute

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 77 · prototype

```
UE_API void FRigDispatch_SpawnComponent::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray)
```

[Разбор связанной реализации](symbols-0038.md#sym-37784)

<a id="sym-42722"></a>

## FRigDispatch_GetComponentContent::FRigDispatch_GetComponentContent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 88 · function

```
FRigDispatch_GetComponentContent::FRigDispatch_GetComponentContent()
```

AST · строки 88–92

```
91 Записывает в FactoryScriptStruct значение FRigDispatch_GetComponentContent::StaticStruct()
```

<a id="sym-42723"></a>

## FRigDispatch_GetComponentContent::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 94 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_GetComponentContent::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37785)

<a id="sym-42724"></a>

## FRigDispatch_GetComponentContent::GetDispatchFunctionImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 98 · function

```
FRigVMFunctionPtr FRigDispatch_GetComponentContent::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к Execute и возвращает результат.

AST · строки 98–101

```
100 Возвращает &Execute
```

<a id="sym-42725"></a>

## FRigDispatch_GetComponentContent::Execute

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 102 · prototype

```
UE_API void FRigDispatch_GetComponentContent::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray)
```

[Разбор связанной реализации](symbols-0038.md#sym-37786)

<a id="sym-42726"></a>

## FRigDispatch_SetComponentContent::FRigDispatch_SetComponentContent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 113 · function

```
FRigDispatch_SetComponentContent::FRigDispatch_SetComponentContent()
```

AST · строки 113–117

```
116 Записывает в FactoryScriptStruct значение FRigDispatch_SetComponentContent::StaticStruct()
```

<a id="sym-42727"></a>

## FRigDispatch_SetComponentContent::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 119 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_SetComponentContent::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37787)

<a id="sym-42728"></a>

## FRigDispatch_SetComponentContent::IsMutable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 123 · function

```
bool FRigDispatch_SetComponentContent::IsMutable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-42729"></a>

## FRigDispatch_SetComponentContent::GetDispatchFunctionImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 125 · function

```
FRigVMFunctionPtr FRigDispatch_SetComponentContent::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к Execute и возвращает результат.

AST · строки 125–128

```
127 Возвращает &Execute
```

<a id="sym-42730"></a>

## FRigDispatch_SetComponentContent::Execute

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Component.h, строка 129 · prototype

```
UE_API void FRigDispatch_SetComponentContent::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray)
```

[Разбор связанной реализации](symbols-0038.md#sym-37788)

<a id="sym-42731"></a>

## FRigUnit_GetAnimationChannelBase::FRigUnit_GetAnimationChannelBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 18 · function

```
FRigUnit_GetAnimationChannelBase::FRigUnit_GetAnimationChannelBase()
```

AST · строки 18–24

```
20 Записывает в Control значение Channel = NAME_None
21 Записывает в bInitial значение false
22 Записывает в CachedChannelKey значение FRigElementKey()
23 Записывает в CachedChannelHash значение INDEX_NONE
```

<a id="sym-42732"></a>

## FRigUnit_GetAnimationChannelBase::UpdateCache

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 26 · prototype

```
UE_API bool FRigUnit_GetAnimationChannelBase::UpdateCache(const URigHierarchy * InHierarchy,const FName & Control,const FName & Channel,FRigElementKey & Key,int32 & Hash)
```

[Разбор связанной реализации](symbols-0038.md#sym-37789)

<a id="sym-42733"></a>

## FRigUnit_GetBoolAnimationChannel::FRigUnit_GetBoolAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 63 · function

```
FRigUnit_GetBoolAnimationChannel::FRigUnit_GetBoolAnimationChannel()
```

AST · строки 63–66

```
64 Инициализирует — : FRigUnit_GetAnimationChannelBase() , Value(false)
66 Пустое тело функции.
```

<a id="sym-42734"></a>

## FRigUnit_GetBoolAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 68 · prototype

```
FRigUnit_GetBoolAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42735"></a>

## FRigUnit_GetFloatAnimationChannel::FRigUnit_GetFloatAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 84 · function

```
FRigUnit_GetFloatAnimationChannel::FRigUnit_GetFloatAnimationChannel()
```

AST · строки 84–87

```
85 Инициализирует — : FRigUnit_GetAnimationChannelBase() , Value(0.f)
87 Пустое тело функции.
```

<a id="sym-42736"></a>

## FRigUnit_GetFloatAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 89 · prototype

```
FRigUnit_GetFloatAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42737"></a>

## FRigUnit_GetIntAnimationChannel::FRigUnit_GetIntAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 105 · function

```
FRigUnit_GetIntAnimationChannel::FRigUnit_GetIntAnimationChannel()
```

AST · строки 105–108

```
106 Инициализирует — : FRigUnit_GetAnimationChannelBase() , Value(0)
108 Пустое тело функции.
```

<a id="sym-42738"></a>

## FRigUnit_GetIntAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 110 · prototype

```
FRigUnit_GetIntAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42739"></a>

## FRigUnit_GetVector2DAnimationChannel::FRigUnit_GetVector2DAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 126 · function

```
FRigUnit_GetVector2DAnimationChannel::FRigUnit_GetVector2DAnimationChannel()
```

AST · строки 126–129

```
127 Инициализирует — : FRigUnit_GetAnimationChannelBase() , Value(FVector2D::ZeroVector)
129 Пустое тело функции.
```

<a id="sym-42740"></a>

## FRigUnit_GetVector2DAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 131 · prototype

```
FRigUnit_GetVector2DAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42741"></a>

## FRigUnit_GetVectorAnimationChannel::FRigUnit_GetVectorAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 147 · function

```
FRigUnit_GetVectorAnimationChannel::FRigUnit_GetVectorAnimationChannel()
```

AST · строки 147–150

```
148 Инициализирует — : FRigUnit_GetAnimationChannelBase() , Value(FVector::ZeroVector)
150 Пустое тело функции.
```

<a id="sym-42742"></a>

## FRigUnit_GetVectorAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 152 · prototype

```
FRigUnit_GetVectorAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42743"></a>

## FRigUnit_GetRotatorAnimationChannel::FRigUnit_GetRotatorAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 168 · function

```
FRigUnit_GetRotatorAnimationChannel::FRigUnit_GetRotatorAnimationChannel()
```

AST · строки 168–171

```
169 Инициализирует — : FRigUnit_GetAnimationChannelBase() , Value(FRotator::ZeroRotator)
171 Пустое тело функции.
```

<a id="sym-42744"></a>

## FRigUnit_GetRotatorAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 173 · prototype

```
FRigUnit_GetRotatorAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42745"></a>

## FRigUnit_GetTransformAnimationChannel::FRigUnit_GetTransformAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 189 · function

```
FRigUnit_GetTransformAnimationChannel::FRigUnit_GetTransformAnimationChannel()
```

AST · строки 189–192

```
190 Инициализирует — : FRigUnit_GetAnimationChannelBase() , Value(FTransform::Identity)
192 Пустое тело функции.
```

<a id="sym-42746"></a>

## FRigUnit_GetTransformAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 194 · prototype

```
FRigUnit_GetTransformAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42747"></a>

## FRigUnit_SetAnimationChannelBase::FRigUnit_SetAnimationChannelBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 210 · function

```
FRigUnit_SetAnimationChannelBase::FRigUnit_SetAnimationChannelBase()
```

AST · строки 210–213

```
211 Инициализирует — :FRigUnit_GetAnimationChannelBase()
212 Пустое тело функции.
```

<a id="sym-42748"></a>

## FRigUnit_SetBoolAnimationChannel::FRigUnit_SetBoolAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 227 · function

```
FRigUnit_SetBoolAnimationChannel::FRigUnit_SetBoolAnimationChannel()
```

AST · строки 227–230

```
228 Инициализирует — : FRigUnit_SetAnimationChannelBase() , Value(false)
230 Пустое тело функции.
```

<a id="sym-42749"></a>

## FRigUnit_SetBoolAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 232 · prototype

```
FRigUnit_SetBoolAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42750"></a>

## FRigUnit_SetFloatAnimationChannel::FRigUnit_SetFloatAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 248 · function

```
FRigUnit_SetFloatAnimationChannel::FRigUnit_SetFloatAnimationChannel()
```

AST · строки 248–251

```
249 Инициализирует — : FRigUnit_SetAnimationChannelBase() , Value(0.f)
251 Пустое тело функции.
```

<a id="sym-42751"></a>

## FRigUnit_SetFloatAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 253 · prototype

```
FRigUnit_SetFloatAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42752"></a>

## FRigUnit_SetIntAnimationChannel::FRigUnit_SetIntAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 269 · function

```
FRigUnit_SetIntAnimationChannel::FRigUnit_SetIntAnimationChannel()
```

AST · строки 269–272

```
270 Инициализирует — : FRigUnit_SetAnimationChannelBase() , Value(0)
272 Пустое тело функции.
```

<a id="sym-42753"></a>

## FRigUnit_SetIntAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 274 · prototype

```
FRigUnit_SetIntAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42754"></a>

## FRigUnit_SetVector2DAnimationChannel::FRigUnit_SetVector2DAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 290 · function

```
FRigUnit_SetVector2DAnimationChannel::FRigUnit_SetVector2DAnimationChannel()
```

AST · строки 290–293

```
291 Инициализирует — : FRigUnit_SetAnimationChannelBase() , Value(FVector2D::ZeroVector)
293 Пустое тело функции.
```

<a id="sym-42755"></a>

## FRigUnit_SetVector2DAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 295 · prototype

```
FRigUnit_SetVector2DAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42756"></a>

## FRigUnit_SetVectorAnimationChannel::FRigUnit_SetVectorAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 311 · function

```
FRigUnit_SetVectorAnimationChannel::FRigUnit_SetVectorAnimationChannel()
```

AST · строки 311–314

```
312 Инициализирует — : FRigUnit_SetAnimationChannelBase() , Value(FVector::ZeroVector)
314 Пустое тело функции.
```

<a id="sym-42757"></a>

## FRigUnit_SetVectorAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 316 · prototype

```
FRigUnit_SetVectorAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42758"></a>

## FRigUnit_SetRotatorAnimationChannel::FRigUnit_SetRotatorAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 332 · function

```
FRigUnit_SetRotatorAnimationChannel::FRigUnit_SetRotatorAnimationChannel()
```

AST · строки 332–335

```
333 Инициализирует — : FRigUnit_SetAnimationChannelBase() , Value(FRotator::ZeroRotator)
335 Пустое тело функции.
```

<a id="sym-42759"></a>

## FRigUnit_SetRotatorAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 337 · prototype

```
FRigUnit_SetRotatorAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42760"></a>

## FRigUnit_SetTransformAnimationChannel::FRigUnit_SetTransformAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 353 · function

```
FRigUnit_SetTransformAnimationChannel::FRigUnit_SetTransformAnimationChannel()
```

AST · строки 353–356

```
354 Инициализирует — : FRigUnit_SetAnimationChannelBase() , Value(FTransform::Identity)
356 Пустое тело функции.
```

<a id="sym-42761"></a>

## FRigUnit_SetTransformAnimationChannel::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannel.h, строка 358 · prototype

```
FRigUnit_SetTransformAnimationChannel::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42762"></a>

## FRigUnit_GetAnimationChannelFromItemBase::FRigUnit_GetAnimationChannelFromItemBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 18 · function

```
FRigUnit_GetAnimationChannelFromItemBase::FRigUnit_GetAnimationChannelFromItemBase()
```

AST · строки 18–22

```
20 Записывает в Item значение FRigElementKey(NAME_None, ERigElementType::Control)
21 Записывает в bInitial значение false
```

<a id="sym-42763"></a>

## FRigUnit_GetBoolAnimationChannelFromItem::FRigUnit_GetBoolAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 45 · function

```
FRigUnit_GetBoolAnimationChannelFromItem::FRigUnit_GetBoolAnimationChannelFromItem()
```

AST · строки 45–48

```
46 Инициализирует — : FRigUnit_GetAnimationChannelFromItemBase() , Value(false)
48 Пустое тело функции.
```

<a id="sym-42764"></a>

## FRigUnit_GetBoolAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 50 · prototype

```
FRigUnit_GetBoolAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42765"></a>

## FRigUnit_GetFloatAnimationChannelFromItem::FRigUnit_GetFloatAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 66 · function

```
FRigUnit_GetFloatAnimationChannelFromItem::FRigUnit_GetFloatAnimationChannelFromItem()
```

AST · строки 66–69

```
67 Инициализирует — : FRigUnit_GetAnimationChannelFromItemBase() , Value(0.f)
69 Пустое тело функции.
```

<a id="sym-42766"></a>

## FRigUnit_GetFloatAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 71 · prototype

```
FRigUnit_GetFloatAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42767"></a>

## FRigUnit_GetIntAnimationChannelFromItem::FRigUnit_GetIntAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 87 · function

```
FRigUnit_GetIntAnimationChannelFromItem::FRigUnit_GetIntAnimationChannelFromItem()
```

AST · строки 87–90

```
88 Инициализирует — : FRigUnit_GetAnimationChannelFromItemBase() , Value(0)
90 Пустое тело функции.
```

<a id="sym-42768"></a>

## FRigUnit_GetIntAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 92 · prototype

```
FRigUnit_GetIntAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42769"></a>

## FRigUnit_GetVector2DAnimationChannelFromItem::FRigUnit_GetVector2DAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 108 · function

```
FRigUnit_GetVector2DAnimationChannelFromItem::FRigUnit_GetVector2DAnimationChannelFromItem()
```

AST · строки 108–111

```
109 Инициализирует — : FRigUnit_GetAnimationChannelFromItemBase() , Value(FVector2D::ZeroVector)
111 Пустое тело функции.
```

<a id="sym-42770"></a>

## FRigUnit_GetVector2DAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 113 · prototype

```
FRigUnit_GetVector2DAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42771"></a>

## FRigUnit_GetVectorAnimationChannelFromItem::FRigUnit_GetVectorAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 129 · function

```
FRigUnit_GetVectorAnimationChannelFromItem::FRigUnit_GetVectorAnimationChannelFromItem()
```

AST · строки 129–132

```
130 Инициализирует — : FRigUnit_GetAnimationChannelFromItemBase() , Value(FVector::ZeroVector)
132 Пустое тело функции.
```

<a id="sym-42772"></a>

## FRigUnit_GetVectorAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 134 · prototype

```
FRigUnit_GetVectorAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42773"></a>

## FRigUnit_GetRotatorAnimationChannelFromItem::FRigUnit_GetRotatorAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 150 · function

```
FRigUnit_GetRotatorAnimationChannelFromItem::FRigUnit_GetRotatorAnimationChannelFromItem()
```

AST · строки 150–153

```
151 Инициализирует — : FRigUnit_GetAnimationChannelFromItemBase() , Value(FRotator::ZeroRotator)
153 Пустое тело функции.
```

<a id="sym-42774"></a>

## FRigUnit_GetRotatorAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 155 · prototype

```
FRigUnit_GetRotatorAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42775"></a>

## FRigUnit_GetTransformAnimationChannelFromItem::FRigUnit_GetTransformAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 171 · function

```
FRigUnit_GetTransformAnimationChannelFromItem::FRigUnit_GetTransformAnimationChannelFromItem()
```

AST · строки 171–174

```
172 Инициализирует — : FRigUnit_GetAnimationChannelFromItemBase() , Value(FTransform::Identity)
174 Пустое тело функции.
```

<a id="sym-42776"></a>

## FRigUnit_GetTransformAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 176 · prototype

```
FRigUnit_GetTransformAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42777"></a>

## FRigUnit_SetAnimationChannelBaseFromItem::FRigUnit_SetAnimationChannelBaseFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 192 · function

```
FRigUnit_SetAnimationChannelBaseFromItem::FRigUnit_SetAnimationChannelBaseFromItem()
```

AST · строки 192–195

```
193 Инициализирует — :FRigUnit_GetAnimationChannelFromItemBase()
194 Пустое тело функции.
```

<a id="sym-42778"></a>

## FRigUnit_SetBoolAnimationChannelFromItem::FRigUnit_SetBoolAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 209 · function

```
FRigUnit_SetBoolAnimationChannelFromItem::FRigUnit_SetBoolAnimationChannelFromItem()
```

AST · строки 209–212

```
210 Инициализирует — : FRigUnit_SetAnimationChannelBaseFromItem() , Value(false)
212 Пустое тело функции.
```

<a id="sym-42779"></a>

## FRigUnit_SetBoolAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 214 · prototype

```
FRigUnit_SetBoolAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42780"></a>

## FRigUnit_SetFloatAnimationChannelFromItem::FRigUnit_SetFloatAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 230 · function

```
FRigUnit_SetFloatAnimationChannelFromItem::FRigUnit_SetFloatAnimationChannelFromItem()
```

AST · строки 230–233

```
231 Инициализирует — : FRigUnit_SetAnimationChannelBaseFromItem() , Value(0.f)
233 Пустое тело функции.
```

<a id="sym-42781"></a>

## FRigUnit_SetFloatAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 235 · prototype

```
FRigUnit_SetFloatAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42782"></a>

## FRigUnit_SetIntAnimationChannelFromItem::FRigUnit_SetIntAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 251 · function

```
FRigUnit_SetIntAnimationChannelFromItem::FRigUnit_SetIntAnimationChannelFromItem()
```

AST · строки 251–254

```
252 Инициализирует — : FRigUnit_SetAnimationChannelBaseFromItem() , Value(0)
254 Пустое тело функции.
```

<a id="sym-42783"></a>

## FRigUnit_SetIntAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 256 · prototype

```
FRigUnit_SetIntAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42784"></a>

## FRigUnit_SetVector2DAnimationChannelFromItem::FRigUnit_SetVector2DAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 272 · function

```
FRigUnit_SetVector2DAnimationChannelFromItem::FRigUnit_SetVector2DAnimationChannelFromItem()
```

AST · строки 272–275

```
273 Инициализирует — : FRigUnit_SetAnimationChannelBaseFromItem() , Value(FVector2D::ZeroVector)
275 Пустое тело функции.
```

<a id="sym-42785"></a>

## FRigUnit_SetVector2DAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 277 · prototype

```
FRigUnit_SetVector2DAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42786"></a>

## FRigUnit_SetVectorAnimationChannelFromItem::FRigUnit_SetVectorAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 293 · function

```
FRigUnit_SetVectorAnimationChannelFromItem::FRigUnit_SetVectorAnimationChannelFromItem()
```

AST · строки 293–296

```
294 Инициализирует — : FRigUnit_SetAnimationChannelBaseFromItem() , Value(FVector::ZeroVector)
296 Пустое тело функции.
```

<a id="sym-42787"></a>

## FRigUnit_SetVectorAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 298 · prototype

```
FRigUnit_SetVectorAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42788"></a>

## FRigUnit_SetRotatorAnimationChannelFromItem::FRigUnit_SetRotatorAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 314 · function

```
FRigUnit_SetRotatorAnimationChannelFromItem::FRigUnit_SetRotatorAnimationChannelFromItem()
```

AST · строки 314–317

```
315 Инициализирует — : FRigUnit_SetAnimationChannelBaseFromItem() , Value(FRotator::ZeroRotator)
317 Пустое тело функции.
```

<a id="sym-42789"></a>

## FRigUnit_SetRotatorAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 319 · prototype

```
FRigUnit_SetRotatorAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42790"></a>

## FRigUnit_SetTransformAnimationChannelFromItem::FRigUnit_SetTransformAnimationChannelFromItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 335 · function

```
FRigUnit_SetTransformAnimationChannelFromItem::FRigUnit_SetTransformAnimationChannelFromItem()
```

AST · строки 335–338

```
336 Инициализирует — : FRigUnit_SetAnimationChannelBaseFromItem() , Value(FTransform::Identity)
338 Пустое тело функции.
```

<a id="sym-42791"></a>

## FRigUnit_SetTransformAnimationChannelFromItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ControlChannelFromItem.h, строка 340 · prototype

```
FRigUnit_SetTransformAnimationChannelFromItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42792"></a>

## FRigUnit_CurveExists::FRigUnit_CurveExists

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_CurveExists.h, строка 18 · function

```
FRigUnit_CurveExists::FRigUnit_CurveExists()
```

AST · строки 18–22

```
19 Инициализирует — : Curve(NAME_None) , Exists(false) , CachedCurveIndex(FCachedRigElement())
22 Пустое тело функции.
```

<a id="sym-42793"></a>

## FRigUnit_CurveExists::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_CurveExists.h, строка 24 · prototype

```
FRigUnit_CurveExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42794"></a>

## FRigUnit_FindClosestItem::FRigUnit_FindClosestItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_FindClosestItem.h, строка 18 · function

```
FRigUnit_FindClosestItem::FRigUnit_FindClosestItem()
```

Выполняет присваивание Point из FVector::ZeroVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в Point значение FVector::ZeroVector
```

<a id="sym-42795"></a>

## FRigUnit_FindClosestItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_FindClosestItem.h, строка 23 · prototype

```
FRigUnit_FindClosestItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42796"></a>

## FRigUnit_GetBoneTransform::FRigUnit_GetBoneTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetBoneTransform.h, строка 18 · function

```
FRigUnit_GetBoneTransform::FRigUnit_GetBoneTransform()
```

AST · строки 18–22

```
19 Инициализирует — : Space(ERigVMTransformSpace::GlobalSpace) , CachedBone() , bFirstUpdate(true)
22 Пустое тело функции.
```

<a id="sym-42797"></a>

## FRigUnit_GetBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetBoneTransform.h, строка 24 · prototype

```
FRigUnit_GetBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42798"></a>

## FRigUnit_GetBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetBoneTransform.h, строка 52 · prototype

```
FRigUnit_GetBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42799"></a>

## FRigUnit_GetControlInitialTransform::FRigUnit_GetControlInitialTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlInitialTransform.h, строка 18 · function

```
FRigUnit_GetControlInitialTransform::FRigUnit_GetControlInitialTransform()
```

AST · строки 18–21

```
19 Инициализирует — : Space(ERigVMTransformSpace::LocalSpace) , CachedControlIndex(FCachedRigElement())
21 Пустое тело функции.
```

<a id="sym-42800"></a>

## FRigUnit_GetControlInitialTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlInitialTransform.h, строка 23 · prototype

```
FRigUnit_GetControlInitialTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42801"></a>

## FRigUnit_GetControlInitialTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlInitialTransform.h, строка 47 · prototype

```
FRigUnit_GetControlInitialTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42802"></a>

## FRigUnit_GetControlOffset::FRigUnit_GetControlOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlOffset.h, строка 19 · function

```
FRigUnit_GetControlOffset::FRigUnit_GetControlOffset()
```

AST · строки 19–24

```
20 Инициализирует — : Control(NAME_None) , Space(ERigVMTransformSpace::GlobalSpace) , OffsetTransform(FTransform::Identity) , CachedIndex()
24 Пустое тело функции.
```

<a id="sym-42803"></a>

## FRigUnit_GetControlOffset::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlOffset.h, строка 26 · prototype

```
FRigUnit_GetControlOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42804"></a>

## FRigUnit_GetControlBool::FRigUnit_GetControlBool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 18 · function

```
FRigUnit_GetControlBool::FRigUnit_GetControlBool()
```

AST · строки 18–21

```
19 Инициализирует — : BoolValue(false) , CachedControlIndex(FCachedRigElement())
21 Пустое тело функции.
```

<a id="sym-42805"></a>

## FRigUnit_GetControlBool::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 23 · prototype

```
FRigUnit_GetControlBool::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42806"></a>

## FRigUnit_GetControlFloat::FRigUnit_GetControlFloat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 49 · function

```
FRigUnit_GetControlFloat::FRigUnit_GetControlFloat()
```

AST · строки 49–54

```
50 Инициализирует — : FloatValue(0.f) , Minimum(0.f) , Maximum(0.f) , CachedControlIndex(FCachedRigElement())
54 Пустое тело функции.
```

<a id="sym-42807"></a>

## FRigUnit_GetControlFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 56 · prototype

```
FRigUnit_GetControlFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42808"></a>

## FRigUnit_GetControlInteger::FRigUnit_GetControlInteger

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 89 · function

```
FRigUnit_GetControlInteger::FRigUnit_GetControlInteger()
```

AST · строки 89–94

```
90 Инициализирует — : IntegerValue(0) , Minimum(0) , Maximum(0) , CachedControlIndex(FCachedRigElement())
94 Пустое тело функции.
```

<a id="sym-42809"></a>

## FRigUnit_GetControlInteger::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 96 · prototype

```
FRigUnit_GetControlInteger::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42810"></a>

## FRigUnit_GetControlVector2D::FRigUnit_GetControlVector2D

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 130 · function

```
FRigUnit_GetControlVector2D::FRigUnit_GetControlVector2D()
```

AST · строки 130–135

```
131 Инициализирует — : Vector(FVector2D::ZeroVector) , Minimum(FVector2D::ZeroVector) , Maximum(FVector2D::ZeroVector) , CachedControlIndex(FCachedRigElement())
135 Пустое тело функции.
```

<a id="sym-42811"></a>

## FRigUnit_GetControlVector2D::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 137 · prototype

```
FRigUnit_GetControlVector2D::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42812"></a>

## FRigUnit_GetControlVector::FRigUnit_GetControlVector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 171 · function

```
FRigUnit_GetControlVector::FRigUnit_GetControlVector()
```

AST · строки 171–177

```
172 Инициализирует — : Space(ERigVMTransformSpace::GlobalSpace) , Vector(FVector::ZeroVector) , Minimum(FVector::ZeroVector) , Maximum(FVector::ZeroVector) , CachedControlIndex(FCachedRigElement())
177 Пустое тело функции.
```

<a id="sym-42813"></a>

## FRigUnit_GetControlVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 179 · prototype

```
FRigUnit_GetControlVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42814"></a>

## FRigUnit_GetControlRotator::FRigUnit_GetControlRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 220 · function

```
FRigUnit_GetControlRotator::FRigUnit_GetControlRotator()
```

AST · строки 220–227

```
221 Инициализирует — : Space(ERigVMTransformSpace::GlobalSpace) , Rotator(FRotator::ZeroRotator) , Minimum(FRotator::ZeroRotator) , Maximum(FRotator::ZeroRotator) , CachedControlIndex(FCachedRigElement())
226 Пустое тело функции.
```

<a id="sym-42815"></a>

## FRigUnit_GetControlRotator::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 229 · prototype

```
FRigUnit_GetControlRotator::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42816"></a>

## FRigUnit_GetControlPreferredEulerAngles::FRigUnit_GetControlPreferredEulerAngles

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 270 · function

```
FRigUnit_GetControlPreferredEulerAngles::FRigUnit_GetControlPreferredEulerAngles()
```

AST · строки 270–275

```
271 Инициализирует — : Angles(FVector::ZeroVector) , RotationOrder(FRigPreferredEulerAngles::DefaultRotationOrder) , CachedControlIndex(FCachedRigElement())
274 Пустое тело функции.
```

<a id="sym-42817"></a>

## FRigUnit_GetControlPreferredEulerAngles::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 277 · prototype

```
FRigUnit_GetControlPreferredEulerAngles::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42818"></a>

## FRigUnit_GetControlTransform::FRigUnit_GetControlTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 307 · function

```
FRigUnit_GetControlTransform::FRigUnit_GetControlTransform()
```

AST · строки 307–313

```
308 Инициализирует — : Space(ERigVMTransformSpace::GlobalSpace) , Transform(FTransform::Identity) , Minimum(FTransform::Identity) , Maximum(FTransform::Identity) , CachedControlIndex(FCachedRigElement())
313 Пустое тело функции.
```

<a id="sym-42819"></a>

## FRigUnit_GetControlTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetControlTransform.h, строка 315 · prototype

```
FRigUnit_GetControlTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42820"></a>

## FRigUnit_GetCurveValue::FRigUnit_GetCurveValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetCurveValue.h, строка 18 · function

```
FRigUnit_GetCurveValue::FRigUnit_GetCurveValue()
```

AST · строки 18–23

```
19 Инициализирует — : Curve(NAME_None) , Valid(true) , Value(0.f) , CachedCurveIndex(FCachedRigElement())
23 Пустое тело функции.
```

<a id="sym-42821"></a>

## FRigUnit_GetCurveValue::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetCurveValue.h, строка 25 · prototype

```
FRigUnit_GetCurveValue::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42822"></a>

## FRigUnit_GetInitialBoneTransform::FRigUnit_GetInitialBoneTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetInitialBoneTransform.h, строка 18 · function

```
FRigUnit_GetInitialBoneTransform::FRigUnit_GetInitialBoneTransform()
```

AST · строки 18–21

```
19 Инициализирует — : Space(ERigVMTransformSpace::GlobalSpace) , CachedBone(FCachedRigElement())
21 Пустое тело функции.
```

<a id="sym-42823"></a>

## FRigUnit_GetInitialBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetInitialBoneTransform.h, строка 23 · prototype

```
FRigUnit_GetInitialBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42824"></a>

## FRigUnit_GetInitialBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetInitialBoneTransform.h, строка 47 · prototype

```
FRigUnit_GetInitialBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42825"></a>

## FRigUnit_GetRelativeBoneTransform::FRigUnit_GetRelativeBoneTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetRelativeBoneTransform.h, строка 18 · function

```
FRigUnit_GetRelativeBoneTransform::FRigUnit_GetRelativeBoneTransform()
```

AST · строки 18–21

```
19 Инициализирует — : CachedBone(FCachedRigElement()) , CachedSpace(FCachedRigElement())
21 Пустое тело функции.
```

<a id="sym-42826"></a>

## FRigUnit_GetRelativeBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetRelativeBoneTransform.h, строка 23 · prototype

```
FRigUnit_GetRelativeBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42827"></a>

## FRigUnit_GetRelativeBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetRelativeBoneTransform.h, строка 50 · prototype

```
FRigUnit_GetRelativeBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42828"></a>

## FRigUnit_GetRelativeTransformForItem::FRigUnit_GetRelativeTransformForItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetRelativeTransform.h, строка 18 · function

```
FRigUnit_GetRelativeTransformForItem::FRigUnit_GetRelativeTransformForItem()
```

AST · строки 18–26

```
19 Инициализирует — : Child(NAME_None, ERigElementType::Bone) , bChildInitial(false) , Parent(NAME_None, ERigElementType::Bone) , bParentInitial(false) , RelativeTransform(FTransform::Identity) , CachedChild() , CachedParent()
26 Пустое тело функции.
```

<a id="sym-42829"></a>

## FRigUnit_GetRelativeTransformForItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetRelativeTransform.h, строка 28 · prototype

```
FRigUnit_GetRelativeTransformForItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42830"></a>

## FRigUnit_GetSpaceTransform::FRigUnit_GetSpaceTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetSpaceTransform.h, строка 18 · function

```
FRigUnit_GetSpaceTransform::FRigUnit_GetSpaceTransform()
```

AST · строки 18–21

```
19 Инициализирует — : SpaceType(ERigVMTransformSpace::GlobalSpace) , CachedSpaceIndex(FCachedRigElement())
21 Пустое тело функции.
```

<a id="sym-42831"></a>

## FRigUnit_GetSpaceTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetSpaceTransform.h, строка 23 · prototype

```
FRigUnit_GetSpaceTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42832"></a>

## FRigUnit_GetSpaceTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetSpaceTransform.h, строка 47 · prototype

```
FRigUnit_GetSpaceTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42833"></a>

## FRigUnit_GetTransform::FRigUnit_GetTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetTransform.h, строка 18 · function

```
FRigUnit_GetTransform::FRigUnit_GetTransform()
```

AST · строки 18–24

```
19 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Space(ERigVMTransformSpace::GlobalSpace) , bInitial(false) , Transform(FTransform::Identity) , CachedIndex()
24 Пустое тело функции.
```

<a id="sym-42834"></a>

## FRigUnit_GetTransform::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetTransform.h, строка 26 · prototype

```
UE_API FString FRigUnit_GetTransform::GetUnitLabel() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37847)

<a id="sym-42835"></a>

## FRigUnit_GetTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetTransform.h, строка 28 · prototype

```
FRigUnit_GetTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42836"></a>

## FRigUnit_GetTransformArray::FRigUnit_GetTransformArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetTransform.h, строка 67 · function

```
FRigUnit_GetTransformArray::FRigUnit_GetTransformArray()
```

AST · строки 67–73

```
68 Инициализирует — : Items() , Space(ERigVMTransformSpace::GlobalSpace) , bInitial(false) , Transforms() , CachedIndex()
73 Пустое тело функции.
```

<a id="sym-42837"></a>

## FRigUnit_GetTransformArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetTransform.h, строка 75 · prototype

```
FRigUnit_GetTransformArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42838"></a>

## FRigUnit_GetTransformArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetTransform.h, строка 105 · prototype

```
FRigUnit_GetTransformArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42839"></a>

## FRigUnit_GetTransformItemArray::FRigUnit_GetTransformItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetTransform.h, строка 117 · function

```
FRigUnit_GetTransformItemArray::FRigUnit_GetTransformItemArray()
```

AST · строки 117–123

```
118 Инициализирует — : Items() , Space(ERigVMTransformSpace::GlobalSpace) , bInitial(false) , Transforms() , CachedIndex()
123 Пустое тело функции.
```

<a id="sym-42840"></a>

## FRigUnit_GetTransformItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_GetTransform.h, строка 125 · prototype

```
FRigUnit_GetTransformItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42841"></a>

## FRigDispatch_MetadataBase::FRigDispatch_MetadataBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 18 · function

```
FRigDispatch_MetadataBase::FRigDispatch_MetadataBase()
```

AST · строки 18–21

```
20 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-42842"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 24 · function

```
bool FRigDispatch_MetadataBase::Equals(const T & A,const T & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает A.Equals(B)
```

<a id="sym-42843"></a>

## FRigDispatch_MetadataBase::ArrayEquals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 30 · function

```
bool FRigDispatch_MetadataBase::ArrayEquals(const TArray<T> & A,const TArray<T> & B)
```

AST · строки 30–44

```
32 Если (A.Num() != B.Num())
34   Возвращает false
36 Цикл — for(int32 Index = 0; Index < A.Num(); Index++)
38   Если (!Equals<T>(A[Index], B[Index]))
40     Возвращает false
43 Возвращает true
```

<a id="sym-42844"></a>

## FRigDispatch_MetadataBase::GetNodeTitle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 47 · prototype

```
UE_API FString FRigDispatch_MetadataBase::GetNodeTitle(const FRigVMTemplateTypeMap & InTypes) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37852)

<a id="sym-42845"></a>

## FRigDispatch_MetadataBase::GetNodeTitlePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 48 · function

```
FString FRigDispatch_MetadataBase::GetNodeTitlePrefix() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает FString()
```

<a id="sym-42846"></a>

## FRigDispatch_MetadataBase::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 50 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_MetadataBase::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37853)

<a id="sym-42847"></a>

## FRigDispatch_MetadataBase::IsSetMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 51 · function

```
bool FRigDispatch_MetadataBase::IsSetMetadata() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-42848"></a>

## FRigDispatch_MetadataBase::GetArgumentDefaultValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 54 · prototype

```
UE_API FString FRigDispatch_MetadataBase::GetArgumentDefaultValue(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37855)

<a id="sym-42849"></a>

## FRigDispatch_MetadataBase::GetArgumentMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 55 · prototype

```
UE_API FString FRigDispatch_MetadataBase::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37856)

<a id="sym-42850"></a>

## FRigDispatch_MetadataBase::GetArgumentTooltip

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 56 · prototype

```
UE_API FText FRigDispatch_MetadataBase::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37854)

<a id="sym-42851"></a>

## FRigDispatch_MetadataBase::GetValueTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 61 · prototype

```
UE_API const TArray<TRigVMTypeIndex> & FRigDispatch_MetadataBase::GetValueTypes(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37857)

<a id="sym-42852"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 84 · function

```
bool FRigDispatch_MetadataBase::Equals(const bool & A,const bool & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 84–87

```
86 Возвращает A == B
```

<a id="sym-42853"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 90 · function

```
bool FRigDispatch_MetadataBase::Equals(const int32 & A,const int32 & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 90–93

```
92 Возвращает A == B
```

<a id="sym-42854"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 96 · function

```
bool FRigDispatch_MetadataBase::Equals(const float & A,const float & B)
```

Возвращает результат FMath::IsNearlyEqual с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает FMath::IsNearlyEqual(A, B)
```

<a id="sym-42855"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 102 · function

```
bool FRigDispatch_MetadataBase::Equals(const double & A,const double & B)
```

Возвращает результат FMath::IsNearlyEqual с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FMath::IsNearlyEqual(A, B)
```

<a id="sym-42856"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 108 · function

```
bool FRigDispatch_MetadataBase::Equals(const FName & A,const FName & B)
```

Возвращает результат A.IsEqual с аргументами B, ENameCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает A.IsEqual(B, ENameCase::CaseSensitive)
```

<a id="sym-42857"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 114 · function

```
bool FRigDispatch_MetadataBase::Equals(const FRigElementKey & A,const FRigElementKey & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 114–117

```
116 Возвращает A == B
```

<a id="sym-42858"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 120 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<bool> & A,const TArray<bool> & B)
```

AST · строки 120–123

```
122 Возвращает ArrayEquals<bool>(A, B)
```

<a id="sym-42859"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 126 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<int32> & A,const TArray<int32> & B)
```

AST · строки 126–129

```
128 Возвращает ArrayEquals<int32>(A, B)
```

<a id="sym-42860"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 132 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<float> & A,const TArray<float> & B)
```

AST · строки 132–135

```
134 Возвращает ArrayEquals<float>(A, B)
```

<a id="sym-42861"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 138 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<double> & A,const TArray<double> & B)
```

AST · строки 138–141

```
140 Возвращает ArrayEquals<double>(A, B)
```

<a id="sym-42862"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 144 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<FName> & A,const TArray<FName> & B)
```

AST · строки 144–147

```
146 Возвращает ArrayEquals<FName>(A, B)
```

<a id="sym-42863"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 150 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<FRigElementKey> & A,const TArray<FRigElementKey> & B)
```

AST · строки 150–153

```
152 Возвращает ArrayEquals<FRigElementKey>(A, B)
```

<a id="sym-42864"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 156 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<FVector> & A,const TArray<FVector> & B)
```

AST · строки 156–159

```
158 Возвращает ArrayEquals<FVector>(A, B)
```

<a id="sym-42865"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 162 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<FRotator> & A,const TArray<FRotator> & B)
```

AST · строки 162–165

```
164 Возвращает ArrayEquals<FRotator>(A, B)
```

<a id="sym-42866"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 168 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<FQuat> & A,const TArray<FQuat> & B)
```

AST · строки 168–171

```
170 Возвращает ArrayEquals<FQuat>(A, B)
```

<a id="sym-42867"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 174 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<FTransform> & A,const TArray<FTransform> & B)
```

AST · строки 174–177

```
176 Возвращает ArrayEquals<FTransform>(A, B)
```

<a id="sym-42868"></a>

## FRigDispatch_MetadataBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 180 · function

```
bool FRigDispatch_MetadataBase::Equals(const TArray<FLinearColor> & A,const TArray<FLinearColor> & B)
```

AST · строки 180–183

```
182 Возвращает ArrayEquals<FLinearColor>(A, B)
```

<a id="sym-42869"></a>

## FRigDispatch_GetMetadata::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 193 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_GetMetadata::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37858)

<a id="sym-42870"></a>

## FRigDispatch_GetMetadata::FindMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 197 · prototype

```
UE_API FRigBaseMetadata * FRigDispatch_GetMetadata::FindMetadata(const FRigVMExtendedExecuteContext & InContext,const FRigElementKey & InKey,const FName & InName,ERigMetadataType InType,ERigMetaDataNameSpace InNameSpace,FCachedRigElement & Cache)
```

[Разбор связанной реализации](symbols-0038.md#sym-37859)

<a id="sym-42871"></a>

## FRigDispatch_GetMetadata::GetDispatchFunctionImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 198 · prototype

```
UE_API FRigVMFunctionPtr FRigDispatch_GetMetadata::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37860)

<a id="sym-42872"></a>

## FRigDispatch_GetMetadata::CheckArgumentTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 202 · function

```
bool FRigDispatch_GetMetadata::CheckArgumentTypes(FRigVMMemoryHandleArray Handles) const
```

AST · строки 202–211

```
204 Возвращает CheckArgumentType(Handles[ItemArgIndex].IsType<FRigElementKey>(), ItemArgName) && CheckArgumentType(Handles[NameArgIndex].IsType<FName>(), NameArgName) && CheckArgumentType(Handles[NameSpaceArgIndex].IsType<ERigMetaDataNameSpace>(), NameSpaceArgName) && CheckArgumentType(Handles[CacheArgIndex].IsType<FCachedRigElement>(true), CacheArgName) && CheckArgumentType(Handles[DefaultArgIndex].IsType<ValueType>(), DefaultArgName) && CheckArgumentType(Handles[ValueArgIndex].IsType<ValueType>(), ValueArgName) && CheckArgumentType(Handles[FoundArgIndex].IsType<bool>(), FoundArgName)
```

<a id="sym-42873"></a>

## FRigDispatch_GetMetadata::GetMetadataDispatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 215 · function

```
void FRigDispatch_GetMetadata::GetMetadataDispatch(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 215–256

```
217 Объявляет — const FRigDispatch_GetMetadata* Factory = static_cast<const FRigDispatch_GetMetadata*>(InContext.Factory);
219 Ветка препроцессора — #if WITH_EDITOR
220   Если (!Factory->CheckArgumentTypes<ValueType>(Handles))
222     Завершает вызов без значения
227 Объявляет — const FRigElementKey& Item = *reinterpret_cast<const FRigElementKey*>(Handles[Factory->ItemArgIndex].GetInputData());
228 Объявляет — const FName& Name = *reinterpret_cast<const FName*>(Handles[Factory->NameArgIndex].GetInputData());
229 Объявляет — const ERigMetaDataNameSpace NameSpace = *reinterpret_cast<const ERigMetaDataNameSpace*>(Handles[Factory->NameSpaceArgIndex].GetInputData());
230 Объявляет — FCachedRigElement& Cache = *reinterpret_cast<FCachedRigElement*>(Handles[Factory->CacheArgIndex].GetPrivateData(InContext.GetSlice().GetIndex()));
231 Объявляет — const ValueType& Default = *reinterpret_cast<const ValueType*>(Handles[Factory->DefaultArgIndex].GetInputData());
232 Объявляет — ValueType& Value = *reinterpret_cast<ValueType*>(Handles[Factory->ValueArgIndex].GetOutputData());
233 Объявляет — bool& Found = *reinterpret_cast<bool*>(Handles[Factory->FoundArgIndex].GetOutputData());
236 Если (const MetadataType* Md = Cast<MetadataType>(FindMetadata(InContext, Item, Name, EnumValue, NameSpace, Cache)))
238   Записывает в Value значение Md->GetValue()
239   Записывает в Found значение true
241   Ветка препроцессора — #if WITH_EDITOR
242     Объявляет — const FControlRigExecuteContext& ExecuteContext = InContext.GetPublicData<FControlRigExecuteContext>();
243     Если (ExecuteContext.Hierarchy->bRecordInstructionsAtRuntime)
245       Объявляет — const FName VMName = ExecuteContext.GetRigModuleInstance() ? ExecuteContext.GetRigModuleInstance()->Name : NAME_None;
246       Объявляет — const FInstructionRecord Record(ExecuteContext.GetInstructionIndex(), InContext.GetSlice().GetIndex(), Cache.GetIndex(), VMName, Md->GetName());
247       Вызывает ExecuteContext.AddReadInstructionRecord(Record)
251 Иначе
253   Записывает в Value значение Default
254   Записывает в Found значение false
```

<a id="sym-42874"></a>

## FRigDispatch_SetMetadata::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 267 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_SetMetadata::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37861)

<a id="sym-42875"></a>

## FRigDispatch_SetMetadata::GetExecuteArguments_Impl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 268 · prototype

```
UE_API const TArray<FRigVMExecuteArgument> & FRigDispatch_SetMetadata::GetExecuteArguments_Impl(const FRigVMDispatchContext & InContext) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37862)

<a id="sym-42876"></a>

## FRigDispatch_SetMetadata::IsSetMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 269 · function

```
bool FRigDispatch_SetMetadata::IsSetMetadata() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 269–269

```
269 Возвращает true
```

<a id="sym-42877"></a>

## FRigDispatch_SetMetadata::FindOrAddMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 273 · prototype

```
UE_API FRigBaseMetadata * FRigDispatch_SetMetadata::FindOrAddMetadata(const FControlRigExecuteContext & InContext,const FRigElementKey & InKey,const FName & InName,ERigMetadataType InType,ERigMetaDataNameSpace InNameSpace,FCachedRigElement & Cache)
```

[Разбор связанной реализации](symbols-0038.md#sym-37863)

<a id="sym-42878"></a>

## FRigDispatch_SetMetadata::GetDispatchFunctionImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 274 · prototype

```
UE_API FRigVMFunctionPtr FRigDispatch_SetMetadata::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37864)

<a id="sym-42879"></a>

## FRigDispatch_SetMetadata::CheckArgumentTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 278 · function

```
bool FRigDispatch_SetMetadata::CheckArgumentTypes(FRigVMMemoryHandleArray Handles) const
```

AST · строки 278–286

```
280 Возвращает CheckArgumentType(Handles[ItemArgIndex].IsType<FRigElementKey>(), ItemArgName) && CheckArgumentType(Handles[NameArgIndex].IsType<FName>(), NameArgName) && CheckArgumentType(Handles[NameSpaceArgIndex].IsType<ERigMetaDataNameSpace>(), NameSpaceArgName) && CheckArgumentType(Handles[CacheArgIndex].IsType<FCachedRigElement>(true), CacheArgName) && CheckArgumentType(Handles[ValueArgIndex].IsType<ValueType>(), ValueArgName) && CheckArgumentType(Handles[SuccessArgIndex].IsType<bool>(), SuccessArgName)
```

<a id="sym-42880"></a>

## FRigDispatch_SetMetadata::SetMetadataDispatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 290 · function

```
void FRigDispatch_SetMetadata::SetMetadataDispatch(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 290–333

```
292 Объявляет — const FRigDispatch_SetMetadata* Factory = static_cast<const FRigDispatch_SetMetadata*>(InContext.Factory);
294 Ветка препроцессора — #if WITH_EDITOR
295   Если (!Factory->CheckArgumentTypes<ValueType>(Handles))
297     Завершает вызов без значения
302 Объявляет — FControlRigExecuteContext& ExecuteContext = InContext.GetPublicData<FControlRigExecuteContext>();
303 Объявляет — const FRigElementKey& Item = *(const FRigElementKey*)Handles[Factory->ItemArgIndex].GetInputData();
304 Объявляет — const FName& Name = *(const FName*)Handles[Factory->NameArgIndex].GetInputData();
305 Объявляет — const ERigMetaDataNameSpace NameSpace = *(const ERigMetaDataNameSpace*)Handles[Factory->NameSpaceArgIndex].GetInputData();
306 Объявляет — FCachedRigElement& Cache = *(FCachedRigElement*)Handles[Factory->CacheArgIndex].GetPrivateData(InContext.GetSlice().GetIndex());
307 Объявляет — ValueType& Value = *(ValueType*)Handles[Factory->ValueArgIndex].GetOutputData();
308 Объявляет — bool& Success = *(bool*)Handles[Factory->SuccessArgIndex].GetOutputData();
311 Если (MetadataType* Md = Cast<MetadataType>(FindOrAddMetadata(ExecuteContext, Item, Name, EnumValue, NameSpace, Cache)))
313   Ветка препроцессора — #if WITH_EDITOR
314     Если (ExecuteContext.Hierarchy->bRecordInstructionsAtRuntime)
316       Объявляет — const FName VMName = ExecuteContext.GetRigModuleInstance() ? ExecuteContext.GetRigModuleInstance()->Name : NAME_None;
317       Объявляет — const FInstructionRecord Record(ExecuteContext.GetInstructionIndex(), InContext.GetSlice().GetIndex(), Cache.GetIndex(), VMName, Md->GetName());
318       Вызывает ExecuteContext.AddWrittenInstructionRecord(Record)
322   Если (!Equals<ValueType>(Md->GetValue(), Value))
324     Записывает в Md->GetValue() значение Value
325     Операция — ExecuteContext.Hierarchy->MetadataVersion++
327   Записывает в Success значение true
329 Иначе
331   Записывает в Success значение false
```

<a id="sym-42881"></a>

## FRigUnit_RemoveMetadata::FRigUnit_RemoveMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 344 · function

```
FRigUnit_RemoveMetadata::FRigUnit_RemoveMetadata()
```

AST · строки 344–350

```
345 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Name(NAME_None) , NameSpace(ERigMetaDataNameSpace::Self) , Removed(false) , CachedIndex()
350 Пустое тело функции.
```

<a id="sym-42882"></a>

## FRigUnit_RemoveMetadata::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 352 · prototype

```
FRigUnit_RemoveMetadata::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42883"></a>

## FRigUnit_RemoveAllMetadata::FRigUnit_RemoveAllMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 390 · function

```
FRigUnit_RemoveAllMetadata::FRigUnit_RemoveAllMetadata()
```

AST · строки 390–395

```
391 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , NameSpace(ERigMetaDataNameSpace::Self) , Removed(false) , CachedIndex()
395 Пустое тело функции.
```

<a id="sym-42884"></a>

## FRigUnit_RemoveAllMetadata::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 397 · prototype

```
FRigUnit_RemoveAllMetadata::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42885"></a>

## FRigUnit_HasMetadata::FRigUnit_HasMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 429 · function

```
FRigUnit_HasMetadata::FRigUnit_HasMetadata()
```

AST · строки 429–436

```
430 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Name(NAME_None) , Type(ERigMetadataType::Float) , NameSpace(ERigMetaDataNameSpace::Self) , Found(false) , CachedIndex()
436 Пустое тело функции.
```

<a id="sym-42886"></a>

## FRigUnit_HasMetadata::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 438 · prototype

```
FRigUnit_HasMetadata::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42887"></a>

## FRigUnit_FindItemsWithMetadata::FRigUnit_FindItemsWithMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 482 · function

```
FRigUnit_FindItemsWithMetadata::FRigUnit_FindItemsWithMetadata()
```

AST · строки 482–487

```
483 Инициализирует — : Name(NAME_None) , Type(ERigMetadataType::Float) , NameSpace(ERigMetaDataNameSpace::Self) , Items()
487 Пустое тело функции.
```

<a id="sym-42888"></a>

## FRigUnit_FindItemsWithMetadata::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 489 · prototype

```
FRigUnit_FindItemsWithMetadata::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42889"></a>

## FRigUnit_GetMetadataTags::FRigUnit_GetMetadataTags

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 523 · function

```
FRigUnit_GetMetadataTags::FRigUnit_GetMetadataTags()
```

AST · строки 523–527

```
524 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Tags() , CachedIndex()
527 Пустое тело функции.
```

<a id="sym-42890"></a>

## FRigUnit_GetMetadataTags::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 529 · prototype

```
FRigUnit_GetMetadataTags::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42891"></a>

## FRigUnit_SetMetadataTag::FRigUnit_SetMetadataTag

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 557 · function

```
FRigUnit_SetMetadataTag::FRigUnit_SetMetadataTag()
```

AST · строки 557–562

```
558 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Tag(NAME_None) , NameSpace(ERigMetaDataNameSpace::Self) , CachedIndex()
562 Пустое тело функции.
```

<a id="sym-42892"></a>

## FRigUnit_SetMetadataTag::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 564 · prototype

```
FRigUnit_SetMetadataTag::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42893"></a>

## FRigUnit_SetMetadataTagArray::FRigUnit_SetMetadataTagArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 598 · function

```
FRigUnit_SetMetadataTagArray::FRigUnit_SetMetadataTagArray()
```

AST · строки 598–603

```
599 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Tags() , NameSpace(ERigMetaDataNameSpace::Self) , CachedIndex()
603 Пустое тело функции.
```

<a id="sym-42894"></a>

## FRigUnit_SetMetadataTagArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 605 · prototype

```
FRigUnit_SetMetadataTagArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42895"></a>

## FRigUnit_RemoveMetadataTag::FRigUnit_RemoveMetadataTag

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 639 · function

```
FRigUnit_RemoveMetadataTag::FRigUnit_RemoveMetadataTag()
```

AST · строки 639–645

```
640 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Tag(NAME_None) , NameSpace(ERigMetaDataNameSpace::Self) , Removed(false) , CachedIndex()
645 Пустое тело функции.
```

<a id="sym-42896"></a>

## FRigUnit_RemoveMetadataTag::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 647 · prototype

```
FRigUnit_RemoveMetadataTag::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42897"></a>

## FRigUnit_HasMetadataTag::FRigUnit_HasMetadataTag

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 687 · function

```
FRigUnit_HasMetadataTag::FRigUnit_HasMetadataTag()
```

AST · строки 687–693

```
688 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Tag(NAME_None) , NameSpace(ERigMetaDataNameSpace::Self) , Found(false) , CachedIndex()
693 Пустое тело функции.
```

<a id="sym-42898"></a>

## FRigUnit_HasMetadataTag::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 695 · prototype

```
FRigUnit_HasMetadataTag::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42899"></a>

## FRigUnit_HasMetadataTagArray::FRigUnit_HasMetadataTagArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 733 · function

```
FRigUnit_HasMetadataTagArray::FRigUnit_HasMetadataTagArray()
```

AST · строки 733–739

```
734 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Tags() , NameSpace(ERigMetaDataNameSpace::Self) , Found(false) , CachedIndex()
739 Пустое тело функции.
```

<a id="sym-42900"></a>

## FRigUnit_HasMetadataTagArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 741 · prototype

```
FRigUnit_HasMetadataTagArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42901"></a>

## FRigUnit_FindItemsWithMetadataTag::FRigUnit_FindItemsWithMetadataTag

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 779 · function

```
FRigUnit_FindItemsWithMetadataTag::FRigUnit_FindItemsWithMetadataTag()
```

AST · строки 779–783

```
780 Инициализирует — : Tag(NAME_None) , NameSpace(ERigMetaDataNameSpace::Self) , Items()
783 Пустое тело функции.
```

<a id="sym-42902"></a>

## FRigUnit_FindItemsWithMetadataTag::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 785 · prototype

```
FRigUnit_FindItemsWithMetadataTag::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42903"></a>

## FRigUnit_FindItemsWithMetadataTagArray::FRigUnit_FindItemsWithMetadataTagArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 813 · function

```
FRigUnit_FindItemsWithMetadataTagArray::FRigUnit_FindItemsWithMetadataTagArray()
```

AST · строки 813–817

```
814 Инициализирует — : Tags() , NameSpace(ERigMetaDataNameSpace::Self) , Items()
817 Пустое тело функции.
```

<a id="sym-42904"></a>

## FRigUnit_FindItemsWithMetadataTagArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 819 · prototype

```
FRigUnit_FindItemsWithMetadataTagArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42905"></a>

## FRigUnit_FilterItemsByMetadataTags::FRigUnit_FilterItemsByMetadataTags

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 847 · function

```
FRigUnit_FilterItemsByMetadataTags::FRigUnit_FilterItemsByMetadataTags()
```

AST · строки 847–853

```
848 Инициализирует — : Items() , Tags() , NameSpace(ERigMetaDataNameSpace::Self) , Inclusive(true) , Result()
853 Пустое тело функции.
```

<a id="sym-42906"></a>

## FRigUnit_FilterItemsByMetadataTags::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 855 · prototype

```
FRigUnit_FilterItemsByMetadataTags::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42907"></a>

## FRigDispatch_GetModuleMetadata::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 898 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_GetModuleMetadata::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37881)

<a id="sym-42908"></a>

## FRigDispatch_GetModuleMetadata::GetNodeTitlePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 900 · function

```
FString FRigDispatch_GetModuleMetadata::GetNodeTitlePrefix() const
```

Возвращает результат TEXT с аргументами "Module ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–900

```
900 Возвращает TEXT("Module ")
```

<a id="sym-42909"></a>

## FRigDispatch_GetModuleMetadata::FindMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 905 · prototype

```
UE_API FRigBaseMetadata * FRigDispatch_GetModuleMetadata::FindMetadata(const FRigVMExtendedExecuteContext & InContext,const FName & InName,ERigMetadataType InType,ERigMetaDataNameSpace InNameSpace)
```

[Разбор связанной реализации](symbols-0038.md#sym-37882)

<a id="sym-42910"></a>

## FRigDispatch_GetModuleMetadata::GetDispatchFunctionImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 906 · prototype

```
UE_API FRigVMFunctionPtr FRigDispatch_GetModuleMetadata::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37883)

<a id="sym-42911"></a>

## FRigDispatch_GetModuleMetadata::CheckArgumentTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 910 · function

```
bool FRigDispatch_GetModuleMetadata::CheckArgumentTypes(FRigVMMemoryHandleArray Handles) const
```

AST · строки 910–917

```
912 Возвращает CheckArgumentType(Handles[NameArgIndex].IsType<FName>(), NameArgName) && CheckArgumentType(Handles[NameSpaceArgIndex].IsType<ERigMetaDataNameSpace>(), NameSpaceArgName) && CheckArgumentType(Handles[DefaultArgIndex].IsType<ValueType>(), DefaultArgName) && CheckArgumentType(Handles[ValueArgIndex].IsType<ValueType>(), ValueArgName) && CheckArgumentType(Handles[FoundArgIndex].IsType<bool>(), FoundArgName)
```

<a id="sym-42912"></a>

## FRigDispatch_GetModuleMetadata::GetModuleMetadataDispatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 921 · function

```
void FRigDispatch_GetModuleMetadata::GetModuleMetadataDispatch(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 921–950

```
923 Объявляет — const FRigDispatch_GetModuleMetadata* Factory = static_cast<const FRigDispatch_GetModuleMetadata*>(InContext.Factory);
925 Ветка препроцессора — #if WITH_EDITOR
926   Если (!Factory->CheckArgumentTypes<ValueType>(Handles))
928     Завершает вызов без значения
933 Объявляет — const FName& Name = *reinterpret_cast<const FName*>(Handles[Factory->NameArgIndex].GetInputData());
934 Объявляет — const ERigMetaDataNameSpace NameSpace = *reinterpret_cast<const ERigMetaDataNameSpace*>(Handles[Factory->NameSpaceArgIndex].GetInputData());
935 Объявляет — const ValueType& Default = *reinterpret_cast<const ValueType*>(Handles[Factory->DefaultArgIndex].GetInputData());
936 Объявляет — ValueType& Value = *reinterpret_cast<ValueType*>(Handles[Factory->ValueArgIndex].GetOutputData());
937 Объявляет — bool& Found = *reinterpret_cast<bool*>(Handles[Factory->FoundArgIndex].GetOutputData());
940 Если (const MetadataType* Md = Cast<MetadataType>(FindMetadata(InContext, Name, EnumValue, NameSpace)))
942   Записывает в Value значение Md->GetValue()
943   Записывает в Found значение true
945 Иначе
947   Записывает в Value значение Default
948   Записывает в Found значение false
```

<a id="sym-42913"></a>

## FRigDispatch_SetModuleMetadata::GetArgumentInfos

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 961 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigDispatch_SetModuleMetadata::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37884)

<a id="sym-42914"></a>

## FRigDispatch_SetModuleMetadata::GetNodeTitlePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 963 · function

```
FString FRigDispatch_SetModuleMetadata::GetNodeTitlePrefix() const
```

Возвращает результат TEXT с аргументами "Module ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–963

```
963 Возвращает TEXT("Module ")
```

<a id="sym-42915"></a>

## FRigDispatch_SetModuleMetadata::FindOrAddMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 968 · prototype

```
UE_API FRigBaseMetadata * FRigDispatch_SetModuleMetadata::FindOrAddMetadata(const FControlRigExecuteContext & InContext,const FName & InName,ERigMetadataType InType,ERigMetaDataNameSpace InNameSpace)
```

[Разбор связанной реализации](symbols-0038.md#sym-37885)

<a id="sym-42916"></a>

## FRigDispatch_SetModuleMetadata::GetDispatchFunctionImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 969 · prototype

```
UE_API FRigVMFunctionPtr FRigDispatch_SetModuleMetadata::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37886)

<a id="sym-42917"></a>

## FRigDispatch_SetModuleMetadata::CheckArgumentTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 973 · function

```
bool FRigDispatch_SetModuleMetadata::CheckArgumentTypes(FRigVMMemoryHandleArray Handles) const
```

AST · строки 973–979

```
975 Возвращает CheckArgumentType(Handles[NameArgIndex].IsType<FName>(), NameArgName) && CheckArgumentType(Handles[NameSpaceArgIndex].IsType<ERigMetaDataNameSpace>(), NameSpaceArgName) && CheckArgumentType(Handles[ValueArgIndex].IsType<ValueType>(), ValueArgName) && CheckArgumentType(Handles[SuccessArgIndex].IsType<bool>(), SuccessArgName)
```

<a id="sym-42918"></a>

## FRigDispatch_SetModuleMetadata::SetModuleMetadataDispatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_Metadata.h, строка 983 · function

```
void FRigDispatch_SetModuleMetadata::SetModuleMetadataDispatch(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 983–1015

```
985 Объявляет — const FRigDispatch_SetModuleMetadata* Factory = static_cast<const FRigDispatch_SetModuleMetadata*>(InContext.Factory);
987 Ветка препроцессора — #if WITH_EDITOR
988   Если (!Factory->CheckArgumentTypes<ValueType>(Handles))
990     Завершает вызов без значения
995 Объявляет — FControlRigExecuteContext& ExecuteContext = InContext.GetPublicData<FControlRigExecuteContext>();
996 Объявляет — const FName& Name = *(const FName*)Handles[Factory->NameArgIndex].GetInputData();
997 Объявляет — const ERigMetaDataNameSpace NameSpace = *(const ERigMetaDataNameSpace*)Handles[Factory->NameSpaceArgIndex].GetInputData();
998 Объявляет — ValueType& Value = *(ValueType*)Handles[Factory->ValueArgIndex].GetOutputData();
999 Объявляет — bool& Success = *(bool*)Handles[Factory->SuccessArgIndex].GetOutputData();
1002 Если (MetadataType* Md = Cast<MetadataType>(FindOrAddMetadata(ExecuteContext, Name, EnumValue, NameSpace)))
1004   Если (!Equals<ValueType>(Md->GetValue(), Value))
1006     Записывает в Md->GetValue() значение Value
1007     Операция — ExecuteContext.Hierarchy->MetadataVersion++
1009   Записывает в Success значение true
1011 Иначе
1013   Записывает в Success значение false
```

<a id="sym-42919"></a>

## FRigUnit_OffsetTransformForItem::FRigUnit_OffsetTransformForItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_OffsetTransform.h, строка 18 · function

```
FRigUnit_OffsetTransformForItem::FRigUnit_OffsetTransformForItem()
```

AST · строки 18–24

```
19 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , OffsetTransform(FTransform::Identity) , Weight(1.f) , bPropagateToChildren(true) , CachedIndex()
24 Пустое тело функции.
```

<a id="sym-42920"></a>

## FRigUnit_OffsetTransformForItem::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_OffsetTransform.h, строка 27 · prototype

```
UE_API bool FRigUnit_OffsetTransformForItem::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0038.md#sym-37888)

<a id="sym-42921"></a>

## FRigUnit_OffsetTransformForItem::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_OffsetTransform.h, строка 28 · prototype

```
UE_API bool FRigUnit_OffsetTransformForItem::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0038.md#sym-37889)

<a id="sym-42922"></a>

## FRigUnit_OffsetTransformForItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_OffsetTransform.h, строка 31 · prototype

```
FRigUnit_OffsetTransformForItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42923"></a>

## FRigUnit_ParentSwitchConstraint::FRigUnit_ParentSwitchConstraint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ParentSwitchConstraint.h, строка 20 · function

```
FRigUnit_ParentSwitchConstraint::FRigUnit_ParentSwitchConstraint()
```

AST · строки 20–27

```
21 Инициализирует — : Subject(NAME_None, ERigElementType::Null) , ParentIndex(0) , Weight(1.0f) , Switched(false) , CachedSubject(FCachedRigElement()) , CachedParent(FCachedRigElement())
27 Пустое тело функции.
```

<a id="sym-42924"></a>

## FRigUnit_ParentSwitchConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ParentSwitchConstraint.h, строка 29 · prototype

```
FRigUnit_ParentSwitchConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42925"></a>

## FRigUnit_ParentSwitchConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ParentSwitchConstraint.h, строка 86 · prototype

```
FRigUnit_ParentSwitchConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42926"></a>

## FRigUnit_ParentSwitchConstraintArray::FRigUnit_ParentSwitchConstraintArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ParentSwitchConstraint.h, строка 99 · function

```
FRigUnit_ParentSwitchConstraintArray::FRigUnit_ParentSwitchConstraintArray()
```

AST · строки 99–106

```
100 Инициализирует — : Subject(NAME_None, ERigElementType::Null) , ParentIndex(0) , Weight(1.0f) , Switched(false) , CachedSubject(FCachedRigElement()) , CachedParent(FCachedRigElement())
106 Пустое тело функции.
```

<a id="sym-42927"></a>

## FRigUnit_ParentSwitchConstraintArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ParentSwitchConstraint.h, строка 108 · prototype

```
FRigUnit_ParentSwitchConstraintArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42928"></a>

## FRigUnit_ParentSwitchConstraintArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ParentSwitchConstraint.h, строка 165 · prototype

```
FRigUnit_ParentSwitchConstraintArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42929"></a>

## FRigUnit_PoseAsset_PoseInfo::FRigUnit_PoseAsset_PoseInfo

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 15 · function

```
FRigUnit_PoseAsset_PoseInfo::FRigUnit_PoseAsset_PoseInfo()
```

AST · строки 15–21

```
16 Инициализирует — : PoseName(NAME_None) , PoseIndex(INDEX_NONE) , UseWeightFromCurve(false) , Weight(1.f)
20 Пустое тело функции.
```

<a id="sym-42930"></a>

## FRigUnit_PoseAssetBase::FRigUnit_PoseAssetBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 55 · function

```
FRigUnit_PoseAssetBase::FRigUnit_PoseAssetBase()
```

AST · строки 55–58

```
56 Инициализирует — : PoseAsset(nullptr)
57 Пустое тело функции.
```

<a id="sym-42931"></a>

## FRigUnit_PoseAsset_WorkData::FRigUnit_PoseAsset_WorkData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 74 · function

```
FRigUnit_PoseAsset_WorkData::FRigUnit_PoseAsset_WorkData()
```

AST · строки 74–80

```
75 Инициализирует — : LastPoseIndex(0) , LastBoneHash(0) , LastCurveHash(0) , bFilterByInfluences(false)
79 Пустое тело функции.
```

<a id="sym-42932"></a>

## FRigUnit_PoseAsset_WorkData::ValidatePose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 144 · prototype

```
int32 FRigUnit_PoseAsset_WorkData::ValidatePose(const FRigVMExecuteContext & ExecuteContext,const UPoseAsset * InPoseAsset,const FName & InPoseName,bool bReportWarning)
```

[Разбор связанной реализации](symbols-0038.md#sym-37917)

<a id="sym-42933"></a>

## FRigUnit_PoseAsset_WorkData::GetTargetSkeleton

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 145 · prototype

```
const USkeleton * FRigUnit_PoseAsset_WorkData::GetTargetSkeleton(const FRigVMExecuteContext & InExecuteContext)
```

[Разбор связанной реализации](symbols-0038.md#sym-37918)

<a id="sym-42934"></a>

## FRigUnit_PoseAsset_WorkData::UpdateBoneHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 146 · prototype

```
void FRigUnit_PoseAsset_WorkData::UpdateBoneHash(const URigHierarchy * InHierarchy,const UPoseAsset * InPoseAsset,const TArrayView<const FPoseCurve> & InPoses,const TArrayView<const FRigElementKey> & InItems)
```

[Разбор связанной реализации](symbols-0038.md#sym-37919)

<a id="sym-42935"></a>

## FRigUnit_PoseAsset_WorkData::UpdateCurveHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 147 · prototype

```
void FRigUnit_PoseAsset_WorkData::UpdateCurveHash(const URigHierarchy * InHierarchy,const UPoseAsset * InPoseAsset,const TArrayView<const FPoseCurve> & InPoses,const TArrayView<const FRigElementKey> & InItems)
```

[Разбор связанной реализации](symbols-0038.md#sym-37920)

<a id="sym-42936"></a>

## FRigUnit_PoseAsset_WorkData::FilterBoneItems

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 148 · prototype

```
TArrayView<const FRigElementKey> FRigUnit_PoseAsset_WorkData::FilterBoneItems(const UPoseAsset * InPoseAsset,const URigHierarchy * InHierarchy,const TArrayView<const FRigElementKey> & InItems,const TArray<FPoseAssetInfluenceForPose> & InInfluences)
```

[Разбор связанной реализации](symbols-0038.md#sym-37921)

<a id="sym-42937"></a>

## FRigUnit_PoseAsset_WorkData::FilterCurveItems

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 149 · prototype

```
TArrayView<const FRigElementKey> FRigUnit_PoseAsset_WorkData::FilterCurveItems(const UPoseAsset * InPoseAsset,const URigHierarchy * InHierarchy,const TArrayView<const FRigElementKey> & InItems)
```

[Разбор связанной реализации](symbols-0038.md#sym-37923)

<a id="sym-42938"></a>

## FRigUnit_PoseAsset_WorkData::GetAnimationPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 150 · prototype

```
bool FRigUnit_PoseAsset_WorkData::GetAnimationPose(const FControlRigExecuteContext & ExecuteContext,const UPoseAsset * InPoseAsset,const URigHierarchy * InHierarchy,const TArrayView<const FPoseCurve> & InPoses,const TArrayView<const FRigElementKey> & InItems,TArrayView<const FRigElementKey> & OutKeys,TArray<FTransform> & OutBoneTransforms,TArrayView<const FRigElementKey> & OutCurveKeys,TArray<float> & OutCurveValues)
```

[Разбор связанной реализации](symbols-0038.md#sym-37925)

<a id="sym-42939"></a>

## FRigUnit_PoseAssetGetPoseNames::FRigUnit_PoseAssetGetPoseNames

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 169 · function

```
FRigUnit_PoseAssetGetPoseNames::FRigUnit_PoseAssetGetPoseNames()
```

AST · строки 169–171

```
170 Пустое тело функции.
```

<a id="sym-42940"></a>

## FRigUnit_PoseAssetGetPoseNames::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 173 · prototype

```
FRigUnit_PoseAssetGetPoseNames::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42941"></a>

## FRigUnit_PoseAssetGetActivePoses::FRigUnit_PoseAssetGetActivePoses

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 191 · function

```
FRigUnit_PoseAssetGetActivePoses::FRigUnit_PoseAssetGetActivePoses()
```

AST · строки 191–193

```
192 Пустое тело функции.
```

<a id="sym-42942"></a>

## FRigUnit_PoseAssetGetActivePoses::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 195 · prototype

```
FRigUnit_PoseAssetGetActivePoses::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42943"></a>

## FRigUnit_PoseAssetHasRootMotion::FRigUnit_PoseAssetHasRootMotion

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 226 · function

```
FRigUnit_PoseAssetHasRootMotion::FRigUnit_PoseAssetHasRootMotion()
```

AST · строки 226–229

```
227 Инициализирует — : Result(false)
228 Пустое тело функции.
```

<a id="sym-42944"></a>

## FRigUnit_PoseAssetHasRootMotion::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 231 · prototype

```
FRigUnit_PoseAssetHasRootMotion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42945"></a>

## FRigUnit_PoseAssetIsAdditive::FRigUnit_PoseAssetIsAdditive

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 249 · function

```
FRigUnit_PoseAssetIsAdditive::FRigUnit_PoseAssetIsAdditive()
```

AST · строки 249–253

```
250 Инициализирует — : Result(false) , BasePoseName(NAME_None)
252 Пустое тело функции.
```

<a id="sym-42946"></a>

## FRigUnit_PoseAssetIsAdditive::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 255 · prototype

```
FRigUnit_PoseAssetIsAdditive::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42947"></a>

## FRigUnit_PoseAssetGetter::FRigUnit_PoseAssetGetter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 279 · function

```
FRigUnit_PoseAssetGetter::FRigUnit_PoseAssetGetter()
```

AST · строки 279–283

```
280 Инициализирует — : FRigUnit_PoseAssetBase() , PoseName(NAME_None)
282 Пустое тело функции.
```

<a id="sym-42948"></a>

## FRigUnit_PoseAssetContainsPose::FRigUnit_PoseAssetContainsPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 306 · function

```
FRigUnit_PoseAssetContainsPose::FRigUnit_PoseAssetContainsPose()
```

AST · строки 306–310

```
307 Инициализирует — : FRigUnit_PoseAssetGetter() , Result(false)
309 Пустое тело функции.
```

<a id="sym-42949"></a>

## FRigUnit_PoseAssetContainsPose::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 312 · prototype

```
FRigUnit_PoseAssetContainsPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42950"></a>

## FRigUnit_PoseAssetGetBoneNames::FRigUnit_PoseAssetGetBoneNames

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 330 · function

```
FRigUnit_PoseAssetGetBoneNames::FRigUnit_PoseAssetGetBoneNames()
```

AST · строки 330–334

```
331 Инициализирует — : FRigUnit_PoseAssetBase() , Success(false)
333 Пустое тело функции.
```

<a id="sym-42951"></a>

## FRigUnit_PoseAssetGetBoneNames::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 336 · prototype

```
FRigUnit_PoseAssetGetBoneNames::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42952"></a>

## FRigUnit_PoseAssetGetInfluences::FRigUnit_PoseAssetGetInfluences

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 360 · function

```
FRigUnit_PoseAssetGetInfluences::FRigUnit_PoseAssetGetInfluences()
```

AST · строки 360–364

```
361 Инициализирует — : FRigUnit_PoseAssetGetter() , Success(false)
363 Пустое тело функции.
```

<a id="sym-42953"></a>

## FRigUnit_PoseAssetGetInfluences::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 366 · prototype

```
FRigUnit_PoseAssetGetInfluences::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42954"></a>

## FRigUnit_PoseAssetGetBoneIndex::FRigUnit_PoseAssetGetBoneIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 403 · function

```
FRigUnit_PoseAssetGetBoneIndex::FRigUnit_PoseAssetGetBoneIndex()
```

AST · строки 403–410

```
404 Инициализирует — : FRigUnit_PoseAssetBase() , BoneName(NAME_None) , Index(INDEX_NONE) , Success(false) , LastBoneIndex(INDEX_NONE)
409 Пустое тело функции.
```

<a id="sym-42955"></a>

## FRigUnit_PoseAssetGetBoneIndex::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 412 · prototype

```
FRigUnit_PoseAssetGetBoneIndex::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42956"></a>

## FRigUnit_PoseAssetGetPoseForItems::FRigUnit_PoseAssetGetPoseForItems

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 461 · function

```
FRigUnit_PoseAssetGetPoseForItems::FRigUnit_PoseAssetGetPoseForItems()
```

AST · строки 461–467

```
462 Инициализирует — : FRigUnit_PoseAssetBase() , Mode(EPoseAssetGetPoseForItemsMode::ApplyToInitial) , Success(false)
466 Вызывает Poses.AddDefaulted(1)
```

<a id="sym-42957"></a>

## FRigUnit_PoseAssetGetPoseForItems::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 469 · prototype

```
FRigUnit_PoseAssetGetPoseForItems::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42958"></a>

## FRigUnit_PoseAssetGetRigPose::FRigUnit_PoseAssetGetRigPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 537 · function

```
FRigUnit_PoseAssetGetRigPose::FRigUnit_PoseAssetGetRigPose()
```

AST · строки 537–543

```
538 Инициализирует — : FRigUnit_PoseAssetBase() , Mode(EPoseAssetGetPoseForItemsMode::ApplyToInitial) , Success(false)
542 Вызывает Poses.AddDefaulted(1)
```

<a id="sym-42959"></a>

## FRigUnit_PoseAssetGetRigPose::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 545 · prototype

```
FRigUnit_PoseAssetGetRigPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42960"></a>

## FRigUnit_PoseAssetGetCurveNames::FRigUnit_PoseAssetGetCurveNames

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 595 · function

```
FRigUnit_PoseAssetGetCurveNames::FRigUnit_PoseAssetGetCurveNames()
```

AST · строки 595–599

```
596 Инициализирует — : FRigUnit_PoseAssetBase() , Success(false)
598 Пустое тело функции.
```

<a id="sym-42961"></a>

## FRigUnit_PoseAssetGetCurveNames::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 601 · prototype

```
FRigUnit_PoseAssetGetCurveNames::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42962"></a>

## FRigUnit_PoseAssetApplyMultiplePoses::FRigUnit_PoseAssetApplyMultiplePoses

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 625 · function

```
FRigUnit_PoseAssetApplyMultiplePoses::FRigUnit_PoseAssetApplyMultiplePoses()
```

AST · строки 625–634

```
626 Инициализирует — : FRigUnit_PoseAssetBase() , ApplyTransforms(true) , ApplyCurves(true) , bPropagateToChildren(true) , Success(false)
633 Вызывает Poses.AddDefaulted()
```

<a id="sym-42963"></a>

## FRigUnit_PoseAssetApplyMultiplePoses::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 636 · prototype

```
FRigUnit_PoseAssetApplyMultiplePoses::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42964"></a>

## FRigUnit_PoseAssetApplyAllPoses::FRigUnit_PoseAssetApplyAllPoses

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 700 · function

```
FRigUnit_PoseAssetApplyAllPoses::FRigUnit_PoseAssetApplyAllPoses()
```

AST · строки 700–707

```
701 Инициализирует — : FRigUnit_PoseAssetBase() , ApplyTransforms(true) , ApplyCurves(true) , bPropagateToChildren(true) , Success(false)
706 Пустое тело функции.
```

<a id="sym-42965"></a>

## FRigUnit_PoseAssetApplyAllPoses::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PoseAsset.h, строка 709 · prototype

```
FRigUnit_PoseAssetApplyAllPoses::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42966"></a>

## FRigUnit_ProjectTransformToNewParent::FRigUnit_ProjectTransformToNewParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ProjectTransformToNewParent.h, строка 18 · function

```
FRigUnit_ProjectTransformToNewParent::FRigUnit_ProjectTransformToNewParent()
```

AST · строки 18–29

```
19 Инициализирует — : CachedChild(FCachedRigElement()) , CachedOldParent(FCachedRigElement()) , CachedNewParent(FCachedRigElement())
23 Записывает в Child значение FRigElementKey(NAME_None, ERigElementType::Bone)
24 Записывает в bChildInitial значение true
25 Записывает в OldParent значение FRigElementKey(NAME_None, ERigElementType::Bone)
26 Записывает в bOldParentInitial значение true
27 Записывает в NewParent значение FRigElementKey(NAME_None, ERigElementType::Bone)
28 Записывает в bNewParentInitial значение false
```

<a id="sym-42967"></a>

## FRigUnit_ProjectTransformToNewParent::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_ProjectTransformToNewParent.h, строка 31 · prototype

```
FRigUnit_ProjectTransformToNewParent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42968"></a>

## FRigUnit_PropagateTransform::FRigUnit_PropagateTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PropagateTransform.h, строка 19 · function

```
FRigUnit_PropagateTransform::FRigUnit_PropagateTransform()
```

AST · строки 19–25

```
20 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , bRecomputeGlobal(true) , bApplyToChildren(false) , bRecursive(false) , CachedIndex()
25 Пустое тело функции.
```

<a id="sym-42969"></a>

## FRigUnit_PropagateTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PropagateTransform.h, строка 27 · prototype

```
FRigUnit_PropagateTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42970"></a>

## FRigUnit_PropagateTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_PropagateTransform.h, строка 55 · prototype

```
FRigUnit_PropagateTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42971"></a>

## FRigUnit_SendEvent::FRigUnit_SendEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SendEvent.h, строка 18 · function

```
FRigUnit_SendEvent::FRigUnit_SendEvent()
```

AST · строки 18–24

```
19 Инициализирует — : Event(ERigEvent::RequestAutoKey) , Item() , OffsetInSeconds(0.f) , bEnable(true) , bOnlyDuringInteraction(true)
24 Пустое тело функции.
```

<a id="sym-42972"></a>

## FRigUnit_SendEvent::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SendEvent.h, строка 26 · prototype

```
FRigUnit_SendEvent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42973"></a>

## FRigUnit_SetBoneInitialTransform::FRigUnit_SetBoneInitialTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneInitialTransform.h, строка 19 · function

```
FRigUnit_SetBoneInitialTransform::FRigUnit_SetBoneInitialTransform()
```

AST · строки 19–23

```
20 Инициализирует — : Space(ERigVMTransformSpace::GlobalSpace) , bPropagateToChildren(true) , CachedBone(FCachedRigElement())
23 Пустое тело функции.
```

<a id="sym-42974"></a>

## FRigUnit_SetBoneInitialTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneInitialTransform.h, строка 25 · prototype

```
FRigUnit_SetBoneInitialTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42975"></a>

## FRigUnit_SetBoneInitialTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneInitialTransform.h, строка 65 · prototype

```
FRigUnit_SetBoneInitialTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42976"></a>

## FRigUnit_SetBoneRotation::FRigUnit_SetBoneRotation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneRotation.h, строка 19 · function

```
FRigUnit_SetBoneRotation::FRigUnit_SetBoneRotation()
```

AST · строки 19–25

```
20 Инициализирует — : Rotation(FQuat::Identity) , Space(ERigVMTransformSpace::LocalSpace) , Weight(1.f) , bPropagateToChildren(true) , CachedBone(FCachedRigElement())
25 Пустое тело функции.
```

<a id="sym-42977"></a>

## FRigUnit_SetBoneRotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneRotation.h, строка 27 · prototype

```
FRigUnit_SetBoneRotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42978"></a>

## FRigUnit_SetBoneRotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneRotation.h, строка 67 · prototype

```
FRigUnit_SetBoneRotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42979"></a>

## FRigUnit_SetBoneTransform::FRigUnit_SetBoneTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneTransform.h, строка 19 · function

```
FRigUnit_SetBoneTransform::FRigUnit_SetBoneTransform()
```

AST · строки 19–24

```
20 Инициализирует — : Space(ERigVMTransformSpace::LocalSpace) , Weight(1.f) , bPropagateToChildren(true) , CachedBone(FCachedRigElement())
24 Пустое тело функции.
```

<a id="sym-42980"></a>

## FRigUnit_SetBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneTransform.h, строка 26 · prototype

```
FRigUnit_SetBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42981"></a>

## FRigUnit_SetBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneTransform.h, строка 72 · prototype

```
FRigUnit_SetBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42982"></a>

## FRigUnit_SetBoneTranslation::FRigUnit_SetBoneTranslation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneTranslation.h, строка 19 · function

```
FRigUnit_SetBoneTranslation::FRigUnit_SetBoneTranslation()
```

AST · строки 19–25

```
20 Инициализирует — : Translation(FVector::ZeroVector) , Space(ERigVMTransformSpace::LocalSpace) , Weight(1.f) , bPropagateToChildren(true) , CachedBone(FCachedRigElement())
25 Пустое тело функции.
```

<a id="sym-42983"></a>

## FRigUnit_SetBoneTranslation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneTranslation.h, строка 27 · prototype

```
FRigUnit_SetBoneTranslation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42984"></a>

## FRigUnit_SetBoneTranslation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetBoneTranslation.h, строка 67 · prototype

```
FRigUnit_SetBoneTranslation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42985"></a>

## FRigUnit_GetControlColor::FRigUnit_GetControlColor

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlColor.h, строка 18 · function

```
FRigUnit_GetControlColor::FRigUnit_GetControlColor()
```

AST · строки 18–22

```
19 Инициализирует — : Control(NAME_None) , Color(FLinearColor::Black) , CachedControlIndex(FCachedRigElement())
22 Пустое тело функции.
```

<a id="sym-42986"></a>

## FRigUnit_GetControlColor::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlColor.h, строка 24 · prototype

```
FRigUnit_GetControlColor::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42987"></a>

## FRigUnit_SetControlColor::FRigUnit_SetControlColor

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlColor.h, строка 52 · function

```
FRigUnit_SetControlColor::FRigUnit_SetControlColor()
```

AST · строки 52–56

```
53 Инициализирует — : Control(NAME_None) , Color(FLinearColor::Black) , CachedControlIndex(FCachedRigElement())
56 Пустое тело функции.
```

<a id="sym-42988"></a>

## FRigUnit_SetControlColor::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlColor.h, строка 58 · prototype

```
FRigUnit_SetControlColor::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42989"></a>

## FRigUnit_GetControlDrivenList::FRigUnit_GetControlDrivenList

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlDrivenList.h, строка 18 · function

```
FRigUnit_GetControlDrivenList::FRigUnit_GetControlDrivenList()
```

AST · строки 18–22

```
19 Инициализирует — : Control(NAME_None) , Driven() , CachedControlIndex(FCachedRigElement())
22 Пустое тело функции.
```

<a id="sym-42990"></a>

## FRigUnit_GetControlDrivenList::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlDrivenList.h, строка 24 · prototype

```
FRigUnit_GetControlDrivenList::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42991"></a>

## FRigUnit_SetControlDrivenList::FRigUnit_SetControlDrivenList

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlDrivenList.h, строка 52 · function

```
FRigUnit_SetControlDrivenList::FRigUnit_SetControlDrivenList()
```

AST · строки 52–56

```
53 Инициализирует — : Control(NAME_None) , Driven() , CachedControlIndex(FCachedRigElement())
56 Пустое тело функции.
```

<a id="sym-42992"></a>

## FRigUnit_SetControlDrivenList::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlDrivenList.h, строка 58 · prototype

```
FRigUnit_SetControlDrivenList::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42993"></a>

## FRigUnit_SetControlOffset::FRigUnit_SetControlOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 19 · function

```
FRigUnit_SetControlOffset::FRigUnit_SetControlOffset()
```

AST · строки 19–24

```
20 Инициализирует — : Control(NAME_None) , Offset(FTransform::Identity) , Space(ERigVMTransformSpace::GlobalSpace)
23 Пустое тело функции.
```

<a id="sym-42994"></a>

## FRigUnit_SetControlOffset::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 26 · prototype

```
UE_API FString FRigUnit_SetControlOffset::GetUnitLabel() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37957)

<a id="sym-42995"></a>

## FRigUnit_SetControlOffset::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 28 · prototype

```
FRigUnit_SetControlOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42996"></a>

## FRigUnit_SetControlTranslationOffset::FRigUnit_SetControlTranslationOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 64 · function

```
FRigUnit_SetControlTranslationOffset::FRigUnit_SetControlTranslationOffset()
```

AST · строки 64–69

```
65 Инициализирует — : Control(NAME_None) , Offset(FVector::ZeroVector) , Space(ERigVMTransformSpace::GlobalSpace)
68 Пустое тело функции.
```

<a id="sym-42997"></a>

## FRigUnit_SetControlTranslationOffset::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 71 · prototype

```
UE_API FString FRigUnit_SetControlTranslationOffset::GetUnitLabel() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37959)

<a id="sym-42998"></a>

## FRigUnit_SetControlTranslationOffset::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 73 · prototype

```
FRigUnit_SetControlTranslationOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-42999"></a>

## FRigUnit_SetControlRotationOffset::FRigUnit_SetControlRotationOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 110 · function

```
FRigUnit_SetControlRotationOffset::FRigUnit_SetControlRotationOffset()
```

AST · строки 110–115

```
111 Инициализирует — : Control(NAME_None) , Offset(FQuat::Identity) , Space(ERigVMTransformSpace::GlobalSpace)
114 Пустое тело функции.
```

<a id="sym-43000"></a>

## FRigUnit_SetControlRotationOffset::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 117 · prototype

```
UE_API FString FRigUnit_SetControlRotationOffset::GetUnitLabel() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37961)


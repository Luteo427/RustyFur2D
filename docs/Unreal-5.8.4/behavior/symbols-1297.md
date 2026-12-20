# Записи 1296001–1297000

[По модулям](README.md) · [Предыдущий том](symbols-1296.md) · [Следующий том](symbols-1298.md)

<a id="sym-1296001"></a>

## UNetDriver::CleanupStaleDormantReplicators

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2537 · prototype

```
void UNetDriver::CleanupStaleDormantReplicators()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340285)

Комментарий исходника

```
Periodically look for invalid dormant replicators tied to destroyed objects.
```

<a id="sym-1296002"></a>

## SerializeOptionalValue

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 28 · function

```
bool SerializeOptionalValue(const bool bIsSaving,FArchive & Ar,ValueType & Value,const ValueType & DefaultValue)
```

AST · строки 28–44

```
30 Объявляет — bool bNotDefault = (bIsSaving && (Value != DefaultValue));
31 Вызывает Ar.SerializeBits(&bNotDefault, 1)
32 Если (bNotDefault)
35   Операция — Ar << Value
37 Иначе
37   Если (!bIsSaving)
40     Записывает в Value значение DefaultValue
43 Возвращает bNotDefault
```

<a id="sym-1296003"></a>

## NetSerializeOptionalValue

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 52 · function

```
bool NetSerializeOptionalValue(const bool bIsSaving,FArchive & Ar,ValueType & Value,const ValueType & DefaultValue,class UPackageMap * PackageMap)
```

AST · строки 52–69

```
54 Объявляет — bool bNotDefault = (bIsSaving && (Value != DefaultValue));
55 Вызывает Ar.SerializeBits(&bNotDefault, 1)
56 Если (bNotDefault)
59   Объявляет — bool bLocalSuccess = true;
60   Вызывает Value.NetSerialize(Ar, PackageMap, bLocalSuccess)
62 Иначе
62   Если (!bIsSaving)
65     Записывает в Value значение DefaultValue
68 Возвращает bNotDefault
```

<a id="sym-1296004"></a>

## UE::Net::Private::LegacyReadPackedVector

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 179 · function

```
bool UE::Net::Private::LegacyReadPackedVector(FVector3f & Value,FArchive & Ar)
```

AST · строки 179–203

```
181 Объявляет — uint32 Bits = 0;
184 Вызывает Ar.SerializeInt( Bits, MaxBitsPerComponent )
186 Объявляет — int32 Bias = 1<<(Bits+1);
187 Объявляет — uint32 Max = 1<<(Bits+2);
188 Объявляет — uint32 DX = 0;
189 Объявляет — uint32 DY = 0;
190 Объявляет — uint32 DZ = 0;
192 Вызывает Ar.SerializeInt( DX, Max )
193 Вызывает Ar.SerializeInt( DY, Max )
194 Вызывает Ar.SerializeInt( DZ, Max )
196 Объявляет — float fact = (float)ScaleFactor;
198 Записывает в Value.X значение (float)(static_cast<int32>(DX)-Bias) / fact
199 Записывает в Value.Y значение (float)(static_cast<int32>(DY)-Bias) / fact
200 Записывает в Value.Z значение (float)(static_cast<int32>(DZ)-Bias) / fact
202 Возвращает true
```

<a id="sym-1296005"></a>

## WritePackedVector

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 208 · function

```
bool WritePackedVector(FVector3f Value,FArchive & Ar)
```

Возвращает результат UE::Net::WriteQuantizedVector с аргументами ScaleFactor, Value, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает UE::Net::WriteQuantizedVector(ScaleFactor, Value, Ar)
```

<a id="sym-1296006"></a>

## WritePackedVector

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 214 · function

```
bool WritePackedVector(FVector3d Vector,FArchive & Ar)
```

Возвращает результат UE::Net::WriteQuantizedVector с аргументами ScaleFactor, Vector, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает UE::Net::WriteQuantizedVector(ScaleFactor, Vector, Ar)
```

<a id="sym-1296007"></a>

## ReadPackedVector

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 220 · function

```
bool ReadPackedVector(FVector3f & Value,FArchive & Ar)
```

AST · строки 220–230

```
222 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::PackedVectorLWCSupport && Ar.EngineNetVer() != FEngineNetworkCustomVersion::Ver21AndViewPitchOnly_DONOTUSE)
224   Возвращает UE::Net::ReadQuantizedVector(ScaleFactor, Value, Ar)
226 Иначе
228   Возвращает UE::Net::Private::LegacyReadPackedVector<ScaleFactor, MaxBitsPerComponent>(Value, Ar)
```

<a id="sym-1296008"></a>

## ReadPackedVector

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 233 · function

```
bool ReadPackedVector(FVector3d & Value,FArchive & Ar)
```

AST · строки 233–246

```
235 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::PackedVectorLWCSupport && Ar.EngineNetVer() != FEngineNetworkCustomVersion::Ver21AndViewPitchOnly_DONOTUSE)
237   Возвращает UE::Net::ReadQuantizedVector(ScaleFactor, Value, Ar)
239 Иначе
241   Объявляет — FVector3f AsFloat;
242   Объявляет — const bool bRet = UE::Net::Private::LegacyReadPackedVector<ScaleFactor, MaxBitsPerComponent>(AsFloat, Ar);
243   Записывает в Value значение FVector3d(AsFloat)
244   Возвращает bRet
```

<a id="sym-1296009"></a>

## SerializePackedVector

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 249 · function

```
bool SerializePackedVector(FVector3f & Value,FArchive & Ar)
```

AST · строки 249–262

```
251 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
253 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::PackedVectorLWCSupport && Ar.EngineNetVer() != FEngineNetworkCustomVersion::Ver21AndViewPitchOnly_DONOTUSE)
255   Возвращает UE::Net::SerializeQuantizedVector<ScaleFactor>(Value, Ar)
257 Иначе
259   Вызывает check(Ar.IsLoading())
260   Возвращает UE::Net::Private::LegacyReadPackedVector<ScaleFactor, MaxBitsPerComponent>(Value, Ar)
```

<a id="sym-1296010"></a>

## SerializePackedVector

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 265 · function

```
bool SerializePackedVector(FVector3d & Value,FArchive & Ar)
```

AST · строки 265–281

```
267 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
269 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::PackedVectorLWCSupport && Ar.EngineNetVer() != FEngineNetworkCustomVersion::Ver21AndViewPitchOnly_DONOTUSE)
271   Возвращает UE::Net::SerializeQuantizedVector<ScaleFactor>(Value, Ar)
273 Иначе
275   Вызывает check(Ar.IsLoading())
276   Объявляет — FVector3f AsFloat(Value);
277   Объявляет — const bool bRet = UE::Net::Private::LegacyReadPackedVector<ScaleFactor, MaxBitsPerComponent>(AsFloat, Ar);
278   Записывает в Value значение FVector3d(AsFloat)
279   Возвращает bRet
```

<a id="sym-1296011"></a>

## WriteFixedCompressedFloat

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 296 · function

```
bool WriteFixedCompressedFloat(const T Value,FArchive & Ar)
```

AST · строки 296–326

```
298 Операция — using Details = TFixedCompressedFloatDetails<MaxValue, NumBits>;
300 Объявляет — bool clamp = false;
301 Объявляет — int64 ScaledValue;
302 Если ( MaxValue > Details::MaxBitValue )
305   Объявляет — const T Scale = T(Details::MaxBitValue)/MaxValue;
306   Записывает в ScaledValue значение FMath::TruncToInt(Scale * Value)
308 Иначе
311   Объявляет — constexpr int32 Scale = Details::MaxBitValue / MaxValue;
312   Записывает в ScaledValue значение FMath::RoundToInt( Scale * Value )
315 Объявляет — uint32 Delta = static_cast<uint32>(ScaledValue + Details::Bias);
317 Если (Delta > Details::MaxDelta)
319   Записывает в clamp значение true
320   Записывает в Delta значение static_cast<int32>(Delta) > 0 ? Details::MaxDelta : 0
323 Вызывает Ar.SerializeInt( Delta, Details::SerIntMax )
325 Возвращает !clamp
```

<a id="sym-1296012"></a>

## ReadFixedCompressedFloat

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 329 · function

```
bool ReadFixedCompressedFloat(T & Value,FArchive & Ar)
```

AST · строки 329–352

```
331 Операция — using Details = TFixedCompressedFloatDetails<MaxValue, NumBits>;
333 Объявляет — uint32 Delta;
334 Вызывает Ar.SerializeInt(Delta, Details::SerIntMax)
335 Объявляет — T UnscaledValue = static_cast<T>( static_cast<int32>(Delta) - Details::Bias );
337 Если (MaxValue > Details::MaxBitValue)
340   Объявляет — constexpr T InvScale = MaxValue / (T)Details::MaxBitValue;
341   Записывает в Value значение UnscaledValue * InvScale
343 Иначе
345   Объявляет — constexpr int32 Scale = Details::MaxBitValue / MaxValue;
346   Объявляет — constexpr T InvScale = T(1) / (T)Scale;
348   Записывает в Value значение UnscaledValue * InvScale
351 Возвращает true
```

<a id="sym-1296013"></a>

## SerializeFixedVector

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 360 · function

```
bool SerializeFixedVector(FVector3f & Vector,FArchive & Ar)
```

AST · строки 360–375

```
362 Если (Ar.IsSaving())
364   Объявляет — bool success = true;
365   Обновляет success операцией &= с WriteFixedCompressedFloat<MaxValue, NumBits>(Vector.X, Ar)
366   Обновляет success операцией &= с WriteFixedCompressedFloat<MaxValue, NumBits>(Vector.Y, Ar)
367   Обновляет success операцией &= с WriteFixedCompressedFloat<MaxValue, NumBits>(Vector.Z, Ar)
368   Возвращает success
371 Вызывает ReadFixedCompressedFloat<MaxValue, NumBits>(Vector.X, Ar)
372 Вызывает ReadFixedCompressedFloat<MaxValue, NumBits>(Vector.Y, Ar)
373 Вызывает ReadFixedCompressedFloat<MaxValue, NumBits>(Vector.Z, Ar)
374 Возвращает true
```

<a id="sym-1296014"></a>

## SerializeFixedVector

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 378 · function

```
bool SerializeFixedVector(FVector3d & Vector,FArchive & Ar)
```

AST · строки 378–395

```
380 Если (Ar.IsSaving())
382   Объявляет — bool success = true;
383   Обновляет success операцией &= с WriteFixedCompressedFloat<MaxValue, NumBits>(Vector.X, Ar)
384   Обновляет success операцией &= с WriteFixedCompressedFloat<MaxValue, NumBits>(Vector.Y, Ar)
385   Обновляет success операцией &= с WriteFixedCompressedFloat<MaxValue, NumBits>(Vector.Z, Ar)
386   Возвращает success
388 Иначе
390   Вызывает ReadFixedCompressedFloat<MaxValue, NumBits>(Vector.X, Ar)
391   Вызывает ReadFixedCompressedFloat<MaxValue, NumBits>(Vector.Y, Ar)
392   Вызывает ReadFixedCompressedFloat<MaxValue, NumBits>(Vector.Z, Ar)
393   Возвращает true
```

<a id="sym-1296015"></a>

## FVector_NetQuantize::FVector_NetQuantize

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 413 · prototype

```
GENERATED_USTRUCT_BODY () FVector_NetQuantize::FVector_NetQuantize()
```

Явное объявление · строки 413–413

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296016"></a>

## FVector_NetQuantize::FVector_NetQuantize

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 415 · function

```
FVector_NetQuantize::FVector_NetQuantize(EForceInit E)
```

AST · строки 415–417

```
416 Инициализирует — : FVector(E)
417 Пустое тело функции.
```

<a id="sym-1296017"></a>

## FVector_NetQuantize::FVector_NetQuantize

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 419 · function

```
FVector_NetQuantize::FVector_NetQuantize(double InX,double InY,double InZ)
```

AST · строки 419–421

```
420 Инициализирует — : FVector(InX, InY, InZ)
421 Пустое тело функции.
```

<a id="sym-1296018"></a>

## FVector_NetQuantize::FVector_NetQuantize

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 423 · function

```
FVector_NetQuantize::FVector_NetQuantize(const FVector & InVec)
```

AST · строки 423–426

```
425 Вызывает FVector::operator=(InVec)
```

<a id="sym-1296019"></a>

## FVector_NetQuantize::NetSerialize

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 428 · function

```
bool FVector_NetQuantize::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 428–432

```
430 Записывает в bOutSuccess значение SerializePackedVector<1, 20>(*this, Ar)
431 Возвращает true
```

<a id="sym-1296020"></a>

## FVector_NetQuantize10::FVector_NetQuantize10

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 458 · prototype

```
GENERATED_USTRUCT_BODY () FVector_NetQuantize10::FVector_NetQuantize10()
```

Явное объявление · строки 458–458

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296021"></a>

## FVector_NetQuantize10::FVector_NetQuantize10

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 460 · function

```
FVector_NetQuantize10::FVector_NetQuantize10(EForceInit E)
```

AST · строки 460–462

```
461 Инициализирует — : FVector(E)
462 Пустое тело функции.
```

<a id="sym-1296022"></a>

## FVector_NetQuantize10::FVector_NetQuantize10

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 464 · function

```
FVector_NetQuantize10::FVector_NetQuantize10(double InX,double InY,double InZ)
```

AST · строки 464–466

```
465 Инициализирует — : FVector(InX, InY, InZ)
466 Пустое тело функции.
```

<a id="sym-1296023"></a>

## FVector_NetQuantize10::FVector_NetQuantize10

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 468 · function

```
FVector_NetQuantize10::FVector_NetQuantize10(const FVector & InVec)
```

AST · строки 468–471

```
470 Вызывает FVector::operator=(InVec)
```

<a id="sym-1296024"></a>

## FVector_NetQuantize10::NetSerialize

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 473 · function

```
bool FVector_NetQuantize10::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 473–477

```
475 Записывает в bOutSuccess значение SerializePackedVector<10, 24>(*this, Ar)
476 Возвращает true
```

<a id="sym-1296025"></a>

## FVector_NetQuantize100::FVector_NetQuantize100

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 503 · prototype

```
GENERATED_USTRUCT_BODY () FVector_NetQuantize100::FVector_NetQuantize100()
```

Явное объявление · строки 503–503

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296026"></a>

## FVector_NetQuantize100::FVector_NetQuantize100

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 505 · function

```
FVector_NetQuantize100::FVector_NetQuantize100(EForceInit E)
```

AST · строки 505–507

```
506 Инициализирует — : FVector(E)
507 Пустое тело функции.
```

<a id="sym-1296027"></a>

## FVector_NetQuantize100::FVector_NetQuantize100

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 509 · function

```
FVector_NetQuantize100::FVector_NetQuantize100(double InX,double InY,double InZ)
```

AST · строки 509–511

```
510 Инициализирует — : FVector(InX, InY, InZ)
511 Пустое тело функции.
```

<a id="sym-1296028"></a>

## FVector_NetQuantize100::FVector_NetQuantize100

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 513 · function

```
FVector_NetQuantize100::FVector_NetQuantize100(const FVector3f & InVec)
```

AST · строки 513–513

```
513 Инициализирует — : FVector(InVec)
513 Пустое тело функции.
```

<a id="sym-1296029"></a>

## FVector_NetQuantize100::FVector_NetQuantize100

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 514 · function

```
FVector_NetQuantize100::FVector_NetQuantize100(const FVector3d & InVec)
```

AST · строки 514–514

```
514 Инициализирует — : FVector(InVec)
514 Пустое тело функции.
```

<a id="sym-1296030"></a>

## FVector_NetQuantize100::NetSerialize

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 516 · function

```
bool FVector_NetQuantize100::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 516–520

```
518 Записывает в bOutSuccess значение SerializePackedVector<100, 30>(*this, Ar)
519 Возвращает true
```

<a id="sym-1296031"></a>

## FVector_NetQuantizeNormal::FVector_NetQuantizeNormal

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 544 · prototype

```
GENERATED_USTRUCT_BODY () FVector_NetQuantizeNormal::FVector_NetQuantizeNormal()
```

Явное объявление · строки 544–544

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296032"></a>

## FVector_NetQuantizeNormal::FVector_NetQuantizeNormal

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 546 · function

```
FVector_NetQuantizeNormal::FVector_NetQuantizeNormal(EForceInit E)
```

AST · строки 546–548

```
547 Инициализирует — : FVector(E)
548 Пустое тело функции.
```

<a id="sym-1296033"></a>

## FVector_NetQuantizeNormal::FVector_NetQuantizeNormal

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 550 · function

```
FVector_NetQuantizeNormal::FVector_NetQuantizeNormal(double InX,double InY,double InZ)
```

AST · строки 550–552

```
551 Инициализирует — : FVector(InX, InY, InZ)
552 Пустое тело функции.
```

<a id="sym-1296034"></a>

## FVector_NetQuantizeNormal::FVector_NetQuantizeNormal

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 554 · function

```
FVector_NetQuantizeNormal::FVector_NetQuantizeNormal(const FVector & InVec)
```

AST · строки 554–557

```
556 Вызывает FVector::operator=(InVec)
```

<a id="sym-1296035"></a>

## FVector_NetQuantizeNormal::NetSerialize

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 559 · function

```
bool FVector_NetQuantizeNormal::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 559–563

```
561 Записывает в bOutSuccess значение SerializeFixedVector<1, 16>(*this, Ar)
562 Возвращает true
```

<a id="sym-1296036"></a>

## SafeNetSerializeTArray_HeaderOnly

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 618 · function

```
int32 SafeNetSerializeTArray_HeaderOnly(FArchive & Ar,TArray<T,A> & Array,bool & bOutSuccess)
```

AST · строки 618–653

```
620 Объявляет — const uint32 NumBits = FMath::CeilLogTwo(MaxNum)+1;
622 Объявляет — int32 ArrayNum = 0;
625 Если (Ar.IsSaving())
627   Записывает в ArrayNum значение Array.Num()
628   Если (ArrayNum > MaxNum)
631     Записывает в bOutSuccess значение false
632     Записывает в ArrayNum значение MaxNum
637 Вызывает Ar.SerializeBits(&ArrayNum, NumBits)
640 Если (Ar.IsLoading())
642   Если (ArrayNum > MaxNum)
645     Записывает в bOutSuccess значение false
646     Записывает в ArrayNum значение MaxNum
648   Вызывает Array.Reset()
649   Вызывает Array.AddDefaulted(ArrayNum)
652 Возвращает ArrayNum
```

<a id="sym-1296037"></a>

## SafeNetSerializeTArray_Default

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 656 · function

```
bool SafeNetSerializeTArray_Default(FArchive & Ar,TArray<T,A> & Array)
```

AST · строки 656–670

```
658 Объявляет — bool bOutSuccess = true;
659 Объявляет — int32 ArrayNum = SafeNetSerializeTArray_HeaderOnly<MaxNum, T, A>(Ar, Array, bOutSuccess);
662 Цикл — for (int32 idx=0; idx < ArrayNum && Ar.IsError() == false; ++idx)
664   Операция — Ar << Array[idx]
668 Обновляет bOutSuccess операцией &= с !Ar.IsError()
669 Возвращает bOutSuccess
```

<a id="sym-1296038"></a>

## SafeNetSerializeTArray_WithNetSerialize

Source/Runtime/Engine/Classes/Engine/NetSerialization.h, строка 673 · function

```
bool SafeNetSerializeTArray_WithNetSerialize(FArchive & Ar,TArray<T,A> & Array,class UPackageMap * PackageMap)
```

AST · строки 673–687

```
675 Объявляет — bool bOutSuccess = true;
676 Объявляет — int32 ArrayNum = SafeNetSerializeTArray_HeaderOnly<MaxNum, T, A>(Ar, Array, bOutSuccess);
679 Цикл — for (int32 idx=0; idx < ArrayNum && Ar.IsError() == false; ++idx)
681   Вызывает Array[idx].NetSerialize(Ar, PackageMap, bOutSuccess)
685 Обновляет bOutSuccess операцией &= с !Ar.IsError()
686 Возвращает bOutSuccess
```

<a id="sym-1296039"></a>

## EAcceptConnection::ToString

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 31 · function

```
const TCHAR * EAcceptConnection::ToString(EAcceptConnection::Type EnumVal)
```

AST · строки 31–49

```
33 Выбор ветви — switch (EnumVal)
35   Ветка Reject
37     Возвращает TEXT("Reject")
39   Ветка Accept
41     Возвращает TEXT("Accept")
43   Ветка Ignore
45     Возвращает TEXT("Ignore")
48 Возвращает TEXT("")
```

<a id="sym-1296040"></a>

## FNetworkNotify::NotifyAcceptingConnection

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 63 · prototype

```
EAcceptConnection::Type FNetworkNotify::NotifyAcceptingConnection()
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296041"></a>

## FNetworkNotify::NotifyAcceptedConnection

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 70 · prototype

```
void FNetworkNotify::NotifyAcceptedConnection(class UNetConnection * Connection)
```

Явное объявление · строки 70–70

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296042"></a>

## FNetworkNotify::NotifyAcceptingChannel

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 79 · prototype

```
bool FNetworkNotify::NotifyAcceptingChannel(class UChannel * Channel)
```

Явное объявление · строки 79–79

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296043"></a>

## FNetworkNotify::NotifyControlMessage

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 85 · prototype

```
void FNetworkNotify::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,class FInBunch & Bunch)
```

Явное объявление · строки 85–85

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296044"></a>

## LexToString

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 105 · function

```
const TCHAR * const LexToString(const EEncryptionResponse Response)
```

AST · строки 105–127

```
107 Выбор ветви — switch (Response)
109   Ветка EEncryptionResponse::Failure
110     Возвращает TEXT("Failure")
111   Ветка EEncryptionResponse::Success
112     Возвращает TEXT("Success")
113   Ветка EEncryptionResponse::InvalidToken
114     Возвращает TEXT("InvalidToken")
115   Ветка EEncryptionResponse::NoKey
116     Возвращает TEXT("NoKey")
117   Ветка EEncryptionResponse::SessionIdMismatch
118     Возвращает TEXT("SessionIdMismatch")
119   Ветка EEncryptionResponse::InvalidParams
120     Возвращает TEXT("InvalidParams")
121   Ветка default
122     Выходит из ближайшего цикла или switch — break;
125 Вызывает checkf(false, TEXT("Missing EncryptionResponse Type: %d"), static_cast<const int32>(Response))
126 Возвращает TEXT("")
```

<a id="sym-1296045"></a>

## FEncryptionKeyResponse::FEncryptionKeyResponse

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 138 · function

```
FEncryptionKeyResponse::FEncryptionKeyResponse()
```

AST · строки 138–141

```
139 Инициализирует — : Response(EEncryptionResponse::Failure)
140 Пустое тело функции.
```

<a id="sym-1296046"></a>

## FEncryptionKeyResponse::FEncryptionKeyResponse

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 143 · function

```
FEncryptionKeyResponse::FEncryptionKeyResponse(EEncryptionResponse InResponse,const FString & InErrorMsg)
```

AST · строки 143–147

```
144 Инициализирует — : Response(InResponse) , ErrorMsg(InErrorMsg)
146 Пустое тело функции.
```

<a id="sym-1296047"></a>

## LexToString

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 174 · function

```
const TCHAR * const LexToString(const ECheatPunishType Response)
```

AST · строки 174–192

```
176 Выбор ветви — switch (Response)
178   Ветка ECheatPunishType::Unknown
179     Возвращает TEXT("Unknown")
180   Ветка ECheatPunishType::KickClient
181     Возвращает TEXT("KickClient")
182   Ветка ECheatPunishType::KickMatch
183     Возвращает TEXT("KickMatch")
184   Ветка ECheatPunishType::PunishInfo
185     Возвращает TEXT("PunishInfo")
186   Ветка default
187     Выходит из ближайшего цикла или switch — break;
190 Вызывает checkf(false, TEXT("Missing ECheatPunishType Type: %d"), static_cast<const int32>(Response))
191 Возвращает TEXT("")
```

<a id="sym-1296048"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 200 · prototype

```
DECLARE_DELEGATE_OneParam(FOnEncryptionKeyResponse,const FEncryptionKeyResponse &)
```

Явное объявление · строки 200–200

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEncryptionKeyResponse,const FEncryptionKeyResponse &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1296049"></a>

## FNetSyncLoadReport::FNetSyncLoadReport

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 215 · function

```
FNetSyncLoadReport::FNetSyncLoadReport()
```

AST · строки 215–220

```
216 Инициализирует — : Type(ENetSyncLoadType::Unknown) , NetDriver(nullptr) , OwningObject(nullptr) , Property(nullptr) , LoadedObject(nullptr)
220 Пустое тело функции.
```

<a id="sym-1296050"></a>

## FNetDelegates::DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 251 · prototype

```
FNetDelegates::DECLARE_DELEGATE_TwoParams(FReceivedNetworkEncryptionToken,const FString &,const FOnEncryptionKeyResponse &)
```

Явное объявление · строки 251–251

```
Объявляет одноадресный делегат. Аргументы объявления — (FReceivedNetworkEncryptionToken,const FString &,const FOnEncryptionKeyResponse &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1296051"></a>

## FNetDelegates::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 261 · prototype

```
FNetDelegates::DECLARE_DELEGATE_OneParam(FReceivedNetworkEncryptionAck,const FOnEncryptionKeyResponse &)
```

Явное объявление · строки 261–261

```
Объявляет одноадресный делегат. Аргументы объявления — (FReceivedNetworkEncryptionAck,const FOnEncryptionKeyResponse &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1296052"></a>

## FNetDelegates::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 273 · prototype

```
FNetDelegates::DECLARE_DELEGATE_RetVal_OneParam(EEncryptionFailureAction,FReceivedNetworkEncryptionFailure,UNetConnection *)
```

Явное объявление · строки 273–273

```
Объявляет одноадресный делегат. Аргументы объявления — (EEncryptionFailureAction,FReceivedNetworkEncryptionFailure,UNetConnection *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1296053"></a>

## FNetDelegates::DECLARE_DELEGATE_FourParams

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 285 · prototype

```
FNetDelegates::DECLARE_DELEGATE_FourParams(FNetworkCheatDetected,const class FUniqueNetId &,ECheatPunishType,const FString &,const FString &)
```

Явное объявление · строки 285–285

```
Объявляет одноадресный делегат. Аргументы объявления — (FNetworkCheatDetected,const class FUniqueNetId &,ECheatPunishType,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1296054"></a>

## FNetDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 293 · prototype

```
FNetDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPendingNetGameConnectionCreated,UPendingNetGame *)
```

Явное объявление · строки 293–293

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPendingNetGameConnectionCreated,UPendingNetGame *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1296055"></a>

## FNetDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/NetworkDelegates.h, строка 303 · prototype

```
FNetDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSyncLoadDetected,const FNetSyncLoadReport &)
```

Явное объявление · строки 303–303

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSyncLoadDetected,const FNetSyncLoadReport &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1296056"></a>

## FNetworkObjectInfo::FNetConnectionKeyFuncs::GetSetKey

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 61 · function

```
KeyInitType FNetworkObjectInfo::FNetConnectionKeyFuncs::GetSetKey(ElementInitType & Element)
```

AST · строки 61–61

```
61 Возвращает Element
```

<a id="sym-1296057"></a>

## FNetworkObjectInfo::FNetConnectionKeyFuncs::Matches

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 62 · function

```
bool FNetworkObjectInfo::FNetConnectionKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Возвращает результат A.HasSameIndexAndSerialNumber с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает A.HasSameIndexAndSerialNumber(B)
```

<a id="sym-1296058"></a>

## FNetworkObjectInfo::FNetConnectionKeyFuncs::GetKeyHash

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 63 · function

```
uint32 FNetworkObjectInfo::FNetConnectionKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает GetTypeHash(Key)
```

<a id="sym-1296059"></a>

## FNetworkObjectInfo::FNetworkObjectInfo

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 87 · function

```
FNetworkObjectInfo::FNetworkObjectInfo()
```

AST · строки 87–95

```
88 Инициализирует — : Actor(nullptr) , NextUpdateTime(0.0) , LastNetReplicateTime(0.0) , OptimalNetUpdateDelta(0.0f) , LastNetUpdateTimestamp(0.0) , bPendingNetUpdate(false) , bDirtyForReplay(false) , bSwapRolesOnReplicate(false)
95 Пустое тело функции.
```

<a id="sym-1296060"></a>

## FNetworkObjectInfo::FNetworkObjectInfo

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 97 · function

```
FNetworkObjectInfo::FNetworkObjectInfo(AActor * InActor)
```

AST · строки 97–106

```
98 Инициализирует — : Actor(InActor) , WeakActor(InActor) , NextUpdateTime(0.0) , LastNetReplicateTime(0.0) , OptimalNetUpdateDelta(0.0f) , LastNetUpdateTimestamp(0.0) , bPendingNetUpdate(false) , bDirtyForReplay(false) , bSwapRolesOnReplicate(false)
106 Пустое тело функции.
```

<a id="sym-1296061"></a>

## FNetworkObjectInfo::CountBytes

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 108 · prototype

```
void FNetworkObjectInfo::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340539)

<a id="sym-1296062"></a>

## FNetworkObjectKeyFuncs::GetSetKey

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 119 · function

```
KeyInitType FNetworkObjectKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 119–122

```
121 Возвращает Element.Get()->Actor
```

<a id="sym-1296063"></a>

## FNetworkObjectKeyFuncs::Matches

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 127 · function

```
bool FNetworkObjectKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 127–130

```
129 Возвращает A == B
```

<a id="sym-1296064"></a>

## FNetworkObjectKeyFuncs::GetKeyHash

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 133 · function

```
uint32 FNetworkObjectKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает GetTypeHash(Key)
```

<a id="sym-1296065"></a>

## FNetworkObjectList::AddInitialObjects

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 155 · prototype

```
void FNetworkObjectList::AddInitialObjects(UWorld * const World,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340521)

Комментарий исходника

```
Adds replicated actors in World to the internal set of replicated actors.
Used when a net driver is initialized after some actors may have already
been added to the world.

@param World The world from which actors are added.
@param NetDriver The net driver to which this object list belongs.
```

<a id="sym-1296066"></a>

## FNetworkObjectList::FindOrAdd

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 166 · prototype

```
TSharedPtr<FNetworkObjectInfo> * FNetworkObjectList::FindOrAdd(AActor * const Actor,UNetDriver * NetDriver,bool * OutWasAdded=nullptr)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340523)

Комментарий исходника

```
Attempts to find the Actor's FNetworkObjectInfo.
If no info is found, then the Actor will be added to the list, and will assumed to be active.

If the Actor is dormant when this is called, it is the responsibility of the caller to call
MarkDormant immediately.

If info cannot be found or created, nullptr will be returned.
```

<a id="sym-1296067"></a>

## FNetworkObjectList::Find

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 173 · prototype

```
TSharedPtr<FNetworkObjectInfo> FNetworkObjectList::Find(AActor * const Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340522)

Комментарий исходника

```
Attempts to find the Actor's FNetworkObjectInfo.

If info is not found (or the Actor is in an invalid state) an invalid TSharedPtr is returned.
```

<a id="sym-1296068"></a>

## FNetworkObjectList::Find

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 174 · function

```
const TSharedPtr<FNetworkObjectInfo> FNetworkObjectList::Find(const AActor * const Actor) const
```

AST · строки 174–177

```
176 Возвращает const_cast<FNetworkObjectList*>(this)->Find(const_cast<AActor* const>(Actor))
```

<a id="sym-1296069"></a>

## FNetworkObjectList::Remove

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 180 · prototype

```
void FNetworkObjectList::Remove(const AActor * Actor)
```

Комментарий исходника

```
Removes actor from the internal list, and any cleanup that is necessary (i.e. resetting dormancy state)
```

<a id="sym-1296070"></a>

## FNetworkObjectList::RemoveInvalid

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 183 · prototype

```
void FNetworkObjectList::RemoveInvalid(const AActor * BadActor)
```

Комментарий исходника

```
Removes an actor with inaccessible memory from the internal list, and any cleanup that is necessary (i.e. resetting dormancy state)
```

<a id="sym-1296071"></a>

## FNetworkObjectList::MarkDormant

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 186 · prototype

```
void FNetworkObjectList::MarkDormant(AActor * const Actor,UNetConnection * const Connection,const int32 NumConnections,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340526)

Комментарий исходника

```
Marks this object as dormant for the passed in connection
```

<a id="sym-1296072"></a>

## FNetworkObjectList::MarkActive

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 189 · prototype

```
bool FNetworkObjectList::MarkActive(AActor * const Actor,UNetConnection * const Connection,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340528)

Комментарий исходника

```
Marks this object as active for the passed in connection
```

<a id="sym-1296073"></a>

## FNetworkObjectList::MarkDirtyForReplay

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 192 · prototype

```
void FNetworkObjectList::MarkDirtyForReplay(AActor * const Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340529)

Комментарий исходника

```
Marks this object dirty for replays using delta checkpoints
```

<a id="sym-1296074"></a>

## FNetworkObjectList::ResetReplayDirtyTracking

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 194 · prototype

```
void FNetworkObjectList::ResetReplayDirtyTracking()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340530)

<a id="sym-1296075"></a>

## FNetworkObjectList::ClearRecentlyDormantConnection

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 197 · prototype

```
void FNetworkObjectList::ClearRecentlyDormantConnection(AActor * const Actor,UNetConnection * const Connection,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340531)

Комментарий исходника

```
Removes the recently dormant status from the passed in connection
```

<a id="sym-1296076"></a>

## FNetworkObjectList::OnActorIsTraveling

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 200 · prototype

```
void FNetworkObjectList::OnActorIsTraveling(AActor * TravelingAtor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340532)

Комментарий исходника

```
Called when a replicated actor is about to be carried from one world to another
```

<a id="sym-1296077"></a>

## FNetworkObjectList::OnPostSeamlessTravel

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 203 · prototype

```
void FNetworkObjectList::OnPostSeamlessTravel()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340533)

Комментарий исходника

```
Called when seamless traveling is almost done just before we initialize the new world
```

<a id="sym-1296078"></a>

## FNetworkObjectList::HandleConnectionAdded

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 210 · prototype

```
void FNetworkObjectList::HandleConnectionAdded()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340534)

Комментарий исходника

```
Does the necessary house keeping when a new connection is added 
When a new connection is added, we must add all objects back to the active list so the new connection will process it
Once the objects is dormant on that connection, it will then be removed from the active list again
```

<a id="sym-1296079"></a>

## FNetworkObjectList::ResetDormancyState

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 213 · prototype

```
void FNetworkObjectList::ResetDormancyState()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340535)

Комментарий исходника

```
Clears all state related to dormancy
```

<a id="sym-1296080"></a>

## FNetworkObjectList::GetAllObjects

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 216 · function

```
const FNetworkObjectSet & FNetworkObjectList::GetAllObjects() const
```

Границы Ctags · строки 216–216

```
216 Возвращает AllNetworkObjects
```

<a id="sym-1296081"></a>

## FNetworkObjectList::GetActiveObjects

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 219 · function

```
const FNetworkObjectSet & FNetworkObjectList::GetActiveObjects() const
```

Границы Ctags · строки 219–219

```
219 Возвращает ActiveNetworkObjects
```

<a id="sym-1296082"></a>

## FNetworkObjectList::GetDormantObjectsOnAllConnections

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 222 · function

```
const FNetworkObjectSet & FNetworkObjectList::GetDormantObjectsOnAllConnections() const
```

Границы Ctags · строки 222–222

```
222 Возвращает ObjectsDormantOnAllConnections
```

<a id="sym-1296083"></a>

## FNetworkObjectList::GetNumDormantActorsForConnection

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 224 · prototype

```
int32 FNetworkObjectList::GetNumDormantActorsForConnection(UNetConnection * const Connection) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340536)

<a id="sym-1296084"></a>

## FNetworkObjectList::ForceActorRelevantNextUpdate

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 227 · prototype

```
void FNetworkObjectList::ForceActorRelevantNextUpdate(AActor * const Actor,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340537)

Комментарий исходника

```
Force this actor to be relevant for at least one update
```

<a id="sym-1296085"></a>

## FNetworkObjectList::Reset

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 229 · prototype

```
void FNetworkObjectList::Reset()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340538)

<a id="sym-1296086"></a>

## FNetworkObjectList::CountBytes

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 231 · prototype

```
void FNetworkObjectList::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340540)

<a id="sym-1296087"></a>

## FNetworkObjectList::FlushDormantActors

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 234 · prototype

```
void FNetworkObjectList::FlushDormantActors(UNetConnection * const Connection,const FName & PackageName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340541)

Комментарий исходника

```
Marks any actors in the given package/level active if they were fully dormant or dormant for the passed in connection
```

<a id="sym-1296088"></a>

## FNetworkObjectList::OnActorDestroyed

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 237 · prototype

```
void FNetworkObjectList::OnActorDestroyed(AActor * DestroyedActor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340542)

Комментарий исходника

```
Called when the netdriver gets notified that an actor is destroyed
```

<a id="sym-1296089"></a>

## FNetworkObjectList::SetSubObjectForDeletion

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 242 · prototype

```
void FNetworkObjectList::SetSubObjectForDeletion(AActor * Actor,UObject * SubObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340544)

Комментарий исходника

```
Set the subobject to be flagged for deletion
```

<a id="sym-1296090"></a>

## FNetworkObjectList::SetSubObjectForTearOff

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 245 · prototype

```
void FNetworkObjectList::SetSubObjectForTearOff(AActor * Actor,UObject * SubObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340545)

Комментарий исходника

```
Set the subobject to be flagged for tear off
```

<a id="sym-1296091"></a>

## FNetworkObjectList::AddSubObjectChannelReference

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 251 · prototype

```
void FNetworkObjectList::AddSubObjectChannelReference(AActor * OwnerActor,UObject * ReplicatedSubObject,UObject * ReferenceOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340547)

Комментарий исходника

```
Called when a channel starts replicating a subobject for the first time.
Used to keep track of the number of channels having an active reference to a specific subobject
```

<a id="sym-1296092"></a>

## FNetworkObjectList::RemoveSubObjectChannelReference

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 254 · prototype

```
void FNetworkObjectList::RemoveSubObjectChannelReference(AActor * OwnerActor,const TWeakObjectPtr<UObject> & ReplicatedSubObject,UObject * ReferenceOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340551)

Комментарий исходника

```
Called when a channel stops replicating a subobject.
```

<a id="sym-1296093"></a>

## FNetworkObjectList::RemoveMultipleSubObjectChannelReference

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 257 · prototype

```
void FNetworkObjectList::RemoveMultipleSubObjectChannelReference(FObjectKey OwnerActorKey,const TArrayView<TWeakObjectPtr<UObject>> & SubObjectsToRemove,UObject * ReferenceOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340548)

Комментарий исходника

```
Called when multiple subobjects need to remove their reference from either the active or inactive list
```

<a id="sym-1296094"></a>

## FNetworkObjectList::RemoveMultipleInvalidSubObjectChannelReference

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 260 · prototype

```
void FNetworkObjectList::RemoveMultipleInvalidSubObjectChannelReference(FObjectKey OwnerActorKey,const TArrayView<TWeakObjectPtr<UObject>> & SubObjectsToRemove,UObject * ReferenceOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340549)

Комментарий исходника

```
Called when multiple subobjects that were flagged torn off or delete have removed their channel reference
```

<a id="sym-1296095"></a>

## FNetworkObjectList::RemoveMultipleActiveSubObjectChannelReference

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 263 · prototype

```
void FNetworkObjectList::RemoveMultipleActiveSubObjectChannelReference(FObjectKey OwnerActorKey,const TArrayView<TWeakObjectPtr<UObject>> & SubObjectsToRemove,UObject * ReferenceOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340550)

Комментарий исходника

```
Called when multiple subobjects that were still considered active have removed their channel reference
```

<a id="sym-1296096"></a>

## FNetworkObjectList::FindActorInvalidSubObjects

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 268 · prototype

```
FNetworkObjectList::FActorInvalidSubObjectView FNetworkObjectList::FindActorInvalidSubObjects(AActor * OwnerActor) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340543)

Комментарий исходника

```
Returns a struct holding the dirty count and a possible list of invalid subobjects who still have references to specific connections.
```

<a id="sym-1296097"></a>

## FNetworkObjectList::SwapMultipleReferencesForDormancy

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 276 · prototype

```
void FNetworkObjectList::SwapMultipleReferencesForDormancy(AActor * OwnerActor,const TArrayView<TWeakObjectPtr<UObject>> & SubObjectsToSwap,UActorChannel * PreviousChannelRefOwner,UNetConnection * NewConnectionRefOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340555)

<a id="sym-1296098"></a>

## FNetworkObjectList::SwapReferenceForDormancy

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 277 · prototype

```
void FNetworkObjectList::SwapReferenceForDormancy(AActor * OwnerActor,UObject * ReplicatedSubObject,UNetConnection * PreviousConnectionRefOwner,UActorChannel * NewChannelRefOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340556)

<a id="sym-1296099"></a>

## FNetworkObjectList::MarkActiveInternal

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 283 · prototype

```
bool FNetworkObjectList::MarkActiveInternal(const TSharedPtr<FNetworkObjectInfo> & ObjectInfo,UNetConnection * const Connection,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340527)

<a id="sym-1296100"></a>

## FNetworkObjectList::InvalidateSubObject

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 286 · prototype

```
void FNetworkObjectList::InvalidateSubObject(AActor * Actor,UObject * SubObject,ENetSubObjectStatus InvalidStatus)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340546)

<a id="sym-1296101"></a>

## FNetworkObjectList::HandleRemoveAnySubObjectChannelRef

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 289 · prototype

```
void FNetworkObjectList::HandleRemoveAnySubObjectChannelRef(FActorSubObjectReferences & SubObjectsRefInfo,const TWeakObjectPtr<UObject> & ReplicatedSubObject,UObject * ReferenceOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340552)

<a id="sym-1296102"></a>

## FNetworkObjectList::HandleRemoveActiveSubObjectRef

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 290 · prototype

```
bool FNetworkObjectList::HandleRemoveActiveSubObjectRef(FActorSubObjectReferences & SubObjectsRefInfo,const TWeakObjectPtr<UObject> & ReplicatedSubObject,UObject * ReferenceOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340553)

<a id="sym-1296103"></a>

## FNetworkObjectList::HandleRemoveInvalidSubObjectRef

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 291 · prototype

```
bool FNetworkObjectList::HandleRemoveInvalidSubObjectRef(FActorSubObjectReferences & SubObjectsRefInfo,const TWeakObjectPtr<UObject> & ReplicatedSubObject,UObject * ReferenceOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340554)

<a id="sym-1296104"></a>

## FNetworkObjectList::HandleSwapReferenceForDormancy

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 295 · prototype

```
void FNetworkObjectList::HandleSwapReferenceForDormancy(FActorSubObjectReferences * ActorNetInfo,const TWeakObjectPtr<UObject> & SubObjectPtr,UObject * PreviousRefOwner,UObject * NewRefOwner)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340557)

<a id="sym-1296105"></a>

## FNetworkObjectList::FSubObjectChannelReference::operator ==

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 335 · function

```
bool FNetworkObjectList::FSubObjectChannelReference::operator ==(const FSubObjectChannelReference & rhs) const
```

Возвращает результат SubObjectPtr.HasSameIndexAndSerialNumber с аргументами rhs.SubObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает SubObjectPtr.HasSameIndexAndSerialNumber(rhs.SubObjectPtr)
```

<a id="sym-1296106"></a>

## FNetworkObjectList::FSubObjectChannelReference::operator ==

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 336 · function

```
bool FNetworkObjectList::FSubObjectChannelReference::operator ==(const TWeakObjectPtr<UObject> & rhs) const
```

Возвращает результат SubObjectPtr.HasSameIndexAndSerialNumber с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает SubObjectPtr.HasSameIndexAndSerialNumber(rhs)
```

<a id="sym-1296107"></a>

## FNetworkObjectList::GetTypeHash

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 338 · function

```
uint32 FNetworkObjectList::GetTypeHash(const FSubObjectChannelReference & SubObjChannelRef)
```

Возвращает результат GetTypeHash с аргументами SubObjChannelRef.SubObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает GetTypeHash(SubObjChannelRef.SubObjectPtr)
```

<a id="sym-1296108"></a>

## FNetworkObjectList::FSubObjectChannelReference::IsTearOff

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 343 · function

```
bool FNetworkObjectList::FSubObjectChannelReference::IsTearOff() const
```

Результат определяет оператор == для левого операнда Status и правого операнда ENetSubObjectStatus::TearOff.

AST · строки 343–343

```
343 Возвращает Status == ENetSubObjectStatus::TearOff
```

<a id="sym-1296109"></a>

## FNetworkObjectList::FSubObjectChannelReference::IsDelete

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 344 · function

```
bool FNetworkObjectList::FSubObjectChannelReference::IsDelete() const
```

Результат определяет оператор == для левого операнда Status и правого операнда ENetSubObjectStatus::Delete.

AST · строки 344–344

```
344 Возвращает Status == ENetSubObjectStatus::Delete
```

<a id="sym-1296110"></a>

## FNetworkObjectList::FSubObjectChannelReference::IsActive

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 345 · function

```
bool FNetworkObjectList::FSubObjectChannelReference::IsActive() const
```

Результат определяет оператор == для левого операнда Status и правого операнда ENetSubObjectStatus::Active.

AST · строки 345–345

```
345 Возвращает Status == ENetSubObjectStatus::Active
```

<a id="sym-1296111"></a>

## FNetworkObjectList::FSubObjectChannelReference::FSubObjectChannelReference

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 347 · prototype

```
FNetworkObjectList::FSubObjectChannelReference::FSubObjectChannelReference()
```

Явное объявление · строки 347–347

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296112"></a>

## FNetworkObjectList::FSubObjectChannelReference::FSubObjectChannelReference

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 348 · function

```
FNetworkObjectList::FSubObjectChannelReference::FSubObjectChannelReference(const TWeakObjectPtr<UObject> & InSubObject)
```

AST · строки 348–353

```
349 Инициализирует — : SubObjectPtr(InSubObject) , ChannelRefCount(1) , Status(ENetSubObjectStatus::Active)
352 Пустое тело функции.
```

<a id="sym-1296113"></a>

## FNetworkObjectList::FSubObjectChannelRefKeyFuncs::GetSetKey

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 359 · function

```
KeyInitType FNetworkObjectList::FSubObjectChannelRefKeyFuncs::GetSetKey(ElementInitType & Element)
```

AST · строки 359–359

```
359 Возвращает Element.SubObjectPtr
```

<a id="sym-1296114"></a>

## FNetworkObjectList::FSubObjectChannelRefKeyFuncs::Matches

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 360 · function

```
bool FNetworkObjectList::FSubObjectChannelRefKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Возвращает результат A.HasSameIndexAndSerialNumber с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–360

```
360 Возвращает A.HasSameIndexAndSerialNumber(B)
```

<a id="sym-1296115"></a>

## FNetworkObjectList::FSubObjectChannelRefKeyFuncs::GetKeyHash

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 361 · function

```
uint32 FNetworkObjectList::FSubObjectChannelRefKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–361

```
361 Возвращает GetTypeHash(Key)
```

<a id="sym-1296116"></a>

## FNetworkObjectList::FActorInvalidSubObjectView::FActorInvalidSubObjectView

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 370 · function

```
FNetworkObjectList::FActorInvalidSubObjectView::FActorInvalidSubObjectView(uint16 InDirtyCount,const TArray<FSubObjectChannelReference> * InArrayPtr=nullptr)
```

AST · строки 370–373

```
371 Инициализирует — : InvalidSubObjectDirtyCount(InDirtyCount) , InvalidSubObjectsPtr(InArrayPtr)
373 Пустое тело функции.
```

<a id="sym-1296117"></a>

## FNetworkObjectList::FActorInvalidSubObjectView::FActorInvalidSubObjectView

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 375 · prototype

```
FNetworkObjectList::FActorInvalidSubObjectView::FActorInvalidSubObjectView()
```

Явное объявление · строки 375–375

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1296118"></a>

## FNetworkObjectList::FActorInvalidSubObjectView::GetDirtyCount

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 377 · function

```
uint16 FNetworkObjectList::FActorInvalidSubObjectView::GetDirtyCount() const
```

AST · строки 377–377

```
377 Возвращает InvalidSubObjectDirtyCount
```

<a id="sym-1296119"></a>

## FNetworkObjectList::FActorInvalidSubObjectView::HasInvalidSubObjects

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 378 · function

```
bool FNetworkObjectList::FActorInvalidSubObjectView::HasInvalidSubObjects() const
```

Результат определяет оператор != для левого операнда InvalidSubObjectsPtr и правого операнда nullptr.

AST · строки 378–378

```
378 Возвращает InvalidSubObjectsPtr != nullptr
```

<a id="sym-1296120"></a>

## FNetworkObjectList::FActorInvalidSubObjectView::GetInvalidSubObjects

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 379 · function

```
const TArray<FSubObjectChannelReference> & FNetworkObjectList::FActorInvalidSubObjectView::GetInvalidSubObjects() const
```

Границы Ctags · строки 379–383

```
381 Вызывает check(HasInvalidSubObjects())
382 Возвращает *InvalidSubObjectsPtr
```

<a id="sym-1296121"></a>

## FNetworkObjectList::FActorSubObjectReferences::FActorSubObjectReferences

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 412 · function

```
FNetworkObjectList::FActorSubObjectReferences::FActorSubObjectReferences(AActor * InActor)
```

AST · строки 412–412

```
412 Инициализирует — : ActorKey(InActor)
412 Пустое тело функции.
```

<a id="sym-1296122"></a>

## FNetworkObjectList::FActorSubObjectReferences::HasNoSubObjects

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 415 · function

```
bool FNetworkObjectList::FActorSubObjectReferences::HasNoSubObjects() const
```

AST · строки 415–418

```
417 Возвращает ActiveSubObjectChannelReferences.IsEmpty() && InvalidSubObjectChannelReferences.IsEmpty()
```

<a id="sym-1296123"></a>

## FNetworkObjectList::FActorSubObjectReferences::CountBytes

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 420 · prototype

```
void FNetworkObjectList::FActorSubObjectReferences::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340520)

<a id="sym-1296124"></a>

## FNetworkObjectList::FActorSubObjectRefKeyFuncs::GetSetKey

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 426 · function

```
KeyInitType FNetworkObjectList::FActorSubObjectRefKeyFuncs::GetSetKey(ElementInitType & Element)
```

AST · строки 426–426

```
426 Возвращает Element.ActorKey
```

<a id="sym-1296125"></a>

## FNetworkObjectList::FActorSubObjectRefKeyFuncs::Matches

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 427 · function

```
bool FNetworkObjectList::FActorSubObjectRefKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 427–427

```
427 Возвращает A == B
```

<a id="sym-1296126"></a>

## FNetworkObjectList::FActorSubObjectRefKeyFuncs::GetKeyHash

Source/Runtime/Engine/Classes/Engine/NetworkObjectList.h, строка 428 · function

```
uint32 FNetworkObjectList::FActorSubObjectRefKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–428

```
428 Возвращает GetTypeHash(Key)
```

<a id="sym-1296127"></a>

## UNetworkSettings::PostInitProperties

Source/Runtime/Engine/Classes/Engine/NetworkSettings.h, строка 56 · prototype

```
void UNetworkSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340603)

<a id="sym-1296128"></a>

## UNetworkSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/NetworkSettings.h, строка 58 · prototype

```
void UNetworkSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340604)

<a id="sym-1296129"></a>

## FNeuralProfileStruct::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 66 · prototype

```
FNeuralProfileStruct::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296130"></a>

## FNeuralProfileStruct::FNeuralProfileStruct

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 113 · function

```
FNeuralProfileStruct::FNeuralProfileStruct()
```

AST · строки 113–125

```
115 Записывает в InputFormat значение ENeuralProfileFormat::Type32
116 Записывает в OutputFormat значение ENeuralProfileFormat::Type32
117 Записывает в RuntimeType значение ENeuralProfileRuntimeType::NNERuntimeORTDml
118 Записывает в NNEModelData значение nullptr
119 Записывает в InputDimension значение FIntVector4(0)
120 Записывает в OutputDimension значение FIntVector4(0)
121 Записывает в TileSize значение ENeuralModelTileType::OneByOne
122 Записывает в BatchSizeOverride значение 1
123 Записывает в TileOverlap значение FIntPoint(0, 0)
124 Записывает в TileOverlapResolveType значение ETileOverlapResolveType::Ignore
```

<a id="sym-1296131"></a>

## FNeuralProfileStruct::Invalidate

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 127 · function

```
void FNeuralProfileStruct::Invalidate()
```

AST · строки 127–130

```
129 Записывает в *this значение FNeuralProfileStruct()
```

<a id="sym-1296132"></a>

## UNeuralProfile::BeginDestroy

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 152 · prototype

```
void UNeuralProfile::BeginDestroy()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348085)

<a id="sym-1296133"></a>

## UNeuralProfile::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 154 · prototype

```
void UNeuralProfile::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348087)

<a id="sym-1296134"></a>

## NeuralProfile::AddOrUpdateProfile

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 161 · prototype

```
int32 NeuralProfile::AddOrUpdateProfile(const UNeuralProfile * InProfile,const FGuid & InGuid,const FNeuralProfileStruct InSettings)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348091)

Комментарий исходника

```
Profile - Initializes or updates the contents of the neural profile.
```

<a id="sym-1296135"></a>

## NeuralProfile::GetProfileSetting

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 163 · prototype

```
FNeuralProfileStruct NeuralProfile::GetProfileSetting(int32 AllocationId)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348092)

<a id="sym-1296136"></a>

## NeuralProfile::GetNeuralProfileId

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 166 · prototype

```
int32 NeuralProfile::GetNeuralProfileId(const UNeuralProfile * In)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348090)

Комментарий исходника

```
Profile - Returns the profile ID for a given neural profile object
```

<a id="sym-1296137"></a>

## NeuralProfile::INeuralProfileManager::~INeuralProfileManager

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 172 · prototype

```
NeuralProfile::INeuralProfileManager::~INeuralProfileManager()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296138"></a>

## NeuralProfile::INeuralProfileManager::UpdateModel

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 174 · prototype

```
void NeuralProfile::INeuralProfileManager::UpdateModel(int32 AllocationId,UObject * NNEModelData,FString RuntimeName)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1296139"></a>

## NeuralProfile::INeuralProfileManager::RemoveModel

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 175 · prototype

```
void NeuralProfile::INeuralProfileManager::RemoveModel(int32 AllocationId)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1296140"></a>

## NeuralProfile::INeuralProfileManager::UpdateTileType

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 177 · prototype

```
void NeuralProfile::INeuralProfileManager::UpdateTileType(int32 AllocationId,ENeuralModelTileType ModelTileSize)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1296141"></a>

## NeuralProfile::INeuralProfileManager::UpdateBatchSize

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 178 · prototype

```
bool NeuralProfile::INeuralProfileManager::UpdateBatchSize(int32 AllocationId,int32 BatchSize)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1296142"></a>

## NeuralProfile::INeuralProfileManager::UpdateTileOverlap

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 179 · prototype

```
void NeuralProfile::INeuralProfileManager::UpdateTileOverlap(int32 AllocationId,FIntPoint TileOverlap)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1296143"></a>

## NeuralProfile::INeuralProfileManager::UpdateTileOverlapResolveType

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 180 · prototype

```
void NeuralProfile::INeuralProfileManager::UpdateTileOverlapResolveType(int32 AllocationId,ETileOverlapResolveType TileOverlapResolveType)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1296144"></a>

## NeuralProfile::INeuralProfileManager::GetInputDimension

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 182 · prototype

```
FIntVector4 NeuralProfile::INeuralProfileManager::GetInputDimension(UObject * NNEModelData,FString RuntimeName)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1296145"></a>

## NeuralProfile::INeuralProfileManager::GetOutputDimension

Source/Runtime/Engine/Classes/Engine/NeuralProfile.h, строка 183 · prototype

```
FIntVector4 NeuralProfile::INeuralProfileManager::GetOutputDimension(UObject * NNEModelData,FString RuntimeName)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1296146"></a>

## ANote::CheckForErrors

Source/Runtime/Engine/Classes/Engine/Note.h, строка 38 · prototype

```
void ANote::CheckForErrors()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326874)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1296147"></a>

## ANote::GetSpriteComponent

Source/Runtime/Engine/Classes/Engine/Note.h, строка 44 · function

```
class:UBillboardComponent * ANote::GetSpriteComponent() const
```

AST · строки 44–44

```
44 Возвращает SpriteComponent
```

<a id="sym-1296148"></a>

## ANote::GetArrowComponent

Source/Runtime/Engine/Classes/Engine/Note.h, строка 46 · function

```
class:UArrowComponent * ANote::GetArrowComponent() const
```

AST · строки 46–46

```
46 Возвращает ArrowComponent
```

<a id="sym-1296149"></a>

## UObjectLibrary::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 51 · prototype

```
void UObjectLibrary::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340844)

<a id="sym-1296150"></a>

## UObjectLibrary::PostLoad

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 52 · prototype

```
void UObjectLibrary::PostLoad()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340845)

<a id="sym-1296151"></a>

## UObjectLibrary::CreateLibrary

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 63 · prototype

```
class:UObjectLibrary * UObjectLibrary::CreateLibrary(UClass * InBaseClass,bool bInHasBlueprintClasses,bool bInUseWeak)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340846)

Комментарий исходника

```
Static function to create a new ObjectLibrary at runtime, with various options set
There is now a better version of this functionality in AssetManager, if you are creating many game-specific libraries you should switch to using AssetManager instead
@param	InBaseClass				Only objects of this class can exist in the library
@param	bInHasBlueprintClasses	If true, this library contains blueprint classes derived from BaseClass, will convert them correctly
@param	InUseWeak				If true, references to objects are weak, so they can be garbage collected. Useful in the editor to allow deletion
```

<a id="sym-1296152"></a>

## UObjectLibrary::UseWeakReferences

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 66 · prototype

```
void UObjectLibrary::UseWeakReferences(bool bSetUseWeak)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340847)

Комментарий исходника

```
Set rather this library is using weak or strong references
```

<a id="sym-1296153"></a>

## UObjectLibrary::AddObject

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 69 · prototype

```
bool UObjectLibrary::AddObject(UObject * NewObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340848)

Комментарий исходника

```
Attempt to add a new Object, return true if added
```

<a id="sym-1296154"></a>

## UObjectLibrary::RemoveObject

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 72 · prototype

```
bool UObjectLibrary::RemoveObject(UObject * ObjectToRemove)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340849)

Комментарий исходника

```
Attempt to remove an Object from the object, return true if removed
```

<a id="sym-1296155"></a>

## UObjectLibrary::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 74 · prototype

```
UObjectLibrary::DECLARE_EVENT_OneParam(UObjectLibrary,FObjectLibraryOnObjectAdded,UObject *)
```

Явное объявление · строки 74–74

```
Объявляет событие. Аргументы объявления — (UObjectLibrary,FObjectLibraryOnObjectAdded,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1296156"></a>

## UObjectLibrary::OnObjectAdded

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 75 · function

```
FObjectLibraryOnObjectAdded & UObjectLibrary::OnObjectAdded()
```

Границы Ctags · строки 75–75

```
75 Возвращает OnObjectAddedEvent
```

<a id="sym-1296157"></a>

## UObjectLibrary::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 77 · prototype

```
UObjectLibrary::DECLARE_EVENT_OneParam(UObjectLibrary,FObjectLibraryOnObjectRemoved,UObject *)
```

Явное объявление · строки 77–77

```
Объявляет событие. Аргументы объявления — (UObjectLibrary,FObjectLibraryOnObjectRemoved,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1296158"></a>

## UObjectLibrary::OnObjectRemoved

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 78 · function

```
FObjectLibraryOnObjectRemoved & UObjectLibrary::OnObjectRemoved()
```

Границы Ctags · строки 78–78

```
78 Возвращает OnObjectRemovedEvent
```

<a id="sym-1296159"></a>

## UObjectLibrary::GetObjects

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 82 · function

```
void UObjectLibrary::GetObjects(TArray<T * > & OutObjects)
```

AST · строки 82–101

```
84 Цикл — for (int32 i = 0; i < Objects.Num(); i++)
86   Объявляет — T* Obj = Cast<T>(Objects[i]);
87   Если (Obj)
89     Вызывает OutObjects.Add(Obj)
93 Цикл — for (int32 i = 0; i < WeakObjects.Num(); i++)
95   Объявляет — T* Obj = Cast<T>(WeakObjects[i].Get());
96   Если (Obj)
98     Вызывает OutObjects.Add(Obj)
```

<a id="sym-1296160"></a>

## UObjectLibrary::GetObjectCount

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 104 · function

```
int32 UObjectLibrary::GetObjectCount() const
```

AST · строки 104–107

```
106 Возвращает Objects.Num() + WeakObjects.Num()
```

<a id="sym-1296161"></a>

## UObjectLibrary::GetAssetDataList

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 110 · prototype

```
void UObjectLibrary::GetAssetDataList(TArray<FAssetData> & OutAssetData)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340856)

Комментарий исходника

```
Returns the list of asset data
```

<a id="sym-1296162"></a>

## UObjectLibrary::GetAssetDataCount

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 113 · function

```
int32 UObjectLibrary::GetAssetDataCount() const
```

Возвращает результат AssetDataList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает AssetDataList.Num()
```

<a id="sym-1296163"></a>

## UObjectLibrary::IsLibraryFullyLoaded

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 118 · function

```
bool UObjectLibrary::IsLibraryFullyLoaded() const
```

AST · строки 118–121

```
120 Возвращает bIsFullyLoaded
```

<a id="sym-1296164"></a>

## UObjectLibrary::ClearLoaded

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 124 · prototype

```
void UObjectLibrary::ClearLoaded()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340855)

Комментарий исходника

```
Clears the current loaded objects and asset data
```

<a id="sym-1296165"></a>

## UObjectLibrary::LoadAssetsFromPaths

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 127 · prototype

```
int32 UObjectLibrary::LoadAssetsFromPaths(const TArray<FString> & Paths)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340850)

Комментарий исходника

```
Load an entire subdirectory of assets into this object library. Returns number of assets loaded
```

<a id="sym-1296166"></a>

## UObjectLibrary::LoadAssetsFromPath

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 129 · function

```
int32 UObjectLibrary::LoadAssetsFromPath(const FString & Path)
```

AST · строки 129–134

```
131 Объявляет — TArray<FString> Paths;
132 Вызывает Paths.Add(Path)
133 Возвращает LoadAssetsFromPaths(Paths)
```

<a id="sym-1296167"></a>

## UObjectLibrary::LoadBlueprintsFromPaths

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 137 · prototype

```
int32 UObjectLibrary::LoadBlueprintsFromPaths(const TArray<FString> & Paths)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340851)

Комментарий исходника

```
Load an entire subdirectory of blueprints into this object library. Only loads blueprints of passed in class. Returns number of assets loaded
```

<a id="sym-1296168"></a>

## UObjectLibrary::LoadBlueprintsFromPath

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 139 · function

```
int32 UObjectLibrary::LoadBlueprintsFromPath(const FString & Path)
```

AST · строки 139–144

```
141 Объявляет — TArray<FString> Paths;
142 Вызывает Paths.Add(Path)
143 Возвращает LoadBlueprintsFromPaths(Paths)
```

<a id="sym-1296169"></a>

## UObjectLibrary::LoadAssetDataFromPaths

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 147 · prototype

```
int32 UObjectLibrary::LoadAssetDataFromPaths(const TArray<FString> & Paths,bool bForceSynchronousScan=true)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340852)

Комментарий исходника

```
Gets asset data for assets in a subdirectory. Returns number of assets data loaded
```

<a id="sym-1296170"></a>

## UObjectLibrary::LoadAssetDataFromPath

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 149 · function

```
int32 UObjectLibrary::LoadAssetDataFromPath(const FString & Path)
```

AST · строки 149–154

```
151 Объявляет — TArray<FString> Paths;
152 Вызывает Paths.Add(Path)
153 Возвращает LoadAssetDataFromPaths(Paths)
```

<a id="sym-1296171"></a>

## UObjectLibrary::LoadBlueprintAssetDataFromPaths

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 157 · prototype

```
int32 UObjectLibrary::LoadBlueprintAssetDataFromPaths(const TArray<FString> & Paths,bool bForceSynchronousScan=true)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340853)

Комментарий исходника

```
Load an entire subdirectory of blueprints into this object library. Only loads asset data for blueprints of passed in class. Returns number of asset data loaded
```

<a id="sym-1296172"></a>

## UObjectLibrary::LoadBlueprintAssetDataFromPath

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 159 · function

```
int32 UObjectLibrary::LoadBlueprintAssetDataFromPath(const FString & Path)
```

AST · строки 159–164

```
161 Объявляет — TArray<FString> Paths;
162 Вызывает Paths.Add(Path)
163 Возвращает LoadBlueprintAssetDataFromPaths(Paths)
```

<a id="sym-1296173"></a>

## UObjectLibrary::LoadAssetsFromAssetData

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 167 · prototype

```
int32 UObjectLibrary::LoadAssetsFromAssetData()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340854)

Комментарий исходника

```
Load all of the objects in asset data list into memory
```

<a id="sym-1296174"></a>

## UObjectLibrary::OnAssetRegistryFilesLoaded

Source/Runtime/Engine/Classes/Engine/ObjectLibrary.h, строка 183 · prototype

```
void UObjectLibrary::OnAssetRegistryFilesLoaded()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340857)

Комментарий исходника

```
Handler for when assets have finished scanning in the asset registry
```

<a id="sym-1296175"></a>

## FOverlapResult::GetItemIndexInternal

Source/Runtime/Engine/Classes/Engine/OverlapResult.h, строка 31 · prototype

```
UE_INTERNAL int32 FOverlapResult::GetItemIndexInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1296176"></a>

## FOverlapResult::GetItemIndex

Source/Runtime/Engine/Classes/Engine/OverlapResult.h, строка 32 · prototype

```
int32 FOverlapResult::GetItemIndex() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326646)

<a id="sym-1296177"></a>

## FOverlapResult::SetItemIndex

Source/Runtime/Engine/Classes/Engine/OverlapResult.h, строка 33 · prototype

```
void FOverlapResult::SetItemIndex(const int32 InItemIndex)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326647)

<a id="sym-1296178"></a>

## FOverlapResult::GetActor

Source/Runtime/Engine/Classes/Engine/OverlapResult.h, строка 36 · prototype

```
AActor * FOverlapResult::GetActor() const
```

[Разбор связанной реализации](symbols-1297.md#sym-1296181)

Комментарий исходника

```
Utility to return the Actor that owns the Component that was hit
```

<a id="sym-1296179"></a>

## FOverlapResult::GetComponent

Source/Runtime/Engine/Classes/Engine/OverlapResult.h, строка 39 · prototype

```
UPrimitiveComponent * FOverlapResult::GetComponent() const
```

[Разбор связанной реализации](symbols-1297.md#sym-1296182)

Комментарий исходника

```
Utility to return the Component that was hit
```

<a id="sym-1296180"></a>

## FOverlapResult::FOverlapResult

Source/Runtime/Engine/Classes/Engine/OverlapResult.h, строка 51 · function

```
FOverlapResult::FOverlapResult()
```

AST · строки 51–55

```
53 Вызывает FMemory::Memzero(this, sizeof(FOverlapResult))
54 Записывает в MyItemIndex значение INDEX_NONE
```

<a id="sym-1296181"></a>

## FOverlapResult::GetActor

Source/Runtime/Engine/Classes/Engine/OverlapResult.h, строка 61 · function

```
AActor * FOverlapResult::GetActor() const
```

Возвращает результат OverlapObjectHandle.FetchActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает OverlapObjectHandle.FetchActor()
```

<a id="sym-1296182"></a>

## FOverlapResult::GetComponent

Source/Runtime/Engine/Classes/Engine/OverlapResult.h, строка 66 · function

```
UPrimitiveComponent * FOverlapResult::GetComponent() const
```

Возвращает результат Component.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает Component.Get()
```

<a id="sym-1296183"></a>

## FNetFieldExport::FNetFieldExport

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 46 · function

```
FNetFieldExport::FNetFieldExport()
```

AST · строки 46–48

```
46 Инициализирует — : Blob ( {} ), Handle( 0 ), CompatibleChecksum( 0 ), bExported( false ), bDirtyForReplay( true ), bExportBlob( false ), bIncompatible( false )
47 Пустое тело функции.
```

<a id="sym-1296184"></a>

## FNetFieldExport::FNetFieldExport

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 50 · function

```
FNetFieldExport::FNetFieldExport(const uint32 InHandle,const uint32 InCompatibleChecksum,const FName & InName)
```

AST · строки 50–60

```
50 Инициализирует — : Blob ( {} ), Handle( InHandle ), CompatibleChecksum( InCompatibleChecksum ), ExportName( InName ), bExported( false ), bDirtyForReplay( true ), bExportBlob( false ), bIncompatible( false )
59 Пустое тело функции.
```

<a id="sym-1296185"></a>

## FNetFieldExport::FNetFieldExport

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 62 · function

```
FNetFieldExport::FNetFieldExport(const uint32 InHandle,const uint32 InCompatibleChecksum,const FName & InName,const TArray<uint8> & InBlob)
```

AST · строки 62–72

```
62 Инициализирует — : Blob ( InBlob ), Handle( InHandle ), CompatibleChecksum( InCompatibleChecksum ), ExportName( InName ), bExported( false ), bDirtyForReplay( true ), bExportBlob( true ), bIncompatible( false )
71 Пустое тело функции.
```

<a id="sym-1296186"></a>

## FNetFieldExport::CountBytes

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 76 · prototype

```
void FNetFieldExport::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341257)

<a id="sym-1296187"></a>

## FNetFieldExportGroup::FNetFieldExportGroup

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 94 · function

```
FNetFieldExportGroup::FNetFieldExportGroup()
```

AST · строки 94–94

```
94 Инициализирует — : PathNameIndex( 0 ), bDirtyForReplay( true )
94 Пустое тело функции.
```

<a id="sym-1296188"></a>

## FNetFieldExportGroup::FindNetFieldExportHandleByChecksum

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 103 · function

```
int32 FNetFieldExportGroup::FindNetFieldExportHandleByChecksum(const uint32 Checksum) const
```

AST · строки 103–114

```
105 Цикл — for (int32 i = 0; i < NetFieldExports.Num(); i++)
107   Если (NetFieldExports[i].CompatibleChecksum == Checksum)
109     Возвращает i
113 Возвращает INDEX_NONE
```

<a id="sym-1296189"></a>

## FNetFieldExportGroup::CountBytes

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 116 · prototype

```
void FNetFieldExportGroup::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341259)

<a id="sym-1296190"></a>

## FNetGuidCacheObject::FNetGuidCacheObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 123 · function

```
FNetGuidCacheObject::FNetGuidCacheObject()
```

AST · строки 123–125

```
123 Инициализирует — : NetworkChecksum( 0 ), ReadOnlyTimestamp( 0 ), bNoLoad( 0 ), bIgnoreWhenMissing( 0 ), bIsPending( 0 ), bIsBroken( 0 ), bDirtyForReplay( 1 )
124 Пустое тело функции.
```

<a id="sym-1296191"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 149 · prototype

```
ENUM_CLASS_FLAGS(EAppendNetExportFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1296192"></a>

## FQueuedBunchObjectReference::FQueuedBunchObjectReference

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 159 · function

```
FQueuedBunchObjectReference::FQueuedBunchObjectReference(const FNetworkGUID InNetGUID,UObject * InObject)
```

AST · строки 159–163

```
159 Инициализирует — : NetGUID(InNetGUID), Object(InObject)
162 Пустое тело функции.
```

<a id="sym-1296193"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::FRefCountedNetGUIDArray

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 175 · function

```
UE::Net::Private::FRefCountedNetGUIDArray::FRefCountedNetGUIDArray()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1296194"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::FRefCountedNetGUIDArray

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 176 · prototype

```
UE::Net::Private::FRefCountedNetGUIDArray::FRefCountedNetGUIDArray(const FRefCountedNetGUIDArray &)
```

Явное объявление · строки 176–176

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1296195"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::operator =

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 177 · prototype

```
FRefCountedNetGUIDArray & UE::Net::Private::FRefCountedNetGUIDArray::operator =(const FRefCountedNetGUIDArray &)
```

Явное объявление · строки 177–177

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1296196"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::FRefCountedNetGUIDArray

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 179 · prototype

```
UE::Net::Private::FRefCountedNetGUIDArray::FRefCountedNetGUIDArray(FRefCountedNetGUIDArray && Other)
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296197"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::operator =

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 180 · prototype

```
FRefCountedNetGUIDArray & UE::Net::Private::FRefCountedNetGUIDArray::operator =(FRefCountedNetGUIDArray && Other)
```

Явное объявление · строки 180–180

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1296198"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::~FRefCountedNetGUIDArray

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 181 · prototype

```
UE::Net::Private::FRefCountedNetGUIDArray::~FRefCountedNetGUIDArray()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296199"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::Add

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 183 · prototype

```
void UE::Net::Private::FRefCountedNetGUIDArray::Add(FNetworkGUID NetGUID)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341142)

<a id="sym-1296200"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::RemoveSwap

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 184 · prototype

```
void UE::Net::Private::FRefCountedNetGUIDArray::RemoveSwap(FNetworkGUID NetGUID)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341143)

<a id="sym-1296201"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::GetNetGUIDs

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 186 · function

```
const TArray<FNetworkGUID> & UE::Net::Private::FRefCountedNetGUIDArray::GetNetGUIDs() const
```

Границы Ctags · строки 186–186

```
186 Возвращает NetGUIDs
```

<a id="sym-1296202"></a>

## FNetGUIDCache::FNetGUIDCache

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 197 · prototype

```
FNetGUIDCache::FNetGUIDCache(UNetDriver * InDriver,uint64 NetworkGuidSeed=0)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341214)

<a id="sym-1296203"></a>

## FNetGUIDCache::~FNetGUIDCache

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 198 · prototype

```
FNetGUIDCache::~FNetGUIDCache()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296204"></a>

## FNetGUIDCache::FNetGUIDCache

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 201 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FNetGUIDCache::FNetGUIDCache(FNetGUIDCache &&)
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296205"></a>

## FNetGUIDCache::FNetGUIDCache

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 202 · prototype

```
FNetGUIDCache::FNetGUIDCache(const FNetGUIDCache &)
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1296206"></a>

## FNetGUIDCache::operator =

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 203 · prototype

```
FNetGUIDCache & FNetGUIDCache::operator =(FNetGUIDCache &&)
```

Явное объявление · строки 203–203

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1296207"></a>

## FNetGUIDCache::operator =

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 204 · prototype

```
FNetGUIDCache & FNetGUIDCache::operator =(const FNetGUIDCache &)
```

Явное объявление · строки 204–204

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1296208"></a>

## FNetGUIDCache::CleanReferences

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 221 · prototype

```
void FNetGUIDCache::CleanReferences()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341217)

<a id="sym-1296209"></a>

## FNetGUIDCache::SupportsObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 222 · prototype

```
bool FNetGUIDCache::SupportsObject(const UObject * Object,const TWeakObjectPtr<UObject> * WeakObjectPtr=nullptr) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341218)

<a id="sym-1296210"></a>

## FNetGUIDCache::IsDynamicObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 223 · prototype

```
bool FNetGUIDCache::IsDynamicObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341219)

<a id="sym-1296211"></a>

## FNetGUIDCache::IsNetGUIDAuthority

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 224 · prototype

```
bool FNetGUIDCache::IsNetGUIDAuthority() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341220)

<a id="sym-1296212"></a>

## FNetGUIDCache::GetOrAssignNetGUID

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 225 · prototype

```
FNetworkGUID FNetGUIDCache::GetOrAssignNetGUID(UObject * Object,const TWeakObjectPtr<UObject> * WeakObjectPtr=nullptr)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341221)

<a id="sym-1296213"></a>

## FNetGUIDCache::GetNetGUID

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 226 · prototype

```
FNetworkGUID FNetGUIDCache::GetNetGUID(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341222)

<a id="sym-1296214"></a>

## FNetGUIDCache::GetOuterNetGUID

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 227 · prototype

```
FNetworkGUID FNetGUIDCache::GetOuterNetGUID(const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341242)

<a id="sym-1296215"></a>

## FNetGUIDCache::AssignNewNetGUID_Server

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 228 · prototype

```
FNetworkGUID FNetGUIDCache::AssignNewNetGUID_Server(UObject * Object)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341223)

<a id="sym-1296216"></a>

## FNetGUIDCache::AssignNewNetGUIDFromPath_Server

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 229 · prototype

```
FNetworkGUID FNetGUIDCache::AssignNewNetGUIDFromPath_Server(const FString & PathName,UObject * ObjOuter,UClass * ObjClass)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341224)

<a id="sym-1296217"></a>

## FNetGUIDCache::RegisterNetGUID_Internal

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 230 · prototype

```
void FNetGUIDCache::RegisterNetGUID_Internal(const FNetworkGUID & NetGUID,const FNetGuidCacheObject & CacheObject)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341225)

<a id="sym-1296218"></a>

## FNetGUIDCache::RegisterNetGUID_Server

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 231 · prototype

```
void FNetGUIDCache::RegisterNetGUID_Server(const FNetworkGUID & NetGUID,UObject * Object)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341226)

<a id="sym-1296219"></a>

## FNetGUIDCache::RegisterNetGUID_Client

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 232 · prototype

```
void FNetGUIDCache::RegisterNetGUID_Client(const FNetworkGUID & NetGUID,const UObject * Object)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341227)

<a id="sym-1296220"></a>

## FNetGUIDCache::RegisterNetGUIDFromPath_Client

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 233 · prototype

```
void FNetGUIDCache::RegisterNetGUIDFromPath_Client(const FNetworkGUID & NetGUID,const FString & PathName,const FNetworkGUID & OuterGUID,const uint32 NetworkChecksum,const bool bNoLoad,const bool bIgnoreWhenMissing)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341228)

<a id="sym-1296221"></a>

## FNetGUIDCache::RegisterNetGUIDFromPath_Server

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 234 · prototype

```
void FNetGUIDCache::RegisterNetGUIDFromPath_Server(const FNetworkGUID & NetGUID,const FString & PathName,const FNetworkGUID & OuterGUID,const uint32 NetworkChecksum,const bool bNoLoad,const bool bIgnoreWhenMissing)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341229)

<a id="sym-1296222"></a>

## FNetGUIDCache::GetObjectFromNetGUID

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 235 · prototype

```
UObject * FNetGUIDCache::GetObjectFromNetGUID(const FNetworkGUID & NetGUID,const bool bIgnoreMustBeMapped)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341234)

<a id="sym-1296223"></a>

## FNetGUIDCache::ShouldIgnoreWhenMissing

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 236 · prototype

```
bool FNetGUIDCache::ShouldIgnoreWhenMissing(const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341235)

<a id="sym-1296224"></a>

## FNetGUIDCache::GetCacheObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 237 · prototype

```
FNetGuidCacheObject const * const FNetGUIDCache::GetCacheObject(const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341237)

<a id="sym-1296225"></a>

## FNetGUIDCache::IsGUIDRegistered

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 238 · prototype

```
bool FNetGUIDCache::IsGUIDRegistered(const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341236)

<a id="sym-1296226"></a>

## FNetGUIDCache::IsGUIDLoaded

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 239 · prototype

```
bool FNetGUIDCache::IsGUIDLoaded(const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341238)

<a id="sym-1296227"></a>

## FNetGUIDCache::IsGUIDBroken

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 240 · prototype

```
bool FNetGUIDCache::IsGUIDBroken(const FNetworkGUID & NetGUID,const bool bMustBeRegistered) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341239)

<a id="sym-1296228"></a>

## FNetGUIDCache::IsGUIDNoLoad

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 241 · prototype

```
bool FNetGUIDCache::IsGUIDNoLoad(const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341240)

<a id="sym-1296229"></a>

## FNetGUIDCache::IsGUIDPending

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 242 · prototype

```
bool FNetGUIDCache::IsGUIDPending(const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341241)

<a id="sym-1296230"></a>

## FNetGUIDCache::FullNetGUIDPath

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 243 · prototype

```
FString FNetGUIDCache::FullNetGUIDPath(const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341243)

<a id="sym-1296231"></a>

## FNetGUIDCache::GenerateFullNetGUIDPath_r

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 244 · prototype

```
void FNetGUIDCache::GenerateFullNetGUIDPath_r(const FNetworkGUID & NetGUID,FString & FullPath) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341248)

<a id="sym-1296232"></a>

## FNetGUIDCache::GetClassNetworkChecksum

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 245 · prototype

```
uint32 FNetGUIDCache::GetClassNetworkChecksum(UClass * Class)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341249)

<a id="sym-1296233"></a>

## FNetGUIDCache::GetNetworkChecksum

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 246 · prototype

```
uint32 FNetGUIDCache::GetNetworkChecksum(UObject * Obj)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341250)

<a id="sym-1296234"></a>

## FNetGUIDCache::SetNetworkChecksumMode

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 247 · prototype

```
void FNetGUIDCache::SetNetworkChecksumMode(const ENetworkChecksumMode NewMode)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341251)

<a id="sym-1296235"></a>

## FNetGUIDCache::SetAsyncLoadMode

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 248 · prototype

```
void FNetGUIDCache::SetAsyncLoadMode(const EAsyncLoadMode NewMode)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341252)

<a id="sym-1296236"></a>

## FNetGUIDCache::ShouldAsyncLoad

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 249 · prototype

```
bool FNetGUIDCache::ShouldAsyncLoad() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341253)

<a id="sym-1296237"></a>

## FNetGUIDCache::CanClientLoadObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 250 · prototype

```
bool FNetGUIDCache::CanClientLoadObject(const UObject * Object,const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341154)

<a id="sym-1296238"></a>

## FNetGUIDCache::Describe

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 251 · prototype

```
FString FNetGUIDCache::Describe(const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341244)

<a id="sym-1296239"></a>

## FNetGUIDCache::RemoveNetGUID

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 253 · prototype

```
bool FNetGUIDCache::RemoveNetGUID(const UObject * Object)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341245)

<a id="sym-1296240"></a>

## FNetGUIDCache::RemoveActorNetGUIDs

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 256 · prototype

```
void FNetGUIDCache::RemoveActorNetGUIDs(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341246)

Комментарий исходника

```
Remove an actor, it's components and all sub-object NetGUIDs from the NetGUID cache.
```

<a id="sym-1296241"></a>

## FNetGUIDCache::AsyncPackageCallback

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 258 · prototype

```
void FNetGUIDCache::AsyncPackageCallback(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341233)

<a id="sym-1296242"></a>

## FNetGUIDCache::ResetCacheForDemo

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 260 · prototype

```
void FNetGUIDCache::ResetCacheForDemo()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341254)

<a id="sym-1296243"></a>

## FNetGUIDCache::CountBytes

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 262 · prototype

```
void FNetGUIDCache::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341256)

<a id="sym-1296244"></a>

## FNetGUIDCache::ConsumeAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 264 · prototype

```
void FNetGUIDCache::ConsumeAsyncLoadDelinquencyAnalytics(FNetAsyncLoadDelinquencyAnalytics & Out)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341263)

<a id="sym-1296245"></a>

## FNetGUIDCache::GetAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 265 · prototype

```
const FNetAsyncLoadDelinquencyAnalytics & FNetGUIDCache::GetAsyncLoadDelinquencyAnalytics() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341264)

<a id="sym-1296246"></a>

## FNetGUIDCache::ResetAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 266 · prototype

```
void FNetGUIDCache::ResetAsyncLoadDelinquencyAnalytics()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341265)

<a id="sym-1296247"></a>

## FNetGUIDCache::CollectReferences

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 268 · prototype

```
void FNetGUIDCache::CollectReferences(class FReferenceCollector & ReferenceCollector)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341269)

<a id="sym-1296248"></a>

## FNetGUIDCache::TrackQueuedBunchObjectReference

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 269 · prototype

```
TSharedRef<FQueuedBunchObjectReference> FNetGUIDCache::TrackQueuedBunchObjectReference(const FNetworkGUID InNetGUID,UObject * InObject)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341270)

<a id="sym-1296249"></a>

## FNetGUIDCache::WasGUIDSyncLoaded

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 271 · function

```
bool FNetGUIDCache::WasGUIDSyncLoaded(FNetworkGUID NetGUID) const
```

Возвращает результат SyncLoadedGUIDs.Contains с аргументами NetGUID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает SyncLoadedGUIDs.Contains(NetGUID)
```

<a id="sym-1296250"></a>

## FNetGUIDCache::ClearSyncLoadedGUID

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 272 · function

```
void FNetGUIDCache::ClearSyncLoadedGUID(FNetworkGUID NetGUID)
```

Передаёт управление SyncLoadedGUIDs.Remove с аргументами NetGUID. Сам вызов записан как отдельная инструкция.

AST · строки 272–272

```
272 Вызывает SyncLoadedGUIDs.Remove(NetGUID)
```

<a id="sym-1296251"></a>

## FNetGUIDCache::ReportSyncLoadedGUIDs

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 278 · prototype

```
void FNetGUIDCache::ReportSyncLoadedGUIDs()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341272)

Комментарий исходника

```
If LogNetSyncLoads is enabled, log all objects that caused a sync load that haven't been otherwise reported
by the package map yet, and clear that list.
```

<a id="sym-1296252"></a>

## FNetGUIDCache::ResetReplayDirtyTracking

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 280 · prototype

```
void FNetGUIDCache::ResetReplayDirtyTracking()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341279)

<a id="sym-1296253"></a>

## FNetGUIDCache::FindUnmappedStablyNamedGuidsWithOuter

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 282 · prototype

```
const TArray<FNetworkGUID> * FNetGUIDCache::FindUnmappedStablyNamedGuidsWithOuter(FNetworkGUID OuterGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341209)

<a id="sym-1296254"></a>

## FNetGUIDCache::RemoveUnmappedStablyNamedGuidsWithOuter

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 283 · function

```
const void FNetGUIDCache::RemoveUnmappedStablyNamedGuidsWithOuter(FNetworkGUID OuterGUID)
```

Передаёт управление UnmappedStablyNamedGuids_OuterToInner.Remove с аргументами OuterGUID. Сам вызов записан как отдельная инструкция.

AST · строки 283–283

```
283 Вызывает UnmappedStablyNamedGuids_OuterToInner.Remove(OuterGUID)
```

<a id="sym-1296255"></a>

## FNetGUIDCache::GetNetworkGUIDFromRemoteObjectId

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 302 · prototype

```
FNetworkGUID FNetGUIDCache::GetNetworkGUIDFromRemoteObjectId(const FRemoteObjectId RemoteObjectId,const bool bIsStatic)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341210)

<a id="sym-1296256"></a>

## FNetGUIDCache::GetRemoteObjectIdFromNetworkGUID

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 303 · prototype

```
FRemoteObjectId FNetGUIDCache::GetRemoteObjectIdFromNetworkGUID(const FNetworkGUID NetGuid)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341211)

<a id="sym-1296257"></a>

## FNetGUIDCache::IsHistoryEnabled

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 332 · prototype

```
const bool FNetGUIDCache::IsHistoryEnabled()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341255)

<a id="sym-1296258"></a>

## FNetGUIDCache::FPendingAsyncLoadRequest::FPendingAsyncLoadRequest

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 341 · function

```
FNetGUIDCache::FPendingAsyncLoadRequest::FPendingAsyncLoadRequest(const FNetworkGUID InNetGUID,const double InRequestStartTime)
```

AST · строки 341–345

```
341 Инициализирует — : RequestStartTime(InRequestStartTime)
344 Вызывает NetGUIDs.Add(InNetGUID)
```

<a id="sym-1296259"></a>

## FNetGUIDCache::FPendingAsyncLoadRequest::Merge

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 347 · function

```
void FNetGUIDCache::FPendingAsyncLoadRequest::Merge(const FPendingAsyncLoadRequest & Other)
```

AST · строки 347–357

```
349 Перебор — for (FNetworkGUID OtherGUID : Other.NetGUIDs)
351   Вызывает NetGUIDs.AddUnique(OtherGUID)
354 Ветка препроцессора — #if CSV_PROFILER_STATS
355   Обновляет bWasRequestedByOwnerOrPawn операцией |= с Other.bWasRequestedByOwnerOrPawn
```

<a id="sym-1296260"></a>

## FNetGUIDCache::FPendingAsyncLoadRequest::Merge

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 359 · function

```
void FNetGUIDCache::FPendingAsyncLoadRequest::Merge(FNetworkGUID InNetGUID)
```

Передаёт управление NetGUIDs.AddUnique с аргументами InNetGUID. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает NetGUIDs.AddUnique(InNetGUID)
```

<a id="sym-1296261"></a>

## FNetGUIDCache::StartAsyncLoadingPackage

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 379 · prototype

```
void FNetGUIDCache::StartAsyncLoadingPackage(FNetGuidCacheObject & Object,const FNetworkGUID ObjectGUID,const bool bWasAlreadyAsyncLoading)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341231)

<a id="sym-1296262"></a>

## FNetGUIDCache::ValidateAsyncLoadingPackage

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 380 · prototype

```
void FNetGUIDCache::ValidateAsyncLoadingPackage(FNetGuidCacheObject & Object,const FNetworkGUID ObjectGUID)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341230)

<a id="sym-1296263"></a>

## FNetGUIDCache::UpdateQueuedBunchObjectReference

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 382 · prototype

```
void FNetGUIDCache::UpdateQueuedBunchObjectReference(const FNetworkGUID NetGUID,UObject * NewObject)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341271)

<a id="sym-1296264"></a>

## FNetGUIDCache::IsTrackingOwnerOrPawn

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 401 · prototype

```
bool FNetGUIDCache::IsTrackingOwnerOrPawn() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341275)

<a id="sym-1296265"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::FIsOwnerOrPawnHelper

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 408 · prototype

```
FNetGUIDCache::FIsOwnerOrPawnHelper::FIsOwnerOrPawnHelper(class FNetGUIDCache * const InGuidCache,const class AActor * InConnectionActor,const class AActor * ChannelActor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1296266"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::~FIsOwnerOrPawnHelper

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 415 · prototype

```
FNetGUIDCache::FIsOwnerOrPawnHelper::~FIsOwnerOrPawnHelper()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341277)

<a id="sym-1296267"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::IsOwnerOrPawn

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 417 · prototype

```
bool FNetGUIDCache::FIsOwnerOrPawnHelper::IsOwnerOrPawn() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341278)

<a id="sym-1296268"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::FIsOwnerOrPawnHelper

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 428 · prototype

```
FNetGUIDCache::FIsOwnerOrPawnHelper::FIsOwnerOrPawnHelper(const FIsOwnerOrPawnHelper &)
```

Явное объявление · строки 428–428

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1296269"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::FIsOwnerOrPawnHelper

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 429 · prototype

```
FNetGUIDCache::FIsOwnerOrPawnHelper::FIsOwnerOrPawnHelper(FIsOwnerOrPawnHelper &&)
```

Явное объявление · строки 429–429

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1296270"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::operator =

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 431 · prototype

```
FIsOwnerOrPawnHelper & FNetGUIDCache::FIsOwnerOrPawnHelper::operator =(const FIsOwnerOrPawnHelper &)
```

Явное объявление · строки 431–431

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1296271"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::operator =

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 432 · prototype

```
FIsOwnerOrPawnHelper & FNetGUIDCache::FIsOwnerOrPawnHelper::operator =(FIsOwnerOrPawnHelper &&)
```

Явное объявление · строки 432–432

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1296272"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::operator new

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 434 · prototype

```
void * FNetGUIDCache::FIsOwnerOrPawnHelper::operator new(size_t)
```

Явное объявление · строки 434–434

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1296273"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::operator new[]

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 435 · prototype

```
void * FNetGUIDCache::FIsOwnerOrPawnHelper::operator new[](size_t)
```

Явное объявление · строки 435–435

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1296274"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::operator delete

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 436 · prototype

```
void FNetGUIDCache::FIsOwnerOrPawnHelper::operator delete(void *)
```

Явное объявление · строки 436–436

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1296275"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::operator delete[]

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 437 · prototype

```
void FNetGUIDCache::FIsOwnerOrPawnHelper::operator delete[](void *)
```

Явное объявление · строки 437–437

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1296276"></a>

## FPackageMapAckState::Reset

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 453 · function

```
void FPackageMapAckState::Reset()
```

AST · строки 453–458

```
455 Вызывает NetGUIDAckStatus.Empty()
456 Вызывает NetFieldExportGroupPathAcked.Empty()
457 Вызывает NetFieldExportAcked.Empty()
```

<a id="sym-1296277"></a>

## FPackageMapAckState::CountBytes

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 460 · prototype

```
void FPackageMapAckState::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341261)

<a id="sym-1296278"></a>

## UPackageMapClient::UPackageMapClient

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 469 · prototype

```
UPackageMapClient::UPackageMapClient(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1342.md#sym-1341146)

<a id="sym-1296279"></a>

## UPackageMapClient::Initialize

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 471 · prototype

```
void UPackageMapClient::Initialize(UNetConnection * InConnection,TSharedPtr<FNetGUIDCache> InNetGUIDCache)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341147)

<a id="sym-1296280"></a>

## UPackageMapClient::~UPackageMapClient

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 473 · function

```
UPackageMapClient::~UPackageMapClient()
```

AST · строки 473–480

```
475 Если (CurrentExportBunch)
477   Операция — delete CurrentExportBunch
478   Записывает в CurrentExportBunch значение NULL
```

<a id="sym-1296281"></a>

## UPackageMapClient::SerializeObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 483 · prototype

```
bool UPackageMapClient::SerializeObject(FArchive & Ar,UClass * InClass,UObject * & Obj,FNetworkGUID * OutNetGUID=NULL)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341148)

Комментарий исходника

```
UPackageMap Interface
```

<a id="sym-1296282"></a>

## UPackageMapClient::SerializeNewActor

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 484 · prototype

```
bool UPackageMapClient::SerializeNewActor(FArchive & Ar,class UActorChannel * Channel,class AActor * & Actor)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341151)

<a id="sym-1296283"></a>

## UPackageMapClient::WriteObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 486 · prototype

```
bool UPackageMapClient::WriteObject(FArchive & Ar,UObject * InOuter,FNetworkGUID NetGUID,FString ObjName)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341149)

<a id="sym-1296284"></a>

## UPackageMapClient::IsUsingRemoteObjectReferences

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 487 · prototype

```
bool UPackageMapClient::IsUsingRemoteObjectReferences() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341150)

<a id="sym-1296285"></a>

## UPackageMapClient::NetGUIDHasBeenAckd

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 491 · prototype

```
bool UPackageMapClient::NetGUIDHasBeenAckd(FNetworkGUID NetGUID)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341192)

<a id="sym-1296286"></a>

## UPackageMapClient::ReceivedNak

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 493 · prototype

```
void UPackageMapClient::ReceivedNak(const int32 NakPacketId)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341191)

<a id="sym-1296287"></a>

## UPackageMapClient::ReceivedAck

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 494 · prototype

```
void UPackageMapClient::ReceivedAck(const int32 AckPacketId)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341190)

<a id="sym-1296288"></a>

## UPackageMapClient::NotifyBunchCommit

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 495 · prototype

```
void UPackageMapClient::NotifyBunchCommit(const int32 OutPacketId,const FOutBunch * OutBunch)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341189)

<a id="sym-1296289"></a>

## UPackageMapClient::GetNetGUIDStats

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 496 · prototype

```
void UPackageMapClient::GetNetGUIDStats(int32 & AckCount,int32 & UnAckCount,int32 & PendingCount)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341200)

<a id="sym-1296290"></a>

## UPackageMapClient::GetNetTokenResolveContext

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 497 · function

```
const UE::Net::FNetTokenResolveContext * UPackageMapClient::GetNetTokenResolveContext() const
```

Применяет унарный оператор & к NetTokenResolveContext и возвращает результат.

AST · строки 497–497

```
497 Возвращает &NetTokenResolveContext
```

<a id="sym-1296291"></a>

## UPackageMapClient::ReceiveNetGUIDBunch

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 499 · prototype

```
void UPackageMapClient::ReceiveNetGUIDBunch(FInBunch & InBunch)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341163)

<a id="sym-1296292"></a>

## UPackageMapClient::AppendExportBunches

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 502 · prototype

```
void UPackageMapClient::AppendExportBunches(TArray<FOutBunch * > & OutgoingBunches)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341178)

<a id="sym-1296293"></a>

## UPackageMapClient::GetAdditionalRequiredBunches

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 505 · prototype

```
TArray<FOutBunch * > UPackageMapClient::GetAdditionalRequiredBunches(const FOutBunch & OutgoingBunch,EChannelGetAdditionalRequiredBunchesFlags Flags)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341180)

Комментарий исходника

```
Get bunches to prepend to the OutgoingBunch. The required bunches usually contain exports or extension data.
```

<a id="sym-1296294"></a>

## UPackageMapClient::GetNumExportBunches

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 507 · prototype

```
int32 UPackageMapClient::GetNumExportBunches() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341183)

<a id="sym-1296295"></a>

## UPackageMapClient::AppendExportData

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 509 · prototype

```
void UPackageMapClient::AppendExportData(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341169)

<a id="sym-1296296"></a>

## UPackageMapClient::ReceiveExportData

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 510 · prototype

```
void UPackageMapClient::ReceiveExportData(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341170)

<a id="sym-1296297"></a>

## UPackageMapClient::HandleUnAssignedObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 514 · prototype

```
void UPackageMapClient::HandleUnAssignedObject(UObject * Obj)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341193)

<a id="sym-1296298"></a>

## UPackageMapClient::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 516 · prototype

```
void UPackageMapClient::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341201)

<a id="sym-1296299"></a>

## UPackageMapClient::NotifyStreamingLevelUnload

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 518 · prototype

```
void UPackageMapClient::NotifyStreamingLevelUnload(UObject * UnloadedLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341202)

<a id="sym-1296300"></a>

## UPackageMapClient::PrintExportBatch

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 520 · prototype

```
bool UPackageMapClient::PrintExportBatch()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341203)

<a id="sym-1296301"></a>

## UPackageMapClient::ResetTrackedSyncLoadedGuids

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 522 · function

```
void UPackageMapClient::ResetTrackedSyncLoadedGuids()
```

Передаёт управление TrackedSyncLoadedGUIDs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 522–522

```
522 Вызывает TrackedSyncLoadedGUIDs.Reset()
```

<a id="sym-1296302"></a>

## UPackageMapClient::ReportSyncLoadsForProperty

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 523 · prototype

```
void UPackageMapClient::ReportSyncLoadsForProperty(const FProperty * Property,const UObject * Object)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341195)

<a id="sym-1296303"></a>

## UPackageMapClient::LogDebugInfo

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 525 · prototype

```
void UPackageMapClient::LogDebugInfo(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341197)

<a id="sym-1296304"></a>

## UPackageMapClient::GetObjectFromNetGUID

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 526 · prototype

```
UObject * UPackageMapClient::GetObjectFromNetGUID(const FNetworkGUID & NetGUID,const bool bIgnoreMustBeMapped)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341204)

<a id="sym-1296305"></a>

## UPackageMapClient::GetNetGUIDFromObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 527 · prototype

```
FNetworkGUID UPackageMapClient::GetNetGUIDFromObject(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341205)

<a id="sym-1296306"></a>

## UPackageMapClient::IsGUIDBroken

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 528 · function

```
bool UPackageMapClient::IsGUIDBroken(const FNetworkGUID & NetGUID,const bool bMustBeRegistered) const
```

Возвращает результат GuidCache->IsGUIDBroken с аргументами  NetGUID, bMustBeRegistered . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–528

```
528 Возвращает GuidCache->IsGUIDBroken( NetGUID, bMustBeRegistered )
```

<a id="sym-1296307"></a>

## UPackageMapClient::IsGUIDPending

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 531 · prototype

```
bool UPackageMapClient::IsGUIDPending(const FNetworkGUID & NetGUID) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341206)

Комментарий исходника

```
Returns true if this guid is directly pending, or depends on another guid that is pending
```

<a id="sym-1296308"></a>

## UPackageMapClient::SetHasQueuedBunches

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 534 · prototype

```
void UPackageMapClient::SetHasQueuedBunches(const FNetworkGUID & NetGUID,bool bHasQueuedBunches)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341207)

Комментарий исходника

```
Set rather this actor is associated with a channel with queued bunches
```

<a id="sym-1296309"></a>

## UPackageMapClient::GetMustBeMappedGuidsInLastBunch

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 536 · function

```
TArray<FNetworkGUID> & UPackageMapClient::GetMustBeMappedGuidsInLastBunch()
```

Границы Ctags · строки 536–536

```
536 Возвращает MustBeMappedGuidsInLastBunch
```

<a id="sym-1296310"></a>

## UPackageMapClient::GetConnection

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 538 · function

```
class:UNetConnection * UPackageMapClient::GetConnection()
```

AST · строки 538–538

```
538 Возвращает Connection
```

<a id="sym-1296311"></a>

## UPackageMapClient::SyncPackageMapExportAckStatus

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 540 · prototype

```
void UPackageMapClient::SyncPackageMapExportAckStatus(const UPackageMapClient * Source)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341184)

<a id="sym-1296312"></a>

## UPackageMapClient::SavePackageMapExportAckStatus

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 542 · prototype

```
void UPackageMapClient::SavePackageMapExportAckStatus(FPackageMapAckState & OutState)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341185)

<a id="sym-1296313"></a>

## UPackageMapClient::RestorePackageMapExportAckStatus

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 543 · prototype

```
void UPackageMapClient::RestorePackageMapExportAckStatus(const FPackageMapAckState & InState)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341186)

<a id="sym-1296314"></a>

## UPackageMapClient::OverridePackageMapExportAckStatus

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 544 · prototype

```
void UPackageMapClient::OverridePackageMapExportAckStatus(FPackageMapAckState * NewState)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341187)

<a id="sym-1296315"></a>

## UPackageMapClient::ResetAckState

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 547 · prototype

```
void UPackageMapClient::ResetAckState()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341188)

Комментарий исходника

```
Resets the AckState and empties the PendingAckGuids, not meant to reset the OverrideAckState.
```

<a id="sym-1296316"></a>

## UPackageMapClient::GetNetFieldExportGroup

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 550 · prototype

```
TSharedPtr<FNetFieldExportGroup> UPackageMapClient::GetNetFieldExportGroup(const FString & PathName)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341164)

Комментарий исходника

```
Functions to help with exporting/importing net field info
```

<a id="sym-1296317"></a>

## UPackageMapClient::AddNetFieldExportGroup

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 551 · prototype

```
void UPackageMapClient::AddNetFieldExportGroup(const FString & PathName,TSharedPtr<FNetFieldExportGroup> NewNetFieldExportGroup)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341165)

<a id="sym-1296318"></a>

## UPackageMapClient::TrackNetFieldExport

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 552 · prototype

```
void UPackageMapClient::TrackNetFieldExport(FNetFieldExportGroup * NetFieldExportGroup,const int32 NetFieldExportHandle)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341166)

<a id="sym-1296319"></a>

## UPackageMapClient::GetNetFieldExportGroupChecked

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 553 · prototype

```
TSharedPtr<FNetFieldExportGroup> UPackageMapClient::GetNetFieldExportGroupChecked(const FString & PathName) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341167)

<a id="sym-1296320"></a>

## UPackageMapClient::SerializeNetFieldExportGroupMap

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 554 · prototype

```
void UPackageMapClient::SerializeNetFieldExportGroupMap(FArchive & Ar,bool bClearPendingExports=true)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341168)

<a id="sym-1296321"></a>

## UPackageMapClient::SerializeNetFieldExportDelta

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 555 · prototype

```
void UPackageMapClient::SerializeNetFieldExportDelta(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341171)

<a id="sym-1296322"></a>

## UPackageMapClient::CreateCustomExportsBunch

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 558 · prototype

```
FOutBunch * UPackageMapClient::CreateCustomExportsBunch(const FOutBunch & OutgoingBunch)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341181)

Комментарий исходника

```
This is called during the sending of a network bunch.  The returned bunch is prepended to the outgoing bunches and guaranteed to be processed upon receive (before ack)
```

<a id="sym-1296323"></a>

## UPackageMapClient::ReceiveCustomExportsBunch

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 561 · prototype

```
void UPackageMapClient::ReceiveCustomExportsBunch(FInBunch & InBunch)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341182)

Комментарий исходника

```
Receive a bunch that contains the data for Package Map Extensions
```

<a id="sym-1296324"></a>

## UPackageMapClient::ScopedIgnoreReceivedExportGUIDs

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 564 · function

```
TUniquePtr<TGuardValue<bool>> UPackageMapClient::ScopedIgnoreReceivedExportGUIDs()
```

AST · строки 564–567

```
566 Возвращает MakeUnique<TGuardValue<bool>>(bIgnoreReceivedExportGUIDs, true)
```

<a id="sym-1296325"></a>

## UPackageMapClient::Serialize

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 569 · prototype

```
void UPackageMapClient::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341208)

<a id="sym-1296326"></a>

## UPackageMapClient::GetFullNetGUIDPath

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 571 · function

```
FString UPackageMapClient::GetFullNetGUIDPath(const FNetworkGUID & NetGUID) const
```

AST · строки 571–581

```
573 Объявляет — FString FullGuidCachePath;
575 Если (const FNetGUIDCache * const GuidCacheLocal = GuidCache.Get())
577   Записывает в FullGuidCachePath значение GuidCacheLocal->FullNetGUIDPath(NetGUID)
580 Возвращает FullGuidCachePath
```

<a id="sym-1296327"></a>

## UPackageMapClient::AddUnmappedNetGUIDReference

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 583 · prototype

```
void UPackageMapClient::AddUnmappedNetGUIDReference(FNetworkGUID UnmappedGUID)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341212)

<a id="sym-1296328"></a>

## UPackageMapClient::RemoveUnmappedNetGUIDReference

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 584 · prototype

```
void UPackageMapClient::RemoveUnmappedNetGUIDReference(FNetworkGUID MappedGUID)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341213)

<a id="sym-1296329"></a>

## UPackageMapClient::IsNetGUIDAuthority

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 585 · prototype

```
bool UPackageMapClient::IsNetGUIDAuthority() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341199)

<a id="sym-1296330"></a>

## UPackageMapClient::AppendNetFieldExports

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 590 · prototype

```
void UPackageMapClient::AppendNetFieldExports(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341172)

Комментарий исходника

```
Functions to help with exporting/importing net field export info
```

<a id="sym-1296331"></a>

## UPackageMapClient::ReceiveNetFieldExports

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 591 · prototype

```
void UPackageMapClient::ReceiveNetFieldExports(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341175)

<a id="sym-1296332"></a>

## UPackageMapClient::AppendNetFieldExportsInternal

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 593 · prototype

```
void UPackageMapClient::AppendNetFieldExportsInternal(FArchive & Archive,const TSet<uint64> & InNetFieldExports,EAppendNetExportFlags Flags)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341173)

<a id="sym-1296333"></a>

## UPackageMapClient::AppendNetExportGUIDs

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 595 · prototype

```
void UPackageMapClient::AppendNetExportGUIDs(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341176)

<a id="sym-1296334"></a>

## UPackageMapClient::ReceiveNetExportGUIDs

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 596 · prototype

```
void UPackageMapClient::ReceiveNetExportGUIDs(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341177)

<a id="sym-1296335"></a>

## UPackageMapClient::ExportNetGUIDForReplay

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 598 · prototype

```
bool UPackageMapClient::ExportNetGUIDForReplay(FNetworkGUID &,UObject * Object,FString & PathName,UObject * ObjOuter)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341159)

<a id="sym-1296336"></a>

## UPackageMapClient::ExportNetGUID

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 599 · prototype

```
bool UPackageMapClient::ExportNetGUID(FNetworkGUID NetGUID,UObject * Object,FString PathName,UObject * ObjOuter)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341160)

<a id="sym-1296337"></a>

## UPackageMapClient::ExportNetGUIDHeader

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 600 · prototype

```
void UPackageMapClient::ExportNetGUIDHeader()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341162)

<a id="sym-1296338"></a>

## UPackageMapClient::InternalWriteObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 602 · prototype

```
void UPackageMapClient::InternalWriteObject(FArchive & Ar,FNetworkGUID NetGUID,UObject * Object,FString ObjectPathName,UObject * ObjectOuter)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341155)

<a id="sym-1296339"></a>

## UPackageMapClient::InternalLoadObject

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 603 · prototype

```
FNetworkGUID UPackageMapClient::InternalLoadObject(FArchive & Ar,UObject * & Object,const int32 InternalLoadObjectRecursionCount)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341157)

<a id="sym-1296340"></a>

## UPackageMapClient::ResolvePathAndAssignNetGUID

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 605 · prototype

```
UObject * UPackageMapClient::ResolvePathAndAssignNetGUID(const FNetworkGUID & NetGUID,const FString & PathName)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341158)

<a id="sym-1296341"></a>

## UPackageMapClient::ShouldSendFullPath

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 607 · prototype

```
bool UPackageMapClient::ShouldSendFullPath(const UObject * Object,const FNetworkGUID & NetGUID)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341194)

<a id="sym-1296342"></a>

## UPackageMapClient::ObjectLevelHasFinishedLoading

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 611 · prototype

```
bool UPackageMapClient::ObjectLevelHasFinishedLoading(UObject * Obj) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341198)

<a id="sym-1296343"></a>

## UPackageMapClient::ReceiveNetFieldExportsCompat

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 638 · prototype

```
void UPackageMapClient::ReceiveNetFieldExportsCompat(FInBunch & InBunch)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341174)

<a id="sym-1296344"></a>

## UPackageMapClient::ReportSyncLoadsForActorSpawn

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 641 · prototype

```
void UPackageMapClient::ReportSyncLoadsForActorSpawn(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341196)

Комментарий исходника

```
Used by SerializeNewActor to report sync loads with LogNetSyncLoads
```

<a id="sym-1296345"></a>

## UPackageMapClient::GetNumQueuedBunchNetGUIDs

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 647 · prototype

```
int32 UPackageMapClient::GetNumQueuedBunchNetGUIDs() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341262)

<a id="sym-1296346"></a>

## UPackageMapClient::ConsumeQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 648 · prototype

```
void UPackageMapClient::ConsumeQueuedActorDelinquencyAnalytics(FNetQueuedActorDelinquencyAnalytics & Out)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341266)

<a id="sym-1296347"></a>

## UPackageMapClient::GetQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 649 · prototype

```
const FNetQueuedActorDelinquencyAnalytics & UPackageMapClient::GetQueuedActorDelinquencyAnalytics() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341267)

<a id="sym-1296348"></a>

## UPackageMapClient::ResetQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/PackageMapClient.h, строка 650 · prototype

```
void UPackageMapClient::ResetQueuedActorDelinquencyAnalytics()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341268)

<a id="sym-1296349"></a>

## FPawnIteratorObject::operator ->

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 11 · function

```
APawn * FPawnIteratorObject::operator ->() const
```

AST · строки 11–11

```
11 Возвращает Pawn
```

<a id="sym-1296350"></a>

## FPawnIteratorObject::operator *

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 12 · function

```
APawn & FPawnIteratorObject::operator *() const
```

Границы Ctags · строки 12–12

```
12 Возвращает *Pawn
```

<a id="sym-1296351"></a>

## FPawnIteratorObject::Get

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 13 · function

```
APawn * FPawnIteratorObject::Get() const
```

AST · строки 13–13

```
13 Возвращает Pawn
```

<a id="sym-1296352"></a>

## FPawnIteratorObject::operator ==

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 15 · function

```
bool FPawnIteratorObject::operator ==(const UObject * Other) const
```

Результат определяет оператор == для левого операнда Pawn и правого операнда Other.

AST · строки 15–15

```
15 Возвращает Pawn == Other
```

<a id="sym-1296353"></a>

## FPawnIteratorObject::operator !=

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 16 · function

```
bool FPawnIteratorObject::operator !=(const UObject * Other) const
```

Результат определяет оператор != для левого операнда Pawn и правого операнда Other.

AST · строки 16–16

```
16 Возвращает Pawn != Other
```

<a id="sym-1296354"></a>

## FPawnIteratorObject::FPawnIteratorObject

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 19 · function

```
FPawnIteratorObject::FPawnIteratorObject()
```

AST · строки 19–22

```
20 Инициализирует — : Pawn(nullptr)
21 Пустое тело функции.
```

<a id="sym-1296355"></a>

## FPawnIteratorObject::FPawnIteratorObject

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 24 · function

```
FPawnIteratorObject::FPawnIteratorObject(APawn * InPawn)
```

AST · строки 24–27

```
25 Инициализирует — : Pawn(InPawn)
26 Пустое тело функции.
```

<a id="sym-1296356"></a>

## Cast

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 34 · function

```
T * Cast(const FPawnIteratorObject & Src)
```

AST · строки 34–34

```
34 Возвращает Cast<T>(Src.Get())
```

<a id="sym-1296357"></a>

## FConstPawnIterator::FConstPawnIterator

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 44 · prototype

```
FConstPawnIterator::FConstPawnIterator(UWorld * World)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360949)

<a id="sym-1296358"></a>

## FConstPawnIterator::~FConstPawnIterator

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 47 · prototype

```
FConstPawnIterator::~FConstPawnIterator()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360952)

<a id="sym-1296359"></a>

## FConstPawnIterator::FConstPawnIterator

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 49 · prototype

```
FConstPawnIterator::FConstPawnIterator(FConstPawnIterator &&)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360950)

<a id="sym-1296360"></a>

## FConstPawnIterator::operator =

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 50 · prototype

```
FConstPawnIterator & FConstPawnIterator::operator =(FConstPawnIterator &&)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360951)

<a id="sym-1296361"></a>

## FConstPawnIterator::operator bool

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 52 · prototype

```
FConstPawnIterator::operator bool() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360953)

<a id="sym-1296362"></a>

## FConstPawnIterator::operator *

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 53 · prototype

```
FPawnIteratorObject FConstPawnIterator::operator *() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360956)

<a id="sym-1296363"></a>

## FConstPawnIterator::operator ->

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 54 · prototype

```
TUniquePtr<FPawnIteratorObject> FConstPawnIterator::operator ->() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360957)

<a id="sym-1296364"></a>

## FConstPawnIterator::operator ++

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 56 · prototype

```
FConstPawnIterator & FConstPawnIterator::operator ++()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360954)

<a id="sym-1296365"></a>

## FConstPawnIterator::operator ++

Source/Runtime/Engine/Classes/Engine/PawnIterator.h, строка 57 · prototype

```
FConstPawnIterator & FConstPawnIterator::operator ++(int)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360955)

<a id="sym-1296366"></a>

## UPendingNetGame::GetDemoNetDriver

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 46 · function

```
UDemoNetDriver * UPendingNetGame::GetDemoNetDriver() const
```

AST · строки 46–46

```
46 Возвращает DemoNetDriver
```

<a id="sym-1296367"></a>

## UPendingNetGame::SetDemoNetDriver

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 49 · function

```
void UPendingNetGame::SetDemoNetDriver(UDemoNetDriver * const InDemoNetDriver)
```

Выполняет присваивание DemoNetDriver из InDemoNetDriver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в DemoNetDriver значение InDemoNetDriver
```

<a id="sym-1296368"></a>

## UPendingNetGame::FinalizeEncryptedConnection

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 58 · prototype

```
UE_API void UPendingNetGame::FinalizeEncryptedConnection(const FEncryptionKeyResponse & Response,TWeakObjectPtr<UNetConnection> WeakConnection)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343713)

Комментарий исходника

```
Setup the connection for encryption with a given key
All future packets are expected to be encrypted

@param Response response from the game containing its encryption key or an error message
@param WeakConnection the connection related to the encryption request
```

<a id="sym-1296369"></a>

## UPendingNetGame::SetEncryptionKey

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 66 · prototype

```
UE_API void UPendingNetGame::SetEncryptionKey(const FEncryptionKeyResponse & Response)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343714)

Комментарий исходника

```
Set the encryption key for the connection. This doesn't cause outgoing packets to be encrypted,
but it allows the connection to decrypt any incoming packets if needed.

@param Response response from the game containing its encryption key or an error message
```

<a id="sym-1296370"></a>

## UPendingNetGame::HasFailedTravel

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 68 · function

```
bool UPendingNetGame::HasFailedTravel() const
```

AST · строки 68–68

```
68 Возвращает bFailedTravel
```

<a id="sym-1296371"></a>

## UPendingNetGame::SetFailedTravel

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 69 · function

```
void UPendingNetGame::SetFailedTravel(bool bInFailedTravel)
```

Выполняет присваивание bFailedTravel из bInFailedTravel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в bFailedTravel значение bInFailedTravel
```

<a id="sym-1296372"></a>

## UPendingNetGame::Initialize

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 91 · prototype

```
UE_API void UPendingNetGame::Initialize(const FURL & InURL)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343698)

Комментарий исходника

```
Constructor.
```

<a id="sym-1296373"></a>

## UPendingNetGame::UPendingNetGame

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 94 · prototype

```
UE_API UPendingNetGame::UPendingNetGame(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1344.md#sym-1343699)

Комментарий исходника

```
Constructor.
```

<a id="sym-1296374"></a>

## UPendingNetGame::InitNetDriver

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 106 · prototype

```
UE_API void UPendingNetGame::InitNetDriver(UNetDriver * InNetDriver=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343700)

Комментарий исходника

```
Inititalize the NetDriver to be used for the server connection handshake.

If InNetDriver is null then a new NetDriver will be created in the world using the 
NAME_GameNetDriver driver definition.

If InNetDriver is not null then it's expected that the NetDriver passed in has only
been created and has not begun listening for connections or connecting to a remote
server.
```

<a id="sym-1296375"></a>

## UPendingNetGame::BeginHandshake

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 111 · prototype

```
UE_API void UPendingNetGame::BeginHandshake()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343703)

Комментарий исходника

```
Begin initial handshake if needed, or call SendInitialJoin.
```

<a id="sym-1296376"></a>

## UPendingNetGame::SendInitialJoin

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 116 · prototype

```
UE_API void UPendingNetGame::SendInitialJoin()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343704)

Комментарий исходника

```
Send the packet for triggering the initial join
```

<a id="sym-1296377"></a>

## UPendingNetGame::NotifyAcceptingConnection

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 119 · prototype

```
UE_API EAcceptConnection::Type UPendingNetGame::NotifyAcceptingConnection()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343709)

Комментарий исходника

```
~ Begin FNetworkNotify Interface.
```

<a id="sym-1296378"></a>

## UPendingNetGame::NotifyAcceptedConnection

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 120 · prototype

```
UE_API void UPendingNetGame::NotifyAcceptedConnection(class UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343710)

<a id="sym-1296379"></a>

## UPendingNetGame::NotifyAcceptingChannel

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 121 · prototype

```
UE_API bool UPendingNetGame::NotifyAcceptingChannel(class UChannel * Channel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343711)

<a id="sym-1296380"></a>

## UPendingNetGame::NotifyControlMessage

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 122 · prototype

```
UE_API void UPendingNetGame::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,class FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343712)

<a id="sym-1296381"></a>

## UPendingNetGame::Tick

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 126 · prototype

```
UE_API void UPendingNetGame::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343715)

Комментарий исходника

```
Update the pending level's status.
```

<a id="sym-1296382"></a>

## UPendingNetGame::GetNetDriver

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 129 · function

```
UNetDriver * UPendingNetGame::GetNetDriver()
```

AST · строки 129–129

```
129 Возвращает NetDriver
```

<a id="sym-1296383"></a>

## UPendingNetGame::SendJoin

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 132 · prototype

```
UE_API void UPendingNetGame::SendJoin()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343716)

Комментарий исходника

```
Send JOIN to other end
```

<a id="sym-1296384"></a>

## UPendingNetGame::SendJoinWithFlags

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 135 · prototype

```
UE_API void UPendingNetGame::SendJoinWithFlags(UE::Net::EJoinFlags Flags)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343717)

Комментарий исходника

```
Send Join to the server with optional flags
```

<a id="sym-1296385"></a>

## UPendingNetGame::Serialize

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 138 · prototype

```
UE_API void UPendingNetGame::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343705)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1296386"></a>

## UPendingNetGame::FinishDestroy

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 140 · prototype

```
UE_API void UPendingNetGame::FinishDestroy()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343702)

<a id="sym-1296387"></a>

## UPendingNetGame::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 142 · prototype

```
UE_API void UPendingNetGame::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343706)

<a id="sym-1296388"></a>

## UPendingNetGame::InitPeerListen

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 147 · prototype

```
UE_API void UPendingNetGame::InitPeerListen()
```

Комментарий исходника

```
Create the peer net driver and a socket to listen for new client peer connections.
```

<a id="sym-1296389"></a>

## UPendingNetGame::LoadMapCompleted

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 150 · prototype

```
UE_API bool UPendingNetGame::LoadMapCompleted(UEngine * Engine,FWorldContext & Context,bool bLoadedMapSuccessfully,const FString & LoadMapError)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343707)

Комментарий исходника

```
Called by the engine after it calls LoadMap for this PendingNetGame.
```

<a id="sym-1296390"></a>

## UPendingNetGame::TravelCompleted

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 153 · prototype

```
UE_API void UPendingNetGame::TravelCompleted(UEngine * Engine,FWorldContext & Context)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343708)

Комментарий исходника

```
Called by the engine after loadmapCompleted and the GameInstance has finished delaying
```

<a id="sym-1296391"></a>

## UPendingNetGame::GetFirstGamePlayer

Source/Runtime/Engine/Classes/Engine/PendingNetGame.h, строка 157 · prototype

```
UE_API class ULocalPlayer * UPendingNetGame::GetFirstGamePlayer()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343718)

<a id="sym-1296392"></a>

## APlanarReflection::PostLoad

Source/Runtime/Engine/Classes/Engine/PlanarReflection.h, строка 36 · prototype

```
void APlanarReflection::PostLoad()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322068)

<a id="sym-1296393"></a>

## APlanarReflection::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/PlanarReflection.h, строка 40 · prototype

```
void APlanarReflection::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322070)

<a id="sym-1296394"></a>

## APlanarReflection::OnInterpToggle

Source/Runtime/Engine/Classes/Engine/PlanarReflection.h, строка 45 · prototype

```
void APlanarReflection::OnInterpToggle(bool bEnable)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322069)

<a id="sym-1296395"></a>

## APlanarReflection::GetPlanarReflectionComponent

Source/Runtime/Engine/Classes/Engine/PlanarReflection.h, строка 48 · function

```
class:UPlanarReflectionComponent * APlanarReflection::GetPlanarReflectionComponent() const
```

AST · строки 48–51

```
50 Возвращает PlanarReflectionComponent
```

<a id="sym-1296396"></a>

## APlanarReflection::GetSpriteComponent

Source/Runtime/Engine/Classes/Engine/PlanarReflection.h, строка 55 · function

```
UBillboardComponent * APlanarReflection::GetSpriteComponent() const
```

AST · строки 55–55

```
55 Возвращает SpriteComponent
```

<a id="sym-1296397"></a>

## APlaneReflectionCapture::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/PlaneReflectionCapture.h, строка 23 · prototype

```
void APlaneReflectionCapture::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321909)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1296398"></a>

## FPlatformInterfaceData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 42 · prototype

```
FPlatformInterfaceData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296399"></a>

## FPlatformInterfaceData::FPlatformInterfaceData

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 66 · function

```
FPlatformInterfaceData::FPlatformInterfaceData()
```

AST · строки 66–72

```
67 Инициализирует — : Type(0) , IntValue(0) , FloatValue(0) , ObjectValue(NULL)
71 Пустое тело функции.
```

<a id="sym-1296400"></a>

## FPlatformInterfaceDelegateResult::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 80 · prototype

```
FPlatformInterfaceDelegateResult::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296401"></a>

## FPlatformInterfaceDelegateResult::FPlatformInterfaceDelegateResult

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 91 · function

```
FPlatformInterfaceDelegateResult::FPlatformInterfaceDelegateResult()
```

AST · строки 91–94

```
92 Инициализирует — : bSuccessful(false)
93 Пустое тело функции.
```

<a id="sym-1296402"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 99 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FPlatformInterfaceDelegate,const struct FPlatformInterfaceDelegateResult &,Result)
```

Явное объявление · строки 99–99

```
Объявляет одноадресный делегат. Аргументы объявления — (FPlatformInterfaceDelegate,const struct FPlatformInterfaceDelegateResult &,Result). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1296403"></a>

## FDelegateArray::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 108 · prototype

```
FDelegateArray::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296404"></a>

## UPlatformInterfaceBase::GetCloudStorageInterfaceSingleton

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 129 · prototype

```
class:UCloudStorageBase * UPlatformInterfaceBase::GetCloudStorageInterfaceSingleton()
```

Комментарий исходника

```
@todo document
```

<a id="sym-1296405"></a>

## UPlatformInterfaceBase::GetInGameAdManagerSingleton

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 132 · prototype

```
class:UInGameAdManager * UPlatformInterfaceBase::GetInGameAdManagerSingleton()
```

Комментарий исходника

```
@todo document
```

<a id="sym-1296406"></a>

## UPlatformInterfaceBase::GetMicroTransactionInterfaceSingleton

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 135 · prototype

```
class:UMicroTransactionBase * UPlatformInterfaceBase::GetMicroTransactionInterfaceSingleton()
```

Комментарий исходника

```
@todo document
```

<a id="sym-1296407"></a>

## UPlatformInterfaceBase::GetTwitterIntegrationSingleton

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 138 · prototype

```
class:UTwitterIntegrationBase * UPlatformInterfaceBase::GetTwitterIntegrationSingleton()
```

Комментарий исходника

```
@todo document
```

<a id="sym-1296408"></a>

## UPlatformInterfaceBase::StaticExec

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 145 · prototype

```
bool UPlatformInterfaceBase::StaticExec(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349531)

Комментарий исходника

```
Check for certain exec commands that map to the various subclasses (it will only
get/create the singleton if the first bit of the exec command matches a one of 
the special strings, like "ad" for ad manager)
```

<a id="sym-1296409"></a>

## UPlatformInterfaceBase::HasDelegates

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 156 · prototype

```
bool UPlatformInterfaceBase::HasDelegates(int32 DelegateType)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349529)

Комментарий исходника

```
Determines if there are any delegates of the given type on this platform interface object.
This is useful to skip a bunch of FPlatformInterfaceDelegateResult if there is no
one even listening!

@param DelegateType The type of delegate to look up delegates for

@return true if there are any delegates set of the given type
```

<a id="sym-1296410"></a>

## UPlatformInterfaceBase::CallDelegates

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 164 · prototype

```
void UPlatformInterfaceBase::CallDelegates(int32 DelegateType,FPlatformInterfaceDelegateResult & Result)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349530)

Комментарий исходника

```
Call all the delegates currently set for the given delegate type with the given data

@param DelegateType Which set of delegates to call (this is defined in the subclass of PlatformInterfaceBase)
@param Result Data to pass to each delegate
```

<a id="sym-1296411"></a>

## UPlatformInterfaceBase::GetCloudStorageInterface

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 167 · prototype

```
class:UCloudStorageBase * UPlatformInterfaceBase::GetCloudStorageInterface()
```

Комментарий исходника

```
@return the CloudStorage singleton object
```

<a id="sym-1296412"></a>

## UPlatformInterfaceBase::GetInGameAdManager

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 171 · prototype

```
class:UInGameAdManager * UPlatformInterfaceBase::GetInGameAdManager()
```

Комментарий исходника

```
@return the AdManager singleton object
```

<a id="sym-1296413"></a>

## UPlatformInterfaceBase::GetMicroTransactionInterface

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 175 · prototype

```
class:UMicroTransactionBase * UPlatformInterfaceBase::GetMicroTransactionInterface()
```

Комментарий исходника

```
@return the MicroTransaction singleton object
```

<a id="sym-1296414"></a>

## UPlatformInterfaceBase::GetTwitterIntegration

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 179 · prototype

```
class:UTwitterIntegrationBase * UPlatformInterfaceBase::GetTwitterIntegration()
```

Комментарий исходника

```
@return the Twitter singleton object
```

<a id="sym-1296415"></a>

## UPlatformInterfaceBase::AddDelegate

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 187 · prototype

```
void UPlatformInterfaceBase::AddDelegate(int32 DelegateType,FPlatformInterfaceDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349532)

Комментарий исходника

```
Adds a typed delegate (the value of the type is subclass dependent, make an enum per subclass)

@param InDelegate the delegate to use for notifications
```

<a id="sym-1296416"></a>

## UPlatformInterfaceBase::ClearDelegate

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceBase.h, строка 195 · prototype

```
void UPlatformInterfaceBase::ClearDelegate(int32 DelegateType,FPlatformInterfaceDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349533)

Комментарий исходника

```
Removes a delegate from the list of listeners

@param InDelegate the delegate to use for notifications
```

<a id="sym-1296417"></a>

## UPlatformInterfaceWebResponse::GetNumHeaders

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceWebResponse.h, строка 45 · prototype

```
int32 UPlatformInterfaceWebResponse::GetNumHeaders()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349566)

Комментарий исходника

```
@return the number of header/value pairs
```

<a id="sym-1296418"></a>

## UPlatformInterfaceWebResponse::GetHeader

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceWebResponse.h, строка 49 · prototype

```
void UPlatformInterfaceWebResponse::GetHeader(int32 HeaderIndex,FString & Header,FString & Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349567)

Комментарий исходника

```
Retrieve the header and value for the given index of header/value pair
```

<a id="sym-1296419"></a>

## UPlatformInterfaceWebResponse::GetHeaderValue

Source/Runtime/Engine/Classes/Engine/PlatformInterfaceWebResponse.h, строка 53 · prototype

```
FString UPlatformInterfaceWebResponse::GetHeaderValue(const FString & HeaderName)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349568)

Комментарий исходника

```
@return the value for the given header (or "" if no matching header)
```

<a id="sym-1296420"></a>

## UPlayer::Exec

Source/Runtime/Engine/Classes/Engine/Player.h, строка 41 · prototype

```
bool UPlayer::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346257)

<a id="sym-1296421"></a>

## UPlayer::SwitchController

Source/Runtime/Engine/Classes/Engine/Player.h, строка 50 · prototype

```
void UPlayer::SwitchController(class APlayerController * PC)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346258)

Комментарий исходника

```
Dynamically assign Controller to Player and set viewport.

@param    PC - new player controller to assign to player
```

<a id="sym-1296422"></a>

## UPlayer::ConsoleCommand

Source/Runtime/Engine/Classes/Engine/Player.h, строка 58 · prototype

```
FString UPlayer::ConsoleCommand(const FString & Cmd,bool bWriteToLog=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346255)

Комментарий исходника

```
Executes the Exec() command

@param Command command to execute (string of commands optionally separated by a | (pipe))
@param bWriteToLog write out to the log
```

<a id="sym-1296423"></a>

## UPlayer::GetPlayerController

Source/Runtime/Engine/Classes/Engine/Player.h, строка 67 · prototype

```
APlayerController * UPlayer::GetPlayerController(const UWorld * const InWorld) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346256)

Комментарий исходника

```
Gets the player controller in the given world for this player.

@param InWorld The world in which to search for player controllers.

@return The controller associated with this player in InWorld, if one exists.
```

<a id="sym-1296424"></a>

## UPlayer::ReceivedPlayerController

Source/Runtime/Engine/Classes/Engine/Player.h, строка 72 · prototype

```
void UPlayer::ReceivedPlayerController(APlayerController * NewController)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346259)

Комментарий исходника

```
Called when this player has had it's outer Player Controller set for remote net connections
```

<a id="sym-1296425"></a>

## APointLight::SetRadius

Source/Runtime/Engine/Classes/Engine/PointLight.h, строка 20 · prototype

```
void APointLight::SetRadius(float NewRadius)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332201)

Комментарий исходника

```
BEGIN DEPRECATED (use component functions now in level script)
```

<a id="sym-1296426"></a>

## APointLight::SetLightFalloffExponent

Source/Runtime/Engine/Classes/Engine/PointLight.h, строка 22 · prototype

```
void APointLight::SetLightFalloffExponent(float NewLightFalloffExponent)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332202)

<a id="sym-1296427"></a>

## APointLight::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/PointLight.h, строка 27 · prototype

```
void APointLight::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332203)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1296428"></a>

## APointLight::LoadedFromAnotherClass

Source/Runtime/Engine/Classes/Engine/PointLight.h, строка 33 · prototype

```
void APointLight::LoadedFromAnotherClass(const FName & OldClassName)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332195)

<a id="sym-1296429"></a>

## FPoly::FPoly

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 66 · prototype

```
FPoly::FPoly()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346837)

Комментарий исходника

```
Constructor, initializing all member variables.
```

<a id="sym-1296430"></a>

## FPoly::Init

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 72 · prototype

```
void FPoly::Init()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346838)

Комментарий исходника

```
Initialize everything in an  editor polygon structure to defaults.
Changes to these default values should also be mirrored to UPolysExporterT3D::ExportText(...).
```

<a id="sym-1296431"></a>

## FPoly::Reverse

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 77 · prototype

```
void FPoly::Reverse()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346839)

Комментарий исходника

```
Reverse an FPoly by reversing the normal and reversing the order of its vertices.
```

<a id="sym-1296432"></a>

## FPoly::Transform

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 82 · prototype

```
void FPoly::Transform(const FVector3f & PostAdd)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346846)

Комментарий исходника

```
Transform an editor polygon with a post-transformation addition.
```

<a id="sym-1296433"></a>

## FPoly::Rotate

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 87 · prototype

```
void FPoly::Rotate(const FRotator3f & Rotation)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346847)

Комментарий исходника

```
Rotate an editor polygon.
```

<a id="sym-1296434"></a>

## FPoly::Scale

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 92 · prototype

```
void FPoly::Scale(const FVector3f & Scale)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346848)

Комментарий исходника

```
Scale an editor polygon.
```

<a id="sym-1296435"></a>

## FPoly::Fix

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 98 · prototype

```
int32 FPoly::Fix()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346840)

Комментарий исходника

```
Fix up an editor poly by deleting vertices that are identical.  Sets
vertex count to zero if it collapses.  Returns number of vertices, 0 or >=3.
```

<a id="sym-1296436"></a>

## FPoly::CalcNormal

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 105 · prototype

```
int32 FPoly::CalcNormal(bool bSilent=0)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346845)

Комментарий исходника

```
Compute normal of an FPoly.  Works even if FPoly has 180-degree-angled sides (which
are often created during T-joint elimination).  Returns nonzero result (plus sets
normal vector to zero) if a problem occurs.
```

<a id="sym-1296437"></a>

## FPoly::SplitWithPlane

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 110 · prototype

```
int32 FPoly::SplitWithPlane(const FVector3f & InBase,const FVector3f & InNormal,FPoly * FrontPoly,FPoly * BackPoly,int32 VeryPrecise) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346842)

Комментарий исходника

```
Split with plane. Meant to be numerically stable.
```

<a id="sym-1296438"></a>

## FPoly::SplitWithNode

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 113 · prototype

```
int32 FPoly::SplitWithNode(const UModel * Model,int32 iNode,FPoly * FrontPoly,FPoly * BackPoly,int32 VeryPrecise) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346843)

Комментарий исходника

```
Split with a Bsp node.
```

<a id="sym-1296439"></a>

## FPoly::SplitWithPlaneFast

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 119 · prototype

```
int32 FPoly::SplitWithPlaneFast(const FPlane & Plane,FPoly * FrontPoly,FPoly * BackPoly) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346844)

Комментарий исходника

```
Split with plane quickly for in-game geometry operations.
Results are always valid. May return sliver polys.
```

<a id="sym-1296440"></a>

## FPoly::Split

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 122 · prototype

```
int32 FPoly::Split(const FVector3f & InNormal,const FVector3f & InBase)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346862)

Комментарий исходника

```
Split a poly and keep only the front half. Returns number of vertices, 0 if clipped away.
```

<a id="sym-1296441"></a>

## FPoly::RemoveColinears

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 125 · prototype

```
int32 FPoly::RemoveColinears()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346849)

Комментарий исходника

```
Remove colinear vertices and check convexity.  Returns 1 if convex, 0 if nonconvex or collapsed.
```

<a id="sym-1296442"></a>

## FPoly::Faces

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 132 · prototype

```
int32 FPoly::Faces(const FPoly & Test) const
```

Комментарий исходника

```
Return whether this poly and Test are facing each other.
The polys are facing if they are noncoplanar, one or more of Test's points is in 
front of this poly, and one or more of this poly's points are behind Test.
```

<a id="sym-1296443"></a>

## FPoly::Area

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 135 · prototype

```
float FPoly::Area()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346841)

Комментарий исходника

```
Computes the 2D area of the polygon.  Returns zero if the polygon has less than three verices.
```

<a id="sym-1296444"></a>

## FPoly::DoesLineIntersect

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 141 · prototype

```
bool FPoly::DoesLineIntersect(FVector Start,FVector End,FVector * Intersect=NULL)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346850)

Комментарий исходника

```
Checks to see if the specified line intersects this poly or not.  If "Intersect" is
a valid pointer, it is filled in with the intersection point.
```

<a id="sym-1296445"></a>

## FPoly::OnPoly

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 149 · prototype

```
bool FPoly::OnPoly(FVector InVtx)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346851)

Комментарий исходника

```
Checks to see if the specified vertex is on this poly.  Assumes the vertex is on the same
plane as the poly and that the poly is convex.

This can be combined with FMath::LinePlaneIntersection to perform a line-fpoly intersection test.
```

<a id="sym-1296446"></a>

## FPoly::OnPlane

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 152 · prototype

```
bool FPoly::OnPlane(FVector InVtx)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346861)

Комментарий исходника

```
Checks to see if the specified vertex lies on this polygons plane.
```

<a id="sym-1296447"></a>

## FPoly::InsertVertex

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 155 · prototype

```
void FPoly::InsertVertex(int32 InPos,FVector InVtx)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346852)

Комментарий исходника

```
Inserts a vertex into the poly at a specific position.
```

<a id="sym-1296448"></a>

## FPoly::RemoveVertex

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 158 · prototype

```
void FPoly::RemoveVertex(FVector InVtx)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346853)

Комментарий исходника

```
Removes a vertex from the polygons list of vertices
```

<a id="sym-1296449"></a>

## FPoly::IsCoplanar

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 161 · prototype

```
bool FPoly::IsCoplanar()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346854)

Комментарий исходника

```
Checks to see if all the vertices on a polygon are coplanar.
```

<a id="sym-1296450"></a>

## FPoly::IsConvex

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 168 · prototype

```
bool FPoly::IsConvex()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346855)

Комментарий исходника

```
Checks to see if this polygon is a convex shape.

@return	true if this polygon is convex.
```

<a id="sym-1296451"></a>

## FPoly::Triangulate

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 178 · prototype

```
int32 FPoly::Triangulate(ABrush * InOwnerBrush,TArray<FPoly> & OutTriangles)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346856)

Комментарий исходника

```
Breaks down this polygon into triangles.  The triangles are then returned to the caller in an array.

@param	InOwnerBrush	The brush that owns this polygon.
@param	OutTriangles	An array to store the resulting triangles in.

@return	The number of triangles created
```

<a id="sym-1296452"></a>

## FPoly::GetVertexIndex

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 187 · prototype

```
int32 FPoly::GetVertexIndex(FVector3f & InVtx)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346857)

Комментарий исходника

```
Finds the index of the specific vertex.

@param	InVtx	The vertex to find the index of

@return	The index of the vertex, if found.  Otherwise INDEX_NONE.
```

<a id="sym-1296453"></a>

## FPoly::GetMidPoint

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 190 · prototype

```
FVector FPoly::GetMidPoint()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346858)

Комментарий исходника

```
Computes the mid point of the polygon (in local space).
```

<a id="sym-1296454"></a>

## FPoly::BuildInfiniteFPoly

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 202 · prototype

```
FPoly FPoly::BuildInfiniteFPoly(const FPlane & InPlane)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346859)

Комментарий исходника

```
Builds a huge poly aligned with the specified plane.  This poly is
carved up by the calling routine and used as a capping poly following a clip operation.

@param	InPlane			The plane to lay the polygon on.
@param	InCutPlanes		The planes to split the poly with.
@param	InOwnerBrush	The brush that owns the polygons.

@return	The resulting polygon
```

<a id="sym-1296455"></a>

## FPoly::BuildAndCutInfiniteFPoly

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 206 · prototype

```
FPoly FPoly::BuildAndCutInfiniteFPoly(const FPlane & InPlane,const TArray<FPlane> & InCutPlanes,ABrush * InOwnerBrush)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346860)

<a id="sym-1296456"></a>

## FPoly::Finalize

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 212 · prototype

```
int32 FPoly::Finalize(ABrush * InOwner,int32 NoError)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346863)

Комментарий исходника

```
Compute all remaining polygon parameters (normal, etc) that are blank.
Returns 0 if ok, nonzero if problem.
```

<a id="sym-1296457"></a>

## FPoly::OptimizeIntoConvexPolys

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 221 · prototype

```
void FPoly::OptimizeIntoConvexPolys(ABrush * InOwnerBrush,ArrayType & InPolygons)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346864)

Комментарий исходника

```
Optimizes a set of polygons into a smaller set of convex polygons.

@param	InOwnerBrush	The brush that owns the polygons.
@param	InPolygons		An array of FPolys that will be replaced with a new set of polygons that are merged together as much as possible.
```

<a id="sym-1296458"></a>

## FPoly::GetOutsideWindings

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 234 · function

```
void FPoly::GetOutsideWindings(ABrush * InOwnerBrush,ArrayType & InPolygons,TArray<TArray<FVector3f>> & InWindings)
```

AST · строки 234–376

```
236 Вызывает InWindings.Empty()
237 Объявляет — FVector3f SaveNormal(0);
241 Объявляет — TArray<FPoly> Triangles;
243 Цикл — for( int32 p = 0 ; p < InPolygons.Num() ; ++p )
245   Объявляет — FPoly* Poly = &InPolygons[p];
247   Записывает в SaveNormal значение Poly->Normal
249   Объявляет — TArray<FPoly> Polys;
250   Вызывает Poly->Triangulate( InOwnerBrush, Polys )
252   Вызывает Triangles.Append( Polys )
257 Объявляет — TArray<FEdge> EdgePool;
259 Цикл — for( int32 p = 0 ; p < Triangles.Num() ; ++p )
261   Объявляет — FPoly* Poly = &Triangles[p];
265   Цикл — for( int32 v = 0 ; v < Poly->Vertices.Num() ; ++v )
267     Объявляет — const FVector3f vtx0 = Poly->Vertices[v];
268     Объявляет — const FVector3f vtx1 = Poly->Vertices[ (v+1) % Poly->Vertices.Num() ];
270     Объявляет — FEdge Edge( (FVector)vtx0, (FVector)vtx1 );
272     Объявляет — int32 idx;
273     Если ( EdgePool.Find( Edge, idx ) )
275       Операция — EdgePool[idx].Count++
277     Иначе
279       Записывает в Edge.Count значение 1
280       Вызывает EdgePool.AddUnique( Edge )
287 Цикл — for( int32 e = 0 ; e < EdgePool.Num() ; ++e )
289   Объявляет — const FEdge* Edge = &EdgePool[e];
291   Если ( Edge->Count > 1 )
293     Вызывает EdgePool.RemoveAt( e )
294     Записывает в e значение -1
300 Цикл с условием — while( EdgePool.Num() )
302   Объявляет — TArray<FEdge> OrderedEdges;
304   Объявляет — FEdge Edge0 = EdgePool[0];
306   Вызывает OrderedEdges.Add( Edge0 )
308   Цикл — for( int32 e = 1 ; e < EdgePool.Num() ; ++e )
310     Объявляет — FEdge Edge1 = EdgePool[e];
312     Если ( Edge0.Vertex[1].Equals( Edge1.Vertex[0] ) )
316       Вызывает OrderedEdges.Add( Edge1 )
317       Записывает в Edge0 значение Edge1
318       Вызывает EdgePool.RemoveAt( e )
319       Записывает в e значение -1
321     Иначе
321       Если ( Edge0.Vertex[1].Equals( Edge1.Vertex[1] ) )
325         Вызывает Exchange( Edge1.Vertex[0], Edge1.Vertex[1] )
327         Вызывает OrderedEdges.Add( Edge1 )
328         Записывает в Edge0 значение Edge1
329         Вызывает EdgePool.RemoveAt( e )
330         Записывает в e значение -1
337   Если ( OrderedEdges.Num() > 2 )
339     Объявляет — FPoly TestPoly;
340     Вызывает TestPoly.Init()
342     Вызывает TestPoly.Vertices.Add( (FVector3f)OrderedEdges[0].Vertex[0] )
343     Вызывает TestPoly.Vertices.Add( (FVector3f)OrderedEdges[1].Vertex[0] )
344     Вызывает TestPoly.Vertices.Add( (FVector3f)OrderedEdges[2].Vertex[0] )
346     Если ( TestPoly.Finalize( InOwnerBrush, 1 ) == 0 )
348       Если ( TestPoly.Normal.Equals( SaveNormal ) == false )
350         Объявляет — TArray<FEdge> SavedEdges = OrderedEdges;
351         Вызывает OrderedEdges.Empty()
353         Цикл — for( int32 e = SavedEdges.Num() - 1 ; e > -1 ; --e )
355           Объявляет — FEdge* Edge = &SavedEdges[e];
357           Вызывает Exchange( Edge->Vertex[0], Edge->Vertex[1] )
358           Вызывает OrderedEdges.Add( *Edge )
366   Объявляет — TArray<FVector3f> WindingVerts;
367   Цикл — for( int32 e = 0 ; e < OrderedEdges.Num() ; ++e )
369     Объявляет — FEdge* Edge = &OrderedEdges[e];
371     Вызывает WindingVerts.Add( (FVector3f)Edge->Vertex[0] )
374   Вызывает InWindings.Add( WindingVerts )
```

<a id="sym-1296459"></a>

## FPoly::IsBackfaced

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 383 · function

```
int32 FPoly::IsBackfaced(const FVector3f & Point) const
```

AST · строки 383–384

```
384 Возвращает ((Point-Base) | Normal) < 0.f
```

<a id="sym-1296460"></a>

## FPoly::IsCoplanar

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 385 · function

```
int32 FPoly::IsCoplanar(const FPoly & Test) const
```

AST · строки 385–386

```
386 Возвращает FMath::Abs((Base - Test.Base)|Normal)<0.01f && FMath::Abs(Normal|Test.Normal)>0.9999f
```

<a id="sym-1296461"></a>

## operator ==

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 388 · function

```
bool operator ==(const FPoly & A,const FPoly & B)
```

AST · строки 388–404

```
390 Если (A.Vertices.Num() != B.Vertices.Num())
392   Возвращает false
395 Цикл — for(int32 VertexIndex = 0;VertexIndex < A.Vertices.Num();VertexIndex++)
397   Если (A.Vertices[VertexIndex] != B.Vertices[VertexIndex])
399     Возвращает false
403 Возвращает true
```

<a id="sym-1296462"></a>

## operator !=

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 405 · function

```
bool operator !=(const FPoly & A,const FPoly & B)
```

AST · строки 405–408

```
407 Возвращает !(A == B)
```

<a id="sym-1296463"></a>

## UPolys::UPolys

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 419 · function

```
UPolys::UPolys(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 419–422

```
420 Инициализирует — : UObject(ObjectInitializer) , Element( )
422 Пустое тело функции.
```

<a id="sym-1296464"></a>

## UPolys::UPolys

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 425 · function

```
UPolys::UPolys(FVTableHelper & Helper)
```

AST · строки 425–428

```
426 Инициализирует — : Super(Helper) , Element()
428 Пустое тело функции.
```

<a id="sym-1296465"></a>

## UPolys::Modify

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 432 · prototype

```
bool UPolys::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346868)

<a id="sym-1296466"></a>

## UPolys::Serialize

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 434 · prototype

```
void UPolys::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346870)

<a id="sym-1296467"></a>

## UPolys::IsAsset

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 435 · function

```
bool UPolys::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 435–435

```
435 Возвращает false
```

<a id="sym-1296468"></a>

## UPolys::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/Polys.h, строка 436 · prototype

```
void UPolys::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346869)

<a id="sym-1296469"></a>

## PoseWatchUtil::GetChildrenPoseWatchOf

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 19 · prototype

```
TSet<UPoseWatch * > PoseWatchUtil::GetChildrenPoseWatchOf(const UPoseWatchFolder * Folder,const UAnimBlueprint * AnimBlueprint)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326648)

Комментарий исходника

```
Gets all pose watches that are parented to Folder, if Folder is nullptr then gets orphans
```

<a id="sym-1296470"></a>

## PoseWatchUtil::GetChildrenPoseWatchFoldersOf

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 22 · prototype

```
TSet<UPoseWatchFolder * > PoseWatchUtil::GetChildrenPoseWatchFoldersOf(const UPoseWatchFolder * Folder,const UAnimBlueprint * AnimBlueprint)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326649)

Комментарий исходника

```
Gets all pose watches folders that are parented to Folder, if Folder is nullptr then gets orphans
```

<a id="sym-1296471"></a>

## PoseWatchUtil::ChoosePoseWatchColor

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 25 · prototype

```
FColor PoseWatchUtil::ChoosePoseWatchColor()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326651)

Комментарий исходника

```
Returns a new random color
```

<a id="sym-1296472"></a>

## PoseWatchUtil::FindUniqueNameInParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 27 · prototype

```
FText PoseWatchUtil::FindUniqueNameInParent(TParent * InParent,const TItem * InItem)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326650)

<a id="sym-1296473"></a>

## UPoseWatchFolder::GetPath

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 39 · prototype

```
const FText UPoseWatchFolder::GetPath() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326653)

Комментарий исходника

```
Returns the slash delimited path of this folder (e.g. MyFolder/MyNestedFolder/MyPoseWatch)
```

<a id="sym-1296474"></a>

## UPoseWatchFolder::GetDefaultLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 42 · prototype

```
FText UPoseWatchFolder::GetDefaultLabel() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326654)

Комментарий исходника

```
The default name given to all new folders
```

<a id="sym-1296475"></a>

## UPoseWatchFolder::GetLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 45 · prototype

```
FText UPoseWatchFolder::GetLabel() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326655)

Комментарий исходника

```
Returns the display label assigned to this pose watch folder
```

<a id="sym-1296476"></a>

## UPoseWatchFolder::GetIsVisible

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 48 · prototype

```
bool UPoseWatchFolder::GetIsVisible() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326656)

Комментарий исходника

```
Returns the visibility of this pose watch folder
```

<a id="sym-1296477"></a>

## UPoseWatchFolder::GetParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 51 · prototype

```
UPoseWatchFolder * UPoseWatchFolder::GetParent() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326657)

Комментарий исходника

```
Returns the parent folder this folder belongs to, if any
```

<a id="sym-1296478"></a>

## UPoseWatchFolder::SetParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 56 · prototype

```
bool UPoseWatchFolder::SetParent(UPoseWatchFolder * Parent,bool bForce=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326658)

Комментарий исходника

```
Attempts to set this folder's parent, returns false if unsuccessful (if moving causes a name clash)
 Using bForce may change the folder's label to ensure no name clashes
```

<a id="sym-1296479"></a>

## UPoseWatchFolder::MoveTo

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 59 · prototype

```
void UPoseWatchFolder::MoveTo(UPoseWatchFolder * InFolder)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326660)

Комментарий исходника

```
Alias of SetParent
```

<a id="sym-1296480"></a>

## UPoseWatchFolder::SetLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 62 · prototype

```
bool UPoseWatchFolder::SetLabel(const FText & InLabel)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326661)

Комментарий исходника

```
Attempts to set the label, returns false if unsuccessful (if there's a name clash with another  folder in the current directory)
```

<a id="sym-1296481"></a>

## UPoseWatchFolder::SetIsVisible

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 65 · prototype

```
void UPoseWatchFolder::SetIsVisible(bool bInIsVisible,bool bUpdateChildren=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326662)

Комментарий исходника

```
Sets the visibility of this folder, must contain at least one post watch descendant to become visible
```

<a id="sym-1296482"></a>

## UPoseWatchFolder::OnRemoved

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 68 · prototype

```
void UPoseWatchFolder::OnRemoved()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326665)

Комментарий исходника

```
Called before the pose watch folder is deleted to cleanup it's children and update it's parent
```

<a id="sym-1296483"></a>

## UPoseWatchFolder::IsIn

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 71 · prototype

```
bool UPoseWatchFolder::IsIn(const UPoseWatchFolder * InFolder) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326668)

Комментарий исходника

```
Returns true if InFolder is the parent of this
```

<a id="sym-1296484"></a>

## UPoseWatchFolder::IsDescendantOf

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 74 · prototype

```
bool UPoseWatchFolder::IsDescendantOf(const UPoseWatchFolder * InFolder) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326669)

Комментарий исходника

```
Returns true if this is a descendant of InFolder
```

<a id="sym-1296485"></a>

## UPoseWatchFolder::IsAssignedFolder

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 77 · prototype

```
bool UPoseWatchFolder::IsAssignedFolder() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326670)

Комментарий исходника

```
Returns true if this folder is inside another folder
```

<a id="sym-1296486"></a>

## UPoseWatchFolder::ValidateLabelRename

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 80 · prototype

```
bool UPoseWatchFolder::ValidateLabelRename(const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326671)

Комментарий исходника

```
Returns true if there would be no name clashes when assigning the label InLabel
```

<a id="sym-1296487"></a>

## UPoseWatchFolder::IsLabelUniqueInParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 83 · prototype

```
bool UPoseWatchFolder::IsLabelUniqueInParent(const FText & InLabel,UPoseWatchFolder * InFolder) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326659)

Комментарий исходника

```
Returns true if InLabel is a unique folder label among the children of InFolder,  excluding this
```

<a id="sym-1296488"></a>

## UPoseWatchFolder::HasChildren

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 86 · prototype

```
bool UPoseWatchFolder::HasChildren() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326672)

Комментарий исходника

```
Returns true if at least one UPoseWatch/UPoseWatchFolder has this as it's parent
```

<a id="sym-1296489"></a>

## UPoseWatchFolder::SetUniqueDefaultLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 89 · prototype

```
void UPoseWatchFolder::SetUniqueDefaultLabel()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326673)

Комментарий исходника

```
Takes GetDefaultLabel() and generates unique labels to avoid name clashes (e.g. NewFolder1, NewFolder2, ...)
```

<a id="sym-1296490"></a>

## UPoseWatchFolder::UpdateVisibility

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 92 · prototype

```
void UPoseWatchFolder::UpdateVisibility()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326666)

Комментарий исходника

```
Called when a child is removed/added to a folder
```

<a id="sym-1296491"></a>

## UPoseWatchFolder::GetAnimBlueprint

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 95 · prototype

```
UAnimBlueprint * UPoseWatchFolder::GetAnimBlueprint() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326667)

Комментарий исходника

```
Returns the anim blueprint this pose watch folder is stored inside
```

<a id="sym-1296492"></a>

## UPoseWatchFolder::SetIsExpanded

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 98 · prototype

```
void UPoseWatchFolder::SetIsExpanded(bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326663)

Комментарий исходника

```
Set whether this should display its children in the pose watch manager window
```

<a id="sym-1296493"></a>

## UPoseWatchFolder::GetIsExpanded

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 101 · prototype

```
bool UPoseWatchFolder::GetIsExpanded() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326664)

Комментарий исходника

```
Returns true if this should display its children in the pose watch manager window
```

<a id="sym-1296494"></a>

## UPoseWatchFolder::FindUniqueNameInParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 105 · prototype

```
FText UPoseWatchFolder::FindUniqueNameInParent(UPoseWatchFolder * InParent) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326674)

Комментарий исходника

```
Returns a unique name for a new folder placed within InParent
```

<a id="sym-1296495"></a>

## UPoseWatchFolder::HasPoseWatchChildren

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 108 · prototype

```
bool UPoseWatchFolder::HasPoseWatchChildren() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326675)

Комментарий исходника

```
Returns true if there is at least one direct pose watch child
```

<a id="sym-1296496"></a>

## UPoseWatchFolder::HasPoseWatchDescendents

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 111 · prototype

```
bool UPoseWatchFolder::HasPoseWatchDescendents() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326676)

Комментарий исходника

```
Returns true if there is at least one pose watch descendant (nested folders)
```

<a id="sym-1296497"></a>

## UPoseWatchElement::~UPoseWatchElement

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 139 · prototype

```
UPoseWatchElement::~UPoseWatchElement()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296498"></a>

## UPoseWatchElement::GetDefaultLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 142 · prototype

```
FText UPoseWatchElement::GetDefaultLabel() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326677)

Комментарий исходника

```
The default name given to all new pose watch elements
```

<a id="sym-1296499"></a>

## UPoseWatchElement::GetLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 145 · prototype

```
FText UPoseWatchElement::GetLabel() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326678)

Комментарий исходника

```
Returns the display label assigned to this pose watch
```

<a id="sym-1296500"></a>

## UPoseWatchElement::GetIsVisible

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 148 · prototype

```
bool UPoseWatchElement::GetIsVisible() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326679)

Комментарий исходника

```
Returns the visibility of this pose watch
```

<a id="sym-1296501"></a>

## UPoseWatchElement::GetIsEnabled

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 151 · prototype

```
bool UPoseWatchElement::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326680)

Комментарий исходника

```
Returns true if the pose watch is able to draw anything in the viewport
```

<a id="sym-1296502"></a>

## UPoseWatchElement::GetParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 154 · prototype

```
UPoseWatch * UPoseWatchElement::GetParent() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326681)

Комментарий исходника

```
Returns the parent pose watch this element belongs to.
```

<a id="sym-1296503"></a>

## UPoseWatchElement::SetParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 157 · prototype

```
void UPoseWatchElement::SetParent(UPoseWatch * InParent)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326682)

Комментарий исходника

```
Sets this element's parent.
```

<a id="sym-1296504"></a>

## UPoseWatchElement::SetLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 160 · prototype

```
bool UPoseWatchElement::SetLabel(const FText & InLabel)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326683)

Комментарий исходника

```
Attempts to set the label, returns false if unsuccessful (if there's a name clash with another pose watch in the current directory).
```

<a id="sym-1296505"></a>

## UPoseWatchElement::SetIsVisible

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 163 · prototype

```
void UPoseWatchElement::SetIsVisible(bool bInIsVisible)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326684)

Комментарий исходника

```
Sets whether or not to render this pose watch to the view port.
```

<a id="sym-1296506"></a>

## UPoseWatchElement::ValidateLabelRename

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 166 · prototype

```
bool UPoseWatchElement::ValidateLabelRename(const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326685)

Комментарий исходника

```
Returns true if there would be no name clashes when assigning the label InLabel.
```

<a id="sym-1296507"></a>

## UPoseWatchElement::IsLabelUniqueInParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 169 · prototype

```
bool UPoseWatchElement::IsLabelUniqueInParent(const FText & InLabel,UPoseWatch * InParent) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326686)

Комментарий исходника

```
Returns true if InLabel is a unique among the children of this elements parent, excluding this.
```

<a id="sym-1296508"></a>

## UPoseWatchElement::SetUniqueDefaultLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 172 · prototype

```
void UPoseWatchElement::SetUniqueDefaultLabel()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326687)

Комментарий исходника

```
Takes GetDefaultLabel() and generates unique labels to avoid name clashes (e.g. PoseWatch1, PoseWatch2, ...).
```

<a id="sym-1296509"></a>

## UPoseWatchElement::SetUniqueLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 175 · prototype

```
void UPoseWatchElement::SetUniqueLabel(const FText & InLabel)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326688)

Комментарий исходника

```
Takes InLabel and generates unique labels to avoid name clashes (e.g. PoseWatch1, PoseWatch2, ...).
```

<a id="sym-1296510"></a>

## UPoseWatchElement::GetColor

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 178 · prototype

```
FColor UPoseWatchElement::GetColor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326689)

Комментарий исходника

```
Returns the color to display the pose watch using.
```

<a id="sym-1296511"></a>

## UPoseWatchElement::SetColor

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 181 · prototype

```
void UPoseWatchElement::SetColor(const FColor & InColor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326690)

Комментарий исходника

```
Sets the display color of this pose watch in the UI and view port.
```

<a id="sym-1296512"></a>

## UPoseWatchElement::HasColor

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 184 · prototype

```
bool UPoseWatchElement::HasColor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326691)

Комментарий исходника

```
Returns true if it is possible to set the color of this element.
```

<a id="sym-1296513"></a>

## UPoseWatchElement::SetHasColor

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 187 · prototype

```
void UPoseWatchElement::SetHasColor(const bool bInHasColor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326692)

Комментарий исходника

```
Set the can set the color flag.
```

<a id="sym-1296514"></a>

## UPoseWatchElement::GetIconName

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 190 · prototype

```
FName UPoseWatchElement::GetIconName() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326693)

Комментарий исходника

```
Get the name of the icon used to represent this element.
```

<a id="sym-1296515"></a>

## UPoseWatchElement::SetIconName

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 193 · prototype

```
void UPoseWatchElement::SetIconName(const FName InIconName)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326694)

Комментарий исходника

```
Set the name of the icon used to represent this element.
```

<a id="sym-1296516"></a>

## UPoseWatchElement::ToggleIsVisible

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 196 · prototype

```
void UPoseWatchElement::ToggleIsVisible()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326695)

Комментарий исходника

```
Toggle's the pose watch's visibility
```

<a id="sym-1296517"></a>

## UPoseWatchElement::FindUniqueNameInParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 199 · prototype

```
FText UPoseWatchElement::FindUniqueNameInParent(class UPoseWatch * InParent) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326696)

<a id="sym-1296518"></a>

## UPoseWatchPoseElement::UPoseWatchPoseElement

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 235 · prototype

```
UPoseWatchPoseElement::UPoseWatchPoseElement(const class FObjectInitializer & PCIP)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326697)

<a id="sym-1296519"></a>

## UPoseWatchPoseElement::GetIsEnabled

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 239 · prototype

```
bool UPoseWatchPoseElement::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326698)

<a id="sym-1296520"></a>

## UPoseWatchPoseElement::StaticGetIcon

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 241 · prototype

```
FSlateIcon UPoseWatchPoseElement::StaticGetIcon()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326699)

<a id="sym-1296521"></a>

## UPoseWatch::GetPath

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 273 · prototype

```
const FText UPoseWatch::GetPath() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326703)

Комментарий исходника

```
Returns the slash delimited path of this pose watch
```

<a id="sym-1296522"></a>

## UPoseWatch::GetDefaultLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 276 · prototype

```
FText UPoseWatch::GetDefaultLabel() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326705)

Комментарий исходника

```
The default name given to all new pose watches
```

<a id="sym-1296523"></a>

## UPoseWatch::GetLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 279 · prototype

```
FText UPoseWatch::GetLabel() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326704)

Комментарий исходника

```
Returns the display label assigned to this pose watch
```

<a id="sym-1296524"></a>

## UPoseWatch::GetIsVisible

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 282 · prototype

```
bool UPoseWatch::GetIsVisible() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326706)

Комментарий исходника

```
Returns the visibility of this pose watch
```

<a id="sym-1296525"></a>

## UPoseWatch::GetIsEnabled

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 285 · prototype

```
bool UPoseWatch::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326708)

Комментарий исходника

```
Returns true if any child element is enabled
```

<a id="sym-1296526"></a>

## UPoseWatch::GetIsNodeEnabled

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 288 · prototype

```
bool UPoseWatch::GetIsNodeEnabled() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326707)

Комментарий исходника

```
Returns true if the this pose watch's node is active in its anim graph
```

<a id="sym-1296527"></a>

## UPoseWatch::GetColor

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 292 · prototype

```
FColor UPoseWatch::GetColor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326709)

Комментарий исходника

```
Returns the color to display the pose watch using
```

<a id="sym-1296528"></a>

## UPoseWatch::SetIsExpanded

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 295 · prototype

```
void UPoseWatch::SetIsExpanded(bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326701)

Комментарий исходника

```
Set whether this should display its children in the pose watch manager window
```

<a id="sym-1296529"></a>

## UPoseWatch::GetIsExpanded

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 298 · prototype

```
bool UPoseWatch::GetIsExpanded() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326702)

Комментарий исходника

```
Returns true if this should display its children in the pose watch manager window
```

<a id="sym-1296530"></a>

## UPoseWatch::GetShouldDeleteOnDeselect

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 301 · prototype

```
bool UPoseWatch::GetShouldDeleteOnDeselect() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326710)

Комментарий исходника

```
Returns true if this pose watch should be deleted after the user has deselected its assigned node (Editor preference)
```

<a id="sym-1296531"></a>

## UPoseWatch::GetParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 304 · prototype

```
UPoseWatchFolder * UPoseWatch::GetParent() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326712)

Комментарий исходника

```
Returns the parent folder this pose watch belongs to, if any
```

<a id="sym-1296532"></a>

## UPoseWatch::SetParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 309 · prototype

```
bool UPoseWatch::SetParent(UPoseWatchFolder * InParent,bool bForce=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326713)

Комментарий исходника

```
Attempts to set this pose watch's parent, returns false if unsuccessful (if moving causes a name clash)
 Using bForce may change the pose watch's label to ensure no name clashes
```

<a id="sym-1296533"></a>

## UPoseWatch::SetIsNodeEnabled

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 312 · prototype

```
void UPoseWatch::SetIsNodeEnabled(const bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326714)

Комментарий исходника

```
If set, denotes the pose watch is able to be drawn to the viewport
```

<a id="sym-1296534"></a>

## UPoseWatch::MoveTo

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 315 · prototype

```
void UPoseWatch::MoveTo(UPoseWatchFolder * InFolder)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326715)

Комментарий исходника

```
Alias of SetParent
```

<a id="sym-1296535"></a>

## UPoseWatch::SetLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 318 · prototype

```
bool UPoseWatch::SetLabel(const FText & InLabel)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326716)

Комментарий исходника

```
Attempts to set the label, returns false if unsuccessful (if there's a name clash with another pose watch in the current directory)
```

<a id="sym-1296536"></a>

## UPoseWatch::SetIsVisible

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 321 · prototype

```
void UPoseWatch::SetIsVisible(bool bInIsVisible)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326717)

Комментарий исходника

```
Sets whether or not to render this pose watch to the viewport
```

<a id="sym-1296537"></a>

## UPoseWatch::SetColor

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 325 · prototype

```
void UPoseWatch::SetColor(const FColor & InColor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326718)

Комментарий исходника

```
Sets the display color of this pose watch in the UI and viewport
```

<a id="sym-1296538"></a>

## UPoseWatch::SetShouldDeleteOnDeselect

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 328 · prototype

```
void UPoseWatch::SetShouldDeleteOnDeselect(const bool bInDeleteOnDeselection)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326719)

Комментарий исходника

```
Sets whether this pose watch should delete after deselecting it's assigned node (Editor preference)
```

<a id="sym-1296539"></a>

## UPoseWatch::OnRemoved

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 331 · prototype

```
void UPoseWatch::OnRemoved()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326711)

Комментарий исходника

```
Called when a pose watch is deleted to update it's parent
```

<a id="sym-1296540"></a>

## UPoseWatch::ToggleIsVisible

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 334 · prototype

```
void UPoseWatch::ToggleIsVisible()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326720)

Комментарий исходника

```
Toggle's the pose watch's visibility
```

<a id="sym-1296541"></a>

## UPoseWatch::IsIn

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 337 · prototype

```
bool UPoseWatch::IsIn(const UPoseWatchFolder * InFolder) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326721)

Комментарий исходника

```
Returns true if this pose watch is inside InFolder
```

<a id="sym-1296542"></a>

## UPoseWatch::IsAssignedFolder

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 340 · prototype

```
bool UPoseWatch::IsAssignedFolder() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326722)

Комментарий исходника

```
Returns true if this pose watch is inside some pose watch folder
```

<a id="sym-1296543"></a>

## UPoseWatch::ValidateLabelRename

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 343 · prototype

```
bool UPoseWatch::ValidateLabelRename(const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326723)

Комментарий исходника

```
Returns true if there would be no name clashes when assigning the label InLabel
```

<a id="sym-1296544"></a>

## UPoseWatch::IsLabelUniqueInParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 346 · prototype

```
bool UPoseWatch::IsLabelUniqueInParent(const FText & InLabel,UPoseWatchFolder * InFolder) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326724)

Комментарий исходника

```
Returns true if InLabel is a unique pose watch label among the children of InFolder, excluding this
```

<a id="sym-1296545"></a>

## UPoseWatch::SetUniqueDefaultLabel

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 349 · prototype

```
void UPoseWatch::SetUniqueDefaultLabel()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326725)

Комментарий исходника

```
Takes GetDefaultLabel() and generates unique labels to avoid name clashes (e.g. PoseWatch1, PoseWatch2, ...)
```

<a id="sym-1296546"></a>

## UPoseWatch::UpdateVisibility

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 352 · prototype

```
void UPoseWatch::UpdateVisibility()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326726)

Комментарий исходника

```
Called when a child element's visibility is changed
```

<a id="sym-1296547"></a>

## UPoseWatch::GetAnimBlueprint

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 355 · prototype

```
UAnimBlueprint * UPoseWatch::GetAnimBlueprint() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326727)

Комментарий исходника

```
Returns the anim blueprint this pose watch is stored inside
```

<a id="sym-1296548"></a>

## UPoseWatch::AddElement

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 358 · prototype

```
TObjectPtr<UPoseWatchElement> UPoseWatch::AddElement(const FText InLabel,const FName IconName)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326729)

Комментарий исходника

```
Create a new element and add it to this pose watch
```

<a id="sym-1296549"></a>

## UPoseWatch::AddElement

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 361 · prototype

```
TObjectPtr<TElementType> UPoseWatch::AddElement(const FText InLabel,const FName IconName)
```

[Разбор связанной реализации](symbols-1297.md#sym-1296559)

Комментарий исходника

```
Create a new element of a specified type and add it to this pose watch
```

<a id="sym-1296550"></a>

## UPoseWatch::GetElements

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 364 · function

```
TArray<TObjectPtr<UPoseWatchElement>> & UPoseWatch::GetElements()
```

Границы Ctags · строки 364–364

```
364 Возвращает Elements
```

<a id="sym-1296551"></a>

## UPoseWatch::FindElement

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 367 · prototype

```
TObjectPtr<UPoseWatchElement> UPoseWatch::FindElement(const FText InLabel)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326730)

Комментарий исходника

```
Find an element with the supplied label.
```

<a id="sym-1296552"></a>

## UPoseWatch::FindOrAddElement

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 370 · prototype

```
TObjectPtr<UPoseWatchElement> UPoseWatch::FindOrAddElement(const FText InLabel,const FName InIconName)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326732)

Комментарий исходника

```
Find and return and existing element with the supplied label or, if none exists, create a new element and add it to this pose watch.
```

<a id="sym-1296553"></a>

## UPoseWatch::Contains

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 373 · function

```
bool UPoseWatch::Contains(const TObjectPtr<UPoseWatchElement> InElement)
```

Возвращает результат Elements.Contains с аргументами InElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–373

```
373 Возвращает Elements.Contains(InElement)
```

<a id="sym-1296554"></a>

## UPoseWatch::Contains

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 374 · function

```
bool UPoseWatch::Contains(const UPoseWatchElement * const InElement)
```

AST · строки 374–374

```
374 Возвращает Elements.ContainsByPredicate([InElement](const TObjectPtr<UPoseWatchElement>& ContainedElement) { return InElement == ContainedElement.Get(); })
```

<a id="sym-1296555"></a>

## UPoseWatch::Contains::__anon206627e30102

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 374 · function

```
UPoseWatch::Contains::__anon206627e30102(const TObjectPtr<UPoseWatchElement>& ContainedElement)
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [InElement]
374 Возвращает InElement == ContainedElement.Get()
```

<a id="sym-1296556"></a>

## UPoseWatch::GetFirstElementOfType

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 377 · function

```
TObjectPtr<TElementType> UPoseWatch::GetFirstElementOfType()
```

AST · строки 377–387

```
379 Перебор — for (UPoseWatchElement* Element : Elements)
381   Если (TElementType* FoundElement = Cast<TElementType>(Element))
383     Возвращает FoundElement
386 Возвращает nullptr
```

<a id="sym-1296557"></a>

## UPoseWatch::FindUniqueNameInParent

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 392 · prototype

```
FText UPoseWatch::FindUniqueNameInParent(UPoseWatchFolder * InParent) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326728)

Комментарий исходника

```
Returns a unique name for a new pose watch placed within InParent
```

<a id="sym-1296558"></a>

## UPoseWatch::Serialize

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 398 · prototype

```
void UPoseWatch::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326733)

<a id="sym-1296559"></a>

## UPoseWatch::AddElement

Source/Runtime/Engine/Classes/Engine/PoseWatch.h, строка 447 · function

```
TObjectPtr<TElementType> UPoseWatch::AddElement(const FText InLabel,const FName InIconName)
```

AST · строки 447–457

```
449 Объявляет — TObjectPtr<TElementType> PoseWatchElement(NewObject<TElementType>(this));
450 Вызывает PoseWatchElement->SetParent(this)
451 Вызывает PoseWatchElement->SetUniqueLabel(InLabel)
452 Вызывает PoseWatchElement->SetIconName(InIconName)
453 Вызывает PoseWatchElement->SetColor(FColor::MakeRandomColor())
454 Вызывает Elements.Add(PoseWatchElement)
456 Возвращает PoseWatchElement
```

<a id="sym-1296560"></a>

## FAnimNodePoseWatch::FAnimNodePoseWatch

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 26 · prototype

```
FAnimNodePoseWatch::FAnimNodePoseWatch()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326735)

<a id="sym-1296561"></a>

## FAnimNodePoseWatch::IsValid

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 34 · prototype

```
bool FAnimNodePoseWatch::IsValid() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326745)

<a id="sym-1296562"></a>

## FAnimNodePoseWatch::SetCurves

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 36 · prototype

```
void FAnimNodePoseWatch::SetCurves(const FBlendedCurve & InCurves)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326736)

<a id="sym-1296563"></a>

## FAnimNodePoseWatch::SetAttributes

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 39 · prototype

```
void FAnimNodePoseWatch::SetAttributes(UE::Anim::FMeshAttributeContainer & InAttributes)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326737)

Комментарий исходника

```
_Moves_ Attributes out of InAttributes
```

<a id="sym-1296564"></a>

## FAnimNodePoseWatch::SetPose

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 42 · function

```
bool FAnimNodePoseWatch::SetPose(const TArray<FBoneIndexType> & InRequiredBones,const TArray<FTransform,TAllocator> & InBoneTransforms)
```

AST · строки 42–47

```
44 Записывает в RequiredBones значение InRequiredBones
45 Записывает в BoneTransforms значение InBoneTransforms
46 Возвращает true
```

<a id="sym-1296565"></a>

## FAnimNodePoseWatch::SetWorldTransform

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 49 · prototype

```
void FAnimNodePoseWatch::SetWorldTransform(const FTransform & InWorldTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326738)

<a id="sym-1296566"></a>

## FAnimNodePoseWatch::CopyPoseWatchData

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 55 · prototype

```
void FAnimNodePoseWatch::CopyPoseWatchData(const FReferenceSkeleton & RefSkeleton)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326739)

Комментарий исходника

```
Take a snapshot of the pose watch properties that this struct represents
to be used when drawing the debug skeleton
```

<a id="sym-1296567"></a>

## FAnimNodePoseWatch::GetRequiredBones

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 57 · prototype

```
const TArray<FBoneIndexType> & FAnimNodePoseWatch::GetRequiredBones() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326740)

<a id="sym-1296568"></a>

## FAnimNodePoseWatch::GetBoneTransforms

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 59 · prototype

```
const TArray<FTransform> & FAnimNodePoseWatch::GetBoneTransforms() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326741)

<a id="sym-1296569"></a>

## FAnimNodePoseWatch::GetCurves

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 61 · prototype

```
const FBlendedHeapCurve & FAnimNodePoseWatch::GetCurves() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326742)

<a id="sym-1296570"></a>

## FAnimNodePoseWatch::GetAttributes

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 63 · prototype

```
const UE::Anim::FMeshAttributeContainer & FAnimNodePoseWatch::GetAttributes() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326743)

<a id="sym-1296571"></a>

## FAnimNodePoseWatch::GetWorldTransform

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 65 · prototype

```
const FTransform & FAnimNodePoseWatch::GetWorldTransform() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326744)

<a id="sym-1296572"></a>

## FAnimNodePoseWatch::GetBoneColor

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 67 · prototype

```
FLinearColor FAnimNodePoseWatch::GetBoneColor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326746)

<a id="sym-1296573"></a>

## FAnimNodePoseWatch::GetViewportOffset

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 69 · prototype

```
FVector FAnimNodePoseWatch::GetViewportOffset() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326747)

<a id="sym-1296574"></a>

## FAnimNodePoseWatch::GetViewportAllowList

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 71 · prototype

```
const TArray<int32> & FAnimNodePoseWatch::GetViewportAllowList() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326748)

<a id="sym-1296575"></a>

## FAnimNodePoseWatch::GetParentIndices

Source/Runtime/Engine/Classes/Engine/PoseWatchRenderData.h, строка 73 · prototype

```
const TArray<int32> & FAnimNodePoseWatch::GetParentIndices() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326749)

<a id="sym-1296576"></a>

## FPostProcessUtils::OverridePostProcessSettings

Source/Runtime/Engine/Classes/Engine/PostProcessUtils.h, строка 27 · prototype

```
UE_API bool FPostProcessUtils::OverridePostProcessSettings(FPostProcessSettings & ThisFrom,const FPostProcessSettings & OtherTo)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346894)

Комментарий исходника

```
Overwrites post-process settings with another set of post-process settings. Only settings that are 
overriden in the other set (OtherTo) are overwritten. This effectively "overlays" one set of settings
on top of another.

@param ThisFrom  The settings to write over.
@param OtherTo   The settings to overlay on top.
@return          Whether any setting was overwritten.
```

<a id="sym-1296577"></a>

## FPostProcessUtils::BlendPostProcessSettings

Source/Runtime/Engine/Classes/Engine/PostProcessUtils.h, строка 44 · prototype

```
UE_API bool FPostProcessUtils::BlendPostProcessSettings(FPostProcessSettings & ThisFrom,const FPostProcessSettings & OtherTo,float BlendFactor)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346895)

Комментарий исходника

```
Blends values from one set of post-process settings to another, storing the result in place of 
that first set. Settings that are overriden in *either* set are blended, so that settings may blend
between different values, from a default value to a custom value, or from a custom value back to
a default value.

Some non-interpolable properties, like enums, get "flipped" over 50% blend. A couple others, like 
ambient cubemaps, don't get accumulated like with FFinalPostProcessSettings and are instead also
"flipped" over 50% blend. Blendable objects are not supported at this point.

@param ThisFrom  The settings to blend from. Will receive the blended values.
@param OtherTo   The settings to blend towards.
@param BlendFactor  The blend factor.
@return          Whether any setting was blended.
```

<a id="sym-1296578"></a>

## APostProcessVolume::EncompassesPoint

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 58 · prototype

```
bool APostProcessVolume::EncompassesPoint(FVector Point,float SphereRadius,float * OutDistanceToPoint)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346903)

Комментарий исходника

```
~ Begin IInterface_PostProcessVolume Interface
```

<a id="sym-1296579"></a>

## APostProcessVolume::GetProperties

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 59 · function

```
FPostProcessVolumeProperties APostProcessVolume::GetProperties() const
```

AST · строки 59–71

```
61 Объявляет — FPostProcessVolumeProperties Ret;
62 Записывает в Ret.bIsEnabled значение IsPPVEnabled()
63 Записывает в Ret.bIsUnbound значение bUnbound != 0
64 Записывает в Ret.BlendRadius значение BlendRadius
65 Записывает в Ret.BlendWeight значение BlendWeight
66 Записывает в Ret.Priority значение Priority
67 Записывает в Ret.Settings значение &Settings
68 Записывает в Ret.Size значение Ret.bIsUnbound ? DBL_MAX : GetBounds().GetBox().GetVolume()
69 Записывает в Ret.VolumeGuid значение VolumeGuid
70 Возвращает Ret
```

<a id="sym-1296580"></a>

## APostProcessVolume::GetDebugName

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 73 · function

```
FString APostProcessVolume::GetDebugName() const
```

Возвращает результат GetActorNameOrLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает GetActorNameOrLabel()
```

<a id="sym-1296581"></a>

## APostProcessVolume::PostUnregisterAllComponents

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 82 · prototype

```
void APostProcessVolume::PostUnregisterAllComponents(void)
```

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1296582"></a>

## APostProcessVolume::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 85 · function

```
bool APostProcessVolume::CanChangeIsSpatiallyLoadedFlag() const
```

AST · строки 85–85

```
85 Возвращает bUnbound ? false : Super::CanChangeIsSpatiallyLoadedFlag()
```

<a id="sym-1296583"></a>

## APostProcessVolume::PostRegisterAllComponents

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 89 · prototype

```
void APostProcessVolume::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346901)

<a id="sym-1296584"></a>

## APostProcessVolume::IsPPVEnabled

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 92 · prototype

```
bool APostProcessVolume::IsPPVEnabled() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346902)

<a id="sym-1296585"></a>

## APostProcessVolume::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 97 · prototype

```
void APostProcessVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346906)

<a id="sym-1296586"></a>

## APostProcessVolume::CanEditChange

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 98 · prototype

```
bool APostProcessVolume::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346907)

<a id="sym-1296587"></a>

## APostProcessVolume::Serialize

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 100 · prototype

```
void APostProcessVolume::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346904)

<a id="sym-1296588"></a>

## APostProcessVolume::PostInitProperties

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 101 · prototype

```
void APostProcessVolume::PostInitProperties()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346905)

<a id="sym-1296589"></a>

## APostProcessVolume::AddOrUpdateBlendable

Source/Runtime/Engine/Classes/Engine/PostProcessVolume.h, строка 106 · function

```
void APostProcessVolume::AddOrUpdateBlendable(TScriptInterface<IBlendableInterface> InBlendableObject,float InWeight=1.0f)
```

Передаёт управление Settings.AddBlendable с аргументами InBlendableObject, InWeight. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает Settings.AddBlendable(InBlendableObject, InWeight)
```

<a id="sym-1296590"></a>

## FPreviewMeshCollectionEntry::FPreviewMeshCollectionEntry

Source/Runtime/Engine/Classes/Engine/PreviewMeshCollection.h, строка 21 · function

```
FPreviewMeshCollectionEntry::FPreviewMeshCollectionEntry()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1296591"></a>

## FPreviewMeshCollectionEntry::FPreviewMeshCollectionEntry

Source/Runtime/Engine/Classes/Engine/PreviewMeshCollection.h, строка 24 · function

```
FPreviewMeshCollectionEntry::FPreviewMeshCollectionEntry(USkeletalMesh * InMesh)
```

AST · строки 24–26

```
25 Инициализирует — : SkeletalMesh(InMesh)
26 Пустое тело функции.
```

<a id="sym-1296592"></a>

## FPreviewMeshCollectionEntry::operator ==

Source/Runtime/Engine/Classes/Engine/PreviewMeshCollection.h, строка 28 · function

```
bool FPreviewMeshCollectionEntry::operator ==(const FPreviewMeshCollectionEntry & InEntry) const
```

Результат определяет оператор == для левого операнда SkeletalMesh и правого операнда InEntry.SkeletalMesh.

AST · строки 28–31

```
30 Возвращает SkeletalMesh == InEntry.SkeletalMesh
```

<a id="sym-1296593"></a>

## UPreviewMeshCollection::GetPreviewSkeletalMeshes

Source/Runtime/Engine/Classes/Engine/PreviewMeshCollection.h, строка 57 · prototype

```
void UPreviewMeshCollection::GetPreviewSkeletalMeshes(TArray<USkeletalMesh * > & OutList,TArray<TSubclassOf<UAnimInstance>> & OutAnimBP) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316299)

Комментарий исходника

```
return list of preview SkeletalMesh
```

<a id="sym-1296594"></a>

## UPrimaryAssetLabel::UPrimaryAssetLabel

Source/Runtime/Engine/Classes/Engine/PrimaryAssetLabel.h, строка 24 · prototype

```
UPrimaryAssetLabel::UPrimaryAssetLabel()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347038)

Комментарий исходника

```
Constructor
```

<a id="sym-1296595"></a>

## UPrimaryAssetLabel::IsEditorOnly

Source/Runtime/Engine/Classes/Engine/PrimaryAssetLabel.h, строка 55 · function

```
bool UPrimaryAssetLabel::IsEditorOnly() const
```

AST · строки 55–58

```
57 Возвращает !bIsRuntimeLabel && !IsTemplate()
```

<a id="sym-1296596"></a>

## UPrimaryAssetLabel::UpdateAssetBundleData

Source/Runtime/Engine/Classes/Engine/PrimaryAssetLabel.h, строка 62 · prototype

```
void UPrimaryAssetLabel::UpdateAssetBundleData()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347039)

Комментарий исходника

```
This scans the class for AssetBundles metadata on asset properties and initializes the AssetBundleData with InitializeAssetBundlesFromMetadata
```

<a id="sym-1296597"></a>

## UProxyLODMeshSimplificationSettings::GetContainerName

Source/Runtime/Engine/Classes/Engine/ProxyLODMeshSimplificationSettings.h, строка 19 · prototype

```
FName UProxyLODMeshSimplificationSettings::GetContainerName() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347570)

<a id="sym-1296598"></a>

## UProxyLODMeshSimplificationSettings::GetCategoryName

Source/Runtime/Engine/Classes/Engine/ProxyLODMeshSimplificationSettings.h, строка 20 · prototype

```
FName UProxyLODMeshSimplificationSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347571)

<a id="sym-1296599"></a>

## UProxyLODMeshSimplificationSettings::SetProxyLODMeshReductionModuleName

Source/Runtime/Engine/Classes/Engine/ProxyLODMeshSimplificationSettings.h, строка 22 · prototype

```
void UProxyLODMeshSimplificationSettings::SetProxyLODMeshReductionModuleName(FName InProxyLODMeshReductionModuleName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347572)

<a id="sym-1296600"></a>

## UProxyLODMeshSimplificationSettings::PostInitProperties

Source/Runtime/Engine/Classes/Engine/ProxyLODMeshSimplificationSettings.h, строка 29 · prototype

```
void UProxyLODMeshSimplificationSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347573)

<a id="sym-1296601"></a>

## UProxyLODMeshSimplificationSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/ProxyLODMeshSimplificationSettings.h, строка 31 · prototype

```
void UProxyLODMeshSimplificationSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347574)

<a id="sym-1296602"></a>

## ARectLight::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/RectLight.h, строка 20 · prototype

```
void ARectLight::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347620)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1296603"></a>

## AReflectionCapture::IsLevelBoundsRelevant

Source/Runtime/Engine/Classes/Engine/ReflectionCapture.h, строка 32 · function

```
bool AReflectionCapture::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1296604"></a>

## AReflectionCapture::GetCaptureComponent

Source/Runtime/Engine/Classes/Engine/ReflectionCapture.h, строка 35 · function

```
class:UReflectionCaptureComponent * AReflectionCapture::GetCaptureComponent() const
```

AST · строки 35–35

```
35 Возвращает CaptureComponent
```

<a id="sym-1296605"></a>

## AReflectionCapture::GetSpriteComponent

Source/Runtime/Engine/Classes/Engine/ReflectionCapture.h, строка 38 · function

```
UBillboardComponent * AReflectionCapture::GetSpriteComponent() const
```

AST · строки 38–38

```
38 Возвращает SpriteComponent
```

<a id="sym-1296606"></a>

## AReflectionCapture::GetCaptureOffsetComponent

Source/Runtime/Engine/Classes/Engine/ReflectionCapture.h, строка 39 · function

```
UBillboardComponent * AReflectionCapture::GetCaptureOffsetComponent() const
```

AST · строки 39–39

```
39 Возвращает CaptureOffsetComponent
```

<a id="sym-1296607"></a>

## EDefaultBackBufferPixelFormat::Convert2PixelFormat

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 233 · prototype

```
EPixelFormat EDefaultBackBufferPixelFormat::Convert2PixelFormat(EDefaultBackBufferPixelFormat::Type InDefaultBackBufferPixelFormat)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347663)

<a id="sym-1296608"></a>

## EDefaultBackBufferPixelFormat::NumberOfBitForAlpha

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 234 · prototype

```
int32 EDefaultBackBufferPixelFormat::NumberOfBitForAlpha(EDefaultBackBufferPixelFormat::Type InDefaultBackBufferPixelFormat)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347664)

<a id="sym-1296609"></a>

## EDefaultBackBufferPixelFormat::FromInt

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 235 · prototype

```
EDefaultBackBufferPixelFormat::Type EDefaultBackBufferPixelFormat::FromInt(int32 InDefaultBackBufferPixelFormat)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347665)

<a id="sym-1296610"></a>

## URendererSettings::PostInitProperties

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1608 · prototype

```
void URendererSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347667)

<a id="sym-1296611"></a>

## URendererSettings::PreEditChange

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1611 · prototype

```
void URendererSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347668)

<a id="sym-1296612"></a>

## URendererSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1612 · prototype

```
void URendererSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347672)

<a id="sym-1296613"></a>

## URendererSettings::CanEditChange

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1613 · prototype

```
bool URendererSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347673)

<a id="sym-1296614"></a>

## URendererSettings::PreInitPropertiesFixup

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1626 · prototype

```
void URendererSettings::PreInitPropertiesFixup()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347670)

<a id="sym-1296615"></a>

## URendererSettings::CheckForMissingShaderModels

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1627 · prototype

```
void URendererSettings::CheckForMissingShaderModels()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347674)

<a id="sym-1296616"></a>

## URendererSettings::FixAntiAliasingOnShadingPathChange

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1628 · prototype

```
void URendererSettings::FixAntiAliasingOnShadingPathChange(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347671)

<a id="sym-1296617"></a>

## URendererSettings::SanitizeReflectionCaptureResolution

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1631 · prototype

```
void URendererSettings::SanitizeReflectionCaptureResolution()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347678)

<a id="sym-1296618"></a>

## URendererSettings::UpdateWorkingColorSpaceAndChromaticities

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1632 · prototype

```
void URendererSettings::UpdateWorkingColorSpaceAndChromaticities()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347679)

<a id="sym-1296619"></a>

## URendererOverrideSettings::PostInitProperties

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1652 · prototype

```
void URendererOverrideSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347682)

<a id="sym-1296620"></a>

## URendererOverrideSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/RendererSettings.h, строка 1655 · prototype

```
void URendererOverrideSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347683)

<a id="sym-1296621"></a>

## FRepAttachment::FRepAttachment

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 61 · function

```
FRepAttachment::FRepAttachment()
```

AST · строки 61–68

```
62 Инициализирует — : AttachParent(nullptr) , LocationOffset(ForceInit) , RelativeScale3D(ForceInit) , RotationOffset(ForceInit) , AttachSocket(NAME_None) , AttachComponent(nullptr)
68 Пустое тело функции.
```

<a id="sym-1296622"></a>

## FRigidBodyState::FRigidBodyState

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 104 · function

```
FRigidBodyState::FRigidBodyState()
```

AST · строки 104–110

```
105 Инициализирует — : Position(ForceInit) , Quaternion(ForceInit) , LinVel(ForceInit) , AngVel(ForceInit) , Flags(0)
110 Пустое тело функции.
```

<a id="sym-1296623"></a>

## FRepMovement::FRepMovement

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 174 · prototype

```
FRepMovement::FRepMovement()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326750)

<a id="sym-1296624"></a>

## FRepMovement::SerializeQuantizedVector

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 176 · prototype

```
bool FRepMovement::SerializeQuantizedVector(FArchive & Ar,FVector & Vector,EVectorQuantization QuantizationLevel)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326751)

<a id="sym-1296625"></a>

## FRepMovement::NetSerialize

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 178 · prototype

```
bool FRepMovement::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326752)

<a id="sym-1296626"></a>

## FRepMovement::FillFrom

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 180 · function

```
void FRepMovement::FillFrom(const FRigidBodyState & RBState,const AActor * const Actor=nullptr,int32 InServerFrame=0)
```

AST · строки 180–189

```
182 Записывает в Location значение RebaseOntoZeroOrigin(RBState.Position, Actor)
183 Записывает в Rotation значение RBState.Quaternion.Rotator()
184 Записывает в LinearVelocity значение RBState.LinVel
185 Записывает в AngularVelocity значение RBState.AngVel
186 Записывает в bSimulatedPhysicSleep значение (RBState.Flags & ERigidBodyFlags::Sleeping) != 0
187 Записывает в bRepPhysics значение true
188 Записывает в ServerFrame значение InServerFrame
```

<a id="sym-1296627"></a>

## FRepMovement::FillFrom

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 191 · function

```
void FRepMovement::FillFrom(const FRigidBodyState & RBState,const UObject * const Object=nullptr,int32 InServerFrame=0)
```

AST · строки 191–202

```
195 Записывает в Location значение RBState.Position
196 Записывает в Rotation значение RBState.Quaternion.Rotator()
197 Записывает в LinearVelocity значение RBState.LinVel
198 Записывает в AngularVelocity значение RBState.AngVel
199 Записывает в bSimulatedPhysicSleep значение (RBState.Flags & ERigidBodyFlags::Sleeping) != 0
200 Записывает в bRepPhysics значение true
201 Записывает в ServerFrame значение InServerFrame
```

<a id="sym-1296628"></a>

## FRepMovement::CopyTo

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 204 · function

```
void FRepMovement::CopyTo(FRigidBodyState & RBState,const AActor * const Actor=nullptr) const
```

AST · строки 204–214

```
206 Записывает в RBState.Position значение RebaseOntoLocalOrigin(Location, Actor)
207 Записывает в RBState.Quaternion значение Rotation.Quaternion()
208 Записывает в RBState.LinVel значение LinearVelocity
209 Записывает в RBState.AngVel значение AngularVelocity
210 Записывает в RBState.Flags значение (decltype(FRigidBodyState::Flags))(bSimulatedPhysicSleep ? ERigidBodyFlags::Sleeping : ERigidBodyFlags::None) | ERigidBodyFlags::NeedsUpdate | (decltype(FRigidBodyState::Flags))(bRepPhysics ? ERigidBodyFlags::RepPhysics : ERigidBodyFlags::None)
```

<a id="sym-1296629"></a>

## FRepMovement::CopyTo

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 216 · function

```
void FRepMovement::CopyTo(FRigidBodyState & RBState,const UObject * const Object=nullptr) const
```

AST · строки 216–226

```
218 Записывает в RBState.Position значение Location
219 Записывает в RBState.Quaternion значение Rotation.Quaternion()
220 Записывает в RBState.LinVel значение LinearVelocity
221 Записывает в RBState.AngVel значение AngularVelocity
222 Записывает в RBState.Flags значение (decltype(FRigidBodyState::Flags))(bSimulatedPhysicSleep ? ERigidBodyFlags::Sleeping : ERigidBodyFlags::None) | ERigidBodyFlags::NeedsUpdate | (decltype(FRigidBodyState::Flags))(bRepPhysics ? ERigidBodyFlags::RepPhysics : ERigidBodyFlags::None)
```

<a id="sym-1296630"></a>

## FRepMovement::operator ==

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 228 · function

```
bool FRepMovement::operator ==(const FRepMovement & Other) const
```

AST · строки 228–276

```
230 Если ( LinearVelocity != Other.LinearVelocity )
232   Возвращает false
235 Если ( AngularVelocity != Other.AngularVelocity )
237   Возвращает false
240 Если ( Location != Other.Location )
242   Возвращает false
245 Если ( Rotation != Other.Rotation )
247   Возвращает false
250 Если (bRepAcceleration && (Acceleration != Other.Acceleration))
252   Возвращает false
255 Если ( bSimulatedPhysicSleep != Other.bSimulatedPhysicSleep )
257   Возвращает false
260 Если ( bRepPhysics != Other.bRepPhysics )
262   Возвращает false
265 Если ( bRepPhysics && (ServerFrame != Other.ServerFrame))
267   Возвращает false
270 Если ( bRepAcceleration != Other.bRepAcceleration )
272   Возвращает false
275 Возвращает true
```

<a id="sym-1296631"></a>

## FRepMovement::operator !=

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 278 · function

```
bool FRepMovement::operator !=(const FRepMovement & Other) const
```

AST · строки 278–281

```
280 Возвращает !(*this == Other)
```

<a id="sym-1296632"></a>

## FRepMovement::RebaseOntoLocalOrigin

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 287 · prototype

```
FVector FRepMovement::RebaseOntoLocalOrigin(const FVector & Location,const FIntVector & LocalOrigin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326753)

Комментарий исходника

```
Rebase zero-origin position onto local world origin value.
```

<a id="sym-1296633"></a>

## FRepMovement::RebaseOntoZeroOrigin

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 290 · prototype

```
FVector FRepMovement::RebaseOntoZeroOrigin(const FVector & Location,const FIntVector & LocalOrigin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326754)

Комментарий исходника

```
Rebase local-origin position onto zero world origin value.
```

<a id="sym-1296634"></a>

## FRepMovement::RebaseOntoLocalOrigin

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 293 · prototype

```
FVector FRepMovement::RebaseOntoLocalOrigin(const FVector & Location,const AActor * const WorldContextActor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326755)

Комментарий исходника

```
Rebase zero-origin position onto an Actor's local world origin.
```

<a id="sym-1296635"></a>

## FRepMovement::RebaseOntoZeroOrigin

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 296 · prototype

```
FVector FRepMovement::RebaseOntoZeroOrigin(const FVector & Location,const AActor * const WorldContextActor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326756)

Комментарий исходника

```
Rebase an Actor's local-origin position onto zero world origin value.
```

<a id="sym-1296636"></a>

## FRepMovement::RebaseOntoLocalOrigin

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 299 · prototype

```
FVector FRepMovement::RebaseOntoLocalOrigin(const FVector & Location,const class UActorComponent * const WorldContextActorComponent)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326757)

Комментарий исходника

```
Rebase zero-origin position onto local world origin value based on an actor component's world.
```

<a id="sym-1296637"></a>

## FRepMovement::RebaseOntoZeroOrigin

Source/Runtime/Engine/Classes/Engine/ReplicatedState.h, строка 302 · prototype

```
FVector FRepMovement::RebaseOntoZeroOrigin(const FVector & Location,const class UActorComponent * const WorldContextActorComponent)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326758)

Комментарий исходника

```
Rebase local-origin position onto zero world origin value based on an actor component's world.
```

<a id="sym-1296638"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 45 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(UReplicationDriver *,FCreateReplicationDriver,UNetDriver *,const FURL &,UWorld *)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (UReplicationDriver *,FCreateReplicationDriver,UNetDriver *,const FURL &,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1296639"></a>

## UReplicationDriver::UReplicationDriver

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 54 · prototype

```
UReplicationDriver::UReplicationDriver()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340478)

<a id="sym-1296640"></a>

## UReplicationDriver::CreateReplicationDriver

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 57 · prototype

```
UReplicationDriver * UReplicationDriver::CreateReplicationDriver(UNetDriver * NetDriver,const FURL & URL,UWorld * World)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340479)

Комментарий исходника

```
This is the function UNetDriver calls to create its replication driver. It will invoke OnCreateReplicationDriver if set, otherwise will instantiate ReplicationDriverClassName from the NetDriver.
```

<a id="sym-1296641"></a>

## UReplicationDriver::CreateReplicationDriverDelegate

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 60 · prototype

```
FCreateReplicationDriver & UReplicationDriver::CreateReplicationDriverDelegate()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340480)

Комментарий исходника

```
Static delegate you can bind to override replication driver creation
```

<a id="sym-1296642"></a>

## UReplicationDriver::SetRepDriverWorld

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 65 · prototype

```
void UReplicationDriver::SetRepDriverWorld(UWorld * InWorld)
```

Явное объявление · строки 65–65

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296643"></a>

## UReplicationDriver::InitForNetDriver

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 68 · prototype

```
void UReplicationDriver::InitForNetDriver(UNetDriver * InNetDriver)
```

Явное объявление · строки 68–68

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296644"></a>

## UReplicationDriver::InitializeActorsInWorld

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 71 · prototype

```
void UReplicationDriver::InitializeActorsInWorld(UWorld * InWorld)
```

Явное объявление · строки 71–71

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296645"></a>

## UReplicationDriver::TearDown

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 73 · function

```
void UReplicationDriver::TearDown()
```

Передаёт управление MarkAsGarbage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает MarkAsGarbage()
```

<a id="sym-1296646"></a>

## UReplicationDriver::ResetGameWorldState

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 75 · prototype

```
void UReplicationDriver::ResetGameWorldState()
```

Явное объявление · строки 75–75

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296647"></a>

## UReplicationDriver::AddClientConnection

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 77 · prototype

```
void UReplicationDriver::AddClientConnection(UNetConnection * NetConnection)
```

Явное объявление · строки 77–77

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296648"></a>

## UReplicationDriver::RemoveClientConnection

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 79 · prototype

```
void UReplicationDriver::RemoveClientConnection(UNetConnection * NetConnection)
```

Явное объявление · строки 79–79

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296649"></a>

## UReplicationDriver::AddNetworkActor

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 81 · prototype

```
void UReplicationDriver::AddNetworkActor(AActor * Actor)
```

Явное объявление · строки 81–81

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296650"></a>

## UReplicationDriver::RemoveNetworkActor

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 83 · prototype

```
void UReplicationDriver::RemoveNetworkActor(AActor * Actor)
```

Явное объявление · строки 83–83

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296651"></a>

## UReplicationDriver::ForceNetUpdate

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 85 · prototype

```
void UReplicationDriver::ForceNetUpdate(AActor * Actor)
```

Явное объявление · строки 85–85

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296652"></a>

## UReplicationDriver::FlushNetDormancy

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 87 · prototype

```
void UReplicationDriver::FlushNetDormancy(AActor * Actor,bool WasDormInitial)
```

Явное объявление · строки 87–87

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296653"></a>

## UReplicationDriver::NotifyActorTearOff

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 89 · prototype

```
void UReplicationDriver::NotifyActorTearOff(AActor * Actor)
```

Явное объявление · строки 89–89

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296654"></a>

## UReplicationDriver::NotifyActorFullyDormantForConnection

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 91 · prototype

```
void UReplicationDriver::NotifyActorFullyDormantForConnection(AActor * Actor,UNetConnection * Connection)
```

Явное объявление · строки 91–91

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296655"></a>

## UReplicationDriver::NotifyActorDormancyChange

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 93 · prototype

```
void UReplicationDriver::NotifyActorDormancyChange(AActor * Actor,ENetDormancy OldDormancyState)
```

Явное объявление · строки 93–93

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296656"></a>

## UReplicationDriver::NotifyDestructionInfoCreated

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 96 · prototype

```
void UReplicationDriver::NotifyDestructionInfoCreated(AActor * Actor,FActorDestructionInfo & DestructionInfo)
```

Явное объявление · строки 96–96

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296657"></a>

## UReplicationDriver::NotifyActorRenamed

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 99 · prototype

```
void UReplicationDriver::NotifyActorRenamed(AActor * Actor,UObject * PreviousOuter,FName PreviousName)
```

Явное объявление · строки 99–99

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296658"></a>

## UReplicationDriver::SetRoleSwapOnReplicate

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 101 · prototype

```
void UReplicationDriver::SetRoleSwapOnReplicate(AActor * Actor,bool bSwapRoles)
```

Явное объявление · строки 101–101

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296659"></a>

## UReplicationDriver::ProcessRemoteFunction

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 104 · function

```
bool UReplicationDriver::ProcessRemoteFunction(class AActor * Actor,UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack,UObject * SubObject)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-1296660"></a>

## UReplicationDriver::ServerReplicateActors

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 107 · prototype

```
int32 UReplicationDriver::ServerReplicateActors(float DeltaSeconds)
```

Явное объявление · строки 107–107

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296661"></a>

## UReplicationDriver::PostTickDispatch

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 110 · function

```
void UReplicationDriver::PostTickDispatch()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1296662"></a>

## UReplicationConnectionDriver::NotifyActorChannelAdded

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 121 · prototype

```
void UReplicationConnectionDriver::NotifyActorChannelAdded(AActor * Actor,UActorChannel * Channel)
```

Явное объявление · строки 121–121

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296663"></a>

## UReplicationConnectionDriver::NotifyActorChannelRemoved

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 123 · prototype

```
void UReplicationConnectionDriver::NotifyActorChannelRemoved(AActor * Actor)
```

Явное объявление · строки 123–123

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296664"></a>

## UReplicationConnectionDriver::NotifyActorChannelCleanedUp

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 125 · prototype

```
void UReplicationConnectionDriver::NotifyActorChannelCleanedUp(UActorChannel * Channel)
```

Явное объявление · строки 125–125

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296665"></a>

## UReplicationConnectionDriver::NotifyAddDestructionInfo

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 127 · prototype

```
void UReplicationConnectionDriver::NotifyAddDestructionInfo(FActorDestructionInfo * DestructInfo)
```

Явное объявление · строки 127–127

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296666"></a>

## UReplicationConnectionDriver::NotifyAddDormantDestructionInfo

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 129 · prototype

```
void UReplicationConnectionDriver::NotifyAddDormantDestructionInfo(AActor * Actor)
```

Явное объявление · строки 129–129

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296667"></a>

## UReplicationConnectionDriver::NotifyRemoveDestructionInfo

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 131 · prototype

```
void UReplicationConnectionDriver::NotifyRemoveDestructionInfo(FActorDestructionInfo * DestructInfo)
```

Явное объявление · строки 131–131

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296668"></a>

## UReplicationConnectionDriver::NotifyResetDestructionInfo

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 133 · prototype

```
void UReplicationConnectionDriver::NotifyResetDestructionInfo()
```

Явное объявление · строки 133–133

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296669"></a>

## UReplicationConnectionDriver::NotifyClientVisibleLevelNamesAdd

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 135 · prototype

```
void UReplicationConnectionDriver::NotifyClientVisibleLevelNamesAdd(FName LevelName,UWorld * StreamingWorld)
```

Явное объявление · строки 135–135

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296670"></a>

## UReplicationConnectionDriver::NotifyClientVisibleLevelNamesRemove

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 137 · prototype

```
void UReplicationConnectionDriver::NotifyClientVisibleLevelNamesRemove(FName LevelName)
```

Явное объявление · строки 137–137

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1296671"></a>

## UReplicationConnectionDriver::TearDown

Source/Runtime/Engine/Classes/Engine/ReplicationDriver.h, строка 139 · function

```
void UReplicationConnectionDriver::TearDown()
```

Передаёт управление MarkAsGarbage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–139

```
139 Вызывает MarkAsGarbage()
```

<a id="sym-1296672"></a>

## URuntimeOptionsBase::URuntimeOptionsBase

Source/Runtime/Engine/Classes/Engine/RuntimeOptionsBase.h, строка 42 · prototype

```
URuntimeOptionsBase::URuntimeOptionsBase()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349098)

<a id="sym-1296673"></a>

## URuntimeOptionsBase::PostInitProperties

Source/Runtime/Engine/Classes/Engine/RuntimeOptionsBase.h, строка 45 · prototype

```
void URuntimeOptionsBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349102)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1296674"></a>

## URuntimeOptionsBase::PostReloadConfig

Source/Runtime/Engine/Classes/Engine/RuntimeOptionsBase.h, строка 46 · prototype

```
void URuntimeOptionsBase::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349103)

<a id="sym-1296675"></a>

## URuntimeOptionsBase::Get

Source/Runtime/Engine/Classes/Engine/RuntimeOptionsBase.h, строка 51 · function

```
const TRuntimeOptionsSubclass & URuntimeOptionsBase::Get()
```

Границы Ctags · строки 51–54

```
53 Возвращает *GetDefault<TRuntimeOptionsSubclass>()
```

<a id="sym-1296676"></a>

## URuntimeOptionsBase::ApplyCommandlineOverrides

Source/Runtime/Engine/Classes/Engine/RuntimeOptionsBase.h, строка 62 · prototype

```
void URuntimeOptionsBase::ApplyCommandlineOverrides()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349100)

Комментарий исходника

```
Applies overrides from the command line
```

<a id="sym-1296677"></a>

## URuntimeOptionsBase::RegisterSupportedConsoleVariables

Source/Runtime/Engine/Classes/Engine/RuntimeOptionsBase.h, строка 63 · prototype

```
void URuntimeOptionsBase::RegisterSupportedConsoleVariables(bool bDuringReload)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349101)

<a id="sym-1296678"></a>

## URuntimeOptionsBase::InitializeRuntimeOptions

Source/Runtime/Engine/Classes/Engine/RuntimeOptionsBase.h, строка 64 · prototype

```
void URuntimeOptionsBase::InitializeRuntimeOptions()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349099)

<a id="sym-1296679"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FSCSNodeNameChanged,const FName &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FSCSNodeNameChanged,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1296680"></a>

## USCS_Node::Serialize

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 85 · prototype

```
void USCS_Node::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349125)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1296681"></a>

## USCS_Node::PostLoad

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 86 · prototype

```
void USCS_Node::PostLoad()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349126)

<a id="sym-1296682"></a>

## USCS_Node::ValidateGuid

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 95 · prototype

```
void USCS_Node::ValidateGuid()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349132)

Комментарий исходника

```
Make sure, the guid is proper - backward compatibility
```

<a id="sym-1296683"></a>

## USCS_Node::IsDataValid

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 98 · prototype

```
EDataValidationResult USCS_Node::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349133)

Комментарий исходника

```
Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-1296684"></a>

## USCS_Node::ExecuteNodeOnActor

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 111 · prototype

```
UActorComponent * USCS_Node::ExecuteNodeOnActor(AActor * Actor,USceneComponent * ParentComponent,const FTransform * RootTransform,const struct FRotationConversionCache * RootRelativeRotationCache,bool bIsDefaultTransform,ESpawnActorScaleMethod TransformScaleMethod=ESpawnActorScaleMethod::OverrideRootScale)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349107)

Комментарий исходника

```
Create the specified component on the actor, then call action on children

@param Actor					The actor instance for which to create a new component based on the template encapsulated by this node.
@param ParentComponent		If non-NULL, the component to which the new component should be attached as a child. If NULL, the new component will not be attached to anything.
@param RootTransform			The transform to apply if this node turns out to be the root component of the actor instance.
@param RootRelativeRotationCache Optional rotation cache to use if this node turns out to be the root component of the actor instance.
@param bIsDefaultTransform	Indicates whether or not the given transform is a "default" transform, in which case it can be overridden by template defaults.
@return The new component instance that was created, or NULL on failure.
```

<a id="sym-1296685"></a>

## USCS_Node::GetActualComponentTemplate

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 114 · prototype

```
UActorComponent * USCS_Node::GetActualComponentTemplate(class UBlueprintGeneratedClass * ActualBPGC) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349105)

Комментарий исходника

```
Return the actual component template used in the BPGC. The template can be overridden in a child.
```

<a id="sym-1296686"></a>

## USCS_Node::GetActualComponentTemplateData

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 117 · prototype

```
const FBlueprintCookedComponentInstancingData * USCS_Node::GetActualComponentTemplateData(class UBlueprintGeneratedClass * ActualBPGC) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349106)

Комментарий исходника

```
Return component template instancing data if cooked for the BPGC, as overridden template data can be cooked out for a child.
```

<a id="sym-1296687"></a>

## USCS_Node::GetAllNodes

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 120 · prototype

```
TArray<USCS_Node * > USCS_Node::GetAllNodes()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349108)

Комментарий исходника

```
Returns an array containing this node and all children below it
```

<a id="sym-1296688"></a>

## USCS_Node::GetChildNodes

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 123 · function

```
const TArray<USCS_Node * > & USCS_Node::GetChildNodes() const
```

Границы Ctags · строки 123–123

```
123 Возвращает ChildNodes
```

<a id="sym-1296689"></a>

## USCS_Node::AddChildNode

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 126 · prototype

```
void USCS_Node::AddChildNode(USCS_Node * InNode,bool bAddToAllNodes=true)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349109)

Комментарий исходника

```
Adds the given node as a child node
```

<a id="sym-1296690"></a>

## USCS_Node::RemoveChildNode

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 129 · prototype

```
void USCS_Node::RemoveChildNode(USCS_Node * InNode,bool bRemoveFromAllNodes=true)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349111)

Комментарий исходника

```
Removes the child node at the given index
```

<a id="sym-1296691"></a>

## USCS_Node::RemoveChildNodeAt

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 132 · prototype

```
void USCS_Node::RemoveChildNodeAt(int32 ChildIndex,bool bRemoveFromAllNodes=true)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349110)

Комментарий исходника

```
Removes the child node at the given index
```

<a id="sym-1296692"></a>

## USCS_Node::MoveChildNodes

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 135 · prototype

```
void USCS_Node::MoveChildNodes(USCS_Node * SourceNode,int32 InsertLocation=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349112)

Комментарий исходника

```
Moves a list of nodes from their current list to this node's ChildNode list
```

<a id="sym-1296693"></a>

## USCS_Node::GetAllNodes

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 138 · prototype

```
TArray<const USCS_Node * > USCS_Node::GetAllNodes() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349113)

Комментарий исходника

```
Returns an array containing this node and all children below it
```

<a id="sym-1296694"></a>

## USCS_Node::IsChildOf

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 141 · prototype

```
bool USCS_Node::IsChildOf(USCS_Node * TestParent)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349114)

Комментарий исходника

```
See if this node is a child of the supplied parent
```

<a id="sym-1296695"></a>

## USCS_Node::PreloadChain

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 144 · prototype

```
void USCS_Node::PreloadChain()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349115)

Комментарий исходника

```
Preloads the node, and all its child nodes recursively
```

<a id="sym-1296696"></a>

## USCS_Node::IsRootNode

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 147 · prototype

```
bool USCS_Node::IsRootNode() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349116)

Комментарий исходника

```
See if this node is the root
```

<a id="sym-1296697"></a>

## USCS_Node::GetVariableName

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 150 · function

```
FName USCS_Node::GetVariableName() const
```

AST · строки 150–153

```
152 Возвращает InternalVariableName
```

<a id="sym-1296698"></a>

## USCS_Node::SetVariableName

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 156 · prototype

```
void USCS_Node::SetVariableName(const FName & NewName,bool bRenameTemplate=true)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349118)

Комментарий исходника

```
Set name of the variable we should create for this component instance
```

<a id="sym-1296699"></a>

## USCS_Node::GetSCS

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 159 · function

```
class:USimpleConstructionScript * USCS_Node::GetSCS() const
```

AST · строки 159–162

```
161 Возвращает CastChecked<USimpleConstructionScript>(GetOuter())
```

<a id="sym-1296700"></a>

## USCS_Node::SetOnNameChanged

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 166 · prototype

```
void USCS_Node::SetOnNameChanged(const FSCSNodeNameChanged & OnChange)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349120)

Комментарий исходника

```
Set delegate to call when name is modified externally
```

<a id="sym-1296701"></a>

## USCS_Node::NameWasModified

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 169 · prototype

```
void USCS_Node::NameWasModified()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349119)

Комментарий исходника

```
Signal back to the SCS that variable name was modified by an external part of program
```

<a id="sym-1296702"></a>

## USCS_Node::SetMetaData

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 173 · prototype

```
void USCS_Node::SetMetaData(FName Key,FString Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349123)

Комментарий исходника

```
Set a metadata value on the SCS_Node
```

<a id="sym-1296703"></a>

## USCS_Node::GetMetaData

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 176 · prototype

```
const FString & USCS_Node::GetMetaData(FName Key) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349122)

Комментарий исходника

```
Gets a metadata value on the SCS_Node; asserts if the value isn't present.  Check for validiy using FindMetaDataEntryIndexForKey.
```

<a id="sym-1296704"></a>

## USCS_Node::RemoveMetaData

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 179 · prototype

```
void USCS_Node::RemoveMetaData(FName Key)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349124)

Комментарий исходника

```
Clear metadata value on the SCS_Node
```

<a id="sym-1296705"></a>

## USCS_Node::FindMetaDataEntryIndexForKey

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 182 · prototype

```
int32 USCS_Node::FindMetaDataEntryIndexForKey(FName Key) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349121)

Комментарий исходника

```
Find the index in the array of a SCS_Node entry
```

<a id="sym-1296706"></a>

## USCS_Node::SetParent

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 186 · prototype

```
void USCS_Node::SetParent(USCS_Node * InParentNode)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349127)

Комментарий исходника

```
Sets parent component attributes based on the given SCS node
```

<a id="sym-1296707"></a>

## USCS_Node::SetParent

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 189 · prototype

```
void USCS_Node::SetParent(const USceneComponent * InParentComponent)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349128)

Комментарий исходника

```
Sets parent component attributes based on the given component instance
```

<a id="sym-1296708"></a>

## USCS_Node::GetParentComponentTemplate

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 192 · prototype

```
USceneComponent * USCS_Node::GetParentComponentTemplate(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349129)

Комментарий исходника

```
Finds and returns the parent component template through the given Blueprint
```

<a id="sym-1296709"></a>

## USCS_Node::GetParentComponentTemplate

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 195 · prototype

```
USceneComponent * USCS_Node::GetParentComponentTemplate(UBlueprintGeneratedClass * BPGC) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349130)

Комментарий исходника

```
Finds and returns the parent component template through the given BPGC
```

<a id="sym-1296710"></a>

## USCS_Node::SaveToTransactionBuffer

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 198 · prototype

```
void USCS_Node::SaveToTransactionBuffer()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349131)

Комментарий исходника

```
Saves the current state of SimpleConstructionScript and its nodes to the transaction buffer.
```

<a id="sym-1296711"></a>

## USCS_Node::RenameComponentTemplate

Source/Runtime/Engine/Classes/Engine/SCS_Node.h, строка 203 · prototype

```
void USCS_Node::RenameComponentTemplate(UActorComponent * ComponentTemplate,const FName & NewName)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349117)

Комментарий исходника

```
Helper method to rename the given component template along with any instances
```

<a id="sym-1296712"></a>

## FColorGradePerRangeSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 141 · prototype

```
FColorGradePerRangeSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296713"></a>

## FColorGradePerRangeSettings::FColorGradePerRangeSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 160 · function

```
FColorGradePerRangeSettings::FColorGradePerRangeSettings()
```

AST · строки 160–167

```
162 Записывает в Saturation значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
163 Записывает в Contrast значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
164 Записывает в Gamma значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
165 Записывает в Gain значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
166 Записывает в Offset значение FVector4(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-1296714"></a>

## FColorGradingSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 173 · prototype

```
FColorGradingSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296715"></a>

## FColorGradingSettings::FColorGradingSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 197 · function

```
FColorGradingSettings::FColorGradingSettings()
```

AST · строки 197–202

```
199 Записывает в ShadowsMax значение 0.09f
200 Записывает в HighlightsMin значение 0.5f
201 Записывает в HighlightsMax значение 1.0f
```

<a id="sym-1296716"></a>

## FColorGradingSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 205 · prototype

```
void FColorGradingSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349270)

Комментарий исходника

```
Exports to post process settings with overrides.
```

<a id="sym-1296717"></a>

## FFilmStockSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 211 · prototype

```
FFilmStockSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296718"></a>

## FFilmStockSettings::FFilmStockSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 230 · function

```
FFilmStockSettings::FFilmStockSettings()
```

AST · строки 230–237

```
232 Записывает в Slope значение 0.88f
233 Записывает в Toe значение 0.55f
234 Записывает в Shoulder значение 0.26f
235 Записывает в BlackClip значение 0.0f
236 Записывает в WhiteClip значение 0.04f
```

<a id="sym-1296719"></a>

## FFilmStockSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 240 · prototype

```
void FFilmStockSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349271)

Комментарий исходника

```
Exports to post process settings with overrides.
```

<a id="sym-1296720"></a>

## FGaussianSumBloomSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 246 · prototype

```
FGaussianSumBloomSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296721"></a>

## FGaussianSumBloomSettings::FGaussianSumBloomSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 339 · function

```
FGaussianSumBloomSettings::FGaussianSumBloomSettings()
```

AST · строки 339–357

```
341 Записывает в Intensity значение 1.0f
342 Записывает в Threshold значение -1.0f
344 Записывает в SizeScale значение 4.0
345 Записывает в Filter1Tint значение FLinearColor(0.3465f, 0.3465f, 0.3465f)
346 Записывает в Filter1Size значение 0.3f
347 Записывает в Filter2Tint значение FLinearColor(0.138f, 0.138f, 0.138f)
348 Записывает в Filter2Size значение 1.0f
349 Записывает в Filter3Tint значение FLinearColor(0.1176f, 0.1176f, 0.1176f)
350 Записывает в Filter3Size значение 2.0f
351 Записывает в Filter4Tint значение FLinearColor(0.066f, 0.066f, 0.066f)
352 Записывает в Filter4Size значение 10.0f
353 Записывает в Filter5Tint значение FLinearColor(0.066f, 0.066f, 0.066f)
354 Записывает в Filter5Size значение 30.0f
355 Записывает в Filter6Tint значение FLinearColor(0.061f, 0.061f, 0.061f)
356 Записывает в Filter6Size значение 64.0f
```

<a id="sym-1296722"></a>

## FGaussianSumBloomSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 360 · prototype

```
void FGaussianSumBloomSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349272)

Комментарий исходника

```
Exports to post process settings with overrides.
```

<a id="sym-1296723"></a>

## FConvolutionBloomSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 366 · prototype

```
FConvolutionBloomSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296724"></a>

## FConvolutionBloomSettings::FConvolutionBloomSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 406 · function

```
FConvolutionBloomSettings::FConvolutionBloomSettings()
```

AST · строки 406–417

```
408 Записывает в Intensity значение 1.0f
409 Записывает в Texture значение nullptr
410 Записывает в ScatterDispersion значение 1.0f
411 Записывает в Size значение 1.f
412 Записывает в CenterUV значение FVector2D(0.5f, 0.5f)
413 Записывает в PreFilterMin значение 7.f
414 Записывает в PreFilterMax значение 15000.f
415 Записывает в PreFilterMult значение 15.f
416 Записывает в BufferScale значение 0.133f
```

<a id="sym-1296725"></a>

## FConvolutionBloomSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 420 · prototype

```
void FConvolutionBloomSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349273)

Комментарий исходника

```
Exports to post process settings with overrides.
```

<a id="sym-1296726"></a>

## FLensBloomSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 426 · prototype

```
FLensBloomSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296727"></a>

## FLensBloomSettings::FLensBloomSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 445 · function

```
FLensBloomSettings::FLensBloomSettings()
```

AST · строки 445–449

```
447 Записывает в Intensity значение 0.675f
448 Записывает в Method значение BM_SOG
```

<a id="sym-1296728"></a>

## FLensBloomSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 452 · prototype

```
void FLensBloomSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349274)

Комментарий исходника

```
Exports to post process settings with overrides.
```

<a id="sym-1296729"></a>

## FLensBloomSettings::Serialize

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 453 · prototype

```
bool FLensBloomSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349275)

<a id="sym-1296730"></a>

## FLensBloomSettings::PostSerialize

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 454 · prototype

```
void FLensBloomSettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349276)

<a id="sym-1296731"></a>

## FLensImperfectionSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 471 · prototype

```
FLensImperfectionSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296732"></a>

## FLensImperfectionSettings::FLensImperfectionSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 488 · function

```
FLensImperfectionSettings::FLensImperfectionSettings()
```

AST · строки 488–493

```
490 Записывает в DirtMask значение nullptr
491 Записывает в DirtMaskIntensity значение 0.0f
492 Записывает в DirtMaskTint значение FLinearColor(0.5f, 0.5f, 0.5f)
```

<a id="sym-1296733"></a>

## FLensImperfectionSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 496 · prototype

```
void FLensImperfectionSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349277)

Комментарий исходника

```
Exports to post process settings with overrides.
```

<a id="sym-1296734"></a>

## FLensSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 502 · prototype

```
FLensSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296735"></a>

## FLensSettings::FLensSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 516 · function

```
FLensSettings::FLensSettings()
```

Выполняет присваивание ChromaticAberration из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 516–519

```
518 Записывает в ChromaticAberration значение 0.0f
```

<a id="sym-1296736"></a>

## FLensSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 522 · prototype

```
void FLensSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349278)

Комментарий исходника

```
Exports to post process settings with overrides.
```

<a id="sym-1296737"></a>

## FCameraExposureSettings::FCameraExposureSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 620 · prototype

```
FCameraExposureSettings::FCameraExposureSettings()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349279)

<a id="sym-1296738"></a>

## FCameraExposureSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 623 · prototype

```
void FCameraExposureSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349280)

Комментарий исходника

```
Exports to post process settings with overrides.
```

<a id="sym-1296739"></a>

## FMatteBoxFlag::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 629 · prototype

```
FMatteBoxFlag::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296740"></a>

## FMatteBoxFlag::FMatteBoxFlag

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 643 · function

```
FMatteBoxFlag::FMatteBoxFlag()
```

AST · строки 643–647

```
644 Инициализирует — : Pitch(0) , Roll(0) , Length(0)
647 Пустое тело функции.
```

<a id="sym-1296741"></a>

## FWeightedBlendable::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 653 · prototype

```
FWeightedBlendable::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296742"></a>

## FWeightedBlendable::FWeightedBlendable

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 664 · function

```
FWeightedBlendable::FWeightedBlendable()
```

AST · строки 664–668

```
665 Инициализирует — : Weight(-1) , Object(0)
667 Пустое тело функции.
```

<a id="sym-1296743"></a>

## FWeightedBlendable::FWeightedBlendable

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 672 · function

```
FWeightedBlendable::FWeightedBlendable(float InWeight,UObject * InObject)
```

AST · строки 672–676

```
673 Инициализирует — : Weight(InWeight) , Object(InObject)
675 Пустое тело функции.
```

<a id="sym-1296744"></a>

## FWeightedBlendables::FWeightedBlendables

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 687 · function

```
FWeightedBlendables::FWeightedBlendables()
```

AST · строки 687–687

```
687 Пустое тело функции.
```

<a id="sym-1296745"></a>

## FWeightedBlendables::FWeightedBlendables

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 688 · function

```
FWeightedBlendables::FWeightedBlendables(const TArray<FWeightedBlendable> & InArray)
```

AST · строки 688–688

```
688 Инициализирует — : Array(InArray)
688 Пустое тело функции.
```

<a id="sym-1296746"></a>

## FPostProcessSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 713 · prototype

```
FPostProcessSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296747"></a>

## FPostProcessSettings::OnAfterLoad

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2590 · function

```
void FPostProcessSettings::OnAfterLoad()
```

AST с фрагментами · строки 2590–2633

```
2592 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for(int32 i = 0, count = Blendables_DEPRECATED.Num();
2593 Операция — i < count
2593 Фрагмент с неоднозначным синтаксисом — ++i)
2595 Если (Blendables_DEPRECATED[i])
2597   Объявляет — FWeightedBlendable Element(1.0f, Blendables_DEPRECATED[i]);
2598   Вызывает WeightedBlendables.Array.Add(Element)
2601 Вызывает Blendables_DEPRECATED.Empty()
2603 Если (bOverride_BloomConvolutionPreFilter_DEPRECATED)
2605   Записывает в bOverride_BloomConvolutionPreFilterMin значение bOverride_BloomConvolutionPreFilter_DEPRECATED
2606   Записывает в bOverride_BloomConvolutionPreFilterMax значение bOverride_BloomConvolutionPreFilter_DEPRECATED
2607   Записывает в bOverride_BloomConvolutionPreFilterMult значение bOverride_BloomConvolutionPreFilter_DEPRECATED
2609 Если (BloomConvolutionPreFilter_DEPRECATED.X > -1.f)
2611   Записывает в BloomConvolutionPreFilterMin значение BloomConvolutionPreFilter_DEPRECATED.X
2612   Записывает в BloomConvolutionPreFilterMax значение BloomConvolutionPreFilter_DEPRECATED.Y
2613   Записывает в BloomConvolutionPreFilterMult значение BloomConvolutionPreFilter_DEPRECATED.Z
2616 Если (bOverride_LocalExposureContrastScale_DEPRECATED)
2618   Записывает в bOverride_LocalExposureHighlightContrastScale значение bOverride_LocalExposureContrastScale_DEPRECATED
2619   Записывает в bOverride_LocalExposureShadowContrastScale значение bOverride_LocalExposureContrastScale_DEPRECATED
2621 Если (LocalExposureContrastScale_DEPRECATED != 1.0f)
2623   Записывает в LocalExposureHighlightContrastScale значение LocalExposureContrastScale_DEPRECATED
2624   Записывает в LocalExposureShadowContrastScale значение LocalExposureContrastScale_DEPRECATED
2627 Если (bOverride_FilmGrainTexelSize_DEPRECATED)
2629   Записывает в bOverride_FilmGrainScale значение true
2630   Записывает в FilmGrainScale значение FVector2f(FilmGrainTexelSize_DEPRECATED, FilmGrainTexelSize_DEPRECATED)
2632 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296748"></a>

## FPostProcessSettings::AddBlendable

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2639 · function

```
void FPostProcessSettings::AddBlendable(TScriptInterface<IBlendableInterface> InBlendableObject,float InWeight)
```

AST · строки 2639–2657

```
2642 Если (UObject* Object = InBlendableObject.GetObject())
2644   Цикл — for (int32 i = 0, count = WeightedBlendables.Array.Num(); i < count; ++i)
2646     Если (WeightedBlendables.Array[i].Object == Object)
2648       Записывает в WeightedBlendables.Array[i].Weight значение InWeight
2650       Завершает вызов без значения
2655   Вызывает WeightedBlendables.Array.Add(FWeightedBlendable(InWeight, Object))
```

<a id="sym-1296749"></a>

## FPostProcessSettings::RemoveBlendable

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2660 · function

```
void FPostProcessSettings::RemoveBlendable(TScriptInterface<IBlendableInterface> InBlendableObject)
```

AST · строки 2660–2675

```
2662 Если (UObject* Object = InBlendableObject.GetObject())
2664   Цикл — for (int32 i = 0, count = WeightedBlendables.Array.Num(); i < count; ++i)
2666     Если (WeightedBlendables.Array[i].Object == Object)
2669       Вызывает WeightedBlendables.Array.RemoveAt(i)
2670       Операция — --i
2671       Операция — --count
```

<a id="sym-1296750"></a>

## FPostProcessSettings::FPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2678 · prototype

```
FPostProcessSettings::FPostProcessSettings()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349283)

Комментарий исходника

```
good start values for a new volume, by default no value is overriding
```

<a id="sym-1296751"></a>

## FPostProcessSettings::FPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2682 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPostProcessSettings::FPostProcessSettings(const FPostProcessSettings &)
```

Явное объявление · строки 2682–2682

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296752"></a>

## FPostProcessSettings::FPostProcessSettings

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2683 · prototype

```
FPostProcessSettings::FPostProcessSettings(FPostProcessSettings &&)
```

Явное объявление · строки 2683–2683

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1296753"></a>

## FPostProcessSettings::operator =

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2684 · prototype

```
FPostProcessSettings & FPostProcessSettings::operator =(const FPostProcessSettings &)
```

Явное объявление · строки 2684–2684

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1296754"></a>

## FPostProcessSettings::operator =

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2685 · prototype

```
FPostProcessSettings & FPostProcessSettings::operator =(FPostProcessSettings &&)
```

Явное объявление · строки 2685–2685

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1296755"></a>

## FPostProcessSettings::SetBaseValues

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2692 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FPostProcessSettings::SetBaseValues()
```

AST · строки 2692–2698

```
2694 Записывает в *this значение FPostProcessSettings()
2696 Записывает в AmbientCubemapIntensity значение 0.0f
2697 Записывает в ColorGradingIntensity значение 0.0f
```

<a id="sym-1296756"></a>

## FPostProcessSettings::GetDefault

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2705 · prototype

```
const FPostProcessSettings & FPostProcessSettings::GetDefault()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349287)

Комментарий исходника

```
Get the default post-process settings
```

<a id="sym-1296757"></a>

## FPostProcessSettings::Serialize

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2708 · prototype

```
bool FPostProcessSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349284)

<a id="sym-1296758"></a>

## FPostProcessSettings::PostSerialize

Source/Runtime/Engine/Classes/Engine/Scene.h, строка 2709 · prototype

```
void FPostProcessSettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349286)

<a id="sym-1296759"></a>

## ASceneCapture::Serialize

Source/Runtime/Engine/Classes/Engine/SceneCapture.h, строка 30 · prototype

```
void ASceneCapture::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322010)

<a id="sym-1296760"></a>

## ASceneCapture::PostLoad

Source/Runtime/Engine/Classes/Engine/SceneCapture.h, строка 31 · prototype

```
void ASceneCapture::PostLoad()
```

[Разбор связанной реализации](symbols-1323.md#sym-1322009)

<a id="sym-1296761"></a>

## ASceneCapture::GetMeshComp

Source/Runtime/Engine/Classes/Engine/SceneCapture.h, строка 35 · function

```
class:UStaticMeshComponent * ASceneCapture::GetMeshComp() const
```

AST с фрагментами · строки 35–40

```
37 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MeshComp_DEPRECATED;
39 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296762"></a>

## ASceneCapture2D::OnInterpToggle

Source/Runtime/Engine/Classes/Engine/SceneCapture2D.h, строка 27 · prototype

```
void ASceneCapture2D::OnInterpToggle(bool bEnable)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322012)

<a id="sym-1296763"></a>

## ASceneCapture2D::CalcCamera

Source/Runtime/Engine/Classes/Engine/SceneCapture2D.h, строка 29 · prototype

```
void ASceneCapture2D::CalcCamera(float DeltaTime,struct FMinimalViewInfo & OutMinimalViewInfo)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322013)

<a id="sym-1296764"></a>

## ASceneCapture2D::GetCaptureComponent2D

Source/Runtime/Engine/Classes/Engine/SceneCapture2D.h, строка 32 · function

```
class:USceneCaptureComponent2D * ASceneCapture2D::GetCaptureComponent2D() const
```

AST · строки 32–32

```
32 Возвращает CaptureComponent2D
```

<a id="sym-1296765"></a>

## ASceneCaptureCube::OnInterpToggle

Source/Runtime/Engine/Classes/Engine/SceneCaptureCube.h, строка 27 · prototype

```
void ASceneCaptureCube::OnInterpToggle(bool bEnable)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322015)

<a id="sym-1296766"></a>

## ASceneCaptureCube::GetCaptureComponentCube

Source/Runtime/Engine/Classes/Engine/SceneCaptureCube.h, строка 30 · function

```
class:USceneCaptureComponentCube * ASceneCaptureCube::GetCaptureComponentCube() const
```

AST · строки 30–30

```
30 Возвращает CaptureComponentCube
```

<a id="sym-1296767"></a>

## UScriptViewportClient::UScriptViewportClient

Source/Runtime/Engine/Classes/Engine/ScriptViewportClient.h, строка 23 · prototype

```
UE_API UScriptViewportClient::UScriptViewportClient(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349569)

<a id="sym-1296768"></a>

## UScriptViewportClient::GetWorld

Source/Runtime/Engine/Classes/Engine/ScriptViewportClient.h, строка 25 · prototype

```
UE_API UWorld * UScriptViewportClient::GetWorld() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349570)

<a id="sym-1296769"></a>

## AServerStatReplicator::Tick

Source/Runtime/Engine/Classes/Engine/ServerStatReplicator.h, строка 218 · prototype

```
void AServerStatReplicator::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326770)

<a id="sym-1296770"></a>

## AServerStatReplicator::BeginPlay

Source/Runtime/Engine/Classes/Engine/ServerStatReplicator.h, строка 219 · prototype

```
void AServerStatReplicator::BeginPlay()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326771)

<a id="sym-1296771"></a>

## AServerStatReplicator::Destroyed

Source/Runtime/Engine/Classes/Engine/ServerStatReplicator.h, строка 220 · prototype

```
void AServerStatReplicator::Destroyed()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326772)

<a id="sym-1296772"></a>

## USimpleConstructionScript::Serialize

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 26 · prototype

```
void USimpleConstructionScript::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350511)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1296773"></a>

## USimpleConstructionScript::PostLoad

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 27 · prototype

```
void USimpleConstructionScript::PostLoad()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350515)

<a id="sym-1296774"></a>

## USimpleConstructionScript::PreloadChain

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 30 · prototype

```
void USimpleConstructionScript::PreloadChain()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350514)

<a id="sym-1296775"></a>

## USimpleConstructionScript::FixupRootNodeParentReferences

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 33 · prototype

```
void USimpleConstructionScript::FixupRootNodeParentReferences()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350524)

Комментарий исходника

```
Ensures that all root node parent references are still valid and clears the reference if not
```

<a id="sym-1296776"></a>

## USimpleConstructionScript::RegisterInstancedComponent

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 36 · prototype

```
void USimpleConstructionScript::RegisterInstancedComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350525)

Комментарий исходника

```
Helper method to register instanced components post-construction
```

<a id="sym-1296777"></a>

## USimpleConstructionScript::ExecuteScriptOnActor

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 47 · prototype

```
void USimpleConstructionScript::ExecuteScriptOnActor(AActor * Actor,const TInlineComponentArray<USceneComponent * > & NativeSceneComponents,const FTransform & RootTransform,const FRotationConversionCache * RootRelativeRotationCache,bool bIsDefaultTransform,ESpawnActorScaleMethod TransformScaleMethod=ESpawnActorScaleMethod::OverrideRootScale)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350526)

Комментарий исходника

```
Execute this script on the supplied actor, creating components 

@param Actor					The actor instance to execute the script on.
@param NativeSceneComponents	The set of native scene components from the actor that SCS nodes can parent to when instanced.
@param RootTransform			The transform to apply to the root scene component of the actor instance if defined in this script.
@param RootRelativeRotationCache Optional rotation cache to use when applying the transform to the root component.
@param bIsDefaultTransform	Indicates whether or not the given transform is a "default" transform, in which case it can be overridden by template defaults.
```

<a id="sym-1296778"></a>

## USimpleConstructionScript::CreateNameToSCSNodeMap

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 50 · prototype

```
void USimpleConstructionScript::CreateNameToSCSNodeMap()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350527)

Комментарий исходника

```
Create the map from names to SCS_Nodes to improve FindSCSNode performance during construction script execution
```

<a id="sym-1296779"></a>

## USimpleConstructionScript::RemoveNameToSCSNodeMap

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 53 · prototype

```
void USimpleConstructionScript::RemoveNameToSCSNodeMap()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350528)

Комментарий исходника

```
Remove the map from names to SCS_Nodes
```

<a id="sym-1296780"></a>

## USimpleConstructionScript::GetBlueprint

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 57 · prototype

```
class:UBlueprint * USimpleConstructionScript::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350529)

Комментарий исходника

```
Return the Blueprint associated with this SCS instance
```

<a id="sym-1296781"></a>

## USimpleConstructionScript::GetSceneRootComponentTemplate

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 64 · prototype

```
USceneComponent * USimpleConstructionScript::GetSceneRootComponentTemplate(bool bShouldUseDefaultRoot=false,USCS_Node ** OutSCSNode=nullptr) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350543)

Комментарий исходника

```
Helper function to find the current scene root component template and optionally the owning SCS node 
@param bShouldUseDefaultRoot  Whether the default scene root, if already in the root node set, should be used (note this will return null in that case because of the expectations of other calling code)
@param OutSCSNode             If not-null, the SCSNode for the scene root component will be returned in this variable
```

<a id="sym-1296782"></a>

## USimpleConstructionScript::SaveToTransactionBuffer

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 67 · prototype

```
void USimpleConstructionScript::SaveToTransactionBuffer()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350530)

Комментарий исходника

```
Saves the current state of SimpleConstructionScript and its nodes to the transaction buffer.
```

<a id="sym-1296783"></a>

## USimpleConstructionScript::GetOwnerClass

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 71 · prototype

```
class:UClass * USimpleConstructionScript::GetOwnerClass() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350531)

Комментарий исходника

```
Return the Blueprint associated with this SCS instance
```

<a id="sym-1296784"></a>

## USimpleConstructionScript::GetParentClass

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 74 · prototype

```
class:UClass * USimpleConstructionScript::GetParentClass() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350532)

Комментарий исходника

```
Return the parent class of the SCS owner class
```

<a id="sym-1296785"></a>

## USimpleConstructionScript::GetAllNodes

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 78 · prototype

```
const TArray<USCS_Node * > & USimpleConstructionScript::GetAllNodes() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350533)

Комментарий исходника

```
Return all nodes in tree as a flat list
```

<a id="sym-1296786"></a>

## USimpleConstructionScript::GetAllNodes

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 80 · function

```
const TArray<USCS_Node * > & USimpleConstructionScript::GetAllNodes() const
```

Границы Ctags · строки 80–80

```
80 Возвращает AllNodes
```

<a id="sym-1296787"></a>

## USimpleConstructionScript::GetRootNodes

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 84 · function

```
const TArray<USCS_Node * > & USimpleConstructionScript::GetRootNodes() const
```

Границы Ctags · строки 84–84

```
84 Возвращает RootNodes
```

<a id="sym-1296788"></a>

## USimpleConstructionScript::GetDefaultSceneRootNode

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 87 · function

```
const class USCS_Node * USimpleConstructionScript::GetDefaultSceneRootNode() const
```

AST · строки 87–87

```
87 Возвращает DefaultSceneRootNode
```

<a id="sym-1296789"></a>

## USimpleConstructionScript::GetDefaultSceneRootNode

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 89 · function

```
class:USCS_Node * USimpleConstructionScript::GetDefaultSceneRootNode()
```

AST · строки 89–89

```
89 Возвращает DefaultSceneRootNode
```

<a id="sym-1296790"></a>

## USimpleConstructionScript::AddNode

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 92 · prototype

```
void USimpleConstructionScript::AddNode(USCS_Node * Node)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350536)

Комментарий исходника

```
Adds this node to the root set
```

<a id="sym-1296791"></a>

## USimpleConstructionScript::RemoveNode

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 99 · prototype

```
void USimpleConstructionScript::RemoveNode(USCS_Node * Node,bool bValidateSceneRootNodes=true)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350537)

Комментарий исходника

```
Remove this node from the script
@param Node							The node to remove.
@param bValidateSceneRootNodes		Whether to validate scene root nodes after removing the node. Set to false if there are other operations that need to occur before validating.
```

<a id="sym-1296792"></a>

## USimpleConstructionScript::RemoveNodeAndPromoteChildren

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 102 · prototype

```
void USimpleConstructionScript::RemoveNodeAndPromoteChildren(USCS_Node * Node)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350539)

Комментарий исходника

```
Remove this node from the script and if it's the root, promote its first child to replace it
```

<a id="sym-1296793"></a>

## USimpleConstructionScript::FindParentNode

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 105 · prototype

```
USCS_Node * USimpleConstructionScript::FindParentNode(USCS_Node * InNode) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350540)

Комментарий исходника

```
Find the parent node of this one. Returns NULL if node is not in tree or if is root
```

<a id="sym-1296794"></a>

## USimpleConstructionScript::FindSCSNode

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 108 · prototype

```
USCS_Node * USimpleConstructionScript::FindSCSNode(const FName InName) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350541)

Комментарий исходника

```
Find the SCS_Node node by name and return it if found
```

<a id="sym-1296795"></a>

## USimpleConstructionScript::FindSCSNodeByGuid

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 111 · prototype

```
USCS_Node * USimpleConstructionScript::FindSCSNodeByGuid(const FGuid Guid) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350542)

Комментарий исходника

```
Find the SCS_Node node by name and return it if found
```

<a id="sym-1296796"></a>

## USimpleConstructionScript::ValidateSceneRootNodes

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 114 · prototype

```
void USimpleConstructionScript::ValidateSceneRootNodes()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350544)

Комментарий исходника

```
Checks the root node set for scene components and ensures that it is valid (e.g. after a removal)
```

<a id="sym-1296797"></a>

## USimpleConstructionScript::IsDataValid

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 118 · prototype

```
EDataValidationResult USimpleConstructionScript::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350545)

Комментарий исходника

```
Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-1296798"></a>

## USimpleConstructionScript::GetReregisterContext

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 121 · function

```
FStaticMeshComponentBulkReregisterContext * USimpleConstructionScript::GetReregisterContext() const
```

AST · строки 121–121

```
121 Возвращает ReregisterContext
```

<a id="sym-1296799"></a>

## USimpleConstructionScript::FindPromotableChildNodeIndex

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 149 · prototype

```
int32 USimpleConstructionScript::FindPromotableChildNodeIndex(USCS_Node * InParentNode) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350538)

Комментарий исходника

```
Helper function to find an appropriate child node index that can be promoted to the parent's level
```

<a id="sym-1296800"></a>

## USimpleConstructionScript::FixupSceneNodeHierarchy

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 156 · prototype

```
void USimpleConstructionScript::FixupSceneNodeHierarchy()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350516)

Комментарий исходника

```
Helper function to repair invalid SCS hierarchies (like when a 
Blueprint's super class has had all it components removed, and one of  
this Blueprint's components is promoted to scene root).
```

<a id="sym-1296801"></a>

## USimpleConstructionScript::GenerateListOfExistingNames

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 160 · prototype

```
void USimpleConstructionScript::GenerateListOfExistingNames(TSet<FName> & CurrentNames) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350546)

Комментарий исходника

```
Helper function for generating list of currently used names
```

<a id="sym-1296802"></a>

## USimpleConstructionScript::CreateNodeImpl

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 163 · prototype

```
USCS_Node * USimpleConstructionScript::CreateNodeImpl(UActorComponent * NewComponentTemplate,FName ComponentVariableName)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350551)

Комментарий исходника

```
Helper function to perform actions that all node creation functions have in common
```

<a id="sym-1296803"></a>

## USimpleConstructionScript::GenerateNewComponentName

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 167 · prototype

```
FName USimpleConstructionScript::GenerateNewComponentName(const UClass * ComponentClass,FName DesiredName=NAME_None) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350549)

Комментарий исходника

```
Helper function for generating a name for a new node, DesiredName can be used to optionally request a name, ComponentClass is mandatory
```

<a id="sym-1296804"></a>

## USimpleConstructionScript::CreateNode

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 170 · prototype

```
USCS_Node * USimpleConstructionScript::CreateNode(class UClass * NewComponentClass,FName NewComponentVariableName=NAME_None)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350553)

Комментарий исходника

```
Creates a new SCS node using the given class to create the component template
```

<a id="sym-1296805"></a>

## USimpleConstructionScript::CreateNodeAndRenameComponent

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 173 · prototype

```
USCS_Node * USimpleConstructionScript::CreateNodeAndRenameComponent(UActorComponent * ExistingTemplate)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350554)

Комментарий исходника

```
Creates a new SCS node using the given component template instance
```

<a id="sym-1296806"></a>

## USimpleConstructionScript::ValidateNodeVariableNames

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 176 · prototype

```
void USimpleConstructionScript::ValidateNodeVariableNames(class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350555)

Комментарий исходника

```
Ensures that all nodes in the SCS have valid names for compilation/replication
```

<a id="sym-1296807"></a>

## USimpleConstructionScript::ValidateNodeTemplates

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 179 · prototype

```
void USimpleConstructionScript::ValidateNodeTemplates(class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350556)

Комментарий исходника

```
Ensures that all nodes in the SCS have valid templates
```

<a id="sym-1296808"></a>

## USimpleConstructionScript::ClearEditorComponentReferences

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 182 · prototype

```
void USimpleConstructionScript::ClearEditorComponentReferences()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350557)

Комментарий исходника

```
Called by the SCS editor to clear all SCS editor component references
```

<a id="sym-1296809"></a>

## USimpleConstructionScript::BeginEditorComponentConstruction

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 185 · prototype

```
void USimpleConstructionScript::BeginEditorComponentConstruction()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350558)

Комментарий исходника

```
Called by the SCS editor to prepare for constructing editable components
```

<a id="sym-1296810"></a>

## USimpleConstructionScript::EndEditorComponentConstruction

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 188 · prototype

```
void USimpleConstructionScript::EndEditorComponentConstruction()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350559)

Комментарий исходника

```
Called by the SCS editor to clean up after constructing editable components
```

<a id="sym-1296811"></a>

## USimpleConstructionScript::IsConstructingEditorComponents

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 191 · function

```
bool USimpleConstructionScript::IsConstructingEditorComponents() const
```

AST · строки 191–194

```
193 Возвращает bIsConstructingEditorComponents
```

<a id="sym-1296812"></a>

## USimpleConstructionScript::SetComponentEditorActorInstance

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 197 · function

```
void USimpleConstructionScript::SetComponentEditorActorInstance(class AActor * InActor)
```

Выполняет присваивание EditorActorInstancePtr из InActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–200

```
199 Записывает в EditorActorInstancePtr значение InActor
```

<a id="sym-1296813"></a>

## USimpleConstructionScript::GetComponentEditorActorInstance

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 203 · function

```
class:AActor * USimpleConstructionScript::GetComponentEditorActorInstance() const
```

Возвращает результат EditorActorInstancePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает EditorActorInstancePtr.Get()
```

<a id="sym-1296814"></a>

## FSCSAllNodesHelper::Remove

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 233 · prototype

```
void FSCSAllNodesHelper::Remove(USimpleConstructionScript * SCS,USCS_Node * SCSNode)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350534)

<a id="sym-1296815"></a>

## FSCSAllNodesHelper::Add

Source/Runtime/Engine/Classes/Engine/SimpleConstructionScript.h, строка 234 · prototype

```
void FSCSAllNodesHelper::Add(USimpleConstructionScript * SCS,USCS_Node * SCSNode)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350535)

<a id="sym-1296816"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 140 · prototype

```
ENUM_CLASS_FLAGS(ESkeletalMeshAsyncProperties)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1296817"></a>

## FBoneMirrorInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 156 · prototype

```
FBoneMirrorInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296818"></a>

## FBoneMirrorInfo::FBoneMirrorInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 166 · function

```
FBoneMirrorInfo::FBoneMirrorInfo()
```

AST · строки 166–170

```
167 Инициализирует — : SourceIndex(0) , BoneFlipAxis(0)
169 Пустое тело функции.
```

<a id="sym-1296819"></a>

## FBoneMirrorExport::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 178 · prototype

```
FBoneMirrorExport::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296820"></a>

## FBoneMirrorExport::FBoneMirrorExport

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 190 · function

```
FBoneMirrorExport::FBoneMirrorExport()
```

AST · строки 190–193

```
191 Инициализирует — : BoneFlipAxis(0)
192 Пустое тело функции.
```

<a id="sym-1296821"></a>

## FSkeletalMeshClothBuildParams::FSkeletalMeshClothBuildParams

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 203 · prototype

```
FSkeletalMeshClothBuildParams::FSkeletalMeshClothBuildParams()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350607)

<a id="sym-1296822"></a>

## FClothPhysicsProperties_Legacy::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 245 · prototype

```
FClothPhysicsProperties_Legacy::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296823"></a>

## FClothPhysicsProperties_Legacy::FClothPhysicsProperties_Legacy

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 288 · function

```
FClothPhysicsProperties_Legacy::FClothPhysicsProperties_Legacy()
```

AST · строки 288–310

```
289 Инициализирует — : VerticalResistance(0.f) , HorizontalResistance(0.f) , BendResistance(0.f) , ShearResistance(0.f) , Friction(0.f) , Damping(0.f) , TetherStiffness(0.f) , TetherLimit(0.f) , Drag(0.f) , StiffnessFrequency(0.f) , GravityScale(0.f) , MassScale(0.f) , InertiaBlend(0.f) , SelfCollisionThickness(0.f) , SelfCollisionSquashScale(0.f) , SelfCollisionStiffness(0.f) , SolverFrequency(0.f) , FiberCompression(0.f) , FiberExpansion(0.f) , FiberResistance(0.f)
309 Пустое тело функции.
```

<a id="sym-1296824"></a>

## FClothingAssetData_Legacy::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 318 · prototype

```
FClothingAssetData_Legacy::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1296825"></a>

## FClothingAssetData_Legacy::FClothingAssetData_Legacy

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 329 · function

```
FClothingAssetData_Legacy::FClothingAssetData_Legacy()
```

AST · строки 329–332

```
330 Инициализирует — : bClothPropertiesChanged(false), PhysicsProperties()
331 Пустое тело функции.
```

<a id="sym-1296826"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 360 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostMeshCache,class USkeletalMesh *)
```

Явное объявление · строки 360–360

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostMeshCache,class USkeletalMesh *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1296827"></a>

## NSSkeletalMeshSourceFileLabels::GeoAndSkinningText

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 367 · function

```
FText NSSkeletalMeshSourceFileLabels::GeoAndSkinningText()
```

AST · строки 367–371

```
369 Объявляет — static FText GeoAndSkinningText = (NSLOCTEXT("FBXReimport", "ImportContentTypeAll", "Geometry and Skinning Weights"));
370 Возвращает GeoAndSkinningText
```

<a id="sym-1296828"></a>

## NSSkeletalMeshSourceFileLabels::GeometryText

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 373 · function

```
FText NSSkeletalMeshSourceFileLabels::GeometryText()
```

AST · строки 373–377

```
375 Объявляет — static FText GeometryText = (NSLOCTEXT("FBXReimport", "ImportContentTypeGeometry", "Geometry"));
376 Возвращает GeometryText
```

<a id="sym-1296829"></a>

## NSSkeletalMeshSourceFileLabels::SkinningText

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 378 · function

```
FText NSSkeletalMeshSourceFileLabels::SkinningText()
```

AST · строки 378–382

```
380 Объявляет — static FText SkinningText = (NSLOCTEXT("FBXReimport", "ImportContentTypeSkinning", "Skinning Weights"));
381 Возвращает SkinningText
```

<a id="sym-1296830"></a>

## NSSkeletalMeshSourceFileLabels::GeoAndSkinningMetaDataValue

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 384 · function

```
const FString & NSSkeletalMeshSourceFileLabels::GeoAndSkinningMetaDataValue()
```

Границы Ctags · строки 384–388

```
386 Объявляет — static FString GeoAndSkinningName("All");
387 Возвращает GeoAndSkinningName
```

<a id="sym-1296831"></a>

## NSSkeletalMeshSourceFileLabels::GeometryMetaDataValue

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 390 · function

```
const FString & NSSkeletalMeshSourceFileLabels::GeometryMetaDataValue()
```

Границы Ctags · строки 390–394

```
392 Объявляет — static FString GeometryName("Geometry");
393 Возвращает GeometryName
```

<a id="sym-1296832"></a>

## NSSkeletalMeshSourceFileLabels::SkinningMetaDataValue

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 396 · function

```
const FString & NSSkeletalMeshSourceFileLabels::SkinningMetaDataValue()
```

Границы Ctags · строки 396–400

```
398 Объявляет — static FString SkinningName("SkinningWeights");
399 Возвращает SkinningName
```

<a id="sym-1296833"></a>

## NSSkeletalMeshSourceFileLabels::GetSkeletalMeshLastImportContentTypeMetadataKey

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 402 · function

```
FName NSSkeletalMeshSourceFileLabels::GetSkeletalMeshLastImportContentTypeMetadataKey()
```

AST · строки 402–406

```
404 Объявляет — static FName SkeletalMeshLastImportContentTypeMetadataKey("SkeletalMeshLastImportContentTypeMetadataKey");
405 Возвращает SkeletalMeshLastImportContentTypeMetadataKey
```

<a id="sym-1296834"></a>

## FScopedSkeletalMeshRenderData::FScopedSkeletalMeshRenderData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 417 · prototype

```
UE_API FScopedSkeletalMeshRenderData::FScopedSkeletalMeshRenderData(USkeletalMesh * Mesh)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350693)

<a id="sym-1296835"></a>

## FScopedSkeletalMeshRenderData::~FScopedSkeletalMeshRenderData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 419 · prototype

```
UE_API FScopedSkeletalMeshRenderData::~FScopedSkeletalMeshRenderData()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350694)

<a id="sym-1296836"></a>

## FScopedSkeletalMeshRenderData::GetData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 422 · prototype

```
UE_API const FSkeletalMeshRenderData * FScopedSkeletalMeshRenderData::GetData() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350695)

<a id="sym-1296837"></a>

## USkeletalMesh::USkeletalMesh

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 444 · prototype

```
USkeletalMesh::USkeletalMesh(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350616)

Комментарий исходника

```
This is declared so we can use TUniquePtr<FSkeletalMeshRenderData> with just a forward declare of that class
```

<a id="sym-1296838"></a>

## USkeletalMesh::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 449 · prototype

```
USkeletalMesh::DECLARE_MULTICAST_DELEGATE(FOnPreMeshChange)
```

Явное объявление · строки 449–449

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreMeshChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1296839"></a>

## USkeletalMesh::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 451 · prototype

```
USkeletalMesh::DECLARE_MULTICAST_DELEGATE(FOnMeshChanged)
```

Явное объявление · строки 451–451

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMeshChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1296840"></a>

## USkeletalMesh::GetSkeletalMeshRenderData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 472 · prototype

```
FSkeletalMeshRenderData * USkeletalMesh::GetSkeletalMeshRenderData() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350618)

<a id="sym-1296841"></a>

## USkeletalMesh::SetSkeletalMeshRenderData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 474 · prototype

```
void USkeletalMesh::SetSkeletalMeshRenderData(TUniquePtr<FSkeletalMeshRenderData> && InSkeletalMeshRenderData)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350619)

<a id="sym-1296842"></a>

## USkeletalMesh::HasValidNaniteData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 477 · prototype

```
bool USkeletalMesh::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350621)

Комментарий исходника

```
Returns true if the mesh has valid Nanite render data.
```

<a id="sym-1296843"></a>

## USkeletalMesh::AddSourceModel

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 487 · prototype

```
FSkeletalMeshSourceModel & USkeletalMesh::AddSourceModel(const bool bAutoGenerated=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350719)

Комментарий исходника

```
Add a new source model and set the reduction setting according to the state of the bAutoGenerated argument. 
\param bAutoGenerated If set to true, the reduction settings are updated to point to a previous LOD with
   editable data and the triangle reduction set to 50% for each LOD between the two (e.g. if this adds LOD 2,
   and the first non-autogenerated LOD is 0, then the reduction settings will be at 25%).
\return The newly created source model.
```

<a id="sym-1296844"></a>

## USkeletalMesh::SetNumSourceModels

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 493 · prototype

```
void USkeletalMesh::SetNumSourceModels(const int32 InNumSourceModels)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350720)

Комментарий исходника

```
Set the number of source models. If adding more LODs than currently exist, empty LODs will be created
 to fill in the gap. If the new size is smaller than the existing LODs, the source geometry for LODs
 at and higher than the number given will be thrown away.
```

<a id="sym-1296845"></a>

## USkeletalMesh::RemoveSourceModel

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 497 · prototype

```
void USkeletalMesh::RemoveSourceModel(const int32 InLODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350721)

Комментарий исходника

```
Remove the source model for the given LOD. LODs above it will be adjusted down.
```

<a id="sym-1296846"></a>

## USkeletalMesh::GetNumSourceModels

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 501 · prototype

```
int32 USkeletalMesh::GetNumSourceModels() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350717)

Комментарий исходника

```
Returns the number of source models.
```

<a id="sym-1296847"></a>

## USkeletalMesh::IsSourceModelValid

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 507 · prototype

```
bool USkeletalMesh::IsSourceModelValid(const int32 InLODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350718)

Комментарий исходника

```
Returns a boolean indicating whether the given LOD index is valid or not.
\param InLODIndex The potential LOD index to check for validity.
\return \c true if the given LOD index in InLODIndex is valid.
```

<a id="sym-1296848"></a>

## USkeletalMesh::GetAllSourceModels

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 512 · prototype

```
TConstArrayView<FSkeletalMeshSourceModel> USkeletalMesh::GetAllSourceModels() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350722)

Комментарий исходника

```
Returns all source models as immutable. See GetSourceModel for description of what each source model contains.
 \return The list of all source models.
```

<a id="sym-1296849"></a>

## USkeletalMesh::GetAllSourceModels

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 517 · prototype

```
TArrayView<FSkeletalMeshSourceModel> USkeletalMesh::GetAllSourceModels()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350723)

Комментарий исходника

```
Returns all source models. See GetSourceModel for description of what each source model contains.
 \return The list of all source models.
```

<a id="sym-1296850"></a>

## USkeletalMesh::GetSourceModel

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 524 · prototype

```
const FSkeletalMeshSourceModel & USkeletalMesh::GetSourceModel(const int32 InLODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350724)

Комментарий исходника

```
Returns the source model object for the skeletal mesh of a given LOD. This source models stores
 an optional mesh description that the renderable data is generated from. If there is no mesh description
 object, then the geometry of this LOD is automatically generated from an earlier LOD.
 \param InLODIndex The LOD index to retrieve a FSkeletalMeshSourceModel object for.
```

<a id="sym-1296851"></a>

## USkeletalMesh::GetSourceModel

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 531 · prototype

```
FSkeletalMeshSourceModel & USkeletalMesh::GetSourceModel(const int32 InLODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350725)

Комментарий исходника

```
Returns the source model object for the skeletal mesh of a given LOD. This source models stores
 an optional mesh description that the renderable data is generated from. If there is no mesh description
 object, then the geometry of this LOD is automatically generated from an earlier LOD.
 \param InLODIndex The LOD index to retrieve a FSkeletalMeshSourceModel object for.
```

<a id="sym-1296852"></a>

## USkeletalMesh::GetMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 538 · prototype

```
FMeshDescription * USkeletalMesh::GetMeshDescription(const int32 InLODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350726)

Комментарий исходника

```
Returns the MeshDescription object associated with the given LOD index. If there's no import data
 at this LOD, and the LOD is auto-generated, then a \c nullptr is returned.
 \param InLODIndex The LOD index to retrieve a FMeshDescription object for.
```

<a id="sym-1296853"></a>

## USkeletalMesh::CloneMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 547 · prototype

```
bool USkeletalMesh::CloneMeshDescription(const int32 InLODIndex,FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350727)

Комментарий исходника

```
Returns the MeshDescription object associated with the given LOD index. If there's no import data
 at this LOD, and the LOD is auto-generated, then a \c nullptr is returned.
 \param InLODIndex The LOD index to clone a FMeshDescription object from.
 \param OutMeshDescription The target mesh description object to copy the source data into.
 \return \c true if valid mesh description was copied in. \c false if there was no mesh description
    the LOD is automatically generated.
```

<a id="sym-1296854"></a>

## USkeletalMesh::HasMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 556 · prototype

```
bool USkeletalMesh::HasMeshDescription(const int32 InLODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350728)

Комментарий исходника

```
Returns \c true if this LOD has a mesh description to generate render data from.
 If not, then render data is automatically generated from a lower LOD level.
 Use this rather than GetMeshDescription if the only requirement is to check for existence, since
 this function won't unpack a full mesh description object from bulk storage if it doesn't have to.
 \param InLODIndex The LOD index to check for existence of a mesh description object.
 \return \c This LOD index contains a valid mesh description object.
```

<a id="sym-1296855"></a>

## USkeletalMesh::CreateMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 563 · prototype

```
FMeshDescription * USkeletalMesh::CreateMeshDescription(const int32 InLODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350729)

Комментарий исходника

```
Creates a new, empty mesh description at the LOD index given. If there was a mesh description there
 prior, that object is destroyed.
 \param InLODIndex The LOD index to create a new mesh description object at.
 \return \c A pointer to the newly created object, or \c nullptr if the method was unable to create anything.
```

<a id="sym-1296856"></a>

## USkeletalMesh::CreateMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 571 · prototype

```
FMeshDescription * USkeletalMesh::CreateMeshDescription(const int32 InLODIndex,FMeshDescription && InMeshDescription)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350730)

Комментарий исходника

```
Creates a new mesh description at the LOD index given, moving the contents of the given mesh description
 into it. If there was a mesh description there prior, that object is destroyed.
 \param InLODIndex The LOD index to create a new mesh description object at.
 \param InMeshDescription The mesh description object to initialize from as a copy.
 \return \c A pointer to the newly created object, or \c nullptr if the method was unable to create anything.
```

<a id="sym-1296857"></a>

## USkeletalMesh::FCommitMeshDescriptionParams::FCommitMeshDescriptionParams

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 577 · function

```
USkeletalMesh::FCommitMeshDescriptionParams::FCommitMeshDescriptionParams()
```

AST · строки 577–577

```
577 Пустое тело функции.
```

<a id="sym-1296858"></a>

## USkeletalMesh::CommitMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 622 · prototype

```
bool USkeletalMesh::CommitMeshDescription(const int32 InLODIndex,const FCommitMeshDescriptionParams & InParams=FCommitMeshDescriptionParams ())
```

[Разбор связанной реализации](symbols-1351.md#sym-1350731)

Комментарий исходника

```
Commits the stored mesh description object to bulk storage. This also forces the imported bounds to update
 if the mesh committed is on LOD 0. If there is no stored mesh description, the bulk storage will be emptied.
 \note It is thread-safe to commit multiple meshes simultaneously, as long as they're all on different LODs. 
 \param InLODIndex The LOD index at which to commit the mesh description to bulk storage.
 \param InParams An optional object to control what happens during the commit.
 \return \c true if the commit was successful. Even if there was no mesh description to store, the commit
   is still successful.
```

<a id="sym-1296859"></a>

## USkeletalMesh::ModifyMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 629 · prototype

```
bool USkeletalMesh::ModifyMeshDescription(const int32 InLODIndex,const bool bInAlwaysMarkPackageDirty=true)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350737)

Комментарий исходника

```
Mark the bulk data as dirty so that it can be transacted for undo/redo.
 \param InLODIndex The LOD index at which to mark the bulk data dirty.
 \param bInAlwaysMarkPackageDirty Always mark the owning package dirty, even if there was not a transaction open to store into.
 \return \c true if the bulk data was stored in the transaction buffer.
```

<a id="sym-1296860"></a>

## USkeletalMesh::ClearMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 635 · prototype

```
void USkeletalMesh::ClearMeshDescription(const int32 InLODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350738)

Комментарий исходника

```
Clears a stored mesh description and releases its memory. Leaves the bulk data in place if the mesh
 description is needed again.
 \param InLODIndex The LOD index at which to clear out the mesh description.
```

<a id="sym-1296861"></a>

## USkeletalMesh::ClearAllMeshDescriptions

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 640 · prototype

```
void USkeletalMesh::ClearAllMeshDescriptions()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350739)

Комментарий исходника

```
Clears a all stored mesh descriptions on all LODs and releases their memory. Leaves the bulk data in 
 place if the mesh descriptions are needed again.
```

<a id="sym-1296862"></a>

## USkeletalMesh::ClearMeshDescriptionAndBulkData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 647 · prototype

```
void USkeletalMesh::ClearMeshDescriptionAndBulkData(const int32 InLODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350740)

Комментарий исходника

```
Clears the stored mesh description _and_ the bulk data. Use this to mark the LOD as being auto-generated.
 Once this function is called, the LOD settings for this level should be updated to reflect how the
 geometry should be autogenerated from a prior LOD.
 \param InLODIndex The LOD index at which to clear out the mesh description and bulk data.
```

<a id="sym-1296863"></a>

## USkeletalMesh::Clear

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 651 · prototype

```
void USkeletalMesh::Clear()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350741)

Комментарий исходника

```
Generally clear data (source models, skeleton, physics, materials, etc) off the skeletal mesh
```

<a id="sym-1296864"></a>

## USkeletalMesh::LoadLODImportedData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 664 · prototype

```
void USkeletalMesh::LoadLODImportedData(const int32 LODIndex,FSkeletalMeshImportData & OutMesh) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350742)

<a id="sym-1296865"></a>

## USkeletalMesh::SaveLODImportedData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 667 · prototype

```
void USkeletalMesh::SaveLODImportedData(const int32 LODIndex,const FSkeletalMeshImportData & InMesh)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350743)

<a id="sym-1296866"></a>

## USkeletalMesh::IsLODImportedDataBuildAvailable

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 670 · prototype

```
bool USkeletalMesh::IsLODImportedDataBuildAvailable(const int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350744)

<a id="sym-1296867"></a>

## USkeletalMesh::IsLODImportedDataEmpty

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 673 · prototype

```
bool USkeletalMesh::IsLODImportedDataEmpty(const int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350745)

<a id="sym-1296868"></a>

## USkeletalMesh::GetLODImportedDataVersions

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 676 · prototype

```
void USkeletalMesh::GetLODImportedDataVersions(const int32 LODIndex,ESkeletalMeshGeoImportVersions & OutGeoImportVersion,ESkeletalMeshSkinningImportVersions & OutSkinningImportVersion) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350746)

<a id="sym-1296869"></a>

## USkeletalMesh::SetLODImportedDataVersions

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 679 · prototype

```
void USkeletalMesh::SetLODImportedDataVersions(const int32 LODIndex,const ESkeletalMeshGeoImportVersions & InGeoImportVersion,const ESkeletalMeshSkinningImportVersions & InSkinningImportVersion)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350747)

<a id="sym-1296870"></a>

## USkeletalMesh::CopyImportedData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 682 · prototype

```
void USkeletalMesh::CopyImportedData(int32 SrcLODIndex,USkeletalMesh * SrcSkeletalMesh,int32 DestLODIndex,USkeletalMesh * DestSkeletalMesh)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350748)

<a id="sym-1296871"></a>

## USkeletalMesh::ReserveLODImportData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 685 · prototype

```
void USkeletalMesh::ReserveLODImportData(int32 MaxLODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350749)

<a id="sym-1296872"></a>

## USkeletalMesh::ForceBulkDataResident

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 688 · prototype

```
void USkeletalMesh::ForceBulkDataResident(const int32 LODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350750)

<a id="sym-1296873"></a>

## USkeletalMesh::EmptyLODImportData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 691 · prototype

```
void USkeletalMesh::EmptyLODImportData(const int32 LODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350751)

<a id="sym-1296874"></a>

## USkeletalMesh::EmptyAllImportData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 694 · prototype

```
void USkeletalMesh::EmptyAllImportData()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350752)

<a id="sym-1296875"></a>

## USkeletalMesh::GetNumImportedVertices

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 701 · prototype

```
int32 USkeletalMesh::GetNumImportedVertices() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350666)

Комментарий исходника

```
Get the number of imported vertices. This returns 0 if GetImportedModel() returns a nullptr.
This is the number of vertices as they appear in the source asset, for example 8 for a cube.
```

<a id="sym-1296876"></a>

## USkeletalMesh::GetImportedModel

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 704 · function

```
FSkeletalMeshModel * USkeletalMesh::GetImportedModel() const
```

AST с фрагментами · строки 704–710

```
706 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ImportedModel)
707 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ImportedModel.Get();
709 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296877"></a>

## USkeletalMesh::SetImportedModel

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 712 · function

```
void USkeletalMesh::SetImportedModel(TSharedPtr<FSkeletalMeshModel> InImportedModel)
```

AST с фрагментами · строки 712–718

```
714 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ImportedModel)
715 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ImportedModel = InImportedModel;
717 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296878"></a>

## USkeletalMesh::ValidateBoneWeights

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 725 · prototype

```
void USkeletalMesh::ValidateBoneWeights(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350817)

Комментарий исходника

```
Warn if the platform supports the minimal number of per vertex bone weights
```

<a id="sym-1296879"></a>

## USkeletalMesh::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 726 · prototype

```
void USkeletalMesh::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350818)

<a id="sym-1296880"></a>

## USkeletalMesh::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 727 · prototype

```
bool USkeletalMesh::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350819)

<a id="sym-1296881"></a>

## USkeletalMesh::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 728 · prototype

```
void USkeletalMesh::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350820)

<a id="sym-1296882"></a>

## USkeletalMesh::GetResourceForRendering

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 732 · prototype

```
FSkeletalMeshRenderData * USkeletalMesh::GetResourceForRendering() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350620)

Комментарий исходника

```
Get the data to use for rendering. USkinnedAsset interface.
```

<a id="sym-1296883"></a>

## USkeletalMesh::GetSkeletonMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 739 · function

```
FName USkeletalMesh::GetSkeletonMemberName()
```

AST с фрагментами · строки 739–744

```
741 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, Skeleton);
743 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296884"></a>

## USkeletalMesh::GetSkeleton

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 747 · function

```
USkeleton * USkeletalMesh::GetSkeleton()
```

AST с фрагментами · строки 747–753

```
749 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::Skeleton)
750 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Skeleton;
752 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296885"></a>

## USkeletalMesh::GetSkeleton

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 757 · function

```
const USkeleton * USkeletalMesh::GetSkeleton() const
```

AST с фрагментами · строки 757–763

```
759 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::Skeleton, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
760 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Skeleton;
762 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296886"></a>

## USkeletalMesh::SetSkeleton

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 766 · function

```
void USkeletalMesh::SetSkeleton(USkeleton * InSkeleton)
```

AST с фрагментами · строки 766–772

```
768 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::Skeleton)
769 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Skeleton = InSkeleton;
771 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296887"></a>

## USkeletalMesh::UpdateMaterialUVChannelData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 776 · prototype

```
void USkeletalMesh::UpdateMaterialUVChannelData(FMeshUVChannelInfo & UVChannelData,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350821)

<a id="sym-1296888"></a>

## USkeletalMesh::GetExtendedBounds

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 790 · function

```
const FBoxSphereBounds & USkeletalMesh::GetExtendedBounds() const
```

Границы Ctags с фрагментами · строки 790–796

```
792 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ExtendedBounds, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
793 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ExtendedBounds;
795 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296889"></a>

## USkeletalMesh::SetExtendedBounds

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 798 · function

```
void USkeletalMesh::SetExtendedBounds(const FBoxSphereBounds & InExtendedBounds)
```

AST с фрагментами · строки 798–804

```
800 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ExtendedBounds)
801 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ExtendedBounds = InExtendedBounds;
803 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296890"></a>

## USkeletalMesh::GetPositiveBoundsExtensionMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 818 · function

```
FName USkeletalMesh::GetPositiveBoundsExtensionMemberName()
```

AST с фрагментами · строки 818–823

```
820 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, PositiveBoundsExtension);
822 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296891"></a>

## USkeletalMesh::GetNegativeBoundsExtensionMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 832 · function

```
FName USkeletalMesh::GetNegativeBoundsExtensionMemberName()
```

AST с фрагментами · строки 832–837

```
834 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, NegativeBoundsExtension);
836 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296892"></a>

## USkeletalMesh::GetBounds

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 842 · prototype

```
FBoxSphereBounds USkeletalMesh::GetBounds() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350623)

Комментарий исходника

```
Get the extended bounds of this mesh (imported bounds plus bounds extension). USkinnedAsset interface.
```

<a id="sym-1296893"></a>

## USkeletalMesh::GetImportedBounds

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 846 · prototype

```
FBoxSphereBounds USkeletalMesh::GetImportedBounds() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350624)

Комментарий исходника

```
Get the original imported bounds of the skel mesh
```

<a id="sym-1296894"></a>

## USkeletalMesh::SetImportedBounds

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 849 · prototype

```
void USkeletalMesh::SetImportedBounds(const FBoxSphereBounds & InBounds)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350625)

Комментарий исходника

```
Set the original imported bounds of the skel mesh, will recalculate extended bounds
```

<a id="sym-1296895"></a>

## USkeletalMesh::SetPositiveBoundsExtension

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 852 · prototype

```
void USkeletalMesh::SetPositiveBoundsExtension(const FVector & InExtension)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350626)

Комментарий исходника

```
Set bound extension values in the positive direction of XYZ, positive value increases bound size
```

<a id="sym-1296896"></a>

## USkeletalMesh::GetPositiveBoundsExtension

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 855 · function

```
const FVector & USkeletalMesh::GetPositiveBoundsExtension() const
```

Границы Ctags с фрагментами · строки 855–861

```
857 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ExtendedBounds, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
858 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PositiveBoundsExtension;
860 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296897"></a>

## USkeletalMesh::SetNegativeBoundsExtension

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 864 · prototype

```
void USkeletalMesh::SetNegativeBoundsExtension(const FVector & InExtension)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350627)

Комментарий исходника

```
Set bound extension values in the negative direction of XYZ, positive value increases bound size
```

<a id="sym-1296898"></a>

## USkeletalMesh::GetNegativeBoundsExtension

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 867 · function

```
const FVector & USkeletalMesh::GetNegativeBoundsExtension() const
```

Границы Ctags с фрагментами · строки 867–873

```
869 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ExtendedBounds, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
870 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return NegativeBoundsExtension;
872 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296899"></a>

## USkeletalMesh::CalculateExtendedBounds

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 876 · prototype

```
void USkeletalMesh::CalculateExtendedBounds()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350628)

Комментарий исходника

```
Calculate the extended bounds based on the imported bounds and the extension values
```

<a id="sym-1296900"></a>

## USkeletalMesh::ValidateBoundsExtension

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 879 · prototype

```
void USkeletalMesh::ValidateBoundsExtension()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350629)

Комментарий исходника

```
Alters the bounds extension values to fit correctly into the current bounds (so negative values never extend the bounds etc.)
```

<a id="sym-1296901"></a>

## USkeletalMesh::HasCustomActorFactory

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 883 · function

```
bool USkeletalMesh::HasCustomActorFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 883–886

```
885 Возвращает false
```

<a id="sym-1296902"></a>

## USkeletalMesh::HasCustomActorReimportFactory

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 889 · function

```
bool USkeletalMesh::HasCustomActorReimportFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 889–892

```
891 Возвращает false
```

<a id="sym-1296903"></a>

## USkeletalMesh::IsReadyToRenderInThumbnail

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 894 · prototype

```
bool USkeletalMesh::IsReadyToRenderInThumbnail() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350630)

<a id="sym-1296904"></a>

## USkeletalMesh::IsInitialBuildDone

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 897 · prototype

```
bool USkeletalMesh::IsInitialBuildDone() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350631)

Комментарий исходника

```
Return true if this skeletalmesh was never build since its creation. USkinnedAsset interface.
```

<a id="sym-1296905"></a>

## USkeletalMesh::IsReductionActive

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 900 · prototype

```
bool USkeletalMesh::IsReductionActive(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350632)

Комментарий исходника

```
Return true if the reduction settings are setup to reduce a LOD
```

<a id="sym-1296906"></a>

## USkeletalMesh::GetReductionSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 903 · prototype

```
struct:FSkeletalMeshOptimizationSettings USkeletalMesh::GetReductionSettings(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350633)

Комментарий исходника

```
Get a copy of the reduction settings for a specified LOD index.
```

<a id="sym-1296907"></a>

## USkeletalMesh::UpdateSkeletalMaterialsInfoCache

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 914 · prototype

```
void USkeletalMesh::UpdateSkeletalMaterialsInfoCache(const TArray<FSkeletalMaterial> & InMaterials)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350634)

<a id="sym-1296908"></a>

## USkeletalMesh::ExportSkeletalMaterialsInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 915 · prototype

```
const FString USkeletalMesh::ExportSkeletalMaterialsInfo() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350635)

<a id="sym-1296909"></a>

## USkeletalMesh::GetMaterialsMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 917 · function

```
FName USkeletalMesh::GetMaterialsMemberName()
```

AST с фрагментами · строки 917–922

```
919 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, Materials);
921 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296910"></a>

## USkeletalMesh::GetCopyOfSkeletalMaterialsInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 924 · function

```
const TArray<FSkeletalMaterialMinimalInfo> USkeletalMesh::GetCopyOfSkeletalMaterialsInfo() const
```

AST · строки 924–928

```
926 Объявляет — FScopeLock Lock(&MaterialsInfoCriticalSection);
927 Возвращает SkeletalMaterialsInfoCache
```

<a id="sym-1296911"></a>

## USkeletalMesh::ImportSkeletalMaterialsInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 930 · prototype

```
const TArray<FSkeletalMaterialMinimalInfo> USkeletalMesh::ImportSkeletalMaterialsInfo(const FString & InData)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350636)

<a id="sym-1296912"></a>

## USkeletalMesh::GetMaterials

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 933 · function

```
TArray<FSkeletalMaterial> & USkeletalMesh::GetMaterials()
```

Границы Ctags с фрагментами · строки 933–939

```
935 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::Materials)
936 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Materials;
938 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296913"></a>

## USkeletalMesh::GetMaterials

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 943 · function

```
const TArray<FSkeletalMaterial> & USkeletalMesh::GetMaterials() const
```

Границы Ctags с фрагментами · строки 943–949

```
945 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::Materials, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
946 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Materials;
948 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296914"></a>

## USkeletalMesh::SetMaterials

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 952 · prototype

```
void USkeletalMesh::SetMaterials(const TArray<FSkeletalMaterial> & InMaterials)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350637)

<a id="sym-1296915"></a>

## USkeletalMesh::IsNaniteEnabled

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 968 · prototype

```
bool USkeletalMesh::IsNaniteEnabled() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350638)

Комментарий исходника

```
Returns true if this skeletal mesh should have Nanite built for it.
```

<a id="sym-1296916"></a>

## USkeletalMesh::GetNaniteSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 970 · function

```
const FMeshNaniteSettings & USkeletalMesh::GetNaniteSettings() const
```

Границы Ctags · строки 970–973

```
972 Возвращает NaniteSettings
```

<a id="sym-1296917"></a>

## USkeletalMesh::SetNaniteSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 974 · function

```
void USkeletalMesh::SetNaniteSettings(const FMeshNaniteSettings & Settings)
```

Выполняет присваивание NaniteSettings из Settings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 974–977

```
976 Записывает в NaniteSettings значение Settings
```

<a id="sym-1296918"></a>

## USkeletalMesh::NotifyNaniteSettingsChanged

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 979 · function

```
void USkeletalMesh::NotifyNaniteSettingsChanged()
```

AST · строки 979–984

```
981 Объявляет — FProperty* ChangedProperty = FindFProperty<FProperty>(USkeletalMesh::StaticClass(), GET_MEMBER_NAME_CHECKED(USkeletalMesh, NaniteSettings));
982 Объявляет — FPropertyChangedEvent Event(ChangedProperty);
983 Вызывает PostEditChangeProperty(Event)
```

<a id="sym-1296919"></a>

## USkeletalMesh::IsNaniteAssembly

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 989 · prototype

```
bool USkeletalMesh::IsNaniteAssembly() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350639)

Комментарий исходника

```
Returns true if this skeletal mesh is a Nanite Assembly
```

<a id="sym-1296920"></a>

## USkeletalMesh::RecacheNaniteAssemblyReferences

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 996 · prototype

```
void USkeletalMesh::RecacheNaniteAssemblyReferences(bool bWaitForAsyncCompile=true)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350640)

Комментарий исходника

```
Caches the meshes referenced by the Nanite Assembly data for the mesh to be used for build. Must
be called on the game thread before any asynchronous building. You should only need to call this externally
if caching render data manually (as opposed to using CacheDerivedData on the game thread or async mesh build).
```

<a id="sym-1296921"></a>

## USkeletalMesh::ClearCachedNaniteAssemblyReferences

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1002 · prototype

```
void USkeletalMesh::ClearCachedNaniteAssemblyReferences()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350642)

Комментарий исходника

```
Clears the cache of static meshes referenced by the Nanite Assembly data for this mesh. Must be called from the
game thread.
```

<a id="sym-1296922"></a>

## USkeletalMesh::HasCachedNaniteAssemblyReferences

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1007 · prototype

```
bool USkeletalMesh::HasCachedNaniteAssemblyReferences() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350641)

Комментарий исходника

```
Returns whether or not Nanite Assembly reference meshes are adequately cached for build (always true for non-assemblies).
```

<a id="sym-1296923"></a>

## USkeletalMesh::GetCachedNaniteAssemblyReferences

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1013 · prototype

```
const TArray<TObjectPtr<USkeletalMesh>> & USkeletalMesh::GetCachedNaniteAssemblyReferences() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350643)

Комментарий исходника

```
Retrieves the cached array of static meshes referenced by the Nanite Assembly data.
NOTE: This array is only meant to contain anything during static mesh build.
```

<a id="sym-1296924"></a>

## USkeletalMesh::GetSkinnedAssetDependencies

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1018 · prototype

```
TArray<USkinnedAsset * > USkeletalMesh::GetSkinnedAssetDependencies() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350647)

<a id="sym-1296925"></a>

## USkeletalMesh::HasCompileDependencies

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1019 · prototype

```
bool USkeletalMesh::HasCompileDependencies() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350645)

<a id="sym-1296926"></a>

## USkeletalMesh::HasAnyDependenciesCompiling

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1020 · prototype

```
bool USkeletalMesh::HasAnyDependenciesCompiling() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350646)

<a id="sym-1296927"></a>

## USkeletalMesh::OnNaniteAssemblyReferenceCached

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1022 · prototype

```
void USkeletalMesh::OnNaniteAssemblyReferenceCached(USkeletalMesh * Reference)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350648)

<a id="sym-1296928"></a>

## USkeletalMesh::CacheClothDependencies

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1023 · prototype

```
void USkeletalMesh::CacheClothDependencies()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350644)

<a id="sym-1296929"></a>

## USkeletalMesh::FSocketInfo::FSocketInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1039 · prototype

```
USkeletalMesh::FSocketInfo::FSocketInfo(const USkeletalMesh * InSkeletalMesh,USkeletalMeshSocket * InSocket,int32 InSocketIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350793)

<a id="sym-1296930"></a>

## USkeletalMesh::SetMinLODForQualityLevels

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1061 · function

```
void USkeletalMesh::SetMinLODForQualityLevels(const TMap<EPerQualityLevels,int32> & QualityLevelMinimumLODs,int32 Default=-1)
```

AST · строки 1061–1068

```
1063 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1064   Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MinLod)
1065   Записывает в MinQualityLevelLOD.PerQuality значение QualityLevelProperty::ConvertQualityLevelData(QualityLevelMinimumLODs)
1066   Записывает в MinQualityLevelLOD.Default значение Default >=0 ? Default : MinQualityLevelLOD.Default
```

<a id="sym-1296931"></a>

## USkeletalMesh::GetMinLODForQualityLevels

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1071 · function

```
void USkeletalMesh::GetMinLODForQualityLevels(TMap<EPerQualityLevels,int32> & QualityLevelMinimumLODs,int32 & Default) const
```

AST · строки 1071–1078

```
1073 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1074   Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MinLod, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1075   Записывает в QualityLevelMinimumLODs значение QualityLevelProperty::ConvertQualityLevelData(MinQualityLevelLOD.PerQuality)
1076   Записывает в Default значение MinQualityLevelLOD.Default
```

<a id="sym-1296932"></a>

## USkeletalMesh::GetQualityLevelMinLodMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1080 · function

```
FName USkeletalMesh::GetQualityLevelMinLodMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USkeletalMesh, MinQualityLevelLOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1080–1083

```
1082 Возвращает GET_MEMBER_NAME_CHECKED(USkeletalMesh, MinQualityLevelLOD)
```

<a id="sym-1296933"></a>

## USkeletalMesh::GetQualityLevelMinLod

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1085 · function

```
const FPerQualityLevelInt & USkeletalMesh::GetQualityLevelMinLod() const
```

Границы Ctags · строки 1085–1088

```
1087 Возвращает MinQualityLevelLOD
```

<a id="sym-1296934"></a>

## USkeletalMesh::SetQualityLevelMinLod

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1090 · function

```
void USkeletalMesh::SetQualityLevelMinLod(FPerQualityLevelInt InMinLod)
```

AST · строки 1090–1093

```
1092 Записывает в MinQualityLevelLOD значение MoveTemp(InMinLod)
```

<a id="sym-1296935"></a>

## USkeletalMesh::IsMinLodQualityLevelEnable

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1096 · prototype

```
bool USkeletalMesh::IsMinLodQualityLevelEnable() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350879)

Комментарий исходника

```
Check the QualitLevel property is enabled for MinLod. USkinnedAsset interface.
```

<a id="sym-1296936"></a>

## USkeletalMesh::GetPlatformMinLODIdx

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1099 · prototype

```
int32 USkeletalMesh::GetPlatformMinLODIdx(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350880)

Комментарий исходника

```
USkinnedAsset interface
```

<a id="sym-1296937"></a>

## USkeletalMesh::SetSkinWeightProfilesData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1100 · prototype

```
void USkeletalMesh::SetSkinWeightProfilesData(int32 LODIndex,FSkinWeightProfilesData & SkinWeightProfilesData)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350881)

<a id="sym-1296938"></a>

## USkeletalMesh::GetSkinWeightProfilesData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1101 · prototype

```
FSkinWeightProfilesData * USkeletalMesh::GetSkinWeightProfilesData(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350882)

<a id="sym-1296939"></a>

## USkeletalMesh::OnLodStrippingQualityLevelChanged

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1103 · prototype

```
void USkeletalMesh::OnLodStrippingQualityLevelChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350883)

<a id="sym-1296940"></a>

## USkeletalMesh::GetMinLodIdx

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1106 · prototype

```
int32 USkeletalMesh::GetMinLodIdx(bool bForceLowestLODIdx=false) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350876)

Комментарий исходника

```
Choose either PerPlatform or PerQuality override. Note: Enable PerQuality override in the Project Settings/ General Settings/ UseSkeletalMeshMinLODPerQualityLevels
```

<a id="sym-1296941"></a>

## USkeletalMesh::GetDefaultMinLod

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1107 · prototype

```
int32 USkeletalMesh::GetDefaultMinLod() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350877)

<a id="sym-1296942"></a>

## USkeletalMesh::SetMinLodIdx

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1108 · prototype

```
void USkeletalMesh::SetMinLodIdx(int32 InMinLOD)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350878)

<a id="sym-1296943"></a>

## USkeletalMesh::GetMinLodMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1115 · function

```
FName USkeletalMesh::GetMinLodMemberName()
```

AST с фрагментами · строки 1115–1120

```
1117 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, MinLod);
1119 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296944"></a>

## USkeletalMesh::GetMinLod

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1123 · function

```
const FPerPlatformInt & USkeletalMesh::GetMinLod() const
```

Границы Ctags с фрагментами · строки 1123–1129

```
1125 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MinLod, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1126 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MinLod;
1128 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296945"></a>

## USkeletalMesh::SetMinLod

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1131 · function

```
void USkeletalMesh::SetMinLod(FPerPlatformInt InMinLod)
```

AST с фрагментами · строки 1131–1137

```
1133 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MinLod)
1134 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MinLod = MoveTemp(InMinLod);
1136 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296946"></a>

## USkeletalMesh::GetDisableBelowMinLodStrippingMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1144 · function

```
FName USkeletalMesh::GetDisableBelowMinLodStrippingMemberName()
```

AST с фрагментами · строки 1144–1149

```
1146 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, DisableBelowMinLodStripping);
1148 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296947"></a>

## USkeletalMesh::GetDisableBelowMinLodStripping

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1152 · function

```
const FPerPlatformBool & USkeletalMesh::GetDisableBelowMinLodStripping() const
```

Границы Ctags с фрагментами · строки 1152–1158

```
1154 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DisableBelowMinLodStripping, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1155 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DisableBelowMinLodStripping;
1157 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296948"></a>

## USkeletalMesh::SetDisableBelowMinLodStripping

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1160 · function

```
void USkeletalMesh::SetDisableBelowMinLodStripping(FPerPlatformBool InDisableBelowMinLodStripping)
```

AST с фрагментами · строки 1160–1166

```
1162 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DisableBelowMinLodStripping)
1163 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DisableBelowMinLodStripping = MoveTemp(InDisableBelowMinLodStripping);
1165 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296949"></a>

## USkeletalMesh::GetOverrideLODStreamingSettingsMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1173 · function

```
FName USkeletalMesh::GetOverrideLODStreamingSettingsMemberName()
```

AST с фрагментами · строки 1173–1178

```
1175 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, bOverrideLODStreamingSettings);
1177 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296950"></a>

## USkeletalMesh::GetOverrideLODStreamingSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1180 · function

```
bool USkeletalMesh::GetOverrideLODStreamingSettings() const
```

AST с фрагментами · строки 1180–1186

```
1182 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::OverrideLODStreamingSettings, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1183 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bOverrideLODStreamingSettings;
1185 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296951"></a>

## USkeletalMesh::SetOverrideLODStreamingSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1188 · function

```
void USkeletalMesh::SetOverrideLODStreamingSettings(bool bInOverrideLODStreamingSettings)
```

AST с фрагментами · строки 1188–1194

```
1190 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::OverrideLODStreamingSettings)
1191 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bOverrideLODStreamingSettings = bInOverrideLODStreamingSettings;
1193 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296952"></a>

## USkeletalMesh::GetSupportLODStreamingMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1200 · function

```
FName USkeletalMesh::GetSupportLODStreamingMemberName()
```

AST с фрагментами · строки 1200–1205

```
1202 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, bSupportLODStreaming);
1204 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296953"></a>

## USkeletalMesh::GetSupportLODStreaming

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1207 · function

```
const FPerPlatformBool & USkeletalMesh::GetSupportLODStreaming() const
```

Границы Ctags с фрагментами · строки 1207–1213

```
1209 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::SupportLODStreaming, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1210 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bSupportLODStreaming;
1212 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296954"></a>

## USkeletalMesh::SetSupportLODStreaming

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1215 · function

```
void USkeletalMesh::SetSupportLODStreaming(FPerPlatformBool bInSupportLODStreaming)
```

AST с фрагментами · строки 1215–1221

```
1217 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::SupportLODStreaming)
1218 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bSupportLODStreaming = MoveTemp(bInSupportLODStreaming);
1220 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296955"></a>

## USkeletalMesh::GetMaxNumStreamedLODsMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1227 · function

```
FName USkeletalMesh::GetMaxNumStreamedLODsMemberName()
```

AST с фрагментами · строки 1227–1232

```
1229 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, MaxNumStreamedLODs);
1231 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296956"></a>

## USkeletalMesh::GetMaxNumStreamedLODs

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1234 · function

```
const FPerPlatformInt & USkeletalMesh::GetMaxNumStreamedLODs() const
```

Границы Ctags с фрагментами · строки 1234–1240

```
1236 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MaxNumStreamedLODs, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1237 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MaxNumStreamedLODs;
1239 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296957"></a>

## USkeletalMesh::SetMaxNumStreamedLODs

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1242 · function

```
void USkeletalMesh::SetMaxNumStreamedLODs(FPerPlatformInt InMaxNumStreamedLODs)
```

AST с фрагментами · строки 1242–1248

```
1244 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MaxNumStreamedLODs)
1245 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MaxNumStreamedLODs = MoveTemp(InMaxNumStreamedLODs);
1247 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296958"></a>

## USkeletalMesh::GetMaxNumOptionalLODsMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1254 · function

```
FName USkeletalMesh::GetMaxNumOptionalLODsMemberName()
```

AST с фрагментами · строки 1254–1259

```
1256 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, MaxNumOptionalLODs);
1258 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296959"></a>

## USkeletalMesh::GetMaxNumOptionalLODs

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1261 · function

```
const FPerPlatformInt & USkeletalMesh::GetMaxNumOptionalLODs() const
```

Границы Ctags с фрагментами · строки 1261–1267

```
1263 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MaxNumOptionalLODs, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1264 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MaxNumOptionalLODs;
1266 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296960"></a>

## USkeletalMesh::SetMaxNumOptionalLODs

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1269 · function

```
void USkeletalMesh::SetMaxNumOptionalLODs(FPerPlatformInt InMaxNumOptionalLODs)
```

AST с фрагментами · строки 1269–1275

```
1271 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MaxNumOptionalLODs)
1272 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MaxNumOptionalLODs = MoveTemp(InMaxNumOptionalLODs);
1274 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296961"></a>

## USkeletalMesh::GetLODSettingsMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1281 · function

```
FName USkeletalMesh::GetLODSettingsMemberName()
```

AST с фрагментами · строки 1281–1286

```
1283 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, LODSettings);
1285 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296962"></a>

## USkeletalMesh::GetDefaultAnimatingRigMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1292 · function

```
FName USkeletalMesh::GetDefaultAnimatingRigMemberName()
```

AST с фрагментами · строки 1292–1297

```
1294 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, DefaultAnimatingRig);
1296 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296963"></a>

## USkeletalMesh::GetLODSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1301 · function

```
USkeletalMeshLODSettings * USkeletalMesh::GetLODSettings()
```

AST с фрагментами · строки 1301–1313

```
1303 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::LODSettings)
1304 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1305 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1306   Возвращает LODSettings
1307   Ветка препроцессора — #else
1308     Объявляет — const bool bCallOutsideOf_WithEditorOnlyData = false;
1309     Вызывает ensure(bCallOutsideOf_WithEditorOnlyData)
1310     Возвращает nullptr
1312 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296964"></a>

## USkeletalMesh::GetLODSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1316 · function

```
const USkeletalMeshLODSettings * USkeletalMesh::GetLODSettings() const
```

AST с фрагментами · строки 1316–1328

```
1318 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::LODSettings, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1319 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1320 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1321   Возвращает LODSettings
1322   Ветка препроцессора — #else
1323     Объявляет — const bool bCallOutsideOf_WithEditorOnlyData = false;
1324     Вызывает ensure(bCallOutsideOf_WithEditorOnlyData)
1325     Возвращает nullptr
1327 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296965"></a>

## USkeletalMesh::SetLODSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1331 · prototype

```
void USkeletalMesh::SetLODSettings(USkeletalMeshLODSettings * InLODSettings)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350869)

<a id="sym-1296966"></a>

## USkeletalMesh::GetEnableLODStreaming

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1335 · prototype

```
bool USkeletalMesh::GetEnableLODStreaming(const class ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350865)

Комментарий исходника

```
Get whether this mesh should use LOD streaming for the given platform. Do not use bSupportLODStreaming directly. Call this method instead. USkinnedAsset Interface.
```

<a id="sym-1296967"></a>

## USkeletalMesh::GetMaxNumStreamedLODs

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1338 · prototype

```
int32 USkeletalMesh::GetMaxNumStreamedLODs(const class ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350866)

Комментарий исходника

```
Get the maximum number of LODs that can be streamed. Do not use MaxNumStreamedLODs directly. Call this method instead. USkinnedAsset Interface.
```

<a id="sym-1296968"></a>

## USkeletalMesh::GetMaxNumOptionalLODs

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1341 · prototype

```
int32 USkeletalMesh::GetMaxNumOptionalLODs(const class ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350867)

Комментарий исходника

```
Get the maximum number of optional LODs. Do not use MaxNumOptionalLODs directly. Call this method instead. USkinnedAsset Interface.
```

<a id="sym-1296969"></a>

## USkeletalMesh::BuildLODModel

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1344 · prototype

```
void USkeletalMesh::BuildLODModel(FSkeletalMeshRenderData & RenderData,const ITargetPlatform * TargetPlatform,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350868)

Комментарий исходника

```
Build a LOD model for the given render data. USkinnedAsset Interface.
```

<a id="sym-1296970"></a>

## USkeletalMesh::SetDefaultAnimatingRig

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1348 · prototype

```
void USkeletalMesh::SetDefaultAnimatingRig(TSoftObjectPtr<UObject> InAnimatingRig)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350870)

<a id="sym-1296971"></a>

## USkeletalMesh::GetDefaultAnimatingRig

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1351 · prototype

```
TSoftObjectPtr<UObject> USkeletalMesh::GetDefaultAnimatingRig() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350871)

<a id="sym-1296972"></a>

## USkeletalMesh::GetHasBeenSimplifiedMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1373 · function

```
FName USkeletalMesh::GetHasBeenSimplifiedMemberName()
```

AST · строки 1373–1376

```
1375 Возвращает NAME_None
```

<a id="sym-1296973"></a>

## USkeletalMesh::GetHasBeenSimplified

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1379 · prototype

```
bool USkeletalMesh::GetHasBeenSimplified() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350872)

<a id="sym-1296974"></a>

## USkeletalMesh::SetHasBeenSimplified

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1382 · function

```
void USkeletalMesh::SetHasBeenSimplified(bool bInHasBeenSimplified)
```

AST · строки 1382–1384

```
1383 Пустое тело функции.
```

<a id="sym-1296975"></a>

## USkeletalMesh::GetbHasVertexColorsMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1391 · function

```
FName USkeletalMesh::GetbHasVertexColorsMemberName()
```

AST с фрагментами · строки 1391–1396

```
1393 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, bHasVertexColors);
1395 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296976"></a>

## USkeletalMesh::GetHasVertexColors

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1400 · function

```
bool USkeletalMesh::GetHasVertexColors() const
```

AST с фрагментами · строки 1400–1406

```
1402 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::HasVertexColors, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1403 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bHasVertexColors != 0;
1405 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296977"></a>

## USkeletalMesh::SetHasVertexColors

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1408 · function

```
void USkeletalMesh::SetHasVertexColors(bool InbHasVertexColors)
```

AST с фрагментами · строки 1408–1414

```
1410 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::HasVertexColors)
1411 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bHasVertexColors = InbHasVertexColors;
1413 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296978"></a>

## USkeletalMesh::GetHasActiveClothingAssetsMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1420 · function

```
FName USkeletalMesh::GetHasActiveClothingAssetsMemberName()
```

AST с фрагментами · строки 1420–1425

```
1422 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, bHasActiveClothingAssets);
1424 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296979"></a>

## USkeletalMesh::SetHasActiveClothingAssets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1427 · function

```
void USkeletalMesh::SetHasActiveClothingAssets(const bool InbHasActiveClothingAssets)
```

AST с фрагментами · строки 1427–1433

```
1429 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::HasActiveClothingAssets)
1430 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bHasActiveClothingAssets = InbHasActiveClothingAssets;
1432 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296980"></a>

## USkeletalMesh::GetEnablePerPolyCollisionMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1440 · function

```
FName USkeletalMesh::GetEnablePerPolyCollisionMemberName()
```

AST с фрагментами · строки 1440–1445

```
1442 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, bEnablePerPolyCollision);
1444 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296981"></a>

## USkeletalMesh::GetEnablePerPolyCollision

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1447 · function

```
bool USkeletalMesh::GetEnablePerPolyCollision() const
```

AST с фрагментами · строки 1447–1453

```
1449 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::EnablePerPolyCollision, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1450 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bEnablePerPolyCollision != 0;
1452 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296982"></a>

## USkeletalMesh::SetEnablePerPolyCollision

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1455 · function

```
void USkeletalMesh::SetEnablePerPolyCollision(bool bInEnablePerPolyCollision)
```

AST с фрагментами · строки 1455–1461

```
1457 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::EnablePerPolyCollision)
1458 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bEnablePerPolyCollision = bInEnablePerPolyCollision;
1460 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296983"></a>

## USkeletalMesh::GetVertexColorGuidMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1469 · function

```
FName USkeletalMesh::GetVertexColorGuidMemberName()
```

AST с фрагментами · строки 1469–1474

```
1471 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, VertexColorGuid);
1473 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296984"></a>

## USkeletalMesh::GetVertexColorGuid

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1476 · function

```
FGuid USkeletalMesh::GetVertexColorGuid() const
```

AST с фрагментами · строки 1476–1482

```
1478 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::VertexColorGuid, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1479 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return VertexColorGuid;
1481 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296985"></a>

## USkeletalMesh::SetVertexColorGuid

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1484 · function

```
void USkeletalMesh::SetVertexColorGuid(FGuid InVertexColorGuid)
```

AST с фрагментами · строки 1484–1490

```
1486 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::VertexColorGuid)
1487 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS VertexColorGuid = InVertexColorGuid;
1489 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296986"></a>

## USkeletalMesh::GetBodySetupMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1498 · function

```
FName USkeletalMesh::GetBodySetupMemberName()
```

AST с фрагментами · строки 1498–1503

```
1500 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, BodySetup);
1502 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296987"></a>

## USkeletalMesh::GetBodySetup

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1505 · function

```
class:UBodySetup * USkeletalMesh::GetBodySetup() const
```

AST с фрагментами · строки 1505–1511

```
1507 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::BodySetup)
1508 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return BodySetup;
1510 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296988"></a>

## USkeletalMesh::SetBodySetup

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1513 · function

```
void USkeletalMesh::SetBodySetup(class UBodySetup * InBodySetup)
```

AST с фрагментами · строки 1513–1519

```
1515 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::BodySetup)
1516 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BodySetup = InBodySetup;
1518 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296989"></a>

## USkeletalMesh::GetPhysicsAssetMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1529 · function

```
FName USkeletalMesh::GetPhysicsAssetMemberName()
```

AST с фрагментами · строки 1529–1534

```
1531 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, PhysicsAsset);
1533 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296990"></a>

## USkeletalMesh::GetPhysicsAsset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1538 · function

```
class:UPhysicsAsset * USkeletalMesh::GetPhysicsAsset() const
```

AST с фрагментами · строки 1538–1544

```
1540 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::PhysicsAsset)
1541 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PhysicsAsset;
1543 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296991"></a>

## USkeletalMesh::SetPhysicsAsset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1546 · function

```
void USkeletalMesh::SetPhysicsAsset(class UPhysicsAsset * InPhysicsAsset)
```

AST с фрагментами · строки 1546–1552

```
1548 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::PhysicsAsset)
1549 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PhysicsAsset = InPhysicsAsset;
1551 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296992"></a>

## USkeletalMesh::GetShadowPhysicsAssetMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1562 · function

```
FName USkeletalMesh::GetShadowPhysicsAssetMemberName()
```

AST с фрагментами · строки 1562–1567

```
1564 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, ShadowPhysicsAsset);
1566 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296993"></a>

## USkeletalMesh::GetShadowPhysicsAsset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1571 · function

```
class:UPhysicsAsset * USkeletalMesh::GetShadowPhysicsAsset() const
```

AST с фрагментами · строки 1571–1577

```
1573 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ShadowPhysicsAsset)
1574 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ShadowPhysicsAsset;
1576 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296994"></a>

## USkeletalMesh::SetShadowPhysicsAsset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1579 · function

```
void USkeletalMesh::SetShadowPhysicsAsset(class UPhysicsAsset * InShadowPhysicsAsset)
```

AST с фрагментами · строки 1579–1585

```
1581 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ShadowPhysicsAsset)
1582 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ShadowPhysicsAsset = InShadowPhysicsAsset;
1584 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296995"></a>

## USkeletalMesh::GetNodeMappingDataMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1591 · function

```
FName USkeletalMesh::GetNodeMappingDataMemberName()
```

AST с фрагментами · строки 1591–1596

```
1593 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, NodeMappingData);
1595 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296996"></a>

## USkeletalMesh::GetNodeMappingData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1598 · function

```
TArray<TObjectPtr<class UNodeMappingContainer>> & USkeletalMesh::GetNodeMappingData()
```

Границы Ctags с фрагментами · строки 1598–1604

```
1600 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::NodeMappingData)
1601 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return NodeMappingData;
1603 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296997"></a>

## USkeletalMesh::GetNodeMappingData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1607 · function

```
const TArray<class UNodeMappingContainer * > & USkeletalMesh::GetNodeMappingData() const
```

Границы Ctags с фрагментами · строки 1607–1613

```
1609 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::NodeMappingData, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1610 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return NodeMappingData;
1612 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296998"></a>

## USkeletalMesh::SetNodeMappingData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1615 · function

```
void USkeletalMesh::SetNodeMappingData(const TArray<class UNodeMappingContainer * > & InNodeMappingData)
```

AST с фрагментами · строки 1615–1621

```
1617 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::NodeMappingData)
1618 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NodeMappingData = InNodeMappingData;
1620 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1296999"></a>

## USkeletalMesh::GetNodeMappingContainer

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1624 · prototype

```
class:UNodeMappingContainer * USkeletalMesh::GetNodeMappingContainer(class UBlueprint * SourceAsset) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350842)

<a id="sym-1297000"></a>

## USkeletalMesh::GetAssetImportDataMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1633 · function

```
FName USkeletalMesh::GetAssetImportDataMemberName()
```

AST с фрагментами · строки 1633–1638

```
1635 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, AssetImportData);
1637 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```


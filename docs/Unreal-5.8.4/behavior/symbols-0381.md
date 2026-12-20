# Записи 380001–381000

[По модулям](README.md) · [Предыдущий том](symbols-0380.md) · [Следующий том](symbols-0382.md)

<a id="sym-380001"></a>

## FNiagaraDistributionFloat::FNiagaraDistributionFloat

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 358 · prototype

```
FNiagaraDistributionFloat::FNiagaraDistributionFloat()
```

Явное объявление · строки 358–358

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-380002"></a>

## FNiagaraDistributionFloat::FNiagaraDistributionFloat

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 359 · function

```
FNiagaraDistributionFloat::FNiagaraDistributionFloat(float ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 359–359

```
359 Вызывает InitConstant(ConstantValue)
```

<a id="sym-380003"></a>

## FNiagaraDistributionFloat::FNiagaraDistributionFloat

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 360 · function

```
FNiagaraDistributionFloat::FNiagaraDistributionFloat(std::initializer_list<float> CurvePoints)
```

Передаёт управление InitCurve с аргументами CurvePoints. Сам вызов записан как отдельная инструкция.

AST · строки 360–360

```
360 Вызывает InitCurve(CurvePoints)
```

<a id="sym-380004"></a>

## FNiagaraDistributionFloat::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 362 · function

```
float FNiagaraDistributionFloat::GetDefaultValue()
```

AST · строки 362–362

```
362 Возвращает 0.0f
```

<a id="sym-380005"></a>

## FNiagaraDistributionFloat::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 370 · prototype

```
void FNiagaraDistributionFloat::InitConstant(float Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376114)

<a id="sym-380006"></a>

## FNiagaraDistributionFloat::InitCurve

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 371 · prototype

```
void FNiagaraDistributionFloat::InitCurve(std::initializer_list<float> CurvePoints)
```

[Разбор связанной реализации](symbols-0377.md#sym-376115)

<a id="sym-380007"></a>

## FNiagaraDistributionFloat::InitCurve

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 373 · prototype

```
void FNiagaraDistributionFloat::InitCurve(const TArray<FRichCurveKey> & CurveKeys)
```

[Разбор связанной реализации](symbols-0377.md#sym-376116)

<a id="sym-380008"></a>

## FNiagaraDistributionFloat::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 375 · prototype

```
FNiagaraStatelessRangeFloat FNiagaraDistributionFloat::CalculateRange(const float Default=GetDefaultValue ()) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376117)

<a id="sym-380009"></a>

## FNiagaraDistributionFloat::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 378 · function

```
bool FNiagaraDistributionFloat::operator ==(const FNiagaraDistributionFloat & Other) const
```

AST · строки 378–381

```
380 Возвращает (FNiagaraDistributionBase)*this == (FNiagaraDistributionBase)Other && Values == Other.Values
```

<a id="sym-380010"></a>

## FNiagaraDistributionFloat::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 382 · function

```
int32 FNiagaraDistributionFloat::GetBaseNumberOfChannels() const
```

AST · строки 382–382

```
382 Возвращает 1
```

<a id="sym-380011"></a>

## FNiagaraDistributionFloat::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 383 · prototype

```
void FNiagaraDistributionFloat::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376164)

<a id="sym-380012"></a>

## FNiagaraDistributionFloat::UpdateTimeRangeFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 384 · prototype

```
void FNiagaraDistributionFloat::UpdateTimeRangeFromDistribution(ENiagaraDistributionTimeRangeMode TimeRangeMode,const FVector2f & CustomTimeRange)
```

[Разбор связанной реализации](symbols-0377.md#sym-376167)

<a id="sym-380013"></a>

## FNiagaraDistributionFloat::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 385 · function

```
FNiagaraTypeDefinition FNiagaraDistributionFloat::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetFloatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–385

```
385 Возвращает FNiagaraTypeDefinition::GetFloatDef()
```

<a id="sym-380014"></a>

## FNiagaraDistributionVector2::FNiagaraDistributionVector2

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 394 · prototype

```
FNiagaraDistributionVector2::FNiagaraDistributionVector2()
```

Явное объявление · строки 394–394

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-380015"></a>

## FNiagaraDistributionVector2::FNiagaraDistributionVector2

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 395 · function

```
FNiagaraDistributionVector2::FNiagaraDistributionVector2(const float ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 395–395

```
395 Вызывает InitConstant(ConstantValue)
```

<a id="sym-380016"></a>

## FNiagaraDistributionVector2::FNiagaraDistributionVector2

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 396 · function

```
FNiagaraDistributionVector2::FNiagaraDistributionVector2(const FVector2f & ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 396–396

```
396 Вызывает InitConstant(ConstantValue)
```

<a id="sym-380017"></a>

## FNiagaraDistributionVector2::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 398 · function

```
FVector2f FNiagaraDistributionVector2::GetDefaultValue()
```

AST · строки 398–398

```
398 Возвращает FVector2f::ZeroVector
```

<a id="sym-380018"></a>

## FNiagaraDistributionVector2::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 406 · prototype

```
void FNiagaraDistributionVector2::InitConstant(const float Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376118)

<a id="sym-380019"></a>

## FNiagaraDistributionVector2::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 407 · prototype

```
void FNiagaraDistributionVector2::InitConstant(const FVector2f & Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376119)

<a id="sym-380020"></a>

## FNiagaraDistributionVector2::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 408 · prototype

```
FNiagaraStatelessRangeVector2 FNiagaraDistributionVector2::CalculateRange(const FVector2f & Default=GetDefaultValue ()) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376120)

<a id="sym-380021"></a>

## FNiagaraDistributionVector2::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 411 · function

```
int32 FNiagaraDistributionVector2::GetBaseNumberOfChannels() const
```

AST · строки 411–411

```
411 Возвращает 2
```

<a id="sym-380022"></a>

## FNiagaraDistributionVector2::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 412 · prototype

```
void FNiagaraDistributionVector2::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376168)

<a id="sym-380023"></a>

## FNiagaraDistributionVector2::UpdateTimeRangeFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 413 · prototype

```
void FNiagaraDistributionVector2::UpdateTimeRangeFromDistribution(ENiagaraDistributionTimeRangeMode TimeRangeMode,const FVector2f & CustomTimeRange)
```

[Разбор связанной реализации](symbols-0377.md#sym-376171)

<a id="sym-380024"></a>

## FNiagaraDistributionVector2::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 414 · function

```
FNiagaraTypeDefinition FNiagaraDistributionVector2::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetVec2Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает FNiagaraTypeDefinition::GetVec2Def()
```

<a id="sym-380025"></a>

## FNiagaraDistributionVector3::FNiagaraDistributionVector3

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 423 · prototype

```
FNiagaraDistributionVector3::FNiagaraDistributionVector3()
```

Явное объявление · строки 423–423

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-380026"></a>

## FNiagaraDistributionVector3::FNiagaraDistributionVector3

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 424 · function

```
FNiagaraDistributionVector3::FNiagaraDistributionVector3(const float ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 424–424

```
424 Вызывает InitConstant(ConstantValue)
```

<a id="sym-380027"></a>

## FNiagaraDistributionVector3::FNiagaraDistributionVector3

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 425 · function

```
FNiagaraDistributionVector3::FNiagaraDistributionVector3(const FVector3f & ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 425–425

```
425 Вызывает InitConstant(ConstantValue)
```

<a id="sym-380028"></a>

## FNiagaraDistributionVector3::FNiagaraDistributionVector3

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 426 · function

```
FNiagaraDistributionVector3::FNiagaraDistributionVector3(std::initializer_list<float> CurvePoints)
```

Передаёт управление InitCurve с аргументами CurvePoints. Сам вызов записан как отдельная инструкция.

AST · строки 426–426

```
426 Вызывает InitCurve(CurvePoints)
```

<a id="sym-380029"></a>

## FNiagaraDistributionVector3::FNiagaraDistributionVector3

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 427 · function

```
FNiagaraDistributionVector3::FNiagaraDistributionVector3(std::initializer_list<FVector3f> CurvePoints)
```

Передаёт управление InitCurve с аргументами CurvePoints. Сам вызов записан как отдельная инструкция.

AST · строки 427–427

```
427 Вызывает InitCurve(CurvePoints)
```

<a id="sym-380030"></a>

## FNiagaraDistributionVector3::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 429 · function

```
FVector3f FNiagaraDistributionVector3::GetDefaultValue()
```

AST · строки 429–429

```
429 Возвращает FVector3f::ZeroVector
```

<a id="sym-380031"></a>

## FNiagaraDistributionVector3::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 437 · prototype

```
void FNiagaraDistributionVector3::InitConstant(const float Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376121)

<a id="sym-380032"></a>

## FNiagaraDistributionVector3::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 438 · prototype

```
void FNiagaraDistributionVector3::InitConstant(const FVector3f & Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376122)

<a id="sym-380033"></a>

## FNiagaraDistributionVector3::InitCurve

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 439 · prototype

```
void FNiagaraDistributionVector3::InitCurve(std::initializer_list<float> CurvePoints)
```

[Разбор связанной реализации](symbols-0377.md#sym-376123)

<a id="sym-380034"></a>

## FNiagaraDistributionVector3::InitCurve

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 440 · prototype

```
void FNiagaraDistributionVector3::InitCurve(std::initializer_list<FVector3f> CurvePoints)
```

[Разбор связанной реализации](symbols-0377.md#sym-376124)

<a id="sym-380035"></a>

## FNiagaraDistributionVector3::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 441 · prototype

```
FNiagaraStatelessRangeVector3 FNiagaraDistributionVector3::CalculateRange(const FVector3f & Default=GetDefaultValue ()) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376125)

<a id="sym-380036"></a>

## FNiagaraDistributionVector3::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 444 · function

```
int32 FNiagaraDistributionVector3::GetBaseNumberOfChannels() const
```

AST · строки 444–444

```
444 Возвращает 3
```

<a id="sym-380037"></a>

## FNiagaraDistributionVector3::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 445 · prototype

```
void FNiagaraDistributionVector3::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376172)

<a id="sym-380038"></a>

## FNiagaraDistributionVector3::UpdateTimeRangeFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 446 · prototype

```
void FNiagaraDistributionVector3::UpdateTimeRangeFromDistribution(ENiagaraDistributionTimeRangeMode TimeRangeMode,const FVector2f & CustomTimeRange)
```

[Разбор связанной реализации](symbols-0377.md#sym-376175)

<a id="sym-380039"></a>

## FNiagaraDistributionVector3::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 447 · function

```
FNiagaraTypeDefinition FNiagaraDistributionVector3::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–447

```
447 Возвращает FNiagaraTypeDefinition::GetVec3Def()
```

<a id="sym-380040"></a>

## FNiagaraDistributionPosition::FNiagaraDistributionPosition

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 456 · prototype

```
FNiagaraDistributionPosition::FNiagaraDistributionPosition()
```

Явное объявление · строки 456–456

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-380041"></a>

## FNiagaraDistributionPosition::FNiagaraDistributionPosition

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 457 · function

```
FNiagaraDistributionPosition::FNiagaraDistributionPosition(const float ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 457–457

```
457 Вызывает InitConstant(ConstantValue)
```

<a id="sym-380042"></a>

## FNiagaraDistributionPosition::FNiagaraDistributionPosition

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 458 · function

```
FNiagaraDistributionPosition::FNiagaraDistributionPosition(const FVector3f & ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 458–458

```
458 Вызывает InitConstant(ConstantValue)
```

<a id="sym-380043"></a>

## FNiagaraDistributionPosition::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 461 · function

```
FNiagaraTypeDefinition FNiagaraDistributionPosition::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetPositionDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает FNiagaraTypeDefinition::GetPositionDef()
```

<a id="sym-380044"></a>

## FNiagaraDistributionColor::FNiagaraDistributionColor

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 470 · prototype

```
FNiagaraDistributionColor::FNiagaraDistributionColor()
```

Явное объявление · строки 470–470

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-380045"></a>

## FNiagaraDistributionColor::FNiagaraDistributionColor

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 471 · function

```
FNiagaraDistributionColor::FNiagaraDistributionColor(const FLinearColor & ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 471–471

```
471 Вызывает InitConstant(ConstantValue)
```

<a id="sym-380046"></a>

## FNiagaraDistributionColor::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 473 · function

```
FLinearColor FNiagaraDistributionColor::GetDefaultValue()
```

AST · строки 473–473

```
473 Возвращает FLinearColor::White
```

<a id="sym-380047"></a>

## FNiagaraDistributionColor::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 481 · prototype

```
void FNiagaraDistributionColor::InitConstant(const FLinearColor & Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376126)

<a id="sym-380048"></a>

## FNiagaraDistributionColor::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 482 · prototype

```
FNiagaraStatelessRangeColor FNiagaraDistributionColor::CalculateRange(const FLinearColor & Default=GetDefaultValue ()) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376127)

<a id="sym-380049"></a>

## FNiagaraDistributionColor::DisplayAsColor

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 485 · function

```
bool FNiagaraDistributionColor::DisplayAsColor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 485–485

```
485 Возвращает true
```

<a id="sym-380050"></a>

## FNiagaraDistributionColor::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 486 · function

```
int32 FNiagaraDistributionColor::GetBaseNumberOfChannels() const
```

AST · строки 486–486

```
486 Возвращает 4
```

<a id="sym-380051"></a>

## FNiagaraDistributionColor::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 487 · prototype

```
void FNiagaraDistributionColor::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376176)

<a id="sym-380052"></a>

## FNiagaraDistributionColor::UpdateTimeRangeFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 488 · prototype

```
void FNiagaraDistributionColor::UpdateTimeRangeFromDistribution(ENiagaraDistributionTimeRangeMode TimeRangeMode,const FVector2f & CustomTimeRange)
```

[Разбор связанной реализации](symbols-0377.md#sym-376179)

<a id="sym-380053"></a>

## FNiagaraDistributionColor::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 489 · function

```
FNiagaraTypeDefinition FNiagaraDistributionColor::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetColorDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–489

```
489 Возвращает FNiagaraTypeDefinition::GetColorDef()
```

<a id="sym-380054"></a>

## FNiagaraDistributionColor::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 490 · prototype

```
bool FNiagaraDistributionColor::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0377.md#sym-376186)

<a id="sym-380055"></a>

## FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 499 · prototype

```
FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat()
```

[Разбор связанной реализации](symbols-0377.md#sym-376128)

<a id="sym-380056"></a>

## FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 500 · prototype

```
FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat(ENiagaraDistributionCurveLUTMode InLUTMode)
```

[Разбор связанной реализации](symbols-0377.md#sym-376129)

<a id="sym-380057"></a>

## FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 501 · prototype

```
FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat(std::initializer_list<float> CurvePoints)
```

[Разбор связанной реализации](symbols-0377.md#sym-376130)

<a id="sym-380058"></a>

## FNiagaraDistributionCurveFloat::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 510 · function

```
bool FNiagaraDistributionCurveFloat::operator ==(const FNiagaraDistributionCurveFloat & Other) const
```

AST · строки 510–513

```
512 Возвращает (FNiagaraDistributionBase)*this == (FNiagaraDistributionBase)Other && Values == Other.Values
```

<a id="sym-380059"></a>

## FNiagaraDistributionCurveFloat::AllowDistributionMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 515 · function

```
bool FNiagaraDistributionCurveFloat::AllowDistributionMode(ENiagaraDistributionMode InMode,const FProperty * Property) const
```

Возвращает результат InternalAllowCurveDistribution с аргументами InMode, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–515

```
515 Возвращает InternalAllowCurveDistribution(InMode, Property)
```

<a id="sym-380060"></a>

## FNiagaraDistributionCurveFloat::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 516 · function

```
int32 FNiagaraDistributionCurveFloat::GetBaseNumberOfChannels() const
```

AST · строки 516–516

```
516 Возвращает 1
```

<a id="sym-380061"></a>

## FNiagaraDistributionCurveFloat::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 517 · prototype

```
void FNiagaraDistributionCurveFloat::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376180)

<a id="sym-380062"></a>

## FNiagaraDistributionCurveVector3::FNiagaraDistributionCurveVector3

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 529 · prototype

```
FNiagaraDistributionCurveVector3::FNiagaraDistributionCurveVector3()
```

[Разбор связанной реализации](symbols-0377.md#sym-376131)

<a id="sym-380063"></a>

## FNiagaraDistributionCurveVector3::FNiagaraDistributionCurveVector3

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 530 · prototype

```
FNiagaraDistributionCurveVector3::FNiagaraDistributionCurveVector3(ENiagaraDistributionCurveLUTMode InLUTMode)
```

[Разбор связанной реализации](symbols-0377.md#sym-376132)

<a id="sym-380064"></a>

## FNiagaraDistributionCurveVector3::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 539 · function

```
bool FNiagaraDistributionCurveVector3::operator ==(const FNiagaraDistributionCurveVector3 & Other) const
```

AST · строки 539–542

```
541 Возвращает (FNiagaraDistributionBase)*this == (FNiagaraDistributionBase)Other && Values == Other.Values
```

<a id="sym-380065"></a>

## FNiagaraDistributionCurveVector3::AllowDistributionMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 544 · function

```
bool FNiagaraDistributionCurveVector3::AllowDistributionMode(ENiagaraDistributionMode InMode,const FProperty * Property) const
```

Возвращает результат InternalAllowCurveDistribution с аргументами InMode, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–544

```
544 Возвращает InternalAllowCurveDistribution(InMode, Property)
```

<a id="sym-380066"></a>

## FNiagaraDistributionCurveVector3::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 545 · function

```
int32 FNiagaraDistributionCurveVector3::GetBaseNumberOfChannels() const
```

AST · строки 545–545

```
545 Возвращает 3
```

<a id="sym-380067"></a>

## FNiagaraDistributionCurveVector3::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 546 · prototype

```
void FNiagaraDistributionCurveVector3::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376183)

<a id="sym-380068"></a>

## FNiagaraStatelessRangeDefaultValue::Zero

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 8 · function

```
int32 FNiagaraStatelessRangeDefaultValue::Zero()
```

AST · строки 8–8

```
8 Возвращает 0
```

<a id="sym-380069"></a>

## FNiagaraStatelessRangeDefaultValue::Zero

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 9 · function

```
float FNiagaraStatelessRangeDefaultValue::Zero()
```

AST · строки 9–9

```
9 Возвращает 0.0f
```

<a id="sym-380070"></a>

## FNiagaraStatelessRangeDefaultValue::Zero

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 10 · function

```
const FVector2f FNiagaraStatelessRangeDefaultValue::Zero()
```

Возвращает результат FVector2f с аргументами 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–10

```
10 Возвращает FVector2f(0.0f, 0.0f)
```

<a id="sym-380071"></a>

## FNiagaraStatelessRangeDefaultValue::Zero

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 11 · function

```
const FVector3f FNiagaraStatelessRangeDefaultValue::Zero()
```

Возвращает результат FVector3f с аргументами 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–11

```
11 Возвращает FVector3f(0.0f, 0.0f, 0.0f)
```

<a id="sym-380072"></a>

## FNiagaraStatelessRangeDefaultValue::Zero

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 12 · function

```
const FVector4f FNiagaraStatelessRangeDefaultValue::Zero()
```

Возвращает результат FVector4f с аргументами 0.0f, 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-380073"></a>

## FNiagaraStatelessRangeDefaultValue::Zero

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 13 · function

```
const FLinearColor FNiagaraStatelessRangeDefaultValue::Zero()
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-380074"></a>

## FNiagaraStatelessRangeDefaultValue::Zero

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 14 · function

```
const FRotator3f FNiagaraStatelessRangeDefaultValue::Zero()
```

AST · строки 14–14

```
14 Возвращает FRotator3f::ZeroRotator
```

<a id="sym-380075"></a>

## FNiagaraStatelessRange::FNiagaraStatelessRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 21 · prototype

```
FNiagaraStatelessRange::FNiagaraStatelessRange()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-380076"></a>

## FNiagaraStatelessRange::FNiagaraStatelessRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 22 · prototype

```
FNiagaraStatelessRange::FNiagaraStatelessRange(const FNiagaraStatelessRange & Other)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-380077"></a>

## FNiagaraStatelessRange::FNiagaraStatelessRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 23 · function

```
FNiagaraStatelessRange::FNiagaraStatelessRange(const ValueType & InMinMax)
```

AST · строки 23–23

```
23 Инициализирует — : Min(InMinMax), Max(InMinMax)
23 Пустое тело функции.
```

<a id="sym-380078"></a>

## FNiagaraStatelessRange::FNiagaraStatelessRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 24 · function

```
FNiagaraStatelessRange::FNiagaraStatelessRange(const ValueType & InMin,const ValueType & InMax)
```

AST · строки 24–24

```
24 Инициализирует — : Min(InMin), Max(InMax)
24 Пустое тело функции.
```

<a id="sym-380079"></a>

## FNiagaraStatelessRange::GetScale

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessRange.h, строка 26 · function

```
ValueType FNiagaraStatelessRange::GetScale() const
```

AST · строки 26–26

```
26 Возвращает Max - Min
```

<a id="sym-380080"></a>

## UAnimNotifyState_TimedNiagaraEffect::UAnimNotifyState_TimedNiagaraEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 15 · function

```
UAnimNotifyState_TimedNiagaraEffect::UAnimNotifyState_TimedNiagaraEffect(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в Template значение nullptr
19 Вызывает LocationOffset.Set(0.0f, 0.0f, 0.0f)
20 Записывает в RotationOffset значение FRotator(0.0f, 0.0f, 0.0f)
```

<a id="sym-380081"></a>

## UAnimNotifyState_TimedNiagaraEffect::SpawnEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 23 · function

```
UFXSystemComponent * UAnimNotifyState_TimedNiagaraEffect::SpawnEffect(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation) const
```

AST · строки 23–48

```
26 Если (ValidateParameters(MeshComp))
28   Объявляет — FFXSystemSpawnParameters SpawnParams;
29   Записывает в SpawnParams.SystemTemplate значение Template
30   Записывает в SpawnParams.AttachToComponent значение MeshComp
31   Записывает в SpawnParams.AttachPointName значение SocketName
32   Записывает в SpawnParams.Location значение LocationOffset
33   Записывает в SpawnParams.Rotation значение RotationOffset
34   Записывает в SpawnParams.Scale значение Scale
35   Записывает в SpawnParams.LocationType значение EAttachLocation::KeepRelativeOffset
36   Записывает в SpawnParams.bAutoDestroy значение !bDestroyAtEnd
38   Если (UNiagaraComponent* NewComponent = UNiagaraFunctionLibrary::SpawnSystemAttachedWithParams(SpawnParams))
40     Если (bApplyRateScaleAsTimeDilation)
42       Вызывает NewComponent->SetCustomTimeDilation(Animation->RateScale)
44     Возвращает NewComponent
47 Возвращает nullptr
```

<a id="sym-380082"></a>

## UAnimNotifyState_TimedNiagaraEffect::GetSpawnedEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 50 · function

```
UFXSystemComponent * UAnimNotifyState_TimedNiagaraEffect::GetSpawnedEffect(UMeshComponent * MeshComp)
```

AST · строки 50–73

```
52 Если (MeshComp)
54   Объявляет — TArray<USceneComponent*> Children;
55   Вызывает MeshComp->GetChildrenComponents(false, Children)
57   Если (Children.Num())
59     Перебор — for (USceneComponent* Component : Children)
61       Если (Component && Component->ComponentHasTag(GetSpawnedComponentTag()))
63         Если (UFXSystemComponent* FXComponent = CastChecked<UFXSystemComponent>(Component))
65           Возвращает FXComponent
72 Возвращает nullptr
```

<a id="sym-380083"></a>

## UAnimNotifyState_TimedNiagaraEffect::NotifyBegin

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 75 · function

```
void UAnimNotifyState_TimedNiagaraEffect::NotifyBegin(USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,float TotalDuration,const FAnimNotifyEventReference & EventReference)
```

AST · строки 75–84

```
77 Если (UFXSystemComponent* Component = SpawnEffect(MeshComp, Animation))
80   Вызывает Component->ComponentTags.AddUnique(GetSpawnedComponentTag())
83 Вызывает Super::NotifyBegin(MeshComp, Animation, TotalDuration, EventReference)
```

<a id="sym-380084"></a>

## UAnimNotifyState_TimedNiagaraEffect::NotifyEnd

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 86 · function

```
void UAnimNotifyState_TimedNiagaraEffect::NotifyEnd(USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

AST · строки 86–106

```
88 Если (UFXSystemComponent* FXComponent = GetSpawnedEffect(MeshComp))
91   Вызывает FXComponent->ComponentTags.Remove(GetSpawnedComponentTag())
95   Если (bDestroyAtEnd)
97     Вызывает FXComponent->DestroyComponent()
99   Иначе
101     Вызывает FXComponent->Deactivate()
105 Вызывает Super::NotifyEnd(MeshComp, Animation, EventReference)
```

<a id="sym-380085"></a>

## UAnimNotifyState_TimedNiagaraEffect::ValidateParameters

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 108 · function

```
bool UAnimNotifyState_TimedNiagaraEffect::ValidateParameters(USkeletalMeshComponent * MeshComp) const
```

AST · строки 108–122

```
110 Объявляет — bool bValid = true;
112 Если (!Template)
114   Записывает в bValid значение false
116 Иначе
116   Если (!MeshComp->DoesSocketExist(SocketName) && MeshComp->GetBoneIndex(SocketName) == INDEX_NONE)
118     Записывает в bValid значение false
121 Возвращает bValid
```

<a id="sym-380086"></a>

## UAnimNotifyState_TimedNiagaraEffect::GetSpawnedComponentTag

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 124 · function

```
FName UAnimNotifyState_TimedNiagaraEffect::GetSpawnedComponentTag() const
```

AST · строки 124–131

```
127 Объявляет — FName NotifyName = GetFName();
128 Вызывает NotifyName.SetNumber(GetUniqueID())
130 Возвращает NotifyName
```

<a id="sym-380087"></a>

## UAnimNotifyState_TimedNiagaraEffect::GetNotifyName_Implementation

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 133 · function

```
FString UAnimNotifyState_TimedNiagaraEffect::GetNotifyName_Implementation() const
```

AST · строки 133–141

```
135 Если (Template)
137   Возвращает Template->GetName()
140 Возвращает UAnimNotifyState::GetNotifyName_Implementation()
```

<a id="sym-380088"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::UAnimNotifyState_TimedNiagaraEffectAdvanced

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 145 · function

```
UAnimNotifyState_TimedNiagaraEffectAdvanced::UAnimNotifyState_TimedNiagaraEffectAdvanced(const FObjectInitializer & ObjectInitializer)
```

AST · строки 145–149

```
146 Инициализирует — : Super(ObjectInitializer)
148 Записывает в NotifyProgressUserParameter значение FName("NormalizedNotifyProgress")
```

<a id="sym-380089"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::Serialize

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 151 · function

```
void UAnimNotifyState_TimedNiagaraEffectAdvanced::Serialize(FArchive & Ar)
```

AST · строки 151–164

```
153 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
155 Вызывает Super::Serialize(Ar)
157 Если (Ar.IsLoading())
159   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNotifyAddRateScale)
161     Записывает в bApplyRateScaleToProgress значение false
```

<a id="sym-380090"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::PostLoad

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 167 · function

```
void UAnimNotifyState_TimedNiagaraEffectAdvanced::PostLoad()
```

AST · строки 167–174

```
169 Вызывает Super::PostLoad()
170 Если (!bEnableNormalizedNotifyProgress_DEPRECATED)
172   Записывает в NotifyProgressType значение ENiagaraAnimNotifyProgressType::None
```

<a id="sym-380091"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyBegin

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 177 · function

```
void UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyBegin(USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,float TotalDuration,const FAnimNotifyEventReference & EventReference)
```

AST · строки 177–184

```
179 Вызывает Super::NotifyBegin(MeshComp, Animation, TotalDuration, EventReference)
181 Объявляет — FInstanceProgressInfo& NewInfo = ProgressInfoMap.Add(MeshComp);
182 Записывает в NewInfo.Duration значение TotalDuration
183 Записывает в NewInfo.Elapsed значение 0.0f
```

<a id="sym-380092"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyEnd

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 186 · function

```
void UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyEnd(USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

AST · строки 186–190

```
188 Вызывает Super::NotifyEnd(MeshComp, Animation, EventReference)
189 Вызывает ProgressInfoMap.Remove(MeshComp)
```

<a id="sym-380093"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyTick

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 192 · function

```
void UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyTick(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float FrameDeltaTime,const FAnimNotifyEventReference & EventReference)
```

AST · строки 192–255

```
194 Вызывает Super::NotifyTick(MeshComp, Animation, FrameDeltaTime, EventReference)
198 Если (FInstanceProgressInfo* ProgressInfo = ProgressInfoMap.Find(MeshComp))
200   Объявляет — const float RateScale = bApplyRateScaleToProgress ? FMath::Abs(Animation->RateScale) : 1.0f;
201   Обновляет ProgressInfo->Elapsed операцией += с FrameDeltaTime * RateScale
204 Если (UFXSystemComponent* FXComponent = GetSpawnedEffect(MeshComp))
207   Если (NotifyProgressType != ENiagaraAnimNotifyProgressType::None && !NotifyProgressUserParameter.IsNone())
209     Объявляет — float NotifyProgress = GetNotifyProgress(MeshComp);
210     Если (NotifyProgressType == ENiagaraAnimNotifyProgressType::Reverse)
212       Записывает в NotifyProgress значение 1.0f - NotifyProgress
214     Вызывает FXComponent->SetFloatParameter(NotifyProgressUserParameter, NotifyProgress)
218   Если (AnimCurves.Num() != 0)
220     Если (UAnimInstance* AnimInst = MeshComp->GetAnimInstance())
222       Цикл — for (int32 Index = 0; Index != AnimCurves.Num(); ++Index)
224         Объявляет — FName CurveName = AnimCurves[Index].AnimCurveName;
225         Объявляет — FName NiagaraUserVariableName = AnimCurves[Index].UserVariableName;
226         Если ((!CurveName.IsNone()) && (!NiagaraUserVariableName.IsNone()))
228           Объявляет — float CurveValue = 0.0f;
229           Если (AnimInst->GetCurveValue(CurveName, CurveValue))
231             Вызывает FXComponent->SetFloatParameter(NiagaraUserVariableName, CurveValue)
236     Иначе
239       Цикл — for (int32 Index = 0; Index != AnimCurves.Num(); ++Index)
241         Объявляет — FName CurveName = AnimCurves[Index].AnimCurveName;
242         Объявляет — FName NiagaraUserVariableName = AnimCurves[Index].UserVariableName;
243         Если ((!CurveName.IsNone()) && (!NiagaraUserVariableName.IsNone()))
245           Объявляет — float CurveValue = 0.0f;
246           Если (MeshComp->GetCurveValue(CurveName, 0.0f, CurveValue))
248             Вызывает FXComponent->SetFloatParameter(NiagaraUserVariableName, CurveValue)
```

<a id="sym-380094"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::GetNotifyProgress

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotifyState_TimedNiagaraEffect.cpp, строка 257 · function

```
float UAnimNotifyState_TimedNiagaraEffectAdvanced::GetNotifyProgress(UMeshComponent * MeshComp)
```

AST · строки 257–264

```
259 Если (FInstanceProgressInfo* ProgressInfo = ProgressInfoMap.Find(MeshComp))
261   Возвращает FMath::Clamp(ProgressInfo->Elapsed / FMath::Max(ProgressInfo->Duration, SMALL_NUMBER), 0.0f, 1.0f)
263 Возвращает 0.0f
```

<a id="sym-380095"></a>

## UAnimNotify_PlayNiagaraEffect::UAnimNotify_PlayNiagaraEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotify_PlayNiagaraEffect.cpp, строка 22 · function

```
UAnimNotify_PlayNiagaraEffect::UAnimNotify_PlayNiagaraEffect()
```

AST · строки 22–32

```
23 Инициализирует — : Super()
25 Записывает в Attached значение true
26 Записывает в Scale значение FVector(1.f)
27 Записывает в bAbsoluteScale значение false
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Записывает в NotifyColor значение FColor(192, 255, 99, 255)
```

<a id="sym-380096"></a>

## UAnimNotify_PlayNiagaraEffect::PostLoad

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotify_PlayNiagaraEffect.cpp, строка 34 · function

```
void UAnimNotify_PlayNiagaraEffect::PostLoad()
```

AST · строки 34–39

```
36 Вызывает Super::PostLoad()
38 Записывает в RotationOffsetQuat значение FQuat(RotationOffset)
```

<a id="sym-380097"></a>

## UAnimNotify_PlayNiagaraEffect::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotify_PlayNiagaraEffect.cpp, строка 42 · function

```
void UAnimNotify_PlayNiagaraEffect::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 42–50

```
44 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
46 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimNotify_PlayNiagaraEffect, RotationOffset))
48   Записывает в RotationOffsetQuat значение FQuat(RotationOffset)
```

<a id="sym-380098"></a>

## UAnimNotify_PlayNiagaraEffect::ValidateAssociatedAssets

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotify_PlayNiagaraEffect.cpp, строка 52 · function

```
void UAnimNotify_PlayNiagaraEffect::ValidateAssociatedAssets()
```

AST · строки 52–75

```
54 Объявляет — static const FName NAME_AssetCheck("AssetCheck");
56 Если ((Template != nullptr) && (Template->IsLooping()))
58   Объявляет — UObject* ContainingAsset = GetContainingAsset();
60   Объявляет — FMessageLog AssetCheckLog(NAME_AssetCheck);
62   Объявляет — const FText MessageLooping = FText::Format( NSLOCTEXT("AnimNotify", "NiagaraSystem_ShouldNotLoop", "Niagara system {0} used in anim notify for asset {1} is set to looping, but the slot is a one-shot (it won't be played to avoid leaking a component per notify)."), FText::AsCultureInvariant(Template->GetPathName()), FText::AsCultureInvariant(ContainingAsset->GetPathName()));
66   Вызывает AssetCheckLog.Warning() ->AddToken(FUObjectToken::Create(ContainingAsset)) ->AddToken(FTextToken::Create(MessageLooping))
70   Если (GIsEditor)
72     Вызывает AssetCheckLog.Notify(MessageLooping, EMessageSeverity::Warning, /*bForce=*/ true)
```

<a id="sym-380099"></a>

## UAnimNotify_PlayNiagaraEffect::Notify

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotify_PlayNiagaraEffect.cpp, строка 78 · function

```
void UAnimNotify_PlayNiagaraEffect::Notify(class USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

AST · строки 78–85

```
81 Записывает в SpawnedEffect значение SpawnEffect(MeshComp, Animation)
84 Вызывает Super::Notify(MeshComp, Animation, EventReference)
```

<a id="sym-380100"></a>

## UAnimNotify_PlayNiagaraEffect::GetNotifyName_Implementation

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotify_PlayNiagaraEffect.cpp, строка 87 · function

```
FString UAnimNotify_PlayNiagaraEffect::GetNotifyName_Implementation() const
```

AST · строки 87–97

```
89 Если (Template)
91   Возвращает Template->GetName()
93 Иначе
95   Возвращает Super::GetNotifyName_Implementation()
```

<a id="sym-380101"></a>

## UAnimNotify_PlayNiagaraEffect::SpawnEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotify_PlayNiagaraEffect.cpp, строка 99 · function

```
UFXSystemComponent * UAnimNotify_PlayNiagaraEffect::SpawnEffect(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation)
```

AST · строки 99–128

```
101 Объявляет — UFXSystemComponent* ReturnComp = nullptr;
103 Если (Template)
105   Если (Template->IsLooping())
107     Возвращает ReturnComp
110   Если (Attached)
112     Записывает в ReturnComp значение UNiagaraFunctionLibrary::SpawnSystemAttached(Template, MeshComp, SocketName, LocationOffset, RotationOffset, EAttachLocation::KeepRelativeOffset, true)
114   Иначе
116     Объявляет — const FTransform MeshTransform = MeshComp->GetSocketTransform(SocketName);
117     Записывает в ReturnComp значение UNiagaraFunctionLibrary::SpawnSystemAtLocation(MeshComp->GetWorld(), Template, MeshTransform.TransformPosition(LocationOffset), (MeshTransform.GetRotation() * RotationOffsetQuat).Rotator(), FVector(1.0f),true)
120   Если (ReturnComp != nullptr)
122     Вызывает ReturnComp->SetUsingAbsoluteScale(bAbsoluteScale)
123     Вызывает ReturnComp->SetRelativeScale3D_Direct(Scale)
127 Возвращает ReturnComp
```

<a id="sym-380102"></a>

## UAnimNotify_PlayNiagaraEffect::GetSpawnedEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/AnimNotify_PlayNiagaraEffect.cpp, строка 130 · function

```
UFXSystemComponent * UAnimNotify_PlayNiagaraEffect::GetSpawnedEffect()
```

AST · строки 130–133

```
132 Возвращает SpawnedEffect
```

<a id="sym-380103"></a>

## IMPLEMENT_MODULE

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Private/NiagaraAnimNotifiesModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(INiagaraAnimNotifiesModule,NiagaraAnimNotifies)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-380104"></a>

## UAnimNotifyState_TimedNiagaraEffect::NotifyBegin

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 64 · prototype

```
void UAnimNotifyState_TimedNiagaraEffect::NotifyBegin(class USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,float TotalDuration,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0381.md#sym-380083)

<a id="sym-380105"></a>

## UAnimNotifyState_TimedNiagaraEffect::NotifyEnd

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 65 · prototype

```
void UAnimNotifyState_TimedNiagaraEffect::NotifyEnd(class USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0381.md#sym-380084)

<a id="sym-380106"></a>

## UAnimNotifyState_TimedNiagaraEffect::GetNotifyName_Implementation

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 68 · prototype

```
FString UAnimNotifyState_TimedNiagaraEffect::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380087)

Комментарий исходника

```
Overridden from UAnimNotifyState to provide custom notify name.
```

<a id="sym-380107"></a>

## UAnimNotifyState_TimedNiagaraEffect::GetSpawnedEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 72 · prototype

```
UFXSystemComponent * UAnimNotifyState_TimedNiagaraEffect::GetSpawnedEffect(UMeshComponent * MeshComp)
```

[Разбор связанной реализации](symbols-0381.md#sym-380082)

Комментарий исходника

```
Return FXSystemComponent created from SpawnEffect
```

<a id="sym-380108"></a>

## UAnimNotifyState_TimedNiagaraEffect::SpawnEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 76 · prototype

```
UFXSystemComponent * UAnimNotifyState_TimedNiagaraEffect::SpawnEffect(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380081)

Комментарий исходника

```
Spawns the NiagaraSystemComponent. Called from Notify.
```

<a id="sym-380109"></a>

## UAnimNotifyState_TimedNiagaraEffect::ValidateParameters

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 78 · prototype

```
bool UAnimNotifyState_TimedNiagaraEffect::ValidateParameters(USkeletalMeshComponent * MeshComp) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380085)

<a id="sym-380110"></a>

## UAnimNotifyState_TimedNiagaraEffect::GetSpawnedComponentTag

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 80 · prototype

```
FName UAnimNotifyState_TimedNiagaraEffect::GetSpawnedComponentTag() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380086)

<a id="sym-380111"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::Serialize

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 103 · prototype

```
void UAnimNotifyState_TimedNiagaraEffectAdvanced::Serialize(class FArchive & Ar)
```

[Разбор связанной реализации](symbols-0381.md#sym-380089)

<a id="sym-380112"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::PostLoad

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 105 · prototype

```
void UAnimNotifyState_TimedNiagaraEffectAdvanced::PostLoad()
```

[Разбор связанной реализации](symbols-0381.md#sym-380090)

<a id="sym-380113"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyBegin

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 108 · prototype

```
void UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyBegin(class USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,float TotalDuration,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0381.md#sym-380091)

<a id="sym-380114"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyEnd

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 109 · prototype

```
void UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyEnd(class USkeletalMeshComponent * MeshComp,class UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0381.md#sym-380092)

<a id="sym-380115"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyTick

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 110 · prototype

```
void UAnimNotifyState_TimedNiagaraEffectAdvanced::NotifyTick(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float FrameDeltaTime,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0381.md#sym-380093)

<a id="sym-380116"></a>

## UAnimNotifyState_TimedNiagaraEffectAdvanced::GetNotifyProgress

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotifyState_TimedNiagaraEffect.h, строка 114 · prototype

```
float UAnimNotifyState_TimedNiagaraEffectAdvanced::GetNotifyProgress(UMeshComponent * MeshComp)
```

[Разбор связанной реализации](symbols-0381.md#sym-380094)

Комментарий исходника

```
Returns a 0 to 1 value for the progress of this component along the notify.
```

<a id="sym-380117"></a>

## UAnimNotify_PlayNiagaraEffect::UAnimNotify_PlayNiagaraEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotify_PlayNiagaraEffect.h, строка 25 · prototype

```
UAnimNotify_PlayNiagaraEffect::UAnimNotify_PlayNiagaraEffect()
```

[Разбор связанной реализации](symbols-0381.md#sym-380095)

<a id="sym-380118"></a>

## UAnimNotify_PlayNiagaraEffect::PostLoad

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotify_PlayNiagaraEffect.h, строка 28 · prototype

```
void UAnimNotify_PlayNiagaraEffect::PostLoad()
```

[Разбор связанной реализации](symbols-0381.md#sym-380096)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-380119"></a>

## UAnimNotify_PlayNiagaraEffect::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotify_PlayNiagaraEffect.h, строка 30 · prototype

```
void UAnimNotify_PlayNiagaraEffect::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0381.md#sym-380097)

<a id="sym-380120"></a>

## UAnimNotify_PlayNiagaraEffect::GetNotifyName_Implementation

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotify_PlayNiagaraEffect.h, строка 35 · prototype

```
FString UAnimNotify_PlayNiagaraEffect::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380100)

Комментарий исходника

```
Begin UAnimNotify interface
```

<a id="sym-380121"></a>

## UAnimNotify_PlayNiagaraEffect::Notify

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotify_PlayNiagaraEffect.h, строка 37 · prototype

```
void UAnimNotify_PlayNiagaraEffect::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0381.md#sym-380099)

<a id="sym-380122"></a>

## UAnimNotify_PlayNiagaraEffect::ValidateAssociatedAssets

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotify_PlayNiagaraEffect.h, строка 39 · prototype

```
void UAnimNotify_PlayNiagaraEffect::ValidateAssociatedAssets()
```

[Разбор связанной реализации](symbols-0381.md#sym-380098)

<a id="sym-380123"></a>

## UAnimNotify_PlayNiagaraEffect::GetSpawnedEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotify_PlayNiagaraEffect.h, строка 65 · prototype

```
UFXSystemComponent * UAnimNotify_PlayNiagaraEffect::GetSpawnedEffect()
```

[Разбор связанной реализации](symbols-0381.md#sym-380102)

Комментарий исходника

```
Return FXSystemComponent created from SpawnEffect
```

<a id="sym-380124"></a>

## UAnimNotify_PlayNiagaraEffect::SpawnEffect

Plugins/FX/Niagara/Source/NiagaraAnimNotifies/Public/AnimNotify_PlayNiagaraEffect.h, строка 76 · prototype

```
UFXSystemComponent * UAnimNotify_PlayNiagaraEffect::SpawnEffect(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation)
```

[Разбор связанной реализации](symbols-0381.md#sym-380101)

Комментарий исходника

```
Spawns the NiagaraSystemComponent. Called from Notify.
```

<a id="sym-380125"></a>

## UK2Node_DataChannelBase::GetDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 18 · prototype

```
UNiagaraDataChannel * UK2Node_DataChannelBase::GetDataChannel() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380199)

<a id="sym-380126"></a>

## UK2Node_DataChannelBase::HasValidDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 19 · prototype

```
bool UK2Node_DataChannelBase::HasValidDataChannel() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380200)

<a id="sym-380127"></a>

## UK2Node_DataChannelBase::PostLoad

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 21 · prototype

```
void UK2Node_DataChannelBase::PostLoad()
```

[Разбор связанной реализации](symbols-0381.md#sym-380201)

<a id="sym-380128"></a>

## UK2Node_DataChannelBase::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 24 · prototype

```
void UK2Node_DataChannelBase::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0381.md#sym-380202)

Комментарий исходника

```
//~ Begin UEdGraphNode Interface.
```

<a id="sym-380129"></a>

## UK2Node_DataChannelBase::PinDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 25 · prototype

```
void UK2Node_DataChannelBase::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0381.md#sym-380206)

<a id="sym-380130"></a>

## UK2Node_DataChannelBase::PinConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 26 · prototype

```
void UK2Node_DataChannelBase::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0381.md#sym-380207)

<a id="sym-380131"></a>

## UK2Node_DataChannelBase::GetMenuActions

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 30 · prototype

```
void UK2Node_DataChannelBase::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380203)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-380132"></a>

## UK2Node_DataChannelBase::GetMenuCategory

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 31 · prototype

```
FText UK2Node_DataChannelBase::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380208)

<a id="sym-380133"></a>

## UK2Node_DataChannelBase::DoPinsMatchForReconstruction

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 32 · prototype

```
ERedirectType UK2Node_DataChannelBase::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380209)

<a id="sym-380134"></a>

## UK2Node_DataChannelBase::PreloadRequiredAssets

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 33 · prototype

```
void UK2Node_DataChannelBase::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0381.md#sym-380212)

<a id="sym-380135"></a>

## UK2Node_DataChannelBase::ShouldShowNodeProperties

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 34 · prototype

```
bool UK2Node_DataChannelBase::ShouldShowNodeProperties() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380213)

<a id="sym-380136"></a>

## UK2Node_DataChannelBase::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 35 · prototype

```
void UK2Node_DataChannelBase::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0381.md#sym-380204)

<a id="sym-380137"></a>

## UK2Node_DataChannelBase::IsConnectionDisallowed

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 36 · prototype

```
bool UK2Node_DataChannelBase::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380205)

<a id="sym-380138"></a>

## UK2Node_DataChannelBase::GetChannelSelectorPin

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 44 · prototype

```
UEdGraphPin * UK2Node_DataChannelBase::GetChannelSelectorPin() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380214)

<a id="sym-380139"></a>

## UK2Node_DataChannelBase::GetAccessContextPin

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 45 · prototype

```
UEdGraphPin * UK2Node_DataChannelBase::GetAccessContextPin(EEdGraphPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380215)

<a id="sym-380140"></a>

## UK2Node_DataChannelBase::SupportsDynamicDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 53 · function

```
bool UK2Node_DataChannelBase::SupportsDynamicDataChannel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-380141"></a>

## UK2Node_DataChannelBase::AddNDCDerivedPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 55 · prototype

```
void UK2Node_DataChannelBase::AddNDCDerivedPins()
```

[Разбор связанной реализации](symbols-0381.md#sym-380210)

<a id="sym-380142"></a>

## UK2Node_DataChannelBase::RemoveNDCDerivedPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannelBase.h, строка 56 · prototype

```
void UK2Node_DataChannelBase::RemoveNDCDerivedPins()
```

[Разбор связанной реализации](symbols-0381.md#sym-380211)

<a id="sym-380143"></a>

## UK2Node_WriteDataChannel_WithContext::UK2Node_WriteDataChannel_WithContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 29 · prototype

```
UK2Node_WriteDataChannel_WithContext::UK2Node_WriteDataChannel_WithContext()
```

[Разбор связанной реализации](symbols-0381.md#sym-380216)

<a id="sym-380144"></a>

## UK2Node_WriteDataChannel_WithContext::SupportsDynamicDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 31 · function

```
bool UK2Node_WriteDataChannel_WithContext::SupportsDynamicDataChannel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-380145"></a>

## UK2Node_ReadDataChannel_WithContext::UK2Node_ReadDataChannel_WithContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 42 · prototype

```
UK2Node_ReadDataChannel_WithContext::UK2Node_ReadDataChannel_WithContext()
```

[Разбор связанной реализации](symbols-0381.md#sym-380217)

<a id="sym-380146"></a>

## UK2Node_ReadDataChannel_WithContext::SupportsDynamicDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 44 · function

```
bool UK2Node_ReadDataChannel_WithContext::SupportsDynamicDataChannel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-380147"></a>

## UK2Node_DataChannelGetNum_WithContext::UK2Node_DataChannelGetNum_WithContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 57 · prototype

```
UK2Node_DataChannelGetNum_WithContext::UK2Node_DataChannelGetNum_WithContext()
```

[Разбор связанной реализации](symbols-0381.md#sym-380218)

<a id="sym-380148"></a>

## UK2Node_DataChannelGetNum_WithContext::SupportsDynamicDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 59 · function

```
bool UK2Node_DataChannelGetNum_WithContext::SupportsDynamicDataChannel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-380149"></a>

## UK2Node_WriteDataChannelSingle_WithContext::UK2Node_WriteDataChannelSingle_WithContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 71 · prototype

```
UK2Node_WriteDataChannelSingle_WithContext::UK2Node_WriteDataChannelSingle_WithContext()
```

[Разбор связанной реализации](symbols-0381.md#sym-380219)

<a id="sym-380150"></a>

## UK2Node_WriteDataChannelSingle_WithContext::GetWriterFunctionName

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 73 · function

```
FName UK2Node_WriteDataChannelSingle_WithContext::GetWriterFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами UNiagaraDataChannelLibrary, WriteToNiagaraDataChannel_WithContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, WriteToNiagaraDataChannel_WithContext)
```

<a id="sym-380151"></a>

## UK2Node_ReadDataChannelSingle_WithContext::UK2Node_ReadDataChannelSingle_WithContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 86 · prototype

```
UK2Node_ReadDataChannelSingle_WithContext::UK2Node_ReadDataChannelSingle_WithContext()
```

[Разбор связанной реализации](symbols-0381.md#sym-380220)

<a id="sym-380152"></a>

## UK2Node_ReadDataChannelSingle_WithContext::GetReaderFunctionName

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 88 · function

```
FName UK2Node_ReadDataChannelSingle_WithContext::GetReaderFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами UNiagaraDataChannelLibrary, ReadFromNiagaraDataChannel_WithContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, ReadFromNiagaraDataChannel_WithContext)
```

<a id="sym-380153"></a>

## UK2Node_DataChannelAccessContextOperation::UK2Node_DataChannelAccessContextOperation

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 103 · prototype

```
UK2Node_DataChannelAccessContextOperation::UK2Node_DataChannelAccessContextOperation(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0381.md#sym-380228)

<a id="sym-380154"></a>

## UK2Node_DataChannelAccessContextOperation::PreEditChange

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 106 · prototype

```
void UK2Node_DataChannelAccessContextOperation::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0381.md#sym-380229)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-380155"></a>

## UK2Node_DataChannelAccessContextOperation::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 107 · prototype

```
void UK2Node_DataChannelAccessContextOperation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0381.md#sym-380230)

<a id="sym-380156"></a>

## UK2Node_DataChannelAccessContextOperation::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 111 · prototype

```
void UK2Node_DataChannelAccessContextOperation::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0381.md#sym-380235)

Комментарий исходника

```
Begin UK2Node Interface
```

<a id="sym-380157"></a>

## UK2Node_DataChannelAccessContextOperation::PreloadRequiredAssets

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 112 · prototype

```
void UK2Node_DataChannelAccessContextOperation::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0381.md#sym-380236)

<a id="sym-380158"></a>

## UK2Node_DataChannelAccessContextOperation::IsConnectionDisallowed

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 113 · prototype

```
bool UK2Node_DataChannelAccessContextOperation::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380231)

<a id="sym-380159"></a>

## UK2Node_DataChannelAccessContextOperation::GetMenuActions

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 114 · prototype

```
void UK2Node_DataChannelAccessContextOperation::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380232)

<a id="sym-380160"></a>

## UK2Node_DataChannelAccessContextOperation::IsActionFilteredOut

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 115 · prototype

```
bool UK2Node_DataChannelAccessContextOperation::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-0381.md#sym-380234)

<a id="sym-380161"></a>

## UK2Node_DataChannelAccessContextOperation::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 117 · prototype

```
FText UK2Node_DataChannelAccessContextOperation::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380239)

<a id="sym-380162"></a>

## UK2Node_DataChannelAccessContextOperation::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 118 · prototype

```
FText UK2Node_DataChannelAccessContextOperation::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380240)

<a id="sym-380163"></a>

## UK2Node_DataChannelAccessContextOperation::ShouldShowNodeProperties

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 120 · function

```
bool UK2Node_DataChannelAccessContextOperation::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–120

```
120 Возвращает true
```

<a id="sym-380164"></a>

## UK2Node_DataChannelAccessContextOperation::GetNodeTitleForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 132 · function

```
FText UK2Node_DataChannelAccessContextOperation::GetNodeTitleForContext(UScriptStruct * Struct) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает FText::GetEmpty()
```

<a id="sym-380165"></a>

## UK2Node_DataChannelAccessContextOperation::GetTooltipTextForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 133 · function

```
FText UK2Node_DataChannelAccessContextOperation::GetTooltipTextForContext(UScriptStruct * Struct) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает FText::GetEmpty()
```

<a id="sym-380166"></a>

## UK2Node_DataChannelAccessContextOperation::ExpandNodeOptionalPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 135 · prototype

```
void UK2Node_DataChannelAccessContextOperation::ExpandNodeOptionalPins(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UEdGraphPin * AccessContextSourcePin,UEdGraphPin * CurrThen,FName PerPropertyFuncName)
```

[Разбор связанной реализации](symbols-0381.md#sym-380237)

<a id="sym-380167"></a>

## UK2Node_DataChannelAccessContext_Make::UK2Node_DataChannelAccessContext_Make

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 146 · prototype

```
UK2Node_DataChannelAccessContext_Make::UK2Node_DataChannelAccessContext_Make(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0381.md#sym-380241)

<a id="sym-380168"></a>

## UK2Node_DataChannelAccessContext_Make::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 149 · prototype

```
void UK2Node_DataChannelAccessContext_Make::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0381.md#sym-380242)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-380169"></a>

## UK2Node_DataChannelAccessContext_Make::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 153 · prototype

```
void UK2Node_DataChannelAccessContext_Make::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0381.md#sym-380243)

Комментарий исходника

```
Begin UK2Node Interface
```

<a id="sym-380170"></a>

## UK2Node_DataChannelAccessContext_Make::GetNodeTitleForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 158 · prototype

```
FText UK2Node_DataChannelAccessContext_Make::GetNodeTitleForContext(UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380244)

<a id="sym-380171"></a>

## UK2Node_DataChannelAccessContext_Make::GetTooltipTextForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 159 · prototype

```
FText UK2Node_DataChannelAccessContext_Make::GetTooltipTextForContext(UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380245)

<a id="sym-380172"></a>

## UK2Node_DataChannelAccessContext_GetMembers::UK2Node_DataChannelAccessContext_GetMembers

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 169 · prototype

```
UK2Node_DataChannelAccessContext_GetMembers::UK2Node_DataChannelAccessContext_GetMembers(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0381.md#sym-380246)

<a id="sym-380173"></a>

## UK2Node_DataChannelAccessContext_GetMembers::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 172 · prototype

```
void UK2Node_DataChannelAccessContext_GetMembers::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0381.md#sym-380247)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-380174"></a>

## UK2Node_DataChannelAccessContext_GetMembers::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 176 · prototype

```
void UK2Node_DataChannelAccessContext_GetMembers::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0381.md#sym-380248)

Комментарий исходника

```
Begin UK2Node Interface
```

<a id="sym-380175"></a>

## UK2Node_DataChannelAccessContext_GetMembers::GetNodeTitleForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 180 · prototype

```
FText UK2Node_DataChannelAccessContext_GetMembers::GetNodeTitleForContext(UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380249)

<a id="sym-380176"></a>

## UK2Node_DataChannelAccessContext_GetMembers::GetTooltipTextForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 181 · prototype

```
FText UK2Node_DataChannelAccessContext_GetMembers::GetTooltipTextForContext(UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380250)

<a id="sym-380177"></a>

## UK2Node_DataChannelAccessContext_SetMembers::UK2Node_DataChannelAccessContext_SetMembers

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 191 · prototype

```
UK2Node_DataChannelAccessContext_SetMembers::UK2Node_DataChannelAccessContext_SetMembers(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0381.md#sym-380251)

<a id="sym-380178"></a>

## UK2Node_DataChannelAccessContext_SetMembers::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 194 · prototype

```
void UK2Node_DataChannelAccessContext_SetMembers::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0381.md#sym-380252)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-380179"></a>

## UK2Node_DataChannelAccessContext_SetMembers::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 198 · prototype

```
void UK2Node_DataChannelAccessContext_SetMembers::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0381.md#sym-380253)

Комментарий исходника

```
Begin UK2Node Interface
```

<a id="sym-380180"></a>

## UK2Node_DataChannelAccessContext_SetMembers::GetNodeTitleForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 203 · prototype

```
FText UK2Node_DataChannelAccessContext_SetMembers::GetNodeTitleForContext(UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380254)

<a id="sym-380181"></a>

## UK2Node_DataChannelAccessContext_SetMembers::GetTooltipTextForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 204 · prototype

```
FText UK2Node_DataChannelAccessContext_SetMembers::GetTooltipTextForContext(UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380255)

<a id="sym-380182"></a>

## UK2Node_DataChannelAccessContext_Prepare::UK2Node_DataChannelAccessContext_Prepare

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 214 · prototype

```
UK2Node_DataChannelAccessContext_Prepare::UK2Node_DataChannelAccessContext_Prepare(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0381.md#sym-380256)

<a id="sym-380183"></a>

## UK2Node_DataChannelAccessContext_Prepare::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 217 · prototype

```
void UK2Node_DataChannelAccessContext_Prepare::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0381.md#sym-380257)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-380184"></a>

## UK2Node_DataChannelAccessContext_Prepare::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 221 · prototype

```
void UK2Node_DataChannelAccessContext_Prepare::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0381.md#sym-380258)

Комментарий исходника

```
Begin UK2Node Interface
```

<a id="sym-380185"></a>

## UK2Node_DataChannelAccessContext_Prepare::GetNodeTitleForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 226 · prototype

```
FText UK2Node_DataChannelAccessContext_Prepare::GetNodeTitleForContext(UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380259)

<a id="sym-380186"></a>

## UK2Node_DataChannelAccessContext_Prepare::GetTooltipTextForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_DataChannel_WithContext.h, строка 227 · prototype

```
FText UK2Node_DataChannelAccessContext_Prepare::GetTooltipTextForContext(UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380260)

<a id="sym-380187"></a>

## UK2Node_ReadDataChannel::UK2Node_ReadDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_ReadDataChannel.h, строка 16 · prototype

```
UK2Node_ReadDataChannel::UK2Node_ReadDataChannel()
```

[Разбор связанной реализации](symbols-0381.md#sym-380261)

<a id="sym-380188"></a>

## UK2Node_ReadDataChannel::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_ReadDataChannel.h, строка 19 · prototype

```
void UK2Node_ReadDataChannel::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0381.md#sym-380263)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-380189"></a>

## UK2Node_ReadDataChannel::AddNDCDerivedPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_ReadDataChannel.h, строка 24 · prototype

```
void UK2Node_ReadDataChannel::AddNDCDerivedPins()
```

[Разбор связанной реализации](symbols-0381.md#sym-380262)

<a id="sym-380190"></a>

## UK2Node_ReadDataChannel::GetReadFunctionForType

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_ReadDataChannel.h, строка 27 · prototype

```
UFunction * UK2Node_ReadDataChannel::GetReadFunctionForType(const FNiagaraTypeDefinition & TypeDef)
```

[Разбор связанной реализации](symbols-0381.md#sym-380264)

<a id="sym-380191"></a>

## UK2Node_ReadDataChannel::GetVarPin

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_ReadDataChannel.h, строка 28 · prototype

```
UEdGraphPin * UK2Node_ReadDataChannel::GetVarPin(const FName & Name) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380265)

<a id="sym-380192"></a>

## UK2Node_ReadDataChannel::GetReaderFunctionName

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_ReadDataChannel.h, строка 29 · function

```
FName UK2Node_ReadDataChannel::GetReaderFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами UNiagaraDataChannelLibrary, ReadFromNiagaraDataChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, ReadFromNiagaraDataChannel)
```

<a id="sym-380193"></a>

## UK2Node_WriteDataChannel::UK2Node_WriteDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_WriteDataChannel.h, строка 16 · prototype

```
UK2Node_WriteDataChannel::UK2Node_WriteDataChannel()
```

[Разбор связанной реализации](symbols-0381.md#sym-380266)

<a id="sym-380194"></a>

## UK2Node_WriteDataChannel::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_WriteDataChannel.h, строка 19 · prototype

```
void UK2Node_WriteDataChannel::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0381.md#sym-380268)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-380195"></a>

## UK2Node_WriteDataChannel::AddNDCDerivedPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_WriteDataChannel.h, строка 24 · prototype

```
void UK2Node_WriteDataChannel::AddNDCDerivedPins()
```

[Разбор связанной реализации](symbols-0381.md#sym-380267)

<a id="sym-380196"></a>

## UK2Node_WriteDataChannel::GetWriteFunctionForType

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_WriteDataChannel.h, строка 26 · prototype

```
UFunction * UK2Node_WriteDataChannel::GetWriteFunctionForType(const FNiagaraTypeDefinition & TypeDef)
```

[Разбор связанной реализации](symbols-0381.md#sym-380269)

<a id="sym-380197"></a>

## UK2Node_WriteDataChannel::GetWriterFunctionName

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/K2Node_WriteDataChannel.h, строка 28 · function

```
FName UK2Node_WriteDataChannel::GetWriterFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами UNiagaraDataChannelLibrary, WriteToNiagaraDataChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, WriteToNiagaraDataChannel)
```

<a id="sym-380198"></a>

## FNiagaraBlueprintUtil::TypeDefinitionToBlueprintType

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Internal/NiagaraBlueprintUtil.h, строка 14 · prototype

```
FEdGraphPinType FNiagaraBlueprintUtil::TypeDefinitionToBlueprintType(const FNiagaraTypeDefinition & TypeDef)
```

[Разбор связанной реализации](symbols-0381.md#sym-380290)

Комментарий исходника

```
Attempts to convert the existing Niagara type to a matching type for BP pins
```

<a id="sym-380199"></a>

## UK2Node_DataChannelBase::GetDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 28 · function

```
UNiagaraDataChannel * UK2Node_DataChannelBase::GetDataChannel() const
```

AST · строки 28–31

```
30 Возвращает DataChannel ? DataChannel->Get() : nullptr
```

<a id="sym-380200"></a>

## UK2Node_DataChannelBase::HasValidDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 33 · function

```
bool UK2Node_DataChannelBase::HasValidDataChannel() const
```

AST · строки 33–36

```
35 Возвращает DataChannel && DataChannel->Get()
```

<a id="sym-380201"></a>

## UK2Node_DataChannelBase::PostLoad

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 38 · function

```
void UK2Node_DataChannelBase::PostLoad()
```

AST · строки 38–48

```
40 Вызывает Super::PostLoad()
42 Ветка препроцессора — #if WITH_EDITORONLY_DATA
43   Если (HasValidDataChannel() && GetDataChannel()->GetVersion() != DataChannelVersion && HasValidBlueprint())
45     Вызывает ReconstructNode()
```

<a id="sym-380202"></a>

## UK2Node_DataChannelBase::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 50 · function

```
void UK2Node_DataChannelBase::AllocateDefaultPins()
```

AST · строки 50–70

```
52 Вызывает Super::AllocateDefaultPins()
53 Если (!SupportsDynamicDataChannel())
56   Объявляет — UEdGraphPin* ChannelPin = FindPinChecked(TEXT("Channel"));
57   Записывает в ChannelPin->bNotConnectable значение true
58   Записывает в ChannelPin->bDefaultValueIsReadOnly значение false
61 Вызывает PreloadObject(DataChannel)
63 Ветка препроцессора — #if WITH_EDITORONLY_DATA
64   Если (HasValidDataChannel())
66     Записывает в DataChannelVersion значение GetDataChannel()->GetVersion()
67     Вызывает AddNDCDerivedPins()
```

<a id="sym-380203"></a>

## UK2Node_DataChannelBase::GetMenuActions

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 72 · function

```
void UK2Node_DataChannelBase::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 72–80

```
74 Объявляет — const UClass* ActionKey = GetClass();
75 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
77   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
78   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-380204"></a>

## UK2Node_DataChannelBase::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 83 · function

```
void UK2Node_DataChannelBase::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 83–101

```
85 Если (!HasValidDataChannel() && !SupportsDynamicDataChannel())
87   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoValidDataChannel", "Node does not have a valid data channel - @@").ToString(), this)
88   Завершает вызов без значения
91 Если (UNiagaraDataChannel* NDC = GetDataChannel())
93   Если (DataChannelVersion != NDC->GetVersion())
95     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("StaleNode", "Node is out of sync with the data channel asset, please refresh node to fix up the pins - @@").ToString(), this)
96     Завершает вызов без значения
100 Вызывает ExpandSplitPins(CompilerContext, SourceGraph)
```

<a id="sym-380205"></a>

## UK2Node_DataChannelBase::IsConnectionDisallowed

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 103 · function

```
bool UK2Node_DataChannelBase::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

AST · строки 103–137

```
112 Если (MyPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && MyPin->PinType.PinSubCategoryObject == FNDCAccessContextInst::StaticStruct())
114   Если (OtherPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && OtherPin->PinType.PinSubCategoryObject == FNDCAccessContextInst::StaticStruct())
116     Если (UK2Node_DataChannelAccessContextOperation* ContextOp = Cast<UK2Node_DataChannelAccessContextOperation>(OtherPin->GetOwningNode()))
118       Если (UNiagaraDataChannel* NDC = GetDataChannel())
121         Объявляет — const UScriptStruct* NDCType = NDC->GetAccessContextType().Get();
122         Если (NDCType != ContextOp->ContextStruct)
124           Записывает в OutReason значение TEXT("Invalid Type For Access Context Pin.")
125           Возвращает true
130   Иначе
132     Записывает в OutReason значение TEXT("Invalid Type For Access Context Pin.")
133     Возвращает true
136 Возвращает false
```

<a id="sym-380206"></a>

## UK2Node_DataChannelBase::PinDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 139 · function

```
void UK2Node_DataChannelBase::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 139–166

```
141 Вызывает Super::PinDefaultValueChanged(Pin)
143 Ветка препроцессора — #if WITH_EDITORONLY_DATA
144   Если (Pin == GetChannelSelectorPin())
146     Записывает в DataChannel значение nullptr
148     Если (UNiagaraDataChannelAsset* ChannelAsset = Cast<UNiagaraDataChannelAsset>(Pin->DefaultObject))
150       Записывает в DataChannel значение ChannelAsset
153     Если (UNiagaraDataChannel* NDC = GetDataChannel())
155       Записывает в DataChannelVersion значение NDC->GetVersion()
157     Иначе
159       Записывает в DataChannelVersion значение FGuid()
162     Вызывает RemoveNDCDerivedPins()
163     Вызывает AddNDCDerivedPins()
```

<a id="sym-380207"></a>

## UK2Node_DataChannelBase::PinConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 168 · function

```
void UK2Node_DataChannelBase::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 168–194

```
170 Вызывает Super::PinConnectionListChanged(Pin)
172 Ветка препроцессора — #if WITH_EDITORONLY_DATA
173   Если (Pin == GetChannelSelectorPin())
175     Записывает в DataChannel значение nullptr
176     Если (UNiagaraDataChannelAsset* ChannelAsset = Cast<UNiagaraDataChannelAsset>(Pin->DefaultObject))
178       Записывает в DataChannel значение Pin->LinkedTo.Num() == 0 ? ChannelAsset : nullptr
181     Если (UNiagaraDataChannel* NDC = GetDataChannel())
183       Записывает в DataChannelVersion значение NDC->GetVersion()
185     Иначе
187       Записывает в DataChannelVersion значение FGuid()
190     Вызывает RemoveNDCDerivedPins()
191     Вызывает AddNDCDerivedPins()
```

<a id="sym-380208"></a>

## UK2Node_DataChannelBase::GetMenuCategory

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 196 · function

```
FText UK2Node_DataChannelBase::GetMenuCategory() const
```

AST · строки 196–200

```
198 Объявляет — static FText MenuCategory = LOCTEXT("MenuCategory", "Niagara Data Channel");
199 Возвращает MenuCategory
```

<a id="sym-380209"></a>

## UK2Node_DataChannelBase::DoPinsMatchForReconstruction

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 202 · function

```
UK2Node::ERedirectType UK2Node_DataChannelBase::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 202–213

```
204 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
206 Объявляет — ERedirectType Result = UK2Node::DoPinsMatchForReconstruction(NewPin, NewPinIndex, OldPin, OldPinIndex);
207 Если (ERedirectType_None == Result && K2Schema && K2Schema->ArePinTypesCompatible(NewPin->PinType, OldPin->PinType) && (NewPin->PersistentGuid == OldPin->PersistentGuid) && OldPin->PersistentGuid.IsValid())
209   Записывает в Result значение ERedirectType_Name
212 Возвращает Result
```

<a id="sym-380210"></a>

## UK2Node_DataChannelBase::AddNDCDerivedPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 215 · function

```
void UK2Node_DataChannelBase::AddNDCDerivedPins()
```

AST · строки 215–222

```
217 Вызывает GetGraph()->NotifyNodeChanged(this)
219 Объявляет — UBlueprint* NodeBP = GetBlueprint();
220 Вызывает check(NodeBP)
221 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(NodeBP)
```

<a id="sym-380211"></a>

## UK2Node_DataChannelBase::RemoveNDCDerivedPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 224 · function

```
void UK2Node_DataChannelBase::RemoveNDCDerivedPins()
```

AST · строки 224–238

```
226 Перебор — for(UEdGraphPin* Pin : NDCDerivedGeneratedPins)
228   Вызывает Pins.Remove(Pin)
229   Вызывает DestroyPin(Pin)
231 Вызывает NDCDerivedGeneratedPins.Empty()
233 Вызывает GetGraph()->NotifyNodeChanged(this)
235 Объявляет — UBlueprint* NodeBP = GetBlueprint();
236 Вызывает check(NodeBP)
237 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(NodeBP)
```

<a id="sym-380212"></a>

## UK2Node_DataChannelBase::PreloadRequiredAssets

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 240 · function

```
void UK2Node_DataChannelBase::PreloadRequiredAssets()
```

AST · строки 240–249

```
242 Вызывает Super::PreloadRequiredAssets()
244 Если (DataChannel)
246   Вызывает PreloadObject(DataChannel)
247   Вызывает PreloadObject(DataChannel->Get())
```

<a id="sym-380213"></a>

## UK2Node_DataChannelBase::ShouldShowNodeProperties

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 251 · function

```
bool UK2Node_DataChannelBase::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 251–254

```
253 Возвращает true
```

<a id="sym-380214"></a>

## UK2Node_DataChannelBase::GetChannelSelectorPin

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 256 · function

```
UEdGraphPin * UK2Node_DataChannelBase::GetChannelSelectorPin() const
```

AST · строки 256–259

```
258 Возвращает FindPinChecked(FName("Channel"), EGPD_Input)
```

<a id="sym-380215"></a>

## UK2Node_DataChannelBase::GetAccessContextPin

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannelBase.cpp, строка 261 · function

```
UEdGraphPin * UK2Node_DataChannelBase::GetAccessContextPin(EEdGraphPinDirection Direction) const
```

AST · строки 261–264

```
263 Возвращает FindPin(FName("AccessContext"), Direction)
```

<a id="sym-380216"></a>

## UK2Node_WriteDataChannel_WithContext::UK2Node_WriteDataChannel_WithContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 21 · function

```
UK2Node_WriteDataChannel_WithContext::UK2Node_WriteDataChannel_WithContext()
```

AST · строки 21–24

```
23 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, WriteToNiagaraDataChannel_WithContext), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380217"></a>

## UK2Node_ReadDataChannel_WithContext::UK2Node_ReadDataChannel_WithContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 26 · function

```
UK2Node_ReadDataChannel_WithContext::UK2Node_ReadDataChannel_WithContext()
```

AST · строки 26–29

```
28 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, ReadFromNiagaraDataChannel_WithContext), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380218"></a>

## UK2Node_DataChannelGetNum_WithContext::UK2Node_DataChannelGetNum_WithContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 31 · function

```
UK2Node_DataChannelGetNum_WithContext::UK2Node_DataChannelGetNum_WithContext()
```

AST · строки 31–34

```
33 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, GetDataChannelElementCount_WithContext), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380219"></a>

## UK2Node_WriteDataChannelSingle_WithContext::UK2Node_WriteDataChannelSingle_WithContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 36 · function

```
UK2Node_WriteDataChannelSingle_WithContext::UK2Node_WriteDataChannelSingle_WithContext()
```

AST · строки 36–39

```
38 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, WriteToNiagaraDataChannelSingle_WithContext), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380220"></a>

## UK2Node_ReadDataChannelSingle_WithContext::UK2Node_ReadDataChannelSingle_WithContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 41 · function

```
UK2Node_ReadDataChannelSingle_WithContext::UK2Node_ReadDataChannelSingle_WithContext()
```

AST · строки 41–44

```
43 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, ReadFromNiagaraDataChannelSingle_WithContext), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380221"></a>

## FK2Node_MakeNDCAccessContextInst_OptionalPinManager::FK2Node_MakeNDCAccessContextInst_OptionalPinManager

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 56 · function

```
FK2Node_MakeNDCAccessContextInst_OptionalPinManager::FK2Node_MakeNDCAccessContextInst_OptionalPinManager(const uint8 * InSampleStructMemory,UBlueprint * InOwningBP)
```

AST · строки 56–62

```
57 Инициализирует — : FOptionalPinManager() , SampleStructMemory(InSampleStructMemory) , OwningBP(InOwningBP) , bHasAdvancedPins(false)
61 Пустое тело функции.
```

<a id="sym-380222"></a>

## FK2Node_MakeNDCAccessContextInst_OptionalPinManager::GetRecordDefaults

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 64 · function

```
void FK2Node_MakeNDCAccessContextInst_OptionalPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

AST · строки 64–70

```
66 Записывает в Record.bCanToggleVisibility значение true
67 Записывает в Record.bShowPin значение TestProperty ? TestProperty->HasMetaData(TEXT("NDCAccessContextInput")) : false
68 Записывает в Record.bIsMarkedForAdvancedDisplay значение TestProperty ? TestProperty->HasAnyPropertyFlags(CPF_AdvancedDisplay) : false
69 Обновляет bHasAdvancedPins операцией |= с Record.bIsMarkedForAdvancedDisplay
```

<a id="sym-380223"></a>

## FK2Node_MakeNDCAccessContextInst_OptionalPinManager::CustomizePinData

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 72 · function

```
void FK2Node_MakeNDCAccessContextInst_OptionalPinManager::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex,FProperty * Property) const
```

AST · строки 72–115

```
74 Если (Pin && Property)
76   Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
77   Вызывает check(Schema)
80   Объявляет — const bool bIsText = Property->IsA<FTextProperty>();
81   Вызывает checkSlow(bIsText == ((UEdGraphSchema_K2::PC_Text == Pin->PinType.PinCategory) && !Pin->PinType.IsContainer()))
83   Объявляет — const bool bIsObject = Property->IsA<FObjectPropertyBase>();
84   Вызывает checkSlow(bIsObject == ((UEdGraphSchema_K2::PC_Object == Pin->PinType.PinCategory || UEdGraphSchema_K2::PC_Class == Pin->PinType.PinCategory || UEdGraphSchema_K2::PC_SoftObject == Pin->PinType.PinCategory || UEdGraphSchema_K2::PC_SoftClass == Pin->PinType.PinCategory) && !Pin->PinType.IsContainer()))
87   Если (Property->HasAnyPropertyFlags(CPF_AdvancedDisplay))
89     Записывает в Pin->bAdvancedView значение true
90     Записывает в bHasAdvancedPins значение true
93   Объявляет — const FString& MetadataDefaultValue = Property->GetMetaData(TEXT("MakeStructureDefaultValue"));
94   Если (!MetadataDefaultValue.IsEmpty())
96     Вызывает Schema->SetPinAutogeneratedDefaultValue(Pin, MetadataDefaultValue)
97     Завершает вызов без значения
100   Если (nullptr != SampleStructMemory)
102     Объявляет — FString NewDefaultValue;
103     Если (FBlueprintEditorUtils::PropertyValueToString(Property, SampleStructMemory, NewDefaultValue))
105       Если (Schema->IsPinDefaultValid(Pin, NewDefaultValue, nullptr, FText::GetEmpty()).IsEmpty())
107         Вызывает Schema->SetPinAutogeneratedDefaultValue(Pin, NewDefaultValue)
108         Завершает вызов без значения
113   Вызывает Schema->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
```

<a id="sym-380224"></a>

## FK2Node_GetMembersInNDCAccessContext_OptionalPinManager::GetRecordDefaults

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 124 · function

```
void FK2Node_GetMembersInNDCAccessContext_OptionalPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

AST · строки 124–128

```
126 Записывает в Record.bCanToggleVisibility значение true
127 Записывает в Record.bShowPin значение TestProperty->HasMetaData(TEXT("NDCAccessContextOutput"))
```

<a id="sym-380225"></a>

## FK2Node_SetMembersInNDCAccessContext_OptionalPinManager::FK2Node_SetMembersInNDCAccessContext_OptionalPinManager

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 137 · function

```
FK2Node_SetMembersInNDCAccessContext_OptionalPinManager::FK2Node_SetMembersInNDCAccessContext_OptionalPinManager(const uint8 * InSampleStructMemory,UBlueprint * BP)
```

AST · строки 137–138

```
137 Инициализирует — : FK2Node_MakeNDCAccessContextInst_OptionalPinManager(InSampleStructMemory, BP)
138 Пустое тело функции.
```

<a id="sym-380226"></a>

## FK2Node_SetMembersInNDCAccessContext_OptionalPinManager::GetRecordDefaults

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 141 · function

```
void FK2Node_SetMembersInNDCAccessContext_OptionalPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

AST · строки 141–145

```
143 Записывает в Record.bCanToggleVisibility значение true
144 Записывает в Record.bShowPin значение TestProperty->HasMetaData(TEXT("NDCAccessContextInput")) && TestProperty->HasAnyPropertyFlags(CPF_Transient)
```

<a id="sym-380227"></a>

## FK2Node_SetMembersInNDCAccessContext_OptionalPinManager::CustomizePinData

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 147 · function

```
void FK2Node_SetMembersInNDCAccessContext_OptionalPinManager::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex,FProperty * Property) const
```

Передаёт управление FOptionalPinManager::CustomizePinData с аргументами Pin, SourcePropertyName, ArrayIndex, Property. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает FOptionalPinManager::CustomizePinData(Pin, SourcePropertyName, ArrayIndex, Property)
```

<a id="sym-380228"></a>

## UK2Node_DataChannelAccessContextOperation::UK2Node_DataChannelAccessContextOperation

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 156 · function

```
UK2Node_DataChannelAccessContextOperation::UK2Node_DataChannelAccessContextOperation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 156–159

```
158 Записывает в ContextStruct значение FNDCAccessContextBase::StaticStruct()
```

<a id="sym-380229"></a>

## UK2Node_DataChannelAccessContextOperation::PreEditChange

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 161 · function

```
void UK2Node_DataChannelAccessContextOperation::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 161–169

```
163 Вызывает Super::PreEditChange(PropertyThatWillChange)
165 Если (PropertyThatWillChange && (PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin) || PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(UK2Node_DataChannelAccessContextOperation, ContextStruct)))
167   Вызывает FOptionalPinManager::CacheShownPins(ShowPinForProperties, OldShownPins)
```

<a id="sym-380230"></a>

## UK2Node_DataChannelAccessContextOperation::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 171 · function

```
void UK2Node_DataChannelAccessContextOperation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 171–182

```
173 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
175 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin) || PropertyName == GET_MEMBER_NAME_CHECKED(UK2Node_DataChannelAccessContextOperation, ContextStruct))
177   Вызывает FOptionalPinManager::EvaluateOldShownPins(ShowPinForProperties, OldShownPins, this)
178   Вызывает GetSchema()->ReconstructNode(*this)
181 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-380231"></a>

## UK2Node_DataChannelAccessContextOperation::IsConnectionDisallowed

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 184 · function

```
bool UK2Node_DataChannelAccessContextOperation::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

Возвращает результат Super::IsConnectionDisallowed с аргументами MyPin, OtherPin, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-380232"></a>

## UK2Node_DataChannelAccessContextOperation::GetMenuActions

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 189 · function

```
void UK2Node_DataChannelAccessContextOperation::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 189–220

```
191 Объявляет — const UClass* ActionKey = GetClass();
192 Если (!ActionRegistrar.IsOpenForRegistration(GetClass()))
194   Завершает вызов без значения
198 Объявляет — TArray<UScriptStruct*> ContextStructs;
199 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
201   Объявляет — UScriptStruct* Struct = *It;
202   Если (Struct->IsChildOf(FNDCAccessContextBase::StaticStruct()))
204     Объявляет — auto PostNodeSpawn = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda([Struct](UEdGraphNode* NewNode, bool bIsTemplate) { if(UK2Node_DataChannelAccessContextOperation* TypedNode = Cast<UK2Node_DataChannelAccessContextOperation>(NewNode)) { TypedNode->ContextStruct = Struct; } });
212     Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass(), nullptr, PostNodeSpawn);
213     Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение GetNodeTitleForContext(Struct)
214     Записывает в NodeSpawner->DefaultMenuSignature.Category значение LOCTEXT("Niagara Data Channels Menu Category", "Niagara Data Channel")
215     Записывает в NodeSpawner->DefaultMenuSignature.Tooltip значение GetTooltipTextForContext(Struct)
217     Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-380233"></a>

## UK2Node_DataChannelAccessContextOperation::GetMenuActions::__anonebd0be050102

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 205 · function

```
UK2Node_DataChannelAccessContextOperation::GetMenuActions::__anonebd0be050102(UEdGraphNode* NewNode, bool bIsTemplate)
```

Лямбда AST · строки 205–210

```
204 Захват лямбды — [Struct]
206 Если (UK2Node_DataChannelAccessContextOperation* TypedNode = Cast<UK2Node_DataChannelAccessContextOperation>(NewNode))
208   Записывает в TypedNode->ContextStruct значение Struct
```

<a id="sym-380234"></a>

## UK2Node_DataChannelAccessContextOperation::IsActionFilteredOut

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 222 · function

```
bool UK2Node_DataChannelAccessContextOperation::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

AST · строки 222–236

```
224 Перебор — for(UEdGraphPin* Pin : Filter.Context.Pins)
226   Если (UK2Node_DataChannelAccessContextOperation* ContextNode = Cast<UK2Node_DataChannelAccessContextOperation>(Pin->GetOwningNode()))
228     Если (ContextNode->ContextStruct != ContextStruct)
230       Возвращает true
235 Возвращает false
```

<a id="sym-380235"></a>

## UK2Node_DataChannelAccessContextOperation::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 238 · function

```
void UK2Node_DataChannelAccessContextOperation::AllocateDefaultPins()
```

AST · строки 238–242

```
240 Вызывает Super::AllocateDefaultPins()
241 Вызывает PreloadObject(ContextStruct)
```

<a id="sym-380236"></a>

## UK2Node_DataChannelAccessContextOperation::PreloadRequiredAssets

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 244 · function

```
void UK2Node_DataChannelAccessContextOperation::PreloadRequiredAssets()
```

AST · строки 244–248

```
246 Вызывает Super::PreloadRequiredAssets()
247 Вызывает PreloadObject(ContextStruct)
```

<a id="sym-380237"></a>

## UK2Node_DataChannelAccessContextOperation::ExpandNodeOptionalPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 250 · function

```
void UK2Node_DataChannelAccessContextOperation::ExpandNodeOptionalPins(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UEdGraphPin * AccessContextSourcePin,UEdGraphPin * CurrThen,FName PerPropertyFuncName)
```

AST · строки 250–319

```
252 Вызывает check(CurrThen)
256 Объявляет — TArray<UEdGraphPin*> ToRemove;
257 Объявляет — const UEdGraphSchema_K2* Schema = CastChecked<UEdGraphSchema_K2>(GetSchema());
258 Перебор — for (UEdGraphPin* SrcPin : Pins)
260   Объявляет — bool bSkip = SrcPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec || SrcPin == AccessContextSourcePin || (SrcPin->Direction == EGPD_Output && SrcPin->LinkedTo.Num() == 0);
261   Если (bSkip)
263     Переходит к следующей итерации — continue;
266   Если (FOptionalPinFromProperty* OptionalPin = ShowPinForProperties.FindByPredicate([&](const FOptionalPinFromProperty& CheckPin) { return CheckPin.PropertyName == SrcPin->PinName && CheckPin.bShowPin == true; }))
268     Вызывает ToRemove.Add(SrcPin)
270     Объявляет — FProperty* Property = ContextStruct->FindPropertyByName(OptionalPin->PropertyName);
272     Объявляет — UK2Node_CallFunction* PropertyFuncCallNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
273     Объявляет — FName PropertyFuncName = PerPropertyFuncName;
274     Вызывает PropertyFuncCallNode->SetFromFunction(UNiagaraDataChannelLibrary::StaticClass()->FindFunctionByName(PropertyFuncName))
275     Вызывает PropertyFuncCallNode->AllocateDefaultPins()
277     Объявляет — UEdGraphPin* PropertyAccessContextPin = PropertyFuncCallNode->FindPinChecked(TEXT("AccessContext"));
278     Объявляет — UEdGraphPin* PropertyContextStructPin = PropertyFuncCallNode->FindPinChecked(TEXT("ContextStruct"));
279     Объявляет — UEdGraphPin* PropertyNamePin = PropertyFuncCallNode->FindPinChecked(TEXT("PropertyName"));
280     Объявляет — UEdGraphPin* PropertyValuePin = PropertyFuncCallNode->FindPinChecked(TEXT("Value"));
282     Вызывает Schema->ConvertPropertyToPinType(Property, PropertyValuePin->PinType)
286     Записывает в PropertyValuePin->PinType.bIsReference значение true
289     Вызывает CompilerContext.MovePinLinksToIntermediate(*CurrThen, *PropertyFuncCallNode->GetThenPin())
290     Вызывает Schema->TryCreateConnection(CurrThen, PropertyFuncCallNode->GetExecPin())
291     Записывает в CurrThen значение PropertyFuncCallNode->GetThenPin()
293     Вызывает Schema->TryCreateConnection(PropertyAccessContextPin, AccessContextSourcePin)
295     Записывает в PropertyContextStructPin->DefaultObject значение ContextStruct
297     Записывает в PropertyNamePin->DefaultValue значение OptionalPin->PropertyName.ToString()
299     Если (SrcPin->LinkedTo.Num() > 0)
301       Вызывает CompilerContext.MovePinLinksToIntermediate(*SrcPin, *PropertyValuePin)
303     Иначе
303       Если (SrcPin->Direction == EGPD_Input)
306         Записывает в PropertyValuePin->DefaultValue значение SrcPin->DefaultValue
307         Записывает в PropertyValuePin->DefaultObject значение SrcPin->DefaultObject
308         Записывает в PropertyValuePin->DefaultTextValue значение SrcPin->DefaultTextValue
315 Перебор — for(UEdGraphPin* SrcPin : ToRemove)
317   Вызывает RemovePin(SrcPin)
```

<a id="sym-380238"></a>

## UK2Node_DataChannelAccessContextOperation::ExpandNodeOptionalPins::__anonebd0be050202

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 266 · function

```
UK2Node_DataChannelAccessContextOperation::ExpandNodeOptionalPins::__anonebd0be050202(const FOptionalPinFromProperty& CheckPin)
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — [&]
266 Возвращает CheckPin.PropertyName == SrcPin->PinName && CheckPin.bShowPin == true
```

<a id="sym-380239"></a>

## UK2Node_DataChannelAccessContextOperation::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 321 · function

```
FText UK2Node_DataChannelAccessContextOperation::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат GetNodeTitleForContext с аргументами ContextStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает GetNodeTitleForContext(ContextStruct)
```

<a id="sym-380240"></a>

## UK2Node_DataChannelAccessContextOperation::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 326 · function

```
FText UK2Node_DataChannelAccessContextOperation::GetTooltipText() const
```

Возвращает результат GetTooltipTextForContext с аргументами ContextStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает GetTooltipTextForContext(ContextStruct)
```

<a id="sym-380241"></a>

## UK2Node_DataChannelAccessContext_Make::UK2Node_DataChannelAccessContext_Make

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 333 · function

```
UK2Node_DataChannelAccessContext_Make::UK2Node_DataChannelAccessContext_Make(const FObjectInitializer & ObjectInitializer)
```

AST · строки 333–337

```
334 Инициализирует — : Super(ObjectInitializer)
336 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, MakeNDCAccessContextInstance), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380242"></a>

## UK2Node_DataChannelAccessContext_Make::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 339 · function

```
void UK2Node_DataChannelAccessContext_Make::AllocateDefaultPins()
```

AST · строки 339–349

```
341 Вызывает Super::AllocateDefaultPins()
342 Если (ContextStruct)
344   Объявляет — FStructOnScope StructOnScope(ContextStruct);
345   Объявляет — FK2Node_MakeNDCAccessContextInst_OptionalPinManager OptionalPinManager(StructOnScope.GetStructMemory(), GetBlueprint());
346   Вызывает OptionalPinManager.RebuildPropertyList(ShowPinForProperties, ContextStruct)
347   Вызывает OptionalPinManager.CreateVisiblePins(ShowPinForProperties, ContextStruct, EGPD_Input, this)
```

<a id="sym-380243"></a>

## UK2Node_DataChannelAccessContext_Make::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 351 · function

```
void UK2Node_DataChannelAccessContext_Make::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 351–367

```
353 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
355 Если (!ContextStruct)
357   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoValidAccessContextStruct", "Access Context Struct is null! - @@").ToString(), this)
358   Завершает вызов без значения
361 Объявляет — UEdGraphPin* StructPin = FindPinChecked(TEXT("ContextStruct"));
362 Записывает в StructPin->DefaultObject значение ContextStruct
364 Объявляет — UEdGraphPin * AccessContextSourcePin = FindPinChecked(TEXT("ReturnValue"));
366 Вызывает ExpandNodeOptionalPins(CompilerContext, SourceGraph, AccessContextSourcePin, GetThenPin(), GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, SetSinglePropertyInNDCAccessContextInstance))
```

<a id="sym-380244"></a>

## UK2Node_DataChannelAccessContext_Make::GetNodeTitleForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 369 · function

```
FText UK2Node_DataChannelAccessContext_Make::GetNodeTitleForContext(UScriptStruct * Struct) const
```

AST · строки 369–372

```
371 Возвращает FText::Format(LOCTEXT("UK2Node_DataChannelAccessContext_Make_TitleFmt", "Make ({0}) Instance"), Struct->GetDisplayNameText())
```

<a id="sym-380245"></a>

## UK2Node_DataChannelAccessContext_Make::GetTooltipTextForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 374 · function

```
FText UK2Node_DataChannelAccessContext_Make::GetTooltipTextForContext(UScriptStruct * Struct) const
```

AST · строки 374–377

```
376 Возвращает FText::Format(LOCTEXT("UK2Node_DataChannelAccessContext_Make_TooltipFmt", "Creates a new Access Context Instance with an internal type of {0}. "), Struct->GetDisplayNameText())
```

<a id="sym-380246"></a>

## UK2Node_DataChannelAccessContext_GetMembers::UK2Node_DataChannelAccessContext_GetMembers

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 381 · function

```
UK2Node_DataChannelAccessContext_GetMembers::UK2Node_DataChannelAccessContext_GetMembers(const FObjectInitializer & ObjectInitializer)
```

AST · строки 381–385

```
382 Инициализирует — : Super(ObjectInitializer)
384 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, GetMembersInNDCAccessContextInstance), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380247"></a>

## UK2Node_DataChannelAccessContext_GetMembers::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 387 · function

```
void UK2Node_DataChannelAccessContext_GetMembers::AllocateDefaultPins()
```

AST · строки 387–396

```
389 Вызывает Super::AllocateDefaultPins()
390 Если (ContextStruct)
392   Объявляет — FK2Node_GetMembersInNDCAccessContext_OptionalPinManager OptionalPinManager;
393   Вызывает OptionalPinManager.RebuildPropertyList(ShowPinForProperties, ContextStruct)
394   Вызывает OptionalPinManager.CreateVisiblePins(ShowPinForProperties, ContextStruct, EGPD_Output, this)
```

<a id="sym-380248"></a>

## UK2Node_DataChannelAccessContext_GetMembers::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 398 · function

```
void UK2Node_DataChannelAccessContext_GetMembers::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 398–426

```
400 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
402 Если (!ContextStruct)
404   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoValidAccessContextStruct", "Access Context Struct is null! - @@").ToString(), this)
405   Завершает вызов без значения
408 Объявляет — UEdGraphPin* OrigAccessContextPin = FindPinChecked(TEXT("AccessContext"));
409 Объявляет — UEdGraphPin* AccessContextSourcePin = OrigAccessContextPin->LinkedTo.Num() > 0 ? OrigAccessContextPin->LinkedTo[0] : nullptr;
410 Если (!AccessContextSourcePin)
412   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoValidAccessContext", "Access Context input must be connected. - @@").ToString(), this)
413   Завершает вызов без значения
417 Объявляет — UK2Node_ExecutionSequence* NoopNode = CompilerContext.SpawnIntermediateNode<UK2Node_ExecutionSequence>(this, SourceGraph);
418 Вызывает NoopNode->AllocateDefaultPins()
419 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *NoopNode->GetExecPin())
420 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *NoopNode->GetThenPinGivenIndex(0))
422 Вызывает ExpandNodeOptionalPins(CompilerContext, SourceGraph, AccessContextSourcePin, NoopNode->GetThenPinGivenIndex(0), GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, GetSinglePropertyInNDCAccessContextInstance))
425 Вызывает BreakAllNodeLinks()
```

<a id="sym-380249"></a>

## UK2Node_DataChannelAccessContext_GetMembers::GetNodeTitleForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 428 · function

```
FText UK2Node_DataChannelAccessContext_GetMembers::GetNodeTitleForContext(UScriptStruct * Struct) const
```

AST · строки 428–431

```
430 Возвращает FText::Format(LOCTEXT("UK2Node_DataChannelAccessContext_GetMembers_TitleFmt", "Get Members in ({0}) Instance"), Struct->GetDisplayNameText())
```

<a id="sym-380250"></a>

## UK2Node_DataChannelAccessContext_GetMembers::GetTooltipTextForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 433 · function

```
FText UK2Node_DataChannelAccessContext_GetMembers::GetTooltipTextForContext(UScriptStruct * Struct) const
```

AST · строки 433–436

```
435 Возвращает FText::Format(LOCTEXT("UK2Node_DataChannelAccessContext_GetMembers_TooltipFmt", "Gets the internal members of an Access Contecxt Instance with an internal type of {0}. "), Struct->GetDisplayNameText())
```

<a id="sym-380251"></a>

## UK2Node_DataChannelAccessContext_SetMembers::UK2Node_DataChannelAccessContext_SetMembers

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 440 · function

```
UK2Node_DataChannelAccessContext_SetMembers::UK2Node_DataChannelAccessContext_SetMembers(const FObjectInitializer & ObjectInitializer)
```

AST · строки 440–444

```
441 Инициализирует — : Super(ObjectInitializer)
443 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, SetMembersInNDCAccessContextInstance), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380252"></a>

## UK2Node_DataChannelAccessContext_SetMembers::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 446 · function

```
void UK2Node_DataChannelAccessContext_SetMembers::AllocateDefaultPins()
```

AST · строки 446–456

```
448 Вызывает Super::AllocateDefaultPins()
449 Если (ContextStruct)
451   Объявляет — FStructOnScope StructOnScope(ContextStruct);
452   Объявляет — FK2Node_SetMembersInNDCAccessContext_OptionalPinManager OptionalPinManager(StructOnScope.GetStructMemory(), GetBlueprint());
453   Вызывает OptionalPinManager.RebuildPropertyList(ShowPinForProperties, ContextStruct)
454   Вызывает OptionalPinManager.CreateVisiblePins(ShowPinForProperties, ContextStruct, EGPD_Input, this)
```

<a id="sym-380253"></a>

## UK2Node_DataChannelAccessContext_SetMembers::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 458 · function

```
void UK2Node_DataChannelAccessContext_SetMembers::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 458–486

```
460 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
462 Если (!ContextStruct)
464   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoValidAccessContextStruct", "Access Context Struct is null! - @@").ToString(), this)
465   Завершает вызов без значения
468 Объявляет — UEdGraphPin* OrigAccessContextPin = FindPinChecked(TEXT("AccessContext"));
469 Объявляет — UEdGraphPin* AccessContextSourcePin = OrigAccessContextPin->LinkedTo.Num() > 0 ? OrigAccessContextPin->LinkedTo[0] : nullptr;
470 Если (!AccessContextSourcePin)
472   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoValidAccessContext", "Access Context input must be connected. - @@").ToString(), this)
473   Завершает вызов без значения
477 Объявляет — UK2Node_ExecutionSequence* NoopNode = CompilerContext.SpawnIntermediateNode<UK2Node_ExecutionSequence>(this, SourceGraph);
478 Вызывает NoopNode->AllocateDefaultPins()
479 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *NoopNode->GetExecPin())
480 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *NoopNode->GetThenPinGivenIndex(0))
482 Вызывает ExpandNodeOptionalPins(CompilerContext, SourceGraph, AccessContextSourcePin, NoopNode->GetThenPinGivenIndex(0), GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, SetSinglePropertyInNDCAccessContextInstance))
485 Вызывает BreakAllNodeLinks()
```

<a id="sym-380254"></a>

## UK2Node_DataChannelAccessContext_SetMembers::GetNodeTitleForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 488 · function

```
FText UK2Node_DataChannelAccessContext_SetMembers::GetNodeTitleForContext(UScriptStruct * Struct) const
```

AST · строки 488–491

```
490 Возвращает FText::Format(LOCTEXT("UK2Node_DataChannelAccessContext_SetMembers_TitleFmt", "Set Members in ({0}) Instance"), Struct? Struct->GetDisplayNameText() : FText::GetEmpty())
```

<a id="sym-380255"></a>

## UK2Node_DataChannelAccessContext_SetMembers::GetTooltipTextForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 493 · function

```
FText UK2Node_DataChannelAccessContext_SetMembers::GetTooltipTextForContext(UScriptStruct * Struct) const
```

AST · строки 493–496

```
495 Возвращает FText::Format(LOCTEXT("UK2Node_DataChannelAccessContext_SetMembers_TooltipFmt", "Sets the internal members of an Access Contecxt Instance with an internal type of {0}. "), Struct ? Struct->GetDisplayNameText() : FText::GetEmpty())
```

<a id="sym-380256"></a>

## UK2Node_DataChannelAccessContext_Prepare::UK2Node_DataChannelAccessContext_Prepare

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 500 · function

```
UK2Node_DataChannelAccessContext_Prepare::UK2Node_DataChannelAccessContext_Prepare(const FObjectInitializer & ObjectInitializer)
```

AST · строки 500–504

```
501 Инициализирует — : Super(ObjectInitializer)
503 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, PrepareAccessContextFromNDCRef), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380257"></a>

## UK2Node_DataChannelAccessContext_Prepare::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 506 · function

```
void UK2Node_DataChannelAccessContext_Prepare::AllocateDefaultPins()
```

AST · строки 506–516

```
508 Вызывает Super::AllocateDefaultPins()
509 Если (ContextStruct)
511   Объявляет — FStructOnScope StructOnScope(ContextStruct);
512   Объявляет — FK2Node_SetMembersInNDCAccessContext_OptionalPinManager OptionalPinManager(StructOnScope.GetStructMemory(), GetBlueprint());
513   Вызывает OptionalPinManager.RebuildPropertyList(ShowPinForProperties, ContextStruct)
514   Вызывает OptionalPinManager.CreateVisiblePins(ShowPinForProperties, ContextStruct, EGPD_Input, this)
```

<a id="sym-380258"></a>

## UK2Node_DataChannelAccessContext_Prepare::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 518 · function

```
void UK2Node_DataChannelAccessContext_Prepare::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 518–548

```
520 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
522 Если (!ContextStruct)
524   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoValidAccessContextStruct", "Access Context Struct is null! - @@").ToString(), this)
525   Завершает вызов без значения
528 Объявляет — UEdGraphPin* RefInputPin = FindPinChecked(TEXT("NDCRef"));
529 Объявляет — UEdGraphPin* ResultPin = FindPinChecked(TEXT("ReturnValue"));
532 Объявляет — UK2Node_CallFunction* GetAccessContextFuncCallNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
533 Вызывает GetAccessContextFuncCallNode->SetFromFunction(UNiagaraDataChannelLibrary::StaticClass()->FindFunctionByName(TEXT("GetUsableAccessContextFromNDCRef")))
534 Вызывает GetAccessContextFuncCallNode->AllocateDefaultPins()
535 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *GetAccessContextFuncCallNode->GetExecPin())
536 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *GetAccessContextFuncCallNode->GetThenPin())
538 Объявляет — UEdGraphPin* GetAccessContextFuncCallNode_RefInputPin = GetAccessContextFuncCallNode->FindPinChecked(TEXT("NDCRef"));
539 Объявляет — UEdGraphPin* GetAccessContextFuncCallNode_ResultPin = GetAccessContextFuncCallNode->FindPinChecked(TEXT("ReturnValue"));
541 Вызывает CompilerContext.MovePinLinksToIntermediate(*RefInputPin, *GetAccessContextFuncCallNode_RefInputPin)
542 Вызывает CompilerContext.MovePinLinksToIntermediate(*ResultPin, *GetAccessContextFuncCallNode_ResultPin)
544 Вызывает ExpandNodeOptionalPins(CompilerContext, SourceGraph, GetAccessContextFuncCallNode_ResultPin, GetAccessContextFuncCallNode->GetThenPin(), GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, SetSinglePropertyInNDCAccessContextInstance))
547 Вызывает BreakAllNodeLinks()
```

<a id="sym-380259"></a>

## UK2Node_DataChannelAccessContext_Prepare::GetNodeTitleForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 550 · function

```
FText UK2Node_DataChannelAccessContext_Prepare::GetNodeTitleForContext(UScriptStruct * Struct) const
```

AST · строки 550–553

```
552 Возвращает FText::Format(LOCTEXT("UK2Node_DataChannelAccessContext_Prepare_TitleFmt", "Prepare ({0}) Instance"), Struct ? Struct->GetDisplayNameText() : FText::GetEmpty())
```

<a id="sym-380260"></a>

## UK2Node_DataChannelAccessContext_Prepare::GetTooltipTextForContext

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_DataChannel_WithContext.cpp, строка 555 · function

```
FText UK2Node_DataChannelAccessContext_Prepare::GetTooltipTextForContext(UScriptStruct * Struct) const
```

AST · строки 555–558

```
557 Возвращает FText::Format(LOCTEXT("UK2Node_DataChannelAccessContext_Prepare_TooltipFmt", "Prepares an NDC Access Contecxt Instance with an internal type of {0}. Allows setting of its members before use. By default exposes transient inputs that will typically be set before each NDC access. "), Struct ? Struct->GetDisplayNameText() : FText::GetEmpty())
```

<a id="sym-380261"></a>

## UK2Node_ReadDataChannel::UK2Node_ReadDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_ReadDataChannel.cpp, строка 22 · function

```
UK2Node_ReadDataChannel::UK2Node_ReadDataChannel()
```

AST · строки 22–25

```
24 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, ReadFromNiagaraDataChannelSingle), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380262"></a>

## UK2Node_ReadDataChannel::AddNDCDerivedPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_ReadDataChannel.cpp, строка 27 · function

```
void UK2Node_ReadDataChannel::AddNDCDerivedPins()
```

AST · строки 27–48

```
29 Вызывает Super::AddNDCDerivedPins()
31 Если (UNiagaraDataChannel* NDC = GetDataChannel())
33   Перебор — for (const FNiagaraDataChannelVariable& InVar : NDC->GetVariables())
35     Если (IgnoredVariables.Contains(InVar.Version))
37       Переходит к следующей итерации — continue;
39     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, FNiagaraBlueprintUtil::TypeDefinitionToBlueprintType(InVar.GetType()), InVar.GetName());
41     Вызывает NDCDerivedGeneratedPins.Add(NewPin)
43     Ветка препроцессора — #if WITH_EDITORONLY_DATA
44       Записывает в NewPin->PersistentGuid значение InVar.Version
```

<a id="sym-380263"></a>

## UK2Node_ReadDataChannel::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_ReadDataChannel.cpp, строка 50 · function

```
void UK2Node_ReadDataChannel::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 50–183

```
52 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
54 Вызывает check(!SupportsDynamicDataChannel())
55 Если (!HasValidDataChannel())
57   Завершает вызов без значения
60 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
61 Объявляет — UEdGraphPin* SuccessPin = FindPinChecked(FName("Success"), EGPD_Output);
62 Объявляет — UEdGraphPin* FailurePin = FindPinChecked(FName("Failure"), EGPD_Output);
65 Объявляет — UK2Node_CallFunction* CreateReaderNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
66 Вызывает CreateReaderNode->SetFromFunction(UNiagaraDataChannelLibrary::StaticClass()->FindFunctionByName(GetReaderFunctionName()))
67 Вызывает CreateReaderNode->AllocateDefaultPins()
70 Объявляет — static TArray<TPair<FName, FName>> PinsToTransfer = { {"Channel", "Channel"}, {"SearchParams", "SearchParams"}, {"AccessContext", "AccessContext"}, {"bReadPreviousFrame", "bReadPreviousFrame"}};
72 Перебор — for (TPair<FName, FName> Pair : PinsToTransfer)
74   Объявляет — UEdGraphPin* OrgInputPin = FindPin(Pair.Key, EGPD_Input);
75   Объявляет — UEdGraphPin* NewInputPin = CreateReaderNode->FindPin(Pair.Value, EGPD_Input);
76   Если (OrgInputPin && NewInputPin)
78     Вызывает CompilerContext.MovePinLinksToIntermediate(*OrgInputPin, *NewInputPin)
81 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *CreateReaderNode->GetExecPin())
82 Если (FindPin(FName("WorldContextObject"), EGPD_Input) && CreateReaderNode->FindPin(FName("WorldContextObject")))
84   Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(FName("WorldContextObject"), EGPD_Input), *CreateReaderNode->FindPin(FName("WorldContextObject"), EGPD_Input))
88 Объявляет — UK2Node_CallFunction* IsValidNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
89 Вызывает IsValidNode->SetFromFunction(UKismetSystemLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, IsValid)))
90 Вызывает IsValidNode->AllocateDefaultPins()
91 Объявляет — UK2Node_IfThenElse* IfElseNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
92 Вызывает IfElseNode->AllocateDefaultPins()
94 Объявляет — UEdGraphPin* IsValidInputPin = IsValidNode->FindPinChecked(FName("Object"), EGPD_Input);
95 Объявляет — UEdGraphPin* ReaderResultPin = CreateReaderNode->GetReturnValuePin();
96 Вызывает Schema->TryCreateConnection(IsValidInputPin, ReaderResultPin)
97 Вызывает Schema->TryCreateConnection(CreateReaderNode->GetThenPin(), IfElseNode->GetExecPin())
98 Вызывает Schema->TryCreateConnection(IsValidNode->GetReturnValuePin(), IfElseNode->GetConditionPin())
100 Вызывает CompilerContext.CopyPinLinksToIntermediate(*FailurePin, *IfElseNode->GetElsePin())
103 Объявляет — UEdGraphPin* LastIsValidPin = nullptr;
104 Объявляет — UEdGraphPin* IndexPin = FindPinChecked(FName("Index"), EGPD_Input);
105 Перебор — for (const FNiagaraDataChannelVariable& InVar : GetDataChannel()->GetVariables())
107   Если (IgnoredVariables.Contains(InVar.Version))
109     Переходит к следующей итерации — continue;
111   Объявляет — UEdGraphPin* VarOutputPin = GetVarPin(InVar.GetName());
112   Если (VarOutputPin == nullptr)
114     Вызывает CompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("NoOutPinFound", "Missing output pin for variable '{0}' - @@"), FText::FromName(InVar.GetName())).ToString(), this)
115     Переходит к следующей итерации — continue;
118   Объявляет — UFunction* ReadFunc = GetReadFunctionForType(InVar.GetType());
119   Если (ReadFunc == nullptr)
121     Вызывает CompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("NoReadFuncFound", "Unable to find a read function for data channel variable '{0}' type {1}, looks like the type is not yet supported by UNiagaraDataChannelReader. (Source Pin @@)"), FText::FromName(InVar.GetName()), FText::FromString(InVar.GetType().GetName())).ToString(), VarOutputPin)
122     Переходит к следующей итерации — continue;
125   Объявляет — UK2Node_CallFunction* ReadDataNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
126   Вызывает ReadDataNode->SetFromFunction(ReadFunc)
127   Вызывает ReadDataNode->AllocateDefaultPins()
130   Если (!Schema->TryCreateConnection(ReaderResultPin, ReadDataNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)))
132     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoReaderConnection", "Unable to connect reader object result (UNiagaraDataChannelReader) to read function pins. @@").ToString(), this)
133     Переходит к следующей итерации — continue;
135   Записывает в ReadDataNode->FindPinChecked(FName("VarName"), EGPD_Input)->DefaultValue значение InVar.GetName().ToString()
136   Вызывает CompilerContext.CopyPinLinksToIntermediate(*IndexPin, *ReadDataNode->FindPinChecked(FName("Index"), EGPD_Input))
137   Если (InVar.GetType().IsEnum())
140     Объявляет — UK2Node_CastByteToEnum* CastEnumNode = CompilerContext.SpawnIntermediateNode<UK2Node_CastByteToEnum>(this, SourceGraph);
141     Записывает в CastEnumNode->bSafe значение true
142     Записывает в CastEnumNode->Enum значение InVar.GetType().GetEnum()
143     Вызывает CastEnumNode->AllocateDefaultPins()
144     Вызывает Schema->TryCreateConnection(ReadDataNode->GetReturnValuePin(), CastEnumNode->FindPinChecked(FName("Byte"), EGPD_Input))
145     Вызывает CompilerContext.MovePinLinksToIntermediate(*VarOutputPin, *CastEnumNode->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue))
147   Иначе
149     Вызывает CompilerContext.MovePinLinksToIntermediate(*VarOutputPin, *ReadDataNode->GetReturnValuePin())
153   Объявляет — UEdGraphPin* ReadValidPin = ReadDataNode->FindPinChecked(FName("IsValid"), EGPD_Output);
154   Если (LastIsValidPin)
156     Объявляет — UK2Node_CallFunction* BoolAndNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
157     Вызывает BoolAndNode->SetFromFunction(UKismetMathLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetMathLibrary, BooleanAND)))
158     Вызывает BoolAndNode->AllocateDefaultPins()
159     Вызывает Schema->TryCreateConnection(BoolAndNode->FindPinChecked(FName("A"), EGPD_Input), ReadValidPin)
160     Вызывает Schema->TryCreateConnection(BoolAndNode->FindPinChecked(FName("B"), EGPD_Input), LastIsValidPin)
162     Записывает в LastIsValidPin значение BoolAndNode->GetReturnValuePin()
164   Иначе
166     Записывает в LastIsValidPin значение ReadValidPin
171 Объявляет — UK2Node_IfThenElse* IsValidBranchNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
172 Вызывает IsValidBranchNode->AllocateDefaultPins()
173 Вызывает Schema->TryCreateConnection(IfElseNode->GetThenPin(), IsValidBranchNode->GetExecPin())
175 Если (LastIsValidPin)
177   Вызывает Schema->TryCreateConnection(LastIsValidPin, IsValidBranchNode->GetConditionPin())
181 Вызывает CompilerContext.MovePinLinksToIntermediate(*FailurePin, *IsValidBranchNode->GetElsePin())
182 Вызывает CompilerContext.MovePinLinksToIntermediate(*SuccessPin, *IsValidBranchNode->GetThenPin())
```

<a id="sym-380264"></a>

## UK2Node_ReadDataChannel::GetReadFunctionForType

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_ReadDataChannel.cpp, строка 185 · function

```
UFunction * UK2Node_ReadDataChannel::GetReadFunctionForType(const FNiagaraTypeDefinition & TypeDef)
```

AST · строки 185–236

```
187 Если (TypeDef == FNiagaraTypeHelper::GetDoubleDef() || TypeDef == FNiagaraTypeDefinition::GetFloatDef() || TypeDef == FNiagaraTypeDefinition::GetHalfDef())
189   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadFloat))
191 Если (TypeDef == FNiagaraTypeHelper::GetVector2DDef() || TypeDef == FNiagaraTypeDefinition::GetVec2Def())
193   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadVector2D))
195 Если (TypeDef == FNiagaraTypeDefinition::GetPositionDef())
197   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadPosition))
199 Если (TypeDef == FNiagaraTypeHelper::GetVectorDef() || TypeDef == FNiagaraTypeDefinition::GetVec3Def())
201   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadVector))
203 Если (TypeDef == FNiagaraTypeHelper::GetVector4Def() || TypeDef == FNiagaraTypeDefinition::GetVec4Def())
205   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadVector4))
207 Если (TypeDef == FNiagaraTypeHelper::GetQuatDef() || TypeDef == FNiagaraTypeDefinition::GetQuatDef())
209   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadQuat))
211 Если (TypeDef == FNiagaraTypeDefinition::GetColorDef())
213   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadLinearColor))
215 Если (TypeDef == FNiagaraTypeDefinition::GetIntDef())
217   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadInt))
219 Если (TypeDef == FNiagaraTypeDefinition::GetBoolDef())
221   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadBool))
223 Если (TypeDef.GetStruct() == FNiagaraSpawnInfo::StaticStruct())
225   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadSpawnInfo))
227 Если (TypeDef.GetStruct() == FNiagaraID::StaticStruct())
229   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadID))
231 Если (TypeDef.GetEnum())
233   Возвращает UNiagaraDataChannelReader::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelReader, ReadEnum))
235 Возвращает nullptr
```

<a id="sym-380265"></a>

## UK2Node_ReadDataChannel::GetVarPin

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_ReadDataChannel.cpp, строка 238 · function

```
UEdGraphPin * UK2Node_ReadDataChannel::GetVarPin(const FName & Name) const
```

AST · строки 238–254

```
240 Объявляет — FEdGraphPinType ExecType = GetExecPin()->PinType;
241 Перебор — for (UEdGraphPin* Pin : Pins)
243   Если (Pin->PinType == ExecType)
245     Переходит к следующей итерации — continue;
247   Если ((EGPD_Output == Pin->Direction) && Pin->PinName == Name)
249     Возвращает Pin
252 Вызывает checkf(false, TEXT("Unable to find pin for variable %s"), *Name.ToString())
253 Возвращает nullptr
```

<a id="sym-380266"></a>

## UK2Node_WriteDataChannel::UK2Node_WriteDataChannel

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_WriteDataChannel.cpp, строка 18 · function

```
UK2Node_WriteDataChannel::UK2Node_WriteDataChannel()
```

AST · строки 18–21

```
20 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelLibrary, WriteToNiagaraDataChannelSingle), UNiagaraDataChannelLibrary::StaticClass())
```

<a id="sym-380267"></a>

## UK2Node_WriteDataChannel::AddNDCDerivedPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_WriteDataChannel.cpp, строка 23 · function

```
void UK2Node_WriteDataChannel::AddNDCDerivedPins()
```

AST · строки 23–44

```
25 Вызывает Super::AddNDCDerivedPins()
27 Если (UNiagaraDataChannel* NDC = GetDataChannel())
29   Перебор — for (const FNiagaraDataChannelVariable& InVar : NDC->GetVariables())
31     Если (IgnoredVariables.Contains(InVar.Version))
33       Переходит к следующей итерации — continue;
35     Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, FNiagaraBlueprintUtil::TypeDefinitionToBlueprintType(InVar.GetType()), InVar.GetName());
37     Вызывает NDCDerivedGeneratedPins.Add(NewPin)
39     Ветка препроцессора — #if WITH_EDITORONLY_DATA
40       Записывает в NewPin->PersistentGuid значение InVar.Version
```

<a id="sym-380268"></a>

## UK2Node_WriteDataChannel::ExpandNode

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_WriteDataChannel.cpp, строка 46 · function

```
void UK2Node_WriteDataChannel::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 46–151

```
48 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
50 Вызывает check(!SupportsDynamicDataChannel())
51 Если (!HasValidDataChannel())
53   Завершает вызов без значения
57 Объявляет — UK2Node_CallFunction* CreateWriterNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
58 Если (CreateWriterNode == nullptr)
60   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("FailedToCreateWriterNode", "Failed to create NDC write node. - @@").ToString(), this)
61   Завершает вызов без значения
64 Вызывает CreateWriterNode->SetFromFunction(UNiagaraDataChannelLibrary::StaticClass()->FindFunctionByName(GetWriterFunctionName()))
65 Вызывает CreateWriterNode->AllocateDefaultPins()
67 Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
69   Объявляет — UK2Node_CallFunction* GetPathNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
70   Вызывает GetPathNode->SetFromFunction(UKismetSystemLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, GetPathName)))
71   Вызывает GetPathNode->AllocateDefaultPins()
72   Объявляет — UK2Node_Self* SelfNode = CompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, SourceGraph);
73   Вызывает SelfNode->AllocateDefaultPins()
75   Вызывает CompilerContext.GetSchema()->TryCreateConnection(SelfNode->FindPinChecked(UEdGraphSchema_K2::PN_Self), GetPathNode->FindPinChecked(FName("Object")))
76   Вызывает CompilerContext.GetSchema()->TryCreateConnection(CreateWriterNode->FindPinChecked(FName("DebugSource")), GetPathNode->GetReturnValuePin())
80 Объявляет — static TArray<TPair<FName, FName>> PinsToTransfer = { {"Channel", "Channel"}, {"SearchParams", "SearchParams"}, {"AccessContext", "AccessContext"}, {"bVisibleToBlueprint", "bVisibleToGame"}, {"bVisibleToNiagaraCPU", "bVisibleToCPU"}, {"bVisibleToNiagaraGPU", "bVisibleToGPU"}};
83 Перебор — for (TPair<FName, FName> Pair : PinsToTransfer)
85   Объявляет — UEdGraphPin* OrgInputPin = FindPin(Pair.Key, EGPD_Input);
86   Объявляет — UEdGraphPin* NewInputPin = CreateWriterNode->FindPin(Pair.Value, EGPD_Input);
87   Если (OrgInputPin && NewInputPin)
89     Вызывает CompilerContext.MovePinLinksToIntermediate(*OrgInputPin, *NewInputPin)
92 Записывает в CreateWriterNode->FindPinChecked(FName("Count"))->DefaultValue значение FString::FromInt(1)
93 Если (FindPin(FName("WorldContextObject"), EGPD_Input) && CreateWriterNode->FindPin(FName("WorldContextObject")))
95   Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(FName("WorldContextObject"), EGPD_Input), *CreateWriterNode->FindPin(FName("WorldContextObject"), EGPD_Input))
98 Объявляет — UEdGraphPin* OldExecPin = GetExecPin();
99 Объявляет — UEdGraphPin* NewExecPin = CreateWriterNode->GetExecPin();
100 Вызывает CompilerContext.MovePinLinksToIntermediate(*OldExecPin, *NewExecPin)
103 Объявляет — UEdGraphPin* LastExecPin = CreateWriterNode->GetThenPin();
104 Объявляет — UEdGraphPin* WriterResultPin = CreateWriterNode->GetReturnValuePin();
105 Перебор — for (const FNiagaraDataChannelVariable& InVar : GetDataChannel()->GetVariables())
107   Если (IgnoredVariables.Contains(InVar.Version))
109     Переходит к следующей итерации — continue;
111   Объявляет — UEdGraphPin* VarInputPin = FindPinChecked(InVar.GetName(), EGPD_Input);
112   Если (VarInputPin == nullptr)
114     Вызывает CompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("NoInputPinFound", "Missing input pin for variable '{0}' - @@"), FText::FromName(InVar.GetName())).ToString(), this)
115     Переходит к следующей итерации — continue;
118   Объявляет — UFunction* WriteFunc = GetWriteFunctionForType(InVar.GetType());
119   Если (WriteFunc == nullptr)
121     Вызывает CompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("NoWriteFuncFound", "Unable to find a write function for data channel variable '{0}' type {1}, looks like the type is not yet supported by UNiagaraDataChannelWriter. (Source Pin @@)"), FText::FromName(InVar.GetName()), FText::FromString(InVar.GetType().GetName())).ToString(), VarInputPin)
122     Переходит к следующей итерации — continue;
125   Объявляет — UK2Node_CallFunction* WriteDataNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
126   Вызывает WriteDataNode->SetFromFunction(WriteFunc)
127   Вызывает WriteDataNode->AllocateDefaultPins()
130   Если (!CompilerContext.GetSchema()->TryCreateConnection(WriterResultPin, WriteDataNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)))
132     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoWriterConnection", "Unable to connect writer object result (UNiagaraDataChannelWriter) to write function pins. @@").ToString(), this)
133     Переходит к следующей итерации — continue;
135   Записывает в WriteDataNode->FindPinChecked(FName("VarName"), EGPD_Input)->DefaultValue значение InVar.GetName().ToString()
137   Если (InVar.GetType().IsEnum())
140     Записывает в WriteDataNode->FindPinChecked(FName("InData"), EGPD_Input)->PinType значение VarInputPin->PinType
142   Вызывает CompilerContext.MovePinLinksToIntermediate(*VarInputPin, *WriteDataNode->FindPinChecked(FName("InData"), EGPD_Input))
145   Вызывает CompilerContext.GetSchema()->TryCreateConnection(LastExecPin, WriteDataNode->GetExecPin())
146   Записывает в LastExecPin значение WriteDataNode->GetThenPin()
150 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *LastExecPin)
```

<a id="sym-380269"></a>

## UK2Node_WriteDataChannel::GetWriteFunctionForType

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/K2Node_WriteDataChannel.cpp, строка 153 · function

```
UFunction * UK2Node_WriteDataChannel::GetWriteFunctionForType(const FNiagaraTypeDefinition & TypeDef)
```

AST · строки 153–204

```
155 Если (TypeDef == FNiagaraTypeHelper::GetDoubleDef() || TypeDef == FNiagaraTypeDefinition::GetFloatDef() || TypeDef == FNiagaraTypeDefinition::GetHalfDef())
157   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteFloat))
159 Если (TypeDef == FNiagaraTypeHelper::GetVector2DDef() || TypeDef == FNiagaraTypeDefinition::GetVec2Def())
161   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteVector2D))
163 Если (TypeDef == FNiagaraTypeDefinition::GetPositionDef())
165   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WritePosition))
167 Если (TypeDef == FNiagaraTypeHelper::GetVectorDef() || TypeDef == FNiagaraTypeDefinition::GetVec3Def())
169   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteVector))
171 Если (TypeDef == FNiagaraTypeHelper::GetVector4Def() || TypeDef == FNiagaraTypeDefinition::GetVec4Def())
173   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteVector4))
175 Если (TypeDef == FNiagaraTypeHelper::GetQuatDef() || TypeDef == FNiagaraTypeDefinition::GetQuatDef())
177   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteQuat))
179 Если (TypeDef == FNiagaraTypeDefinition::GetColorDef())
181   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteLinearColor))
183 Если (TypeDef == FNiagaraTypeDefinition::GetIntDef())
185   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteInt))
187 Если (TypeDef == FNiagaraTypeDefinition::GetBoolDef())
189   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteBool))
191 Если (TypeDef.GetStruct() == FNiagaraSpawnInfo::StaticStruct())
193   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteSpawnInfo))
195 Если (TypeDef.GetStruct() == FNiagaraID::StaticStruct())
197   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteID))
199 Если (TypeDef.GetEnum())
201   Возвращает UNiagaraDataChannelWriter::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UNiagaraDataChannelWriter, WriteEnum))
203 Возвращает nullptr
```

<a id="sym-380270"></a>

## FNDCAccessContextOperationNodeDetailsDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.cpp, строка 50 · function

```
TSharedRef<IDetailCustomization> FNDCAccessContextOperationNodeDetailsDetails::MakeInstance()
```

AST · строки 50–53

```
52 Возвращает MakeShareable(new FNDCAccessContextOperationNodeDetailsDetails())
```

<a id="sym-380271"></a>

## FNDCAccessContextOperationNodeDetailsDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.cpp, строка 55 · function

```
void FNDCAccessContextOperationNodeDetailsDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 55–162

```
57 Объявляет — TSharedRef<IPropertyHandle> ContextStructProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UK2Node_DataChannelAccessContextOperation,ContextStruct));
58 Вызывает DetailBuilder.HideProperty(ContextStructProperty)
60 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("Access Context");
62 Операция — Category.AddCustomRow(ContextStructProperty->GetPropertyDisplayName()) .NameContent() [ ContextStructProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SInstancedStructPicker, ContextStructProperty, DetailBuilder.GetPropertyUtilities()) ]
73 Вызывает ContextStructProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda( [&]() { DetailBuilder.ForceRefreshDetails(); }))
79 Записывает в DetailCategory значение &DetailBuilder.EditCategory("PinOptions")
80 Объявляет — TSharedRef<IPropertyHandle> AvailablePins = DetailBuilder.GetProperty("ShowPinForProperties");
81 Записывает в ArrayProperty значение AvailablePins->AsArray()
83 Объявляет — bool bShowAvailablePins = true;
84 Объявляет — bool bHideInputPins = false;
85 Записывает в HideUnconnectedPinsNode значение nullptr
87 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailBuilder.GetSelectedObjects();
88 Если (SelectedObjects.Num() == 1)
90   Объявляет — UObject* CurObj = SelectedObjects[0].Get();
91   Записывает в HideUnconnectedPinsNode значение Cast<UK2Node_DataChannelAccessContextOperation>(CurObj)
92   Записывает в bHideInputPins значение CurObj && (CurObj->IsA<UK2Node_DataChannelAccessContext_Make>() || CurObj->IsA<UK2Node_DataChannelAccessContext_SetMembers>())
95 Если (bShowAvailablePins)
97   Объявляет — TSet<FName> UniqueCategoryNames;
99   Объявляет — int32 NumElements = 0;
101   Объявляет — uint32 UnNumElements = 0;
102   Если (ArrayProperty.IsValid() && (FPropertyAccess::Success == ArrayProperty->GetNumElements(UnNumElements)))
104     Записывает в NumElements значение static_cast<int32>(UnNumElements)
107   Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
109     Объявляет — TSharedRef<IPropertyHandle> StructPropHandle = ArrayProperty->GetElement(Index);
110     Объявляет — TSharedPtr<IPropertyHandle> CategoryPropHandle = StructPropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, CategoryName));
111     Вызывает check(CategoryPropHandle.IsValid())
112     Объявляет — FName CategoryNameValue;
113     Объявляет — const FPropertyAccess::Result Result = CategoryPropHandle->GetValue(CategoryNameValue);
114     Если (ensure(FPropertyAccess::Success == Result))
116       Вызывает UniqueCategoryNames.Add(CategoryNameValue)
122   Объявляет — const bool bGenerateHeader = true;
123   Объявляет — const bool bDisplayResetToDefault = false;
124   Объявляет — const bool bDisplayElementNum = false;
125   Объявляет — const bool bForAdvanced = false;
126   Перебор — for (const FName& CategoryName : UniqueCategoryNames)
131     Объявляет — TSharedRef<FDetailArrayBuilder> AvailablePinsBuilder = MakeShareable(new FDetailArrayBuilder(AvailablePins, bGenerateHeader, bDisplayResetToDefault, bDisplayElementNum));
132     Вызывает AvailablePinsBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FNDCAccessContextOperationNodeDetailsDetails::OnGenerateElementForPropertyPin, CategoryName))
133     Вызывает AvailablePinsBuilder->SetDisplayName((CategoryName == NAME_None) ? LOCTEXT("DefaultCategory", "Default Category") : FText::FromName(CategoryName))
134     Вызывает DetailCategory->AddCustomBuilder(AvailablePinsBuilder, bForAdvanced)
138   Если (HideUnconnectedPinsNode.IsValid())
140     Объявляет — FDetailWidgetRow& GroupActionsRow = DetailCategory->AddCustomRow(LOCTEXT("GroupActionsSearchText", "Split Sort")) .ValueContent() .HAlign(HAlign_Left) .MaxDesiredWidth(250.f) [ SNew(SButton) .OnClicked(this, &FNDCAccessContextOperationNodeDetailsDetails::HideAllUnconnectedPins, bHideInputPins) .ToolTipText(LOCTEXT("HideAllUnconnectedPinsTooltip", "All unconnected pins get hidden (removed from the graph node)")) [ SNew(STextBlock) .Text(LOCTEXT("HideAllUnconnectedPins", "Hide Unconnected Pins")) .Font(DetailBuilder.GetDetailFont()) ] ];
156 Иначе
158   Вызывает DetailBuilder.HideProperty(AvailablePins)
```

<a id="sym-380272"></a>

## FNDCAccessContextOperationNodeDetailsDetails::CustomizeDetails::__anon221fc1970102

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.cpp, строка 75 · function

```
FNDCAccessContextOperationNodeDetailsDetails::CustomizeDetails::__anon221fc1970102()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&]
76 Вызывает DetailBuilder.ForceRefreshDetails()
```

<a id="sym-380273"></a>

## FNDCAccessContextOperationNodeDetailsDetails::GetShowPinValueForProperty

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.cpp, строка 164 · function

```
ECheckBoxState FNDCAccessContextOperationNodeDetailsDetails::GetShowPinValueForProperty(TSharedRef<IPropertyHandle> InElementProperty) const
```

AST · строки 164–169

```
166 Объявляет — bool Value;
167 Вызывает InElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin))->GetValue(Value)
168 Возвращает Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-380274"></a>

## FNDCAccessContextOperationNodeDetailsDetails::OnShowPinChanged

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.cpp, строка 171 · function

```
void FNDCAccessContextOperationNodeDetailsDetails::OnShowPinChanged(ECheckBoxState InNewState,TSharedRef<IPropertyHandle> InElementProperty)
```

AST · строки 171–174

```
173 Вызывает InElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin))->SetValue(InNewState == ECheckBoxState::Checked)
```

<a id="sym-380275"></a>

## FNDCAccessContextOperationNodeDetailsDetails::OnGenerateElementForPropertyPin

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.cpp, строка 176 · function

```
void FNDCAccessContextOperationNodeDetailsDetails::OnGenerateElementForPropertyPin(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder,FName CategoryName)
```

AST · строки 176–288

```
179 Объявляет — TSharedPtr<IPropertyHandle> CategoryPropHandle = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, CategoryName));
180 Вызывает check(CategoryPropHandle.IsValid())
181 Объявляет — FName CategoryNameValue;
182 Объявляет — const FPropertyAccess::Result Result = CategoryPropHandle->GetValue(CategoryNameValue);
183 Объявляет — const bool bProperCategory = ensure(FPropertyAccess::Success == Result) && (CategoryNameValue == CategoryName);
185 Если (!bProperCategory)
187   Завершает вызов без значения
191 Объявляет — FString FilterString = CategoryName.ToString();
193 Объявляет — FText PropertyFriendlyName(LOCTEXT("Invalid", "Invalid"));
195 Объявляет — TSharedPtr<IPropertyHandle> PropertyFriendlyNameHandle = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, PropertyFriendlyName));
196 Если (PropertyFriendlyNameHandle.IsValid())
198   Объявляет — FString DisplayFriendlyName;
199   Выбор ветви — switch (PropertyFriendlyNameHandle->GetValue(/*out*/ DisplayFriendlyName))
201     Ветка FPropertyAccess::Success
202       Обновляет FilterString операцией += с TEXT(" ") + DisplayFriendlyName
203       Записывает в PropertyFriendlyName значение FText::FromString(DisplayFriendlyName)
204       Выходит из ближайшего цикла или switch — break;
205     Ветка FPropertyAccess::MultipleValues
206       Операция — ChildrenBuilder.AddCustomRow(FText::GetEmpty()) [ SNew(STextBlock).Text(LOCTEXT("OnlyWorksInSingleSelectMode", "Multiple types selected")) ]
210       Завершает вызов без значения
211     Ветка FPropertyAccess::Fail
212     Ветка default
213       Вызывает check(false)
214       Выходит из ближайшего цикла или switch — break;
220 Объявляет — TSharedPtr<IPropertyHandle> PropertyNameHandle = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, PropertyName));
221 Если (PropertyNameHandle.IsValid())
223   Объявляет — FString RawName;
224   Если (PropertyNameHandle->GetValue(/*out*/ RawName) == FPropertyAccess::Success)
226     Обновляет FilterString операцией += с TEXT(" ") + RawName
231 Объявляет — FText PinTooltip;
233 Объявляет — TSharedPtr<IPropertyHandle> PropertyTooltipHandle = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, PropertyTooltip));
234 Если (PropertyTooltipHandle.IsValid())
236   Объявляет — FString PinTooltipString;
237   Если (PropertyTooltipHandle->GetValue(/*out*/ PinTooltip) == FPropertyAccess::Success)
239     Обновляет FilterString операцией += с TEXT(" ") + PinTooltip.ToString()
244 Объявляет — TSharedPtr<IPropertyHandle> HasOverrideValueHandle = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bHasOverridePin));
245 Объявляет — bool bHasOverrideValue;
246 Вызывает HasOverrideValueHandle->GetValue(/*out*/ bHasOverrideValue)
247 Объявляет — FText OverrideCheckBoxTooltip;
250 Если (bHasOverrideValue)
252   Записывает в OverrideCheckBoxTooltip значение LOCTEXT("HasOverridePin", "Enabling this pin will make it visible for setting on the node and automatically enable the value for override when using the struct. Any updates to the resulting struct will require the value be set again or the override will be automatically disabled.")
254 Иначе
256   Записывает в OverrideCheckBoxTooltip значение LOCTEXT("HasNoOverridePin", "Enabling this pin will make it visible for setting on the node.")
259 Операция — ChildrenBuilder.AddCustomRow(PropertyFriendlyName) .FilterString(FText::AsCultureInvariant(FilterString)) .NameContent() [ ElementProperty->CreatePropertyNameWidget(PropertyFriendlyName, PinTooltip) ] .ValueContent() [ SNew(SHorizontalBox) .ToolTipText(OverrideCheckBoxTooltip) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &FNDCAccessContextOperationNodeDetailsDetails::GetShowPinValueForProperty, ElementProperty) .OnCheckStateChanged(this, &FNDCAccessContextOperationNodeDetailsDetails::OnShowPinChanged, ElementProperty) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AsPin", " (As pin)")) .Font(ChildrenBuilder.GetParentCategory().GetParentLayout().GetDetailFont()) ] ]
```

<a id="sym-380276"></a>

## FNDCAccessContextOperationNodeDetailsDetails::HideAllUnconnectedPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.cpp, строка 290 · function

```
FReply FNDCAccessContextOperationNodeDetailsDetails::HideAllUnconnectedPins(const bool bHideInputPins)
```

AST · строки 290–317

```
292 Если (ArrayProperty.IsValid() && HideUnconnectedPinsNode.IsValid())
294   Объявляет — uint32 NumChildren = 0;
295   Вызывает ArrayProperty->GetNumElements(NumChildren)
297   Объявляет — FScopedTransaction Transaction(LOCTEXT("HideUnconnectedPinsTransaction", "Hide Unconnected Pins"));
299   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
301     Объявляет — TSharedRef<IPropertyHandle> ElementHandle = ArrayProperty->GetElement(ChildIndex);
303     Объявляет — TSharedPtr<IPropertyHandle> PropertyNameHandle = ElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, PropertyName));
304     Объявляет — FName ActualPropertyName;
305     Если (PropertyNameHandle.IsValid() && PropertyNameHandle->GetValue(ActualPropertyName) == FPropertyAccess::Success)
307       Объявляет — const UEdGraphPin* Pin = HideUnconnectedPinsNode->FindPin(ActualPropertyName.ToString(), bHideInputPins ? EGPD_Input : EGPD_Output);
308       Если (Pin && Pin->LinkedTo.Num() <= 0)
310         Вызывает OnShowPinChanged(ECheckBoxState::Unchecked, ElementHandle)
316 Возвращает FReply::Handled()
```

<a id="sym-380277"></a>

## FNDCAccessContextOperationNodeDetailsDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FNDCAccessContextOperationNodeDetailsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380270)

<a id="sym-380278"></a>

## FNDCAccessContextOperationNodeDetailsDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.h, строка 28 · prototype

```
void FNDCAccessContextOperationNodeDetailsDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380271)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-380279"></a>

## FNDCAccessContextOperationNodeDetailsDetails::OnGenerateElementForPropertyPin

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.h, строка 32 · prototype

```
void FNDCAccessContextOperationNodeDetailsDetails::OnGenerateElementForPropertyPin(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder,FName CategoryName)
```

[Разбор связанной реализации](symbols-0381.md#sym-380275)

<a id="sym-380280"></a>

## FNDCAccessContextOperationNodeDetailsDetails::GetShowPinValueForProperty

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.h, строка 35 · prototype

```
ECheckBoxState FNDCAccessContextOperationNodeDetailsDetails::GetShowPinValueForProperty(TSharedRef<IPropertyHandle> InElementProperty) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380273)

Комментарий исходника

```
Returns the current value of the checkbox being displayed for the bShowPin property
```

<a id="sym-380281"></a>

## FNDCAccessContextOperationNodeDetailsDetails::OnShowPinChanged

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.h, строка 38 · prototype

```
void FNDCAccessContextOperationNodeDetailsDetails::OnShowPinChanged(ECheckBoxState InNewState,TSharedRef<IPropertyHandle> InElementProperty)
```

[Разбор связанной реализации](symbols-0381.md#sym-380274)

Комментарий исходника

```
Helper function for changing the value of the bShowPin checkbox to update the property
```

<a id="sym-380282"></a>

## FNDCAccessContextOperationNodeDetailsDetails::HideAllUnconnectedPins

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesDetails.h, строка 41 · prototype

```
FReply FNDCAccessContextOperationNodeDetailsDetails::HideAllUnconnectedPins(const bool bHideInputPins)
```

[Разбор связанной реализации](symbols-0381.md#sym-380276)

Комментарий исходника

```
Handler to hide all unconnected pins on a BreakStruct node
```

<a id="sym-380283"></a>

## FNiagaraBlueprintNodesModule::StartupModule

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesModule.cpp, строка 19 · prototype

```
void FNiagaraBlueprintNodesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0381.md#sym-380286)

<a id="sym-380284"></a>

## FNiagaraBlueprintNodesModule::ShutdownModule

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesModule.cpp, строка 20 · prototype

```
void FNiagaraBlueprintNodesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0381.md#sym-380287)

<a id="sym-380285"></a>

## FNiagaraBlueprintNodesModule::OnModulesChanged

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesModule.cpp, строка 25 · prototype

```
void FNiagaraBlueprintNodesModule::OnModulesChanged(FName Module,EModuleChangeReason Reason)
```

[Разбор связанной реализации](symbols-0381.md#sym-380288)

Комментарий исходника

```
Callback for changes to other modules. Allows us to refresh certain things to reflect new types or changes etc.
```

<a id="sym-380286"></a>

## FNiagaraBlueprintNodesModule::StartupModule

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesModule.cpp, строка 31 · function

```
void FNiagaraBlueprintNodesModule::StartupModule()
```

AST · строки 31–40

```
33 Записывает в OnModulesChangedHandle значение FModuleManager::Get().OnModulesChanged().AddRaw(this, &FNiagaraBlueprintNodesModule::OnModulesChanged)
35 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
37 Вызывает PropertyModule.RegisterCustomClassLayout( UK2Node_DataChannelAccessContextOperation::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FNDCAccessContextOperationNodeDetailsDetails::MakeInstance))
```

<a id="sym-380287"></a>

## FNiagaraBlueprintNodesModule::ShutdownModule

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesModule.cpp, строка 42 · function

```
void FNiagaraBlueprintNodesModule::ShutdownModule()
```

AST · строки 42–45

```
44 Вызывает FModuleManager::Get().OnModulesChanged().Remove(OnModulesChangedHandle)
```

<a id="sym-380288"></a>

## FNiagaraBlueprintNodesModule::OnModulesChanged

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesModule.cpp, строка 47 · function

```
void FNiagaraBlueprintNodesModule::OnModulesChanged(FName Module,EModuleChangeReason Reason)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-380289"></a>

## IMPLEMENT_MODULE

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintNodesModule.cpp, строка 52 · prototype

```
IMPLEMENT_MODULE(FNiagaraBlueprintNodesModule,NiagaraBlueprintNodes)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-380290"></a>

## FNiagaraBlueprintUtil::TypeDefinitionToBlueprintType

Plugins/FX/Niagara/Source/NiagaraBlueprintNodes/Private/NiagaraBlueprintUtil.cpp, строка 8 · function

```
FEdGraphPinType FNiagaraBlueprintUtil::TypeDefinitionToBlueprintType(const FNiagaraTypeDefinition & TypeDef)
```

AST · строки 8–80

```
10 Объявляет — FName Category;
11 Объявляет — FName SubCategory;
12 Объявляет — UObject* SubCategoryObject = nullptr;
14 Если (TypeDef == FNiagaraTypeHelper::GetDoubleDef() || TypeDef == FNiagaraTypeDefinition::GetFloatDef() || TypeDef == FNiagaraTypeDefinition::GetHalfDef())
16   Записывает в Category значение UEdGraphSchema_K2::PC_Real
17   Записывает в SubCategory значение UEdGraphSchema_K2::PC_Double
19 Иначе
19   Если (TypeDef == FNiagaraTypeDefinition::GetIntDef())
21     Записывает в Category значение UEdGraphSchema_K2::PC_Int
23   Иначе
23     Если (TypeDef == FNiagaraTypeDefinition::GetBoolDef())
25       Записывает в Category значение UEdGraphSchema_K2::PC_Boolean
27     Иначе
27       Если (TypeDef == FNiagaraTypeDefinition::GetVec3Def() || TypeDef == FNiagaraTypeDefinition::GetPositionDef())
29         Записывает в Category значение UEdGraphSchema_K2::PC_Struct
30         Записывает в SubCategoryObject значение FNiagaraTypeHelper::GetVectorDef().GetStruct()
32       Иначе
32         Если (TypeDef == FNiagaraTypeDefinition::GetVec2Def())
34           Записывает в Category значение UEdGraphSchema_K2::PC_Struct
35           Записывает в SubCategoryObject значение FNiagaraTypeHelper::GetVector2DDef().GetStruct()
37         Иначе
37           Если (TypeDef == FNiagaraTypeDefinition::GetVec4Def())
39             Записывает в Category значение UEdGraphSchema_K2::PC_Struct
40             Записывает в SubCategoryObject значение FNiagaraTypeHelper::GetVector4Def().GetStruct()
42           Иначе
42             Если (TypeDef == FNiagaraTypeDefinition::GetQuatDef())
44               Записывает в Category значение UEdGraphSchema_K2::PC_Struct
45               Записывает в SubCategoryObject значение FNiagaraTypeHelper::GetQuatDef().GetStruct()
54             Иначе
54               Если (TypeDef == FNiagaraTypeDefinition::GetColorDef())
56                 Записывает в Category значение UEdGraphSchema_K2::PC_Struct
57                 Записывает в SubCategoryObject значение FNiagaraTypeDefinition::GetColorStruct()
59               Иначе
59                 Если (TypeDef.GetEnum())
61                   Записывает в Category значение UEdGraphSchema_K2::PC_Byte
62                   Записывает в SubCategoryObject значение TypeDef.GetEnum()
64                 Иначе
64                   Если (TypeDef.IsUObject())
66                     Записывает в Category значение UEdGraphSchema_K2::PC_Object
67                     Записывает в SubCategoryObject значение TypeDef.GetClass()
69                   Иначе
69                     Если (TypeDef.GetStruct())
71                       Записывает в Category значение UEdGraphSchema_K2::PC_Struct
72                       Записывает в SubCategoryObject значение TypeDef.GetStruct()
74                     Иначе
74                       Если (TypeDef.GetClass())
76                         Записывает в Category значение UEdGraphSchema_K2::PC_Class
77                         Записывает в SubCategoryObject значение TypeDef.GetClass()
79 Возвращает FEdGraphPinType(Category, SubCategory, SubCategoryObject, EPinContainerType::None, false, FEdGraphTerminalType())
```

<a id="sym-380291"></a>

## FNiagaraCompileHash::operator ==

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCompileHash.cpp, строка 8 · function

```
bool FNiagaraCompileHash::operator ==(const FSHAHash & Other) const
```

AST · строки 8–15

```
10 Если (DataHash.Num() != HashSize)
12   Возвращает false
14 Возвращает FMemory::Memcmp(DataHash.GetData(), Other.Hash, HashSize) == 0
```

<a id="sym-380292"></a>

## FNiagaraCompileHash::ToSHAHash

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCompileHash.cpp, строка 17 · function

```
bool FNiagaraCompileHash::ToSHAHash(FSHAHash & OutHash) const
```

AST · строки 17–25

```
19 Если (DataHash.Num() == HashSize)
21   Вызывает FMemory::Memcpy(OutHash.Hash, DataHash.GetData(), HashSize)
22   Возвращает true
24 Возвращает false
```

<a id="sym-380293"></a>

## FNiagaraCompileHash::IsValid

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCompileHash.cpp, строка 27 · function

```
bool FNiagaraCompileHash::IsValid() const
```

AST · строки 27–30

```
29 Возвращает DataHash.Num() == HashSize
```

<a id="sym-380294"></a>

## FNiagaraCompileHash::GetTypeHash

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCompileHash.cpp, строка 32 · function

```
uint32 FNiagaraCompileHash::GetTypeHash() const
```

AST · строки 32–38

```
35 Возвращает DataHash.Num() == HashSize ? *((uint32*)(DataHash.GetData())) : 0
```

<a id="sym-380295"></a>

## FNiagaraCompileHash::GetData

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCompileHash.cpp, строка 40 · function

```
const uint8 * FNiagaraCompileHash::GetData() const
```

Возвращает результат DataHash.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает DataHash.GetData()
```

<a id="sym-380296"></a>

## FNiagaraCompileHash::AppendString

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCompileHash.cpp, строка 45 · function

```
void FNiagaraCompileHash::AppendString(FString & Out) const
```

AST · строки 45–55

```
47 Если (DataHash.Num() == HashSize)
49   Вызывает BytesToHexLower(DataHash.GetData(), HashSize, Out)
51 Иначе
53   Вызывает Out.Append(TEXTVIEW("Invalid"))
```

<a id="sym-380297"></a>

## operator <<

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCompileHash.cpp, строка 57 · function

```
FArchive & operator <<(FArchive & Ar,FNiagaraCompileHash & Id)
```

Границы Ctags · строки 57–60

```
59 Возвращает Ar << Id.DataHash
```

<a id="sym-380298"></a>

## IMPLEMENT_MODULE

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCoreModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(INiagaraCoreModule,NiagaraCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-380299"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCoreModule.cpp, строка 9 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FNiagaraDataInterfaceParametersCS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-380300"></a>

## IMPLEMENT_EXPORTED_INTRINSIC_TYPE_LAYOUT

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCoreModule.cpp, строка 11 · prototype

```
IMPLEMENT_EXPORTED_INTRINSIC_TYPE_LAYOUT(TIndexedPtr<UNiagaraDataInterfaceBase>)
```

[Одноимённые определения макроса](macros.md#macro-639)

<a id="sym-380301"></a>

## UNiagaraDataInterfaceBase::UNiagaraDataInterfaceBase

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCoreModule.cpp, строка 13 · function

```
UNiagaraDataInterfaceBase::UNiagaraDataInterfaceBase(class FObjectInitializer const & Initializer)
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-380302"></a>

## FNiagaraVariableCommonReference::Serialize

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCoreModule.cpp, строка 23 · function

```
bool FNiagaraVariableCommonReference::Serialize(FArchive & Ar)
```

AST · строки 23–28

```
25 Операция — Ar << Name
26 Операция — Ar << UnderlyingType
27 Возвращает true
```

<a id="sym-380303"></a>

## FNiagaraCustomVersion::GetLatestScriptCompileVersion

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraCustomVersion.cpp, строка 11 · function

```
FGuid FNiagaraCustomVersion::GetLatestScriptCompileVersion()
```

AST · строки 11–14

```
13 Возвращает FDevSystemGuids::GetSystemGuid(FDevSystemGuids::Get().Niagara_LatestScriptCompileVersion)
```

<a id="sym-380304"></a>

## UNiagaraMergeable::UNiagaraMergeable

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraMergeable.cpp, строка 8 · function

```
UNiagaraMergeable::UNiagaraMergeable()
```

Границы Ctags · строки 8–13

```
12 Пустое тело функции.
```

<a id="sym-380305"></a>

## UNiagaraMergeable::Equals

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraMergeable.cpp, строка 17 · function

```
bool UNiagaraMergeable::Equals(const UNiagaraMergeable * Other)
```

AST · строки 17–40

```
19 Если (Other == nullptr || this->GetClass() != Other->GetClass())
21   Возвращает false
24 Цикл — for (TFieldIterator<FProperty> PropertyIterator(this->GetClass()); PropertyIterator; ++PropertyIterator)
26   Если (PropertyIterator->HasAnyPropertyFlags(CPF_Transient))
29     Переходит к следующей итерации — continue;
31   Если (PropertyIterator->Identical( PropertyIterator->ContainerPtrToValuePtr<void>(this), PropertyIterator->ContainerPtrToValuePtr<void>(Other), PPF_DeepComparison) == false)
35     Возвращает false
39 Возвращает true
```

<a id="sym-380306"></a>

## UNiagaraMergeable::GetMergeId

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraMergeable.cpp, строка 42 · function

```
FGuid UNiagaraMergeable::GetMergeId() const
```

AST · строки 42–45

```
44 Возвращает MergeId
```

<a id="sym-380307"></a>

## UNiagaraMergeable::StaticDuplicateWithNewMergeIdInternal

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraMergeable.cpp, строка 47 · function

```
UNiagaraMergeable * UNiagaraMergeable::StaticDuplicateWithNewMergeIdInternal(UObject * InOuter) const
```

AST · строки 47–52

```
49 Объявляет — UNiagaraMergeable* Duplicate = CastChecked<UNiagaraMergeable>(StaticDuplicateObject(this, InOuter));
50 Записывает в Duplicate->MergeId значение FGuid::NewGuid()
51 Возвращает Duplicate
```

<a id="sym-380308"></a>

## UNiagaraNotifyOnChanged::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraNotifyOnChanged.cpp, строка 9 · function

```
void UNiagaraNotifyOnChanged::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 9–13

```
11 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
12 Вызывает OnChangedDelegate.Broadcast()
```

<a id="sym-380309"></a>

## UNiagaraNotifyOnChanged::OnChanged

Plugins/FX/Niagara/Source/NiagaraCore/Private/NiagaraNotifyOnChanged.cpp, строка 15 · function

```
UNiagaraNotifyOnChanged::FOnChanged & UNiagaraNotifyOnChanged::OnChanged()
```

Границы Ctags · строки 15–18

```
17 Возвращает OnChangedDelegate
```

<a id="sym-380310"></a>

## FNiagaraCompileHash::FNiagaraCompileHash

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 13 · function

```
FNiagaraCompileHash::FNiagaraCompileHash()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-380311"></a>

## FNiagaraCompileHash::FNiagaraCompileHash

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 17 · function

```
FNiagaraCompileHash::FNiagaraCompileHash(const TArray<uint8> & InDataHash)
```

AST · строки 17–21

```
19 Вызывает checkf(InDataHash.Num() == HashSize, TEXT("Invalid hash data."))
20 Записывает в DataHash значение InDataHash
```

<a id="sym-380312"></a>

## FNiagaraCompileHash::FNiagaraCompileHash

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 23 · function

```
FNiagaraCompileHash::FNiagaraCompileHash(const uint8 * InDataHash,uint32 InCount)
```

AST · строки 23–26

```
23 Инициализирует — : DataHash(InDataHash, InCount)
25 Вызывает checkf(InCount == HashSize, TEXT("Invalid hash data."))
```

<a id="sym-380313"></a>

## FNiagaraCompileHash::operator ==

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 28 · function

```
bool FNiagaraCompileHash::operator ==(const FNiagaraCompileHash & Other) const
```

Результат определяет оператор == для левого операнда DataHash и правого операнда Other.DataHash.

AST · строки 28–28

```
28 Возвращает DataHash == Other.DataHash
```

<a id="sym-380314"></a>

## FNiagaraCompileHash::operator !=

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 29 · function

```
bool FNiagaraCompileHash::operator !=(const FNiagaraCompileHash & Other) const
```

Результат определяет оператор != для левого операнда DataHash и правого операнда Other.DataHash.

AST · строки 29–29

```
29 Возвращает DataHash != Other.DataHash
```

<a id="sym-380315"></a>

## FNiagaraCompileHash::operator ==

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 30 · prototype

```
bool FNiagaraCompileHash::operator ==(const FSHAHash & Other) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380291)

<a id="sym-380316"></a>

## FNiagaraCompileHash::operator !=

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 31 · function

```
bool FNiagaraCompileHash::operator !=(const FSHAHash & Other) const
```

AST · строки 31–31

```
31 Возвращает !operator==(Other)
```

<a id="sym-380317"></a>

## FNiagaraCompileHash::ToSHAHash

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 33 · prototype

```
bool FNiagaraCompileHash::ToSHAHash(FSHAHash & OutHash) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380292)

<a id="sym-380318"></a>

## FNiagaraCompileHash::IsValid

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 35 · prototype

```
bool FNiagaraCompileHash::IsValid() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380293)

<a id="sym-380319"></a>

## FNiagaraCompileHash::GetTypeHash

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 37 · prototype

```
uint32 FNiagaraCompileHash::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380294)

<a id="sym-380320"></a>

## FNiagaraCompileHash::GetData

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 39 · prototype

```
const uint8 * FNiagaraCompileHash::GetData() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380295)

<a id="sym-380321"></a>

## FNiagaraCompileHash::AppendString

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 41 · prototype

```
void FNiagaraCompileHash::AppendString(FString & Out) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380296)

<a id="sym-380322"></a>

## FNiagaraCompileHash::ToString

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 43 · function

```
FString FNiagaraCompileHash::ToString() const
```

AST · строки 43–48

```
45 Объявляет — FString Out;
46 Вызывает AppendString(Out)
47 Возвращает Out
```

<a id="sym-380323"></a>

## operator <

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 54 · function

```
bool operator <(const FNiagaraCompileHash & Lhs,const FNiagaraCompileHash & Rhs)
```

AST · строки 54–62

```
56 Если (int32 NumDiff = Lhs.DataHash.Num() - Rhs.DataHash.Num())
58   Возвращает NumDiff < 0
61 Возвращает FMemory::Memcmp(Lhs.DataHash.GetData(), Rhs.DataHash.GetData(), Lhs.DataHash.Num()) < 0
```

<a id="sym-380324"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 69 · function

```
uint32 GetTypeHash(const FNiagaraCompileHash & Hash)
```

Возвращает результат Hash.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Hash.GetTypeHash()
```

<a id="sym-380325"></a>

## operator ==

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 74 · function

```
bool operator ==(const FSHAHash & Lhs,const FNiagaraCompileHash & Rhs)
```

AST с фрагментами · строки 74–77

```
76 Возвращает Rhs.operator==(Lhs)
```

<a id="sym-380326"></a>

## operator !=

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCompileHash.h, строка 78 · function

```
bool operator !=(const FSHAHash & Lhs,const FNiagaraCompileHash & Rhs)
```

AST · строки 78–81

```
80 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-380327"></a>

## FNiagaraVariableCommonReference::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCore.h, строка 41 · prototype

```
FNiagaraVariableCommonReference::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-380328"></a>

## FNiagaraVariableCommonReference::Serialize

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCore.h, строка 49 · prototype

```
bool FNiagaraVariableCommonReference::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0381.md#sym-380302)

<a id="sym-380329"></a>

## FNiagaraVariableCommonReference::operator ==

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCore.h, строка 52 · function

```
bool FNiagaraVariableCommonReference::operator ==(const FNiagaraVariableCommonReference & Other) const
```

AST · строки 52–55

```
54 Возвращает Name == Other.Name && UnderlyingType == Other.UnderlyingType
```

<a id="sym-380330"></a>

## operator <<

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCore.h, строка 66 · function

```
bool operator <<(FArchive & Ar,FNiagaraVariableCommonReference & VariableReference)
```

Возвращает результат VariableReference.Serialize с аргументами Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает VariableReference.Serialize(Ar)
```

<a id="sym-380331"></a>

## FNiagaraCustomVersion::GetLatestScriptCompileVersion

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCustomVersion.h, строка 230 · prototype

```
FGuid FNiagaraCustomVersion::GetLatestScriptCompileVersion()
```

[Разбор связанной реализации](symbols-0381.md#sym-380303)

Комментарий исходника

```
This value represents the compiler version. It does not provide "backward" compatibility since it is a GUID. It is
meant to capture the state of the translator/VM compiler structure and force a flush of any files in the DDC. Since it is 
a GUID, we don't need to worry about multiple people editing the translator having conflicting files in the shared DDC as 
there should never be any collisions.
```

<a id="sym-380332"></a>

## FNiagaraCustomVersion::FNiagaraCustomVersion

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraCustomVersion.h, строка 236 · function

```
FNiagaraCustomVersion::FNiagaraCustomVersion()
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-380333"></a>

## UNiagaraDataInterfaceBase::BuildShaderParameters

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraDataInterfaceBase.h, строка 67 · function

```
void UNiagaraDataInterfaceBase::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-380334"></a>

## UNiagaraDataInterfaceBase::CreateShaderStorage

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraDataInterfaceBase.h, строка 73 · function

```
FNiagaraDataInterfaceParametersCS * UNiagaraDataInterfaceBase::CreateShaderStorage(const FNiagaraDataInterfaceGPUParamInfo & ParameterInfo,const FShaderParameterMap & ParameterMap) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 73–73

```
73 Возвращает nullptr
```

<a id="sym-380335"></a>

## UNiagaraDataInterfaceBase::GetShaderStorageType

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraDataInterfaceBase.h, строка 78 · function

```
const FTypeLayoutDesc * UNiagaraDataInterfaceBase::GetShaderStorageType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 78–78

```
78 Возвращает nullptr
```

<a id="sym-380336"></a>

## UNiagaraDataInterfaceBase::HasInternalAttributeReads

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraDataInterfaceBase.h, строка 81 · function

```
bool UNiagaraDataInterfaceBase::HasInternalAttributeReads(const UNiagaraEmitter * OwnerEmitter,const UNiagaraEmitter * Provider) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-380337"></a>

## UNiagaraMergeable::UNiagaraMergeable

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraMergeable.h, строка 15 · prototype

```
UNiagaraMergeable::UNiagaraMergeable()
```

[Разбор связанной реализации](symbols-0381.md#sym-380304)

<a id="sym-380338"></a>

## UNiagaraMergeable::Equals

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraMergeable.h, строка 18 · prototype

```
bool UNiagaraMergeable::Equals(const UNiagaraMergeable * Other)
```

[Разбор связанной реализации](symbols-0381.md#sym-380305)

<a id="sym-380339"></a>

## UNiagaraMergeable::GetMergeId

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraMergeable.h, строка 20 · prototype

```
FGuid UNiagaraMergeable::GetMergeId() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380306)

<a id="sym-380340"></a>

## UNiagaraMergeable::StaticDuplicateWithNewMergeIdInternal

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraMergeable.h, строка 23 · prototype

```
UNiagaraMergeable * UNiagaraMergeable::StaticDuplicateWithNewMergeIdInternal(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380307)

<a id="sym-380341"></a>

## UNiagaraNotifyOnChanged::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraNotifyOnChanged.h, строка 15 · prototype

```
UNiagaraNotifyOnChanged::DECLARE_MULTICAST_DELEGATE(FOnChanged)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-380342"></a>

## UNiagaraNotifyOnChanged::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraNotifyOnChanged.h, строка 18 · prototype

```
void UNiagaraNotifyOnChanged::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0381.md#sym-380308)

<a id="sym-380343"></a>

## UNiagaraNotifyOnChanged::OnChanged

Plugins/FX/Niagara/Source/NiagaraCore/Public/NiagaraNotifyOnChanged.h, строка 19 · prototype

```
FOnChanged & UNiagaraNotifyOnChanged::OnChanged()
```

[Разбор связанной реализации](symbols-0381.md#sym-380309)

<a id="sym-380344"></a>

## FNiagaraEmitterAssetBuilder::FNiagaraEmitterAssetBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/AssetBuildUtilities/NiagaraAssetBuilder.h, строка 16 · function

```
FNiagaraEmitterAssetBuilder::FNiagaraEmitterAssetBuilder(const FString & InPackagePath,const FString & InAssetName)
```

AST · строки 16–17

```
17 Инициализирует — : PackagePath(InPackagePath), AssetName(InAssetName)
17 Пустое тело функции.
```

<a id="sym-380345"></a>

## FNiagaraEmitterAssetBuilder::WithEmitterToCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/AssetBuildUtilities/NiagaraAssetBuilder.h, строка 26 · prototype

```
FNiagaraEmitterAssetBuilder & FNiagaraEmitterAssetBuilder::WithEmitterToCopy(UNiagaraEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0381.md#sym-380515)

Комментарий исходника

```
Provide an Emitter as the source.

@param Emitter - NiagaraEmitter to be as the base for the new Emitter

@return reference to this
```

<a id="sym-380346"></a>

## FNiagaraEmitterAssetBuilder::BuildEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/AssetBuildUtilities/NiagaraAssetBuilder.h, строка 37 · prototype

```
UNiagaraEmitter * FNiagaraEmitterAssetBuilder::BuildEmitter(FString & OutError)
```

[Разбор связанной реализации](symbols-0381.md#sym-380516)

Комментарий исходника

```
Build the NiagaraEmitter.

@param OutError - String for any errors during creation

@return the newly created NiagaraEmitter

@note Copied over from `UNiagaraEmitterFactoryNew` to mimic asset creation as close as possible
```

<a id="sym-380347"></a>

## FNiagaraSystemAssetBuilder::FNiagaraSystemAssetBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/AssetBuildUtilities/NiagaraAssetBuilder.h, строка 54 · function

```
FNiagaraSystemAssetBuilder::FNiagaraSystemAssetBuilder(const FString & InPackagePath,const FString & InAssetName)
```

AST · строки 54–55

```
55 Инициализирует — : PackagePath(InPackagePath), AssetName(InAssetName)
55 Пустое тело функции.
```

<a id="sym-380348"></a>

## FNiagaraSystemAssetBuilder::WithSystemToCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/AssetBuildUtilities/NiagaraAssetBuilder.h, строка 64 · prototype

```
FNiagaraSystemAssetBuilder & FNiagaraSystemAssetBuilder::WithSystemToCopy(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0381.md#sym-380518)

Комментарий исходника

```
Provide a System as the source.

@param System - NiagaraSystem to be as the base for the new System

@return reference to this
```

<a id="sym-380349"></a>

## FNiagaraSystemAssetBuilder::WithEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/AssetBuildUtilities/NiagaraAssetBuilder.h, строка 73 · prototype

```
FNiagaraSystemAssetBuilder & FNiagaraSystemAssetBuilder::WithEmitter(FVersionedNiagaraEmitter && Emitter)
```

[Разбор связанной реализации](symbols-0381.md#sym-380519)

Комментарий исходника

```
Add an Emitter to the new System.

@param Emitter - NiagaraEmitter to be added

@return reference to this
```

<a id="sym-380350"></a>

## FNiagaraSystemAssetBuilder::BuildSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/AssetBuildUtilities/NiagaraAssetBuilder.h, строка 84 · prototype

```
UNiagaraSystem * FNiagaraSystemAssetBuilder::BuildSystem(FString & OutError)
```

[Разбор связанной реализации](symbols-0381.md#sym-380520)

Комментарий исходника

```
Build the NiagaraSystem.

@param OutError - String for any errors during creation

@return the newly created NiagaraSystem

@note Copied over from `UNiagaraSystemFactoryNew` to mimic asset creation as close as possible
```

<a id="sym-380351"></a>

## NiagaraParameterBindingCustomizationBasePrivate::FBindingAction::FBindingAction

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 36 · function

```
NiagaraParameterBindingCustomizationBasePrivate::FBindingAction::FBindingAction()
```

AST · строки 36–36

```
36 Инициализирует — : FEdGraphSchemaAction(FText(), FText(), FText(), 0)
36 Пустое тело функции.
```

<a id="sym-380352"></a>

## NiagaraParameterBindingCustomizationBasePrivate::FBindingAction::FBindingAction

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 37 · function

```
NiagaraParameterBindingCustomizationBasePrivate::FBindingAction::FBindingAction(FText InName,FText InTooltip)
```

AST · строки 37–37

```
37 Инициализирует — : FEdGraphSchemaAction(FText(), InName, InTooltip, 0)
37 Пустое тело функции.
```

<a id="sym-380353"></a>

## NiagaraParameterBindingCustomizationBasePrivate::FBindingAction::MakeNone

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 39 · function

```
TSharedRef<FBindingAction> NiagaraParameterBindingCustomizationBasePrivate::FBindingAction::MakeNone()
```

AST · строки 39–47

```
41 Объявляет — TSharedRef<FBindingAction> Action = MakeShared<FBindingAction>( LOCTEXT("None", "None"), LOCTEXT("NoneTooltip", "Not bound to any parameter.") );
45 Записывает в Action->Grouping значение 1
46 Возвращает Action
```

<a id="sym-380354"></a>

## NiagaraParameterBindingCustomizationBasePrivate::FBindingAction::MakeConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 49 · function

```
TSharedRef<FBindingAction> NiagaraParameterBindingCustomizationBasePrivate::FBindingAction::MakeConstant(const FNiagaraTypeDefinition & TypeDef,TConstArrayView<uint8> ValueData)
```

AST · строки 49–57

```
51 Объявляет — TSharedRef<FBindingAction> Action = MakeShared<FBindingAction>( FText::Format(LOCTEXT("ConstantFormat", "Constant Value \"{0}\""), FText::FromString(TypeDef.ToString(ValueData.GetData()))), LOCTEXT("ConstantTooltip", "Use user defined constant value, not bound to any parameter.") );
55 Записывает в Action->Grouping значение 1
56 Возвращает Action
```

<a id="sym-380355"></a>

## NiagaraParameterBindingCustomizationBasePrivate::FBindingAction::MakeBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 59 · function

```
TSharedRef<FBindingAction> NiagaraParameterBindingCustomizationBasePrivate::FBindingAction::MakeBinding(FName InVariableName,FInstancedStruct InValueStruct)
```

AST · строки 59–70

```
61 Объявляет — FText DisplayName = FText::FromName(InVariableName);
62 Объявляет — TSharedRef<FBindingAction> Action = MakeShared<FBindingAction>( DisplayName, FText::Format(LOCTEXT("VariableBindActionTooltip", "Bind to variable \"{0}\""), DisplayName) );
66 Записывает в Action->Grouping значение 0
67 Записывает в Action->VariableName значение InVariableName
68 Записывает в Action->ValueStruct значение MoveTemp(InValueStruct)
69 Возвращает Action
```

<a id="sym-380356"></a>

## NiagaraParameterBindingCustomizationBasePrivate::JoinTypeArray

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 76 · function

```
FText NiagaraParameterBindingCustomizationBasePrivate::JoinTypeArray(FText Delim,TConstArrayView<UClass * > TypeArray)
```

AST · строки 76–84

```
78 Объявляет — TArray<FText> TypeNamesText;
79 Перебор — for (UClass* Class : TypeArray)
81   Вызывает TypeNamesText.Add(Class->GetDisplayNameText())
83 Возвращает FText::Join(Delim, TypeNamesText)
```

<a id="sym-380357"></a>

## NiagaraParameterBindingCustomizationBasePrivate::JoinTypeArray

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 86 · function

```
FText NiagaraParameterBindingCustomizationBasePrivate::JoinTypeArray(FText Delim,TConstArrayView<FNiagaraTypeDefinition> TypeArray)
```

AST · строки 86–94

```
88 Объявляет — TArray<FText> TypeNamesText;
89 Перебор — for (const FNiagaraTypeDefinition& TypeDef : TypeArray)
91   Вызывает TypeNamesText.Add(TypeDef.GetNameText())
93 Возвращает FText::Join(Delim, TypeNamesText)
```

<a id="sym-380358"></a>

## NiagaraParameterBindingCustomizationBasePrivate::BuildTypesText

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 97 · function

```
void NiagaraParameterBindingCustomizationBasePrivate::BuildTypesText(FText & InOutString,FText TypesDescription,TArrayType TypeArray)
```

AST · строки 97–115

```
99 Если (TypeArray.Num() == 0)
101   Завершает вызов без значения
104 Записывает в InOutString значение FText::Join( FText::GetEmpty(), TArray<FText>( { InOutString, LOCTEXT("NewLine", "\n"), TypesDescription, JoinTypeArray(LOCTEXT("CommaSpace", ", "), TypeArray) } ) )
```

<a id="sym-380359"></a>

## NiagaraParameterBindingCustomizationBasePrivate::GetAllowedBindingTypesText

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 117 · function

```
FText NiagaraParameterBindingCustomizationBasePrivate::GetAllowedBindingTypesText(const FNiagaraParameterBindingAdapter * ParameterBinding)
```

AST · строки 117–141

```
119 Объявляет — FText BoundTypes;
120 Вызывает BuildTypesText( BoundTypes, LOCTEXT("BindingTooltip_DIFormat", "Data Interface Types: "), ParameterBinding->GetAllowedDataInterfaces() )
125 Вызывает BuildTypesText( BoundTypes, LOCTEXT("BindingTooltip_ObjectFormat", "Object Types: "), ParameterBinding->GetAllowedObjects() )
130 Вызывает BuildTypesText( BoundTypes, LOCTEXT("BindingTooltip_InterfacesFormat", "Interface Types: "), ParameterBinding->GetAllowedInterfaces() )
135 Вызывает BuildTypesText( BoundTypes, LOCTEXT("BindingTooltip_AttributesFormat", "Attribute Types: "), ParameterBinding->GetAllowedTypeDefinitions() )
140 Возвращает BoundTypes
```

<a id="sym-380360"></a>

## NiagaraParameterBindingCustomizationBasePrivate::CanBindToType

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 143 · function

```
bool NiagaraParameterBindingCustomizationBasePrivate::CanBindToType(const FNiagaraParameterBindingAdapter * ParameterBinding,const FNiagaraTypeDefinition & TypeDefinition)
```

AST · строки 143–191

```
145 Если (ParameterBinding->GetAllowedTypeDefinitions().Contains(TypeDefinition))
147   Возвращает true
150 Если (TypeDefinition.IsStatic() && ParameterBinding->AllowStaticVariables())
152   Если (ParameterBinding->GetAllowedTypeDefinitions().Contains(TypeDefinition.RemoveStaticDef()))
154     Возвращает true
158 Если (UClass* TypeClass = TypeDefinition.GetClass())
160   Если (TypeClass->IsChildOf(UNiagaraDataInterface::StaticClass()))
162     Перебор — for (UClass* AllowedClass : ParameterBinding->GetAllowedDataInterfaces())
164       Если (AllowedClass && TypeClass->IsChildOf(AllowedClass))
166         Возвращает true
170     Перебор — for (UClass* AllowedInterface : ParameterBinding->GetAllowedInterfaces())
172       Если (AllowedInterface && TypeClass->ImplementsInterface(AllowedInterface))
174         Возвращает true
178   Иначе
180     Перебор — for (UClass* AllowedClass : ParameterBinding->GetAllowedObjects())
182       Если (AllowedClass && TypeClass->IsChildOf(AllowedClass))
184         Возвращает true
190 Возвращает false
```

<a id="sym-380361"></a>

## NiagaraParameterBindingCustomizationBasePrivate::CanBindToNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 193 · function

```
bool NiagaraParameterBindingCustomizationBasePrivate::CanBindToNamespace(const FNiagaraParameterBindingAdapter * ParameterBinding,const FNiagaraVariableBase & InAliasedVariable)
```

AST · строки 193–212

```
195 Если (InAliasedVariable.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString))
197   Возвращает ParameterBinding->AllowParticleParameters()
199 Иначе
199   Если (InAliasedVariable.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString))
201     Возвращает ParameterBinding->AllowEmitterParameters()
203   Иначе
203     Если (InAliasedVariable.IsInNameSpace(FNiagaraConstants::SystemNamespaceString))
205       Возвращает ParameterBinding->AllowSystemParameters()
207     Иначе
207       Если (InAliasedVariable.IsInNameSpace(FNiagaraConstants::UserNamespaceString))
209         Возвращает ParameterBinding->AllowUserParameters()
211 Возвращает false
```

<a id="sym-380362"></a>

## FNiagaraParameterBindingAdapterCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 215 · function

```
void FNiagaraParameterBindingAdapterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 215–356

```
217 Записывает в PropertyHandle значение InPropertyHandle
218 Вызывает EmitterWeakPtr.Reset()
219 Вызывает SystemWeakPtr.Reset()
222 Объявляет — UObject* OwnerObject = nullptr;
224 Объявляет — TArray<UObject*> OuterObjects;
225 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
226 Записывает в OwnerObject значение OuterObjects.Num() == 1 ? OuterObjects[0] : nullptr
227 Если (OwnerObject == nullptr)
229   Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.f) [ SNew(STextBlock) .Text(FText::FromString(FName::NameToDisplayString(CastField<FStructProperty>(PropertyHandle->GetProperty())->Struct->GetName(), false))) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
242   Завершает вызов без значения
246 Записывает в ParameterBindingAdapter значение AdapterCreator(PropertyHandle->GetValueBaseAddress((uint8*)OwnerObject))
247 Вызывает PropertyHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateLambda([]() { }))
248 Вызывает PropertyHandle->MarkResetToDefaultCustomized(true)
250 Записывает в OwnerWeakPtr значение OwnerObject
251 Записывает в EmitterWeakPtr значение OwnerObject->GetTypedOuter<UNiagaraEmitter>()
252 Записывает в SystemWeakPtr значение OwnerObject->GetTypedOuter<UNiagaraSystem>()
254 Объявляет — TSharedPtr<SHorizontalBox> ParameterPanel = SNew(SHorizontalBox);
257 Объявляет — FNiagaraParameterBindingAdapter* ParameterBinding = GetParameterBindingAdapter();
258 Если (ParameterBinding && ParameterBinding->AllowConstantValue())
261   Объявляет — const FNiagaraTypeDefinition ConstantValueTypeDef = ParameterBinding->GetConstantTypeDef();
262   Объявляет — TConstArrayView<uint8> ConstantValue = ParameterBinding->GetConstantValue();
263   Записывает в ConstantValueStructOnScope значение MakeShared<FStructOnScope>(ConstantValueTypeDef.GetStruct())
264   Вызывает FMemory::Memcpy(ConstantValueStructOnScope->GetStructMemory(), ConstantValue.GetData(), ConstantValue.Num())
267   Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
268   Объявляет — TSharedPtr<INiagaraEditorTypeUtilities, ESPMode::ThreadSafe> TypeEditorUtilities = NiagaraEditorModule.GetTypeUtilities(ConstantValueTypeDef);
269   Если (TypeEditorUtilities.IsValid())
271     Объявляет — FNiagaraInputParameterCustomization CustomizationOptions;
272     Записывает в CustomizationOptions.bBroadcastValueChangesOnCommitOnly значение true
273     Записывает в ConstantValueParameterEditor значение TypeEditorUtilities->CreateParameterEditor(ConstantValueTypeDef, EUnit::Unspecified, CustomizationOptions)
274     Вызывает ConstantValueParameterEditor->UpdateInternalValueFromStruct(ConstantValueStructOnScope.ToSharedRef())
275     Вызывает ConstantValueParameterEditor->SetOnValueChanged(SNiagaraParameterEditor::FOnValueChange::CreateSP(this, &FNiagaraParameterBindingAdapterCustomization::OnConstantValueChanged))
277     Операция — ParameterPanel->AddSlot() [ SNew(SBox) .HAlign(ConstantValueParameterEditor->GetHorizontalAlignment()) .VAlign(ConstantValueParameterEditor->GetVerticalAlignment()) .IsEnabled(this, &FNiagaraParameterBindingAdapterCustomization::IsConstantEnabled) .Visibility(this, &FNiagaraParameterBindingAdapterCustomization::IsConstantVisibile) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ ConstantValueParameterEditor.ToSharedRef() ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &FNiagaraParameterBindingAdapterCustomization::OnGetMenuContent) .ContentPadding(2) .MenuPlacement(MenuPlacement_BelowRightAnchor) .ToolTipText(this, &FNiagaraParameterBindingAdapterCustomization::GetTooltipText) ] ] ]
306 Операция — ParameterPanel->AddSlot() .AutoWidth() [ SNew(SComboButton) .ContentPadding(2) .IsEnabled(this, &FNiagaraParameterBindingAdapterCustomization::IsBindingEnabled) .Visibility(this, &FNiagaraParameterBindingAdapterCustomization::IsBindingVisibile) .OnGetMenuContent(this, &FNiagaraParameterBindingAdapterCustomization::OnGetMenuContent) .ButtonContent() [ SNew(SNiagaraParameterName) .ParameterName(this, &FNiagaraParameterBindingAdapterCustomization::GetBoundParameterName) .IsReadOnly(true) .ToolTipText(this, &FNiagaraParameterBindingAdapterCustomization::GetTooltipText) ] ]
323 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ParameterPanel.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ResetToDefaultToolTip", "Reset to Default")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .Visibility(this, &FNiagaraParameterBindingAdapterCustomization::IsResetToDefaultsVisible) .OnClicked(this, &FNiagaraParameterBindingAdapterCustomization::OnResetToDefaultsClicked) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-380363"></a>

## FNiagaraParameterBindingAdapterCustomization::CustomizeHeader::__anon575d2e0f0102

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 247 · function

```
FNiagaraParameterBindingAdapterCustomization::CustomizeHeader::__anon575d2e0f0102()
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — []
247 Пустое тело функции.
```

<a id="sym-380364"></a>

## FNiagaraParameterBindingAdapterCustomization::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 358 · function

```
bool FNiagaraParameterBindingAdapterCustomization::IsValid() const
```

Возвращает результат OwnerWeakPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает OwnerWeakPtr.IsValid()
```

<a id="sym-380365"></a>

## FNiagaraParameterBindingAdapterCustomization::GetParameterBindingAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 363 · function

```
FNiagaraParameterBindingAdapter * FNiagaraParameterBindingAdapterCustomization::GetParameterBindingAdapter() const
```

AST · строки 363–366

```
365 Возвращает IsValid() ? ParameterBindingAdapter.Get() : nullptr
```

<a id="sym-380366"></a>

## FNiagaraParameterBindingAdapterCustomization::IsBindingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 368 · function

```
bool FNiagaraParameterBindingAdapterCustomization::IsBindingEnabled() const
```

AST · строки 368–372

```
370 Объявляет — const FNiagaraParameterBindingAdapter* ParameterBinding = GetParameterBindingAdapter();
371 Возвращает ParameterBinding && ParameterBinding->IsSetToParameter()
```

<a id="sym-380367"></a>

## FNiagaraParameterBindingAdapterCustomization::IsConstantEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 374 · function

```
bool FNiagaraParameterBindingAdapterCustomization::IsConstantEnabled() const
```

AST · строки 374–378

```
376 Объявляет — const FNiagaraParameterBindingAdapter* ParameterBinding = GetParameterBindingAdapter();
377 Возвращает ParameterBinding && ParameterBinding->IsSetToConstant()
```

<a id="sym-380368"></a>

## FNiagaraParameterBindingAdapterCustomization::IsBindingVisibile

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 380 · function

```
EVisibility FNiagaraParameterBindingAdapterCustomization::IsBindingVisibile() const
```

AST · строки 380–383

```
382 Возвращает IsBindingEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-380369"></a>

## FNiagaraParameterBindingAdapterCustomization::IsConstantVisibile

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 385 · function

```
EVisibility FNiagaraParameterBindingAdapterCustomization::IsConstantVisibile() const
```

AST · строки 385–388

```
387 Возвращает IsConstantEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-380370"></a>

## FNiagaraParameterBindingAdapterCustomization::GetBoundParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 390 · function

```
FName FNiagaraParameterBindingAdapterCustomization::GetBoundParameterName() const
```

AST · строки 390–394

```
392 Объявляет — const FNiagaraParameterBindingAdapter* ParameterBinding = GetParameterBindingAdapter();
393 Возвращает ParameterBinding ? ParameterBinding->GetBoundParameter().GetName() : FName()
```

<a id="sym-380371"></a>

## FNiagaraParameterBindingAdapterCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 396 · function

```
FText FNiagaraParameterBindingAdapterCustomization::GetTooltipText() const
```

AST · строки 396–434

```
398 Если ( const FNiagaraParameterBindingAdapter* ParameterBinding = GetParameterBindingAdapter() )
400   Объявляет — TArray<FText> TooltipTexts;
401   Если (ParameterBinding->IsSetToConstant())
403     Объявляет — const FNiagaraTypeDefinition ConstantType = ParameterBinding->GetConstantTypeDef();
404     Вызывает TooltipTexts.Add( FText::Format( LOCTEXT("BindingTooltip_BoundConstant", "Bound to constant value \"{0}\" type \"{1}\""), FText::FromString(ConstantType.ToString(ParameterBinding->GetConstantValue().GetData())), FText::FromString(ConstantType.GetName()) ) )
412   Иначе
414     Объявляет — const FNiagaraVariableBase& BoundParameter = ParameterBinding->GetBoundParameter();
415     Если (BoundParameter.GetName().IsNone() == false)
417       Вызывает TooltipTexts.Add( FText::Format(LOCTEXT("BindingTooltip_BoundParameter", "Bound to parameter \"{0}\" type \"{1}\""), FText::FromName(BoundParameter.GetName()), FText::FromString(BoundParameter.GetType().GetName()) ) )
424     Иначе
426       Вызывает TooltipTexts.Add(LOCTEXT("BindingTooltip_UnboundParameter", "Not bound to any parameter."))
430   Вызывает TooltipTexts.Add(NiagaraParameterBindingCustomizationBasePrivate::GetAllowedBindingTypesText(ParameterBinding))
431   Возвращает FText::Join(LOCTEXT("NewLine", "\n"), TooltipTexts)
433 Возвращает LOCTEXT("BindingTooltip_Invalid", "Binding is invalid")
```

<a id="sym-380372"></a>

## FNiagaraParameterBindingAdapterCustomization::OnConstantValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 436 · function

```
void FNiagaraParameterBindingAdapterCustomization::OnConstantValueChanged() const
```

AST · строки 436–459

```
438 Объявляет — const FNiagaraParameterBindingAdapter* ParameterBinding = GetParameterBindingAdapter();
439 Если (ParameterBinding == nullptr || !PropertyHandle.IsValid())
441   Завершает вызов без значения
444 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeParameterValue", " Change Parameter Value"));
446 Объявляет — TArray<UObject*> Objects;
447 Вызывает PropertyHandle->GetOuterObjects(Objects)
448 Перебор — for (UObject* Obj : Objects)
450   Вызывает Obj->Modify()
452 Вызывает PropertyHandle->NotifyPreChange()
454 Вызывает ConstantValueParameterEditor->UpdateStructFromInternalValue(ConstantValueStructOnScope.ToSharedRef())
455 Вызывает ParameterBinding->SetConstantValue(MakeArrayView(ConstantValueStructOnScope->GetStructMemory(), ConstantValueStructOnScope->GetStruct()->GetStructureSize()))
457 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
458 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-380373"></a>

## FNiagaraParameterBindingAdapterCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 461 · function

```
TSharedRef<SWidget> FNiagaraParameterBindingAdapterCustomization::OnGetMenuContent() const
```

AST · строки 461–477

```
463 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) [ SNew(SGraphActionMenu) .OnActionSelected(this, &FNiagaraParameterBindingAdapterCustomization::OnActionSelected) .OnCreateWidgetForAction(this, &FNiagaraParameterBindingAdapterCustomization::OnCreateWidgetForAction) .OnCollectAllActions(this, &FNiagaraParameterBindingAdapterCustomization::CollectAllActions) .AutoExpandActionMenu(false) .ShowFilterTextBox(true) ] ]
```

<a id="sym-380374"></a>

## FNiagaraParameterBindingAdapterCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 479 · function

```
void FNiagaraParameterBindingAdapterCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions) const
```

AST · строки 479–584

```
481 Объявляет — using namespace NiagaraParameterBindingCustomizationBasePrivate;
484 Объявляет — const FNiagaraParameterBindingAdapter* ParameterBinding = GetParameterBindingAdapter();
485 Если (ParameterBinding && ParameterBinding->AllowConstantValue())
487   Вызывает OutAllActions.AddAction(FBindingAction::MakeConstant(ParameterBinding->GetConstantTypeDef(), ParameterBinding->GetConstantValue()))
489 Иначе
491   Вызывает OutAllActions.AddAction(FBindingAction::MakeNone())
495 Объявляет — UNiagaraSystem* NiagaraSystem = SystemWeakPtr.Get();
496 Объявляет — UNiagaraEmitter* NiagaraEmitter = EmitterWeakPtr.Get();
497 Если (ParameterBinding == nullptr || NiagaraSystem == nullptr)
499   Завершает вызов без значения
502 Объявляет — TArray<FNiagaraParameterMapHistory, TInlineAllocator<2>> Histories;
503 Если (UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(NiagaraSystem->GetSystemUpdateScript()->GetLatestSource()))
505   Вызывает Histories.Append(UNiagaraNodeParameterMapBase::GetParameterMaps(Source->NodeGraph))
508 Если (NiagaraEmitter)
511   Если (UObject* Owner = OwnerWeakPtr.Get())
513     Если (UNiagaraSimulationStageBase* SimulationStage = Cast<UNiagaraSimulationStageBase>(Owner))
515       Если (UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(SimulationStage->GetEmitterData()->GraphSource))
517         Вызывает Histories.Append(UNiagaraNodeParameterMapBase::GetParameterMaps(Source->NodeGraph))
520     Иначе
520       Если (UNiagaraRendererProperties* RendererProperties = Cast<UNiagaraRendererProperties>(Owner))
522         Если (UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(RendererProperties->GetEmitterData()->GraphSource))
524           Вызывает Histories.Append(UNiagaraNodeParameterMapBase::GetParameterMaps(Source->NodeGraph))
530 Объявляет — TArray<FNiagaraVariable> VisitedVariables;
531 Объявляет — TArray<TPair<FName, FInstancedStruct>> AllBindings;
533 Объявляет — const FStringView OwnerEmitterName = NiagaraEmitter ? NiagaraEmitter->GetUniqueEmitterName() : FStringView();
534 Перебор — for (const FNiagaraParameterMapHistory& History : Histories)
536   Перебор — for (const FNiagaraVariable& ResolvedVariable : History.Variables)
538     Объявляет — FNiagaraVariable AliasedVariable = ResolvedVariable;
539     Вызывает AliasedVariable.ReplaceRootNamespace(OwnerEmitterName, FNiagaraConstants::EmitterNamespaceString)
541     Если (VisitedVariables.Contains(AliasedVariable))
543       Переходит к следующей итерации — continue;
545     Вызывает VisitedVariables.Add(AliasedVariable)
548     Если (CanBindToType(ParameterBinding, AliasedVariable.GetType()) == false )
550       Переходит к следующей итерации — continue;
553     Если (CanBindToNamespace(ParameterBinding, AliasedVariable) == false)
555       Переходит к следующей итерации — continue;
559     Вызывает ParameterBinding->CollectBindings(AliasedVariable, ResolvedVariable, AllBindings)
563 Перебор — for (const FNiagaraVariableBase& Variable : NiagaraSystem->GetExposedParameters().ReadParameterVariables())
565   Если (VisitedVariables.Contains(Variable))
567     Переходит к следующей итерации — continue;
569   Вызывает VisitedVariables.Add(Variable)
571   Если (CanBindToType(ParameterBinding, Variable.GetType()) == false)
573     Переходит к следующей итерации — continue;
576   Вызывает ParameterBinding->CollectBindings(Variable, Variable, AllBindings)
580 Перебор — for (const TPair<FName, FInstancedStruct>& Binding : AllBindings)
582   Вызывает OutAllActions.AddAction(FBindingAction::MakeBinding(Binding.Key, Binding.Value))
```

<a id="sym-380375"></a>

## FNiagaraParameterBindingAdapterCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 586 · function

```
TSharedRef<SWidget> FNiagaraParameterBindingAdapterCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData) const
```

AST · строки 586–618

```
588 Объявляет — using namespace NiagaraParameterBindingCustomizationBasePrivate;
590 Объявляет — const FBindingAction* BindingAction = static_cast<const FBindingAction*>(InCreateData->Action.Get());
591 Вызывает check(BindingAction)
593 Если (BindingAction->VariableName.IsNone() == false)
595   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SNiagaraParameterName) .ParameterName(BindingAction->VariableName) .IsReadOnly(true) .ToolTipText(InCreateData->Action->GetTooltipDescription()) ]
606 Иначе
608   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(InCreateData->Action->GetMenuDescription()) .ToolTipText(InCreateData->Action->GetTooltipDescription()) ]
```

<a id="sym-380376"></a>

## FNiagaraParameterBindingAdapterCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 620 · function

```
void FNiagaraParameterBindingAdapterCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType) const
```

AST · строки 620–654

```
622 Объявляет — using namespace NiagaraParameterBindingCustomizationBasePrivate;
624 Объявляет — FNiagaraParameterBindingAdapter* ParameterBinding = GetParameterBindingAdapter();
625 Если (ParameterBinding == nullptr || !PropertyHandle.IsValid() || (InSelectionType != ESelectInfo::OnMouseClick && InSelectionType != ESelectInfo::OnKeyPress))
627   Завершает вызов без значения
630 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& EdAction : SelectedActions)
632   Если (EdAction.IsValid() == false)
634     Переходит к следующей итерации — continue;
637   Объявляет — FBindingAction* BindAction = static_cast<FBindingAction*>(EdAction.Get());
638   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeParameterBinding", " Change Parameter Binding to \"{0}\" "), BindAction->GetMenuDescription()));
639   Вызывает FSlateApplication::Get().DismissAllMenus()
641   Объявляет — TArray<UObject*> Objects;
642   Вызывает PropertyHandle->GetOuterObjects(Objects)
643   Перебор — for (UObject* Obj : Objects)
645     Вызывает Obj->Modify()
647   Вызывает PropertyHandle->NotifyPreChange()
649   Вызывает ParameterBinding->SetBoundParameter(BindAction->ValueStruct)
651   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
652   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-380377"></a>

## FNiagaraParameterBindingAdapterCustomization::IsResetToDefaultsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 656 · function

```
EVisibility FNiagaraParameterBindingAdapterCustomization::IsResetToDefaultsVisible() const
```

AST · строки 656–660

```
658 Объявляет — const FNiagaraParameterBindingAdapter* ParameterBinding = GetParameterBindingAdapter();
659 Возвращает ParameterBinding && ParameterBinding->IsSetToDefault() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-380378"></a>

## FNiagaraParameterBindingAdapterCustomization::OnResetToDefaultsClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.cpp, строка 662 · function

```
FReply FNiagaraParameterBindingAdapterCustomization::OnResetToDefaultsClicked()
```

AST · строки 662–680

```
664 Если (FNiagaraParameterBindingAdapter* ParameterBinding = GetParameterBindingAdapter())
666   Вызывает ParameterBinding->SetToDefault()
668   Если (ConstantValueStructOnScope.IsValid())
670     Объявляет — TConstArrayView<uint8> ConstantValue = ParameterBinding->GetConstantValue();
671     Вызывает FMemory::Memcpy(ConstantValueStructOnScope->GetStructMemory(), ConstantValue.GetData(), ConstantValue.Num())
672     Вызывает ConstantValueParameterEditor->UpdateInternalValueFromStruct(ConstantValueStructOnScope.ToSharedRef())
675   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
676   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
679 Возвращает FReply::Handled()
```

<a id="sym-380379"></a>

## FNiagaraParameterBindingAdapter::~FNiagaraParameterBindingAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 28 · prototype

```
FNiagaraParameterBindingAdapter::~FNiagaraParameterBindingAdapter()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-380380"></a>

## FNiagaraParameterBindingAdapter::IsSetToParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 30 · prototype

```
bool FNiagaraParameterBindingAdapter::IsSetToParameter() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380381"></a>

## FNiagaraParameterBindingAdapter::IsSetToConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 31 · function

```
bool FNiagaraParameterBindingAdapter::IsSetToConstant() const
```

AST · строки 31–31

```
31 Возвращает IsSetToParameter() == false
```

<a id="sym-380382"></a>

## FNiagaraParameterBindingAdapter::AllowConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 33 · prototype

```
bool FNiagaraParameterBindingAdapter::AllowConstantValue() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380383"></a>

## FNiagaraParameterBindingAdapter::GetConstantTypeDef

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 34 · prototype

```
FNiagaraTypeDefinition FNiagaraParameterBindingAdapter::GetConstantTypeDef() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380384"></a>

## FNiagaraParameterBindingAdapter::GetConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 35 · prototype

```
TConstArrayView<uint8> FNiagaraParameterBindingAdapter::GetConstantValue() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380385"></a>

## FNiagaraParameterBindingAdapter::SetConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 36 · prototype

```
void FNiagaraParameterBindingAdapter::SetConstantValue(TConstArrayView<uint8> Memory) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380386"></a>

## FNiagaraParameterBindingAdapter::GetBoundParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 38 · prototype

```
const FNiagaraVariableBase & FNiagaraParameterBindingAdapter::GetBoundParameter() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380387"></a>

## FNiagaraParameterBindingAdapter::SetBoundParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 39 · prototype

```
void FNiagaraParameterBindingAdapter::SetBoundParameter(const FInstancedStruct & Parameter)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380388"></a>

## FNiagaraParameterBindingAdapter::IsSetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 41 · prototype

```
bool FNiagaraParameterBindingAdapter::IsSetToDefault() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380389"></a>

## FNiagaraParameterBindingAdapter::SetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 42 · prototype

```
void FNiagaraParameterBindingAdapter::SetToDefault()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380390"></a>

## FNiagaraParameterBindingAdapter::CollectBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 44 · prototype

```
void FNiagaraParameterBindingAdapter::CollectBindings(const FNiagaraVariableBase & AliasedVariable,const FNiagaraVariableBase & ResolvedVariable,TArray<TPair<FName,FInstancedStruct>> & OutBindings) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380391"></a>

## FNiagaraParameterBindingAdapter::AllowUserParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 46 · function

```
bool FNiagaraParameterBindingAdapter::AllowUserParameters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-380392"></a>

## FNiagaraParameterBindingAdapter::AllowSystemParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 47 · function

```
bool FNiagaraParameterBindingAdapter::AllowSystemParameters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-380393"></a>

## FNiagaraParameterBindingAdapter::AllowEmitterParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 48 · function

```
bool FNiagaraParameterBindingAdapter::AllowEmitterParameters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-380394"></a>

## FNiagaraParameterBindingAdapter::AllowParticleParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 49 · function

```
bool FNiagaraParameterBindingAdapter::AllowParticleParameters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-380395"></a>

## FNiagaraParameterBindingAdapter::AllowStaticVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 50 · function

```
bool FNiagaraParameterBindingAdapter::AllowStaticVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-380396"></a>

## FNiagaraParameterBindingAdapter::GetAllowedDataInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 52 · function

```
TConstArrayView<UClass * > FNiagaraParameterBindingAdapter::GetAllowedDataInterfaces() const
```

AST · строки 52–52

```
52 Возвращает {}
```

<a id="sym-380397"></a>

## FNiagaraParameterBindingAdapter::GetAllowedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 53 · function

```
TConstArrayView<UClass * > FNiagaraParameterBindingAdapter::GetAllowedObjects() const
```

AST · строки 53–53

```
53 Возвращает {}
```

<a id="sym-380398"></a>

## FNiagaraParameterBindingAdapter::GetAllowedInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 54 · function

```
TConstArrayView<UClass * > FNiagaraParameterBindingAdapter::GetAllowedInterfaces() const
```

AST · строки 54–54

```
54 Возвращает {}
```

<a id="sym-380399"></a>

## FNiagaraParameterBindingAdapter::GetAllowedTypeDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 55 · function

```
TConstArrayView<FNiagaraTypeDefinition> FNiagaraParameterBindingAdapter::GetAllowedTypeDefinitions() const
```

AST · строки 55–55

```
55 Возвращает {}
```

<a id="sym-380400"></a>

## FNiagaraParameterBindingAdapterCustomization::FNiagaraParameterBindingAdapterCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 63 · function

```
FNiagaraParameterBindingAdapterCustomization::FNiagaraParameterBindingAdapterCustomization(FAdapterCreationFunction InAdapterCreator)
```

AST · строки 63–66

```
64 Инициализирует — : AdapterCreator(InAdapterCreator)
65 Пустое тело функции.
```

<a id="sym-380401"></a>

## FNiagaraParameterBindingAdapterCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 69 · prototype

```
void FNiagaraParameterBindingAdapterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0381.md#sym-380362)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-380402"></a>

## FNiagaraParameterBindingAdapterCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 70 · function

```
void FNiagaraParameterBindingAdapterCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-380403"></a>

## FNiagaraParameterBindingAdapterCustomization::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 74 · prototype

```
bool FNiagaraParameterBindingAdapterCustomization::IsValid() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380364)

<a id="sym-380404"></a>

## FNiagaraParameterBindingAdapterCustomization::GetParameterBindingAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 76 · prototype

```
FNiagaraParameterBindingAdapter * FNiagaraParameterBindingAdapterCustomization::GetParameterBindingAdapter() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380365)

<a id="sym-380405"></a>

## FNiagaraParameterBindingAdapterCustomization::IsBindingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 78 · prototype

```
bool FNiagaraParameterBindingAdapterCustomization::IsBindingEnabled() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380366)

<a id="sym-380406"></a>

## FNiagaraParameterBindingAdapterCustomization::IsConstantEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 79 · prototype

```
bool FNiagaraParameterBindingAdapterCustomization::IsConstantEnabled() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380367)

<a id="sym-380407"></a>

## FNiagaraParameterBindingAdapterCustomization::IsBindingVisibile

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 80 · prototype

```
EVisibility FNiagaraParameterBindingAdapterCustomization::IsBindingVisibile() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380368)

<a id="sym-380408"></a>

## FNiagaraParameterBindingAdapterCustomization::IsConstantVisibile

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 81 · prototype

```
EVisibility FNiagaraParameterBindingAdapterCustomization::IsConstantVisibile() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380369)

<a id="sym-380409"></a>

## FNiagaraParameterBindingAdapterCustomization::GetBoundParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 83 · prototype

```
FName FNiagaraParameterBindingAdapterCustomization::GetBoundParameterName() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380370)

<a id="sym-380410"></a>

## FNiagaraParameterBindingAdapterCustomization::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 84 · prototype

```
FText FNiagaraParameterBindingAdapterCustomization::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380371)

<a id="sym-380411"></a>

## FNiagaraParameterBindingAdapterCustomization::OnConstantValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 86 · prototype

```
void FNiagaraParameterBindingAdapterCustomization::OnConstantValueChanged() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380372)

<a id="sym-380412"></a>

## FNiagaraParameterBindingAdapterCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 88 · prototype

```
TSharedRef<SWidget> FNiagaraParameterBindingAdapterCustomization::OnGetMenuContent() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380373)

<a id="sym-380413"></a>

## FNiagaraParameterBindingAdapterCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 89 · prototype

```
void FNiagaraParameterBindingAdapterCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380374)

<a id="sym-380414"></a>

## FNiagaraParameterBindingAdapterCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 90 · prototype

```
TSharedRef<SWidget> FNiagaraParameterBindingAdapterCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380375)

<a id="sym-380415"></a>

## FNiagaraParameterBindingAdapterCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 91 · prototype

```
void FNiagaraParameterBindingAdapterCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380376)

<a id="sym-380416"></a>

## FNiagaraParameterBindingAdapterCustomization::IsResetToDefaultsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 93 · prototype

```
EVisibility FNiagaraParameterBindingAdapterCustomization::IsResetToDefaultsVisible() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380377)

<a id="sym-380417"></a>

## FNiagaraParameterBindingAdapterCustomization::OnResetToDefaultsClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/Customizations/NiagaraParameterBindingAdapterCustomization.h, строка 94 · prototype

```
FReply FNiagaraParameterBindingAdapterCustomization::OnResetToDefaultsClicked()
```

[Разбор связанной реализации](symbols-0381.md#sym-380378)

<a id="sym-380418"></a>

## INiagaraStackEntryIterator::~INiagaraStackEntryIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 14 · prototype

```
INiagaraStackEntryIterator::~INiagaraStackEntryIterator()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-380419"></a>

## INiagaraStackEntryIterator::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 16 · prototype

```
bool INiagaraStackEntryIterator::IsValid() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380420"></a>

## INiagaraStackEntryIterator::MoveNext

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 17 · prototype

```
void INiagaraStackEntryIterator::MoveNext()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380421"></a>

## INiagaraStackEntryIterator::GetCurrent

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 18 · prototype

```
TNiagaraStackEntry * INiagaraStackEntryIterator::GetCurrent() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-380422"></a>

## TNiagaraStackEntryNullIterator::TNiagaraStackEntryNullIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 25 · function

```
TNiagaraStackEntryNullIterator::TNiagaraStackEntryNullIterator()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-380423"></a>

## TNiagaraStackEntryNullIterator::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 29 · function

```
bool TNiagaraStackEntryNullIterator::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-380424"></a>

## TNiagaraStackEntryNullIterator::MoveNext

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 30 · function

```
void TNiagaraStackEntryNullIterator::MoveNext()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-380425"></a>

## TNiagaraStackEntryNullIterator::GetCurrent

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 31 · function

```
TNiagaraStackEntry * TNiagaraStackEntryNullIterator::GetCurrent() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-380426"></a>

## TNiagaraStackEntryArrayIterator::TNiagaraStackEntryArrayIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 38 · function

```
TNiagaraStackEntryArrayIterator::TNiagaraStackEntryArrayIterator(const TArray<TNiagaraStackEntry * > & InArrayEntries)
```

AST · строки 38–42

```
39 Инициализирует — : ArrayEntries(InArrayEntries) , ArrayIndex(0)
41 Пустое тело функции.
```

<a id="sym-380427"></a>

## TNiagaraStackEntryArrayIterator::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 44 · function

```
bool TNiagaraStackEntryArrayIterator::IsValid() const
```

AST · строки 44–47

```
46 Возвращает ArrayIndex >= 0 && ArrayIndex < ArrayEntries.Num()
```

<a id="sym-380428"></a>

## TNiagaraStackEntryArrayIterator::MoveNext

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 49 · function

```
void TNiagaraStackEntryArrayIterator::MoveNext()
```

AST · строки 49–52

```
51 Операция — ArrayIndex++
```

<a id="sym-380429"></a>

## TNiagaraStackEntryArrayIterator::GetCurrent

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 54 · function

```
TNiagaraStackEntry * TNiagaraStackEntryArrayIterator::GetCurrent() const
```

Возвращает результат индексирования ArrayEntries значением ArrayIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ArrayEntries.

AST · строки 54–57

```
56 Возвращает ArrayEntries[ArrayIndex]
```

<a id="sym-380430"></a>

## TNiagaraStackEntryPredicateIterator::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 68 · prototype

```
TNiagaraStackEntryPredicateIterator::DECLARE_DELEGATE_RetVal_OneParam(bool,FEntryPredicate,TNiagaraStackEntry *)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FEntryPredicate,TNiagaraStackEntry *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-380431"></a>

## TNiagaraStackEntryPredicateIterator::TNiagaraStackEntryPredicateIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 71 · function

```
TNiagaraStackEntryPredicateIterator::TNiagaraStackEntryPredicateIterator(TSharedRef<INiagaraStackEntryIterator<TNiagaraStackEntry>> InIterator,FEntryPredicate InPredicate)
```

AST · строки 71–82

```
72 Инициализирует — : Iterator(InIterator) , Predicate(InPredicate)
75 Если (Iterator->IsValid())
77   Если (Predicate.Execute(Iterator->GetCurrent()) == false)
79     Вызывает MoveToNextValidEntry()
```

<a id="sym-380432"></a>

## TNiagaraStackEntryPredicateIterator::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 84 · function

```
bool TNiagaraStackEntryPredicateIterator::IsValid() const
```

Возвращает результат Iterator->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Iterator->IsValid()
```

<a id="sym-380433"></a>

## TNiagaraStackEntryPredicateIterator::MoveNext

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 89 · function

```
void TNiagaraStackEntryPredicateIterator::MoveNext()
```

Передаёт управление MoveToNextValidEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает MoveToNextValidEntry()
```

<a id="sym-380434"></a>

## TNiagaraStackEntryPredicateIterator::GetCurrent

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 94 · function

```
TNiagaraStackEntry * TNiagaraStackEntryPredicateIterator::GetCurrent() const
```

Возвращает результат Iterator->GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает Iterator->GetCurrent()
```

<a id="sym-380435"></a>

## TNiagaraStackEntryPredicateIterator::MoveToNextValidEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 100 · function

```
void TNiagaraStackEntryPredicateIterator::MoveToNextValidEntry()
```

AST · строки 100–107

```
102 Вызывает Iterator->MoveNext()
103 Цикл с условием — while (Iterator->IsValid() && Predicate.Execute(Iterator->GetCurrent()) == false)
105   Вызывает Iterator->MoveNext()
```

<a id="sym-380436"></a>

## TNiagaraStackEntryOfTypeIterator::TNiagaraStackEntryOfTypeIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 118 · function

```
TNiagaraStackEntryOfTypeIterator::TNiagaraStackEntryOfTypeIterator(TSharedRef<INiagaraStackEntryIterator<TNiagaraStackEntrySource>> InSourceEntryIterator)
```

AST · строки 118–122

```
119 Инициализирует — : PredicateIterator(MakeShared<TNiagaraStackEntryPredicateIterator<TNiagaraStackEntrySource>>(InSourceEntryIterator, TNiagaraStackEntryPredicateIterator<TNiagaraStackEntrySource>::FEntryPredicate::CreateStatic(&TNiagaraStackEntryOfTypeIterator<TNiagaraStackEntrySource, TNiagaraStackEntryTarget>::IsOfType)))
121 Пустое тело функции.
```

<a id="sym-380437"></a>

## TNiagaraStackEntryOfTypeIterator::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 124 · function

```
bool TNiagaraStackEntryOfTypeIterator::IsValid() const
```

Возвращает результат PredicateIterator->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает PredicateIterator->IsValid()
```

<a id="sym-380438"></a>

## TNiagaraStackEntryOfTypeIterator::MoveNext

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 129 · function

```
void TNiagaraStackEntryOfTypeIterator::MoveNext()
```

Передаёт управление PredicateIterator->MoveNext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает PredicateIterator->MoveNext()
```

<a id="sym-380439"></a>

## TNiagaraStackEntryOfTypeIterator::GetCurrent

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 134 · function

```
TNiagaraStackEntryTarget * TNiagaraStackEntryOfTypeIterator::GetCurrent() const
```

AST · строки 134–137

```
136 Возвращает CastChecked<TNiagaraStackEntryTarget>(PredicateIterator->GetCurrent())
```

<a id="sym-380440"></a>

## TNiagaraStackEntryOfTypeIterator::IsOfType

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 140 · function

```
bool TNiagaraStackEntryOfTypeIterator::IsOfType(TNiagaraStackEntrySource * Entry)
```

AST · строки 140–143

```
142 Возвращает Entry->template IsA<TNiagaraStackEntryTarget>()
```

<a id="sym-380441"></a>

## TNiagaraStackEntryChildrenIterator::TNiagaraStackEntryChildrenIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 153 · function

```
TNiagaraStackEntryChildrenIterator::TNiagaraStackEntryChildrenIterator(TSharedRef<INiagaraStackEntryIterator<TNiagaraStackEntry>> InIterator)
```

AST · строки 153–160

```
154 Инициализирует — : Iterator(InIterator)
156 Если (Iterator->IsValid())
158   Вызывает MoveNext()
```

<a id="sym-380442"></a>

## TNiagaraStackEntryChildrenIterator::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 162 · function

```
bool TNiagaraStackEntryChildrenIterator::IsValid() const
```

AST · строки 162–165

```
164 Возвращает Iterator->IsValid() && CurrentChildEntryIndex >= 0 && CurrentChildEntryIndex < CurrentChildEntries.Num()
```

<a id="sym-380443"></a>

## TNiagaraStackEntryChildrenIterator::MoveNext

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 167 · function

```
void TNiagaraStackEntryChildrenIterator::MoveNext()
```

AST · строки 167–188

```
169 Если (CurrentChildEntryIndex == INDEX_NONE)
171   Вызывает Iterator->GetCurrent()->GetFilteredChildren(CurrentChildEntries)
172   Записывает в CurrentChildEntryIndex значение 0
174 Иначе
176   Операция — CurrentChildEntryIndex++
179 Цикл с условием — while (Iterator->IsValid() && CurrentChildEntryIndex >= CurrentChildEntries.Num())
181   Вызывает Iterator->MoveNext()
182   Если (Iterator->IsValid())
184     Вызывает Iterator->GetCurrent()->GetFilteredChildren(CurrentChildEntries)
185     Записывает в CurrentChildEntryIndex значение 0
```

<a id="sym-380444"></a>

## TNiagaraStackEntryChildrenIterator::GetCurrent

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 190 · function

```
UNiagaraStackEntry * TNiagaraStackEntryChildrenIterator::GetCurrent() const
```

Возвращает результат индексирования CurrentChildEntries значением CurrentChildEntryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа CurrentChildEntries.

AST · строки 190–193

```
192 Возвращает CurrentChildEntries[CurrentChildEntryIndex]
```

<a id="sym-380445"></a>

## TNiagaraStackEntryEnumerable::FIterator::FIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 208 · function

```
TNiagaraStackEntryEnumerable::FIterator::FIterator(const TNiagaraStackEntryEnumerable<TNiagaraStackEntry> & InOwner,const TSharedRef<INiagaraStackEntryIterator<TNiagaraStackEntry>> & InIterator)
```

AST · строки 208–212

```
209 Инициализирует — : Owner(&InOwner) , Iterator(InIterator)
211 Пустое тело функции.
```

<a id="sym-380446"></a>

## TNiagaraStackEntryEnumerable::FIterator::operator !=

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 214 · function

```
bool TNiagaraStackEntryEnumerable::FIterator::operator !=(const FIterator & Other)
```

AST · строки 214–217

```
216 Возвращает !(Owner == Other.Owner && Iterator->IsValid() == false && Other.Iterator->IsValid() == false)
```

<a id="sym-380447"></a>

## TNiagaraStackEntryEnumerable::FIterator::operator ++

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 219 · function

```
FIterator & TNiagaraStackEntryEnumerable::FIterator::operator ++()
```

Границы Ctags · строки 219–223

```
221 Вызывает Iterator->MoveNext()
222 Возвращает *this
```

<a id="sym-380448"></a>

## TNiagaraStackEntryEnumerable::FIterator::operator *

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 225 · function

```
TNiagaraStackEntry * TNiagaraStackEntryEnumerable::FIterator::operator *() const
```

Возвращает результат Iterator->GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает Iterator->GetCurrent()
```

<a id="sym-380449"></a>

## TNiagaraStackEntryEnumerable::TNiagaraStackEntryEnumerable

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 235 · function

```
TNiagaraStackEntryEnumerable::TNiagaraStackEntryEnumerable(TNiagaraStackEntry & StackEntry)
```

AST · строки 235–238

```
236 Инициализирует — : StackEntryIterator(MakeShared<TNiagaraStackEntryArrayIterator<TNiagaraStackEntry>>(TArray<TNiagaraStackEntry*>({ &StackEntry })))
237 Пустое тело функции.
```

<a id="sym-380450"></a>

## TNiagaraStackEntryEnumerable::TNiagaraStackEntryEnumerable

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 240 · function

```
TNiagaraStackEntryEnumerable::TNiagaraStackEntryEnumerable(TSharedRef<INiagaraStackEntryIterator<TNiagaraStackEntry>> InStackEntryIterator)
```

AST · строки 240–243

```
241 Инициализирует — : StackEntryIterator(InStackEntryIterator)
242 Пустое тело функции.
```

<a id="sym-380451"></a>

## TNiagaraStackEntryEnumerable::begin

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 245 · function

```
FIterator TNiagaraStackEntryEnumerable::begin() const
```

Возвращает результат FIterator с аргументами *this, StackEntryIterator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает FIterator(*this, StackEntryIterator)
```

<a id="sym-380452"></a>

## TNiagaraStackEntryEnumerable::end

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 250 · function

```
FIterator TNiagaraStackEntryEnumerable::end() const
```

AST · строки 250–254

```
252 Объявляет — TSharedRef<TNiagaraStackEntryNullIterator<TNiagaraStackEntry>> NullIterator = MakeShared<TNiagaraStackEntryNullIterator<TNiagaraStackEntry>>();
253 Возвращает FIterator(*this, NullIterator)
```

<a id="sym-380453"></a>

## TNiagaraStackEntryEnumerable::Children

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 256 · function

```
TNiagaraStackEntryEnumerable<UNiagaraStackEntry> TNiagaraStackEntryEnumerable::Children() const
```

AST · строки 256–259

```
258 Возвращает TNiagaraStackEntryEnumerable<UNiagaraStackEntry>(MakeShared<TNiagaraStackEntryChildrenIterator<TNiagaraStackEntry>>(StackEntryIterator))
```

<a id="sym-380454"></a>

## TNiagaraStackEntryEnumerable::OfType

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 262 · function

```
TNiagaraStackEntryEnumerable<TNiagaraStackEntryTarget> TNiagaraStackEntryEnumerable::OfType() const
```

AST · строки 262–265

```
264 Возвращает TNiagaraStackEntryEnumerable<TNiagaraStackEntryTarget>(MakeShared<TNiagaraStackEntryOfTypeIterator<TNiagaraStackEntry, TNiagaraStackEntryTarget>>(StackEntryIterator))
```

<a id="sym-380455"></a>

## TNiagaraStackEntryEnumerable::Where

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 268 · function

```
TNiagaraStackEntryEnumerable<TNiagaraStackEntry> TNiagaraStackEntryEnumerable::Where(TPredicate Predicate) const
```

AST · строки 268–272

```
270 Возвращает TNiagaraStackEntryEnumerable<TNiagaraStackEntry>(MakeShared<TNiagaraStackEntryPredicateIterator<TNiagaraStackEntry>>(StackEntryIterator, TNiagaraStackEntryPredicateIterator<TNiagaraStackEntry>::FEntryPredicate::CreateLambda([Predicate](TNiagaraStackEntry* Entry) { return Predicate(Entry); })))
```

<a id="sym-380456"></a>

## TNiagaraStackEntryEnumerable::Where::__anonb7f44feb0102

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 271 · function

```
TNiagaraStackEntryEnumerable::Where::__anonb7f44feb0102(TNiagaraStackEntry* Entry)
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [Predicate]
271 Возвращает Predicate(Entry)
```

<a id="sym-380457"></a>

## TNiagaraStackEntryEnumerable::First

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 274 · function

```
TNiagaraStackEntry * TNiagaraStackEntryEnumerable::First() const
```

AST · строки 274–281

```
276 Перебор — for (TNiagaraStackEntry* StackEntry : *this)
278   Возвращает StackEntry
280 Возвращает nullptr
```

<a id="sym-380458"></a>

## TNiagaraStackEntryEnumerable::ToArray

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackEntryEnumerable.h, строка 283 · function

```
TArray<TNiagaraStackEntry * > TNiagaraStackEntryEnumerable::ToArray() const
```

AST · строки 283–288

```
285 Объявляет — TArray<TNiagaraStackEntry*> Array;
286 Вызывает Array.Append(*this)
287 Возвращает Array
```

<a id="sym-380459"></a>

## FNiagaraStackObjectQuery::FindPropertyRow

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 24 · function

```
FNiagaraStackPropertyRowQuery FNiagaraStackObjectQuery::FindPropertyRow(FName PropertyName) const
```

AST · строки 24–45

```
26 Если (GetEntry() == nullptr)
28   Возвращает FNiagaraStackPropertyRowQuery(GetErrorMessage())
31 Объявляет — UNiagaraStackPropertyRow* FoundPropertyRow = TNiagaraStackEntryEnumerable<UNiagaraStackObject>(*GetEntry()) .Children().OfType<UNiagaraStackPropertyRow>() .Where([](UNiagaraStackPropertyRow* PropertyRow) { return PropertyRow->GetDetailTreeNode()->GetNodeType() == EDetailNodeType::Category; }) .Children().OfType<UNiagaraStackPropertyRow>() .Where([PropertyName](UNiagaraStackPropertyRow* PropertyRow) { TSharedPtr<IPropertyHandle> PropertyHandle = PropertyRow->GetDetailTreeNode()->CreatePropertyHandle(); return PropertyHandle.IsValid() && PropertyHandle->GetProperty() != nullptr && PropertyHandle->GetProperty()->GetFName() == PropertyName; }) .First();
42 Возвращает FoundPropertyRow != nullptr ? FNiagaraStackPropertyRowQuery(*FoundPropertyRow) : FNiagaraStackPropertyRowQuery(FText::Format(LOCTEXT("PropertyRowFailFormat", "Failed to find property named {0}."), FText::FromName(PropertyName)))
```

<a id="sym-380460"></a>

## FNiagaraStackObjectQuery::FindPropertyRow::__anona5f30aaa0102

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 33 · function

```
FNiagaraStackObjectQuery::FindPropertyRow::__anona5f30aaa0102(UNiagaraStackPropertyRow* PropertyRow)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — []
33 Возвращает PropertyRow->GetDetailTreeNode()->GetNodeType() == EDetailNodeType::Category
```

<a id="sym-380461"></a>

## FNiagaraStackObjectQuery::FindPropertyRow::__anona5f30aaa0202

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 36 · function

```
FNiagaraStackObjectQuery::FindPropertyRow::__anona5f30aaa0202(UNiagaraStackPropertyRow* PropertyRow)
```

Лямбда AST · строки 36–39

```
35 Захват лямбды — [PropertyName]
37 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyRow->GetDetailTreeNode()->CreatePropertyHandle();
38 Возвращает PropertyHandle.IsValid() && PropertyHandle->GetProperty() != nullptr && PropertyHandle->GetProperty()->GetFName() == PropertyName
```

<a id="sym-380462"></a>

## FNiagaraStackFunctionInputQuery::FindObjectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 47 · function

```
FNiagaraStackObjectQuery FNiagaraStackFunctionInputQuery::FindObjectValue() const
```

AST · строки 47–61

```
49 Если (GetEntry() == nullptr)
51   Возвращает FNiagaraStackObjectQuery(GetErrorMessage())
54 Объявляет — UNiagaraStackObject* FoundObjectValue = TNiagaraStackEntryEnumerable<UNiagaraStackFunctionInput>(*GetEntry()) .Children().OfType<UNiagaraStackObject>() .First();
58 Возвращает FoundObjectValue != nullptr ? FNiagaraStackObjectQuery(*FoundObjectValue) : FNiagaraStackObjectQuery(LOCTEXT("ObjectValueFailFormat", "Failed to input object value."))
```

<a id="sym-380463"></a>

## FNiagaraStackModuleItemQuery::FindFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 63 · function

```
FNiagaraStackFunctionInputQuery FNiagaraStackModuleItemQuery::FindFunctionInput(FName InputName) const
```

AST · строки 63–91

```
65 Если (GetEntry() == nullptr)
67   Возвращает FNiagaraStackFunctionInputQuery(GetErrorMessage())
71 Объявляет — UNiagaraStackFunctionInput* FoundInput = TNiagaraStackEntryEnumerable<UNiagaraStackModuleItem>(*GetEntry()) .Children().OfType<UNiagaraStackScriptHierarchyRoot>() .Children().OfType<UNiagaraStackScriptHierarchyCategory>() .Children().OfType<UNiagaraStackFunctionInput>() .Where([InputName](UNiagaraStackFunctionInput* StackFunctionInput) { return StackFunctionInput->GetInputParameterHandle().GetName() == InputName;}) .First();
79 Если (FoundInput == nullptr)
81   Записывает в FoundInput значение TNiagaraStackEntryEnumerable<UNiagaraStackModuleItem>(*GetEntry()) .Children().OfType<UNiagaraStackScriptHierarchyRoot>() .Children().OfType<UNiagaraStackFunctionInput>() .Where([InputName](UNiagaraStackFunctionInput* StackFunctionInput) { return StackFunctionInput->GetInputParameterHandle().GetName() == InputName;}) .First()
88 Возвращает FoundInput != nullptr ? FNiagaraStackFunctionInputQuery(*FoundInput) : FNiagaraStackFunctionInputQuery(FText::Format(LOCTEXT("FunctionInputFailFormat", "Failed to find input named {0}."), FText::FromName(InputName)))
```

<a id="sym-380464"></a>

## FNiagaraStackModuleItemQuery::FindFunctionInput::__anona5f30aaa0302

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 75 · function

```
FNiagaraStackModuleItemQuery::FindFunctionInput::__anona5f30aaa0302(UNiagaraStackFunctionInput* StackFunctionInput)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [InputName]
75 Возвращает StackFunctionInput->GetInputParameterHandle().GetName() == InputName
```

<a id="sym-380465"></a>

## FNiagaraStackModuleItemQuery::FindFunctionInput::__anona5f30aaa0402

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 84 · function

```
FNiagaraStackModuleItemQuery::FindFunctionInput::__anona5f30aaa0402(UNiagaraStackFunctionInput* StackFunctionInput)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [InputName]
84 Возвращает StackFunctionInput->GetInputParameterHandle().GetName() == InputName
```

<a id="sym-380466"></a>

## FNiagaraStackScriptItemGroupQuery::FindSetParametersItem

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 93 · function

```
FNiagaraStackModuleItemQuery FNiagaraStackScriptItemGroupQuery::FindSetParametersItem(FName ParameterName) const
```

AST · строки 93–114

```
95 Если (GetEntry() == nullptr)
97   Возвращает FNiagaraStackModuleItemQuery(GetErrorMessage())
100 Объявляет — UNiagaraStackModuleItem* FoundModuleItem = TNiagaraStackEntryEnumerable<UNiagaraStackScriptItemGroup>(*GetEntry()) .Children().OfType<UNiagaraStackModuleItem>() .Where([ParameterName](UNiagaraStackModuleItem* ModuleItem) { UNiagaraNodeAssignment* AssignmentModuleNode = Cast<UNiagaraNodeAssignment>(&ModuleItem->GetModuleNode()); return AssignmentModuleNode != nullptr && AssignmentModuleNode->GetAssignmentTargets().ContainsByPredicate( [ParameterName](const FNiagaraVariable& AssignmentTarget) { return AssignmentTarget.GetName() == ParameterName; }); }) .First();
111 Возвращает FoundModuleItem != nullptr ? FNiagaraStackModuleItemQuery(*FoundModuleItem) : FNiagaraStackModuleItemQuery(FText::Format(LOCTEXT("SetParametersItemFailFormat", "Failed to find a set parameters module item with parameter {0}"), FText::FromName(ParameterName)))
```

<a id="sym-380467"></a>

## FNiagaraStackScriptItemGroupQuery::FindSetParametersItem::__anona5f30aaa0502

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 103 · function

```
FNiagaraStackScriptItemGroupQuery::FindSetParametersItem::__anona5f30aaa0502(UNiagaraStackModuleItem* ModuleItem)
```

Лямбда AST · строки 103–108

```
102 Захват лямбды — [ParameterName]
104 Объявляет — UNiagaraNodeAssignment* AssignmentModuleNode = Cast<UNiagaraNodeAssignment>(&ModuleItem->GetModuleNode());
105 Возвращает AssignmentModuleNode != nullptr && AssignmentModuleNode->GetAssignmentTargets().ContainsByPredicate( [ParameterName](const FNiagaraVariable& AssignmentTarget) { return AssignmentTarget.GetName() == ParameterName; })
```

<a id="sym-380468"></a>

## FNiagaraStackScriptItemGroupQuery::FindSetParametersItem::__anona5f30aaa0502::__anona5f30aaa0602

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 107 · function

```
FNiagaraStackScriptItemGroupQuery::FindSetParametersItem::__anona5f30aaa0502::__anona5f30aaa0602(const FNiagaraVariable& AssignmentTarget)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [ParameterName]
107 Возвращает AssignmentTarget.GetName() == ParameterName
```

<a id="sym-380469"></a>

## FNiagaraStackScriptItemGroupQuery::FindModuleItem

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 116 · function

```
FNiagaraStackModuleItemQuery FNiagaraStackScriptItemGroupQuery::FindModuleItem(const FString & ModuleName) const
```

AST · строки 116–132

```
118 Если (GetEntry() == nullptr)
120   Возвращает FNiagaraStackModuleItemQuery(GetErrorMessage())
122 Объявляет — UNiagaraStackModuleItem* FoundModuleItem = TNiagaraStackEntryEnumerable<UNiagaraStackScriptItemGroup>(*GetEntry()) .Children().OfType<UNiagaraStackModuleItem>() .Where([ModuleName](UNiagaraStackModuleItem* ModuleItem) { return ModuleItem->GetModuleNode().GetFunctionName() == ModuleName; }) .First();
129 Возвращает FoundModuleItem != nullptr ? FNiagaraStackModuleItemQuery(*FoundModuleItem) : FNiagaraStackModuleItemQuery(FText::Format(LOCTEXT("ModuleItemFailFormat", "Failed to find a module named {0}"), FText::FromString(ModuleName)))
```

<a id="sym-380470"></a>

## FNiagaraStackScriptItemGroupQuery::FindModuleItem::__anona5f30aaa0702

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 125 · function

```
FNiagaraStackScriptItemGroupQuery::FindModuleItem::__anona5f30aaa0702(UNiagaraStackModuleItem* ModuleItem)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [ModuleName]
126 Возвращает ModuleItem->GetModuleNode().GetFunctionName() == ModuleName
```

<a id="sym-380471"></a>

## FNiagaraStackRootQuery::SystemStackRootEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 134 · function

```
FNiagaraStackRootQuery FNiagaraStackRootQuery::SystemStackRootEntry(TSharedRef<FNiagaraSystemViewModel> SystemViewModel)
```

AST · строки 134–143

```
136 Объявляет — UNiagaraStackViewModel* StackViewModel = SystemViewModel->GetSystemStackViewModel();
137 Возвращает StackViewModel != nullptr && StackViewModel->GetRootEntry() != nullptr && StackViewModel->GetRootEntry()->IsA<UNiagaraStackRoot>() ? FNiagaraStackRootQuery(*CastChecked<UNiagaraStackRoot>(StackViewModel->GetRootEntry())) : FNiagaraStackRootQuery(LOCTEXT("SystemStackViewModelFail", "Failed to find system stack root entry."))
```

<a id="sym-380472"></a>

## FNiagaraStackRootQuery::EmitterStackRootEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 145 · function

```
FNiagaraStackRootQuery FNiagaraStackRootQuery::EmitterStackRootEntry(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,FName EmitterName)
```

AST · строки 145–158

```
147 Объявляет — const TSharedRef<FNiagaraEmitterHandleViewModel>* EmitterHandleViewModelPtr = SystemViewModel->GetEmitterHandleViewModels().FindByPredicate( [EmitterName](const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel) { return EmitterHandleViewModel->GetName() == EmitterName; });
150 Объявляет — UNiagaraStackViewModel* StackViewModel = EmitterHandleViewModelPtr != nullptr ? (*EmitterHandleViewModelPtr)->GetEmitterStackViewModel() : nullptr;
151 Возвращает StackViewModel != nullptr && StackViewModel->GetRootEntry() != nullptr && StackViewModel->GetRootEntry()->IsA<UNiagaraStackRoot>() ? FNiagaraStackRootQuery(*CastChecked<UNiagaraStackRoot>(StackViewModel->GetRootEntry())) : FNiagaraStackRootQuery(FText::Format(LOCTEXT("EmitterStackViewModelFailFormat", "Failed to find emitter stack view model for emitter {0}."), FText::FromName(EmitterName)))
```

<a id="sym-380473"></a>

## FNiagaraStackRootQuery::EmitterStackRootEntry::__anona5f30aaa0802

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 148 · function

```
FNiagaraStackRootQuery::EmitterStackRootEntry::__anona5f30aaa0802(const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [EmitterName]
148 Возвращает EmitterHandleViewModel->GetName() == EmitterName
```

<a id="sym-380474"></a>

## FNiagaraStackRootQuery::FindScriptGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 160 · function

```
FNiagaraStackScriptItemGroupQuery FNiagaraStackRootQuery::FindScriptGroup(ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId) const
```

AST · строки 160–183

```
162 Если (GetEntry() == nullptr)
164   Возвращает FNiagaraStackScriptItemGroupQuery(GetErrorMessage())
167 Объявляет — UNiagaraStackScriptItemGroup* FoundGroup = TNiagaraStackEntryEnumerable<UNiagaraStackRoot>(*GetEntry()) .Children().OfType<UNiagaraStackScriptItemGroup>() .Where([ScriptUsage, ScriptUsageId](UNiagaraStackScriptItemGroup* ScriptItemGroup) { return ScriptItemGroup->GetScriptUsage() == ScriptUsage && ScriptItemGroup->GetScriptUsageId() == ScriptUsageId; }) .First();
175 Если (FoundGroup != nullptr)
177   Возвращает FNiagaraStackScriptItemGroupQuery(*FoundGroup)
180 Объявляет — static const UEnum* UsageEnum = StaticEnum<ENiagaraScriptUsage>();
181 Возвращает FNiagaraStackScriptItemGroupQuery(FText::Format(LOCTEXT("ScriptGroupEntryFailFormat", "Failed to find a script group with usage: {0} and id: {1}"), UsageEnum->GetDisplayNameTextByValue((int64)ScriptUsage), FText::FromString(ScriptUsageId.ToString(EGuidFormats::DigitsWithHyphens))))
```

<a id="sym-380475"></a>

## FNiagaraStackRootQuery::FindScriptGroup::__anona5f30aaa0902

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.cpp, строка 170 · function

```
FNiagaraStackRootQuery::FindScriptGroup::__anona5f30aaa0902(UNiagaraStackScriptItemGroup* ScriptItemGroup)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [ScriptUsage, ScriptUsageId]
171 Возвращает ScriptItemGroup->GetScriptUsage() == ScriptUsage && ScriptItemGroup->GetScriptUsageId() == ScriptUsageId
```

<a id="sym-380476"></a>

## TNiagaraStackQueryResult::TNiagaraStackQueryResult

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 22 · function

```
TNiagaraStackQueryResult::TNiagaraStackQueryResult(TNiagaraStackEntry * InStackEntry,FText InErrorMessage)
```

AST · строки 22–26

```
23 Инициализирует — : StackEntry(InStackEntry) , ErrorMessage(InErrorMessage)
25 Пустое тело функции.
```

<a id="sym-380477"></a>

## TNiagaraStackQueryResult::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 28 · function

```
bool TNiagaraStackQueryResult::IsValid() const
```

Результат определяет оператор != для левого операнда StackEntry и правого операнда nullptr.

AST · строки 28–31

```
30 Возвращает StackEntry != nullptr
```

<a id="sym-380478"></a>

## TNiagaraStackQueryBase::TNiagaraStackQueryBase

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 41 · function

```
TNiagaraStackQueryBase::TNiagaraStackQueryBase(TNiagaraStackEntry & InStackEntry)
```

AST · строки 41–44

```
42 Инициализирует — : StackEntry(&InStackEntry)
43 Пустое тело функции.
```

<a id="sym-380479"></a>

## TNiagaraStackQueryBase::TNiagaraStackQueryBase

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 46 · function

```
TNiagaraStackQueryBase::TNiagaraStackQueryBase(FText InErrorMessage)
```

AST · строки 46–51

```
47 Инициализирует — : StackEntry(nullptr) , ErrorMessage(InErrorMessage)
50 Вызывает ensureMsgf(ErrorMessage.IsEmpty() == false, TEXT("Error message must not be empty."))
```

<a id="sym-380480"></a>

## TNiagaraStackQueryBase::GetEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 53 · function

```
TNiagaraStackEntry * TNiagaraStackQueryBase::GetEntry() const
```

AST · строки 53–53

```
53 Возвращает StackEntry
```

<a id="sym-380481"></a>

## TNiagaraStackQueryBase::GetErrorMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 55 · function

```
FText TNiagaraStackQueryBase::GetErrorMessage() const
```

AST · строки 55–55

```
55 Возвращает ErrorMessage
```

<a id="sym-380482"></a>

## TNiagaraStackQueryBase::GetResult

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 57 · function

```
TNiagaraStackQueryResult<TNiagaraStackEntry> TNiagaraStackQueryBase::GetResult() const
```

AST · строки 57–60

```
59 Возвращает TNiagaraStackQueryResult<TNiagaraStackEntry>(StackEntry, ErrorMessage)
```

<a id="sym-380483"></a>

## FNiagaraStackPropertyRowQuery::FNiagaraStackPropertyRowQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 70 · function

```
FNiagaraStackPropertyRowQuery::FNiagaraStackPropertyRowQuery(UNiagaraStackPropertyRow & InStackEntry)
```

AST · строки 70–70

```
70 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackPropertyRow>(InStackEntry)
70 Пустое тело функции.
```

<a id="sym-380484"></a>

## FNiagaraStackPropertyRowQuery::FNiagaraStackPropertyRowQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 71 · function

```
FNiagaraStackPropertyRowQuery::FNiagaraStackPropertyRowQuery(FText InErrorMessage)
```

AST · строки 71–71

```
71 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackPropertyRow>(InErrorMessage)
71 Пустое тело функции.
```

<a id="sym-380485"></a>

## FNiagaraStackObjectQuery::FNiagaraStackObjectQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 77 · function

```
FNiagaraStackObjectQuery::FNiagaraStackObjectQuery(UNiagaraStackObject & InStackEntry)
```

AST · строки 77–77

```
77 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackObject>(InStackEntry)
77 Пустое тело функции.
```

<a id="sym-380486"></a>

## FNiagaraStackObjectQuery::FNiagaraStackObjectQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 78 · function

```
FNiagaraStackObjectQuery::FNiagaraStackObjectQuery(FText InErrorMessage)
```

AST · строки 78–78

```
78 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackObject>(InErrorMessage)
78 Пустое тело функции.
```

<a id="sym-380487"></a>

## FNiagaraStackObjectQuery::FindPropertyRow

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 80 · prototype

```
FNiagaraStackPropertyRowQuery FNiagaraStackObjectQuery::FindPropertyRow(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380459)

<a id="sym-380488"></a>

## FNiagaraStackFunctionInputQuery::FNiagaraStackFunctionInputQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 86 · function

```
FNiagaraStackFunctionInputQuery::FNiagaraStackFunctionInputQuery(UNiagaraStackFunctionInput & InStackEntry)
```

AST · строки 86–86

```
86 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackFunctionInput>(InStackEntry)
86 Пустое тело функции.
```

<a id="sym-380489"></a>

## FNiagaraStackFunctionInputQuery::FNiagaraStackFunctionInputQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 87 · function

```
FNiagaraStackFunctionInputQuery::FNiagaraStackFunctionInputQuery(FText InErrorMessage)
```

AST · строки 87–87

```
87 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackFunctionInput>(InErrorMessage)
87 Пустое тело функции.
```

<a id="sym-380490"></a>

## FNiagaraStackFunctionInputQuery::FindObjectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 89 · prototype

```
FNiagaraStackObjectQuery FNiagaraStackFunctionInputQuery::FindObjectValue() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380462)

<a id="sym-380491"></a>

## FNiagaraStackModuleItemQuery::FNiagaraStackModuleItemQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 95 · function

```
FNiagaraStackModuleItemQuery::FNiagaraStackModuleItemQuery(UNiagaraStackModuleItem & InStackEntry)
```

AST · строки 95–95

```
95 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackModuleItem>(InStackEntry)
95 Пустое тело функции.
```

<a id="sym-380492"></a>

## FNiagaraStackModuleItemQuery::FNiagaraStackModuleItemQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 96 · function

```
FNiagaraStackModuleItemQuery::FNiagaraStackModuleItemQuery(FText InErrorMessage)
```

AST · строки 96–96

```
96 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackModuleItem>(InErrorMessage)
96 Пустое тело функции.
```

<a id="sym-380493"></a>

## FNiagaraStackModuleItemQuery::FindFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 98 · prototype

```
FNiagaraStackFunctionInputQuery FNiagaraStackModuleItemQuery::FindFunctionInput(FName InputName) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380463)

<a id="sym-380494"></a>

## FNiagaraStackScriptItemGroupQuery::FNiagaraStackScriptItemGroupQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 104 · function

```
FNiagaraStackScriptItemGroupQuery::FNiagaraStackScriptItemGroupQuery(UNiagaraStackScriptItemGroup & InStackEntry)
```

AST · строки 104–104

```
104 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackScriptItemGroup>(InStackEntry)
104 Пустое тело функции.
```

<a id="sym-380495"></a>

## FNiagaraStackScriptItemGroupQuery::FNiagaraStackScriptItemGroupQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 105 · function

```
FNiagaraStackScriptItemGroupQuery::FNiagaraStackScriptItemGroupQuery(FText InErrorMessage)
```

AST · строки 105–105

```
105 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackScriptItemGroup>(InErrorMessage)
105 Пустое тело функции.
```

<a id="sym-380496"></a>

## FNiagaraStackScriptItemGroupQuery::FindSetParametersItem

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 107 · prototype

```
FNiagaraStackModuleItemQuery FNiagaraStackScriptItemGroupQuery::FindSetParametersItem(FName ParameterName) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380466)

<a id="sym-380497"></a>

## FNiagaraStackScriptItemGroupQuery::FindModuleItem

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 108 · prototype

```
FNiagaraStackModuleItemQuery FNiagaraStackScriptItemGroupQuery::FindModuleItem(const FString & ModuleName) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380469)

<a id="sym-380498"></a>

## FNiagaraStackRootQuery::SystemStackRootEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 114 · prototype

```
FNiagaraStackRootQuery FNiagaraStackRootQuery::SystemStackRootEntry(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0381.md#sym-380471)

<a id="sym-380499"></a>

## FNiagaraStackRootQuery::EmitterStackRootEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 116 · prototype

```
FNiagaraStackRootQuery FNiagaraStackRootQuery::EmitterStackRootEntry(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel,FName EmitterName)
```

[Разбор связанной реализации](symbols-0381.md#sym-380472)

<a id="sym-380500"></a>

## FNiagaraStackRootQuery::FindScriptGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 118 · prototype

```
FNiagaraStackScriptItemGroupQuery FNiagaraStackRootQuery::FindScriptGroup(ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380474)

<a id="sym-380501"></a>

## FNiagaraStackRootQuery::FNiagaraStackRootQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 121 · function

```
FNiagaraStackRootQuery::FNiagaraStackRootQuery(UNiagaraStackRoot & InStackEntry)
```

AST · строки 121–121

```
121 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackRoot>(InStackEntry)
121 Пустое тело функции.
```

<a id="sym-380502"></a>

## FNiagaraStackRootQuery::FNiagaraStackRootQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/NiagaraStackQuery.h, строка 122 · function

```
FNiagaraStackRootQuery::FNiagaraStackRootQuery(FText InErrorMessage)
```

AST · строки 122–122

```
122 Инициализирует — : TNiagaraStackQueryBase<UNiagaraStackRoot>(InErrorMessage)
122 Пустое тело функции.
```

<a id="sym-380503"></a>

## FNiagaraStatelessEmitterTemplateViewModel::FNiagaraStatelessEmitterTemplateViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 25 · prototype

```
FOnTemplateChanged FNiagaraStatelessEmitterTemplateViewModel::FNiagaraStatelessEmitterTemplateViewModel(UNiagaraStatelessEmitterTemplate * EmitterTemplate)
```

Реализация для этой записи пока не установлена.

<a id="sym-380504"></a>

## FNiagaraStatelessEmitterTemplateViewModel::~FNiagaraStatelessEmitterTemplateViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 26 · prototype

```
FNiagaraStatelessEmitterTemplateViewModel::~FNiagaraStatelessEmitterTemplateViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390703)

<a id="sym-380505"></a>

## FNiagaraStatelessEmitterTemplateViewModel::PostUndoRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 28 · prototype

```
void FNiagaraStatelessEmitterTemplateViewModel::PostUndoRedo()
```

[Разбор связанной реализации](symbols-0391.md#sym-390704)

<a id="sym-380506"></a>

## FNiagaraStatelessEmitterTemplateViewModel::NotifyPreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 31 · prototype

```
void FNiagaraStatelessEmitterTemplateViewModel::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0391.md#sym-390705)

Комментарий исходника

```
- Begin: FNotifyHook
```

<a id="sym-380507"></a>

## FNiagaraStatelessEmitterTemplateViewModel::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 32 · prototype

```
void FNiagaraStatelessEmitterTemplateViewModel::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0391.md#sym-390706)

<a id="sym-380508"></a>

## FNiagaraStatelessEmitterTemplateViewModel::GetTemplateForEdit

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 35 · function

```
UNiagaraStatelessEmitterTemplate * FNiagaraStatelessEmitterTemplateViewModel::GetTemplateForEdit()
```

Возвращает результат EmitterTemplateForEdit.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает EmitterTemplateForEdit.Get()
```

<a id="sym-380509"></a>

## FNiagaraStatelessEmitterTemplateViewModel::GetOututputVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 36 · prototype

```
TConstArrayView<FOutputVariable> FNiagaraStatelessEmitterTemplateViewModel::GetOututputVariables() const
```

Реализация для этой записи пока не установлена.

<a id="sym-380510"></a>

## FNiagaraStatelessEmitterTemplateViewModel::GetFeatureMaskRange

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 37 · prototype

```
TPair<ENiagaraStatelessFeatureMask,ENiagaraStatelessFeatureMask> FNiagaraStatelessEmitterTemplateViewModel::GetFeatureMaskRange() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390708)

<a id="sym-380511"></a>

## FNiagaraStatelessEmitterTemplateViewModel::GenerateComputeTemplateHLSL

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 39 · prototype

```
FString FNiagaraStatelessEmitterTemplateViewModel::GenerateComputeTemplateHLSL() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390709)

<a id="sym-380512"></a>

## FNiagaraStatelessEmitterTemplateViewModel::OnTemplateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 41 · function

```
FOnTemplateChanged & FNiagaraStatelessEmitterTemplateViewModel::OnTemplateChanged()
```

Границы Ctags · строки 41–41

```
41 Возвращает OnTemplateChangedDelegate
```

<a id="sym-380513"></a>

## FNiagaraStatelessEmitterTemplateViewModel::BuildOutputVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Internal/ViewModels/NiagaraStatelessEmitterTemplateViewModel.h, строка 44 · prototype

```
void FNiagaraStatelessEmitterTemplateViewModel::BuildOutputVariables()
```

[Разбор связанной реализации](symbols-0391.md#sym-390710)

<a id="sym-380514"></a>

## __anona45a243e0111::CreateNiagaraPackage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetBuildUtilities/NiagaraAssetBuilder.cpp, строка 19 · function

```
UPackage * __anona45a243e0111::CreateNiagaraPackage(const FString & PackageName)
```

AST · строки 19–31

```
21 Объявляет — UPackage* Package = CreatePackage(*(PackageName));
22 Если (!IsValid(Package))
24   Возвращает nullptr
27 Объявляет — EObjectFlags Flags = RF_Public | RF_Standalone | RF_Transactional;
28 Вызывает Package->SetFlags(Flags)
30 Возвращает Package
```

<a id="sym-380515"></a>

## FNiagaraEmitterAssetBuilder::WithEmitterToCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetBuildUtilities/NiagaraAssetBuilder.cpp, строка 35 · function

```
FNiagaraEmitterAssetBuilder & FNiagaraEmitterAssetBuilder::WithEmitterToCopy(UNiagaraEmitter * Emitter)
```

Границы Ctags · строки 35–39

```
37 Записывает в EmitterToCopy значение Emitter
38 Возвращает *this
```

<a id="sym-380516"></a>

## FNiagaraEmitterAssetBuilder::BuildEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetBuildUtilities/NiagaraAssetBuilder.cpp, строка 41 · function

```
UNiagaraEmitter * FNiagaraEmitterAssetBuilder::BuildEmitter(FString & OutError)
```

AST · строки 41–105

```
43 Объявляет — const FString PackageName = (PackagePath / AssetName);
44 Объявляет — UPackage* Package = CreateNiagaraPackage(PackageName);
45 Если (!IsValid(Package))
47   Записывает в OutError значение TEXT("Failed to create new package for Niagara Emitter.")
48   Возвращает nullptr
51 Объявляет — const EObjectFlags Flags = Package->GetFlags();
53 Если (!IsValid(EmitterToCopy))
55   Объявляет — FSoftObjectPath DefaultEmptyEmitter = GetDefault<UNiagaraEditorSettings>()->DefaultEmptyEmitter;
56   Если (DefaultEmptyEmitter.IsValid() && DefaultEmptyEmitter.IsAsset())
58     Объявляет — UObject* DefaultEmitter = DefaultEmptyEmitter.TryLoad();
59     Записывает в EmitterToCopy значение Cast<UNiagaraEmitter>(DefaultEmitter)
63 Объявляет — UNiagaraEmitter* NewNiagaraEmitter;
64 Если (IsValid(EmitterToCopy))
66   Объявляет — const bool bUseInheritance = EmitterToCopy->bIsInheritable;
67   Если (bUseInheritance)
69     Записывает в NewNiagaraEmitter значение UNiagaraEmitter::CreateWithParentAndOwner(FVersionedNiagaraEmitter(EmitterToCopy, EmitterToCopy->GetExposedVersion().VersionGuid), Package, *AssetName, Flags)
71   Иначе
73     Записывает в NewNiagaraEmitter значение Cast<UNiagaraEmitter>(StaticDuplicateObject(EmitterToCopy, Package, *AssetName, Flags, UNiagaraEmitter::StaticClass()))
74     Вызывает NewNiagaraEmitter->SetUniqueEmitterName(AssetName)
75     Вызывает NewNiagaraEmitter->DisableVersioning(EmitterToCopy->GetExposedVersion().VersionGuid)
78   Записывает в NewNiagaraEmitter->bIsInheritable значение true
79   Записывает в NewNiagaraEmitter->TemplateAssetDescription значение FText()
80   Записывает в NewNiagaraEmitter->Category значение FText()
82 Иначе
85   Записывает в NewNiagaraEmitter значение NewObject<UNiagaraEmitter>(Package, UNiagaraEmitter::StaticClass(), *AssetName, Flags | RF_Transactional)
88   Вызывает UNiagaraEmitterFactoryNew::InitializeEmitter(NewNiagaraEmitter, false)
91 Вызывает NewNiagaraEmitter->ForEachVersionData([](FVersionedNiagaraEmitterData& EmitterVersionData) { UNiagaraEmitterEditorData* EmitterEditorData = CastChecked<UNiagaraEmitterEditorData>(EmitterVersionData.GetEditorData()); EmitterEditorData->SetShowSummaryView(EmitterVersionData.AddEmitterDefaultViewState == ENiagaraEmitterDefaultSummaryState::Summary ? true : false); })
96 Вызывает Package->SetAssetAccessSpecifier(EAssetAccessSpecifier::Public)
99 Вызывает FAssetRegistryModule::AssetCreated(NewNiagaraEmitter)
102 Вызывает Package->MarkPackageDirty()
104 Возвращает NewNiagaraEmitter
```

<a id="sym-380517"></a>

## FNiagaraEmitterAssetBuilder::BuildEmitter::__anona45a243e0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetBuildUtilities/NiagaraAssetBuilder.cpp, строка 91 · function

```
FNiagaraEmitterAssetBuilder::BuildEmitter::__anona45a243e0202(FVersionedNiagaraEmitterData& EmitterVersionData)
```

Лямбда AST · строки 91–94

```
91 Захват лямбды — []
92 Объявляет — UNiagaraEmitterEditorData* EmitterEditorData = CastChecked<UNiagaraEmitterEditorData>(EmitterVersionData.GetEditorData());
93 Вызывает EmitterEditorData->SetShowSummaryView(EmitterVersionData.AddEmitterDefaultViewState == ENiagaraEmitterDefaultSummaryState::Summary ? true : false)
```

<a id="sym-380518"></a>

## FNiagaraSystemAssetBuilder::WithSystemToCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetBuildUtilities/NiagaraAssetBuilder.cpp, строка 107 · function

```
FNiagaraSystemAssetBuilder & FNiagaraSystemAssetBuilder::WithSystemToCopy(UNiagaraSystem * System)
```

Границы Ctags · строки 107–111

```
109 Записывает в SystemToCopy значение System
110 Возвращает *this
```

<a id="sym-380519"></a>

## FNiagaraSystemAssetBuilder::WithEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetBuildUtilities/NiagaraAssetBuilder.cpp, строка 114 · function

```
FNiagaraSystemAssetBuilder & FNiagaraSystemAssetBuilder::WithEmitter(FVersionedNiagaraEmitter && Emitter)
```

Границы Ctags · строки 114–118

```
116 Вызывает EmittersToAddToNewSystem.Emplace(Emitter)
117 Возвращает *this
```

<a id="sym-380520"></a>

## FNiagaraSystemAssetBuilder::BuildSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetBuildUtilities/NiagaraAssetBuilder.cpp, строка 120 · function

```
UNiagaraSystem * FNiagaraSystemAssetBuilder::BuildSystem(FString & OutError)
```

AST · строки 120–205

```
122 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
123 Если (!IsValid(Settings))
125   Записывает в OutError значение TEXT("No default Niagara Editor Settings found.")
126   Возвращает nullptr
129 Объявляет — const FString PackageName = (PackagePath / AssetName);
130 Объявляет — UPackage* Package = CreateNiagaraPackage(PackageName);
131 Если (!IsValid(Package))
133   Записывает в OutError значение TEXT("Failed to create new package for Niagara System.")
134   Возвращает nullptr
137 Объявляет — const EObjectFlags Flags = Package->GetFlags();
138 Объявляет — UNiagaraSystem* NewNiagaraSystem;
139 Если (IsValid(SystemToCopy))
141   Если (SystemToCopy->IsReadyToRun() == false)
143     Вызывает SystemToCopy->WaitForCompilationComplete()
146   Записывает в NewNiagaraSystem значение Cast<UNiagaraSystem>(StaticDuplicateObject(SystemToCopy, Package, *AssetName, Flags, UNiagaraSystem::StaticClass()))
147   Записывает в NewNiagaraSystem->TemplateAssetDescription значение FText()
148   Записывает в NewNiagaraSystem->Category значение FText()
151   Если (NewNiagaraSystem->ThumbnailImage == nullptr)
153     Объявляет — FString ObjectFullName = SystemToCopy->GetFullName();
154     Объявляет — FName ObjectName = FName(ObjectFullName);
155     Объявляет — FString PackageFullName;
156     Вызывает ThumbnailTools::QueryPackageFileNameForObject(ObjectFullName, PackageFullName)
157     Объявляет — FThumbnailMap ThumbnailMap;
158     Вызывает ThumbnailTools::ConditionallyLoadThumbnailsFromPackage(PackageFullName, { FName(ObjectFullName) }, ThumbnailMap)
161     Если (ThumbnailMap.Contains(ObjectName))
163       Объявляет — FObjectThumbnail Thumbnail = ThumbnailMap[ObjectName];
165       Если (Thumbnail.GetImageWidth() != 0 && Thumbnail.GetImageHeight() != 0)
167         Вызывает ThumbnailTools::CacheThumbnail(NewNiagaraSystem->GetFullName(), &Thumbnail, NewNiagaraSystem->GetOutermost())
172 Иначе
172   Если (EmittersToAddToNewSystem.Num() > 0)
174     Записывает в NewNiagaraSystem значение NewObject<UNiagaraSystem>(Package, *AssetName, Flags | RF_Transactional)
175     Вызывает UNiagaraSystemFactoryNew::InitializeSystem(NewNiagaraSystem, true)
177     Перебор — for (const FVersionedNiagaraEmitter& EmitterToAddToNewSystem : EmittersToAddToNewSystem)
179       Вызывает FNiagaraEditorUtilities::AddEmitterToSystem(*NewNiagaraSystem, *EmitterToAddToNewSystem.Emitter, EmitterToAddToNewSystem.Version)
182   Иначе
184     Записывает в NewNiagaraSystem значение NewObject<UNiagaraSystem>(Package, *AssetName, Flags | RF_Transactional)
185     Вызывает UNiagaraSystemFactoryNew::InitializeSystem(NewNiagaraSystem, true)
188 Если (NewNiagaraSystem->GetEffectType() == nullptr && Settings->GetDefaultEffectType())
190   Объявляет — UNiagaraEffectType* DefaultEffectType = Settings->GetDefaultEffectType();
191   Вызывает NewNiagaraSystem->SetEffectType(DefaultEffectType)
194 Вызывает NewNiagaraSystem->RequestCompile(false)
196 Вызывает Package->SetAssetAccessSpecifier(EAssetAccessSpecifier::Public)
199 Вызывает FAssetRegistryModule::AssetCreated(NewNiagaraSystem)
202 Вызывает Package->MarkPackageDirty()
204 Возвращает NewNiagaraSystem
```

<a id="sym-380521"></a>

## UAssetDefinition_NiagaraDataChannel::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_NiagaraDataChannel::GetAssetColor() const
```

AST · строки 15–18

```
17 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.DataChannelDefinitions")
```

<a id="sym-380522"></a>

## UAssetDefinition_NiagaraDataChannel::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.cpp, строка 20 · function

```
TSoftClassPtr<> UAssetDefinition_NiagaraDataChannel::GetAssetClass() const
```

Возвращает результат UNiagaraDataChannelAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UNiagaraDataChannelAsset::StaticClass()
```

<a id="sym-380523"></a>

## UAssetDefinition_NiagaraDataChannel::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.cpp, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraDataChannel::GetAssetCategories() const
```

AST · строки 25–29

```
27 Объявляет — static FAssetCategoryPath AssetPaths[] = { FAssetCategoryPath(EAssetCategoryPaths::FX, LOCTEXT("NiagaraDataChannel_SubCategory", "Advanced"), ECategoryMenuType::Section) };
28 Возвращает AssetPaths
```

<a id="sym-380524"></a>

## MenuExtension_NiagaraDataChannel::ExecuteMarkDependentCompilableAssetsDirty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.cpp, строка 35 · function

```
void MenuExtension_NiagaraDataChannel::ExecuteMarkDependentCompilableAssetsDirty(const FToolMenuContext & InContext)
```

AST · строки 35–39

```
37 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
38 Вызывает FNiagaraEditorUtilities::MarkDependentCompilableAssetsDirty(CBContext->LoadSelectedObjects<UObject>())
```

<a id="sym-380525"></a>

## MenuExtension_NiagaraDataChannel::__anond01986c20102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.cpp, строка 41 · function

```
MenuExtension_NiagaraDataChannel::__anond01986c20102
```

Лямбда AST · строки 41–61

```
41 Захват лямбды — []
42 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UNiagaraDataChannelAsset::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("MarkDependentCompilableAssetsDirtyLabel", "Mark Dependent Compilable Assets Dirty"); const TAttribute<FText> ToolTip = LOCTEXT("MarkDependentCompilableAssetsDirtyToolTip", "Finds all niagara assets which depend on this asset either directly or indirectly, and marks them dirty so they can be saved with the latest version."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteMarkDependentCompilableAssetsDirty); InSection.AddMenuEntry("MarkDependentCompilableAssetsDirty", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-380526"></a>

## MenuExtension_NiagaraDataChannel::__anond01986c20102::__anond01986c20202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.cpp, строка 43 · function

```
MenuExtension_NiagaraDataChannel::__anond01986c20102::__anond01986c20202()
```

Лямбда AST · строки 43–60

```
42 Захват лямбды — []
44 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
45 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UNiagaraDataChannelAsset::StaticClass());
47 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
48 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("MarkDependentCompilableAssetsDirtyLabel", "Mark Dependent Compilable Assets Dirty"); const TAttribute<FText> ToolTip = LOCTEXT("MarkDependentCompilableAssetsDirtyToolTip", "Finds all niagara assets which depend on this asset either directly or indirectly, and marks them dirty so they can be saved with the latest version."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteMarkDependentCompilableAssetsDirty); InSection.AddMenuEntry("MarkDependentCompilableAssetsDirty", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-380527"></a>

## MenuExtension_NiagaraDataChannel::__anond01986c20102::__anond01986c20202::__anond01986c20302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.cpp, строка 49 · function

```
MenuExtension_NiagaraDataChannel::__anond01986c20102::__anond01986c20202::__anond01986c20302(FToolMenuSection& InSection)
```

Лямбда AST · строки 49–59

```
48 Захват лямбды — []
51 Объявляет — const TAttribute<FText> Label = LOCTEXT("MarkDependentCompilableAssetsDirtyLabel", "Mark Dependent Compilable Assets Dirty");
52 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MarkDependentCompilableAssetsDirtyToolTip", "Finds all niagara assets which depend on this asset either directly or indirectly, and marks them dirty so they can be saved with the latest version.");
53 Объявляет — const FSlateIcon Icon = FSlateIcon();
55 Объявляет — FToolUIAction UIAction;
56 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteMarkDependentCompilableAssetsDirty)
57 Вызывает InSection.AddMenuEntry("MarkDependentCompilableAssetsDirty", Label, ToolTip, Icon, UIAction)
```

<a id="sym-380528"></a>

## UAssetDefinition_NiagaraDataChannel::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.h, строка 17 · function

```
FText UAssetDefinition_NiagaraDataChannel::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "NiagaraDataChannel", "Niagara Data Channel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetDefinition", "NiagaraDataChannel", "Niagara Data Channel")
```

<a id="sym-380529"></a>

## UAssetDefinition_NiagaraDataChannel::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_NiagaraDataChannel::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380521)

<a id="sym-380530"></a>

## UAssetDefinition_NiagaraDataChannel::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraDataChannel::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-380531"></a>

## UAssetDefinition_NiagaraDataChannel::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraDataChannel.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraDataChannel::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380523)

<a id="sym-380532"></a>

## UAssetDefinition_NiagaraEffectType::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.cpp, строка 12 · function

```
FLinearColor UAssetDefinition_NiagaraEffectType::GetAssetColor() const
```

AST · строки 12–15

```
14 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.EffectType")
```

<a id="sym-380533"></a>

## UAssetDefinition_NiagaraEffectType::PerformAssetDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.cpp, строка 17 · function

```
EAssetCommandResult UAssetDefinition_NiagaraEffectType::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 17–31

```
19 Если (DiffArgs.OldAsset == nullptr && DiffArgs.NewAsset == nullptr)
21   Возвращает EAssetCommandResult::Unhandled
24 Объявляет — const TSharedRef<SDetailsDiff> DetailsDiff = SDetailsDiff::CreateDiffWindow(DiffArgs.OldAsset, DiffArgs.NewAsset, DiffArgs.OldRevision, DiffArgs.NewRevision, UNiagaraEffectType::StaticClass());
26 Если (!FPackageName::IsTempPackage(DiffArgs.NewAsset->GetPackage()->GetName()))
28   Вызывает DetailsDiff->SetOutputObject(DiffArgs.NewAsset)
30 Возвращает EAssetCommandResult::Handled
```

<a id="sym-380534"></a>

## UAssetDefinition_NiagaraEffectType::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.cpp, строка 33 · function

```
EAssetCommandResult UAssetDefinition_NiagaraEffectType::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 33–42

```
35 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit || OpenArgs.OpenMethod == EAssetOpenMethod::View)
37   Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, OpenArgs.LoadObjects<UObject>())
38   Возвращает EAssetCommandResult::Handled
41 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-380535"></a>

## UAssetDefinition_NiagaraEffectType::GetAssetOpenSupport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.cpp, строка 44 · function

```
FAssetOpenSupport UAssetDefinition_NiagaraEffectType::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–48

```
46 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View)
```

<a id="sym-380536"></a>

## UAssetDefinition_NiagaraEffectType::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.h, строка 18 · function

```
FText UAssetDefinition_NiagaraEffectType::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NiagaraEffectType", "Niagara Effect Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NiagaraEffectType", "Niagara Effect Type")
```

<a id="sym-380537"></a>

## UAssetDefinition_NiagaraEffectType::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_NiagaraEffectType::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380532)

<a id="sym-380538"></a>

## UAssetDefinition_NiagaraEffectType::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraEffectType::GetAssetClass() const
```

Возвращает результат UNiagaraEffectType::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UNiagaraEffectType::StaticClass()
```

<a id="sym-380539"></a>

## UAssetDefinition_NiagaraEffectType::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraEffectType::GetAssetCategories() const
```

AST · строки 21–28

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::FX, NSLOCTEXT("Niagara", "NiagaraAssetSubMenu_Advanced", "Advanced"), ECategoryMenuType::Section) };
27 Возвращает Categories
```

<a id="sym-380540"></a>

## UAssetDefinition_NiagaraEffectType::PerformAssetDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.h, строка 29 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraEffectType::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380533)

<a id="sym-380541"></a>

## UAssetDefinition_NiagaraEffectType::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraEffectType::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380534)

<a id="sym-380542"></a>

## UAssetDefinition_NiagaraEffectType::GetAssetOpenSupport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEffectType.h, строка 31 · prototype

```
FAssetOpenSupport UAssetDefinition_NiagaraEffectType::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380535)

<a id="sym-380543"></a>

## UAssetDefinition_NiagaraEmitter::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.cpp, строка 28 · function

```
FLinearColor UAssetDefinition_NiagaraEmitter::GetAssetColor() const
```

AST · строки 28–31

```
30 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.Emitter")
```

<a id="sym-380544"></a>

## UAssetDefinition_NiagaraEmitter::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.cpp, строка 33 · function

```
EAssetCommandResult UAssetDefinition_NiagaraEmitter::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 33–47

```
35 Перебор — for (UNiagaraEmitter* Emitter : OpenArgs.LoadObjects<UNiagaraEmitter>())
37   Если (!Emitter->VersionToOpenInEditor.IsValid())
39     Записывает в Emitter->VersionToOpenInEditor значение Emitter->GetExposedVersion().VersionGuid
42   Объявляет — TSharedRef<FNiagaraSystemToolkit> SystemToolkit(new FNiagaraSystemToolkit());
43   Вызывает SystemToolkit->InitializeWithEmitter(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, *Emitter)
46 Возвращает EAssetCommandResult::Handled
```

<a id="sym-380545"></a>

## MenuExtension_NiagaraEmitter::ExecuteNewNiagaraSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.cpp, строка 54 · function

```
void MenuExtension_NiagaraEmitter::ExecuteNewNiagaraSystem(const FToolMenuContext & InContext)
```

AST · строки 54–91

```
56 Объявляет — const FString DefaultSuffix = TEXT("_System");
58 Объявляет — FNiagaraSystemViewModelOptions SystemOptions;
59 Записывает в SystemOptions.bCanModifyEmittersFromTimeline значение true
60 Записывает в SystemOptions.EditMode значение ENiagaraSystemViewModelEditMode::SystemAsset
62 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
64 Объявляет — TArray<UObject*> ObjectsToSync;
66 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
67 Перебор — for (UNiagaraEmitter* Emitter : CBContext->LoadSelectedObjects<UNiagaraEmitter>())
70   Объявляет — FString Name;
71   Объявляет — FString PackageName;
72   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Emitter->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
75   Объявляет — UNiagaraSystemFactoryNew* Factory = NewObject<UNiagaraSystemFactoryNew>();
76   Вызывает Factory->EmittersToAddToNewSystem.Add(FVersionedNiagaraEmitter(Emitter, Emitter->GetExposedVersion().VersionGuid))
77   Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), UNiagaraSystem::StaticClass(), Factory);
79   Объявляет — UNiagaraSystem* System = Cast<UNiagaraSystem>(NewAsset);
80   Если (System != nullptr)
82     Вызывает ObjectsToSync.Add(NewAsset)
86 Если (ObjectsToSync.Num() > 0)
88   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
89   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-380546"></a>

## MenuExtension_NiagaraEmitter::ExecuteCreateDuplicateParent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.cpp, строка 93 · function

```
void MenuExtension_NiagaraEmitter::ExecuteCreateDuplicateParent(const FToolMenuContext & InContext)
```

AST · строки 93–133

```
95 Объявляет — const FString DefaultSuffix = TEXT("_Parent");
97 Объявляет — TArray<UObject*> ObjectsToSync;
98 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
100 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
101 Перебор — for (UNiagaraEmitter* Emitter : CBContext->LoadSelectedObjects<UNiagaraEmitter>())
103   Объявляет — FString Name;
104   Объявляет — FString PackageName;
105   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Emitter->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
108   Объявляет — UNiagaraEmitter* NewEmitter = Cast<UNiagaraEmitter>(AssetToolsModule.Get().DuplicateAssetWithDialog(Name, FPackageName::GetLongPackagePath(PackageName), Emitter));
110   Если (NewEmitter != nullptr)
112     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(Emitter)
114     Вызывает NewEmitter->Modify()
115     Записывает в NewEmitter->bIsInheritable значение true
116     Вызывает NewEmitter->GetLatestEmitterData()->GraphSource->MarkNotSynchronized(TEXT("Emitter created"))
118     Вызывает Emitter->Modify()
119     Вызывает Emitter->SetParent(FVersionedNiagaraEmitter(NewEmitter, NewEmitter->GetExposedVersion().VersionGuid))
120     Вызывает Emitter->GetLatestEmitterData()->GraphSource->MarkNotSynchronized(TEXT("Emitter parent changed"))
122     Вызывает ObjectsToSync.Add(NewEmitter)
126 Если (ObjectsToSync.Num() > 0)
128   Вызывает AssetToolsModule.Get().OpenEditorForAssets(ObjectsToSync)
130   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
131   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-380547"></a>

## MenuExtension_NiagaraEmitter::ExecuteMarkDependentCompilableAssetsDirty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.cpp, строка 135 · function

```
void MenuExtension_NiagaraEmitter::ExecuteMarkDependentCompilableAssetsDirty(const FToolMenuContext & InContext)
```

AST · строки 135–139

```
137 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
138 Вызывает FNiagaraEditorUtilities::MarkDependentCompilableAssetsDirty(CBContext->LoadSelectedObjects<UObject>())
```

<a id="sym-380548"></a>

## MenuExtension_NiagaraEmitter::__anon80088f490102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.cpp, строка 141 · function

```
MenuExtension_NiagaraEmitter::__anon80088f490102
```

Лямбда AST · строки 141–183

```
141 Захват лямбды — []
142 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UNiagaraEmitter::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->bCanBeModified) { { const TAttribute<FText> Label = LOCTEXT("Emitter_NewNiagaraSystem", "Create Niagara System"); const TAttribute<FText> ToolTip = LOCTEXT("Emitter_NewNiagaraSystemTooltip", "Creates a niagara system using this emitter as a base."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UNiagaraSystem::StaticClass()); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewNiagaraSystem); InSection.AddMenuEntry("Emitter_NewNiagaraSystem", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("Emitter_CreateDuplicateParent", "Create Duplicate Parent"); const TAttribute<FText> ToolTip = LOCTEXT("Emitter_CreateDuplicateParentTooltip", "Duplicate this emitter and set this emitter's parent to the new emitter."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateDuplicateParent); InSection.AddMenuEntry("Emitter_CreateDuplicateParent", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("MarkDependentCompilableAssetsDirtyLabel", "Mark Dependent Compilable Assets Dirty"); const TAttribute<FText> ToolTip = LOCTEXT("MarkDependentCompilableAssetsDirtyToolTip", "Finds all niagara assets which depend on this asset either directly or indirectly, and marks them dirty so they can be saved with the latest version."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.DirtyBadge"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteMarkDependentCompilableAssetsDirty); InSection.AddMenuEntry("MarkDependentCompilableAssetsDirty", Label, ToolTip, Icon, UIAction); } } })); }))
```

<a id="sym-380549"></a>

## MenuExtension_NiagaraEmitter::__anon80088f490102::__anon80088f490202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.cpp, строка 143 · function

```
MenuExtension_NiagaraEmitter::__anon80088f490102::__anon80088f490202()
```

Лямбда AST · строки 143–182

```
142 Захват лямбды — []
144 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
145 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UNiagaraEmitter::StaticClass());
147 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
148 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->bCanBeModified) { { const TAttribute<FText> Label = LOCTEXT("Emitter_NewNiagaraSystem", "Create Niagara System"); const TAttribute<FText> ToolTip = LOCTEXT("Emitter_NewNiagaraSystemTooltip", "Creates a niagara system using this emitter as a base."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UNiagaraSystem::StaticClass()); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewNiagaraSystem); InSection.AddMenuEntry("Emitter_NewNiagaraSystem", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("Emitter_CreateDuplicateParent", "Create Duplicate Parent"); const TAttribute<FText> ToolTip = LOCTEXT("Emitter_CreateDuplicateParentTooltip", "Duplicate this emitter and set this emitter's parent to the new emitter."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateDuplicateParent); InSection.AddMenuEntry("Emitter_CreateDuplicateParent", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("MarkDependentCompilableAssetsDirtyLabel", "Mark Dependent Compilable Assets Dirty"); const TAttribute<FText> ToolTip = LOCTEXT("MarkDependentCompilableAssetsDirtyToolTip", "Finds all niagara assets which depend on this asset either directly or indirectly, and marks them dirty so they can be saved with the latest version."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.DirtyBadge"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteMarkDependentCompilableAssetsDirty); InSection.AddMenuEntry("MarkDependentCompilableAssetsDirty", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-380550"></a>

## MenuExtension_NiagaraEmitter::__anon80088f490102::__anon80088f490202::__anon80088f490302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.cpp, строка 149 · function

```
MenuExtension_NiagaraEmitter::__anon80088f490102::__anon80088f490202::__anon80088f490302(FToolMenuSection& InSection)
```

Лямбда AST · строки 149–181

```
148 Захват лямбды — []
150 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
151 Если (Context && Context->bCanBeModified)
154   Объявляет — const TAttribute<FText> Label = LOCTEXT("Emitter_NewNiagaraSystem", "Create Niagara System");
155   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Emitter_NewNiagaraSystemTooltip", "Creates a niagara system using this emitter as a base.");
156   Объявляет — const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UNiagaraSystem::StaticClass());
158   Объявляет — FToolUIAction UIAction;
159   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewNiagaraSystem)
160   Вызывает InSection.AddMenuEntry("Emitter_NewNiagaraSystem", Label, ToolTip, Icon, UIAction)
163   Объявляет — const TAttribute<FText> Label = LOCTEXT("Emitter_CreateDuplicateParent", "Create Duplicate Parent");
164   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Emitter_CreateDuplicateParentTooltip", "Duplicate this emitter and set this emitter's parent to the new emitter.");
165   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate");
167   Объявляет — FToolUIAction UIAction;
168   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateDuplicateParent)
169   Вызывает InSection.AddMenuEntry("Emitter_CreateDuplicateParent", Label, ToolTip, Icon, UIAction)
172   Объявляет — const TAttribute<FText> Label = LOCTEXT("MarkDependentCompilableAssetsDirtyLabel", "Mark Dependent Compilable Assets Dirty");
173   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MarkDependentCompilableAssetsDirtyToolTip", "Finds all niagara assets which depend on this asset either directly or indirectly, and marks them dirty so they can be saved with the latest version.");
174   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.DirtyBadge");
176   Объявляет — FToolUIAction UIAction;
177   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteMarkDependentCompilableAssetsDirty)
178   Вызывает InSection.AddMenuEntry("MarkDependentCompilableAssetsDirty", Label, ToolTip, Icon, UIAction)
```

<a id="sym-380551"></a>

## UAssetDefinition_NiagaraEmitter::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.h, строка 18 · function

```
FText UAssetDefinition_NiagaraEmitter::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NiagaraEmitter", "Niagara Emitter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NiagaraEmitter", "Niagara Emitter")
```

<a id="sym-380552"></a>

## UAssetDefinition_NiagaraEmitter::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_NiagaraEmitter::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380543)

<a id="sym-380553"></a>

## UAssetDefinition_NiagaraEmitter::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraEmitter::GetAssetClass() const
```

Возвращает результат UNiagaraEmitter::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UNiagaraEmitter::StaticClass()
```

<a id="sym-380554"></a>

## UAssetDefinition_NiagaraEmitter::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraEmitter::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::FX) };
24 Возвращает Categories
```

<a id="sym-380555"></a>

## UAssetDefinition_NiagaraEmitter::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraEmitter.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraEmitter::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380544)

<a id="sym-380556"></a>

## UAssetDefinition_NiagaraParameterCollection::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.cpp, строка 22 · function

```
FLinearColor UAssetDefinition_NiagaraParameterCollection::GetAssetColor() const
```

AST · строки 22–25

```
24 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.ParameterCollection")
```

<a id="sym-380557"></a>

## UAssetDefinition_NiagaraParameterCollection::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.cpp, строка 27 · function

```
EAssetCommandResult UAssetDefinition_NiagaraParameterCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 27–36

```
29 Перебор — for (UNiagaraParameterCollection* NPC : OpenArgs.LoadObjects<UNiagaraParameterCollection>())
31   Объявляет — TSharedRef< FNiagaraParameterCollectionToolkit > NewNiagaraNPCToolkit(new FNiagaraParameterCollectionToolkit());
32   Вызывает NewNiagaraNPCToolkit->Initialize(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, NPC)
35 Возвращает EAssetCommandResult::Handled
```

<a id="sym-380558"></a>

## MenuExtension_NiagaraParameterCollection::ExecuteCreateNewNPCI

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.cpp, строка 43 · function

```
void MenuExtension_NiagaraParameterCollection::ExecuteCreateNewNPCI(const FToolMenuContext & InContext)
```

AST · строки 43–55

```
45 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
47 Вызывает IAssetTools::Get().CreateAssetsFrom<UNiagaraParameterCollection>( CBContext->LoadSelectedObjects<UNiagaraParameterCollection>(), UNiagaraParameterCollectionInstance::StaticClass(), TEXT("_Inst"), [](UNiagaraParameterCollection* SourceObject) { UNiagaraParameterCollectionInstanceFactoryNew* Factory = NewObject<UNiagaraParameterCollectionInstanceFactoryNew>(); Factory->InitialParent = SourceObject; return Factory; } )
```

<a id="sym-380559"></a>

## MenuExtension_NiagaraParameterCollection::ExecuteCreateNewNPCI::__anon713c197c0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.cpp, строка 49 · function

```
MenuExtension_NiagaraParameterCollection::ExecuteCreateNewNPCI::__anon713c197c0102(UNiagaraParameterCollection* SourceObject)
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — []
50 Объявляет — UNiagaraParameterCollectionInstanceFactoryNew* Factory = NewObject<UNiagaraParameterCollectionInstanceFactoryNew>();
51 Записывает в Factory->InitialParent значение SourceObject
52 Возвращает Factory
```

<a id="sym-380560"></a>

## MenuExtension_NiagaraParameterCollection::__anon713c197c0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.cpp, строка 57 · function

```
MenuExtension_NiagaraParameterCollection::__anon713c197c0202
```

Лямбда AST · строки 57–77

```
57 Захват лямбды — []
58 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UNiagaraParameterCollection::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("NewNPC", "Create Niagara Parameter Collection Instance"); const TAttribute<FText> ToolTip = LOCTEXT("NewNPCTooltip", "Creates an instance of this Niagara Parameter Collection."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateNewNPCI); InSection.AddMenuEntry("Niagara_NewNPC", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-380561"></a>

## MenuExtension_NiagaraParameterCollection::__anon713c197c0202::__anon713c197c0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.cpp, строка 59 · function

```
MenuExtension_NiagaraParameterCollection::__anon713c197c0202::__anon713c197c0302()
```

Лямбда AST · строки 59–76

```
58 Захват лямбды — []
60 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
61 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UNiagaraParameterCollection::StaticClass());
63 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
64 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("NewNPC", "Create Niagara Parameter Collection Instance"); const TAttribute<FText> ToolTip = LOCTEXT("NewNPCTooltip", "Creates an instance of this Niagara Parameter Collection."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateNewNPCI); InSection.AddMenuEntry("Niagara_NewNPC", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-380562"></a>

## MenuExtension_NiagaraParameterCollection::__anon713c197c0202::__anon713c197c0302::__anon713c197c0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.cpp, строка 65 · function

```
MenuExtension_NiagaraParameterCollection::__anon713c197c0202::__anon713c197c0302::__anon713c197c0402(FToolMenuSection& InSection)
```

Лямбда AST · строки 65–75

```
64 Захват лямбды — []
67 Объявляет — const TAttribute<FText> Label = LOCTEXT("NewNPC", "Create Niagara Parameter Collection Instance");
68 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("NewNPCTooltip", "Creates an instance of this Niagara Parameter Collection.");
69 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor");
71 Объявляет — FToolUIAction UIAction;
72 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateNewNPCI)
73 Вызывает InSection.AddMenuEntry("Niagara_NewNPC", Label, ToolTip, Icon, UIAction)
```

<a id="sym-380563"></a>

## UAssetDefinition_NiagaraParameterCollection::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.h, строка 18 · function

```
FText UAssetDefinition_NiagaraParameterCollection::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NiagaraParameterCollection", "Niagara Parameter Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NiagaraParameterCollection", "Niagara Parameter Collection")
```

<a id="sym-380564"></a>

## UAssetDefinition_NiagaraParameterCollection::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_NiagaraParameterCollection::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380556)

<a id="sym-380565"></a>

## UAssetDefinition_NiagaraParameterCollection::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraParameterCollection::GetAssetClass() const
```

Возвращает результат UNiagaraParameterCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UNiagaraParameterCollection::StaticClass()
```

<a id="sym-380566"></a>

## UAssetDefinition_NiagaraParameterCollection::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraParameterCollection::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::FX, NSLOCTEXT("Niagara", "NiagaraAssetSubMenu_Advanced", "Advanced"), ECategoryMenuType::Section) };
24 Возвращает Categories
```

<a id="sym-380567"></a>

## UAssetDefinition_NiagaraParameterCollection::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollection.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraParameterCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380557)

<a id="sym-380568"></a>

## UAssetDefinition_NiagaraParameterCollectionInstance::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollectionInstance.cpp, строка 12 · function

```
FLinearColor UAssetDefinition_NiagaraParameterCollectionInstance::GetAssetColor() const
```

AST · строки 12–15

```
14 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.ParameterCollectionInstance")
```

<a id="sym-380569"></a>

## UAssetDefinition_NiagaraParameterCollectionInstance::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollectionInstance.cpp, строка 17 · function

```
EAssetCommandResult UAssetDefinition_NiagaraParameterCollectionInstance::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 17–26

```
19 Перебор — for (UNiagaraParameterCollectionInstance* Instance : OpenArgs.LoadObjects<UNiagaraParameterCollectionInstance>())
21   Объявляет — TSharedRef< FNiagaraParameterCollectionToolkit > NewNiagaraNPCToolkit(new FNiagaraParameterCollectionToolkit());
22   Вызывает NewNiagaraNPCToolkit->Initialize(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Instance)
25 Возвращает EAssetCommandResult::Handled
```

<a id="sym-380570"></a>

## UAssetDefinition_NiagaraParameterCollectionInstance::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollectionInstance.h, строка 18 · function

```
FText UAssetDefinition_NiagaraParameterCollectionInstance::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NiagaraParameterCollectionInstance", "Niagara Parameter Collection Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NiagaraParameterCollectionInstance", "Niagara Parameter Collection Instance")
```

<a id="sym-380571"></a>

## UAssetDefinition_NiagaraParameterCollectionInstance::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollectionInstance.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_NiagaraParameterCollectionInstance::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380568)

<a id="sym-380572"></a>

## UAssetDefinition_NiagaraParameterCollectionInstance::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollectionInstance.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraParameterCollectionInstance::GetAssetClass() const
```

Возвращает результат UNiagaraParameterCollectionInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UNiagaraParameterCollectionInstance::StaticClass()
```

<a id="sym-380573"></a>

## UAssetDefinition_NiagaraParameterCollectionInstance::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollectionInstance.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraParameterCollectionInstance::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::FX, NSLOCTEXT("Niagara", "NiagaraAssetSubMenu_Advanced", "Advanced"), ECategoryMenuType::Section) };
24 Возвращает Categories
```

<a id="sym-380574"></a>

## UAssetDefinition_NiagaraParameterCollectionInstance::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterCollectionInstance.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraParameterCollectionInstance::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380569)

<a id="sym-380575"></a>

## UAssetDefinition_NiagaraParameterDefinitions::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterDefinitions.cpp, строка 9 · function

```
FLinearColor UAssetDefinition_NiagaraParameterDefinitions::GetAssetColor() const
```

AST · строки 9–12

```
11 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.ParameterDefinitions")
```

<a id="sym-380576"></a>

## UAssetDefinition_NiagaraParameterDefinitions::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterDefinitions.cpp, строка 14 · function

```
EAssetCommandResult UAssetDefinition_NiagaraParameterDefinitions::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 14–23

```
16 Перебор — for (UNiagaraParameterDefinitions* ParameterDefinitions : OpenArgs.LoadObjects<UNiagaraParameterDefinitions>())
18   Объявляет — TSharedRef<FNiagaraParameterDefinitionsToolkit> NewNiagaraParameterDefinitionsToolkit(new FNiagaraParameterDefinitionsToolkit());
19   Вызывает NewNiagaraParameterDefinitionsToolkit->Initialize(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, ParameterDefinitions)
22 Возвращает EAssetCommandResult::Handled
```

<a id="sym-380577"></a>

## UAssetDefinition_NiagaraParameterDefinitions::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterDefinitions.h, строка 18 · function

```
FText UAssetDefinition_NiagaraParameterDefinitions::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NiagaraParameterDefinitions", "Niagara Parameter Definitions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NiagaraParameterDefinitions", "Niagara Parameter Definitions")
```

<a id="sym-380578"></a>

## UAssetDefinition_NiagaraParameterDefinitions::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterDefinitions.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_NiagaraParameterDefinitions::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380575)

<a id="sym-380579"></a>

## UAssetDefinition_NiagaraParameterDefinitions::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterDefinitions.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraParameterDefinitions::GetAssetClass() const
```

Возвращает результат UNiagaraParameterDefinitions::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UNiagaraParameterDefinitions::StaticClass()
```

<a id="sym-380580"></a>

## UAssetDefinition_NiagaraParameterDefinitions::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterDefinitions.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraParameterDefinitions::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::FX, NSLOCTEXT("Niagara", "NiagaraAssetSubMenu_Advanced", "Advanced"), ECategoryMenuType::Section) };
24 Возвращает Categories
```

<a id="sym-380581"></a>

## UAssetDefinition_NiagaraParameterDefinitions::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraParameterDefinitions.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraParameterDefinitions::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380576)

<a id="sym-380582"></a>

## UAssetDefinition_NiagaraScript::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.cpp, строка 22 · function

```
FLinearColor UAssetDefinition_NiagaraScript::GetAssetColor() const
```

AST · строки 22–25

```
24 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.Script")
```

<a id="sym-380583"></a>

## UAssetDefinition_NiagaraScript::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.cpp, строка 27 · function

```
FText UAssetDefinition_NiagaraScript::GetAssetDisplayName(const FAssetData & AssetData) const
```

AST · строки 27–53

```
29 Объявляет — static const FName NAME_Usage(TEXT("Usage"));
30 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult Usage = AssetData.TagsAndValues.FindTag(NAME_Usage);
32 Если (Usage.IsSet())
34   Объявляет — static const FString FunctionString(TEXT("Function"));
35   Объявляет — static const FString ModuleString(TEXT("Module"));
36   Объявляет — static const FString DynamicInputString(TEXT("DynamicInput"));
38   Если (Usage.GetValue() == FunctionString)
40     Возвращает FunctionScriptNameText
42   Иначе
42     Если (Usage.GetValue() == ModuleString)
44       Возвращает ModuleScriptNameText
46     Иначе
46       Если (Usage.GetValue() == DynamicInputString)
48         Возвращает DynamicInputScriptNameText
52 Возвращает Super::GetAssetDisplayName(AssetData)
```

<a id="sym-380584"></a>

## UAssetDefinition_NiagaraScript::GetAssetOpenSupport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.cpp, строка 55 · function

```
FAssetOpenSupport UAssetDefinition_NiagaraScript::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View)
```

<a id="sym-380585"></a>

## UAssetDefinition_NiagaraScript::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.cpp, строка 60 · function

```
EAssetCommandResult UAssetDefinition_NiagaraScript::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 60–69

```
62 Перебор — for (UNiagaraScript* Script : OpenArgs.LoadObjects<UNiagaraScript>())
64   Объявляет — TSharedRef<FNiagaraScriptToolkit> NewNiagaraScriptToolkit(new FNiagaraScriptToolkit());
65   Вызывает NewNiagaraScriptToolkit->Initialize(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Script)
68 Возвращает EAssetCommandResult::Handled
```

<a id="sym-380586"></a>

## MenuExtension_NiagaraScript::ExecuteMarkDependentCompilableAssetsDirty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.cpp, строка 76 · function

```
void MenuExtension_NiagaraScript::ExecuteMarkDependentCompilableAssetsDirty(const FToolMenuContext & InContext)
```

AST · строки 76–80

```
78 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
79 Вызывает FNiagaraEditorUtilities::MarkDependentCompilableAssetsDirty(CBContext->LoadSelectedObjects<UObject>())
```

<a id="sym-380587"></a>

## MenuExtension_NiagaraScript::__anon783363840102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.cpp, строка 82 · function

```
MenuExtension_NiagaraScript::__anon783363840102
```

Лямбда AST · строки 82–102

```
82 Захват лямбды — []
83 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UNiagaraScript::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("MarkDependentCompilableAssetsDirtyLabel", "Mark Dependent Compilable Assets Dirty"); const TAttribute<FText> ToolTip = LOCTEXT("MarkDependentCompilableAssetsDirtyToolTip", "Finds all niagara assets which depend on this asset either directly or indirectly, and marks them dirty so they can be saved with the latest version."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.DirtyBadge"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteMarkDependentCompilableAssetsDirty); InSection.AddMenuEntry("MarkDependentCompilableAssetsDirty", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-380588"></a>

## MenuExtension_NiagaraScript::__anon783363840102::__anon783363840202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.cpp, строка 84 · function

```
MenuExtension_NiagaraScript::__anon783363840102::__anon783363840202()
```

Лямбда AST · строки 84–101

```
83 Захват лямбды — []
85 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
86 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UNiagaraScript::StaticClass());
88 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
89 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("MarkDependentCompilableAssetsDirtyLabel", "Mark Dependent Compilable Assets Dirty"); const TAttribute<FText> ToolTip = LOCTEXT("MarkDependentCompilableAssetsDirtyToolTip", "Finds all niagara assets which depend on this asset either directly or indirectly, and marks them dirty so they can be saved with the latest version."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.DirtyBadge"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteMarkDependentCompilableAssetsDirty); InSection.AddMenuEntry("MarkDependentCompilableAssetsDirty", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-380589"></a>

## MenuExtension_NiagaraScript::__anon783363840102::__anon783363840202::__anon783363840302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.cpp, строка 90 · function

```
MenuExtension_NiagaraScript::__anon783363840102::__anon783363840202::__anon783363840302(FToolMenuSection& InSection)
```

Лямбда AST · строки 90–100

```
89 Захват лямбды — []
92 Объявляет — const TAttribute<FText> Label = LOCTEXT("MarkDependentCompilableAssetsDirtyLabel", "Mark Dependent Compilable Assets Dirty");
93 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MarkDependentCompilableAssetsDirtyToolTip", "Finds all niagara assets which depend on this asset either directly or indirectly, and marks them dirty so they can be saved with the latest version.");
94 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.DirtyBadge");
96 Объявляет — FToolUIAction UIAction;
97 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteMarkDependentCompilableAssetsDirty)
98 Вызывает InSection.AddMenuEntry("MarkDependentCompilableAssetsDirty", Label, ToolTip, Icon, UIAction)
```

<a id="sym-380590"></a>

## UAssetDefinition_NiagaraScript::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.h, строка 28 · function

```
FText UAssetDefinition_NiagaraScript::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NiagaraScript", "Niagara Script". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NiagaraScript", "Niagara Script")
```

<a id="sym-380591"></a>

## UAssetDefinition_NiagaraScript::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.h, строка 29 · prototype

```
FText UAssetDefinition_NiagaraScript::GetAssetDisplayName(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380583)

<a id="sym-380592"></a>

## UAssetDefinition_NiagaraScript::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.h, строка 30 · prototype

```
FLinearColor UAssetDefinition_NiagaraScript::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380582)

<a id="sym-380593"></a>

## UAssetDefinition_NiagaraScript::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.h, строка 31 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraScript::GetAssetClass() const
```

Возвращает результат UNiagaraScript::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает UNiagaraScript::StaticClass()
```

<a id="sym-380594"></a>

## UAssetDefinition_NiagaraScript::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.h, строка 32 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraScript::GetAssetCategories() const
```

AST · строки 32–36

```
34 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::FX, NSLOCTEXT("Niagara", "NiagaraAssetSubMenu_Script", "Script"), ECategoryMenuType::Section) };
35 Возвращает Categories
```

<a id="sym-380595"></a>

## UAssetDefinition_NiagaraScript::GetAssetOpenSupport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.h, строка 38 · prototype

```
FAssetOpenSupport UAssetDefinition_NiagaraScript::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380584)

<a id="sym-380596"></a>

## UAssetDefinition_NiagaraScript::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraScript.h, строка 39 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraScript::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380585)

<a id="sym-380597"></a>

## UAssetDefinition_NiagaraSimCache::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.cpp, строка 21 · function

```
FLinearColor UAssetDefinition_NiagaraSimCache::GetAssetColor() const
```

AST · строки 21–24

```
23 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.SimCache").ToFColor(true)
```

<a id="sym-380598"></a>

## UAssetDefinition_NiagaraSimCache::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.cpp, строка 26 · function

```
EAssetCommandResult UAssetDefinition_NiagaraSimCache::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 26–35

```
28 Перебор — for (UNiagaraSimCache* SimCache : OpenArgs.LoadObjects<UNiagaraSimCache>())
30   Объявляет — const TSharedRef< FNiagaraSimCacheToolkit > NewNiagaraSimCacheToolkit(new FNiagaraSimCacheToolkit());
31   Вызывает NewNiagaraSimCacheToolkit->Initialize(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, SimCache)
34 Возвращает EAssetCommandResult::Handled
```

<a id="sym-380599"></a>

## MenuExtension_NiagaraSimCache::ExportToDisk

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.cpp, строка 42 · function

```
void MenuExtension_NiagaraSimCache::ExportToDisk(const FToolMenuContext & InContext)
```

AST · строки 42–47

```
44 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
45 Объявляет — TArray<UNiagaraSimCache*> Assets = CBContext->LoadSelectedObjects<UNiagaraSimCache>();
46 Вызывает FNiagaraEditorSimCacheUtils::ExportToDisk(Assets)
```

<a id="sym-380600"></a>

## MenuExtension_NiagaraSimCache::__anona6ea824c0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.cpp, строка 49 · function

```
MenuExtension_NiagaraSimCache::__anona6ea824c0102
```

Лямбда AST · строки 49–69

```
49 Захват лямбды — []
50 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped("Niagara SimCache"); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UNiagaraSimCache::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("ExportToDisk", "Export To Disk"); const TAttribute<FText> ToolTip = LOCTEXT("ExportToDiskTooltip", "Exports the raw data for each frame to disk. Note that data from data interfaces is only exported if they implement support for it."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExportToDisk); InSection.AddMenuEntry("ExportToDisk", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-380601"></a>

## MenuExtension_NiagaraSimCache::__anona6ea824c0102::__anona6ea824c0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.cpp, строка 51 · function

```
MenuExtension_NiagaraSimCache::__anona6ea824c0102::__anona6ea824c0202()
```

Лямбда AST · строки 51–68

```
50 Захват лямбды — []
52 Объявляет — FToolMenuOwnerScoped OwnerScoped("Niagara SimCache");
53 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UNiagaraSimCache::StaticClass());
55 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
56 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("ExportToDisk", "Export To Disk"); const TAttribute<FText> ToolTip = LOCTEXT("ExportToDiskTooltip", "Exports the raw data for each frame to disk. Note that data from data interfaces is only exported if they implement support for it."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExportToDisk); InSection.AddMenuEntry("ExportToDisk", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-380602"></a>

## MenuExtension_NiagaraSimCache::__anona6ea824c0102::__anona6ea824c0202::__anona6ea824c0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.cpp, строка 57 · function

```
MenuExtension_NiagaraSimCache::__anona6ea824c0102::__anona6ea824c0202::__anona6ea824c0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 57–67

```
56 Захват лямбды — []
59 Объявляет — const TAttribute<FText> Label = LOCTEXT("ExportToDisk", "Export To Disk");
60 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ExportToDiskTooltip", "Exports the raw data for each frame to disk. Note that data from data interfaces is only exported if they implement support for it.");
61 Объявляет — const FSlateIcon Icon = FSlateIcon();
63 Объявляет — FToolUIAction UIAction;
64 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExportToDisk)
65 Вызывает InSection.AddMenuEntry("ExportToDisk", Label, ToolTip, Icon, UIAction)
```

<a id="sym-380603"></a>

## UAssetDefinition_NiagaraSimCache::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.h, строка 18 · function

```
FText UAssetDefinition_NiagaraSimCache::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NiagaraSimCache", "Niagara Simulation Cache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NiagaraSimCache", "Niagara Simulation Cache")
```

<a id="sym-380604"></a>

## UAssetDefinition_NiagaraSimCache::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_NiagaraSimCache::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380597)

<a id="sym-380605"></a>

## UAssetDefinition_NiagaraSimCache::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraSimCache::GetAssetClass() const
```

Возвращает результат UNiagaraSimCache::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UNiagaraSimCache::StaticClass()
```

<a id="sym-380606"></a>

## UAssetDefinition_NiagaraSimCache::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraSimCache::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::FX, NSLOCTEXT("Niagara", "NiagaraAssetSubMenu_Advanced", "Advanced"), ECategoryMenuType::Section) };
24 Возвращает Categories
```

<a id="sym-380607"></a>

## UAssetDefinition_NiagaraSimCache::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSimCache.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraSimCache::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380598)

<a id="sym-380608"></a>

## UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraStatelessEmitterTemplate.cpp, строка 20 · function

```
FText UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NiagaraStatelessEmitterTemplate", "Niagara Lightweight Emitter Template". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NiagaraStatelessEmitterTemplate", "Niagara Lightweight Emitter Template")
```

<a id="sym-380609"></a>

## UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraStatelessEmitterTemplate.cpp, строка 25 · function

```
FLinearColor UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetColor() const
```

AST · строки 25–28

```
27 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.StatelessEmitterTemplate").ToFColor(true)
```

<a id="sym-380610"></a>

## UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraStatelessEmitterTemplate.cpp, строка 30 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetClass() const
```

Возвращает результат UNiagaraStatelessEmitterTemplate::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UNiagaraStatelessEmitterTemplate::StaticClass()
```

<a id="sym-380611"></a>

## UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraStatelessEmitterTemplate.cpp, строка 35 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetCategories() const
```

AST · строки 35–39

```
37 Объявляет — static const auto Categories = { EAssetCategoryPaths::FX / NSLOCTEXT("Niagara", "NiagaraAssetSubMenu_Advanced", "Advanced") };
38 Возвращает Categories
```

<a id="sym-380612"></a>

## UAssetDefinition_NiagaraStatelessEmitterTemplate::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraStatelessEmitterTemplate.cpp, строка 41 · function

```
EAssetCommandResult UAssetDefinition_NiagaraStatelessEmitterTemplate::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 41–50

```
43 Перебор — for (UNiagaraStatelessEmitterTemplate* EmitterTemplate : OpenArgs.LoadObjects<UNiagaraStatelessEmitterTemplate>())
45   Объявляет — const TSharedRef<FNiagaraStatelessEmitterTemplateToolkit> NewToolkit(new FNiagaraStatelessEmitterTemplateToolkit());
46   Вызывает NewToolkit->Initialize(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, EmitterTemplate)
49 Возвращает EAssetCommandResult::Handled
```

<a id="sym-380613"></a>

## UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraStatelessEmitterTemplate.h, строка 17 · prototype

```
FText UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380608)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-380614"></a>

## UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraStatelessEmitterTemplate.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380609)

<a id="sym-380615"></a>

## UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraStatelessEmitterTemplate.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380610)

<a id="sym-380616"></a>

## UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraStatelessEmitterTemplate.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraStatelessEmitterTemplate::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380611)

<a id="sym-380617"></a>

## UAssetDefinition_NiagaraStatelessEmitterTemplate::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraStatelessEmitterTemplate.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraStatelessEmitterTemplate::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380612)

<a id="sym-380618"></a>

## UAssetDefinition_NiagaraSystem::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSystem.cpp, строка 10 · function

```
FLinearColor UAssetDefinition_NiagaraSystem::GetAssetColor() const
```

AST · строки 10–13

```
12 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.System")
```

<a id="sym-380619"></a>

## UAssetDefinition_NiagaraSystem::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSystem.cpp, строка 15 · function

```
EAssetCommandResult UAssetDefinition_NiagaraSystem::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 15–24

```
17 Перебор — for (UNiagaraSystem* System : OpenArgs.LoadObjects<UNiagaraSystem>())
19   Объявляет — TSharedRef<FNiagaraSystemToolkit> NiagaraSystemToolkit = MakeShared<FNiagaraSystemToolkit>();
20   Вызывает NiagaraSystemToolkit->InitializeWithSystem(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, *System)
23 Возвращает EAssetCommandResult::Handled
```

<a id="sym-380620"></a>

## UAssetDefinition_NiagaraSystem::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSystem.h, строка 18 · function

```
FText UAssetDefinition_NiagaraSystem::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NiagaraSystem", "Niagara System". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NiagaraSystem", "Niagara System")
```

<a id="sym-380621"></a>

## UAssetDefinition_NiagaraSystem::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSystem.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_NiagaraSystem::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380618)

<a id="sym-380622"></a>

## UAssetDefinition_NiagaraSystem::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSystem.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraSystem::GetAssetClass() const
```

Возвращает результат UNiagaraSystem::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UNiagaraSystem::StaticClass()
```

<a id="sym-380623"></a>

## UAssetDefinition_NiagaraSystem::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSystem.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraSystem::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { EAssetCategoryPaths::Basic, EAssetCategoryPaths::FX };
24 Возвращает Categories
```

<a id="sym-380624"></a>

## UAssetDefinition_NiagaraSystem::OpenAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraSystem.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraSystem::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380619)

<a id="sym-380625"></a>

## UAssetDefinition_NiagaraValidationRuleSet::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraValidationRuleSet.cpp, строка 9 · function

```
FLinearColor UAssetDefinition_NiagaraValidationRuleSet::GetAssetColor() const
```

AST · строки 9–12

```
11 Возвращает FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.AssetColors.ValidationRuleSet")
```

<a id="sym-380626"></a>

## UAssetDefinition_NiagaraValidationRuleSet::PerformAssetDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraValidationRuleSet.cpp, строка 14 · function

```
EAssetCommandResult UAssetDefinition_NiagaraValidationRuleSet::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 14–28

```
16 Если (DiffArgs.OldAsset == nullptr && DiffArgs.NewAsset == nullptr)
18   Возвращает EAssetCommandResult::Unhandled
21 Объявляет — const TSharedRef<SDetailsDiff> DetailsDiff = SDetailsDiff::CreateDiffWindow(DiffArgs.OldAsset, DiffArgs.NewAsset, DiffArgs.OldRevision, DiffArgs.NewRevision, UNiagaraValidationRuleSet::StaticClass());
23 Если (!FPackageName::IsTempPackage(DiffArgs.NewAsset->GetPackage()->GetName()))
25   Вызывает DetailsDiff->SetOutputObject(DiffArgs.NewAsset)
27 Возвращает EAssetCommandResult::Handled
```

<a id="sym-380627"></a>

## UAssetDefinition_NiagaraValidationRuleSet::GetAssetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraValidationRuleSet.h, строка 18 · function

```
FText UAssetDefinition_NiagaraValidationRuleSet::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NiagaraValidationRuleSet", "Niagara Validation Rule Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NiagaraValidationRuleSet", "Niagara Validation Rule Set")
```

<a id="sym-380628"></a>

## UAssetDefinition_NiagaraValidationRuleSet::GetAssetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraValidationRuleSet.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_NiagaraValidationRuleSet::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380625)

<a id="sym-380629"></a>

## UAssetDefinition_NiagaraValidationRuleSet::GetAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraValidationRuleSet.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NiagaraValidationRuleSet::GetAssetClass() const
```

Возвращает результат UNiagaraValidationRuleSet::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UNiagaraValidationRuleSet::StaticClass()
```

<a id="sym-380630"></a>

## UAssetDefinition_NiagaraValidationRuleSet::GetAssetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraValidationRuleSet.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NiagaraValidationRuleSet::GetAssetCategories() const
```

AST · строки 21–28

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::FX, NSLOCTEXT("Niagara", "NiagaraAssetSubMenu_Advanced", "Advanced"), ECategoryMenuType::Section) };
27 Возвращает Categories
```

<a id="sym-380631"></a>

## UAssetDefinition_NiagaraValidationRuleSet::PerformAssetDiff

Plugins/FX/Niagara/Source/NiagaraEditor/Private/AssetDefinitions/AssetDefinition_NiagaraValidationRuleSet.h, строка 29 · prototype

```
EAssetCommandResult UAssetDefinition_NiagaraValidationRuleSet::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380626)

<a id="sym-380632"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNiagaraDumpBytecodeCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-380633"></a>

## UNiagaraDumpByteCodeCommandlet::UNiagaraDumpByteCodeCommandlet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 27 · function

```
UNiagaraDumpByteCodeCommandlet::UNiagaraDumpByteCodeCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–30

```
28 Инициализирует — : Super(ObjectInitializer)
29 Пустое тело функции.
```

<a id="sym-380634"></a>

## UNiagaraDumpByteCodeCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 32 · function

```
int32 UNiagaraDumpByteCodeCommandlet::Main(const FString & Params)
```

AST · строки 32–101

```
34 Объявляет — TArray<FString> Tokens;
35 Объявляет — TArray<FString> Switches;
37 Вызывает ParseCommandLine(*Params, Tokens, Switches)
39 Если (!FParse::Value(*Params, TEXT("AuditOutputFolder="), AuditOutputFolder))
42   Записывает в AuditOutputFolder значение FPaths::ProjectSavedDir() / TEXT("Audit")
46 Обновляет AuditOutputFolder операцией /= с FDateTime::Now().ToString()
48 Вызывает FParse::Value(*Params, TEXT("FilterCollection="), FilterCollection)
51 Объявляет — FString PackagePathsString;
52 Если (FParse::Value(*Params, TEXT("PackagePaths="), PackagePathsString, false))
54   Объявляет — TArray<FString> PackagePathsStrings;
55   Вызывает PackagePathsString.ParseIntoArray(PackagePathsStrings, TEXT(","))
56   Перебор — for (const FString& v : PackagePathsStrings)
58     Вызывает PackagePaths.Add(FName(v))
62 Если (PackagePaths.Num() == 0)
64   Вызывает PackagePaths.Add(FName(TEXT("/Game")))
67 Если (Switches.Contains("IncludeDev"))
69   Записывает в IncludeDeveloperFolder значение true
72 Если (Switches.Contains("COOKED"))
74   Записывает в ForceBakedRapidIteration значение true
75   Записывает в ForceAttributeTrimming значение true
78 Если (Switches.Contains("BAKED"))
80   Записывает в ForceBakedRapidIteration значение true
83 Если (Switches.Contains("TRIMMED"))
85   Записывает в ForceAttributeTrimming значение true
88 Если (Switches.Contains("HLSL"))
90   Записывает в DumpTranslatedHlsl значение true
93 Если (Switches.Contains("GPU"))
95   Записывает в DumpGpuScripts значение true
98 Вызывает ProcessNiagaraScripts()
100 Возвращает 0
```

<a id="sym-380635"></a>

## UNiagaraDumpByteCodeCommandlet::ProcessBatch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 103 · function

```
void UNiagaraDumpByteCodeCommandlet::ProcessBatch(TArray<FAssetData> & BatchAssets)
```

AST · строки 103–250

```
105 Объявляет — const UEnum* UsageEnum = StaticEnum<ENiagaraScriptUsage>();
106 Объявляет — const int32 BatchSize = BatchAssets.Num();
108 Объявляет — TArray<TObjectPtr<UNiagaraSystem>> LoadedSystems;
109 Объявляет — TArray<TObjectPtr<UNiagaraSystem>> PendingSystems;
110 Объявляет — TArray<TObjectPtr<UNiagaraSystem>> CompiledSystems;
111 Объявляет — TArray<TObjectPtr<UNiagaraSystem>> CompletedSystems;
113 Вызывает LoadedSystems.Reserve(BatchSize)
114 Вызывает PendingSystems.Reserve(BatchSize)
115 Вызывает CompiledSystems.Reserve(BatchSize)
116 Вызывает CompletedSystems.Reserve(BatchSize)
119 Перебор — for (const FAssetData& AssetIt : BatchAssets)
121   Объявляет — const FString SystemName = AssetIt.GetObjectPathString();
122   Объявляет — FNameBuilder PackageNameBuilder(AssetIt.PackageName);
124   Если (UPackage* Package = ::LoadPackage(nullptr, *PackageNameBuilder, LOAD_None))
126     Объявляет — FNameBuilder ShortSystemNameBuilder(AssetIt.AssetName);
128     Вызывает Package->FullyLoad()
130     Если (UNiagaraSystem* NiagaraSystem = FindObject<UNiagaraSystem>(Package, *ShortSystemNameBuilder))
132       Вызывает LoadedSystems.Emplace(NiagaraSystem)
135   Иначе
137     Вызывает UE_LOGF(LogNiagaraDumpBytecodeCommandlet, Warning, "Failed to load package %ls processing %ls", *PackageNameBuilder, *SystemName)
138     Переходит к следующей итерации — continue;
142 Объявляет — bool bProcessing = true;
144 Объявляет — auto AdvanceSystems = [](TArray<TObjectPtr<UNiagaraSystem>>& InSystems, TArray<TObjectPtr<UNiagaraSystem>>& OutSystems, TFunction<bool(UNiagaraSystem*)> Op) -> void { while (!InSystems.IsEmpty()) { for (int32 InIt = 0; InIt < InSystems.Num(); ++InIt) { UNiagaraSystem* InSystem = InSystems[InIt]; if (Op(InSystem)) { InSystems.RemoveAt(InIt, EAllowShrinking::No); OutSystems.Add(InSystem); } } FAssetCompilingManager::Get().ProcessAsyncTasks(true); } };
162 Вызывает AdvanceSystems(LoadedSystems, PendingSystems, [](UNiagaraSystem* System) -> bool { return !System->HasActiveCompilations() || System->PollForCompilationComplete(); })
167 Вызывает AdvanceSystems(PendingSystems, CompiledSystems, [this](UNiagaraSystem* System) -> bool { if (ForceBakedRapidIteration || ForceAttributeTrimming) { if (ForceBakedRapidIteration) { System->SetBakeOutRapidIterationOnCook(true); } if (ForceAttributeTrimming) { System->SetTrimAttributesOnCook(true); } System->RequestCompile(true); } return true; })
186 Вызывает AdvanceSystems(CompiledSystems, CompletedSystems, [](UNiagaraSystem* System) -> bool { return System->PollForCompilationComplete(); })
191 Перебор — for (UNiagaraSystem* NiagaraSystem : CompletedSystems)
193   Объявляет — const FString SystemPathName = NiagaraSystem->GetPathName();
194   Объявляет — const FString HashedPathName = FString::Printf(TEXT("%08x"), GetTypeHash(SystemPathName));
196   Вызывает IFileManager::Get().MakeDirectory(*(AuditOutputFolder / HashedPathName))
197   Вызывает DumpByteCode(NiagaraSystem->GetSystemSpawnScript(), SystemPathName, HashedPathName, TEXT("SystemSpawnScript"))
198   Вызывает DumpByteCode(NiagaraSystem->GetSystemUpdateScript(), SystemPathName, HashedPathName, TEXT("SystemUpdateScript"))
200   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem->GetEmitterHandles())
202     Если (!EmitterHandle.GetIsEnabled())
204       Переходит к следующей итерации — continue;
207     Если (FVersionedNiagaraEmitterData* Emitter = EmitterHandle.GetEmitterData())
209       Объявляет — const bool bCpuTarget = Emitter->SimTarget == ENiagaraSimTarget::CPUSim;
211       Если (bCpuTarget || DumpGpuScripts)
213         Объявляет — FString EmitterName = EmitterHandle.GetUniqueInstanceName();
216         Объявляет — const int32 MaxEmitterNameLength = 64;
217         Если (EmitterName.Len() > MaxEmitterNameLength)
219           Вызывает UE_LOGF(LogNiagaraDumpBytecodeCommandlet, Warning, "Emitter encountered with excessively long unique name: System: %ls - Unique Emitter: %ls", *NiagaraSystem->GetFullName(), *EmitterName)
220           Вызывает EmitterName.MidInline(0, MaxEmitterNameLength)
223         Вызывает IFileManager::Get().MakeDirectory(*(AuditOutputFolder / HashedPathName / EmitterName))
225         Если (bCpuTarget)
227           Объявляет — TArray<UNiagaraScript*> EmitterScripts;
228           Вызывает Emitter->GetScripts(EmitterScripts)
230           Перебор — for (const auto* EmitterScript : EmitterScripts)
232             Вызывает DumpByteCode(EmitterScript, SystemPathName, HashedPathName, EmitterName / UsageEnum->GetNameStringByValue(static_cast<int64>(EmitterScript->GetUsage())))
235         Иначе
237           Если (const UNiagaraScript* GPUComputeScript = Emitter->GetGPUComputeScript())
239             Объявляет — const FString UsageName = UsageEnum->GetNameStringByValue(static_cast<int64>(GPUComputeScript->GetUsage()));
241             Вызывает DumpShaderScript(GPUComputeScript, SystemPathName, HashedPathName, EmitterName / UsageName)
249 Вызывает ::CollectGarbage(RF_NoFlags)
```

<a id="sym-380636"></a>

## UNiagaraDumpByteCodeCommandlet::ProcessBatch::__anonc7e9f94b0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 145 · function

```
void UNiagaraDumpByteCodeCommandlet::ProcessBatch::__anonc7e9f94b0102(TArray<TObjectPtr<UNiagaraSystem>>& InSystems, TArray<TObjectPtr<UNiagaraSystem>>& OutSystems, TFunction<bool(UNiagaraSystem*)> Op)
```

Лямбда AST · строки 145–160

```
144 Захват лямбды — []
146 Цикл с условием — while (!InSystems.IsEmpty())
148   Цикл — for (int32 InIt = 0; InIt < InSystems.Num(); ++InIt)
150     Объявляет — UNiagaraSystem* InSystem = InSystems[InIt];
151     Если (Op(InSystem))
153       Вызывает InSystems.RemoveAt(InIt, EAllowShrinking::No)
154       Вызывает OutSystems.Add(InSystem)
158   Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks(true)
```

<a id="sym-380637"></a>

## UNiagaraDumpByteCodeCommandlet::ProcessBatch::__anonc7e9f94b0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 163 · function

```
bool UNiagaraDumpByteCodeCommandlet::ProcessBatch::__anonc7e9f94b0202(UNiagaraSystem* System)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — []
164 Возвращает !System->HasActiveCompilations() || System->PollForCompilationComplete()
```

<a id="sym-380638"></a>

## UNiagaraDumpByteCodeCommandlet::ProcessBatch::__anonc7e9f94b0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 168 · function

```
bool UNiagaraDumpByteCodeCommandlet::ProcessBatch::__anonc7e9f94b0302(UNiagaraSystem* System)
```

Лямбда AST · строки 168–184

```
167 Захват лямбды — [this]
169 Если (ForceBakedRapidIteration || ForceAttributeTrimming)
171   Если (ForceBakedRapidIteration)
173     Вызывает System->SetBakeOutRapidIterationOnCook(true)
175   Если (ForceAttributeTrimming)
177     Вызывает System->SetTrimAttributesOnCook(true)
180   Вызывает System->RequestCompile(true)
183 Возвращает true
```

<a id="sym-380639"></a>

## UNiagaraDumpByteCodeCommandlet::ProcessBatch::__anonc7e9f94b0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 187 · function

```
bool UNiagaraDumpByteCodeCommandlet::ProcessBatch::__anonc7e9f94b0402(UNiagaraSystem* System)
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — []
188 Возвращает System->PollForCompilationComplete()
```

<a id="sym-380640"></a>

## UNiagaraDumpByteCodeCommandlet::ProcessNiagaraScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 252 · function

```
void UNiagaraDumpByteCodeCommandlet::ProcessNiagaraScripts()
```

AST · строки 252–399

```
254 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
255 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
256 Вызывает AssetRegistry.SearchAllAssets(true)
258 Объявляет — FARFilter Filter;
259 Записывает в Filter.PackagePaths значение PackagePaths
260 Записывает в Filter.bRecursivePaths значение true
262 Вызывает Filter.ClassPaths.Add(UNiagaraSystem::StaticClass()->GetClassPathName())
263 Если (!FilterCollection.IsEmpty())
265   Объявляет — ICollectionManager& CollectionManager = FCollectionManagerModule::GetModule().Get();
266   Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
267   Объявляет — FName CollectionName;
268   Объявляет — ECollectionShareType::Type ShareType = ECollectionShareType::CST_All;
269   Если (CollectionManager.TryParseCollectionPath(FilterCollection, &CollectionContainer, &CollectionName, &ShareType))
271     Вызывает CollectionContainer->GetObjectsInCollection(CollectionName, ShareType, Filter.SoftObjectPaths, ECollectionRecursionFlags::SelfAndChildren)
275 Объявляет — TArray<FAssetData> AssetList;
276 Вызывает AssetRegistry.GetAssets(Filter, AssetList)
278 Объявляет — const double StartProcessNiagaraSystemsTime = FPlatformTime::Seconds();
279 Объявляет — constexpr uint32 BatchPackageCount = 256;
281 Объявляет — TArray<FAssetData> BatchAssets;
284 Объявляет — const FString DevelopersFolder = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir().LeftChop(1));
285 Перебор — for (const FAssetData& AssetIt : AssetList)
287   Если (!IncludeDeveloperFolder && AssetIt.PackageName.ToString().StartsWith(DevelopersFolder))
290     Переходит к следующей итерации — continue;
293   Если (BatchAssets.Num() >= BatchPackageCount)
295     Вызывает ProcessBatch(BatchAssets)
296     Вызывает BatchAssets.Reset()
299   Вызывает BatchAssets.Add(AssetIt)
302 Если (!BatchAssets.IsEmpty())
304   Вызывает ProcessBatch(BatchAssets)
305   Вызывает BatchAssets.Reset()
309 Вызывает ScriptMetaData.StableSort([](const FScriptMetaData& Lhs, const FScriptMetaData& Rhs) { return Lhs.FullName.Compare(Rhs.FullName, ESearchCase::IgnoreCase) < 0; })
316 Объявляет — const FString MetaDataFileName = AuditOutputFolder / TEXT("NiagaraScripts.xml");
317 Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*MetaDataFileName));
318 Если (FileArchive)
320   Объявляет — TUniquePtr<FOutputDeviceArchiveWrapper> OutputStream(new FOutputDeviceArchiveWrapper(FileArchive.Get()));
321   Если (OutputStream)
323     Вызывает OutputStream->Log(TEXT("<?xml version='1.0' ?>"))
324     Вызывает OutputStream->Log(TEXT("<Scripts>"))
325     Перебор — for (const auto& MetaData : ScriptMetaData)
327       Вызывает OutputStream->Log(TEXT("\t<Script>"))
328       Вызывает OutputStream->Logf(TEXT("\t\t<Hash>%s</Hash>"), *MetaData.SystemHash)
329       Вызывает OutputStream->Logf(TEXT("\t\t<Name>%s</Name>"), *MetaData.FullName)
330       Вызывает OutputStream->Logf(TEXT("\t\t<OpCount>%d</OpCount>"), MetaData.OpCount)
331       Вызывает OutputStream->Logf(TEXT("\t\t<RegisterCount>%d</RegisterCount>"), MetaData.RegisterCount)
332       Вызывает OutputStream->Logf(TEXT("\t\t<ConstantCount>%d</ConstantCount>"), MetaData.ConstantCount)
333       Вызывает OutputStream->Logf(TEXT("\t\t<AttributeCount>%d</AttributeCount>"), MetaData.AttributeCount)
334       Вызывает OutputStream->Log(TEXT("\t</Script>"))
336     Вызывает OutputStream->Log(TEXT("</Scripts>"))
343 Объявляет — const FString MetaDataFileName = AuditOutputFolder / TEXT("NiagaraScripts.csv");
344 Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*MetaDataFileName));
345 Если (FileArchive)
347   Объявляет — TUniquePtr<FOutputDeviceArchiveWrapper> OutputStream(new FOutputDeviceArchiveWrapper(FileArchive.Get()));
348   Если (OutputStream)
350     Вызывает OutputStream->Log(TEXT("Hash, Name, OpCount, RegisteredCount, ConstantCount, AttributeCount"))
351     Перебор — for (const auto& MetaData : ScriptMetaData)
353       Вызывает OutputStream->Logf(TEXT("%s, %s, %d, %d, %d, %d"), *MetaData.SystemHash, *MetaData.FullName, MetaData.OpCount, MetaData.RegisterCount, MetaData.ConstantCount, MetaData.AttributeCount)
365 Вызывает ShaderMetaData.StableSort([](const FShaderMetaData& Lhs, const FShaderMetaData& Rhs) { return Lhs.FullName.Compare(Rhs.FullName, ESearchCase::IgnoreCase) < 0; })
372 Объявляет — const FString MetaDataFileName = AuditOutputFolder / TEXT("NiagaraShaders.csv");
373 Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*MetaDataFileName));
374 Если (FileArchive)
376   Объявляет — TUniquePtr<FOutputDeviceArchiveWrapper> OutputStream(new FOutputDeviceArchiveWrapper(FileArchive.Get()));
377   Если (OutputStream)
379     Вызывает OutputStream->Log(TEXT("Hash, Name, PermutationIndex, ContentHash, Size(Bytes)"))
380     Перебор — for (const auto& MetaData : ShaderMetaData)
382       Вызывает OutputStream->Logf(TEXT("%s, %s, %d, %s, %d"), *MetaData.SystemHash, *MetaData.FullName, MetaData.PermutationIndex, *MetaData.ShaderHash, MetaData.ByteCount)
395 Вызывает ::CollectGarbage(RF_NoFlags)
397 Объявляет — double ProcessNiagaraSystemsTime = FPlatformTime::Seconds() - StartProcessNiagaraSystemsTime;
398 Вызывает UE_LOGF(LogNiagaraDumpBytecodeCommandlet, Log, "Took %5.3f seconds to process referenced Niagara systems...", ProcessNiagaraSystemsTime)
```

<a id="sym-380641"></a>

## UNiagaraDumpByteCodeCommandlet::ProcessNiagaraScripts::__anonc7e9f94b0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 310 · function

```
UNiagaraDumpByteCodeCommandlet::ProcessNiagaraScripts::__anonc7e9f94b0502(const FScriptMetaData& Lhs, const FScriptMetaData& Rhs)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — []
311 Возвращает Lhs.FullName.Compare(Rhs.FullName, ESearchCase::IgnoreCase) < 0
```

<a id="sym-380642"></a>

## UNiagaraDumpByteCodeCommandlet::ProcessNiagaraScripts::__anonc7e9f94b0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 366 · function

```
UNiagaraDumpByteCodeCommandlet::ProcessNiagaraScripts::__anonc7e9f94b0602(const FShaderMetaData& Lhs, const FShaderMetaData& Rhs)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — []
367 Возвращает Lhs.FullName.Compare(Rhs.FullName, ESearchCase::IgnoreCase) < 0
```

<a id="sym-380643"></a>

## UNiagaraDumpByteCodeCommandlet::DumpByteCode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 401 · function

```
void UNiagaraDumpByteCodeCommandlet::DumpByteCode(const UNiagaraScript * Script,const FString & PathName,const FString & HashName,const FString & FilePath)
```

AST · строки 401–475

```
403 Если (!Script)
405   Завершает вызов без значения
408 Объявляет — const auto& ExecData = Script->GetVMExecutableData();
410 Объявляет — FScriptMetaData& MetaData = ScriptMetaData.AddZeroed_GetRef();
411 Записывает в MetaData.SystemHash значение HashName
412 Записывает в MetaData.FullName значение PathName / FilePath
413 Записывает в MetaData.RegisterCount значение ExecData.NumTempRegisters
414 Записывает в MetaData.OpCount значение ExecData.LastOpCount
415 Записывает в MetaData.ConstantCount значение ExecData.InternalParameters.GetTableSize() / 4
416 Записывает в MetaData.AttributeCount значение 0
418 Перебор — for (const FNiagaraVariableBase& Var : ExecData.Attributes)
420   Обновляет MetaData.AttributeCount операцией += с Var.GetType().GetSize() / 4
423 Если (Script)
425   Объявляет — const FString FullFilePath = AuditOutputFolder / HashName / FilePath + TEXT(".vm");
427   Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*FullFilePath));
428   Если (!FileArchive)
430     Вызывает UE_LOGF(LogNiagaraDumpBytecodeCommandlet, Warning, "Failed to create output stream %ls", *FullFilePath)
433   Объявляет — TUniquePtr<FOutputDeviceArchiveWrapper> OutputStream(new FOutputDeviceArchiveWrapper(FileArchive.Get()));
435   Объявляет — const auto& VMData = Script->GetVMExecutableData();
437   Объявляет — TArray<FString> AssemblyLines;
438   Вызывает VMData.LastAssemblyTranslation.ParseIntoArrayLines(AssemblyLines, false)
441   Перебор — for (FString& CurrentLine : AssemblyLines)
443     Объявляет — int OpStartIndex = CurrentLine.Find(TEXT("OP_"), ESearchCase::CaseSensitive);
444     Если (OpStartIndex != INDEX_NONE)
446       Объявляет — const int32 OpEndStartSearch = OpStartIndex + 3;
447       Объявляет — int OpEndIndex = CurrentLine.Find(TEXT("("), ESearchCase::IgnoreCase, ESearchDir::FromStart, OpEndStartSearch);
448       Если (OpEndIndex == INDEX_NONE)
450         Записывает в OpEndIndex значение CurrentLine.Find(TEXT(";"), ESearchCase::IgnoreCase, ESearchDir::FromStart, OpEndStartSearch)
453       Если (OpEndIndex != INDEX_NONE)
455         Объявляет — const FString OpIndexString = CurrentLine.Mid(OpEndStartSearch, OpEndIndex - OpEndStartSearch);
456         Объявляет — int OpIndexValue = FCString::Atoi(*OpIndexString);
458         Объявляет — FString LinePrefix = CurrentLine.Left(OpStartIndex);
459         Объявляет — FString LineSuffix = CurrentLine.RightChop(OpEndIndex);
462         Записывает в CurrentLine значение LinePrefix + TEXT(":") + VectorVM::GetOpName((EVectorVMOp)OpIndexValue) + LineSuffix
465     Вызывает OutputStream->Log(CurrentLine)
469 Если (Script && DumpTranslatedHlsl)
471   Объявляет — const FString FullFilePath = AuditOutputFolder / HashName / FilePath + TEXT(".usf");
473   Вызывает FFileHelper::SaveStringToFile(Script->GetVMExecutableData().LastHlslTranslation, *FullFilePath)
```

<a id="sym-380644"></a>

## UNiagaraDumpByteCodeCommandlet::DumpShaderScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 477 · function

```
void UNiagaraDumpByteCodeCommandlet::DumpShaderScript(const UNiagaraScript * GPUComputeScript,const FString & PathName,const FString & HashName,const FString & FilePath)
```

AST · строки 477–533

```
479 Если (!GPUComputeScript)
481   Завершает вызов без значения
484 Объявляет — FScriptMetaData& MetaData = ScriptMetaData.AddZeroed_GetRef();
485 Записывает в MetaData.SystemHash значение HashName
486 Записывает в MetaData.FullName значение PathName / FilePath
487 Записывает в MetaData.RegisterCount значение 0
488 Записывает в MetaData.OpCount значение 0
489 Записывает в MetaData.ConstantCount значение 0
490 Записывает в MetaData.AttributeCount значение 0
492 Если (GPUComputeScript && DumpTranslatedHlsl)
494   Объявляет — const FString FullFilePath = AuditOutputFolder / HashName / FilePath + TEXT(".usf");
496   Вызывает FFileHelper::SaveStringToFile(GPUComputeScript->GetVMExecutableData().LastHlslTranslationGPU, *FullFilePath)
499 Ветка препроцессора — #if !UE_BUILD_SHIPPING
500   Если (const FNiagaraShaderScript* ShaderScript = GPUComputeScript->GetRenderThreadScript())
502     Если (const FNiagaraShaderMap* ShaderMap = ShaderScript->GetGameThreadShaderMap())
504       Если (const FNiagaraShaderMapContent* ShaderMapContent = ShaderMap->GetContent())
507         Объявляет — FShaderListReport ShaderListReport;
508         Вызывает ShaderListReport.BindLambda([&HashName, FullName = PathName / FilePath, this]( const TCHAR* FriendlyName, const TCHAR* OwnerName, const TCHAR* VertexFactory, const TCHAR* ShaderType, uint32 Permutation, uint32 Bytes, const TCHAR* Hash, void* Ptr) { FShaderMetaData& PermutationData = ShaderMetaData.AddDefaulted_GetRef(); PermutationData.SystemHash = HashName; PermutationData.FullName = FullName; PermutationData.PermutationIndex = Permutation; PermutationData.VertexFactory = VertexFactory; PermutationData.ShaderType = ShaderType; PermutationData.ByteCount = Bytes; PermutationData.ShaderHash = Hash; })
528         Вызывает ShaderMapContent->DumpShaderList(*ShaderMap, ShaderListReport)
```

<a id="sym-380645"></a>

## UNiagaraDumpByteCodeCommandlet::DumpShaderScript::__anonc7e9f94b0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpBytecodeCommandlet.cpp, строка 517 · function

```
UNiagaraDumpByteCodeCommandlet::DumpShaderScript::__anonc7e9f94b0702( const TCHAR* FriendlyName, const TCHAR* OwnerName, const TCHAR* VertexFactory, const TCHAR* ShaderType, uint32 Permutation, uint32 Bytes, const TCHAR* Hash, void* Ptr)
```

Лямбда AST · строки 517–526

```
508 Захват лямбды — [&HashName, FullName = PathName / FilePath, this]
518 Объявляет — FShaderMetaData& PermutationData = ShaderMetaData.AddDefaulted_GetRef();
519 Записывает в PermutationData.SystemHash значение HashName
520 Записывает в PermutationData.FullName значение FullName
521 Записывает в PermutationData.PermutationIndex значение Permutation
522 Записывает в PermutationData.VertexFactory значение VertexFactory
523 Записывает в PermutationData.ShaderType значение ShaderType
524 Записывает в PermutationData.ByteCount значение Bytes
525 Записывает в PermutationData.ShaderHash значение Hash
```

<a id="sym-380646"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpModuleInfoCommandlet.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNiagaraDumpModuleInfoCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-380647"></a>

## UNiagaraDumpModuleInfoCommandlet::UNiagaraDumpModuleInfoCommandlet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpModuleInfoCommandlet.cpp, строка 27 · function

```
UNiagaraDumpModuleInfoCommandlet::UNiagaraDumpModuleInfoCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–30

```
28 Инициализирует — : Super(ObjectInitializer)
29 Пустое тело функции.
```

<a id="sym-380648"></a>

## UNiagaraDumpModuleInfoCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpModuleInfoCommandlet.cpp, строка 32 · function

```
int32 UNiagaraDumpModuleInfoCommandlet::Main(const FString & Params)
```

AST · строки 32–75

```
34 Объявляет — TArray<FString> Tokens;
35 Объявляет — TArray<FString> Switches;
37 Вызывает ParseCommandLine(*Params, Tokens, Switches)
39 Если (!FParse::Value(*Params, TEXT("AuditOutputFolder="), AuditOutputFolder))
42   Записывает в AuditOutputFolder значение FPaths::ProjectSavedDir() / TEXT("Audit")
46 Обновляет AuditOutputFolder операцией /= с FDateTime::Now().ToString()
48 Вызывает FParse::Value(*Params, TEXT("FilterCollection="), FilterCollection)
51 Объявляет — FString PackagePathsString;
52 Если (FParse::Value(*Params, TEXT("PackagePaths="), PackagePathsString, false))
54   Объявляет — TArray<FString> PackagePathsStrings;
55   Вызывает PackagePathsString.ParseIntoArray(PackagePathsStrings, TEXT(","))
56   Перебор — for (const FString& v : PackagePathsStrings)
58     Вызывает PackagePaths.Add(FName(v))
62 Если (PackagePaths.Num() == 0)
65   Вызывает PackagePaths.Add(FName(TEXT("/Plugins")))
66   Вызывает PackagePaths.Add(FName(TEXT("/Niagara")))
67   Вызывает PackagePaths.Add(FName(TEXT("/NiagaraFluids")))
68   Вызывает PackagePaths.Add(FName(TEXT("/Engine")))
71 Вызывает ProcessNiagaraScripts()
72 Вызывает ProcessNiagaraParameterDefinitions()
74 Возвращает 0
```

<a id="sym-380649"></a>

## UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpModuleInfoCommandlet.cpp, строка 77 · function

```
void UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraParameterDefinitions()
```

AST · строки 77–183

```
79 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
80 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
81 Вызывает AssetRegistry.SearchAllAssets(true)
83 Объявляет — FARFilter Filter;
84 Записывает в Filter.PackagePaths значение PackagePaths
85 Записывает в Filter.bRecursivePaths значение true
87 Вызывает Filter.ClassPaths.Add(UNiagaraParameterDefinitions::StaticClass()->GetClassPathName())
88 Если (!FilterCollection.IsEmpty())
90   Объявляет — ICollectionManager& CollectionManager = FCollectionManagerModule::GetModule().Get();
91   Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
92   Объявляет — FName CollectionName;
93   Объявляет — ECollectionShareType::Type ShareType = ECollectionShareType::CST_All;
94   Если (CollectionManager.TryParseCollectionPath(FilterCollection, &CollectionContainer, &CollectionName, &ShareType))
96     Вызывает CollectionContainer->GetObjectsInCollection(CollectionName, ShareType, Filter.SoftObjectPaths, ECollectionRecursionFlags::SelfAndChildren)
100 Объявляет — TArray<FAssetData> AssetList;
101 Вызывает AssetRegistry.GetAssets(Filter, AssetList)
104 Объявляет — const FString DevelopersFolder = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir().LeftChop(1));
105 Объявляет — FString LastPackageName = TEXT("");
106 Объявляет — UPackage* CurrentPackage = nullptr;
107 Перебор — for (const FAssetData& AssetIt : AssetList)
109   Объявляет — const FString SystemName = AssetIt.GetObjectPathString();
110   Объявляет — const FString PackageName = AssetIt.PackageName.ToString();
112   Если (PackageName.StartsWith(DevelopersFolder))
115     Переходит к следующей итерации — continue;
118   Если (PackageName != LastPackageName)
120     Объявляет — UPackage* Package = ::LoadPackage(nullptr, *PackageName, LOAD_None);
121     Если (Package != nullptr)
123       Записывает в LastPackageName значение PackageName
124       Вызывает Package->FullyLoad()
125       Записывает в CurrentPackage значение Package
127     Иначе
129       Вызывает UE_LOGF(LogNiagaraDumpModuleInfoCommandlet, Warning, "Failed to load package %ls processing %ls", *PackageName, *SystemName)
130       Записывает в CurrentPackage значение nullptr
134   Объявляет — const FString ShorterSystemName = AssetIt.AssetName.ToString();
135   Объявляет — UNiagaraParameterDefinitions* NiagaraParameterDefinitions = FindObject<UNiagaraParameterDefinitions>(CurrentPackage, *ShorterSystemName);
136   Если (NiagaraParameterDefinitions == nullptr)
138     Вызывает UE_LOGF(LogNiagaraDumpModuleInfoCommandlet, Warning, "Failed to load NiagaraParameterDefinitions %ls", *SystemName)
139     Переходит к следующей итерации — continue;
142   Вызывает IFileManager::Get().MakeDirectory(*(AuditOutputFolder / TEXT("_Definitions_") + ShorterSystemName))
144   Объявляет — const FString MetaDataFileName = AuditOutputFolder / TEXT("_Definitions_") + ShorterSystemName / TEXT("Definitions.xml");
145   Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*MetaDataFileName));
146   Объявляет — TUniquePtr<FOutputDeviceArchiveWrapper> OutputStream(new FOutputDeviceArchiveWrapper(FileArchive.Get()));
148   Объявляет — const TArray<UNiagaraScriptVariable*>& ScriptPtrVars = NiagaraParameterDefinitions->GetParametersConst();
149   Объявляет — TArray< UNiagaraScriptVariable*> ScriptVars;
151   Перебор — for (UNiagaraScriptVariable* Var : ScriptPtrVars)
153     Если (!Var)
154       Переходит к следующей итерации — continue;
155     Вызывает ScriptVars.Add(Var)
159   Вызывает ScriptVars.StableSort([](const UNiagaraScriptVariable& Lhs, const UNiagaraScriptVariable& Rhs) { return Lhs.Variable.GetName().ToString().Compare(Rhs.Variable.GetName().ToString(), ESearchCase::IgnoreCase) < 0; })
164   Вызывает OutputStream->Log(TEXT("<?xml version='1.0' ?>"))
165   Вызывает OutputStream->Log(TEXT("<Info>"))
166   Вызывает OutputStream->Logf(TEXT("\t<Path>%s</Path>"), *GetPathNameSafe(NiagaraParameterDefinitions))
168   Перебор — for (UNiagaraScriptVariable* ScriptVar : ScriptVars)
170     Вызывает OutputStream->Log(TEXT("\t<ScriptVar>"))
171     Вызывает OutputStream->Logf(TEXT("\t\t<Name>%s</Name>"), *ScriptVar->Variable.GetName().ToString())
172     Вызывает OutputStream->Logf(TEXT("\t\t<Description>%s</Description>"), *ScriptVar->Metadata.Description.ToString())
173     Вызывает OutputStream->Logf(TEXT("\t<Guid>%s</Guid>"), *ScriptVar->Metadata.GetVariableGuid().ToString())
174     Вызывает OutputStream->Log(TEXT("\t</ScriptVar>"))
177   Вызывает OutputStream->Log(TEXT("</Info>"))
182 Вызывает ::CollectGarbage(RF_NoFlags)
```

<a id="sym-380650"></a>

## UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraParameterDefinitions::__anon161946ae0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpModuleInfoCommandlet.cpp, строка 160 · function

```
UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraParameterDefinitions::__anon161946ae0102(const UNiagaraScriptVariable& Lhs, const UNiagaraScriptVariable& Rhs)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — []
161 Возвращает Lhs.Variable.GetName().ToString().Compare(Rhs.Variable.GetName().ToString(), ESearchCase::IgnoreCase) < 0
```

<a id="sym-380651"></a>

## UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpModuleInfoCommandlet.cpp, строка 185 · function

```
void UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraScripts()
```

AST · строки 185–342

```
187 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
188 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
189 Вызывает AssetRegistry.SearchAllAssets(true)
191 Объявляет — FARFilter Filter;
192 Записывает в Filter.PackagePaths значение PackagePaths
193 Записывает в Filter.bRecursivePaths значение true
195 Вызывает Filter.ClassPaths.Add(UNiagaraScript::StaticClass()->GetClassPathName())
196 Если (!FilterCollection.IsEmpty())
198   Объявляет — ICollectionManager& CollectionManager = FCollectionManagerModule::GetModule().Get();
199   Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
200   Объявляет — FName CollectionName;
201   Объявляет — ECollectionShareType::Type ShareType = ECollectionShareType::CST_All;
202   Если (CollectionManager.TryParseCollectionPath(FilterCollection, &CollectionContainer, &CollectionName, &ShareType))
204     Вызывает CollectionContainer->GetObjectsInCollection(CollectionName, ShareType, Filter.SoftObjectPaths, ECollectionRecursionFlags::SelfAndChildren)
208 Объявляет — TArray<FAssetData> AssetList;
209 Вызывает AssetRegistry.GetAssets(Filter, AssetList)
211 Объявляет — const static UEnum* UsageEnum = StaticEnum<ENiagaraScriptUsage>();
213 Объявляет — const double StartProcessNiagaraSystemsTime = FPlatformTime::Seconds();
216 Объявляет — const FString DevelopersFolder = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir().LeftChop(1));
217 Объявляет — FString LastPackageName = TEXT("");
218 Объявляет — UPackage* CurrentPackage = nullptr;
219 Перебор — for (const FAssetData& AssetIt : AssetList)
221   Объявляет — const FString SystemName = AssetIt.GetObjectPathString();
222   Объявляет — const FString PackageName = AssetIt.PackageName.ToString();
224   Если (PackageName.StartsWith(DevelopersFolder))
227     Переходит к следующей итерации — continue;
230   Если (PackageName != LastPackageName)
232     Объявляет — UPackage* Package = ::LoadPackage(nullptr, *PackageName, LOAD_None);
233     Если (Package != nullptr)
235       Записывает в LastPackageName значение PackageName
236       Вызывает Package->FullyLoad()
237       Записывает в CurrentPackage значение Package
239     Иначе
241       Вызывает UE_LOGF(LogNiagaraDumpModuleInfoCommandlet, Warning, "Failed to load package %ls processing %ls", *PackageName, *SystemName)
242       Записывает в CurrentPackage значение nullptr
246   Объявляет — const FString ShorterSystemName = AssetIt.AssetName.ToString();
247   Объявляет — UNiagaraScript* NiagaraScript = FindObject<UNiagaraScript>(CurrentPackage, *ShorterSystemName);
248   Если (NiagaraScript == nullptr)
250     Вызывает UE_LOGF(LogNiagaraDumpModuleInfoCommandlet, Warning, "Failed to load Niagara script %ls", *SystemName)
251     Переходит к следующей итерации — continue;
255   Вызывает IFileManager::Get().MakeDirectory(*(AuditOutputFolder / ShorterSystemName))
257   Объявляет — TArray<FNiagaraAssetVersion> Versions = NiagaraScript->GetAllAvailableVersions();
258   Перебор — for (FNiagaraAssetVersion Version : Versions)
260     Объявляет — const UNiagaraScriptSource* ScriptSrc = Cast<UNiagaraScriptSource>(NiagaraScript->GetSource(Version.VersionGuid));
261     Объявляет — TSharedPtr<FNiagaraVersionDataAccessor> VersionDataAccessor = NiagaraScript->GetVersionDataAccessor(Version.VersionGuid);
262     Если (ScriptSrc)
264       Объявляет — UNiagaraGraph* FunctionGraph = ScriptSrc->NodeGraph;
265       Объявляет — FText VersionDesc;
266       Объявляет — bool bDeprecated = false;
267       Если (VersionDataAccessor)
269         Записывает в VersionDesc значение VersionDataAccessor->GetVersionChangeDescription()
270         Записывает в bDeprecated значение VersionDataAccessor->IsDeprecated()
273       Если (FunctionGraph)
275         Объявляет — const FString MetaDataFileName = AuditOutputFolder / ShorterSystemName / Version.VersionGuid.ToString() + TEXT(".xml");
276         Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*MetaDataFileName));
277         Объявляет — TUniquePtr<FOutputDeviceArchiveWrapper> OutputStream(new FOutputDeviceArchiveWrapper(FileArchive.Get()));
279         Объявляет — const TMap<FNiagaraVariable, TObjectPtr<UNiagaraScriptVariable>>& AllVars = FunctionGraph->GetAllMetaData();
280         Объявляет — TArray<TObjectPtr<UNiagaraScriptVariable>> ScriptPtrVars;
281         Вызывает AllVars.GenerateValueArray(ScriptPtrVars)
282         Объявляет — TArray<UNiagaraScriptVariable*> ScriptVars;
284         Перебор — for (const TObjectPtr<UNiagaraScriptVariable>& Var : ScriptPtrVars)
286           Если (!Var)
287             Переходит к следующей итерации — continue;
288           Вызывает ScriptVars.Add(Var)
292         Вызывает ScriptVars.StableSort([](const UNiagaraScriptVariable& Lhs, const UNiagaraScriptVariable& Rhs) { return Lhs.Variable.GetName().ToString().Compare(Rhs.Variable.GetName().ToString(), ESearchCase::IgnoreCase) < 0; })
297         Вызывает OutputStream->Log(TEXT("<?xml version='1.0' ?>"))
298         Вызывает OutputStream->Log(TEXT("<Info>"))
299         Вызывает OutputStream->Logf(TEXT("\t<VersionNumber>%d . %d</VersionNumber>"), Version.MajorVersion, Version.MinorVersion)
300         Вызывает OutputStream->Logf(TEXT("\t<VersionDesc>%s</VersionDesc>"), *VersionDesc.ToString())
301         Вызывает OutputStream->Logf(TEXT("\t<Deprecated>%s</Deprecated>"), bDeprecated ? TEXT("true") : TEXT("false"))
302         Вызывает OutputStream->Logf(TEXT("\t<Path>%s</Path>"), *GetPathNameSafe(FunctionGraph))
304         Перебор — for (UNiagaraScriptVariable* ScriptVar : ScriptVars)
306           Вызывает OutputStream->Log(TEXT("\t<ScriptVar>"))
307           Вызывает OutputStream->Logf(TEXT("\t\t<Name>%s</Name>"), *ScriptVar->Variable.GetName().ToString())
308           Вызывает OutputStream->Logf(TEXT("\t\t<Type>%s</Type>"), *ScriptVar->Variable.GetType().GetName())
309           Вызывает OutputStream->Logf(TEXT("\t<Guid>%s</Guid>"), *ScriptVar->Metadata.GetVariableGuid().ToString())
310           Вызывает OutputStream->Logf(TEXT("\t\t<Description>%s</Description>"), *ScriptVar->Metadata.Description.ToString())
312           Вызывает OutputStream->Logf(TEXT("\t\t<Advanced>%s</Advanced>"), ScriptVar->Metadata.bAdvancedDisplay ? TEXT("true") : TEXT("false"))
313           Вызывает OutputStream->Logf(TEXT("\t\t<DisplayInOverviewStack>%s</DisplayInOverviewStack>"), ScriptVar->Metadata.bDisplayInOverviewStack ? TEXT("true") : TEXT("false"))
314           Вызывает OutputStream->Logf(TEXT("\t\t<EnableBoolOverride>%s</EnableBoolOverride>"), ScriptVar->Metadata.bEnableBoolOverride ? TEXT("true") : TEXT("false"))
315           Вызывает OutputStream->Logf(TEXT("\t\t<InlineEditConditionToggle>%s</InlineEditConditionToggle>"), ScriptVar->Metadata.bInlineEditConditionToggle ? TEXT("true") : TEXT("false"))
316           Перебор — for (const FName& Alias : ScriptVar->Metadata.AlternateAliases)
317             Вызывает OutputStream->Logf(TEXT("\t\t<Alias>%s</Alias>"), *Alias.ToString())
318           Вызывает OutputStream->Log(TEXT("\t</ScriptVar>"))
321         Вызывает OutputStream->Log(TEXT("</Info>"))
338 Вызывает ::CollectGarbage(RF_NoFlags)
340 Объявляет — double ProcessNiagaraSystemsTime = FPlatformTime::Seconds() - StartProcessNiagaraSystemsTime;
341 Вызывает UE_LOGF(LogNiagaraDumpModuleInfoCommandlet, Log, "Took %5.3f seconds to process referenced Niagara scripts...", ProcessNiagaraSystemsTime)
```

<a id="sym-380652"></a>

## UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraScripts::__anon161946ae0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraDumpModuleInfoCommandlet.cpp, строка 293 · function

```
UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraScripts::__anon161946ae0202(const UNiagaraScriptVariable& Lhs, const UNiagaraScriptVariable& Rhs)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — []
294 Возвращает Lhs.Variable.GetName().ToString().Compare(Rhs.Variable.GetName().ToString(), ESearchCase::IgnoreCase) < 0
```

<a id="sym-380653"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraScriptValidationCommandlet.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNiagaraScriptValidation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-380654"></a>

## UNiagaraScriptValidationCommandlet::UNiagaraScriptValidationCommandlet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraScriptValidationCommandlet.cpp, строка 27 · function

```
UNiagaraScriptValidationCommandlet::UNiagaraScriptValidationCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–30

```
28 Инициализирует — : Super(ObjectInitializer)
29 Пустое тело функции.
```

<a id="sym-380655"></a>

## UNiagaraScriptValidationCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraScriptValidationCommandlet.cpp, строка 32 · function

```
int32 UNiagaraScriptValidationCommandlet::Main(const FString & Params)
```

AST · строки 32–74

```
34 Объявляет — TArray<FString> Tokens;
35 Объявляет — TArray<FString> Switches;
37 Вызывает ParseCommandLine(*Params, Tokens, Switches)
39 Если (!FParse::Value(*Params, TEXT("AuditOutputFolder="), AuditOutputFolder))
42   Записывает в AuditOutputFolder значение FPaths::ProjectSavedDir() / TEXT("Audit")
46 Обновляет AuditOutputFolder операцией /= с FDateTime::Now().ToString()
48 Вызывает FParse::Value(*Params, TEXT("FilterCollection="), FilterCollection)
51 Объявляет — FString PackagePathsString;
52 Если (FParse::Value(*Params, TEXT("PackagePaths="), PackagePathsString, false))
54   Объявляет — TArray<FString> PackagePathsStrings;
55   Вызывает PackagePathsString.ParseIntoArray(PackagePathsStrings, TEXT(","))
56   Перебор — for (const FString& v : PackagePathsStrings)
58     Вызывает PackagePaths.Add(FName(v))
62 Если (PackagePaths.Num() == 0)
65   Вызывает PackagePaths.Add(FName(TEXT("/Plugins")))
66   Вызывает PackagePaths.Add(FName(TEXT("/Niagara")))
67   Вызывает PackagePaths.Add(FName(TEXT("/NiagaraFluids")))
68   Вызывает PackagePaths.Add(FName(TEXT("/Engine")))
71 Вызывает ProcessNiagaraScripts()
73 Возвращает 0
```

<a id="sym-380656"></a>

## UNiagaraScriptValidationCommandlet::ProcessNiagaraScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraScriptValidationCommandlet.cpp, строка 76 · function

```
void UNiagaraScriptValidationCommandlet::ProcessNiagaraScripts()
```

AST · строки 76–244

```
78 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
79 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
80 Вызывает AssetRegistry.SearchAllAssets(true)
82 Объявляет — FARFilter Filter;
83 Записывает в Filter.PackagePaths значение PackagePaths
84 Записывает в Filter.bRecursivePaths значение true
86 Вызывает Filter.ClassPaths.Add(UNiagaraScript::StaticClass()->GetClassPathName())
87 Если (!FilterCollection.IsEmpty())
89   Объявляет — ICollectionManager& CollectionManager = FCollectionManagerModule::GetModule().Get();
90   Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
91   Объявляет — FName CollectionName;
92   Объявляет — ECollectionShareType::Type ShareType = ECollectionShareType::CST_All;
93   Если (CollectionManager.TryParseCollectionPath(FilterCollection, &CollectionContainer, &CollectionName, &ShareType))
95     Вызывает CollectionContainer->GetObjectsInCollection(CollectionName, ShareType, Filter.SoftObjectPaths, ECollectionRecursionFlags::SelfAndChildren)
99 Объявляет — TArray<FAssetData> AssetList;
100 Вызывает AssetRegistry.GetAssets(Filter, AssetList)
102 Объявляет — const double StartProcessNiagaraSystemsTime = FPlatformTime::Seconds();
105 Объявляет — const FString DevelopersFolder = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir().LeftChop(1));
106 Объявляет — FString LastPackageName = TEXT("");
107 Объявляет — UPackage* CurrentPackage = nullptr;
109 Вызывает IFileManager::Get().MakeDirectory(*(AuditOutputFolder / "ScriptValidation"))
111 Перебор — for (const FAssetData& AssetIt : AssetList)
113   Объявляет — const FString SystemName = AssetIt.GetObjectPathString();
114   Объявляет — const FString PackageName = AssetIt.PackageName.ToString();
116   Если (PackageName.StartsWith(DevelopersFolder))
119     Переходит к следующей итерации — continue;
122   Если (PackageName != LastPackageName)
124     Объявляет — UPackage* Package = ::LoadPackage(nullptr, *PackageName, LOAD_None);
125     Если (Package != nullptr)
127       Записывает в LastPackageName значение PackageName
128       Вызывает Package->FullyLoad()
129       Записывает в CurrentPackage значение Package
131     Иначе
133       Вызывает UE_LOGF(LogNiagaraScriptValidation, Warning, "Failed to load package %ls processing %ls", *PackageName, *SystemName)
134       Записывает в CurrentPackage значение nullptr
138   Объявляет — const FString ShorterScriptName = AssetIt.AssetName.ToString();
139   Объявляет — UNiagaraScript* NiagaraScript = FindObject<UNiagaraScript>(CurrentPackage, *ShorterScriptName);
140   Если (NiagaraScript == nullptr)
142     Вызывает UE_LOGF(LogNiagaraScriptValidation, Warning, "Failed to load Niagara script %ls", *SystemName)
143     Переходит к следующей итерации — continue;
146   Объявляет — TArray<FNiagaraAssetVersion> Versions = NiagaraScript->GetAllAvailableVersions();
148   Объявляет — TMap<FNiagaraAssetVersion, TMap<FGuid, TArray<FNiagaraVariableBase>>> AllResultsForScript;
149   Объявляет — bool bShouldWriteLogFile = false;
151   Перебор — for(FNiagaraAssetVersion Version : Versions)
153     Объявляет — const UNiagaraScriptSource* ScriptSrc = Cast<UNiagaraScriptSource>(NiagaraScript->GetSource(Version.VersionGuid));
154     Объявляет — TSharedPtr<FNiagaraVersionDataAccessor> VersionDataAccessor = NiagaraScript->GetVersionDataAccessor(Version.VersionGuid);
155     Если (ScriptSrc)
157       Если (UNiagaraGraph* FunctionGraph = ScriptSrc->NodeGraph)
159         Объявляет — const TMap<FNiagaraVariable, TObjectPtr<UNiagaraScriptVariable>>& AllVars = FunctionGraph->GetAllMetaData();
160         Объявляет — TArray<TObjectPtr<UNiagaraScriptVariable>> ScriptPtrVars;
161         Вызывает AllVars.GenerateValueArray(ScriptPtrVars)
162         Объявляет — TArray<UNiagaraScriptVariable*> ScriptVars;
164         Перебор — for(const TObjectPtr<UNiagaraScriptVariable>& Var : ScriptPtrVars)
166           Если (Var == nullptr)
168             Переходит к следующей итерации — continue;
171           Вызывает ScriptVars.Add(Var)
174         Вызывает ScriptVars.StableSort([](const UNiagaraScriptVariable& Lhs, const UNiagaraScriptVariable& Rhs) { return Lhs.Variable.GetName().ToString().Compare(Rhs.Variable.GetName().ToString(), ESearchCase::IgnoreCase) < 0; })
179         Объявляет — TMap<FGuid, TArray<FNiagaraVariableBase>> Results = FNiagaraEditorUtilities::Scripts::Validation::ValidateScriptVariableIds(NiagaraScript, Version.VersionGuid);
180         Перебор — for(const auto& Result : Results)
182           Если (Result.Value.Num() > 1)
184             Записывает в bShouldWriteLogFile значение true
185             Вызывает AllResultsForScript.Add(Version, Results)
192   Если (bShouldWriteLogFile)
194     Объявляет — const FString MetaDataFileName = AuditOutputFolder / "ScriptValidation" / ShorterScriptName + TEXT(".xml");
195     Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*MetaDataFileName));
196     Объявляет — TUniquePtr<FOutputDeviceArchiveWrapper> OutputStream(new FOutputDeviceArchiveWrapper(FileArchive.Get()));
198     Вызывает OutputStream->Log(TEXT("<?xml version='1.0' ?>"))
199     Вызывает OutputStream->Log(TEXT("<Info>"))
200     Вызывает OutputStream->Logf(TEXT("\t<Path>%s</Path>"), *GetPathNameSafe(NiagaraScript))
201     Перебор — for(const auto& ResultForScript : AllResultsForScript)
203       Объявляет — bool bSkipLogVersion = true;
204       Перебор — for(const auto& GuidConflict : ResultForScript.Value)
206         Если (GuidConflict.Value.Num() > 1)
208           Записывает в bSkipLogVersion значение false
209           Выходит из ближайшего цикла или switch — break;
213       Если (bSkipLogVersion)
215         Переходит к следующей итерации — continue;
218       Вызывает OutputStream->Logf(TEXT("\t<VersionNumber>%d . %d</VersionNumber>"), ResultForScript.Key.MajorVersion, ResultForScript.Key.MinorVersion)
219       Перебор — for(const auto& GuidConflict : ResultForScript.Value)
221         Если (GuidConflict.Value.Num() > 1)
223           Вызывает OutputStream->Log(TEXT("\t\t<GuidConflict>"))
224           Вызывает OutputStream->Logf(TEXT("\t\t\t<Guid>%s</Guid>"), *GuidConflict.Key.ToString())
225           Перебор — for(const FNiagaraVariableBase& VariableBase : GuidConflict.Value)
227             Вызывает OutputStream->Logf(TEXT("\t\t\t<Name>%s</Name>"), *VariableBase.GetName().ToString())
229           Вызывает OutputStream->Log(TEXT("\t\t</GuidConflict>"))
233     Вызывает OutputStream->Log(TEXT("</Info>"))
240 Вызывает ::CollectGarbage(RF_NoFlags)
242 Объявляет — double ProcessNiagaraSystemsTime = FPlatformTime::Seconds() - StartProcessNiagaraSystemsTime;
243 Вызывает UE_LOGF(LogNiagaraScriptValidation, Log, "Took %5.3f seconds to process referenced Niagara scripts...", ProcessNiagaraSystemsTime)
```

<a id="sym-380657"></a>

## UNiagaraScriptValidationCommandlet::ProcessNiagaraScripts::__anon63200bc60102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraScriptValidationCommandlet.cpp, строка 175 · function

```
UNiagaraScriptValidationCommandlet::ProcessNiagaraScripts::__anon63200bc60102(const UNiagaraScriptVariable& Lhs, const UNiagaraScriptVariable& Rhs)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — []
176 Возвращает Lhs.Variable.GetName().ToString().Compare(Rhs.Variable.GetName().ToString(), ESearchCase::IgnoreCase) < 0
```

<a id="sym-380658"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraStatelessAuditCommandlet.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNiagaraStatelessAuditCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-380659"></a>

## NiagaraStatelessAuditCommandletPrivate::LoadSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraStatelessAuditCommandlet.cpp, строка 23 · function

```
UNiagaraSystem * NiagaraStatelessAuditCommandletPrivate::LoadSystem(const FAssetData & AssetData)
```

AST · строки 23–42

```
25 Объявляет — const FString SystemName = AssetData.GetObjectPathString();
26 Объявляет — const FString PackageName = AssetData.PackageName.ToString();
28 Если ( PackageName.StartsWith(TEXT("/Game/Developers")) )
30   Возвращает nullptr
33 Объявляет — UPackage* Package = ::LoadPackage(nullptr, *PackageName, LOAD_None);
34 Если (Package == nullptr)
36   Вызывает UE_LOGF(LogNiagaraStatelessAuditCommandlet, Warning, "Failed to load package %ls processing %ls", *PackageName, *SystemName)
37   Возвращает nullptr
39 Вызывает Package->FullyLoad()
41 Возвращает FindObject<UNiagaraSystem>(Package, *AssetData.AssetName.ToString())
```

<a id="sym-380660"></a>

## UNiagaraStatelessAuditCommandlet::UNiagaraStatelessAuditCommandlet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraStatelessAuditCommandlet.cpp, строка 45 · function

```
UNiagaraStatelessAuditCommandlet::UNiagaraStatelessAuditCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–48

```
46 Инициализирует — : Super(ObjectInitializer)
47 Пустое тело функции.
```

<a id="sym-380661"></a>

## UNiagaraStatelessAuditCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraStatelessAuditCommandlet.cpp, строка 50 · function

```
int32 UNiagaraStatelessAuditCommandlet::Main(const FString & Params)
```

AST · строки 50–95

```
52 Объявляет — using namespace NiagaraStatelessAuditCommandletPrivate;
54 Вызывает ParseParameters(Params)
57 Объявляет — TArray<FAssetData> AssetsToProcess;
59 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
60 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
61 Вызывает AssetRegistry.SearchAllAssets(true)
64 Объявляет — FARFilter Filter;
66 Записывает в Filter.bRecursivePaths значение true
67 Вызывает Filter.ClassPaths.Add(UNiagaraSystem::StaticClass()->GetClassPathName())
68 Вызывает AssetRegistry.GetAssets(Filter, AssetsToProcess)
72 Перебор — for (const FAssetData& AssetData : AssetsToProcess)
87   Если ( UNiagaraSystem* NiagaraSystem = LoadSystem(AssetData) )
89     Вызывает ProcessSystem(NiagaraSystem)
92 Вызывает WriteResults()
94 Возвращает 0
```

<a id="sym-380662"></a>

## UNiagaraStatelessAuditCommandlet::ParseParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraStatelessAuditCommandlet.cpp, строка 97 · function

```
void UNiagaraStatelessAuditCommandlet::ParseParameters(const FString & Params)
```

AST · строки 97–106

```
100 Если (!FParse::Value(*Params, TEXT("AuditOutputFolder="), AuditOutputFolder))
103   Записывает в AuditOutputFolder значение FPaths::ProjectSavedDir() / TEXT("Audit")
105 Обновляет AuditOutputFolder операцией /= с FDateTime::Now().ToString()
```

<a id="sym-380663"></a>

## UNiagaraStatelessAuditCommandlet::ProcessSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraStatelessAuditCommandlet.cpp, строка 108 · function

```
void UNiagaraStatelessAuditCommandlet::ProcessSystem(UNiagaraSystem * NiagaraSystem)
```

AST · строки 108–143

```
110 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem->GetEmitterHandles())
112   Объявляет — const UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Stateless ? EmitterHandle.GetStatelessEmitter() : nullptr;
113   Объявляет — const UNiagaraStatelessEmitterTemplate* StatelessTemplate = StatelessEmitter ? StatelessEmitter->GetEmitterTemplate() : nullptr;
114   Если (!StatelessEmitter || !StatelessTemplate || !EmitterHandle.GetIsEnabled())
116     Переходит к следующей итерации — continue;
119   Перебор — for (const UNiagaraStatelessModule* StatelessModule : StatelessEmitter->GetModules())
121     Если (!StatelessModule || !StatelessModule->IsModuleEnabled())
123       Переходит к следующей итерации — continue;
126     Объявляет — FModuleUsage* ModuleUsage = ModuleUsageMap.Find(StatelessModule->GetFName());
127     Если (ModuleUsage == nullptr)
129       Записывает в ModuleUsage значение &ModuleUsageMap.Add(StatelessModule->GetFName())
131       Объявляет — FString MostDerivedDevelopmentClassName;
132       Вызывает FObjectEditorUtils::GetClassDevelopmentStatus(StatelessModule->GetClass(), ModuleUsage->bIsExperimental, ModuleUsage->bIsEarlyAccess, MostDerivedDevelopmentClassName)
133       Обновляет bAnyExperimentalModules операцией |= с ModuleUsage->bIsExperimental
134       Обновляет bAnyEarlyAccessModules операцией |= с ModuleUsage->bIsEarlyAccess
137     Операция — ++ModuleUsage->UsageCount
138     Вызывает ModuleUsage->SystemNames.AddUnique(NiagaraSystem->GetName())
139     Вызывает ModuleUsage->EmitterNames.AddUnique(StatelessEmitter->GetName())
140     Вызывает ModuleUsage->SystemAndEmitterNames.AddUnique(StatelessEmitter->GetPathName())
```

<a id="sym-380664"></a>

## UNiagaraStatelessAuditCommandlet::WriteResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraStatelessAuditCommandlet.cpp, строка 145 · function

```
void UNiagaraStatelessAuditCommandlet::WriteResults() const
```

AST · строки 145–216

```
147 Если (ModuleUsageMap.Num() == 0)
149   Завершает вызов без значения
154 Объявляет — TUniquePtr<FArchive> OutputStream = GetOutputFile(TEXT("ModuleUsage.csv"));
155 Если (OutputStream.IsValid())
157   Вызывает OutputStream->Logf(TEXT("Module Name,Usage Count"))
158   Цикл — for (auto It = ModuleUsageMap.CreateConstIterator(); It; ++It)
160     Объявляет — const FName ModuleName = It.Key();
161     Объявляет — const FModuleUsage& ModuleUsage = It.Value();
162     Вызывает OutputStream->Logf(TEXT("%s,%d"), *ModuleName.ToString(), ModuleUsage.UsageCount)
168 Цикл — for (auto It = ModuleUsageMap.CreateConstIterator(); It; ++It)
170   Объявляет — const FName ModuleName = It.Key();
171   Объявляет — const FModuleUsage& ModuleUsage = It.Value();
173   Объявляет — TUniquePtr<FArchive> OutputStream = GetOutputFile(*FString::Printf(TEXT("ModulUsage_%s.txt"), *ModuleName.ToString()));
174   Если (!OutputStream.IsValid())
176     Переходит к следующей итерации — continue;
179   Вызывает OutputStream->Logf(TEXT("System Names:"))
180   Перебор — for (const FString& SystemName : ModuleUsage.SystemNames)
182     Вызывает OutputStream->Logf(TEXT("%s"), *SystemName)
185   Вызывает OutputStream->Logf(TEXT(""))
186   Вызывает OutputStream->Logf(TEXT("Emitter Names:"))
187   Перебор — for (const FString& EmitterName : ModuleUsage.EmitterNames)
189     Вызывает OutputStream->Logf(TEXT("%s"), *EmitterName)
194 Если (bAnyExperimentalModules || bAnyEarlyAccessModules)
196   Объявляет — TUniquePtr<FArchive> OutputStream = GetOutputFile(TEXT("InvalidModuleUsage.txt"));
197   Если (OutputStream.IsValid())
199     Цикл — for (auto It = ModuleUsageMap.CreateConstIterator(); It; ++It)
201       Объявляет — const FName ModuleName = It.Key();
202       Объявляет — const FModuleUsage& ModuleUsage = It.Value();
203       Если (!ModuleUsage.bIsEarlyAccess && !ModuleUsage.bIsExperimental)
205         Переходит к следующей итерации — continue;
208       Вызывает OutputStream->Logf(TEXT("Module(%s) is (%s) and used in the following:"), *ModuleName.ToString(), ModuleUsage.bIsExperimental ? TEXT("Experimental") : TEXT("EarlyAccess"))
209       Перебор — for (const FString& SystemAndEmitterName : ModuleUsage.SystemAndEmitterNames)
211         Вызывает OutputStream->Logf(TEXT("\t- %s"), *SystemAndEmitterName)
```

<a id="sym-380665"></a>

## UNiagaraStatelessAuditCommandlet::GetOutputFile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraStatelessAuditCommandlet.cpp, строка 218 · function

```
TUniquePtr<FArchive> UNiagaraStatelessAuditCommandlet::GetOutputFile(const TCHAR * Filename) const
```

AST · строки 218–227

```
220 Объявляет — const FString FullPath = FString::Printf(TEXT("%s/%s"), *AuditOutputFolder, Filename);
221 Объявляет — FArchive* OutputStream = IFileManager::Get().CreateDebugFileWriter(*FullPath, FILEWRITE_AllowRead);
222 Если (OutputStream == NULL)
224   Вызывает UE_LOGF(LogNiagaraStatelessAuditCommandlet, Warning, "Failed to create output stream %ls", *FullPath)
226 Возвращает TUniquePtr<FArchive>(OutputStream)
```

<a id="sym-380666"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNiagaraSystemAuditCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-380667"></a>

## NiagaraSystemAuditCommandletLocal::RunValidation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 38 · function

```
void NiagaraSystemAuditCommandletLocal::RunValidation(FArchive * Output,UNiagaraSystem * NiagaraSystem)
```

AST · строки 38–69

```
40 Вызывает NiagaraSystem->WaitForCompilationComplete()
42 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = MakeShared<FNiagaraSystemViewModel>();
44 Объявляет — FNiagaraSystemViewModelOptions SystemOptions;
45 Записывает в SystemOptions.bCanModifyEmittersFromTimeline значение false
46 Записывает в SystemOptions.bCanSimulate значение false
47 Записывает в SystemOptions.bCanAutoCompile значение false
48 Записывает в SystemOptions.bIsForDataProcessingOnly значение true
49 Записывает в SystemOptions.MessageLogGuid значение NiagaraSystem->GetAssetGuid()
50 Вызывает SystemViewModel->Initialize(*NiagaraSystem, SystemOptions)
53 Вызывает NiagaraValidation::ValidateAllRulesInSystem( SystemViewModel, [Output, NiagaraSystem](const FNiagaraValidationResult& Result) { if ( Result.Severity == ENiagaraValidationSeverity::Error || Result.Severity == ENiagaraValidationSeverity::Warning ) { Output->Logf( TEXT("%s,%s,%s,%s"), *GetFullNameSafe(NiagaraSystem), (Result.Severity == ENiagaraValidationSeverity::Error) ? TEXT("Error") : TEXT("Warning"), *Result.SummaryText.ToString(), *Result.Description.ToString() ); } } )
```

<a id="sym-380668"></a>

## NiagaraSystemAuditCommandletLocal::RunValidation::__anonbd47aea20102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 56 · function

```
NiagaraSystemAuditCommandletLocal::RunValidation::__anonbd47aea20102(const FNiagaraValidationResult& Result)
```

Лямбда AST · строки 56–67

```
55 Захват лямбды — [Output, NiagaraSystem]
57 Если ( Result.Severity == ENiagaraValidationSeverity::Error || Result.Severity == ENiagaraValidationSeverity::Warning )
59   Вызывает Output->Logf( TEXT("%s,%s,%s,%s"), *GetFullNameSafe(NiagaraSystem), (Result.Severity == ENiagaraValidationSeverity::Error) ? TEXT("Error") : TEXT("Warning"), *Result.SummaryText.ToString(), *Result.Description.ToString() )
```

<a id="sym-380669"></a>

## UNiagaraSystemAuditCommandlet::UNiagaraSystemAuditCommandlet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 73 · function

```
UNiagaraSystemAuditCommandlet::UNiagaraSystemAuditCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 73–76

```
74 Инициализирует — : Super(ObjectInitializer)
75 Пустое тело функции.
```

<a id="sym-380670"></a>

## UNiagaraSystemAuditCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 78 · function

```
int32 UNiagaraSystemAuditCommandlet::Main(const FString & Params)
```

AST · строки 78–205

```
80 Если (!FParse::Value(*Params, TEXT("AuditOutputFolder="), AuditOutputFolder))
83   Записывает в AuditOutputFolder значение FPaths::ProjectSavedDir() / TEXT("Audit")
87 Обновляет AuditOutputFolder операцией /= с FDateTime::Now().ToString()
89 Вызывает FParse::Value(*Params, TEXT("FilterCollection="), FilterCollection)
91 Объявляет — INiagaraModule& NiagaraModule = FModuleManager::LoadModuleChecked<INiagaraModule>("Niagara");
94 Объявляет — FString DataInterfacesToFindString;
95 Если (FParse::Value(*Params, TEXT("DataInterfacesToFind="), DataInterfacesToFindString, false))
97   Объявляет — TArray<FString> DataInterfaceNames;
98   Вызывает DataInterfacesToFindString.ParseIntoArray(DataInterfaceNames, TEXT(","))
99   Перебор — for (const FString& DIName : DataInterfaceNames)
101     Если (UClass* FoundClass = UClass::TryFindTypeSlow<UClass>(DIName, EFindFirstObjectOptions::ExactClass))
103       Вызывает DataInterfacesToFind.Add(FoundClass)
105     Иначе
107       Вызывает UE_LOGF(LogNiagaraSystemAuditCommandlet, Warning, "DataInterace %ls was not found so will not be searched", *DIName)
116 Объявляет — FString DeviceNamesArrayString;
117 Если ( FParse::Value(*Params, TEXT("DeviceProfilesToDisableGpu="), DeviceNamesArrayString, false))
119   Объявляет — TArray<FString> DeviceNamesArray;
120   Вызывает DeviceNamesArrayString.ParseIntoArray(DeviceNamesArray, TEXT(","))
122   Перебор — for (FString DeviceString : DeviceNamesArray)
124     Объявляет — FName DeviceName(DeviceString);
125     Объявляет — TObjectPtr<UDeviceProfile>* DeviceProfile = UDeviceProfileManager::Get().Profiles.FindByPredicate([&](UObject* Device) {return Device->GetFName() == DeviceName; });
126     Если (DeviceProfile)
128       Вызывает DeviceProfilesToDisableGpu.Add(*DeviceProfile)
134 Вызывает FParse::Bool(*Params, TEXT("RendererDetailed="), bRendererDetailed)
140 Объявляет — FString DINamesArrayString;
141 Если (FParse::Value(*Params, TEXT("CaptureDataInterfaceUsage="), DINamesArrayString, false))
143   Записывает в bCaptureDataInterfaceUsage значение true
145   Объявляет — TArray<FString> DINamesArray;
146   Вызывает DINamesArrayString.ParseIntoArray(DINamesArray, TEXT(","))
148   Перебор — for (FString DIString : DINamesArray)
150     Вызывает NiagaraDataInterfaceUsageToCapture.Add(FName(*DIString))
153 Иначе
155   Записывает в bCaptureDataInterfaceUsage значение FParse::Param(*Params, TEXT("CaptureDataInterfaceUsage"))
160 Объявляет — bool bRunValidation = false;
161 Вызывает FParse::Bool(*Params, TEXT("RunValidation="), bRunValidation)
162 Если ( bRunValidation )
164   Вызывает NiagaraValidationIssues.Reset(GetOutputFile(TEXT("NiagaraValidationIssues")))
168 Объявляет — FString PackagePathsString;
169 Если (FParse::Value(*Params, TEXT("PackagePaths="), PackagePathsString, false))
171   Объявляет — TArray<FString> PackagePathsStrings;
172   Вызывает PackagePathsString.ParseIntoArray(PackagePathsStrings, TEXT(","))
173   Перебор — for (const FString& v : PackagePathsStrings)
175     Вызывает PackagePaths.Add(FName(v))
179 Если (PackagePaths.Num() == 0 && FParse::Param(*Params, TEXT("GameContentOnly")))
181   Вызывает PackagePaths.Add(FName(TEXT("/Game")))
185 Объявляет — FString IncludeOnlyPackagesFileName;
186 Если (FParse::Value(*Params, TEXT("IncludeOnlyPackages="), IncludeOnlyPackagesFileName, false))
188   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
189   Если (PlatformFile.FileExists(*IncludeOnlyPackagesFileName))
191     Объявляет — TArray<FString> IncludeOnlyPackagesStringArray;
192     Вызывает FFileHelper::LoadFileToStringArray(IncludeOnlyPackagesStringArray, *IncludeOnlyPackagesFileName)
193     Перебор — for (const FString& Entry : IncludeOnlyPackagesStringArray)
195       Вызывает IncludeOnlyPackages.Add(FName(Entry))
200 Вызывает ProcessNiagaraSystems()
201 Вызывает DumpResults()
202 Вызывает NiagaraValidationIssues.Reset()
204 Возвращает 0
```

<a id="sym-380671"></a>

## UNiagaraSystemAuditCommandlet::Main::__anonbd47aea20202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 125 · function

```
UNiagaraSystemAuditCommandlet::Main::__anonbd47aea20202(UObject* Device)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [&]
125 Возвращает Device->GetFName() == DeviceName
```

<a id="sym-380672"></a>

## UNiagaraSystemAuditCommandlet::ProcessNiagaraSystems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 207 · function

```
bool UNiagaraSystemAuditCommandlet::ProcessNiagaraSystems()
```

AST · строки 207–574

```
209 Объявляет — using namespace NiagaraSystemAuditCommandletLocal;
211 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
212 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
213 Вызывает AssetRegistry.SearchAllAssets(true)
215 Объявляет — FARFilter Filter;
216 Записывает в Filter.PackagePaths значение PackagePaths
217 Записывает в Filter.bRecursivePaths значение true
219 Вызывает Filter.ClassPaths.Add(UNiagaraSystem::StaticClass()->GetClassPathName())
220 Если (!FilterCollection.IsEmpty())
222   Объявляет — ICollectionManager& CollectionManager = FCollectionManagerModule::GetModule().Get();
223   Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
224   Объявляет — FName CollectionName;
225   Объявляет — ECollectionShareType::Type ShareType = ECollectionShareType::CST_All;
226   Если (CollectionManager.TryParseCollectionPath(FilterCollection, &CollectionContainer, &CollectionName, &ShareType))
228     Вызывает CollectionContainer->GetObjectsInCollection(CollectionName, ShareType, Filter.SoftObjectPaths, ECollectionRecursionFlags::SelfAndChildren)
232 Объявляет — TArray<FAssetData> AssetList;
233 Вызывает AssetRegistry.GetAssets(Filter, AssetList)
235 Объявляет — const double StartProcessNiagaraSystemsTime = FPlatformTime::Seconds();
238 Объявляет — const UNiagaraSettings* NiagaraSettings = GetDefault<UNiagaraSettings>();
241 Объявляет — const FString DevelopersFolder = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir().LeftChop(1));
242 Объявляет — FString LastPackageName = TEXT("");
243 Объявляет — UPackage* CurrentPackage = nullptr;
245 Объявляет — const bool bColledGarbage = NiagaraValidationIssues.IsValid();
246 Объявляет — const int32 CollectGarbageFrequency = 256;
247 Объявляет — int32 CollectGarabageCounter = 0;
249 Перебор — for (const FAssetData& AssetIt : AssetList)
251   Объявляет — const FString SystemName = AssetIt.GetObjectPathString();
252   Объявляет — const FString PackageName = AssetIt.PackageName.ToString();
254   Если (IncludeOnlyPackages.Num())
256     Если (!IncludeOnlyPackages.Contains(AssetIt.PackagePath) && !IncludeOnlyPackages.Contains(FName(SystemName)))
258       Переходит к следующей итерации — continue;
262   Если (PackageName.StartsWith(DevelopersFolder))
265     Переходит к следующей итерации — continue;
268   Если (PackageName != LastPackageName)
270     Объявляет — UPackage* Package = ::LoadPackage(nullptr, *PackageName, LOAD_None);
271     Если (Package != nullptr)
273       Записывает в LastPackageName значение PackageName
274       Вызывает Package->FullyLoad()
275       Записывает в CurrentPackage значение Package
277     Иначе
279       Вызывает UE_LOGF(LogNiagaraSystemAuditCommandlet, Warning, "Failed to load package %ls processing %ls", *PackageName, *SystemName)
280       Записывает в CurrentPackage значение nullptr
284   Объявляет — const FString ShorterSystemName = AssetIt.AssetName.ToString();
285   Объявляет — UNiagaraSystem* NiagaraSystem = FindObject<UNiagaraSystem>(CurrentPackage, *ShorterSystemName);
286   Если (NiagaraSystem == nullptr)
288     Вызывает UE_LOGF(LogNiagaraSystemAuditCommandlet, Warning, "Failed to load Niagara system %ls", *SystemName)
289     Переходит к следующей итерации — continue;
292   Вызывает NiagaraSystem->WaitForCompilationComplete(true, false)
295   Объявляет — TSet<FName> SystemDataInterfacesWihPrereqs;
296   Объявляет — TSet<FName> SystemUserDataInterfaces;
297   Перебор — for (UNiagaraDataInterface* DataInterface : GetDataInterfaces(NiagaraSystem))
299     Если (bCaptureDataInterfaceUsage)
301       Объявляет — const FName DIClassName = DataInterface->GetClass()->GetFName();
302       Если ( NiagaraDataInterfaceUsageToCapture.IsEmpty() || NiagaraDataInterfaceUsageToCapture.Contains(DIClassName) )
304         Объявляет — FDataInterfaceUsage& DataInterfaceUsage = NiagaraDataInterfaceUsage.FindOrAdd(DataInterface->GetClass()->GetFName());
305         Операция — ++DataInterfaceUsage.UsageCount
306         Вызывает DataInterfaceUsage.Systems.Add(NiagaraSystem->GetFName())
310     Если (DataInterface->HasTickGroupPrereqs())
312       Вызывает SystemDataInterfacesWihPrereqs.Add(DataInterface->GetClass()->GetFName())
314     Если (DataInterfacesToFind.Contains(DataInterface->GetClass()))
316       Вызывает SystemUserDataInterfaces.Add(DataInterface->GetClass()->GetFName())
321   Объявляет — FString EmittersWithDynamicBounds;
322   Объявляет — FString EmittersWithSimulationStages;
323   Объявляет — bool bHasLights = false;
324   Объявляет — bool bHasEvents = false;
325   Объявляет — bool bHasGPUEmitters = false;
326   Объявляет — bool bHasCPUEmitters = false;
327   Объявляет — bool bHasStatelessEmitters = false;
329   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem->GetEmitterHandles())
331     Обновляет bHasStatelessEmitters операцией |= с (EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Stateless) && EmitterHandle.GetStatelessEmitter()
333     Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
334     Если (EmitterData == nullptr)
336       Переходит к следующей итерации — continue;
339     Если ( !EmitterHandle.GetIsEnabled() )
341       Переходит к следующей итерации — continue;
344     Обновляет bHasGPUEmitters операцией |= с EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim
345     Обновляет bHasCPUEmitters операцией |= с EmitterData->SimTarget != ENiagaraSimTarget::GPUComputeSim
347     Если (EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
350       Перебор — for (UDeviceProfile* DeviceProfile : DeviceProfilesToDisableGpu)
352         Объявляет — const int32 DeviceQualityLevelMask = EmitterData->Platforms.IsEnabledForDeviceProfile(DeviceProfile);
353         Если (DeviceQualityLevelMask != 0)
355           Цикл — for (int32 iQualityLevel = 0; iQualityLevel < NiagaraSettings->QualityLevels.Num(); ++iQualityLevel)
357             Если ( (DeviceQualityLevelMask & (1 << iQualityLevel)) != 0 )
359               Вызывает EmitterData->Platforms.SetDeviceProfileState(DeviceProfile, iQualityLevel, ENiagaraPlatformSelectionState::Disabled)
363           Вызывает PackagesToSave.AddUnique(CurrentPackage)
364           Вызывает CurrentPackage->SetDirtyFlag(true)
366           Вызывает UE_LOGF(LogNiagaraSystemAuditCommandlet, Log, "Disabling Emitter %ls for System %ls Device Quality Level Mask 0x%08x", *EmitterHandle.GetUniqueInstanceName(), *GetNameSafe(NiagaraSystem), DeviceQualityLevelMask)
371       Объявляет — TStringBuilder<512> GpuEmitterBuilder;
372       Вызывает GpuEmitterBuilder.Append(EmitterData->GetDebugSimName())
374       Вызывает GpuEmitterBuilder.Append(EmitterData->UsesInterpolatedSpawning() ? TEXT(",true") : TEXT(",false"))
376       Цикл — for (int32 iQualityLevel=0; iQualityLevel < NiagaraSettings->QualityLevels.Num(); ++iQualityLevel)
378         Объявляет — const bool bEnabled = EmitterData->Platforms.IsEffectQualityEnabled(iQualityLevel);
380         Объявляет — TArray<UDeviceProfile*> EnabledProfiles;
381         Объявляет — TArray<UDeviceProfile*> DisabledProfiles;
382         Вызывает EmitterData->Platforms.GetOverridenDeviceProfiles(iQualityLevel, EnabledProfiles, DisabledProfiles)
384         Вызывает GpuEmitterBuilder.Append(TEXT(","))
385         Вызывает GpuEmitterBuilder.Append(bEnabled ? TEXT("Enabled") : TEXT("Disabled"))
387         Перебор — for (UDeviceProfile* EnabledProfile : EnabledProfiles)
389           Вызывает GpuEmitterBuilder.Appendf(TEXT(" +%s"), *EnabledProfile->GetFName().ToString())
391         Перебор — for (UDeviceProfile* DisabledProfile : DisabledProfiles)
393           Вызывает GpuEmitterBuilder.Appendf(TEXT(" -%s"), *DisabledProfile->GetFName().ToString())
397       Вызывает GpuEmitterBuilder.Append(TEXT(","))
398       Перебор — for (const FNiagaraPlatformSetCVarCondition& Condition : EmitterData->Platforms.CVarConditions)
400         Вызывает GpuEmitterBuilder.Appendf(TEXT(" CVarName(%s)"), *Condition.CVarName.ToString())
403       Вызывает GpuEmitterBuilder.Append(TEXT(","))
404       Вызывает GpuEmitterBuilder.Append(NiagaraSystem->GetPathName())
405       Вызывает NiagaraSystemsWithGPUEmitters.Add(GpuEmitterBuilder.ToString())
408       Объявляет — const TArray<UNiagaraSimulationStageBase*>& SimulationStages = EmitterData->GetSimulationStages();
409       Если (SimulationStages.Num() > 0 )
411         Объявляет — int32 TotalIterations = 0;
412         Перебор — for (UNiagaraSimulationStageBase* SimStage : SimulationStages)
414           Объявляет — UNiagaraSimulationStageGeneric* SimStageGeneric = Cast<UNiagaraSimulationStageGeneric>(SimStage);
415           Если (SimStage->bEnabled && SimStageGeneric)
417             Обновляет TotalIterations операцией += с SimStageGeneric->NumIterations.GetDefaultValue<int32>()
420         Вызывает EmittersWithSimulationStages.Appendf(TEXT("%s(%d Stages %d Iterations) "), EmitterData->GetDebugSimName(), SimulationStages.Num(), TotalIterations)
424     Обновляет bHasEvents операцией |= с EmitterData->GetEventHandlers().Num() > 0
426     Перебор — for (UNiagaraRendererProperties* RendererProperties : EmitterData->GetRenderers())
428       Если (UNiagaraLightRendererProperties* LightRendererProperties = Cast<UNiagaraLightRendererProperties>(RendererProperties))
430         Записывает в bHasLights значение true
433       Если ( bRendererDetailed )
435         Если (UNiagaraRibbonRendererProperties* RibbonRendererProperties = Cast<UNiagaraRibbonRendererProperties>(RendererProperties))
437           Объявляет — static UEnum* NiagaraRibbonTessellationModeEnum = StaticEnum<ENiagaraRibbonTessellationMode>();
439           Объявляет — TStringBuilder<512> RendererBuilder;
440           Вызывает RendererBuilder.Append(EmitterHandle.GetInstance().Emitter->GetPathName())
441           Вызывает RendererBuilder.Append(TEXT(","))
442           Вызывает RendererBuilder.Append(NiagaraRibbonTessellationModeEnum->GetValueAsString(RibbonRendererProperties->TessellationMode))
443           Вызывает RendererBuilder.Append(TEXT(","))
444           Если (RibbonRendererProperties->bUseGPUInit)
446             Вызывает RendererBuilder.Append(TEXT("GPUInit=true "))
448           Если (EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
450             Вызывает RendererBuilder.Append(TEXT("GPUSim=true "))
452           Вызывает NiagaraRibbonRenderers.Add(RendererBuilder.ToString())
457     Если ( (EmitterData->CalculateBoundsMode == ENiagaraEmitterCalculateBoundMode::Dynamic) && !NiagaraSystem->bFixedBounds )
459       Объявляет — const FString EmitterName = EmitterHandle.GetUniqueInstanceName();
460       Если (EmittersWithDynamicBounds.Find(EmitterName) == INDEX_NONE)
462         Если (EmittersWithDynamicBounds.Len() != 0)
464           Вызывает EmittersWithDynamicBounds.Append(TEXT(" "))
466         Вызывает EmittersWithDynamicBounds.Append(EmitterName)
472   Если (NiagaraSystem->GetWarmupTime() > 0.0f)
474     Вызывает NiagaraSystemsWithWarmup.Add(FString::Printf(TEXT("%s,%f"), *NiagaraSystem->GetPathName(), NiagaraSystem->GetWarmupTime()))
477   Если (bHasLights)
479     Вызывает NiagaraSystemsWithLights.Add(NiagaraSystem->GetPathName())
482   Если (bHasEvents)
484     Вызывает NiagaraSystemsWithEvents.Add(NiagaraSystem->GetPathName())
487   Если (bHasStatelessEmitters)
489     Вызывает NiagaraSystemsWithStatelessEmitters.Add(NiagaraSystem->GetPathName())
492   Если (SystemDataInterfacesWihPrereqs.Num() > 0)
494     Объявляет — FString DataInterfaceNames;
495     Цикл — for (auto it = SystemDataInterfacesWihPrereqs.CreateConstIterator(); it; ++it)
497       Если (!DataInterfaceNames.IsEmpty())
499         Вызывает DataInterfaceNames.AppendChar(TEXT(' '))
501       Вызывает DataInterfaceNames.Append(*it->ToString())
503     Вызывает NiagaraSystemsWithPrerequisites.Add(FString::Printf(TEXT("%s,%s"), *NiagaraSystem->GetPathName(), *DataInterfaceNames))
506   Если ( !EmittersWithSimulationStages.IsEmpty() )
508     Вызывает NiagaraSystemsWithSimulationStages.Add(FString::Printf(TEXT("%s,%s"), *NiagaraSystem->GetPathName(), *EmittersWithSimulationStages))
511   Если (NiagaraSystem->ShouldCompressAttributes())
513     Объявляет — TStringBuilder<256> StringBuilder;
514     Вызывает StringBuilder.Append(NiagaraSystem->GetPathName())
515     Вызывает StringBuilder.Append(",")
516     Если (bHasGPUEmitters)
518       Вызывает StringBuilder.Append("GPU ")
520     Если (bHasCPUEmitters)
522       Вызывает StringBuilder.Append("CPU ")
525     Вызывает NiagaraSystemsWithCompression.Add(StringBuilder.ToString())
528   Если ( !EmittersWithDynamicBounds.IsEmpty() )
530     Вызывает NiagaraSystemsWithDynamicBounds.Add(FString::Printf(TEXT("%s,%s"), *NiagaraSystem->GetPathName(), *EmittersWithDynamicBounds))
533   Если (SystemUserDataInterfaces.Num() > 0)
535     Объявляет — FString DataInterfaceNames;
536     Цикл — for (auto it = SystemUserDataInterfaces.CreateConstIterator(); it; ++it)
538       Если (!DataInterfaceNames.IsEmpty())
540         Вызывает DataInterfaceNames.AppendChar(TEXT(' '))
542       Вызывает DataInterfaceNames.Append(*it->ToString())
544     Вызывает NiagaraSystemsWithDataInterfaceToFind.Add(FString::Printf(TEXT("%s,%s"), *NiagaraSystem->GetPathName(), *DataInterfaceNames))
548   Если (NiagaraValidationIssues.IsValid())
550     Вызывает RunValidation(NiagaraValidationIssues.Get(), NiagaraSystem)
553   Если (bColledGarbage && (++CollectGarabageCounter >= CollectGarbageFrequency) )
555     Записывает в CollectGarabageCounter значение 0
556     Вызывает ::CollectGarbage(RF_NoFlags)
561 Если ( PackagesToSave.Num() > 0 )
563   Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, true)
568 Вызывает ::CollectGarbage(RF_NoFlags)
570 Объявляет — double ProcessNiagaraSystemsTime = FPlatformTime::Seconds() - StartProcessNiagaraSystemsTime;
571 Вызывает UE_LOGF(LogNiagaraSystemAuditCommandlet, Log, "Took %5.3f seconds to process referenced Niagara systems...", ProcessNiagaraSystemsTime)
573 Возвращает true
```

<a id="sym-380673"></a>

## UNiagaraSystemAuditCommandlet::DumpResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 577 · function

```
void UNiagaraSystemAuditCommandlet::DumpResults()
```

AST · строки 577–630

```
580 Вызывает DumpSimpleSet(NiagaraSystemsWithWarmup, TEXT("NiagaraSystemsWithWarmup"), TEXT("Name,WarmupTime"))
581 Вызывает DumpSimpleSet(NiagaraSystemsWithLights, TEXT("NiagaraSystemsWithLights"), TEXT("Name"))
582 Вызывает DumpSimpleSet(NiagaraSystemsWithEvents, TEXT("NiagaraSystemsWithEvents"), TEXT("Name"))
583 Вызывает DumpSimpleSet(NiagaraSystemsWithPrerequisites, TEXT("NiagaraSystemsWithPrerequisites"), TEXT("Name,DataInterface"))
584 Вызывает DumpSimpleSet(NiagaraSystemsWithDynamicBounds, TEXT("NiagaraSystemsWithDynamicBounds"), TEXT("Name,Emitters With Dynamic Bounds"))
585 Если (DataInterfacesToFind.Num() > 0)
587   Вызывает DumpSimpleSet(NiagaraSystemsWithDataInterfaceToFind, TEXT("NiagaraSystemsWithDataInterfaceToFind"), TEXT("Name,DataInterface"))
589 Если (NiagaraSystemsWithGPUEmitters.Num() > 0)
591   Объявляет — TStringBuilder<512> HeaderString;
592   Вызывает HeaderString.Append(TEXT("Emitter Name,Interpolated Spawn"))
593   Перебор — for (const FText& QualityLevelName : GetDefault<UNiagaraSettings>()->QualityLevels)
595     Вызывает HeaderString.Append(TEXT(","))
596     Вызывает HeaderString.Append(QualityLevelName.ToString())
598   Вызывает HeaderString.Append(TEXT(",CVar Conditions,System Path"))
599   Вызывает DumpSimpleSet(NiagaraSystemsWithGPUEmitters, TEXT("NiagaraSystemsWithGPUEmitters"), HeaderString.ToString())
601 Вызывает DumpSimpleSet(NiagaraSystemsWithSimulationStages, TEXT("NiagaraSystemsWithSimulationStages"), TEXT("System,Emitters"))
602 Вызывает DumpSimpleSet(NiagaraSystemsWithCompression, TEXT("NiagaraSystemsWithCompression"), TEXT("System,ExecutionTypes"))
603 Вызывает DumpSimpleSet(NiagaraSystemsWithStatelessEmitters, TEXT("NiagaraSystemsWithStatelessEmitters"), TEXT("System"))
605 Если (NiagaraDataInterfaceUsage.Num() > 0)
607   Если ( FArchive* OutputStream = GetOutputFile(TEXT("NiagaraDataInterfaceUsage")) )
609     Вызывает OutputStream->Logf(TEXT("Name,Usage Count,Systems"))
610     Цикл — for ( auto UsageIt=NiagaraDataInterfaceUsage.CreateConstIterator(); UsageIt; ++UsageIt)
612       Объявляет — FString SystemList;
613       Перебор — for ( FName SystemName : UsageIt.Value().Systems )
615         Вызывает SystemList.Append(*SystemName.ToString())
616         Вызывает SystemList.AppendChar(' ')
619       Вызывает OutputStream->Logf(TEXT("%s,%d,%s"), *UsageIt.Key().ToString(), UsageIt.Value().UsageCount, *SystemList)
621     Вызывает OutputStream->Close()
622     Операция — delete OutputStream
626 Если (bRendererDetailed)
628   Вызывает DumpSimpleSet(NiagaraRibbonRenderers, TEXT("NiagaraRibbonRenderers"), TEXT("Name,TessellationMode,GPU"))
```

<a id="sym-380674"></a>

## UNiagaraSystemAuditCommandlet::DumpSimpleSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 632 · function

```
bool UNiagaraSystemAuditCommandlet::DumpSimpleSet(TSet<FString> & InSet,const TCHAR * InShortFilename,const TCHAR * OptionalHeader)
```

AST · строки 632–662

```
634 Если (InSet.Num() > 0)
636   Вызывает check(InShortFilename != NULL)
638   Объявляет — FArchive* OutputStream = GetOutputFile(InShortFilename);
639   Если (OutputStream != NULL)
641     Вызывает UE_LOGF(LogNiagaraSystemAuditCommandlet, Log, "Dumping '%ls' results...", InShortFilename)
642     Если (OptionalHeader != nullptr)
644       Вызывает OutputStream->Logf(TEXT("%s"), OptionalHeader)
647     Цикл — for (TSet<FString>::TIterator DumpIt(InSet); DumpIt; ++DumpIt)
649       Объявляет — FString ObjName = *DumpIt;
650       Вызывает OutputStream->Logf(TEXT("%s"), *ObjName)
653     Вызывает OutputStream->Close()
654     Операция — delete OutputStream
656   Иначе
658     Возвращает false
661 Возвращает true
```

<a id="sym-380675"></a>

## UNiagaraSystemAuditCommandlet::GetOutputFile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 664 · function

```
FArchive * UNiagaraSystemAuditCommandlet::GetOutputFile(const TCHAR * InShortFilename)
```

AST · строки 664–673

```
666 Объявляет — const FString Filename = FString::Printf(TEXT("%s/%s.csv"), *AuditOutputFolder, InShortFilename);
667 Объявляет — FArchive* OutputStream = IFileManager::Get().CreateDebugFileWriter(*Filename, FILEWRITE_AllowRead);
668 Если (OutputStream == NULL)
670   Вызывает UE_LOGF(LogNiagaraSystemAuditCommandlet, Warning, "Failed to create output stream %ls", *Filename)
672 Возвращает OutputStream
```

<a id="sym-380676"></a>

## UNiagaraSystemAuditCommandlet::GetDataInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 675 · function

```
TArray<class UNiagaraDataInterface * > UNiagaraSystemAuditCommandlet::GetDataInterfaces(class UNiagaraSystem * NiagaraSystem)
```

AST · строки 675–699

```
677 Объявляет — TArray<UNiagaraDataInterface*> DataInterfaces;
678 Перебор — for (UNiagaraDataInterface* DataInterface : NiagaraSystem->GetExposedParameters().GetDataInterfaces())
680   Если (DataInterface != nullptr)
682     Вызывает DataInterfaces.AddUnique(DataInterface)
686 Вызывает NiagaraSystem->ForEachScriptWithRuntimeData( [&DataInterfaces](const UNiagaraScript* Script, const FNiagaraScriptRuntimeData* ScriptRuntimeData) { for (const FNiagaraScriptResolvedDataInterfaceInfo& ResolveDataInterfaceInfo : ScriptRuntimeData->GetResolvedDataInterfaces()) { if ( UNiagaraDataInterface* DataInterface = ResolveDataInterfaceInfo.ResolvedDataInterface ) { DataInterfaces.AddUnique(DataInterface); } } } )
698 Возвращает DataInterfaces
```

<a id="sym-380677"></a>

## UNiagaraSystemAuditCommandlet::GetDataInterfaces::__anonbd47aea20302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraSystemAuditCommandlet.cpp, строка 688 · function

```
UNiagaraSystemAuditCommandlet::GetDataInterfaces::__anonbd47aea20302(const UNiagaraScript* Script, const FNiagaraScriptRuntimeData* ScriptRuntimeData)
```

Лямбда AST · строки 688–696

```
687 Захват лямбды — [&DataInterfaces]
689 Перебор — for (const FNiagaraScriptResolvedDataInterfaceInfo& ResolveDataInterfaceInfo : ScriptRuntimeData->GetResolvedDataInterfaces())
691   Если ( UNiagaraDataInterface* DataInterface = ResolveDataInterfaceInfo.ResolvedDataInterface )
693     Вызывает DataInterfaces.AddUnique(DataInterface)
```

<a id="sym-380678"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNiagaraTraversalCacheAuditCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-380679"></a>

## NiagaraTraversalCacheAuditUtility::TopLevelScriptToScriptName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 32 · function

```
FString NiagaraTraversalCacheAuditUtility::TopLevelScriptToScriptName(const UNiagaraScript * InScript)
```

AST · строки 32–64

```
34 Выбор ветви — switch (InScript->GetUsage())
36   Ветка ENiagaraScriptUsage::SystemSpawnScript
37     Возвращает "System spawn script"
38   Ветка ENiagaraScriptUsage::SystemUpdateScript
39     Возвращает "System update script"
40   Ветка ENiagaraScriptUsage::EmitterSpawnScript
41     Возвращает "Emitter spawn script"
42   Ветка ENiagaraScriptUsage::EmitterUpdateScript
43     Возвращает "Emitter update script"
44   Ветка ENiagaraScriptUsage::ParticleSpawnScript
45   Ветка ENiagaraScriptUsage::ParticleSpawnScriptInterpolated
46     Возвращает "Particle spawn script"
47   Ветка ENiagaraScriptUsage::ParticleUpdateScript
48     Возвращает "Particle update script"
49   Ветка ENiagaraScriptUsage::ParticleEventScript
50     Возвращает "Particle event script - " + InScript->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens)
51   Ветка ENiagaraScriptUsage::ParticleGPUComputeScript
52     Возвращает "Particle combined GPU script"
53   Ветка ENiagaraScriptUsage::ParticleSimulationStageScript
55     Объявляет — UNiagaraSimulationStageBase* SimulationStage = InScript->GetTypedOuter<UNiagaraSimulationStageBase>();
56     Объявляет — FString SimulationStageName = SimulationStage != nullptr ? SimulationStage->SimulationStageName.ToString() : InScript->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens);
59     Возвращает "Particle simulation stage script - " + SimulationStageName
61   Ветка default
62     Возвращает "Unknown script"
```

<a id="sym-380680"></a>

## NiagaraTraversalCacheAuditUtility::CollectCollectionDifferences

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 67 · function

```
void NiagaraTraversalCacheAuditUtility::CollectCollectionDifferences(const TCollection & Items,const TCollection & NewItems,TArray<TTransformedItem> & OutAddedItems,TArray<TTransformedItem> & OutRemovedItems,TItemTransformer Transformer)
```

AST · строки 67–86

```
72 Перебор — for (const TItem& NewItem : NewItems)
74   Если (Items.Contains(NewItem) == false)
76     Вызывает OutAddedItems.Add(Transformer(NewItem))
79 Перебор — for (const TItem& Item : Items)
81   Если (NewItems.Contains(Item) == false)
83     Вызывает OutRemovedItems.Add(Transformer(Item))
```

<a id="sym-380681"></a>

## NiagaraTraversalCacheAuditUtility::CompareCollections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 89 · function

```
bool NiagaraTraversalCacheAuditUtility::CompareCollections(TArray<TItem> & Items,TArray<TItem> & NewItems,TArray<TTransformedItem> & OutAddedItems,TArray<TTransformedItem> & OutRemovedItems,TSet<TItem> & HiddenItems,TSet<TItem> & NewHiddenItems,TArray<TTransformedItem> & OutAddedHiddenItems,TArray<TTransformedItem> & OutRemovedHiddenItems,TItemComparer Comparer,TItemTransformer Transformer)
```

AST · строки 89–121

```
96 Объявляет — auto ItemsMatchNewItems = [&](TArray<TItem>& Items, TArray<TItem>& NewItems)->bool { Items.Sort(Comparer); NewItems.Sort(Comparer); for (int32 ItemIndex = 0; ItemIndex < Items.Num(); ItemIndex++) { if (Items[ItemIndex] != NewItems[ItemIndex]) { return false; } } return true; };
110 Если (NewItems.Num() != Items.Num() || NewHiddenItems.Num() != HiddenItems.Num() || ItemsMatchNewItems(Items, NewItems) == false || HiddenItems.Includes(NewHiddenItems) == false)
115   Вызывает CollectCollectionDifferences<TArray<TItem>, TItem, TTransformedItem, TItemTransformer>(Items, NewItems, OutAddedItems, OutRemovedItems, Transformer)
116   Вызывает CollectCollectionDifferences<TSet<TItem>, TItem, TTransformedItem, TItemTransformer>(HiddenItems, NewHiddenItems, OutAddedHiddenItems, OutRemovedHiddenItems, Transformer)
117   Возвращает false
120 Возвращает true
```

<a id="sym-380682"></a>

## NiagaraTraversalCacheAuditUtility::CompareCollections::__anone68f71250102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 97 · function

```
bool NiagaraTraversalCacheAuditUtility::CompareCollections::__anone68f71250102(TArray<TItem>& Items, TArray<TItem>& NewItems)
```

Лямбда AST · строки 97–108

```
96 Захват лямбды — [&]
98 Вызывает Items.Sort(Comparer)
99 Вызывает NewItems.Sort(Comparer)
100 Цикл — for (int32 ItemIndex = 0; ItemIndex < Items.Num(); ItemIndex++)
102   Если (Items[ItemIndex] != NewItems[ItemIndex])
104     Возвращает false
107 Возвращает true
```

<a id="sym-380683"></a>

## UNiagaraTraversalCacheAuditCommandlet::FAuditResultFunctionData::CountDifferences

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 126 · function

```
int32 UNiagaraTraversalCacheAuditCommandlet::FAuditResultFunctionData::CountDifferences() const
```

Границы Ctags · строки 126–133

```
128 Возвращает AddedInputVariables.Num() + RemovedInputVariables.Num() + AddedHiddenInputVariables.Num() + RemovedHiddenInputVariables.Num() + AddedStaticInputPinVariables.Num() + RemovedStaticInputPinVariables.Num() + AddedHiddenStaticInputPinVariables.Num() + RemovedHiddenStaticInputPinVariables.Num()
```

<a id="sym-380684"></a>

## UNiagaraTraversalCacheAuditCommandlet::FAuditResultScriptData::CountDifferences

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 135 · function

```
int32 UNiagaraTraversalCacheAuditCommandlet::FAuditResultScriptData::CountDifferences() const
```

Границы Ctags · строки 135–143

```
137 Объявляет — int32 DifferenceCount = 0;
138 Перебор — for (const FAuditResultFunctionData& FunctionData : FunctionDatas)
140   Обновляет DifferenceCount операцией += с FunctionData.CountDifferences()
142 Возвращает DifferenceCount
```

<a id="sym-380685"></a>

## UNiagaraTraversalCacheAuditCommandlet::FAuditResultSystemData::CountDifferences

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 145 · function

```
int32 UNiagaraTraversalCacheAuditCommandlet::FAuditResultSystemData::CountDifferences() const
```

Границы Ctags · строки 145–153

```
147 Объявляет — int32 DifferenceCount = 0;
148 Перебор — for (const FAuditResultScriptData& ScriptData : ScriptDatas)
150   Обновляет DifferenceCount операцией += с ScriptData.CountDifferences()
152 Возвращает DifferenceCount
```

<a id="sym-380686"></a>

## UNiagaraTraversalCacheAuditCommandlet::UNiagaraTraversalCacheAuditCommandlet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 155 · function

```
UNiagaraTraversalCacheAuditCommandlet::UNiagaraTraversalCacheAuditCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 155–158

```
156 Инициализирует — : Super(ObjectInitializer)
157 Пустое тело функции.
```

<a id="sym-380687"></a>

## UNiagaraTraversalCacheAuditCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 160 · function

```
int32 UNiagaraTraversalCacheAuditCommandlet::Main(const FString & Params)
```

AST · строки 160–206

```
162 Объявляет — TArray<FString> Tokens;
163 Объявляет — TArray<FString> Switches;
165 Вызывает ParseCommandLine(*Params, Tokens, Switches)
166 Если (Switches.Contains(TEXT("pause")))
168   Объявляет — int32 WaitSeconds = 20;
170   Объявляет — const double EndSeconds = FPlatformTime::Seconds() + WaitSeconds;
171   Вызывает UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Display, "Pausing for %i seconds.", WaitSeconds)
172   Цикл с условием — while (FPlatformTime::Seconds() < EndSeconds)
174     Вызывает FPlatformProcess::Sleep(1)
177     Вызывает CommandletHelpers::TickEngine()
180     Если (IsEngineExitRequested())
182       Выходит из ближайшего цикла или switch — break;
186   Вызывает UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Display, "Pause finished.")
189 Объявляет — int32 MaxErrorsParam;
190 Если (FParse::Value(*Params, TEXT("MaxErrors="), MaxErrorsParam))
192   Записывает в MaxErrorCount значение MaxErrorsParam
195 Записывает в EnableTraversalCacheCVar значение IConsoleManager::Get().FindConsoleVariable(TEXT("fx.Niagara.EnableTraversalCache"), false)
196 Объявляет — int32 EnableTraversalCachePreAuditValue = EnableTraversalCacheCVar->GetInt();
198 Объявляет — TArray<FString> SystemPaths;
199 Вызывает GatherAllSystemPaths(SystemPaths)
201 Объявляет — FAuditResults Results;
202 Вызывает AuditSystems(SystemPaths, Results)
204 Вызывает EnableTraversalCacheCVar->SetWithCurrentPriority(EnableTraversalCachePreAuditValue)
205 Возвращает 0
```

<a id="sym-380688"></a>

## UNiagaraTraversalCacheAuditCommandlet::GatherAllSystemPaths

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 208 · function

```
void UNiagaraTraversalCacheAuditCommandlet::GatherAllSystemPaths(TArray<FString> & OutSystemPaths) const
```

AST · строки 208–222

```
210 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
211 Вызывает AssetRegistryModule.Get().SearchAllAssets(true)
212 Объявляет — TArray<FAssetData> SystemAssets;
213 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UNiagaraSystem::StaticClass()->GetClassPathName(), SystemAssets)
215 Вызывает OutSystemPaths.Reserve(SystemAssets.Num())
216 Перебор — for (FAssetData& SystemAsset : SystemAssets)
218   Вызывает OutSystemPaths.Add(SystemAsset.PackageName.ToString())
221 Вызывает OutSystemPaths.Sort()
```

<a id="sym-380689"></a>

## UNiagaraTraversalCacheAuditCommandlet::CollectFunctionData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 224 · function

```
void UNiagaraTraversalCacheAuditCommandlet::CollectFunctionData(UNiagaraSystem & System,const FNiagaraEmitterHandle * EmitterHandle,UNiagaraScript * Script,TArray<FFunctionData> & OutFunctionDatas) const
```

AST · строки 224–251

```
226 Если (Script == nullptr)
228   Завершает вызов без значения
231 Объявляет — TArray<UNiagaraNode*> TraversedNodes;
232 Объявляет — const UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(Script->GetSource(FGuid()));
233 Вызывает ScriptSource->NodeGraph->BuildTraversal(TraversedNodes, Script->GetUsage(), Script->GetUsageId())
234 Перебор — for (UNiagaraNode* TraversedNode : TraversedNodes)
236   Объявляет — UNiagaraNodeFunctionCall* FunctionCallNode = Cast<UNiagaraNodeFunctionCall>(TraversedNode);
237   Если (FunctionCallNode != nullptr)
239     Объявляет — FFunctionData& FunctionData = OutFunctionDatas.AddDefaulted_GetRef();
240     Записывает в FunctionData.FunctionCallNode значение FunctionCallNode
242     Объявляет — FCompileConstantResolver CompileConstantResolver = EmitterHandle == nullptr ? FCompileConstantResolver(&System, Script->GetUsage()) : FCompileConstantResolver(EmitterHandle->GetInstance(), Script->GetUsage());
246     Объявляет — FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions Options = FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions::ModuleInputsOnly;
247     Вызывает FNiagaraStackGraphUtilities::GetStackFunctionInputs(*FunctionCallNode, FunctionData.InputVariables, FunctionData.HiddenInputVariables, CompileConstantResolver, Options)
248     Вызывает FNiagaraStackGraphUtilities::GetStackFunctionStaticSwitchPins(*FunctionCallNode, FunctionData.InputPins, FunctionData.HiddenInputPins, CompileConstantResolver)
```

<a id="sym-380690"></a>

## UNiagaraTraversalCacheAuditCommandlet::CollectScriptData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 253 · function

```
void UNiagaraTraversalCacheAuditCommandlet::CollectScriptData(UNiagaraSystem * System,const FNiagaraEmitterHandle * EmitterHandle,UNiagaraScript * Script,TArray<FScriptData> & OutScriptDatas) const
```

AST · строки 253–259

```
255 Объявляет — FScriptData& ScriptData = OutScriptDatas.AddDefaulted_GetRef();
256 Записывает в ScriptData.Script значение Script
257 Записывает в ScriptData.EmitterHandle значение EmitterHandle
258 Вызывает CollectFunctionData(*System, EmitterHandle, Script, ScriptData.FunctionDatas)
```

<a id="sym-380691"></a>

## UNiagaraTraversalCacheAuditCommandlet::CollectScriptDataForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 261 · function

```
void UNiagaraTraversalCacheAuditCommandlet::CollectScriptDataForSystem(FSystemData & SystemData) const
```

AST · строки 261–281

```
263 Вызывает CollectScriptData(SystemData.System, nullptr, SystemData.System->GetSystemSpawnScript(), SystemData.ScriptDatas)
264 Вызывает CollectScriptData(SystemData.System, nullptr, SystemData.System->GetSystemUpdateScript(), SystemData.ScriptDatas)
265 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : SystemData.System->GetEmitterHandles())
267   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetInstance().GetEmitterData();
268   Вызывает CollectScriptData(SystemData.System, &EmitterHandle, EmitterData->EmitterSpawnScriptProps.Script, SystemData.ScriptDatas)
269   Вызывает CollectScriptData(SystemData.System, &EmitterHandle, EmitterData->EmitterUpdateScriptProps.Script, SystemData.ScriptDatas)
270   Вызывает CollectScriptData(SystemData.System, &EmitterHandle, EmitterData->SpawnScriptProps.Script, SystemData.ScriptDatas)
271   Вызывает CollectScriptData(SystemData.System, &EmitterHandle, EmitterData->UpdateScriptProps.Script, SystemData.ScriptDatas)
272   Перебор — for (const FNiagaraEventScriptProperties& EventScript : EmitterData->EventHandlerScriptProps)
274     Вызывает CollectScriptData(SystemData.System, &EmitterHandle, EventScript.Script, SystemData.ScriptDatas)
276   Перебор — for (UNiagaraSimulationStageBase* SimulationStage : EmitterData->GetSimulationStages())
278     Вызывает CollectScriptData(SystemData.System, &EmitterHandle, SimulationStage->Script, SystemData.ScriptDatas)
```

<a id="sym-380692"></a>

## UNiagaraTraversalCacheAuditCommandlet::AuditScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 283 · function

```
void UNiagaraTraversalCacheAuditCommandlet::AuditScript(UNiagaraSystem & AuditSystem,FScriptData & AuditScriptData,TArray<FAuditResultScriptData> & OutScriptResults) const
```

AST · строки 283–358

```
285 Объявляет — using namespace NiagaraTraversalCacheAuditUtility;
287 Объявляет — TArray<FFunctionData> TraversalCacheFunctionDatas;
288 Вызывает CollectFunctionData(AuditSystem, AuditScriptData.EmitterHandle, AuditScriptData.Script, TraversalCacheFunctionDatas)
290 Объявляет — TArray<FAuditResultFunctionData> FunctionResults;
291 Перебор — for (FFunctionData& AuditFunctionData : AuditScriptData.FunctionDatas)
293   Объявляет — FFunctionData* TraversalCacheFunctionData = TraversalCacheFunctionDatas.FindByPredicate([&AuditFunctionData](const FFunctionData& TraversalCacheFunctionData) { return TraversalCacheFunctionData.FunctionCallNode == AuditFunctionData.FunctionCallNode; });
295   Если (TraversalCacheFunctionData == nullptr)
297     Объявляет — FString ScriptName = AuditScriptData.EmitterHandle != nullptr ? FString::Printf(TEXT("%s - %s"), *AuditScriptData.EmitterHandle->GetUniqueInstanceName(), *TopLevelScriptToScriptName(AuditScriptData.Script)) : TopLevelScriptToScriptName(AuditScriptData.Script);
300     Вызывает UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Error, "System: %ls - Script %ls - Function %ls - Not found in traversal cache data.", *AuditSystem.GetPathName(), *ScriptName, *AuditFunctionData.FunctionCallNode->GetFunctionName())
303   Иначе
305     Объявляет — TArray<FNiagaraVariableBase> AddedInputVariables;
306     Объявляет — TArray<FNiagaraVariableBase> RemovedInputVariables;
307     Объявляет — TArray<FNiagaraVariableBase> AddedHiddenInputVariables;
308     Объявляет — TArray<FNiagaraVariableBase> RemovedHiddenInputVariables;
309     Объявляет — auto CompareVariablesForSort = [](const FNiagaraVariable& A, const FNiagaraVariable& B) { return A.GetName().ToString() < B.GetName().ToString(); };
310     Объявляет — auto TransformVariableToVariableBase = [](const FNiagaraVariable& Item)->FNiagaraVariableBase { return Item; };
311     Объявляет — bool bVariableCompareMatched = CompareCollections( AuditFunctionData.InputVariables, TraversalCacheFunctionData->InputVariables, AddedInputVariables, RemovedInputVariables, AuditFunctionData.HiddenInputVariables, TraversalCacheFunctionData->HiddenInputVariables, AddedHiddenInputVariables, RemovedHiddenInputVariables, CompareVariablesForSort, TransformVariableToVariableBase);
318     Объявляет — TArray<FNiagaraVariableBase> AddedStaticInputPinVariables;
319     Объявляет — TArray<FNiagaraVariableBase> RemovedStaticInputPinVariables;
320     Объявляет — TArray<FNiagaraVariableBase> AddedHiddenStaticInputPinVariables;
321     Объявляет — TArray<FNiagaraVariableBase> RemovedHiddenStaticInputPinVariables;
322     Объявляет — auto ComparePinsForSort = [](const UEdGraphPin& A, const UEdGraphPin& B) { return A.PinName.ToString() < B.PinName.ToString(); };
323     Объявляет — auto TransformPinToVariableBase = [](const UEdGraphPin* Pin)->FNiagaraVariableBase { return UEdGraphSchema_Niagara::PinToNiagaraVariable(Pin); };
324     Объявляет — bool bPinCompareMatched = CompareCollections( AuditFunctionData.InputPins, TraversalCacheFunctionData->InputPins, AddedStaticInputPinVariables, RemovedStaticInputPinVariables, AuditFunctionData.HiddenInputPins, TraversalCacheFunctionData->HiddenInputPins, AddedHiddenStaticInputPinVariables, RemovedHiddenStaticInputPinVariables, ComparePinsForSort, TransformPinToVariableBase);
331     Если (bVariableCompareMatched == false || bPinCompareMatched == false)
333       Объявляет — FAuditResultFunctionData& FunctionResult = FunctionResults.AddDefaulted_GetRef();
334       Записывает в FunctionResult.FunctionName значение TraversalCacheFunctionData->FunctionCallNode->GetFunctionName()
335       Записывает в FunctionResult.FunctionScriptPath значение *TraversalCacheFunctionData->FunctionCallNode->FunctionScript->GetPathName()
336       Записывает в FunctionResult.bFunctionEnabled значение TraversalCacheFunctionData->FunctionCallNode->GetDesiredEnabledState() != ENodeEnabledState::Disabled
338       Записывает в FunctionResult.AddedInputVariables значение AddedInputVariables
339       Записывает в FunctionResult.RemovedInputVariables значение RemovedInputVariables
340       Записывает в FunctionResult.AddedHiddenInputVariables значение AddedHiddenInputVariables
341       Записывает в FunctionResult.RemovedHiddenInputVariables значение RemovedHiddenInputVariables
343       Записывает в FunctionResult.AddedStaticInputPinVariables значение AddedStaticInputPinVariables
344       Записывает в FunctionResult.RemovedStaticInputPinVariables значение RemovedStaticInputPinVariables
345       Записывает в FunctionResult.AddedHiddenStaticInputPinVariables значение AddedHiddenStaticInputPinVariables
346       Записывает в FunctionResult.RemovedHiddenStaticInputPinVariables значение RemovedHiddenStaticInputPinVariables
351 Если (FunctionResults.Num() > 0)
353   Объявляет — FAuditResultScriptData& ScriptResult = OutScriptResults.AddDefaulted_GetRef();
354   Записывает в ScriptResult.ScriptName значение TopLevelScriptToScriptName(AuditScriptData.Script)
355   Записывает в ScriptResult.EmitterName значение AuditScriptData.EmitterHandle != nullptr ? AuditScriptData.EmitterHandle->GetUniqueInstanceName() : TEXT("")
356   Записывает в ScriptResult.FunctionDatas значение FunctionResults
```

<a id="sym-380693"></a>

## UNiagaraTraversalCacheAuditCommandlet::AuditScript::__anone68f71250202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 294 · function

```
UNiagaraTraversalCacheAuditCommandlet::AuditScript::__anone68f71250202(const FFunctionData& TraversalCacheFunctionData)
```

Лямбда AST · строки 294–294

```
293 Захват лямбды — [&AuditFunctionData]
294 Возвращает TraversalCacheFunctionData.FunctionCallNode == AuditFunctionData.FunctionCallNode
```

<a id="sym-380694"></a>

## UNiagaraTraversalCacheAuditCommandlet::AuditScript::__anone68f71250302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 309 · function

```
UNiagaraTraversalCacheAuditCommandlet::AuditScript::__anone68f71250302(const FNiagaraVariable& A, const FNiagaraVariable& B)
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — []
309 Возвращает A.GetName().ToString() < B.GetName().ToString()
```

<a id="sym-380695"></a>

## UNiagaraTraversalCacheAuditCommandlet::AuditScript::__anone68f71250402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 310 · function

```
FNiagaraVariableBase UNiagaraTraversalCacheAuditCommandlet::AuditScript::__anone68f71250402(const FNiagaraVariable& Item)
```

Лямбда AST · строки 310–310

```
310 Захват лямбды — []
310 Возвращает Item
```

<a id="sym-380696"></a>

## UNiagaraTraversalCacheAuditCommandlet::AuditScript::__anone68f71250502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 322 · function

```
UNiagaraTraversalCacheAuditCommandlet::AuditScript::__anone68f71250502(const UEdGraphPin& A, const UEdGraphPin& B)
```

Лямбда AST · строки 322–322

```
322 Захват лямбды — []
322 Возвращает A.PinName.ToString() < B.PinName.ToString()
```

<a id="sym-380697"></a>

## UNiagaraTraversalCacheAuditCommandlet::AuditScript::__anone68f71250602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 323 · function

```
FNiagaraVariableBase UNiagaraTraversalCacheAuditCommandlet::AuditScript::__anone68f71250602(const UEdGraphPin* Pin)
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — []
323 Возвращает UEdGraphSchema_Niagara::PinToNiagaraVariable(Pin)
```

<a id="sym-380698"></a>

## UNiagaraTraversalCacheAuditCommandlet::LogSystemResult

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 360 · function

```
void UNiagaraTraversalCacheAuditCommandlet::LogSystemResult(const FAuditResultSystemData & SystemResult,int32 SystemResultIndex) const
```

AST · строки 360–395

```
362 Перебор — for (const FAuditResultScriptData& ScriptResult : SystemResult.ScriptDatas)
364   Вызывает UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Error, "[%i] System: %ls Emitter: %ls", SystemResultIndex + 1, *SystemResult.SystemPath, *ScriptResult.EmitterName)
366   Перебор — for (const FAuditResultFunctionData& FunctionResult : ScriptResult.FunctionDatas)
368     Объявляет — TArray<FString> DifferenceStrings;
369     Если (FunctionResult.AddedInputVariables.Num() > 0 || FunctionResult.RemovedInputVariables.Num() > 0)
371       Вызывает DifferenceStrings.Add(TEXT("Input Variables"))
373     Если (FunctionResult.AddedHiddenInputVariables.Num() > 0 || FunctionResult.RemovedHiddenInputVariables.Num() > 0)
375       Вызывает DifferenceStrings.Add(TEXT("Hidden Input Variables"))
377     Если (FunctionResult.AddedStaticInputPinVariables.Num() > 0 || FunctionResult.RemovedStaticInputPinVariables.Num() > 0)
379       Вызывает DifferenceStrings.Add(TEXT("Static Pins"))
381     Если (FunctionResult.AddedHiddenStaticInputPinVariables.Num() > 0 || FunctionResult.RemovedHiddenStaticInputPinVariables.Num() > 0)
383       Вызывает DifferenceStrings.Add(TEXT("Hidden Static Pins"))
385     Объявляет — FString DifferenceString = FString::Join(DifferenceStrings, TEXT(", "));
385     Операция — ;
386     Вызывает UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Error, "[%i] Script: %ls Function: %ls%ls Function Script: %ls Difference: %ls", SystemResultIndex + 1, *ScriptResult.ScriptName, *FunctionResult.FunctionName, FunctionResult.bFunctionEnabled ? TEXT("") : TEXT(" (Disabled)"), FunctionResult.FunctionScriptPath != NAME_None ? *FunctionResult.FunctionScriptPath.ToString() : TEXT("(none)"), *DifferenceString)
```

<a id="sym-380699"></a>

## UNiagaraTraversalCacheAuditCommandlet::AuditSystems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 397 · function

```
void UNiagaraTraversalCacheAuditCommandlet::AuditSystems(const TArray<FString> & SystemPaths,FAuditResults & Results) const
```

AST · строки 397–480

```
399 Объявляет — int32 NumBatches = FMath::CeilToInt((float)SystemPaths.Num() / BatchSize);
400 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches && (MaxErrorCount == 0 || Results.ErrorCount < MaxErrorCount); BatchIndex++)
403   Вызывает EnableTraversalCacheCVar->SetWithCurrentPriority(0)
404   Объявляет — TArray<FSystemData> BatchSystems;
405   Объявляет — int32 SystemPathStartIndex = BatchIndex * BatchSize;
406   Объявляет — int32 SystemPathEndIndex = FMath::Min(SystemPathStartIndex + BatchSize, SystemPaths.Num());
407   Цикл — for (int32 SystemPathIndex = SystemPathStartIndex; SystemPathIndex < SystemPathEndIndex; SystemPathIndex++)
409     Объявляет — FSystemData& SystemData = BatchSystems.AddDefaulted_GetRef();
410     Записывает в SystemData.SystemPath значение SystemPaths[SystemPathIndex]
411     Записывает в SystemData.System значение LoadObject<UNiagaraSystem>(GetTransientPackage(), *SystemData.SystemPath)
412     Если (SystemData.System == nullptr)
414       Вызывает UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Warning, "[%i / %i] Load failed - %ls", SystemPathIndex + 1, SystemPaths.Num(), *SystemData.SystemPath)
416     Иначе
418       Вызывает UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Display, "[%i / %i] Loaded - %ls", SystemPathIndex + 1, SystemPaths.Num(), *SystemData.SystemPath)
419       Вызывает SystemData.System->WaitForCompilationComplete()
424   Цикл — for (int32 BatchSystemIndex = 0; BatchSystemIndex < BatchSystems.Num(); BatchSystemIndex++)
426     Объявляет — FSystemData& SystemData = BatchSystems[BatchSystemIndex];
427     Объявляет — int32 SystemPathIndex = SystemPathStartIndex + BatchSystemIndex;
428     Если (SystemData.System == nullptr)
430       Переходит к следующей итерации — continue;
433     Вызывает UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Display, "[%i / %i] Collecting Legacy Data - %ls", SystemPathIndex + 1, SystemPaths.Num(), *SystemPaths[SystemPathIndex])
434     Вызывает CollectScriptDataForSystem(SystemData)
438   Вызывает EnableTraversalCacheCVar->SetWithCurrentPriority(1)
439   Вызывает ParallelFor(BatchSystems.Num(), [&](int32 BatchSystemIndex) { if (MaxErrorCount != 0 && Results.ErrorCount > MaxErrorCount) { return; } int32 SystemPathIndex = SystemPathStartIndex + BatchSystemIndex; FSystemData& AuditSystemData = BatchSystems[BatchSystemIndex]; if (AuditSystemData.System == nullptr) { UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Warning, "[%i / %i] Skipping Validation - %ls wasn't loaded", SystemPathIndex + 1, SystemPaths.Num(), *SystemPaths[SystemPathIndex]); return; } UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Display, "[%i / %i] Validating - %ls", SystemPathIndex + 1, SystemPaths.Num(), *SystemPaths[SystemPathIndex]); TArray<FAuditResultScriptData> ScriptResults; for (FScriptData& AuditScriptData : AuditSystemData.ScriptDatas) { AuditScript(*AuditSystemData.System, AuditScriptData, ScriptResults); } if (ScriptResults.Num() > 0) { FScopeLock ResultLock(&ResultCS); FAuditResultSystemData& SystemResult = Results.SystemDatas.AddDefaulted_GetRef(); SystemResult.SystemPath = AuditSystemData.SystemPath; SystemResult.ScriptDatas = ScriptResults; LogSystemResult(SystemResult, Results.SystemDatas.Num() - 1); Results.ErrorCount += SystemResult.CountDifferences(); } })
473   Вызывает ::CollectGarbage(RF_NoFlags)
476 Если (Results.SystemDatas.Num() > 0 && bWriteCSV)
478   Вызывает WriteCSVFile(Results)
```

<a id="sym-380700"></a>

## UNiagaraTraversalCacheAuditCommandlet::AuditSystems::__anone68f71250702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 440 · function

```
UNiagaraTraversalCacheAuditCommandlet::AuditSystems::__anone68f71250702(int32 BatchSystemIndex)
```

Лямбда AST · строки 440–470

```
439 Захват лямбды — [&]
441 Если (MaxErrorCount != 0 && Results.ErrorCount > MaxErrorCount)
443   Завершает вызов без значения
445 Объявляет — int32 SystemPathIndex = SystemPathStartIndex + BatchSystemIndex;
446 Объявляет — FSystemData& AuditSystemData = BatchSystems[BatchSystemIndex];
447 Если (AuditSystemData.System == nullptr)
449   Вызывает UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Warning, "[%i / %i] Skipping Validation - %ls wasn't loaded", SystemPathIndex + 1, SystemPaths.Num(), *SystemPaths[SystemPathIndex])
450   Завершает вызов без значения
453 Вызывает UE_LOGF(LogNiagaraTraversalCacheAuditCommandlet, Display, "[%i / %i] Validating - %ls", SystemPathIndex + 1, SystemPaths.Num(), *SystemPaths[SystemPathIndex])
455 Объявляет — TArray<FAuditResultScriptData> ScriptResults;
456 Перебор — for (FScriptData& AuditScriptData : AuditSystemData.ScriptDatas)
458   Вызывает AuditScript(*AuditSystemData.System, AuditScriptData, ScriptResults)
461 Если (ScriptResults.Num() > 0)
463   Объявляет — FScopeLock ResultLock(&ResultCS);
464   Объявляет — FAuditResultSystemData& SystemResult = Results.SystemDatas.AddDefaulted_GetRef();
465   Записывает в SystemResult.SystemPath значение AuditSystemData.SystemPath
466   Записывает в SystemResult.ScriptDatas значение ScriptResults
467   Вызывает LogSystemResult(SystemResult, Results.SystemDatas.Num() - 1)
468   Обновляет Results.ErrorCount операцией += с SystemResult.CountDifferences()
```

<a id="sym-380701"></a>

## UNiagaraTraversalCacheAuditCommandlet::WriteCSVFile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 482 · function

```
void UNiagaraTraversalCacheAuditCommandlet::WriteCSVFile(const FAuditResults & Results) const
```

AST · строки 482–528

```
484 Объявляет — int32 Year, Month, DayOfWeek, Day, Hour, Min, Sec, MSec;
485 Вызывает FPlatformTime::SystemTime(Year, Month, DayOfWeek, Day, Hour, Min, Sec, MSec)
486 Объявляет — FString FileName = FString::Printf(TEXT("TraversalCache_%04i-%02i-%02i_%02i-%02i-%02i.csv"), Year, Month, Day, Hour, Min, Sec);
487 Объявляет — const FString AuditFilePath = FPaths::ProjectSavedDir() / TEXT("Audit") / FileName;
489 Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*AuditFilePath));
490 Объявляет — TUniquePtr<FOutputDeviceArchiveWrapper> OutputStream(new FOutputDeviceArchiveWrapper(FileArchive.Get()));
492 Объявляет — auto AddRows = [&OutputStream]( const FAuditResultSystemData& SystemResult, const FAuditResultScriptData& ScriptResult, const FAuditResultFunctionData& FunctionResult, const TArray<FNiagaraVariableBase>& ItemVariables, const FString& TypeString, const FString& OperationString) { for (const FNiagaraVariableBase& ItemVariable : ItemVariables) { OutputStream->Logf(TEXT("%s, %s, %s, %s, %s, %s, %s, %s"), *SystemResult.SystemPath, *ScriptResult.EmitterName, *ScriptResult.ScriptName, *FunctionResult.FunctionName, FunctionResult.bFunctionEnabled ? TEXT("Enabled") : TEXT("Disabled"), *TypeString, *OperationString, *ItemVariable.GetName().ToString()); } };
509 Вызывает OutputStream->Log(TEXT("SystemPath, EmitterName, ScriptName, FunctionName, Enabled, Type, Operation, Name"))
510 Перебор — for (const FAuditResultSystemData& SystemResult : Results.SystemDatas)
512   Перебор — for (const FAuditResultScriptData& ScriptResult : SystemResult.ScriptDatas)
514     Перебор — for (const FAuditResultFunctionData& FunctionResult : ScriptResult.FunctionDatas)
516       Вызывает AddRows(SystemResult, ScriptResult, FunctionResult, FunctionResult.AddedInputVariables, TEXT("InputVariable"), TEXT("Added"))
517       Вызывает AddRows(SystemResult, ScriptResult, FunctionResult, FunctionResult.RemovedInputVariables, TEXT("InputVariable"), TEXT("Removed"))
518       Вызывает AddRows(SystemResult, ScriptResult, FunctionResult, FunctionResult.AddedHiddenInputVariables, TEXT("HiddenInputVariable"), TEXT("Added"))
519       Вызывает AddRows(SystemResult, ScriptResult, FunctionResult, FunctionResult.RemovedHiddenInputVariables, TEXT("HiddenInputVariable"), TEXT("Removed"))
521       Вызывает AddRows(SystemResult, ScriptResult, FunctionResult, FunctionResult.AddedStaticInputPinVariables, TEXT("StaticInputPin"), TEXT("Added"))
522       Вызывает AddRows(SystemResult, ScriptResult, FunctionResult, FunctionResult.RemovedStaticInputPinVariables, TEXT("StaticInputPin"), TEXT("Removed"))
523       Вызывает AddRows(SystemResult, ScriptResult, FunctionResult, FunctionResult.AddedHiddenStaticInputPinVariables, TEXT("HiddenStaticInputPin"), TEXT("Added"))
524       Вызывает AddRows(SystemResult, ScriptResult, FunctionResult, FunctionResult.RemovedHiddenStaticInputPinVariables, TEXT("HiddenStaticInputPin"), TEXT("Removed"))
```

<a id="sym-380702"></a>

## UNiagaraTraversalCacheAuditCommandlet::WriteCSVFile::__anone68f71250802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Commandlets/NiagaraTraversalCacheAuditCommandlet.cpp, строка 499 · function

```
UNiagaraTraversalCacheAuditCommandlet::WriteCSVFile::__anone68f71250802( const FAuditResultSystemData& SystemResult, const FAuditResultScriptData& ScriptResult, const FAuditResultFunctionData& FunctionResult, const TArray<FNiagaraVariableBase>& ItemVariables, const FString& TypeString, const FString& OperationString)
```

Лямбда AST · строки 499–507

```
492 Захват лямбды — [&OutputStream]
500 Перебор — for (const FNiagaraVariableBase& ItemVariable : ItemVariables)
502   Вызывает OutputStream->Logf(TEXT("%s, %s, %s, %s, %s, %s, %s, %s"), *SystemResult.SystemPath, *ScriptResult.EmitterName, *ScriptResult.ScriptName, *FunctionResult.FunctionName, FunctionResult.bFunctionEnabled ? TEXT("Enabled") : TEXT("Disabled"), *TypeString, *OperationString, *ItemVariable.GetName().ToString())
```

<a id="sym-380703"></a>

## FNiagaraFavoriteActionsProfile::IsFavorite

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Config/NiagaraFavoriteActionsConfig.cpp, строка 9 · function

```
bool FNiagaraFavoriteActionsProfile::IsFavorite(FNiagaraFavoritesActionData InAction)
```

AST · строки 9–22

```
11 Если (InAction.ActionIdentifier.IsValid() == false)
13   Возвращает false
16 Если (InAction.bFavoriteByDefault)
18   Возвращает UnfavoriteActions.Contains(InAction.ActionIdentifier) == false
21 Возвращает FavoriteActions.Contains(InAction.ActionIdentifier)
```

<a id="sym-380704"></a>

## FNiagaraFavoriteActionsProfile::ToggleFavoriteAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Config/NiagaraFavoriteActionsConfig.cpp, строка 24 · function

```
void FNiagaraFavoriteActionsProfile::ToggleFavoriteAction(FNiagaraFavoritesActionData InAction)
```

AST · строки 24–48

```
26 Если (InAction.bFavoriteByDefault)
28   Если (UnfavoriteActions.Contains(InAction.ActionIdentifier))
30     Вызывает UnfavoriteActions.Remove(InAction.ActionIdentifier)
32   Иначе
34     Вызывает UnfavoriteActions.Add(InAction.ActionIdentifier)
37 Иначе
39   Если (FavoriteActions.Contains(InAction.ActionIdentifier))
41     Вызывает FavoriteActions.Remove(InAction.ActionIdentifier)
43   Иначе
45     Вызывает FavoriteActions.Add(InAction.ActionIdentifier)
```

<a id="sym-380705"></a>

## UNiagaraFavoriteActionsConfig::GetActionsProfile

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Config/NiagaraFavoriteActionsConfig.cpp, строка 50 · function

```
FNiagaraFavoriteActionsProfile & UNiagaraFavoriteActionsConfig::GetActionsProfile(FName ProfileName)
```

Возвращает результат Profiles.FindOrAdd с аргументами ProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–53

```
52 Возвращает Profiles.FindOrAdd(ProfileName)
```

<a id="sym-380706"></a>

## UNiagaraFavoriteActionsConfig::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Config/NiagaraFavoriteActionsConfig.cpp, строка 55 · function

```
UNiagaraFavoriteActionsConfig * UNiagaraFavoriteActionsConfig::Get()
```

AST · строки 55–64

```
57 Если (Instance.IsValid() == false)
59   Вызывает Instance.Reset(NewObject<UNiagaraFavoriteActionsConfig>())
60   Вызывает Instance->LoadEditorConfig()
63 Возвращает Instance.Get()
```

<a id="sym-380707"></a>

## UNiagaraFavoriteActionsConfig::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Config/NiagaraFavoriteActionsConfig.cpp, строка 66 · function

```
void UNiagaraFavoriteActionsConfig::Shutdown()
```

AST · строки 66–73

```
68 Если (Instance != nullptr)
70   Вызывает Instance->SaveEditorConfig()
71   Вызывает Instance.Reset()
```

<a id="sym-380708"></a>

## FNiagaraBakerOutputDetails::FocusContentBrowserToAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 26 · function

```
void FNiagaraBakerOutputDetails::FocusContentBrowserToAsset(const FString & AssetPath)
```

AST · строки 26–47

```
28 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName);
29 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
30 Объявляет — TArray<FAssetData> AssetDatas;
31 Вызывает AssetRegistry.GetAssetsByPackageName(FName(*AssetPath), AssetDatas)
33 Объявляет — TArray<UObject*> AssetObjects;
34 Вызывает AssetObjects.Reserve(AssetDatas.Num())
35 Перебор — for (const FAssetData& AssetData : AssetDatas)
37   Если (UObject* AssetObject = AssetData.GetAsset())
39     Вызывает AssetObjects.Add(AssetObject)
43 Если (AssetObjects.Num() > 0)
45   Вызывает GEditor->SyncBrowserToObjects(AssetObjects)
```

<a id="sym-380709"></a>

## FNiagaraBakerOutputDetails::ExploreFolder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 49 · function

```
void FNiagaraBakerOutputDetails::ExploreFolder(const FString & Folder)
```

AST · строки 49–55

```
51 Если ( FPaths::DirectoryExists(Folder) )
53   Вызывает FPlatformProcess::ExploreFolder(*Folder)
```

<a id="sym-380710"></a>

## FNiagaraBakerOutputDetails::BuildAssetPathWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 57 · function

```
void FNiagaraBakerOutputDetails::BuildAssetPathWidget(IDetailCategoryBuilder & DetailCategory,TSharedRef<IPropertyHandle> & PropertyHandle,TAttribute<FText>::FGetter TooltipGetter,FOnClicked OnClicked)
```

AST · строки 57–86

```
59 Операция — DetailCategory.AddProperty(PropertyHandle) .CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ PropertyHandle->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .ToolTipText(TAttribute<FText>::Create(TooltipGetter)) .OnClicked(OnClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Search"))) ] ] ]
```

<a id="sym-380711"></a>

## FNiagaraBakerOutputSimCacheDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 90 · function

```
TSharedRef<IDetailCustomization> FNiagaraBakerOutputSimCacheDetails::MakeInstance()
```

AST · строки 90–93

```
92 Возвращает MakeShared<FNiagaraBakerOutputSimCacheDetails>()
```

<a id="sym-380712"></a>

## FNiagaraBakerOutputSimCacheDetails::BrowseAssetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 95 · function

```
FText FNiagaraBakerOutputSimCacheDetails::BrowseAssetToolTipText(TWeakObjectPtr<UNiagaraBakerOutputSimCache> WeakOutput)
```

AST · строки 95–99

```
97 Объявляет — UNiagaraBakerOutputSimCache* Output = WeakOutput.Get();
98 Возвращает FText::Format(LOCTEXT("BrowseAssetToolTipFormat", "Browse to asset '{0}'"), FText::FromString(Output ? Output->GetAssetPath(Output->SimCacheAssetPathFormat, 0) : FString()))
```

<a id="sym-380713"></a>

## FNiagaraBakerOutputSimCacheDetails::BrowseToAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 101 · function

```
FReply FNiagaraBakerOutputSimCacheDetails::BrowseToAsset(TWeakObjectPtr<UNiagaraBakerOutputSimCache> WeakOutput)
```

AST · строки 101–109

```
103 Если (UNiagaraBakerOutputSimCache* Output = WeakOutput.Get() )
105   Объявляет — const FString AssetPath = Output->GetAssetPath(Output->SimCacheAssetPathFormat, 0);
106   Вызывает FocusContentBrowserToAsset(AssetPath)
108 Возвращает FReply::Handled()
```

<a id="sym-380714"></a>

## FNiagaraBakerOutputSimCacheDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 111 · function

```
void FNiagaraBakerOutputSimCacheDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 111–144

```
114 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
115 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
116 Если (ObjectsCustomized.Num() != 1 || !ObjectsCustomized[0]->IsA<UNiagaraBakerOutputSimCache>())
118   Завершает вызов без значения
120 Объявляет — TWeakObjectPtr<UNiagaraBakerOutputSimCache> WeakOutput = CastChecked<UNiagaraBakerOutputSimCache>(ObjectsCustomized[0]);
122 Объявляет — static FName NAME_Settings("Settings");
123 Объявляет — IDetailCategoryBuilder& DetailCategory = DetailBuilder.EditCategory(NAME_Settings);
125 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
126 Вызывает DetailCategory.GetDefaultProperties(CategoryProperties)
128 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : CategoryProperties)
130   Объявляет — const FName PropertyName = PropertyHandle->GetProperty() ? PropertyHandle->GetProperty()->GetFName() : NAME_None;
131   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputSimCache, SimCacheAssetPathFormat))
133     Вызывает BuildAssetPathWidget( DetailCategory, PropertyHandle, TAttribute<FText>::FGetter::CreateStatic(&FNiagaraBakerOutputSimCacheDetails::BrowseAssetToolTipText, WeakOutput), FOnClicked::CreateStatic(&FNiagaraBakerOutputSimCacheDetails::BrowseToAsset, WeakOutput) )
139   Иначе
141     Вызывает DetailCategory.AddProperty(PropertyHandle)
```

<a id="sym-380715"></a>

## FNiagaraBakerOutputStaticMeshDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 148 · function

```
TSharedRef<IDetailCustomization> FNiagaraBakerOutputStaticMeshDetails::MakeInstance()
```

AST · строки 148–151

```
150 Возвращает MakeShared<FNiagaraBakerOutputStaticMeshDetails>()
```

<a id="sym-380716"></a>

## FNiagaraBakerOutputStaticMeshDetails::BrowseAssetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 153 · function

```
FText FNiagaraBakerOutputStaticMeshDetails::BrowseAssetToolTipText(TWeakObjectPtr<UNiagaraBakerOutputStaticMesh> WeakOutput)
```

AST · строки 153–157

```
155 Объявляет — UNiagaraBakerOutputStaticMesh* Output = WeakOutput.Get();
156 Возвращает FText::Format(LOCTEXT("BrowseAssetToolTipFormat", "Browse to asset '{0}'"), FText::FromString(Output ? Output->GetAssetPath(Output->FramesAssetPathFormat, 0) : FString()))
```

<a id="sym-380717"></a>

## FNiagaraBakerOutputStaticMeshDetails::BrowseToAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 159 · function

```
FReply FNiagaraBakerOutputStaticMeshDetails::BrowseToAsset(TWeakObjectPtr<UNiagaraBakerOutputStaticMesh> WeakOutput)
```

AST · строки 159–167

```
161 Если (UNiagaraBakerOutputStaticMesh* Output = WeakOutput.Get())
163   Объявляет — const FString AssetPath = Output->GetAssetPath(Output->FramesAssetPathFormat, 0);
164   Вызывает FocusContentBrowserToAsset(AssetPath)
166 Возвращает FReply::Handled()
```

<a id="sym-380718"></a>

## FNiagaraBakerOutputStaticMeshDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 169 · function

```
void FNiagaraBakerOutputStaticMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 169–202

```
172 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
173 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
174 Если (ObjectsCustomized.Num() != 1 || !ObjectsCustomized[0]->IsA<UNiagaraBakerOutputStaticMesh>())
176   Завершает вызов без значения
178 Объявляет — TWeakObjectPtr<UNiagaraBakerOutputStaticMesh> WeakOutput = CastChecked<UNiagaraBakerOutputStaticMesh>(ObjectsCustomized[0]);
180 Объявляет — static FName NAME_Settings("Settings");
181 Объявляет — IDetailCategoryBuilder& DetailCategory = DetailBuilder.EditCategory(NAME_Settings);
183 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
184 Вызывает DetailCategory.GetDefaultProperties(CategoryProperties)
186 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : CategoryProperties)
188   Объявляет — const FName PropertyName = PropertyHandle->GetProperty() ? PropertyHandle->GetProperty()->GetFName() : NAME_None;
189   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputStaticMesh, FramesAssetPathFormat))
191     Вызывает BuildAssetPathWidget( DetailCategory, PropertyHandle, TAttribute<FText>::FGetter::CreateStatic(&FNiagaraBakerOutputStaticMeshDetails::BrowseAssetToolTipText, WeakOutput), FOnClicked::CreateStatic(&FNiagaraBakerOutputStaticMeshDetails::BrowseToAsset, WeakOutput) )
197   Иначе
199     Вызывает DetailCategory.AddProperty(PropertyHandle)
```

<a id="sym-380719"></a>

## FNiagaraBakerOutputTexture2DDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 206 · function

```
TSharedRef<IDetailCustomization> FNiagaraBakerOutputTexture2DDetails::MakeInstance()
```

AST · строки 206–209

```
208 Возвращает MakeShared<FNiagaraBakerOutputTexture2DDetails>()
```

<a id="sym-380720"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseAtlasToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 211 · function

```
FText FNiagaraBakerOutputTexture2DDetails::BrowseAtlasToolTipText(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

AST · строки 211–215

```
213 Объявляет — UNiagaraBakerOutputTexture2D* Output = WeakOutput.Get();
214 Возвращает FText::Format(LOCTEXT("BrowseAtlasToolTipFormat", "Browse to atlas asset '{0}'"), FText::FromString(Output ? Output->GetAssetPath(Output->AtlasAssetPathFormat, 0) : FString()))
```

<a id="sym-380721"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseToAtlas

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 217 · function

```
FReply FNiagaraBakerOutputTexture2DDetails::BrowseToAtlas(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

AST · строки 217–225

```
219 Если ( UNiagaraBakerOutputTexture2D* Output = WeakOutput.Get() )
221   Объявляет — const FString AssetPath = Output->GetAssetPath(Output->AtlasAssetPathFormat, 0);
222   Вызывает FocusContentBrowserToAsset(AssetPath)
224 Возвращает FReply::Handled()
```

<a id="sym-380722"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseFrameAssetsToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 227 · function

```
FText FNiagaraBakerOutputTexture2DDetails::BrowseFrameAssetsToolTipText(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

AST · строки 227–231

```
229 Объявляет — UNiagaraBakerOutputTexture2D* Output = WeakOutput.Get();
230 Возвращает FText::Format(LOCTEXT("BrowseFrameAssetsToolTipFormat", "Browse to frames assets '{0}'"), FText::FromString(Output ? Output->GetAssetPath(Output->FramesAssetPathFormat, 0) : FString()))
```

<a id="sym-380723"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseToFrameAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 233 · function

```
FReply FNiagaraBakerOutputTexture2DDetails::BrowseToFrameAssets(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

AST · строки 233–241

```
235 Если (UNiagaraBakerOutputTexture2D* Output = WeakOutput.Get())
237   Объявляет — const FString AssetPath = Output->GetAssetPath(Output->FramesAssetPathFormat, 0);
238   Вызывает FocusContentBrowserToAsset(AssetPath)
240 Возвращает FReply::Handled()
```

<a id="sym-380724"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseExportAssetsToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 243 · function

```
FText FNiagaraBakerOutputTexture2DDetails::BrowseExportAssetsToolTipText(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

AST · строки 243–247

```
245 Объявляет — UNiagaraBakerOutputTexture2D* Output = WeakOutput.Get();
246 Возвращает FText::Format(LOCTEXT("BrowseExportAssetsToolTipFormat", "Browse to exported assets '{0}'"), FText::FromString(Output ? Output->GetExportFolder(Output->FramesExportPathFormat, 0) : FString()))
```

<a id="sym-380725"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseToExportAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 249 · function

```
FReply FNiagaraBakerOutputTexture2DDetails::BrowseToExportAssets(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

AST · строки 249–257

```
251 Если (UNiagaraBakerOutputTexture2D* Output = WeakOutput.Get())
253   Объявляет — const FString ExportFolder = Output->GetExportFolder(Output->FramesExportPathFormat, 0);
254   Вызывает ExploreFolder(ExportFolder)
256 Возвращает FReply::Handled()
```

<a id="sym-380726"></a>

## FNiagaraBakerOutputTexture2DDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 259 · function

```
void FNiagaraBakerOutputTexture2DDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 259–308

```
262 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
263 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
264 Если (ObjectsCustomized.Num() != 1 || !ObjectsCustomized[0]->IsA<UNiagaraBakerOutputTexture2D>())
266   Завершает вызов без значения
268 Объявляет — TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput = CastChecked<UNiagaraBakerOutputTexture2D>(ObjectsCustomized[0]);
270 Объявляет — static FName NAME_Settings("Settings");
271 Объявляет — IDetailCategoryBuilder& DetailCategory = DetailBuilder.EditCategory(NAME_Settings);
273 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
274 Вызывает DetailCategory.GetDefaultProperties(CategoryProperties)
276 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : CategoryProperties)
278   Объявляет — const FName PropertyName = PropertyHandle->GetProperty() ? PropertyHandle->GetProperty()->GetFName() : NAME_None;
279   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputTexture2D, AtlasAssetPathFormat))
281     Вызывает BuildAssetPathWidget( DetailCategory, PropertyHandle, TAttribute<FText>::FGetter::CreateStatic(&FNiagaraBakerOutputTexture2DDetails::BrowseAtlasToolTipText, WeakOutput), FOnClicked::CreateStatic(&FNiagaraBakerOutputTexture2DDetails::BrowseToAtlas, WeakOutput) )
287   Иначе
287     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputTexture2D, FramesAssetPathFormat))
289       Вызывает BuildAssetPathWidget( DetailCategory, PropertyHandle, TAttribute<FText>::FGetter::CreateStatic(&FNiagaraBakerOutputTexture2DDetails::BrowseFrameAssetsToolTipText, WeakOutput), FOnClicked::CreateStatic(&FNiagaraBakerOutputTexture2DDetails::BrowseToFrameAssets, WeakOutput) )
295     Иначе
295       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputTexture2D, FramesExportPathFormat))
297         Вызывает BuildAssetPathWidget( DetailCategory, PropertyHandle, TAttribute<FText>::FGetter::CreateStatic(&FNiagaraBakerOutputTexture2DDetails::BrowseExportAssetsToolTipText, WeakOutput), FOnClicked::CreateStatic(&FNiagaraBakerOutputTexture2DDetails::BrowseToExportAssets, WeakOutput) )
303       Иначе
305         Вызывает DetailCategory.AddProperty(PropertyHandle)
```

<a id="sym-380727"></a>

## FNiagaraBakerOutputVolumeTextureDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 312 · function

```
TSharedRef<IDetailCustomization> FNiagaraBakerOutputVolumeTextureDetails::MakeInstance()
```

AST · строки 312–315

```
314 Возвращает MakeShared<FNiagaraBakerOutputVolumeTextureDetails>()
```

<a id="sym-380728"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseAtlasToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 317 · function

```
FText FNiagaraBakerOutputVolumeTextureDetails::BrowseAtlasToolTipText(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

AST · строки 317–321

```
319 Объявляет — UNiagaraBakerOutputVolumeTexture* Output = WeakOutput.Get();
320 Возвращает FText::Format(LOCTEXT("BrowseAtlasToolTipFormat", "Browse to atlas asset '{0}'"), FText::FromString(Output ? Output->GetAssetPath(Output->AtlasAssetPathFormat, 0) : FString()))
```

<a id="sym-380729"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseToAtlas

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 323 · function

```
FReply FNiagaraBakerOutputVolumeTextureDetails::BrowseToAtlas(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

AST · строки 323–331

```
325 Если (UNiagaraBakerOutputVolumeTexture* Output = WeakOutput.Get() )
327   Объявляет — const FString AssetPath = Output->GetAssetPath(Output->AtlasAssetPathFormat, 0);
328   Вызывает FocusContentBrowserToAsset(AssetPath)
330 Возвращает FReply::Handled()
```

<a id="sym-380730"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseFrameAssetsToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 333 · function

```
FText FNiagaraBakerOutputVolumeTextureDetails::BrowseFrameAssetsToolTipText(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

AST · строки 333–337

```
335 Объявляет — UNiagaraBakerOutputVolumeTexture* Output = WeakOutput.Get();
336 Возвращает FText::Format(LOCTEXT("BrowseFrameAssetsToolTipFormat", "Browse to frames assets '{0}'"), FText::FromString(Output ? Output->GetAssetPath(Output->FramesAssetPathFormat, 0) : FString()))
```

<a id="sym-380731"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseToFrameAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 339 · function

```
FReply FNiagaraBakerOutputVolumeTextureDetails::BrowseToFrameAssets(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

AST · строки 339–347

```
341 Если (UNiagaraBakerOutputVolumeTexture* Output = WeakOutput.Get())
343   Объявляет — const FString AssetPath = Output->GetAssetPath(Output->FramesAssetPathFormat, 0);
344   Вызывает FocusContentBrowserToAsset(AssetPath)
346 Возвращает FReply::Handled()
```

<a id="sym-380732"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseExportAssetsToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 349 · function

```
FText FNiagaraBakerOutputVolumeTextureDetails::BrowseExportAssetsToolTipText(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

AST · строки 349–353

```
351 Объявляет — UNiagaraBakerOutputVolumeTexture* Output = WeakOutput.Get();
352 Возвращает FText::Format(LOCTEXT("BrowseExportAssetsToolTipFormat", "Browse to exported assets '{0}'"), FText::FromString(Output ? Output->GetExportFolder(Output->FramesExportPathFormat, 0) : FString()))
```

<a id="sym-380733"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseToExportAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 355 · function

```
FReply FNiagaraBakerOutputVolumeTextureDetails::BrowseToExportAssets(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

AST · строки 355–363

```
357 Если (UNiagaraBakerOutputVolumeTexture* Output = WeakOutput.Get())
359   Объявляет — const FString ExportFolder = Output->GetExportFolder(Output->FramesExportPathFormat, 0);
360   Вызывает ExploreFolder(ExportFolder)
362 Возвращает FReply::Handled()
```

<a id="sym-380734"></a>

## FNiagaraBakerOutputVolumeTextureDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 365 · function

```
void FNiagaraBakerOutputVolumeTextureDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 365–414

```
368 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
369 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
370 Если (ObjectsCustomized.Num() != 1 || !ObjectsCustomized[0]->IsA<UNiagaraBakerOutputVolumeTexture>())
372   Завершает вызов без значения
374 Объявляет — TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput = CastChecked<UNiagaraBakerOutputVolumeTexture>(ObjectsCustomized[0]);
376 Объявляет — static FName NAME_Settings("Settings");
377 Объявляет — IDetailCategoryBuilder& DetailCategory = DetailBuilder.EditCategory(NAME_Settings);
379 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
380 Вызывает DetailCategory.GetDefaultProperties(CategoryProperties)
382 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : CategoryProperties)
384   Объявляет — const FName PropertyName = PropertyHandle->GetProperty() ? PropertyHandle->GetProperty()->GetFName() : NAME_None;
385   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputVolumeTexture, AtlasAssetPathFormat))
387     Вызывает BuildAssetPathWidget( DetailCategory, PropertyHandle, TAttribute<FText>::FGetter::CreateStatic(&FNiagaraBakerOutputVolumeTextureDetails::BrowseAtlasToolTipText, WeakOutput), FOnClicked::CreateStatic(&FNiagaraBakerOutputVolumeTextureDetails::BrowseToAtlas, WeakOutput) )
393   Иначе
393     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputVolumeTexture, FramesAssetPathFormat))
395       Вызывает BuildAssetPathWidget( DetailCategory, PropertyHandle, TAttribute<FText>::FGetter::CreateStatic(&FNiagaraBakerOutputVolumeTextureDetails::BrowseFrameAssetsToolTipText, WeakOutput), FOnClicked::CreateStatic(&FNiagaraBakerOutputVolumeTextureDetails::BrowseToFrameAssets, WeakOutput) )
401     Иначе
401       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputVolumeTexture, FramesExportPathFormat))
403         Вызывает BuildAssetPathWidget( DetailCategory, PropertyHandle, TAttribute<FText>::FGetter::CreateStatic(&FNiagaraBakerOutputVolumeTextureDetails::BrowseExportAssetsToolTipText, WeakOutput), FOnClicked::CreateStatic(&FNiagaraBakerOutputVolumeTextureDetails::BrowseToExportAssets, WeakOutput) )
409       Иначе
411         Вызывает DetailCategory.AddProperty(PropertyHandle)
```

<a id="sym-380735"></a>

## FNiagaraBakerOutputSparseVolumeTextureDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 418 · function

```
TSharedRef<IDetailCustomization> FNiagaraBakerOutputSparseVolumeTextureDetails::MakeInstance()
```

AST · строки 418–421

```
420 Возвращает MakeShared<FNiagaraBakerOutputSparseVolumeTextureDetails>()
```

<a id="sym-380736"></a>

## FNiagaraBakerOutputSparseVolumeTextureDetails::BrowseAtlasToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 423 · function

```
FText FNiagaraBakerOutputSparseVolumeTextureDetails::BrowseAtlasToolTipText(TWeakObjectPtr<UNiagaraBakerOutputSparseVolumeTexture> WeakOutput)
```

AST · строки 423–427

```
425 Объявляет — UNiagaraBakerOutputSparseVolumeTexture* Output = WeakOutput.Get();
426 Возвращает FText::Format(LOCTEXT("BrowseAtlasToolTipFormat", "Browse to atlas asset '{0}'"), FText::FromString(Output ? Output->GetAssetPath(Output->SparseVolumeTextureAssetPathFormat, 0) : FString()))
```

<a id="sym-380737"></a>

## FNiagaraBakerOutputSparseVolumeTextureDetails::BrowseToAtlas

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 429 · function

```
FReply FNiagaraBakerOutputSparseVolumeTextureDetails::BrowseToAtlas(TWeakObjectPtr<UNiagaraBakerOutputSparseVolumeTexture> WeakOutput)
```

AST · строки 429–437

```
431 Если (UNiagaraBakerOutputSparseVolumeTexture* Output = WeakOutput.Get())
433   Объявляет — const FString AssetPath = Output->GetAssetPath(Output->SparseVolumeTextureAssetPathFormat, 0);
434   Вызывает FocusContentBrowserToAsset(AssetPath)
436 Возвращает FReply::Handled()
```

<a id="sym-380738"></a>

## FNiagaraBakerOutputSparseVolumeTextureDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.cpp, строка 440 · function

```
void FNiagaraBakerOutputSparseVolumeTextureDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 440–473

```
443 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
444 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
445 Если (ObjectsCustomized.Num() != 1 || !ObjectsCustomized[0]->IsA<UNiagaraBakerOutputSparseVolumeTexture>())
447   Завершает вызов без значения
449 Объявляет — TWeakObjectPtr<UNiagaraBakerOutputSparseVolumeTexture> WeakOutput = CastChecked<UNiagaraBakerOutputSparseVolumeTexture>(ObjectsCustomized[0]);
451 Объявляет — static FName NAME_Settings("Settings");
452 Объявляет — IDetailCategoryBuilder& DetailCategory = DetailBuilder.EditCategory(NAME_Settings);
454 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
455 Вызывает DetailCategory.GetDefaultProperties(CategoryProperties)
457 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : CategoryProperties)
459   Объявляет — const FName PropertyName = PropertyHandle->GetProperty() ? PropertyHandle->GetProperty()->GetFName() : NAME_None;
460   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraBakerOutputSparseVolumeTexture, SparseVolumeTextureAssetPathFormat))
462     Вызывает BuildAssetPathWidget( DetailCategory, PropertyHandle, TAttribute<FText>::FGetter::CreateStatic(&FNiagaraBakerOutputSparseVolumeTextureDetails::BrowseAtlasToolTipText, WeakOutput), FOnClicked::CreateStatic(&FNiagaraBakerOutputSparseVolumeTextureDetails::BrowseToAtlas, WeakOutput) )
468   Иначе
470     Вызывает DetailCategory.AddProperty(PropertyHandle)
```

<a id="sym-380739"></a>

## FNiagaraBakerOutputDetails::FocusContentBrowserToAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 20 · prototype

```
void FNiagaraBakerOutputDetails::FocusContentBrowserToAsset(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0381.md#sym-380708)

<a id="sym-380740"></a>

## FNiagaraBakerOutputDetails::ExploreFolder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 21 · prototype

```
void FNiagaraBakerOutputDetails::ExploreFolder(const FString & Folder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380709)

<a id="sym-380741"></a>

## FNiagaraBakerOutputDetails::BuildAssetPathWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 22 · prototype

```
void FNiagaraBakerOutputDetails::BuildAssetPathWidget(IDetailCategoryBuilder & DetailCategory,TSharedRef<IPropertyHandle> & PropertyHandle,TAttribute<FText>::FGetter TooltipGetter,FOnClicked OnClicked)
```

[Разбор связанной реализации](symbols-0381.md#sym-380710)

<a id="sym-380742"></a>

## FNiagaraBakerOutputSimCacheDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 27 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraBakerOutputSimCacheDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380711)

<a id="sym-380743"></a>

## FNiagaraBakerOutputSimCacheDetails::BrowseAssetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 29 · prototype

```
FText FNiagaraBakerOutputSimCacheDetails::BrowseAssetToolTipText(TWeakObjectPtr<UNiagaraBakerOutputSimCache> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380712)

<a id="sym-380744"></a>

## FNiagaraBakerOutputSimCacheDetails::BrowseToAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 30 · prototype

```
FReply FNiagaraBakerOutputSimCacheDetails::BrowseToAsset(TWeakObjectPtr<UNiagaraBakerOutputSimCache> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380713)

<a id="sym-380745"></a>

## FNiagaraBakerOutputSimCacheDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 32 · prototype

```
void FNiagaraBakerOutputSimCacheDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380714)

<a id="sym-380746"></a>

## FNiagaraBakerOutputStaticMeshDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 37 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraBakerOutputStaticMeshDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380715)

<a id="sym-380747"></a>

## FNiagaraBakerOutputStaticMeshDetails::BrowseAssetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 39 · prototype

```
FText FNiagaraBakerOutputStaticMeshDetails::BrowseAssetToolTipText(TWeakObjectPtr<UNiagaraBakerOutputStaticMesh> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380716)

<a id="sym-380748"></a>

## FNiagaraBakerOutputStaticMeshDetails::BrowseToAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 40 · prototype

```
FReply FNiagaraBakerOutputStaticMeshDetails::BrowseToAsset(TWeakObjectPtr<UNiagaraBakerOutputStaticMesh> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380717)

<a id="sym-380749"></a>

## FNiagaraBakerOutputStaticMeshDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 42 · prototype

```
void FNiagaraBakerOutputStaticMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380718)

<a id="sym-380750"></a>

## FNiagaraBakerOutputTexture2DDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 47 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraBakerOutputTexture2DDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380719)

<a id="sym-380751"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseAtlasToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 49 · prototype

```
FText FNiagaraBakerOutputTexture2DDetails::BrowseAtlasToolTipText(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380720)

<a id="sym-380752"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseToAtlas

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 50 · prototype

```
FReply FNiagaraBakerOutputTexture2DDetails::BrowseToAtlas(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380721)

<a id="sym-380753"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseFrameAssetsToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 52 · prototype

```
FText FNiagaraBakerOutputTexture2DDetails::BrowseFrameAssetsToolTipText(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380722)

<a id="sym-380754"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseToFrameAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 53 · prototype

```
FReply FNiagaraBakerOutputTexture2DDetails::BrowseToFrameAssets(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380723)

<a id="sym-380755"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseExportAssetsToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 55 · prototype

```
FText FNiagaraBakerOutputTexture2DDetails::BrowseExportAssetsToolTipText(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380724)

<a id="sym-380756"></a>

## FNiagaraBakerOutputTexture2DDetails::BrowseToExportAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 56 · prototype

```
FReply FNiagaraBakerOutputTexture2DDetails::BrowseToExportAssets(TWeakObjectPtr<UNiagaraBakerOutputTexture2D> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380725)

<a id="sym-380757"></a>

## FNiagaraBakerOutputTexture2DDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 58 · prototype

```
void FNiagaraBakerOutputTexture2DDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380726)

<a id="sym-380758"></a>

## FNiagaraBakerOutputVolumeTextureDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 63 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraBakerOutputVolumeTextureDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380727)

<a id="sym-380759"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseAtlasToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 65 · prototype

```
FText FNiagaraBakerOutputVolumeTextureDetails::BrowseAtlasToolTipText(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380728)

<a id="sym-380760"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseToAtlas

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 66 · prototype

```
FReply FNiagaraBakerOutputVolumeTextureDetails::BrowseToAtlas(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380729)

<a id="sym-380761"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseFrameAssetsToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 68 · prototype

```
FText FNiagaraBakerOutputVolumeTextureDetails::BrowseFrameAssetsToolTipText(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380730)

<a id="sym-380762"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseToFrameAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 69 · prototype

```
FReply FNiagaraBakerOutputVolumeTextureDetails::BrowseToFrameAssets(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380731)

<a id="sym-380763"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseExportAssetsToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 71 · prototype

```
FText FNiagaraBakerOutputVolumeTextureDetails::BrowseExportAssetsToolTipText(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380732)

<a id="sym-380764"></a>

## FNiagaraBakerOutputVolumeTextureDetails::BrowseToExportAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 72 · prototype

```
FReply FNiagaraBakerOutputVolumeTextureDetails::BrowseToExportAssets(TWeakObjectPtr<UNiagaraBakerOutputVolumeTexture> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380733)

<a id="sym-380765"></a>

## FNiagaraBakerOutputVolumeTextureDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 74 · prototype

```
void FNiagaraBakerOutputVolumeTextureDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380734)

<a id="sym-380766"></a>

## FNiagaraBakerOutputSparseVolumeTextureDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 79 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraBakerOutputSparseVolumeTextureDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380735)

<a id="sym-380767"></a>

## FNiagaraBakerOutputSparseVolumeTextureDetails::BrowseAtlasToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 81 · prototype

```
FText FNiagaraBakerOutputSparseVolumeTextureDetails::BrowseAtlasToolTipText(TWeakObjectPtr<UNiagaraBakerOutputSparseVolumeTexture> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380736)

<a id="sym-380768"></a>

## FNiagaraBakerOutputSparseVolumeTextureDetails::BrowseToAtlas

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 82 · prototype

```
FReply FNiagaraBakerOutputSparseVolumeTextureDetails::BrowseToAtlas(TWeakObjectPtr<UNiagaraBakerOutputSparseVolumeTexture> WeakOutput)
```

[Разбор связанной реализации](symbols-0381.md#sym-380737)

<a id="sym-380769"></a>

## FNiagaraBakerOutputSparseVolumeTextureDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerOutputCustomization.h, строка 84 · prototype

```
void FNiagaraBakerOutputSparseVolumeTextureDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380738)

<a id="sym-380770"></a>

## FNiagaraBakerTextureSourceDetails::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.cpp, строка 21 · function

```
void FNiagaraBakerTextureSourceDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 21–44

```
23 Записывает в PropertyHandle значение InPropertyHandle
25 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(500.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FNiagaraBakerTextureSourceDetails::OnGetMenuContent) .ContentPadding(1) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ButtonContent() [ SNew(STextBlock) .Text(this, &FNiagaraBakerTextureSourceDetails::GetText) ] ]
```

<a id="sym-380771"></a>

## FNiagaraBakerTextureSourceDetails::GetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.cpp, строка 46 · function

```
FText FNiagaraBakerTextureSourceDetails::GetText() const
```

AST · строки 46–64

```
48 Объявляет — TArray<UObject*> Objects;
49 Вызывает PropertyHandle->GetOuterObjects(Objects)
50 Если ( Objects.Num() == 1 )
52   Объявляет — FNiagaraBakerTextureSource* TargetVariable = (FNiagaraBakerTextureSource*)PropertyHandle->GetValueBaseAddress((uint8*)Objects[0]);
53   Если ( TargetVariable->DisplayString.Len() > 0 )
55     Возвращает FText::FromString(TargetVariable->DisplayString)
57   Иначе
59     Возвращает FText::FromName(TargetVariable->SourceName)
63 Возвращает LOCTEXT("Error", "Error")
```

<a id="sym-380772"></a>

## FNiagaraBakerTextureSourceDetails::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.cpp, строка 66 · function

```
TSharedRef<SWidget> FNiagaraBakerTextureSourceDetails::OnGetMenuContent() const
```

AST · строки 66–84

```
68 Объявляет — FGraphActionMenuBuilder MenuBuilder;
70 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) [ SNew(SGraphActionMenu) .OnActionSelected(this, &FNiagaraBakerTextureSourceDetails::OnActionSelected) .OnCreateWidgetForAction(this, &FNiagaraBakerTextureSourceDetails::OnCreateWidgetForAction) .OnCollectAllActions(this, &FNiagaraBakerTextureSourceDetails::CollectAllActions) .AutoExpandActionMenu(false) .ShowFilterTextBox(true) ] ]
```

<a id="sym-380773"></a>

## FNiagaraBakerTextureSourceDetails::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.cpp, строка 86 · function

```
void FNiagaraBakerTextureSourceDetails::CollectAllActions(FGraphActionListBuilderBase & OutAllActions) const
```

AST · строки 86–107

```
88 Объявляет — TArray<UObject*> Objects;
89 Вызывает PropertyHandle->GetOuterObjects(Objects)
90 Если (Objects.Num() == 1)
92   Если ( UNiagaraBakerOutput* BakerOutput = Cast<UNiagaraBakerOutput>(Objects[0]) )
94     Объявляет — TUniquePtr<FNiagaraBakerOutputRenderer> OutputRenderer(FNiagaraBakerRenderer::GetOutputRenderer(BakerOutput->GetClass()));
95     Если (OutputRenderer.IsValid())
97       Перебор — for (const FNiagaraBakerOutputBinding& RenderBinding : OutputRenderer->GetRendererBindings(BakerOutput))
99         Объявляет — TSharedPtr<FNiagaraBakerTextureSourceAction> NewNodeAction( new FNiagaraBakerTextureSourceAction(RenderBinding.BindingName, RenderBinding.MenuCategory, RenderBinding.MenuEntry, FText(), 0, FText()) );
102         Вызывает OutAllActions.AddAction(NewNodeAction)
```

<a id="sym-380774"></a>

## FNiagaraBakerTextureSourceDetails::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.cpp, строка 109 · function

```
TSharedRef<SWidget> FNiagaraBakerTextureSourceDetails::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData) const
```

AST · строки 109–119

```
111 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(InCreateData->Action->GetMenuDescription()) ]
```

<a id="sym-380775"></a>

## FNiagaraBakerTextureSourceDetails::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.cpp, строка 121 · function

```
void FNiagaraBakerTextureSourceDetails::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType) const
```

AST · строки 121–151

```
123 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
125   Перебор — for (auto& CurrentAction : SelectedActions)
127     Если (!CurrentAction.IsValid())
129       Переходит к следующей итерации — continue;
132     Вызывает FSlateApplication::Get().DismissAllMenus()
133     Объявляет — FNiagaraBakerTextureSourceAction* EventSourceAction = (FNiagaraBakerTextureSourceAction*)CurrentAction.Get();
135     Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeBinding", " Change binding to \"{0}\" "), FText::FromName(*EventSourceAction->BindingName.ToString())));
136     Объявляет — TArray<UObject*> Objects;
137     Вызывает PropertyHandle->GetOuterObjects(Objects)
138     Перебор — for (UObject* Obj : Objects)
140       Вызывает Obj->Modify()
143     Вызывает PropertyHandle->NotifyPreChange()
144     Объявляет — FNiagaraBakerTextureSource* TargetVariable = (FNiagaraBakerTextureSource*)PropertyHandle->GetValueBaseAddress((uint8*)Objects[0]);
145     Записывает в TargetVariable->DisplayString значение EventSourceAction->GetCategory().ToString() + " - " + EventSourceAction->GetMenuDescription().ToString()
146     Записывает в TargetVariable->SourceName значение EventSourceAction->BindingName
147     Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
148     Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-380776"></a>

## FNiagaraBakerTextureSourceAction::StaticGetTypeId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 21 · function

```
FName FNiagaraBakerTextureSourceAction::StaticGetTypeId()
```

AST · строки 21–21

```
21 Объявляет — static FName Type("FNiagaraBakerTextureSourceAction");
21 Возвращает Type
```

<a id="sym-380777"></a>

## FNiagaraBakerTextureSourceAction::GetTypeId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 22 · function

```
FName FNiagaraBakerTextureSourceAction::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает StaticGetTypeId()
```

<a id="sym-380778"></a>

## FNiagaraBakerTextureSourceAction::FNiagaraBakerTextureSourceAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 24 · function

```
FNiagaraBakerTextureSourceAction::FNiagaraBakerTextureSourceAction()
```

AST · строки 24–26

```
25 Инициализирует — : FEdGraphSchemaAction()
26 Пустое тело функции.
```

<a id="sym-380779"></a>

## FNiagaraBakerTextureSourceAction::FNiagaraBakerTextureSourceAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 28 · function

```
FNiagaraBakerTextureSourceAction::FNiagaraBakerTextureSourceAction(FName InBindingName,FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords)
```

AST · строки 28–31

```
29 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, MoveTemp(InKeywords)) , BindingName(InBindingName)
31 Пустое тело функции.
```

<a id="sym-380780"></a>

## FNiagaraBakerTextureSourceAction::PerformAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 34 · function

```
UEdGraphNode * FNiagaraBakerTextureSourceAction::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–37

```
36 Возвращает nullptr
```

<a id="sym-380781"></a>

## FNiagaraBakerTextureSourceDetails::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 46 · prototype

```
void FNiagaraBakerTextureSourceDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0381.md#sym-380770)

<a id="sym-380782"></a>

## FNiagaraBakerTextureSourceDetails::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 47 · function

```
void FNiagaraBakerTextureSourceDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-380783"></a>

## FNiagaraBakerTextureSourceDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 49 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraBakerTextureSourceDetails::MakeInstance()
```

AST · строки 49–52

```
51 Возвращает MakeShared<FNiagaraBakerTextureSourceDetails>()
```

<a id="sym-380784"></a>

## FNiagaraBakerTextureSourceDetails::GetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 55 · prototype

```
FText FNiagaraBakerTextureSourceDetails::GetText() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380771)

<a id="sym-380785"></a>

## FNiagaraBakerTextureSourceDetails::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 56 · prototype

```
TSharedRef<SWidget> FNiagaraBakerTextureSourceDetails::OnGetMenuContent() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380772)

<a id="sym-380786"></a>

## FNiagaraBakerTextureSourceDetails::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 57 · prototype

```
void FNiagaraBakerTextureSourceDetails::CollectAllActions(FGraphActionListBuilderBase & OutAllActions) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380773)

<a id="sym-380787"></a>

## FNiagaraBakerTextureSourceDetails::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 58 · prototype

```
TSharedRef<SWidget> FNiagaraBakerTextureSourceDetails::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380774)

<a id="sym-380788"></a>

## FNiagaraBakerTextureSourceDetails::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraBakerSettingsDetails.h, строка 59 · prototype

```
void FNiagaraBakerTextureSourceDetails::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380775)

<a id="sym-380789"></a>

## FNiagaraSystemUserParameterDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 36 · function

```
TSharedRef<IDetailCustomization> FNiagaraSystemUserParameterDetails::MakeInstance()
```

AST · строки 36–39

```
38 Возвращает MakeShared<FNiagaraSystemUserParameterDetails>()
```

<a id="sym-380790"></a>

## FNiagaraSystemUserParameterDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 41 · function

```
void FNiagaraSystemUserParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 41–67

```
43 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
44 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
46 Объявляет — TArray<FName> Categories;
47 Вызывает DetailBuilder.GetCategoryNames(Categories)
49 Перебор — for(FName& CategoryName : Categories)
51   Вызывает DetailBuilder.HideCategory(CategoryName)
54 Объявляет — static const FName ParamCategoryName = TEXT("NiagaraSystem_UserParameters");
56 Если (CustomizedObjects.Num() == 1 && CustomizedObjects[0]->IsA<UNiagaraSystem>())
58   Записывает в System значение Cast<UNiagaraSystem>(CustomizedObjects[0])
59   Объявляет — IDetailCategoryBuilder& InputParamCategory = DetailBuilder.EditCategory(ParamCategoryName, LOCTEXT("ParamCategoryName", "User Parameters"), ECategoryPriority::Important);
60   Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = TNiagaraViewModelManager<UNiagaraSystem, FNiagaraSystemViewModel>::GetExistingViewModelForObject(System.Get());
61   Вызывает ensure(SystemViewModel.IsValid())
62   Объявляет — TSharedRef<FNiagaraSystemUserParameterBuilder> SystemUserParameterBuilder = MakeShared<FNiagaraSystemUserParameterBuilder>(SystemViewModel, ParamCategoryName);
63   Вызывает InputParamCategory.AddCustomBuilder(SystemUserParameterBuilder)
64   Объявляет — TSharedRef<SWidget> AdditionalHeaderWidgets = SystemUserParameterBuilder->GetAdditionalHeaderWidgets();
65   Вызывает InputParamCategory.HeaderContent(AdditionalHeaderWidgets)
```

<a id="sym-380791"></a>

## FNiagaraComponentDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 69 · function

```
TSharedRef<IDetailCustomization> FNiagaraComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FNiagaraComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает MakeShareable(new FNiagaraComponentDetails)
```

<a id="sym-380792"></a>

## FNiagaraComponentDetails::~FNiagaraComponentDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 74 · function

```
FNiagaraComponentDetails::~FNiagaraComponentDetails()
```

AST · строки 74–90

```
76 Если (GEngine)
78   Вызывает GEngine->OnWorldDestroyed().RemoveAll(this)
81 Перебор — for (const TWeakObjectPtr<UNiagaraSimCache>& WeakSimCache : CapturedCaches)
83   Если (UNiagaraSimCache* SimCache = WeakSimCache.Get())
85     Вызывает SimCache->MarkAsGarbage()
89 Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().RemoveAll(this)
```

<a id="sym-380793"></a>

## FNiagaraComponentDetails::OnPiEEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 92 · function

```
void FNiagaraComponentDetails::OnPiEEnd()
```

AST · строки 92–107

```
94 Вызывает UE_LOGF(LogNiagaraEditor, Log, "onPieEnd")
95 Если (Component.IsValid())
97   Если (Component->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
99     Вызывает UE_LOGF(LogNiagaraEditor, Log, "onPieEnd - has package flags")
100     Объявляет — UWorld* TheWorld = UWorld::FindWorldInPackage(Component->GetOutermost());
101     Если (TheWorld)
103       Вызывает OnWorldDestroyed(TheWorld)
```

<a id="sym-380794"></a>

## FNiagaraComponentDetails::OnWorldDestroyed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 109 · function

```
void FNiagaraComponentDetails::OnWorldDestroyed(class UWorld * InWorld)
```

AST · строки 109–121

```
113 Если (Component.IsValid())
115   Если (Component->GetWorld() == InWorld)
117     Вызывает UE_LOGF(LogNiagaraEditor, Log, "OnWorldDestroyed - matched up")
118     Записывает в Builder значение nullptr
```

<a id="sym-380795"></a>

## FNiagaraComponentDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 123 · function

```
void FNiagaraComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 123–247

```
125 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
127 Записывает в Builder значение &DetailBuilder
129 Объявляет — static const FName ParamCategoryName = TEXT("NiagaraComponent_Parameters");
130 Объявляет — static const FName ParamUtilitiesName = TEXT("Niagara Utilities");
131 Объявляет — static const FName ScriptCategoryName = TEXT("Parameters");
133 Объявляет — static bool bFirstTime = true;
134 Если (bFirstTime)
136   Объявляет — const FText DisplayName = LOCTEXT("EffectsSectionName", "Effects");
137   Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("NiagaraComponent", "Effects", DisplayName);
138   Вызывает Section->AddCategory(TEXT("Niagara"))
139   Вызывает Section->AddCategory(ParamCategoryName)
140   Вызывает Section->AddCategory(ParamUtilitiesName)
141   Вызывает Section->AddCategory(TEXT("Activation"))
142   Вызывает Section->AddCategory(ScriptCategoryName)
143   Вызывает Section->AddCategory(TEXT("Randomness"))
144   Вызывает Section->AddCategory(TEXT("Warmup"))
145   Записывает в bFirstTime значение false
148 Объявляет — TSharedPtr<IPropertyHandle> LocalOverridesPropertyHandle = DetailBuilder.GetProperty("OverrideParameters");
149 Если (LocalOverridesPropertyHandle.IsValid())
151   Вызывает LocalOverridesPropertyHandle->MarkHiddenByCustomization()
154 Объявляет — TSharedPtr<IPropertyHandle> TemplateParameterOverridesPropertyHandle = DetailBuilder.GetProperty("TemplateParameterOverrides");
155 Вызывает TemplateParameterOverridesPropertyHandle->MarkHiddenByCustomization()
157 Объявляет — TSharedPtr<IPropertyHandle> InstanceParameterOverridesPropertyHandle = DetailBuilder.GetProperty("InstanceParameterOverrides");
158 Вызывает InstanceParameterOverridesPropertyHandle->MarkHiddenByCustomization()
160 Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyHandles { TemplateParameterOverridesPropertyHandle, InstanceParameterOverridesPropertyHandle };
162 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
163 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
166 Вызывает DetailBuilder.EditCategory("Niagara", FText::GetEmpty(), ECategoryPriority::Important)
168 Вызывает DetailBuilder.EditCategory("Activation", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
169 Вызывает DetailBuilder.EditCategory("Lighting", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
170 Вызывает DetailBuilder.EditCategory("Attachment", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
171 Вызывает DetailBuilder.EditCategory("Randomness", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
172 Вызывает DetailBuilder.EditCategory("Parameters", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
173 Вызывает DetailBuilder.EditCategory("Warmup", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
174 Вызывает DetailBuilder.EditCategory("Materials", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
176 Если (ObjectsCustomized.Num() == 1 && ObjectsCustomized[0]->IsA<UNiagaraComponent>())
178   Записывает в Component значение CastChecked<UNiagaraComponent>(ObjectsCustomized[0].Get())
179   Если (GEngine)
181     Вызывает GEngine->OnWorldDestroyed().AddRaw(this, &FNiagaraComponentDetails::OnWorldDestroyed)
184   Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().AddRaw(this, &FNiagaraComponentDetails::OnPiEEnd)
186   Объявляет — IDetailCategoryBuilder& InputParamCategory = DetailBuilder.EditCategory(ParamCategoryName, LOCTEXT("ParamCategoryName", "User Parameters"), ECategoryPriority::Important);
187   Вызывает InputParamCategory.AddCustomBuilder(MakeShared<FNiagaraComponentUserParametersNodeBuilder>(Component.Get(), PropertyHandles, ParamCategoryName))
189 Иначе
189   Если (ObjectsCustomized.Num() > 1)
191     Объявляет — IDetailCategoryBuilder& InputParamCategory = DetailBuilder.EditCategory(ParamCategoryName, LOCTEXT("ParamCategoryName", "User Parameters"));
192     Операция — InputParamCategory.AddCustomRow(LOCTEXT("ParamCategoryName", "User Parameters")) .WholeRowContent() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(LOCTEXT("OverrideParameterMultiselectionUnsupported", "Multiple override parameter sets cannot be edited simultaneously.")) ]
201 Объявляет — IDetailCategoryBuilder& CustomCategory = DetailBuilder.EditCategory(ParamUtilitiesName, FText::GetEmpty(), ECategoryPriority::Important);
203 Операция — CustomCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() .HAlign(HAlign_Left) [ SNew(SBox) .MaxDesiredWidth(300.f) [ SNew(SUniformGridPanel) .SlotPadding(2.0f) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .OnClicked(this, &FNiagaraComponentDetails::OnDebugSelectedSystem) .ToolTipText(LOCTEXT("DebugButtonTooltip", "Open Niagara Debugger and point to the first selected particle system")) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DebugButton", "Debug")) ] ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .OnClicked(this, &FNiagaraComponentDetails::OnResetSelectedSystem) .ToolTipText(LOCTEXT("ResetEmitterButtonTooltip", "Resets the selected particle systems.")) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ResetEmitterButton", "Reset")) ] ] + SUniformGridPanel::Slot(2,0) [ SNew(SButton) .OnClicked(this, &FNiagaraComponentDetails::OnCaptureSelectedSystem) .ToolTipText(LOCTEXT("CaptureSimCacheButtonToolTip", "Capture a temporary sim cache from the first selected particle system.")) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CaptureSimCacheButton", "Capture")) ] ] ] ]
```

<a id="sym-380796"></a>

## FNiagaraComponentDetails::OnResetSelectedSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 249 · function

```
FReply FNiagaraComponentDetails::OnResetSelectedSystem()
```

AST · строки 249–288

```
251 Если (!Builder)
252   Возвращает FReply::Handled()
254 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = Builder->GetSelectedObjects();
256 Цикл — for (int32 Idx = 0; Idx < SelectedObjects.Num(); ++Idx)
258   Если (SelectedObjects[Idx].IsValid())
260     Если (AActor* Actor = Cast<AActor>(SelectedObjects[Idx].Get()))
263       Объявляет — TArray<UNiagaraComponent*> ComponentsToReset;
264       Перебор — for (UActorComponent* AC : Actor->GetComponents())
266         Если (UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(AC))
268           Вызывает ComponentsToReset.Add(NiagaraComponent)
272       Перебор — for (UNiagaraComponent* NiagaraComponent : ComponentsToReset)
274         Вызывает NiagaraComponent->Activate(true)
275         Вызывает NiagaraComponent->ReregisterComponent()
278     Иначе
278       Если (UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(SelectedObjects[Idx].Get()))
280         Вызывает NiagaraComponent->Activate(true)
281         Вызывает NiagaraComponent->ReregisterComponent()
287 Возвращает FReply::Handled()
```

<a id="sym-380797"></a>

## FNiagaraComponentDetails::OnDebugSelectedSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 290 · function

```
FReply FNiagaraComponentDetails::OnDebugSelectedSystem()
```

AST · строки 290–331

```
292 Если (!Builder)
293   Возвращает FReply::Handled()
295 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = Builder->GetSelectedObjects();
297 Объявляет — UNiagaraComponent* NiagaraComponentToUse = nullptr;
298 Цикл — for (int32 Idx = 0; Idx < SelectedObjects.Num(); ++Idx)
300   Если (SelectedObjects[Idx].IsValid())
302     Если (AActor* Actor = Cast<AActor>(SelectedObjects[Idx].Get()))
304       Перебор — for (UActorComponent* AC : Actor->GetComponents())
306         Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(AC);
307         Если (NiagaraComponent)
309           Записывает в NiagaraComponentToUse значение NiagaraComponent
310           Выходит из ближайшего цикла или switch — break;
314     Иначе
314       Если (UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(SelectedObjects[Idx].Get()))
316         Записывает в NiagaraComponentToUse значение NiagaraComponent
317         Выходит из ближайшего цикла или switch — break;
322 Если (NiagaraComponentToUse)
325   Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
326     Вызывает SNiagaraDebugger::InvokeDebugger(NiagaraComponentToUse)
330 Возвращает FReply::Handled()
```

<a id="sym-380798"></a>

## FNiagaraComponentDetails::OnCaptureSelectedSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 333 · function

```
FReply FNiagaraComponentDetails::OnCaptureSelectedSystem()
```

AST · строки 333–396

```
335 Если (!Builder)
336   Возвращает FReply::Handled()
338 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = Builder->GetSelectedObjects();
340 Объявляет — UNiagaraComponent* NiagaraComponentToUse = nullptr;
341 Цикл — for (int32 Idx = 0; Idx < SelectedObjects.Num(); ++Idx)
343   Если (SelectedObjects[Idx].IsValid())
345     Если (AActor* Actor = Cast<AActor>(SelectedObjects[Idx].Get()))
347       Перебор — for (UActorComponent* AC : Actor->GetComponents())
349         Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(AC);
350         Если (NiagaraComponent)
352           Записывает в NiagaraComponentToUse значение NiagaraComponent
353           Выходит из ближайшего цикла или switch — break;
357     Иначе
357       Если (UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(SelectedObjects[Idx].Get()))
359         Записывает в NiagaraComponentToUse значение NiagaraComponent
360         Выходит из ближайшего цикла или switch — break;
365 Если (NiagaraComponentToUse)
367   Объявляет — TSharedPtr<FNiagaraSimCacheCapture> SimCacheCapture = MakeShared<FNiagaraSimCacheCapture>();
368   Объявляет — UNiagaraSimCache* SimCache = NewObject<UNiagaraSimCache>(GetTransientPackage());
369   Вызывает SimCache->SetFlags(RF_Transient)
370   Вызывает CapturedCaches.Emplace(SimCache)
372   Объявляет — FNiagaraSimCacheCaptureParameters CaptureParameters;
373   Записывает в CaptureParameters.CaptureRate значение 1
375   Записывает в CaptureParameters.NumFrames значение FMath::Max(1, NiagaraComponentToUse->SimCacheDebugNumFramesToCapture.Get(GetDefault<UNiagaraSettings>()->QuickSimCacheCaptureFrameCount))
376   Записывает в CaptureParameters.bCaptureAllFramesImmediatly значение false
378   Если (NiagaraComponentToUse->GetWorld())
380     Вызывает SimCacheCapture->OnCaptureComplete().AddLambda( [SimCacheCapture, this](UNiagaraSimCache* CapturedSimCache) { if(CapturedSimCache) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CapturedSimCache, EToolkitMode::Standalone); } })
388     Вызывает SimCacheCapture->CaptureNiagaraSimCache(SimCache, FNiagaraSimCacheCreateParameters::CreateForDebugging(), NiagaraComponentToUse, CaptureParameters)
392   Возвращает FReply::Handled()
395 Возвращает FReply::Handled()
```

<a id="sym-380799"></a>

## FNiagaraComponentDetails::OnCaptureSelectedSystem::__anon779668700102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.cpp, строка 382 · function

```
FNiagaraComponentDetails::OnCaptureSelectedSystem::__anon779668700102(UNiagaraSimCache* CapturedSimCache)
```

Лямбда AST · строки 382–387

```
381 Захват лямбды — [SimCacheCapture, this]
383 Если (CapturedSimCache)
385   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CapturedSimCache, EToolkitMode::Standalone)
```

<a id="sym-380800"></a>

## FNiagaraEnumToByteHelper::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.h, строка 18 · prototype

```
FNiagaraEnumToByteHelper::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-380801"></a>

## FNiagaraComponentDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.h, строка 40 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380791)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-380802"></a>

## FNiagaraComponentDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.h, строка 43 · prototype

```
void FNiagaraComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380795)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-380803"></a>

## FNiagaraComponentDetails::OnWorldDestroyed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.h, строка 46 · prototype

```
void FNiagaraComponentDetails::OnWorldDestroyed(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0381.md#sym-380794)

<a id="sym-380804"></a>

## FNiagaraComponentDetails::OnPiEEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.h, строка 47 · prototype

```
void FNiagaraComponentDetails::OnPiEEnd()
```

[Разбор связанной реализации](symbols-0381.md#sym-380793)

<a id="sym-380805"></a>

## FNiagaraComponentDetails::OnResetSelectedSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.h, строка 49 · prototype

```
FReply FNiagaraComponentDetails::OnResetSelectedSystem()
```

[Разбор связанной реализации](symbols-0381.md#sym-380796)

<a id="sym-380806"></a>

## FNiagaraComponentDetails::OnDebugSelectedSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.h, строка 50 · prototype

```
FReply FNiagaraComponentDetails::OnDebugSelectedSystem()
```

[Разбор связанной реализации](symbols-0381.md#sym-380797)

<a id="sym-380807"></a>

## FNiagaraComponentDetails::OnCaptureSelectedSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.h, строка 51 · prototype

```
FReply FNiagaraComponentDetails::OnCaptureSelectedSystem()
```

[Разбор связанной реализации](symbols-0381.md#sym-380798)

<a id="sym-380808"></a>

## FNiagaraSystemUserParameterDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.h, строка 62 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraSystemUserParameterDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380789)

<a id="sym-380809"></a>

## FNiagaraSystemUserParameterDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentDetails.h, строка 64 · prototype

```
void FNiagaraSystemUserParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380790)

<a id="sym-380810"></a>

## ToPropertyBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 23 · function

```
FNiagaraComponentPropertyBinding ToPropertyBinding(TSharedPtr<IPropertyHandle> PropertyHandle,UNiagaraComponentRendererProperties * ComponentProperties)
```

AST · строки 23–31

```
25 Объявляет — FNiagaraComponentPropertyBinding Binding;
26 Записывает в Binding.PropertyName значение PropertyHandle->GetProperty()->GetFName()
27 Записывает в Binding.PropertyType значение UNiagaraComponentRendererProperties::ToNiagaraType(PropertyHandle->GetProperty())
28 Записывает в Binding.MetadataSetterName значение FName(PropertyHandle->GetProperty()->GetMetaData("BlueprintSetter"))
30 Возвращает Binding
```

<a id="sym-380811"></a>

## FNiagaraComponentRendererPropertiesDetails::~FNiagaraComponentRendererPropertiesDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 33 · function

```
FNiagaraComponentRendererPropertiesDetails::~FNiagaraComponentRendererPropertiesDetails()
```

AST · строки 33–39

```
35 Если (RendererProperties.IsValid())
37   Вызывает RendererProperties->OnChanged().RemoveAll(this)
```

<a id="sym-380812"></a>

## FNiagaraComponentRendererPropertiesDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 41 · function

```
void FNiagaraComponentRendererPropertiesDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 41–45

```
43 Записывает в DetailBuilderWeakPtr значение DetailBuilder
44 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-380813"></a>

## FNiagaraComponentRendererPropertiesDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 47 · function

```
void FNiagaraComponentRendererPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 47–254

```
49 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
50 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
51 Если (ObjectsCustomized.Num() != 1 || !ObjectsCustomized[0]->IsA<UNiagaraComponentRendererProperties>())
53   Завершает вызов без значения
55 Записывает в RendererProperties значение CastChecked<UNiagaraComponentRendererProperties>(ObjectsCustomized[0].Get())
58 Объявляет — static const FName RenderingCategoryName = TEXT("Component Rendering");
59 Вызывает DetailBuilder.EditCategory(RenderingCategoryName)
62 Объявляет — TSharedRef<IPropertyHandle> TemplateHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraComponentRendererProperties, TemplateComponent));
63 Если (!RendererProperties->TemplateComponent)
65   Объявляет — IDetailPropertyRow* DefaultRow = DetailBuilder.EditDefaultProperty(TemplateHandle);
66   Операция — DefaultRow->CustomWidget().WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("NiagaraSelectComponentTypeText", "Please select a component class first")) ] ]
76   Завершает вызов без значения
80 Если (IDetailPropertyRow* TemplateHandlePropertyRow = DetailBuilder.EditDefaultProperty(TemplateHandle))
82   Вызывает TemplateHandlePropertyRow->Visibility(EVisibility::Collapsed)
85 Объявляет — static const FName ComponentCategoryName = TEXT("Component Properties");
86 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(ComponentCategoryName);
88 Объявляет — uint32 PropertyChildCount;
89 Вызывает TemplateHandle->GetChildHandle(0)->GetNumChildren(PropertyChildCount)
93 Объявляет — TMap<FName, TArray<TSharedPtr<IPropertyHandle>>> CategoryMapping;
94 Объявляет — UClass* TemplateClass = RendererProperties->TemplateComponent->GetClass();
95 Объявляет — bool HasCollapsedCategories = TemplateClass->HasAnyClassFlags(CLASS_CollapseCategories);
97 Цикл — for (uint32 i = 0; i < PropertyChildCount; i++)
99   Объявляет — TSharedPtr<IPropertyHandle> TopLevelHandle = TemplateHandle->GetChildHandle(0)->GetChildHandle(i);
101   Если (HasCollapsedCategories)
103     Если (!TopLevelHandle.IsValid() || !TopLevelHandle->GetProperty() || !TopLevelHandle->GetProperty()->GetClass())
105       Переходит к следующей итерации — continue;
109     Объявляет — FProperty* Property = TopLevelHandle->GetProperty();
110     Объявляет — FName CategoryFName = FObjectEditorUtils::GetCategoryFName(Property);
111     Вызывает CategoryMapping.FindOrAdd(CategoryFName).Add(TopLevelHandle)
113   Иначе
115     Объявляет — uint32 CategoryChildren;
116     Вызывает TopLevelHandle->GetNumChildren(CategoryChildren)
117     Цикл — for (uint32 k = 0; k < CategoryChildren; k++)
119       Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = TopLevelHandle->GetChildHandle(k);
120       Если (!ChildHandle->GetProperty() || !ChildHandle->GetProperty()->GetClass())
122         Переходит к следующей итерации — continue;
125       Объявляет — FName CategoryFName = FName(TopLevelHandle->GetPropertyDisplayName().ToString());
126       Вызывает CategoryMapping.FindOrAdd(CategoryFName).Add(ChildHandle)
132 Перебор — for (TPair<FName, TArray<TSharedPtr<IPropertyHandle>>> CategoryPair : CategoryMapping)
134   Если (CategoryPair.Key == FName("Activation"))
137     Переходит к следующей итерации — continue;
139   Если (CategoryPair.Value.Num() == 0)
141     Переходит к следующей итерации — continue;
145   Объявляет — IDetailGroup& CategoryGroup = CategoryBuilder.AddGroup(CategoryPair.Key, FText::FromName(CategoryPair.Key));
146   Перебор — for (TSharedPtr<IPropertyHandle> PropHandle : CategoryPair.Value)
148     Объявляет — IDetailPropertyRow& PropertyRow = CategoryGroup.AddPropertyRow(PropHandle.ToSharedRef());
150     Объявляет — TSharedPtr<SWidget> NameWidget;
151     Объявляет — TSharedPtr<SWidget> ValueWidget;
154     Если (const FNiagaraComponentPropertyBinding* Binding = FindBinding(PropHandle))
156       Объявляет — FDetailWidgetRow& WidgetRow = PropertyRow.CustomWidget(false);
157       Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, false)
159       Операция — WidgetRow.NameContent() [ NameWidget.ToSharedRef() ]
164       Объявляет — bool IsConvertingValue = Binding->PropertyType.IsValid() && Binding->PropertyType != Binding->AttributeBinding.GetType();
165       Объявляет — FName StyleName = IsConvertingValue ? FName("FlatButton.Warning") : FName("FlatButton.Success");
166       Объявляет — FText Tooltip = IsConvertingValue ? LOCTEXT("NiagaraPropertyBindingToolTipConverting", "Bind to a particle attribute to update this parameter each tick. \nThe currently bound value is auto-converted to fit the target type, which costs some performance.") : LOCTEXT("NiagaraPropertyBindingToolTip", "Bind to a particle attribute to update this parameter each tick.");
169       Операция — WidgetRow.ValueContent() .MaxDesiredWidth(300.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ // The binding selector SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), StyleName) .OnGetMenuContent(this, &FNiagaraComponentRendererPropertiesDetails::GetAddBindingMenuContent, PropHandle) .ContentPadding(1) .ToolTipText(Tooltip) .ButtonContent() [ SNew(STextBlock) .Text(this, &FNiagaraComponentRendererPropertiesDetails::GetCurrentBindingText, PropHandle) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(10.0f, 0.0f)) [ // Delete binding button SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(FMargin(2)) .ToolTipText(LOCTEXT("NiagaraRemoveBindingToolTip", "Remove the particle attribute binding")) .IsFocusable(false) .OnClicked(this, &FNiagaraComponentRendererPropertiesDetails::ResetBindingButtonPressed, PropHandle) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ] ]
211     Иначе
213       Объявляет — FDetailWidgetRow& WidgetRow = PropertyRow.CustomWidget(true);
214       Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, false)
216       Операция — WidgetRow.NameContent() [ NameWidget.ToSharedRef() ]
221       Операция — WidgetRow.ValueContent() .MinDesiredWidth(250.f) .MaxDesiredWidth(600.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ // The default property editor ValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(10.0f, 0.0f)) [ // Override binding button SNew(SComboButton) .IsEnabled(this, &FNiagaraComponentRendererPropertiesDetails::IsOverridableType, PropHandle) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(FMargin(2)) .ToolTipText(LOCTEXT("NiagaraRendererChangePropertyBindingToolTip", "Bind to a particle attribute to update this parameter each tick")) .MenuPlacement(MenuPlacement_BelowRightAnchor) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnGetMenuContent(this, &FNiagaraComponentRendererPropertiesDetails::GetAddBindingMenuContent, PropHandle) ] ]
```

<a id="sym-380814"></a>

## FNiagaraComponentRendererPropertiesDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 256 · function

```
TSharedRef<IDetailCustomization> FNiagaraComponentRendererPropertiesDetails::MakeInstance()
```

AST · строки 256–259

```
258 Возвращает MakeShared<FNiagaraComponentRendererPropertiesDetails>()
```

<a id="sym-380815"></a>

## FNiagaraComponentRendererPropertiesDetails::GetAddBindingMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 261 · function

```
TSharedRef<SWidget> FNiagaraComponentRendererPropertiesDetails::GetAddBindingMenuContent(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 261–280

```
263 Объявляет — FMenuBuilder AddMenuBuilder(true, nullptr);
264 Объявляет — const TArray<FNiagaraVariable>& PossibleBindings = GetPossibleBindings(PropertyHandle);
265 Если (PossibleBindings.Num() == 0)
267   Вызывает AddMenuBuilder.AddMenuEntry(FText::FromString(TEXT("No suitable binding available")), FText(), FSlateIcon(), FUIAction())
270 Перебор — for (const FNiagaraVariable& BindingVar : PossibleBindings)
272   Вызывает AddMenuBuilder.AddMenuEntry( FText::FromName(BindingVar.GetName()), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, PropertyHandle, BindingVar]() { ChangePropertyBinding(PropertyHandle, BindingVar); })) )
279 Возвращает AddMenuBuilder.MakeWidget()
```

<a id="sym-380816"></a>

## FNiagaraComponentRendererPropertiesDetails::GetAddBindingMenuContent::__anona172df340102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 276 · function

```
FNiagaraComponentRendererPropertiesDetails::GetAddBindingMenuContent::__anona172df340102()
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — [this, PropertyHandle, BindingVar]
276 Вызывает ChangePropertyBinding(PropertyHandle, BindingVar)
```

<a id="sym-380817"></a>

## FNiagaraComponentRendererPropertiesDetails::ChangePropertyBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 282 · function

```
void FNiagaraComponentRendererPropertiesDetails::ChangePropertyBinding(TSharedPtr<IPropertyHandle> PropertyHandle,const FNiagaraVariable & BindingVar)
```

AST · строки 282–312

```
284 Если (UNiagaraComponentRendererProperties* ComponentProperties = RendererProperties.Get())
286   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangePropertyBinding", "Change component property binding to \"{0}\" "), FText::FromName(BindingVar.GetName())));
287   Объявляет — FNiagaraComponentPropertyBinding NewBinding = ToPropertyBinding(PropertyHandle, ComponentProperties);
288   Вызывает NewBinding.AttributeBinding.Setup(BindingVar, BindingVar)
290   Вызывает ComponentProperties->Modify()
291   Вызывает PropertyHandle->NotifyPreChange()
293   Если (const FNiagaraComponentPropertyBinding* PropertyBinding = FindBinding(PropertyHandle))
296     Цикл — for (int i = ComponentProperties->PropertyBindings.Num() - 1; i >= 0; i--)
298       Объявляет — const FNiagaraComponentPropertyBinding& Binding = ComponentProperties->PropertyBindings[i];
299       Если (Binding.PropertyName == NewBinding.PropertyName)
301         Вызывает ComponentProperties->PropertyBindings.RemoveAt(i)
305   Вызывает ComponentProperties->PropertyBindings.Add(NewBinding)
307   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::Unspecified)
308   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
310   Вызывает RefreshPropertiesPanel()
```

<a id="sym-380818"></a>

## FNiagaraComponentRendererPropertiesDetails::FindBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 314 · function

```
const FNiagaraComponentPropertyBinding * FNiagaraComponentRendererPropertiesDetails::FindBinding(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 314–330

```
316 Объявляет — UNiagaraComponentRendererProperties* ComponentProperties = RendererProperties.Get();
317 Если (!ComponentProperties)
319   Возвращает nullptr
321 Объявляет — FNiagaraComponentPropertyBinding SearchBinding = ToPropertyBinding(PropertyHandle, ComponentProperties);
322 Перебор — for (FNiagaraComponentPropertyBinding& Binding : ComponentProperties->PropertyBindings)
324   Если (Binding.PropertyName == SearchBinding.PropertyName)
326     Возвращает &Binding
329 Возвращает nullptr
```

<a id="sym-380819"></a>

## FNiagaraComponentRendererPropertiesDetails::ResetBindingButtonPressed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 332 · function

```
FReply FNiagaraComponentRendererPropertiesDetails::ResetBindingButtonPressed(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 332–357

```
334 Объявляет — UNiagaraComponentRendererProperties* ComponentProperties = RendererProperties.Get();
335 Если (!ComponentProperties)
337   Возвращает FReply::Handled()
340 Объявляет — FNiagaraComponentPropertyBinding SearchBinding = ToPropertyBinding(PropertyHandle, ComponentProperties);
341 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("RemovePropertyBinding", "Remove component property binding from \"{0}\" "), FText::FromName(SearchBinding.PropertyName)));
342 Вызывает ComponentProperties->Modify()
343 Вызывает PropertyHandle->NotifyPreChange()
344 Цикл — for (int i = ComponentProperties->PropertyBindings.Num() - 1; i >= 0; i--)
346   Объявляет — const FNiagaraComponentPropertyBinding& Binding = ComponentProperties->PropertyBindings[i];
347   Если (Binding.PropertyName == SearchBinding.PropertyName)
349     Вызывает ComponentProperties->PropertyBindings.RemoveAt(i)
352 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::Unspecified)
353 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
355 Вызывает RefreshPropertiesPanel()
356 Возвращает FReply::Handled()
```

<a id="sym-380820"></a>

## FNiagaraComponentRendererPropertiesDetails::RefreshPropertiesPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 359 · function

```
void FNiagaraComponentRendererPropertiesDetails::RefreshPropertiesPanel()
```

AST · строки 359–366

```
362 Если (IDetailLayoutBuilder* DetailLayoutBuilder = DetailBuilderWeakPtr.Pin().Get())
364   Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-380821"></a>

## FNiagaraComponentRendererPropertiesDetails::GetCurrentBindingText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 368 · function

```
FText FNiagaraComponentRendererPropertiesDetails::GetCurrentBindingText(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 368–378

```
370 Если (UNiagaraComponentRendererProperties* ComponentProperties = RendererProperties.Get())
372   Если (const FNiagaraComponentPropertyBinding* PropertyBinding = FindBinding(PropertyHandle))
374     Возвращает FText::FromName(PropertyBinding->AttributeBinding.GetName())
377 Возвращает FText::FromString(TEXT("Missing"))
```

<a id="sym-380822"></a>

## FNiagaraComponentRendererPropertiesDetails::GetCurrentEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 380 · function

```
FVersionedNiagaraEmitter FNiagaraComponentRendererPropertiesDetails::GetCurrentEmitter() const
```

AST · строки 380–387

```
382 Если (UNiagaraComponentRendererProperties* ComponentProperties = RendererProperties.Get())
384   Возвращает ComponentProperties->GetOuterEmitter()
386 Возвращает FVersionedNiagaraEmitter()
```

<a id="sym-380823"></a>

## FNiagaraComponentRendererPropertiesDetails::GetPossibleBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 389 · function

```
TArray<FNiagaraVariable> FNiagaraComponentRendererPropertiesDetails::GetPossibleBindings(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 389–427

```
391 Объявляет — const FNiagaraTypeDefinition& PropertyType = UNiagaraComponentRendererProperties::ToNiagaraType(PropertyHandle->GetProperty());
393 Объявляет — FVersionedNiagaraEmitterData* EmitterData = GetCurrentEmitter().GetEmitterData();
394 Если (!EmitterData || !PropertyType.IsValid())
396   Возвращает TArray<FNiagaraVariable>()
398 Объявляет — UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(EmitterData->GraphSource);
399 Если (!Source)
401   Возвращает TArray<FNiagaraVariable>()
404 Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
405 Вызывает Source->NodeGraph->FindOutputNodes(OutputNodes)
406 Объявляет — TArray<FNiagaraParameterMapHistory> ParameterMapHistories;
408 Перебор — for (UNiagaraNodeOutput* FoundOutputNode : OutputNodes)
410   Объявляет — FNiagaraParameterMapHistoryBuilder Builder;
411   Вызывает Builder.BuildParameterMaps(FoundOutputNode)
412   Вызывает ParameterMapHistories.Append(Builder.Histories)
415 Объявляет — TArray<FNiagaraVariable> Options;
416 Перебор — for (const FNiagaraParameterMapHistory& History : ParameterMapHistories)
418   Перебор — for (const FNiagaraVariable& Var : History.Variables)
420     Если (FNiagaraParameterUtilities::IsAttribute(Var) && UNiagaraComponentRendererProperties::IsConvertible(Var.GetType(), PropertyType))
422       Вызывает Options.AddUnique(Var)
426 Возвращает Options
```

<a id="sym-380824"></a>

## FNiagaraComponentRendererPropertiesDetails::IsOverridableType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.cpp, строка 429 · function

```
bool FNiagaraComponentRendererPropertiesDetails::IsOverridableType(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 429–434

```
433 Возвращает UNiagaraComponentRendererProperties::ToNiagaraType(PropertyHandle->GetProperty()).IsValid()
```

<a id="sym-380825"></a>

## FNiagaraComponentRendererPropertiesDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 18 · prototype

```
void FNiagaraComponentRendererPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380813)

<a id="sym-380826"></a>

## FNiagaraComponentRendererPropertiesDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 19 · prototype

```
void FNiagaraComponentRendererPropertiesDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380812)

<a id="sym-380827"></a>

## FNiagaraComponentRendererPropertiesDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraComponentRendererPropertiesDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380814)

<a id="sym-380828"></a>

## FNiagaraComponentRendererPropertiesDetails::GetAddBindingMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 26 · prototype

```
TSharedRef<SWidget> FNiagaraComponentRendererPropertiesDetails::GetAddBindingMenuContent(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0381.md#sym-380815)

<a id="sym-380829"></a>

## FNiagaraComponentRendererPropertiesDetails::FindBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 27 · prototype

```
const FNiagaraComponentPropertyBinding * FNiagaraComponentRendererPropertiesDetails::FindBinding(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380818)

<a id="sym-380830"></a>

## FNiagaraComponentRendererPropertiesDetails::ResetBindingButtonPressed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 28 · prototype

```
FReply FNiagaraComponentRendererPropertiesDetails::ResetBindingButtonPressed(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0381.md#sym-380819)

<a id="sym-380831"></a>

## FNiagaraComponentRendererPropertiesDetails::RefreshPropertiesPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 29 · prototype

```
void FNiagaraComponentRendererPropertiesDetails::RefreshPropertiesPanel()
```

[Разбор связанной реализации](symbols-0381.md#sym-380820)

<a id="sym-380832"></a>

## FNiagaraComponentRendererPropertiesDetails::GetCurrentBindingText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 30 · prototype

```
FText FNiagaraComponentRendererPropertiesDetails::GetCurrentBindingText(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380821)

<a id="sym-380833"></a>

## FNiagaraComponentRendererPropertiesDetails::GetCurrentEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 31 · prototype

```
FVersionedNiagaraEmitter FNiagaraComponentRendererPropertiesDetails::GetCurrentEmitter() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380822)

<a id="sym-380834"></a>

## FNiagaraComponentRendererPropertiesDetails::GetPossibleBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 32 · prototype

```
TArray<FNiagaraVariable> FNiagaraComponentRendererPropertiesDetails::GetPossibleBindings(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380823)

<a id="sym-380835"></a>

## FNiagaraComponentRendererPropertiesDetails::IsOverridableType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 33 · prototype

```
bool FNiagaraComponentRendererPropertiesDetails::IsOverridableType(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380824)

<a id="sym-380836"></a>

## FNiagaraComponentRendererPropertiesDetails::ChangePropertyBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraComponentRendererPropertiesDetails.h, строка 34 · prototype

```
void FNiagaraComponentRendererPropertiesDetails::ChangePropertyBinding(TSharedPtr<IPropertyHandle> PropertyHandle,const FNiagaraVariable & BindingVar)
```

[Разбор связанной реализации](symbols-0381.md#sym-380817)

<a id="sym-380837"></a>

## FNiagaraDataChannelAssetDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataChannelDetails.cpp, строка 22 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataChannelAssetDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FNiagaraDataChannelAssetDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MakeShareable(new FNiagaraDataChannelAssetDetails)
```

<a id="sym-380838"></a>

## FNiagaraDataChannelAssetDetails::~FNiagaraDataChannelAssetDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataChannelDetails.cpp, строка 27 · function

```
FNiagaraDataChannelAssetDetails::~FNiagaraDataChannelAssetDetails()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-380839"></a>

## FNiagaraDataChannelAssetDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataChannelDetails.cpp, строка 32 · function

```
void FNiagaraDataChannelAssetDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 32–134

```
34 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
35 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
37 Если (CustomizedObjects.Num() != 1)
39   Завершает вызов без значения
42 Записывает в DataChannelAsset значение Cast<UNiagaraDataChannelAsset>(CustomizedObjects[0].Get())
43 Если (DataChannelAsset == nullptr)
45   Завершает вызов без значения
48 Объявляет — FName DataChannelCatName("Data Channel");
49 Объявляет — IDetailCategoryBuilder& DataChannelCat = DetailBuilder.EditCategory(DataChannelCatName);
51 Объявляет — TSharedPtr<IPropertyHandle> DataChannelProperty = DetailBuilder.GetProperty("DataChannel");
52 Вызывает DataChannelProperty->SetPropertyDisplayName(LOCTEXT("DataChannelTypeName", "Data Channel Type"))
56 Объявляет — TMap<FName, TArray<TSharedPtr<IPropertyHandle>>> CategoryMapping;
59 Вызывает DataChannelCat.AddProperty(DataChannelProperty)
60 Операция — DataChannelCat.AddCustomRow(FText::FromString("ChannelTypeHelp")) .Visibility(TAttribute<EVisibility>::CreateLambda([this]() { return DataChannelAsset.IsValid() && DataChannelAsset->Get() ? EVisibility::Collapsed : EVisibility::Visible; })) .WholeRowWidget [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(LOCTEXT("DataChannelTypePage", "Which data channel type should I choose?")) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .ToolTipText(LOCTEXT("DataChannelTypePageTooltip", "Opens a docs page that explains data channel types")) .OnNavigate_Lambda([]() { FPlatformProcess::LaunchURL(TEXT("https://dev.epicgames.com/community/learning/tutorials/RJbm/unreal-engine-niagara-data-channels-intro"), nullptr, nullptr); }) ] ]
82 Если (DataChannelAsset->Get())
84   Объявляет — TSharedPtr<IPropertyHandle> InstancedNDCHandle = DataChannelProperty->GetChildHandle(0);
85   Вызывает check(InstancedNDCHandle)
87   Объявляет — uint32 NumChildren = 0;
88   Вызывает InstancedNDCHandle->GetNumChildren(NumChildren)
90   Цикл — for (uint32 i = 0; i < NumChildren; i++)
92     Объявляет — TSharedPtr<IPropertyHandle> TopLevelHandle = InstancedNDCHandle->GetChildHandle(i);
93     Объявляет — uint32 CategoryChildren;
94     Вызывает TopLevelHandle->GetNumChildren(CategoryChildren)
95     Цикл — for (uint32 k = 0; k < CategoryChildren; k++)
97       Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = TopLevelHandle->GetChildHandle(k);
98       Если (!ChildHandle->GetProperty() || !ChildHandle->GetProperty()->GetClass())
100         Переходит к следующей итерации — continue;
103       Объявляет — FName CategoryFName = FName(TopLevelHandle->GetPropertyDisplayName().ToString());
104       Вызывает CategoryMapping.FindOrAdd(CategoryFName).Add(ChildHandle)
109 Объявляет — auto AddCategory = [&DetailBuilder](FName CategoryName, TArray<TSharedPtr<IPropertyHandle>>& Props) { IDetailCategoryBuilder& CatBuilder = DetailBuilder.EditCategory(CategoryName); for(TSharedPtr<IPropertyHandle>& Prop : Props) { CatBuilder.AddProperty(Prop); } };
119 Если (auto* DataChannelProps = CategoryMapping.Find(DataChannelCatName))
121   Вызывает AddCategory(DataChannelCatName, *DataChannelProps)
123 Перебор — for (TPair<FName, TArray<TSharedPtr<IPropertyHandle>>> CategoryPair : CategoryMapping)
125   Объявляет — FName CatName = CategoryPair.Key;
126   Объявляет — TArray<TSharedPtr<IPropertyHandle>>& ChildProps = CategoryPair.Value;
127   Если (ChildProps.Num() == 0 || CatName == DataChannelCatName)
129     Переходит к следующей итерации — continue;
132   Вызывает AddCategory(CatName, ChildProps)
```

<a id="sym-380840"></a>

## FNiagaraDataChannelAssetDetails::CustomizeDetails::__anon0cdb72f00102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataChannelDetails.cpp, строка 62 · function

```
FNiagaraDataChannelAssetDetails::CustomizeDetails::__anon0cdb72f00102()
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [this]
63 Возвращает DataChannelAsset.IsValid() && DataChannelAsset->Get() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-380841"></a>

## FNiagaraDataChannelAssetDetails::CustomizeDetails::__anon0cdb72f00202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataChannelDetails.cpp, строка 76 · function

```
FNiagaraDataChannelAssetDetails::CustomizeDetails::__anon0cdb72f00202()
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Вызывает FPlatformProcess::LaunchURL(TEXT("https://dev.epicgames.com/community/learning/tutorials/RJbm/unreal-engine-niagara-data-channels-intro"), nullptr, nullptr)
```

<a id="sym-380842"></a>

## FNiagaraDataChannelAssetDetails::CustomizeDetails::__anon0cdb72f00302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataChannelDetails.cpp, строка 110 · function

```
FNiagaraDataChannelAssetDetails::CustomizeDetails::__anon0cdb72f00302(FName CategoryName, TArray<TSharedPtr<IPropertyHandle>>& Props)
```

Лямбда AST · строки 110–116

```
109 Захват лямбды — [&DetailBuilder]
111 Объявляет — IDetailCategoryBuilder& CatBuilder = DetailBuilder.EditCategory(CategoryName);
112 Перебор — for(TSharedPtr<IPropertyHandle>& Prop : Props)
114   Вызывает CatBuilder.AddProperty(Prop)
```

<a id="sym-380843"></a>

## FNiagaraDataChannelAssetDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataChannelDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataChannelAssetDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380837)

<a id="sym-380844"></a>

## FNiagaraDataChannelAssetDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataChannelDetails.h, строка 15 · prototype

```
void FNiagaraDataChannelAssetDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380839)

<a id="sym-380845"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.cpp, строка 27 · function

```
void FNiagaraDataInterfaceEmitterBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST с фрагментами · строки 27–97

```
30 Если ( TSharedPtr<IPropertyUtilities> PropertyUtilities = CustomizationUtils.GetPropertyUtilities() )
32   Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyUtilities->GetSelectedObjects();
33   Если (SelectedObjects.Num() == 1)
35     Если ( UObject* OwnerObject = SelectedObjects[0].Get() )
37       Записывает в OwnerObjectWeak значение OwnerObject
38       Записывает в NiagaraSystemWeak значение OwnerObject->GetTypedOuter<UNiagaraSystem>()
44 Записывает в StructPropertyHandle значение InStructPropertyHandle
45 Записывает в BindingModeHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraDataInterfaceEmitterBinding, BindingMode))
46 Записывает в EmitterNameHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraDataInterfaceEmitterBinding, EmitterName))
47 Вызывает check(BindingModeHandle.IsValid() && EmitterNameHandle.IsValid())
49 Вызывает StructPropertyHandle->MarkResetToDefaultCustomized(true)
52 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ BindingModeHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() [ SAssignNew(EmitterTextBox, SSuggestionTextBox) .ForegroundColor(FSlateColor::UseForeground()) .Visibility(this, &FNiagaraDataInterfaceEmitterBindingCustomization::IsEmitterNameVisible) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(EmitterName_GetText()) .OnTextCommitted(this, &FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_SetText) .HintText(LOCTEXT("EmitterNameHint", "Enter Emitter Name...")) .OnShowingSuggestions(this, &FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_GetSuggestions) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 1) [ SNew(SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ResetToDefaultToolTip", "Reset to Default")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .Visibility(this, &FNiagaraDataInterfaceEmitterBindingCustomization::IsResetToDefaultsVisible) .OnClicked(this, &FNiagaraDataInterfaceEmitterBindingCustomization::OnResetToDefaultsClicked) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-380846"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::IsEmitterNameVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.cpp, строка 99 · function

```
EVisibility FNiagaraDataInterfaceEmitterBindingCustomization::IsEmitterNameVisible() const
```

AST · строки 99–104

```
101 Объявляет — uint8 BindingModeValue;
102 Вызывает BindingModeHandle->GetValue(BindingModeValue)
103 Возвращает ENiagaraDataInterfaceEmitterBindingMode(BindingModeValue) == ENiagaraDataInterfaceEmitterBindingMode::Other ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-380847"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_GetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.cpp, строка 106 · function

```
FText FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_GetText() const
```

AST · строки 106–111

```
108 Объявляет — FName EmitterName;
109 Вызывает EmitterNameHandle->GetValue(EmitterName)
110 Возвращает EmitterName.IsNone() ? FText() : FText::FromName(EmitterName)
```

<a id="sym-380848"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_SetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.cpp, строка 113 · function

```
void FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_SetText(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 113–117

```
115 Объявляет — FName EmitterName(NewText.ToString());
116 Вызывает EmitterNameHandle->SetValue(EmitterName)
```

<a id="sym-380849"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_GetSuggestions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.cpp, строка 119 · function

```
void FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_GetSuggestions(const FString & CurrText,TArray<FString> & OutSuggestions)
```

AST · строки 119–131

```
121 Если ( UNiagaraSystem* NiagaraSystem = NiagaraSystemWeak.Get() )
123   Перебор — for ( const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem->GetEmitterHandles() )
125     Если ( EmitterHandle.GetIsEnabled() )
127       Вызывает OutSuggestions.Add(EmitterHandle.GetUniqueInstanceName())
```

<a id="sym-380850"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::GetEmitterBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.cpp, строка 133 · function

```
FNiagaraDataInterfaceEmitterBinding * FNiagaraDataInterfaceEmitterBindingCustomization::GetEmitterBinding() const
```

AST · строки 133–137

```
135 Объявляет — UObject* OwnerObject = OwnerObjectWeak.Get();
136 Возвращает OwnerObject ? reinterpret_cast<FNiagaraDataInterfaceEmitterBinding*>(StructPropertyHandle->GetValueBaseAddress(reinterpret_cast<uint8*>(OwnerObject))) : nullptr
```

<a id="sym-380851"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::IsResetToDefaultsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.cpp, строка 139 · function

```
EVisibility FNiagaraDataInterfaceEmitterBindingCustomization::IsResetToDefaultsVisible() const
```

AST · строки 139–147

```
141 Если (FNiagaraDataInterfaceEmitterBinding* EmitterBinding = GetEmitterBinding())
143   Объявляет — FNiagaraDataInterfaceEmitterBinding DefaultBinding;
144   Возвращает *EmitterBinding == DefaultBinding ? EVisibility::Hidden : EVisibility::Visible
146 Возвращает EVisibility::Hidden
```

<a id="sym-380852"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::OnResetToDefaultsClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.cpp, строка 149 · function

```
FReply FNiagaraDataInterfaceEmitterBindingCustomization::OnResetToDefaultsClicked()
```

AST · строки 149–162

```
151 Если (FNiagaraDataInterfaceEmitterBinding* EmitterBinding = GetEmitterBinding())
153   Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetEmitterBindingToDefault", "Reset Emitter Binding"));
154   Вызывает OwnerObjectWeak->Modify()
155   Вызывает StructPropertyHandle->NotifyPreChange()
156   Записывает в *EmitterBinding значение FNiagaraDataInterfaceEmitterBinding()
157   Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
158   Вызывает StructPropertyHandle->NotifyFinishedChangingProperties()
159   Вызывает EmitterTextBox->SetText(FText::FromName(EmitterBinding->EmitterName))
161 Возвращает FReply::Handled()
```

<a id="sym-380853"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDataInterfaceEmitterBindingCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FNiagaraDataInterfaceEmitterBindingCustomization>()
```

<a id="sym-380854"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.h, строка 25 · prototype

```
void FNiagaraDataInterfaceEmitterBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0381.md#sym-380845)

<a id="sym-380855"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.h, строка 27 · function

```
void FNiagaraDataInterfaceEmitterBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-380856"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::IsEmitterNameVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.h, строка 31 · prototype

```
EVisibility FNiagaraDataInterfaceEmitterBindingCustomization::IsEmitterNameVisible() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380846)

<a id="sym-380857"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_GetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.h, строка 32 · prototype

```
FText FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_GetText() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380847)

<a id="sym-380858"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_SetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.h, строка 33 · prototype

```
void FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_SetText(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0381.md#sym-380848)

<a id="sym-380859"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_GetSuggestions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.h, строка 34 · prototype

```
void FNiagaraDataInterfaceEmitterBindingCustomization::EmitterName_GetSuggestions(const FString & CurrText,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0381.md#sym-380849)

<a id="sym-380860"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::GetEmitterBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.h, строка 36 · prototype

```
FNiagaraDataInterfaceEmitterBinding * FNiagaraDataInterfaceEmitterBindingCustomization::GetEmitterBinding() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380850)

<a id="sym-380861"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::IsResetToDefaultsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.h, строка 37 · prototype

```
EVisibility FNiagaraDataInterfaceEmitterBindingCustomization::IsResetToDefaultsVisible() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380851)

<a id="sym-380862"></a>

## FNiagaraDataInterfaceEmitterBindingCustomization::OnResetToDefaultsClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceEmitterBindingCustomization.h, строка 38 · prototype

```
FReply FNiagaraDataInterfaceEmitterBindingCustomization::OnResetToDefaultsClicked()
```

[Разбор связанной реализации](symbols-0381.md#sym-380852)

<a id="sym-380863"></a>

## INiagaraDataInterfaceSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDataInterfaceSimCacheVisualizer.cpp, строка 8 · function

```
TSharedPtr<SWidget> INiagaraDataInterfaceSimCacheVisualizer::CreateWidgetFor(const UObject *,TSharedPtr<FNiagaraSimCacheViewModel>)
```

AST · строки 8–11

```
10 Возвращает SNullWidget::NullWidget
```

<a id="sym-380864"></a>

## NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 37 · function

```
NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::SLATE_BEGIN_ARGS(SDebuggerSuggestionTextBox)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-380865"></a>

## NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 38 · function

```
NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,PropertyHandle)
```

Границы Ctags · строки 38–80

```
45 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
46 Записывает в Debugger значение NiagaraEditorModule.GetDebugger()
47 Если ( Debugger )
49   Вызывает Debugger->GetOnSimpleClientInfoChanged().AddSP(this, &SDebuggerSuggestionTextBox::OnSimpleClientInfoChanged)
52 Записывает в PropertyHandle значение InArgs._PropertyHandle
53 Записывает в ObjectClass значение InArgs._ObjectClass
54 Записывает в WeakHUDSettings значение InArgs._WeakHUDSettings
56 Если (UNiagaraDebugHUDSettings* HUDSettings = WeakHUDSettings.Get())
58   Вызывает HUDSettings->OnChangedDelegate.AddSP(this, &SDebuggerSuggestionTextBox::OnHUDSettingsChanged)
61 Объявляет — FText CurrentValue;
62 Вызывает PropertyHandle->GetValueAsFormattedText(CurrentValue)
63 Записывает в Textbox значение SNew(SEditableTextBox) .Padding(0) .Style(FNiagaraEditorStyle::Get(), "NiagaraEditor.Debugger.SuggestionDropdownInput") .MinDesiredWidth(20) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .Text(CurrentValue) .OnTextCommitted(this, &SDebuggerSuggestionTextBox::OnDebuggerTextCommitted)
72 Вызывает SComboButton::Construct( SComboButton::FArguments() .OnGetMenuContent(this, &SDebuggerSuggestionTextBox::GetDebuggerSuggestions) .ButtonContent() [ Textbox.ToSharedRef() ] )
```

<a id="sym-380866"></a>

## NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::OnDebuggerTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 82 · function

```
void NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::OnDebuggerTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 82–88

```
84 Если (PropertyHandle)
86   Вызывает PropertyHandle->SetValueFromFormattedString(NewText.ToString())
```

<a id="sym-380867"></a>

## NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::SelectDropdownValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 90 · function

```
void NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::SelectDropdownValue(FString NewValue)
```

AST · строки 90–96

```
92 Если (Textbox)
94   Вызывает Textbox->SetText(FText::FromString(NewValue))
```

<a id="sym-380868"></a>

## NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::GetDebuggerSuggestions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 98 · function

```
TSharedRef<SWidget> NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::GetDebuggerSuggestions()
```

AST · строки 98–133

```
100 Объявляет — FMenuBuilder MenuBuilder( true, NULL );
102 Если (!Debugger.IsValid() || !ObjectClass)
104   Возвращает MenuBuilder.MakeWidget()
107 Объявляет — const FNiagaraSimpleClientInfo& SimpleClientInfo = Debugger->GetSimpleClientInfo();
108 Объявляет — TArray<FString> Options;
109 Если (ObjectClass == UNiagaraSystem::StaticClass())
111   Записывает в Options значение SimpleClientInfo.Systems
113 Иначе
113   Если (ObjectClass == UNiagaraEmitter::StaticClass())
115     Записывает в Options значение SimpleClientInfo.Emitters
117   Иначе
117     Если (ObjectClass == AActor::StaticClass())
119       Записывает в Options значение SimpleClientInfo.Actors
121     Иначе
121       Если (ObjectClass == UNiagaraComponent::StaticClass())
123         Записывает в Options значение SimpleClientInfo.Components
125 Вызывает Options.Sort()
127 Перебор — for (const FString& Option : Options)
129   Объявляет — FUIAction MenuAction(FExecuteAction::CreateSP(this, &SDebuggerSuggestionTextBox::SelectDropdownValue, Option));
130   Вызывает MenuBuilder.AddMenuEntry(FText::FromString(Option), FText(), FSlateIcon(), MenuAction)
132 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-380869"></a>

## NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::OnHUDSettingsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 135 · function

```
void NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::OnHUDSettingsChanged()
```

AST · строки 135–140

```
137 Объявляет — FText CurrentValue;
138 Вызывает PropertyHandle->GetValueAsFormattedText(CurrentValue)
139 Вызывает Textbox->SetText(CurrentValue)
```

<a id="sym-380870"></a>

## NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::OnSimpleClientInfoChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 142 · function

```
void NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::OnSimpleClientInfoChanged(const FNiagaraSimpleClientInfo & ClientInfo)
```

Выполняет присваивание bWaitingUpdate из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в bWaitingUpdate значение false
```

<a id="sym-380871"></a>

## NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 147 · function

```
void NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 147–160

```
149 Вызывает SComboButton::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
151 Если (Debugger)
153   Объявляет — const bool bHasFocus = FSlateApplication::Get().HasFocusedDescendants(SharedThis(this));
154   Если (bHasFocus && !bWaitingUpdate)
156     Записывает в bWaitingUpdate значение true
157     Вызывает Debugger->RequestUpdatedClientInfo()
```

<a id="sym-380872"></a>

## FNiagaraDebugHUDVariableCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 174 · function

```
void FNiagaraDebugHUDVariableCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST с фрагментами · строки 174–205

```
176 Записывает в EnabledPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraDebugHUDVariable, bEnabled))
177 Записывает в NamePropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraDebugHUDVariable, Name))
178 Операция — check(EnabledPropertyHandle.IsValid() && NamePropertyHandle.IsValid()) HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FNiagaraDebugHUDVariableCustomization::IsEnabled) .OnCheckStateChanged(this, &FNiagaraDebugHUDVariableCustomization::SetEnabled) ] + SHorizontalBox::Slot() [ SNew(SEditableTextBox) .IsEnabled(this, &FNiagaraDebugHUDVariableCustomization::IsTextEditable) .Text(this, &FNiagaraDebugHUDVariableCustomization::GetText) .OnTextCommitted(this, &FNiagaraDebugHUDVariableCustomization::SetText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-380873"></a>

## FNiagaraDebugHUDVariableCustomization::IsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 207 · function

```
ECheckBoxState FNiagaraDebugHUDVariableCustomization::IsEnabled() const
```

AST · строки 207–212

```
209 Объявляет — bool bEnabled = false;
210 Вызывает EnabledPropertyHandle->GetValue(bEnabled)
211 Возвращает bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-380874"></a>

## FNiagaraDebugHUDVariableCustomization::SetEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 214 · function

```
void FNiagaraDebugHUDVariableCustomization::SetEnabled(ECheckBoxState NewState)
```

AST · строки 214–218

```
216 Объявляет — bool bEnabled = NewState == ECheckBoxState::Checked;
217 Вызывает EnabledPropertyHandle->SetValue(bEnabled)
```

<a id="sym-380875"></a>

## FNiagaraDebugHUDVariableCustomization::GetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 220 · function

```
FText FNiagaraDebugHUDVariableCustomization::GetText() const
```

AST · строки 220–225

```
222 Объявляет — FString Text;
223 Вызывает NamePropertyHandle->GetValue(Text)
224 Возвращает FText::FromString(Text)
```

<a id="sym-380876"></a>

## FNiagaraDebugHUDVariableCustomization::SetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 227 · function

```
void FNiagaraDebugHUDVariableCustomization::SetText(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 227–230

```
229 Вызывает NamePropertyHandle->SetValue(NewText.ToString())
```

<a id="sym-380877"></a>

## FNiagaraDebugHUDVariableCustomization::IsTextEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 232 · function

```
bool FNiagaraDebugHUDVariableCustomization::IsTextEditable() const
```

AST · строки 232–237

```
234 Объявляет — bool bEnabled = false;
235 Вызывает EnabledPropertyHandle->GetValue(bEnabled)
236 Возвращает bEnabled
```

<a id="sym-380878"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::FNiagaraDebugHUDSettingsDetailsCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 239 · function

```
FNiagaraDebugHUDSettingsDetailsCustomization::FNiagaraDebugHUDSettingsDetailsCustomization(UNiagaraDebugHUDSettings * InSettings)
```

AST · строки 239–242

```
240 Инициализирует — : WeakSettings(InSettings)
241 Пустое тело функции.
```

<a id="sym-380879"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 244 · function

```
void FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 244–278

```
247 Объявляет — IDetailCategoryBuilder& OverviewCategory = DetailBuilder.EditCategory("Debug Overview");
249 Объявляет — TArray<TSharedRef<IPropertyHandle>> PropertyHandles;
250 Вызывает OverviewCategory.GetDefaultProperties(PropertyHandles)
251 Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : PropertyHandles)
253   Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FNiagaraDebugHUDSettingsData, bShowRegisteredComponents))
255     Вызывает OverviewCategory.AddProperty(PropertyHandle).IsEnabled( TAttribute<bool>::CreateLambda([&]() -> bool { const UNiagaraDebugHUDSettings* Settings = WeakSettings.Get(); return Settings->Data.bOverviewEnabled && Settings->Data.OverviewMode == ENiagaraDebugHUDOverviewMode::Overview; }) )
259   Иначе
261     Вызывает OverviewCategory.AddProperty(PropertyHandle).IsEnabled( TAttribute<bool>::CreateLambda([&]() -> bool { return WeakSettings.Get()->Data.bOverviewEnabled; }) )
270 Объявляет — IDetailCategoryBuilder& FilterCategory = DetailBuilder.EditCategory("Debug Filter");
272 Вызывает FilterCategory.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FNiagaraDebugHUDSettingsData, bFiltersEnabled), FNiagaraDebugHUDSettingsData::StaticStruct()))
273 Вызывает MakeCustomAssetSearch(DetailBuilder, FilterCategory, DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FNiagaraDebugHUDSettingsData, SystemFilter), FNiagaraDebugHUDSettingsData::StaticStruct()), UNiagaraSystem::StaticClass(), [&]() -> bool& { return WeakSettings.Get()->Data.bSystemFilterEnabled; }, [&]() -> bool { return WeakSettings.Get()->Data.bFiltersEnabled; })
274 Вызывает MakeCustomAssetSearch(DetailBuilder, FilterCategory, DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FNiagaraDebugHUDSettingsData, EmitterFilter), FNiagaraDebugHUDSettingsData::StaticStruct()), UNiagaraEmitter::StaticClass(), [&]() -> bool& { return WeakSettings.Get()->Data.bEmitterFilterEnabled; }, [&]() -> bool { return WeakSettings.Get()->Data.bFiltersEnabled; })
275 Вызывает MakeCustomAssetSearch(DetailBuilder, FilterCategory, DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FNiagaraDebugHUDSettingsData, ActorFilter), FNiagaraDebugHUDSettingsData::StaticStruct()), AActor::StaticClass(), [&]() -> bool& { return WeakSettings.Get()->Data.bActorFilterEnabled; }, [&]() -> bool { return WeakSettings.Get()->Data.bFiltersEnabled; })
276 Вызывает MakeCustomAssetSearch(DetailBuilder, FilterCategory, DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FNiagaraDebugHUDSettingsData, ComponentFilter), FNiagaraDebugHUDSettingsData::StaticStruct()), UNiagaraComponent::StaticClass(), [&]() -> bool& { return WeakSettings.Get()->Data.bComponentFilterEnabled; }, [&]() -> bool { return WeakSettings.Get()->Data.bFiltersEnabled; })
```

<a id="sym-380880"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 256 · function

```
bool FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80102()
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — [&]
256 Объявляет — const UNiagaraDebugHUDSettings* Settings = WeakSettings.Get();
256 Возвращает Settings->Data.bOverviewEnabled && Settings->Data.OverviewMode == ENiagaraDebugHUDOverviewMode::Overview
```

<a id="sym-380881"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 262 · function

```
bool FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80202()
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [&]
262 Возвращает WeakSettings.Get()->Data.bOverviewEnabled
```

<a id="sym-380882"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 273 · function

```
bool & FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-380882)

<a id="sym-380883"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 273 · function

```
bool FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80402()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-380883)

<a id="sym-380884"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 274 · function

```
bool & FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80502()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-380884)

<a id="sym-380885"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 274 · function

```
bool FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80602()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-380885)

<a id="sym-380886"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 275 · function

```
bool & FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80702()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-380886)

<a id="sym-380887"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 275 · function

```
bool FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80802()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-380887)

<a id="sym-380888"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 276 · function

```
bool & FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80902()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-380888)

<a id="sym-380889"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 276 · function

```
bool FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails::__anon2913e5d80a02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-380889)

<a id="sym-380890"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 280 · function

```
void FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & DetailCategory,TSharedRef<IPropertyHandle> PropertyHandle,UClass * ObjRefClass,TFunction<bool & ()> GetEditBool,TFunction<bool ()> GetVisibleBool,bool bShowInlineCheckbox)
```

AST · строки 280–324

```
282 Если ( !PropertyHandle->IsValidHandle() || (ObjRefClass == nullptr) )
284   Завершает вызов без значения
287 Вызывает DetailBuilder.HideProperty(PropertyHandle)
289 Операция — DetailCategory.AddCustomRow(PropertyHandle->GetPropertyDisplayName()) .Visibility(TAttribute<EVisibility>::CreateLambda([GetVisibleBool]() -> EVisibility { return GetVisibleBool() ? EVisibility::Visible : EVisibility::Collapsed; })) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Visibility(bShowInlineCheckbox ? EVisibility::Visible : EVisibility::Collapsed) .IsChecked_Lambda([GetEditBool]() -> ECheckBoxState { return GetEditBool() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) .OnCheckStateChanged_Lambda([this, GetEditBool](ECheckBoxState NewState) { GetEditBool() = NewState == ECheckBoxState::Checked; WeakSettings.Get()->NotifyPropertyChanged(); }) ] + SHorizontalBox::Slot() [ SNew(SHorizontalBox) .IsEnabled_Lambda([=]() { return GetEditBool(); }) + SHorizontalBox::Slot() [ PropertyHandle->CreatePropertyNameWidget() ] ] ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled_Lambda([=]() { return GetEditBool(); }) + SHorizontalBox::Slot() [ SNew(NiagaraDebugHUDSettingsDetailsCustomizationInternal::SDebuggerSuggestionTextBox) .PropertyHandle(PropertyHandle) .ObjectClass(ObjRefClass) .WeakHUDSettings(WeakSettings) ] ]
```

<a id="sym-380891"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch::__anon2913e5d80b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 290 · function

```
EVisibility FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch::__anon2913e5d80b02()
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [GetVisibleBool]
290 Возвращает GetVisibleBool() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-380892"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch::__anon2913e5d80c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 299 · function

```
ECheckBoxState FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch::__anon2913e5d80c02()
```

Лямбда AST · строки 299–299

```
299 Захват лямбды — [GetEditBool]
299 Возвращает GetEditBool() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-380893"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch::__anon2913e5d80d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 300 · function

```
FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch::__anon2913e5d80d02(ECheckBoxState NewState)
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [this, GetEditBool]
300 Записывает в GetEditBool() значение NewState == ECheckBoxState::Checked
300 Вызывает WeakSettings.Get()->NotifyPropertyChanged()
```

<a id="sym-380894"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch::__anon2913e5d80e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 305 · function

```
FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch::__anon2913e5d80e02()
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [=]
305 Возвращает GetEditBool()
```

<a id="sym-380895"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch::__anon2913e5d80f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.cpp, строка 315 · function

```
FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch::__anon2913e5d80f02()
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — [=]
315 Возвращает GetEditBool()
```

<a id="sym-380896"></a>

## FNiagaraDebugHUDVariableCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 27 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraDebugHUDVariableCustomization::MakeInstance()
```

AST · строки 27–30

```
29 Возвращает MakeShared<FNiagaraDebugHUDVariableCustomization>()
```

<a id="sym-380897"></a>

## FNiagaraDebugHUDVariableCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 32 · prototype

```
void FNiagaraDebugHUDVariableCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0381.md#sym-380872)

<a id="sym-380898"></a>

## FNiagaraDebugHUDVariableCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 34 · function

```
void FNiagaraDebugHUDVariableCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-380899"></a>

## FNiagaraDebugHUDVariableCustomization::IsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 38 · prototype

```
ECheckBoxState FNiagaraDebugHUDVariableCustomization::IsEnabled() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380873)

<a id="sym-380900"></a>

## FNiagaraDebugHUDVariableCustomization::SetEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 39 · prototype

```
void FNiagaraDebugHUDVariableCustomization::SetEnabled(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0381.md#sym-380874)

<a id="sym-380901"></a>

## FNiagaraDebugHUDVariableCustomization::GetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 41 · prototype

```
FText FNiagaraDebugHUDVariableCustomization::GetText() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380875)

<a id="sym-380902"></a>

## FNiagaraDebugHUDVariableCustomization::SetText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 42 · prototype

```
void FNiagaraDebugHUDVariableCustomization::SetText(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0381.md#sym-380876)

<a id="sym-380903"></a>

## FNiagaraDebugHUDVariableCustomization::IsTextEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 43 · prototype

```
bool FNiagaraDebugHUDVariableCustomization::IsTextEditable() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380877)

<a id="sym-380904"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::FNiagaraDebugHUDSettingsDetailsCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 54 · prototype

```
FNiagaraDebugHUDSettingsDetailsCustomization::FNiagaraDebugHUDSettingsDetailsCustomization(UNiagaraDebugHUDSettings * InSettings)
```

[Разбор связанной реализации](symbols-0381.md#sym-380878)

<a id="sym-380905"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 56 · function

```
TSharedRef<IDetailCustomization> FNiagaraDebugHUDSettingsDetailsCustomization::MakeInstance(UNiagaraDebugHUDSettings * Settings)
```

AST · строки 56–59

```
58 Возвращает MakeShared<FNiagaraDebugHUDSettingsDetailsCustomization>(Settings)
```

<a id="sym-380906"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 62 · prototype

```
void FNiagaraDebugHUDSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380879)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-380907"></a>

## FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraDebugHUDCustomization.h, строка 66 · prototype

```
void FNiagaraDebugHUDSettingsDetailsCustomization::MakeCustomAssetSearch(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & DetailCategory,TSharedRef<IPropertyHandle> PropertyHandle,UClass * ObjRefClass,TFunction<bool & ()> GetEditBool,TFunction<bool ()> GetVisibleBool,bool bShowInlineCheckbox=true)
```

[Разбор связанной реализации](symbols-0381.md#sym-380890)

<a id="sym-380908"></a>

## FNiagaraEditorPreviewActorCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEditorPreviewActorCustomization.cpp, строка 8 · function

```
TSharedRef<IDetailCustomization> FNiagaraEditorPreviewActorCustomization::MakeInstance()
```

AST · строки 8–11

```
10 Возвращает MakeShared<FNiagaraEditorPreviewActorCustomization>()
```

<a id="sym-380909"></a>

## FNiagaraEditorPreviewActorCustomization::GetCustomizationTypeName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEditorPreviewActorCustomization.cpp, строка 13 · function

```
FName FNiagaraEditorPreviewActorCustomization::GetCustomizationTypeName()
```

AST · строки 13–16

```
15 Возвращает ANiagaraEditorPreviewActor::StaticClass()->GetFName()
```

<a id="sym-380910"></a>

## FNiagaraEditorPreviewActorCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEditorPreviewActorCustomization.cpp, строка 18 · function

```
void FNiagaraEditorPreviewActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 18–38

```
20 Объявляет — const TArray<FName> CategoryOrder = { FName("ActorMotion"), FName("Niagara"), FName("NiagaraComponent_Parameters"), FName("Niagara Utilities"), };
28 Объявляет — TArray<FName> CategoryNames;
29 Вызывает DetailLayout.GetCategoryNames(CategoryNames)
31 Перебор — for (FName CategoryName : CategoryNames)
33   Если (!CategoryOrder.Contains(CategoryName))
35     Вызывает DetailLayout.HideCategory(CategoryName)
```

<a id="sym-380911"></a>

## FNiagaraEditorPreviewActorCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEditorPreviewActorCustomization.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraEditorPreviewActorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380908)

<a id="sym-380912"></a>

## FNiagaraEditorPreviewActorCustomization::GetCustomizationTypeName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEditorPreviewActorCustomization.h, строка 13 · prototype

```
FName FNiagaraEditorPreviewActorCustomization::GetCustomizationTypeName()
```

[Разбор связанной реализации](symbols-0381.md#sym-380909)

<a id="sym-380913"></a>

## FNiagaraEditorPreviewActorCustomization::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEditorPreviewActorCustomization.h, строка 15 · prototype

```
void FNiagaraEditorPreviewActorCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0381.md#sym-380910)

<a id="sym-380914"></a>

## FNiagaraEventScriptPropertiesCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 24 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraEventScriptPropertiesCustomization::MakeInstance(TWeakObjectPtr<UNiagaraSystem> InSystem,FVersionedNiagaraEmitterWeakPtr InEmitter)
```

AST · строки 24–27

```
26 Возвращает MakeShareable(new FNiagaraEventScriptPropertiesCustomization(InSystem, InEmitter))
```

<a id="sym-380915"></a>

## FNiagaraEventScriptPropertiesCustomization::FNiagaraEventScriptPropertiesCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 29 · function

```
FNiagaraEventScriptPropertiesCustomization::FNiagaraEventScriptPropertiesCustomization(TWeakObjectPtr<UNiagaraSystem> InSystem,FVersionedNiagaraEmitterWeakPtr InEmitter)
```

AST · строки 29–33

```
30 Инициализирует — : System(InSystem), Emitter(InEmitter)
32 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-380916"></a>

## FNiagaraEventScriptPropertiesCustomization::~FNiagaraEventScriptPropertiesCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 35 · function

```
FNiagaraEventScriptPropertiesCustomization::~FNiagaraEventScriptPropertiesCustomization()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-380917"></a>

## FNiagaraEventScriptPropertiesCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 40 · function

```
void FNiagaraEventScriptPropertiesCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 40–50

```
42 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
46 Операция — HeaderRow.ValueContent() [ StructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-380918"></a>

## FNiagaraEventScriptPropertiesCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 52 · function

```
void FNiagaraEventScriptPropertiesCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 52–207

```
54 Записывает в HandleSrcID значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraEventScriptProperties, SourceEmitterID))
55 Записывает в HandleEventName значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraEventScriptProperties, SourceEventName))
56 Записывает в HandleSpawnNumber значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraEventScriptProperties, SpawnNumber))
57 Записывает в HandleExecutionMode значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraEventScriptProperties, ExecutionMode))
58 Записывает в HandleMaxEvents значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraEventScriptProperties, MaxEventsPerFrame))
59 Записывает в HandleUseRandomSpawnNumber значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraEventScriptProperties, bRandomSpawnNumber))
60 Записывает в HandleMinSpawnNumber значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraEventScriptProperties, MinSpawnNumber))
61 Записывает в HandleUpdateInitialValues значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNiagaraEventScriptProperties, UpdateAttributeInitialValues))
63 Вызывает ResolveEmitterName()
67 Объявляет — FText EventSrcTxt = LOCTEXT("EventSource", "Source");
68 Объявляет — FDetailWidgetRow& Row = ChildBuilder.AddCustomRow(EventSrcTxt);
69 Объявляет — FText TooltipText = LOCTEXT("ChooseProvider", "Choose the source emitter and event.");
71 Объявляет — TAttribute<FText> ErrorTextAttribute(this, &FNiagaraEventScriptPropertiesCustomization::GetErrorText);
72 Объявляет — TAttribute<FText> ErrorTextTooltipAttribute(this, &FNiagaraEventScriptPropertiesCustomization::GetErrorTextTooltip);
73 Объявляет — TSharedRef<SWidget> ErrorWidget = FNiagaraEditorUtilities::CreateInlineErrorText(ErrorTextAttribute, ErrorTextTooltipAttribute).ToSharedRef();
74 Объявляет — TAttribute<EVisibility> VisAttribute(this, &FNiagaraEventScriptPropertiesCustomization::GetErrorVisibility);
75 Вызывает ComputeErrorVisibility()
76 Вызывает ErrorWidget->SetVisibility(VisAttribute)
78 Операция — Row.NameWidget [ SNew(STextBlock) .Text(EventSrcTxt) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(TooltipText) ]
85 Операция — Row.ValueWidget .MaxDesiredWidth(0.0f) .MinDesiredWidth(250.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ErrorWidget ] + SHorizontalBox::Slot() [ SNew(SComboButton) .OnGetMenuContent(this, &FNiagaraEventScriptPropertiesCustomization::OnGetMenuContent) .ContentPadding(1) .ToolTipText(TooltipText) .ButtonContent() [ SNew(STextBlock) .Text(this, &FNiagaraEventScriptPropertiesCustomization::OnGetButtonText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(TooltipText) ] ] ]
114 Объявляет — FText EventSrcTxt = LOCTEXT("ExecutionMode", "ExecutionMode");
115 Объявляет — FDetailWidgetRow& ExecRow = ChildBuilder.AddCustomRow(EventSrcTxt);
116 Операция — ExecRow.NameWidget [ HandleExecutionMode->CreatePropertyNameWidget() ]
120 Операция — ExecRow.ValueWidget [ HandleExecutionMode->CreatePropertyValueWidget() ]
128 Объявляет — IDetailPropertyRow& MaxRow = ChildBuilder.AddProperty(HandleMaxEvents.ToSharedRef());
133 Объявляет — FText EventSrcTxt = LOCTEXT("SpawnNumber", "SpawnNumber");
134 Объявляет — FDetailWidgetRow& SpawnRow = ChildBuilder.AddCustomRow(EventSrcTxt);
135 Объявляет — TSharedRef<SWidget> SpawnNumberValueWidget = HandleSpawnNumber->CreatePropertyValueWidget();
136 Объявляет — TAttribute<bool> EnabledAttribute(this, &FNiagaraEventScriptPropertiesCustomization::GetSpawnNumberEnabled);
137 Вызывает SpawnRow.IsEnabled(EnabledAttribute)
139 Операция — SpawnRow.NameWidget [ HandleSpawnNumber->CreatePropertyNameWidget() ]
143 Операция — SpawnRow.ValueWidget [ SpawnRow.ValueWidget.Widget = SpawnNumberValueWidget ]
151 Объявляет — FText EventSrcTxt = LOCTEXT("MinimumSpawnNumber", "Minimum SpawnNumber");
152 Объявляет — FDetailWidgetRow& SpawnRow = ChildBuilder.AddCustomRow(EventSrcTxt);
153 Объявляет — TSharedRef<SWidget> MinSpawnNumberValueWidget = HandleMinSpawnNumber->CreatePropertyValueWidget();
154 Объявляет — TAttribute<bool> EnabledAttribute(this, &FNiagaraEventScriptPropertiesCustomization::GetUseRandomSpawnNumber);
155 Вызывает SpawnRow.IsEnabled(EnabledAttribute)
156 Объявляет — TAttribute<EVisibility> VisibilityAttribute(this, &FNiagaraEventScriptPropertiesCustomization::GetMinSpawnNumberVisible);
157 Вызывает SpawnRow.Visibility(VisibilityAttribute)
159 Операция — SpawnRow.NameWidget [ HandleMinSpawnNumber->CreatePropertyNameWidget() ]
163 Операция — SpawnRow.ValueWidget [ SpawnRow.ValueWidget.Widget = MinSpawnNumberValueWidget ]
171 Объявляет — FText SrcTxt = LOCTEXT("RandomSpawnNumber", "Random SpawnNumber");
172 Объявляет — FDetailWidgetRow& SpawnRow = ChildBuilder.AddCustomRow(SrcTxt);
173 Объявляет — TSharedRef<SWidget> SpawnValueWidget = HandleUseRandomSpawnNumber->CreatePropertyValueWidget();
174 Объявляет — TAttribute<bool> EnabledAttribute(this, &FNiagaraEventScriptPropertiesCustomization::GetSpawnNumberEnabled);
175 Вызывает SpawnRow.IsEnabled(EnabledAttribute)
177 Операция — SpawnRow.NameWidget [ HandleUseRandomSpawnNumber->CreatePropertyNameWidget() ]
181 Операция — SpawnRow.ValueWidget [ SpawnRow.ValueWidget.Widget = SpawnValueWidget ]
189 Объявляет — FText SrcTxt = LOCTEXT("UpdateAttributeInitialValues", "Update Initial Values");
190 Объявляет — FDetailWidgetRow& InitialValuseRow = ChildBuilder.AddCustomRow(SrcTxt);
191 Объявляет — TSharedRef<SWidget> InitialValuseWidget = HandleUpdateInitialValues->CreatePropertyValueWidget();
192 Объявляет — TAttribute<bool> EnabledAttribute(this, &FNiagaraEventScriptPropertiesCustomization::GetUpdateInitialValuesEnabled);
193 Вызывает InitialValuseRow.IsEnabled(EnabledAttribute)
195 Объявляет — FSimpleDelegate OnUpdateInitialValuesChangedDelegate = FSimpleDelegate::CreateSP(this, &FNiagaraEventScriptPropertiesCustomization::OnUpdateInitialValuesChanged);
196 Вызывает HandleUpdateInitialValues->SetOnPropertyValueChanged(OnUpdateInitialValuesChangedDelegate)
198 Операция — InitialValuseRow.NameWidget [ HandleUpdateInitialValues->CreatePropertyNameWidget() ]
202 Операция — InitialValuseRow.ValueWidget [ InitialValuseRow.ValueWidget.Widget = InitialValuseWidget ]
```

<a id="sym-380919"></a>

## FNiagaraEventScriptPropertiesCustomization::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 209 · function

```
void FNiagaraEventScriptPropertiesCustomization::PostUndo(bool bSuccess)
```

AST · строки 209–213

```
211 Вызывает ResolveEmitterName()
212 Вызывает ComputeErrorVisibility()
```

<a id="sym-380920"></a>

## FNiagaraEventScriptPropertiesCustomization::GetErrorVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 215 · function

```
EVisibility FNiagaraEventScriptPropertiesCustomization::GetErrorVisibility() const
```

AST · строки 215–218

```
217 Возвращает CachedVisibility
```

<a id="sym-380921"></a>

## FNiagaraEventScriptPropertiesCustomization::ComputeErrorVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 220 · function

```
void FNiagaraEventScriptPropertiesCustomization::ComputeErrorVisibility()
```

AST · строки 220–270

```
222 Объявляет — FString EventSrcIdStr;
223 Вызывает HandleSrcID->GetValueAsFormattedString(EventSrcIdStr)
224 Объявляет — FString EventValueStr;
225 Вызывает HandleEventName->GetValue(EventValueStr)
227 Записывает в CachedVisibility значение EVisibility::Collapsed
229 Объявляет — FGuid Id;
230 Если (FGuid::Parse(EventSrcIdStr, Id))
232   Если (Id == FGuid() || EventValueStr.IsEmpty())
234     Записывает в CachedVisibility значение EVisibility::Collapsed
235     Завершает вызов без значения
238   Перебор — for (const FNiagaraEmitterHandle& Handle : System->GetEmitterHandles())
240     Объявляет — FGuid HandleGuid = Handle.GetId();
241     Объявляет — bool bIsMatch = false;
242     Если (HandleGuid == Id)
244       Записывает в bIsMatch значение true
247     Если (Emitter.ResolveWeakPtr() == Handle.GetInstance())
249       Вызывает HandleGuid.Invalidate()
252     Если (HandleGuid.IsValid() == false && HandleGuid == Id)
254       Записывает в bIsMatch значение true
257     Если (bIsMatch)
259       Объявляет — TArray<FName> EventNames = GetEventNames(Handle.GetInstance());
260       Если (EventNames.Contains(*EventValueStr))
262         Завершает вызов без значения
268 Записывает в CachedVisibility значение EVisibility::Visible
```

<a id="sym-380922"></a>

## FNiagaraEventScriptPropertiesCustomization::GetErrorText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 272 · function

```
FText FNiagaraEventScriptPropertiesCustomization::GetErrorText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает FText()
```

<a id="sym-380923"></a>

## FNiagaraEventScriptPropertiesCustomization::GetErrorTextTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 277 · function

```
FText FNiagaraEventScriptPropertiesCustomization::GetErrorTextTooltip() const
```

AST · строки 277–282

```
279 Объявляет — FString EventValueStr;
280 Вызывает HandleEventName->GetValue(EventValueStr)
281 Возвращает FText::Format(LOCTEXT("ErrorTextTooltip", "Either Emitter \"{0}\" does not exist or it doesn't generate the named event \"{1}\"!"), FText::FromName(CachedEmitterName), FText::FromString(EventValueStr))
```

<a id="sym-380924"></a>

## FNiagaraEventScriptPropertiesCustomization::GetSpawnNumberEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 284 · function

```
bool FNiagaraEventScriptPropertiesCustomization::GetSpawnNumberEnabled() const
```

AST · строки 284–292

```
286 Объявляет — uint8 Value = 255;
287 Если (HandleExecutionMode->GetValue(Value) && Value == (uint8)EScriptExecutionMode::SpawnedParticles)
289   Возвращает true
291 Возвращает false
```

<a id="sym-380925"></a>

## FNiagaraEventScriptPropertiesCustomization::GetUseRandomSpawnNumber

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 294 · function

```
bool FNiagaraEventScriptPropertiesCustomization::GetUseRandomSpawnNumber() const
```

AST · строки 294–303

```
296 Объявляет — bool bRandom = false;
297 Если (GetSpawnNumberEnabled() && HandleUseRandomSpawnNumber->GetValue(bRandom))
299   Возвращает bRandom
302 Возвращает false
```

<a id="sym-380926"></a>

## FNiagaraEventScriptPropertiesCustomization::GetMinSpawnNumberVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 305 · function

```
EVisibility FNiagaraEventScriptPropertiesCustomization::GetMinSpawnNumberVisible() const
```

AST · строки 305–308

```
307 Возвращает GetUseRandomSpawnNumber() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-380927"></a>

## FNiagaraEventScriptPropertiesCustomization::GetUpdateInitialValuesEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 310 · function

```
bool FNiagaraEventScriptPropertiesCustomization::GetUpdateInitialValuesEnabled() const
```

AST · строки 310–318

```
312 Объявляет — uint8 Value = 255;
313 Если (HandleExecutionMode->GetValue(Value) && Value == (uint8)EScriptExecutionMode::SpawnedParticles)
315   Возвращает true
317 Возвращает false
```

<a id="sym-380928"></a>

## FNiagaraEventScriptPropertiesCustomization::OnUpdateInitialValuesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 320 · function

```
void FNiagaraEventScriptPropertiesCustomization::OnUpdateInitialValuesChanged()
```

AST · строки 320–323

```
322 Вызывает UNiagaraSystem::RequestCompileForEmitter(Emitter.ResolveWeakPtr())
```

<a id="sym-380929"></a>

## FNiagaraEventScriptPropertiesCustomization::ResolveEmitterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 325 · function

```
void FNiagaraEventScriptPropertiesCustomization::ResolveEmitterName()
```

AST · строки 325–357

```
327 Объявляет — FString EventSrcIdStr;
328 Вызывает HandleSrcID->GetValueAsFormattedString(EventSrcIdStr)
329 Объявляет — FGuid Id;
330 Записывает в CachedEmitterName значение NAME_None
331 Если (FGuid::Parse(EventSrcIdStr, Id))
333   Перебор — for (const FNiagaraEmitterHandle& Handle : System->GetEmitterHandles())
335     Объявляет — FGuid HandleGuid = Handle.GetId();
336     Объявляет — FName HandleName = Handle.GetName();
338     Если (HandleGuid.IsValid() && HandleGuid == Id)
340       Записывает в CachedEmitterName значение HandleName
341       Завершает вызов без значения
345     Если (Emitter.ResolveWeakPtr() == Handle.GetInstance())
347       Вызывает HandleGuid.Invalidate()
350     Если (HandleGuid.IsValid() == false && HandleGuid == Id)
352       Записывает в CachedEmitterName значение HandleName
353       Завершает вызов без значения
```

<a id="sym-380930"></a>

## FNiagaraEventScriptPropertiesCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 359 · function

```
TSharedRef<SWidget> FNiagaraEventScriptPropertiesCustomization::OnGetMenuContent() const
```

AST · строки 359–377

```
361 Объявляет — FGraphActionMenuBuilder MenuBuilder;
363 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) [ SNew(SGraphActionMenu) .OnActionSelected(const_cast<FNiagaraEventScriptPropertiesCustomization*>(this), &FNiagaraEventScriptPropertiesCustomization::OnActionSelected) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(const_cast<FNiagaraEventScriptPropertiesCustomization*>(this), &FNiagaraEventScriptPropertiesCustomization::OnCreateWidgetForAction)) .OnCollectAllActions(const_cast<FNiagaraEventScriptPropertiesCustomization*>(this), &FNiagaraEventScriptPropertiesCustomization::CollectAllActions) .AutoExpandActionMenu(false) .ShowFilterTextBox(true) ] ]
```

<a id="sym-380931"></a>

## FNiagaraEventScriptPropertiesCustomization::GetEventNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 379 · function

```
TArray<FName> FNiagaraEventScriptPropertiesCustomization::GetEventNames(const FVersionedNiagaraEmitter & InEmitter) const
```

AST · строки 379–401

```
381 Объявляет — TArray<FName> EventNames;
382 Объявляет — TArray<UNiagaraScript*> Scripts;
383 Вызывает InEmitter.GetEmitterData()->GetScripts(Scripts)
385 Перебор — for (UNiagaraScript* Script : Scripts)
387   Если (!Script->IsReadyToRun(ENiagaraSimTarget::CPUSim))
389     Переходит к следующей итерации — continue;
392   Перебор — for (FNiagaraDataSetProperties& Props : Script->GetVMExecutableData().WriteDataSets)
394     Если (Props.ID.Name.IsValid())
396       Вызывает EventNames.AddUnique(Props.ID.Name)
400 Возвращает EventNames
```

<a id="sym-380932"></a>

## FNiagaraEventScriptPropertiesCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 403 · function

```
void FNiagaraEventScriptPropertiesCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 403–434

```
405 Перебор — for (const FNiagaraEmitterHandle& Handle : System->GetEmitterHandles())
407   Объявляет — FGuid HandleGuid = Handle.GetId();
408   Объявляет — FName EmitterName = Handle.GetName();
411   Если (Emitter.ResolveWeakPtr() == Handle.GetInstance())
413     Вызывает HandleGuid.Invalidate()
416   Объявляет — TArray<FName> EventNames = GetEventNames(Handle.GetInstance());
418   Перебор — for (FName EventName : EventNames)
420     Объявляет — FText CategoryName = FText::FromString(FName::NameToDisplayString(EmitterName.ToString(), false));
421     Объявляет — FString DisplayNameString = FName::NameToDisplayString(EventName.ToString(), false);
422     Объявляет — const FText NameText = FText::FromString(DisplayNameString);
423     Объявляет — const FText TooltipDesc = FText::Format(LOCTEXT("SetFunctionPopupTooltip", "Handle the event named \"{0}\" from Emitter \"{1}\""), FText::FromString(DisplayNameString), CategoryName);
424     Объявляет — TSharedPtr<FNiagaraStackAssetAction_EventSource> NewNodeAction(new FNiagaraStackAssetAction_EventSource(EmitterName, EventName, NAME_None, HandleGuid, CategoryName, NameText, TooltipDesc, 0, FText()));
426     Вызывает OutAllActions.AddAction(NewNodeAction)
430 Объявляет — const FText DoNothingText = LOCTEXT("RevertFunctionPopupTooltip", "Do not handle incoming events");
431 Объявляет — TSharedPtr<FNiagaraStackAssetAction_EventSource> DoNothingAction(new FNiagaraStackAssetAction_EventSource(NAME_None, NAME_None, NAME_None, FGuid(), FText(), DoNothingText, DoNothingText, 0, FText()));
433 Вызывает OutAllActions.AddAction(DoNothingAction)
```

<a id="sym-380933"></a>

## FNiagaraEventScriptPropertiesCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 436 · function

```
TSharedRef<SWidget> FNiagaraEventScriptPropertiesCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

AST · строки 436–446

```
438 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(InCreateData->Action->GetMenuDescription()) .ToolTipText(InCreateData->Action->GetTooltipDescription()) ]
```

<a id="sym-380934"></a>

## FNiagaraEventScriptPropertiesCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 449 · function

```
void FNiagaraEventScriptPropertiesCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 449–465

```
451 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
453   Цикл — for (int32 ActionIndex = 0; ActionIndex < SelectedActions.Num(); ActionIndex++)
455     Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedActions[ActionIndex];
457     Если (CurrentAction.IsValid())
459       Вызывает FSlateApplication::Get().DismissAllMenus()
460       Объявляет — FNiagaraStackAssetAction_EventSource* EventSourceAction = (FNiagaraStackAssetAction_EventSource*)CurrentAction.Get();
461       Вызывает ChangeEventSource(EventSourceAction->EmitterGuid, EventSourceAction->EmitterName, EventSourceAction->EventName)
```

<a id="sym-380935"></a>

## FNiagaraEventScriptPropertiesCustomization::OnGetButtonText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 467 · function

```
FText FNiagaraEventScriptPropertiesCustomization::OnGetButtonText() const
```

AST · строки 467–472

```
469 Объявляет — FString EventValueStr;
470 Вызывает HandleEventName->GetValue(EventValueStr)
471 Возвращает GetProviderText(CachedEmitterName, *EventValueStr)
```

<a id="sym-380936"></a>

## FNiagaraEventScriptPropertiesCustomization::ChangeEventSource

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 474 · function

```
void FNiagaraEventScriptPropertiesCustomization::ChangeEventSource(FGuid InEmitterGuid,FName InEmitterName,FName InEventName)
```

AST · строки 474–481

```
476 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeEventSource", " Change Event Source to \"{0}\" Event: \"{1}\""), FText::FromName(InEmitterName), FText::FromName(InEventName)));
477 Вызывает HandleSrcID->SetValueFromFormattedString(InEmitterGuid.ToString())
478 Вызывает HandleEventName->SetValueFromFormattedString(InEventName.ToString())
479 Записывает в CachedEmitterName значение InEmitterName
480 Вызывает ComputeErrorVisibility()
```

<a id="sym-380937"></a>

## FNiagaraEventScriptPropertiesCustomization::GetProviderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraEventScriptPropertiesCustomization.cpp, строка 483 · function

```
FText FNiagaraEventScriptPropertiesCustomization::GetProviderText(const FName & InEmitterName,const FName & InEventName) const
```

AST · строки 483–493

```
485 Если (InEmitterName == NAME_None || InEventName == NAME_None)
487   Возвращает LOCTEXT("NotRespondingToEvents", "Event source unassigned")
489 Иначе
491   Возвращает FText::Format(LOCTEXT("Provider_Text", "Emitter: \"{0}\" Event: \"{1}\""), FText::FromName(InEmitterName), FText::FromName(InEventName))
```

<a id="sym-380938"></a>

## FNiagaraFunctionCallNodeDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 25 · function

```
TSharedRef<IDetailCustomization> FNiagaraFunctionCallNodeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FNiagaraFunctionCallNodeDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MakeShareable(new FNiagaraFunctionCallNodeDetails)
```

<a id="sym-380939"></a>

## FNiagaraFunctionCallNodeDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 30 · function

```
void FNiagaraFunctionCallNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 30–171

```
32 Объявляет — static const FName SwitchCategoryName = TEXT("Propagated Static Switch Values");
33 Объявляет — static const FName VersionCategoryName = TEXT("Version Details");
34 Объявляет — static const FName FunctionCategoryName = TEXT("Function");
35 Объявляет — const UEdGraphSchema_Niagara* NiagaraSchema = GetDefault<UEdGraphSchema_Niagara>();
38 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
39 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
40 Если (ObjectsCustomized.Num() != 1 || !ObjectsCustomized[0]->IsA<UNiagaraNodeFunctionCall>())
42   Завершает вызов без значения
45 Записывает в Node значение CastChecked<UNiagaraNodeFunctionCall>(ObjectsCustomized[0].Get())
46 Объявляет — FPinCollectorArray InputPins;
47 Вызывает Node->GetInputPins(InputPins)
48 Объявляет — bool IsDIFunction = Node->FunctionScript == nullptr && InputPins.Num() > 0 && UNiagaraDataInterface::IsDataInterfaceType(NiagaraSchema->PinToTypeDefinition(InputPins[0]));
49 Объявляет — bool bIsCustomHlslNode = Node->IsA(UNiagaraNodeCustomHlsl::StaticClass());
50 Если (IsDIFunction || bIsCustomHlslNode)
52   Вызывает DetailBuilder.EditCategory(FunctionCategoryName).SetCategoryVisibility(false)
53   Вызывает DetailBuilder.EditCategory(VersionCategoryName).SetCategoryVisibility(false)
54   Вызывает DetailBuilder.EditCategory(SwitchCategoryName).SetCategoryVisibility(false)
57 Объявляет — UNiagaraGraph* CalledGraph = Node->GetCalledGraph();
58 Если (!CalledGraph)
60   Завершает вызов без значения
63 Если (Node->FunctionScript->IsVersioningEnabled())
65   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(VersionCategoryName);
66   Объявляет — FDetailWidgetRow& Row = CategoryBuilder.AddCustomRow(LOCTEXT("NiagaraFunctionVersionCategoryFilterText", "Version Details"));
67   Операция — Row.NameContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(LOCTEXT("NiagaraFunctionVersionPropertyName", "Script Version")) ] ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FNiagaraFunctionCallNodeDetails::OnGetVersionMenuContent) .ContentPadding(2) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this]() { FVersionedNiagaraScriptData* ScriptData = Node->GetScriptData(); return FText::Format(FText::FromString("{0}.{1}"), ScriptData->Version.MajorVersion, ScriptData->Version.MinorVersion); }) ] ]
97 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(SwitchCategoryName);
98 Перебор — for (const FNiagaraVariable& SwitchInput : CalledGraph->FindStaticSwitchInputs())
100   Объявляет — FDetailWidgetRow& Row = CategoryBuilder.AddCustomRow(LOCTEXT("NiagaraFunctionPropagatedValuesFilterText", "Propagated Static Switch Values"));
102   Операция — Row .NameContent() [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Text(FText::FromName(SwitchInput.GetName())) ] ] .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 2.0f)) [ SNew(SCheckBox) .IsChecked_Lambda([SwitchInput, this]() { return Node->FindPropagatedVariable(SwitchInput) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([SwitchInput, this](const ECheckBoxState NewState) { if (NewState == ECheckBoxState::Unchecked) { Node->RemovePropagatedVariable(SwitchInput); } else if (NewState == ECheckBoxState::Checked) { if (!Node->FindPropagatedVariable(SwitchInput)) { Node->PropagatedStaticSwitchParameters.Emplace(SwitchInput); } CopyMetadataFromCalledGraph(SwitchInput); } Node->RefreshFromExternalChanges(); Node->GetGraph()->NotifyGraphChanged(); }) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SEditableTextBox) .ToolTipText(LOCTEXT("NiagaraOverridePropagatedValueName_TooltipText", "When set, the name of the propagated switch value is changed to a different value.")) .HintText(LOCTEXT("NiagaraOverridePropagatedValueName_HintText", "Override name")) .IsEnabled_Lambda([SwitchInput, this]() { return Node->FindPropagatedVariable(SwitchInput) != nullptr; }) .OnTextCommitted_Lambda([SwitchInput, this](const FText& NewText, ETextCommit::Type CommitType) { FNiagaraPropagatedVariable* Propagated = Node->FindPropagatedVariable(SwitchInput); if (Propagated) { FNiagaraVariable OldVar = Propagated->ToVariable(); Propagated->PropagatedName = NewText.ToString(); CopyMetadataForNameOverride(OldVar, Propagated->ToVariable()); } }) .Text_Lambda([SwitchInput, this]() { FNiagaraPropagatedVariable* Propagated = Node->FindPropagatedVariable(SwitchInput); if (Propagated) { return FText::FromString(Propagated->PropagatedName); } return FText(); }) ] ]
```

<a id="sym-380940"></a>

## FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 87 · function

```
FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50102()
```

Лямбда AST · строки 87–90

```
86 Захват лямбды — [this]
88 Объявляет — FVersionedNiagaraScriptData* ScriptData = Node->GetScriptData();
89 Возвращает FText::Format(FText::FromString("{0}.{1}"), ScriptData->Version.MajorVersion, ScriptData->Version.MinorVersion)
```

<a id="sym-380941"></a>

## FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 121 · function

```
FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50202()
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [SwitchInput, this]
122 Возвращает Node->FindPropagatedVariable(SwitchInput) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-380942"></a>

## FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 125 · function

```
FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50302(const ECheckBoxState NewState)
```

Лямбда AST · строки 125–140

```
124 Захват лямбды — [SwitchInput, this]
126 Если (NewState == ECheckBoxState::Unchecked)
128   Вызывает Node->RemovePropagatedVariable(SwitchInput)
130 Иначе
130   Если (NewState == ECheckBoxState::Checked)
132     Если (!Node->FindPropagatedVariable(SwitchInput))
134       Вызывает Node->PropagatedStaticSwitchParameters.Emplace(SwitchInput)
136     Вызывает CopyMetadataFromCalledGraph(SwitchInput)
138 Вызывает Node->RefreshFromExternalChanges()
139 Вызывает Node->GetGraph()->NotifyGraphChanged()
```

<a id="sym-380943"></a>

## FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 148 · function

```
FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50402()
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [SwitchInput, this]
148 Возвращает Node->FindPropagatedVariable(SwitchInput) != nullptr
```

<a id="sym-380944"></a>

## FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 150 · function

```
FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50502(const FText& NewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 150–158

```
149 Захват лямбды — [SwitchInput, this]
151 Объявляет — FNiagaraPropagatedVariable* Propagated = Node->FindPropagatedVariable(SwitchInput);
152 Если (Propagated)
154   Объявляет — FNiagaraVariable OldVar = Propagated->ToVariable();
155   Записывает в Propagated->PropagatedName значение NewText.ToString()
156   Вызывает CopyMetadataForNameOverride(OldVar, Propagated->ToVariable())
```

<a id="sym-380945"></a>

## FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 160 · function

```
FNiagaraFunctionCallNodeDetails::CustomizeDetails::__anonb0a3d0c50602()
```

Лямбда AST · строки 160–167

```
159 Захват лямбды — [SwitchInput, this]
161 Объявляет — FNiagaraPropagatedVariable* Propagated = Node->FindPropagatedVariable(SwitchInput);
162 Если (Propagated)
164   Возвращает FText::FromString(Propagated->PropagatedName)
166 Возвращает FText()
```

<a id="sym-380946"></a>

## FNiagaraFunctionCallNodeDetails::CopyMetadataFromCalledGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 173 · function

```
void FNiagaraFunctionCallNodeDetails::CopyMetadataFromCalledGraph(FNiagaraVariable FromVariable)
```

AST · строки 173–191

```
175 Объявляет — UNiagaraGraph* NodeGraph = GetNodeGraph();
176 Объявляет — UNiagaraGraph* CalledGraph = GetCalledGraph();
177 Если (!NodeGraph || !CalledGraph)
179   Завершает вызов без значения
181 Если (NodeGraph->GetMetaData(FromVariable).IsSet())
183   Завершает вызов без значения
185 Объявляет — TOptional<FNiagaraVariableMetaData> OriginalData = CalledGraph->GetMetaData(FromVariable);
186 Если (OriginalData.IsSet())
188   Вызывает NodeGraph->SetMetaData(FromVariable, OriginalData.GetValue())
189   Вызывает NodeGraph->NotifyGraphChanged()
```

<a id="sym-380947"></a>

## FNiagaraFunctionCallNodeDetails::CopyMetadataForNameOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 193 · function

```
void FNiagaraFunctionCallNodeDetails::CopyMetadataForNameOverride(FNiagaraVariable FromVariable,FNiagaraVariable ToVariable)
```

AST · строки 193–210

```
195 Объявляет — UNiagaraGraph* NodeGraph = GetNodeGraph();
196 Если (!NodeGraph)
198   Завершает вызов без значения
200 Если (NodeGraph->GetMetaData(ToVariable).IsSet())
202   Завершает вызов без значения
204 Объявляет — TOptional<FNiagaraVariableMetaData> OriginalData = NodeGraph->GetMetaData(FromVariable);
205 Если (OriginalData.IsSet())
207   Вызывает NodeGraph->SetMetaData(ToVariable, OriginalData.GetValue())
208   Вызывает NodeGraph->NotifyGraphChanged()
```

<a id="sym-380948"></a>

## FNiagaraFunctionCallNodeDetails::OnGetVersionMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 212 · function

```
TSharedRef<SWidget> FNiagaraFunctionCallNodeDetails::OnGetVersionMenuContent()
```

AST · строки 212–239

```
214 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
215 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
217 Объявляет — TArray<FNiagaraAssetVersion> AssetVersions = Node->FunctionScript->GetAllAvailableVersions();
218 Перебор — for (FNiagaraAssetVersion& Version : AssetVersions)
220   Если (!Version.bIsVisibleInVersionSelector)
222     Переходит к следующей итерации — continue;
224   Объявляет — FVersionedNiagaraScriptData* ScriptData = Node->FunctionScript->GetScriptData(Version.VersionGuid);
226   Объявляет — FText Tooltip = LOCTEXT("NiagaraFunctionCallNodeSelectVersion", "Select this script version to use by the function call node");
227   Если (!ScriptData->VersionChangeDescription.IsEmpty())
229     Записывает в Tooltip значение FText::Format(LOCTEXT("NiagaraSelectVersionChangelist_Tooltip", "Select this script version to use by the function call node. Change description for this version:\n{0}"), ScriptData->VersionChangeDescription)
231   Объявляет — FUIAction UIAction(FExecuteAction::CreateSP(this, &FNiagaraFunctionCallNodeDetails::SwitchToVersion, Version), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNiagaraFunctionCallNodeDetails::IsVersionSelected, Version));
234   Объявляет — TAttribute<FText> Label = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraFunctionCallNodeDetails::GetVersionMenuLabel, Version));
235   Вызывает MenuBuilder.AddMenuEntry(Label, Tooltip, FSlateIcon(), UIAction, NAME_None, EUserInterfaceActionType::RadioButton)
238 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-380949"></a>

## FNiagaraFunctionCallNodeDetails::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 241 · function

```
void FNiagaraFunctionCallNodeDetails::SwitchToVersion(FNiagaraAssetVersion Version)
```

AST · строки 241–258

```
243 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("NiagaraChangeVersion_Transaction", "Changing script version"));
244 Объявляет — FNiagaraScriptVersionUpgradeContext UpgradeContext = FNiagaraScriptVersionUpgradeContext();
246 Записывает в UpgradeContext.bSkipPythonScript значение true
247 Вызывает Node->ChangeScriptVersion(Version.VersionGuid, UpgradeContext)
248 Вызывает Node->RefreshFromExternalChanges()
251 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
252 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Type"), TEXT("FunctionNode")))
253 Если (NiagaraAnalytics::IsPluginAsset(Node->FunctionScript))
255   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("AssetName"), Node->FunctionScript->GetPackage()->GetName()))
257 Вызывает NiagaraAnalytics::RecordEvent(TEXT("Versioning.ScriptVersionChanged"), Attributes)
```

<a id="sym-380950"></a>

## FNiagaraFunctionCallNodeDetails::IsVersionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 260 · function

```
bool FNiagaraFunctionCallNodeDetails::IsVersionSelected(FNiagaraAssetVersion Version) const
```

AST · строки 260–263

```
262 Возвращает Node->SelectedScriptVersion == Version.VersionGuid || (!Node->SelectedScriptVersion.IsValid() && Version == Node->FunctionScript->GetExposedVersion())
```

<a id="sym-380951"></a>

## FNiagaraFunctionCallNodeDetails::GetVersionMenuLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 265 · function

```
FText FNiagaraFunctionCallNodeDetails::GetVersionMenuLabel(FNiagaraAssetVersion Version) const
```

AST · строки 265–269

```
267 Объявляет — bool bIsExposed = Version == Node->FunctionScript->GetExposedVersion();
268 Возвращает FText::Format(FText::FromString("{0}.{1} {2}"), Version.MajorVersion, Version.MinorVersion, bIsExposed ? LOCTEXT("NiagaraExposedVersionHint", "(exposed)") : FText())
```

<a id="sym-380952"></a>

## FNiagaraFunctionCallNodeDetails::GetNodeGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 271 · function

```
UNiagaraGraph * FNiagaraFunctionCallNodeDetails::GetNodeGraph()
```

AST · строки 271–278

```
273 Если (!Node.IsValid())
275   Возвращает nullptr
277 Возвращает Node->GetNiagaraGraph()
```

<a id="sym-380953"></a>

## FNiagaraFunctionCallNodeDetails::GetCalledGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.cpp, строка 280 · function

```
UNiagaraGraph * FNiagaraFunctionCallNodeDetails::GetCalledGraph()
```

AST · строки 280–287

```
282 Если (!Node.IsValid())
284   Возвращает nullptr
286 Возвращает Node->GetCalledGraph()
```

<a id="sym-380954"></a>

## FNiagaraFunctionCallNodeDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraFunctionCallNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0381.md#sym-380938)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-380955"></a>

## FNiagaraFunctionCallNodeDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.h, строка 19 · prototype

```
void FNiagaraFunctionCallNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0381.md#sym-380939)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-380956"></a>

## FNiagaraFunctionCallNodeDetails::CopyMetadataFromCalledGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.h, строка 24 · prototype

```
void FNiagaraFunctionCallNodeDetails::CopyMetadataFromCalledGraph(FNiagaraVariable FromVariable)
```

[Разбор связанной реализации](symbols-0381.md#sym-380946)

<a id="sym-380957"></a>

## FNiagaraFunctionCallNodeDetails::CopyMetadataForNameOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.h, строка 25 · prototype

```
void FNiagaraFunctionCallNodeDetails::CopyMetadataForNameOverride(FNiagaraVariable FromVariable,FNiagaraVariable ToVariable)
```

[Разбор связанной реализации](symbols-0381.md#sym-380947)

<a id="sym-380958"></a>

## FNiagaraFunctionCallNodeDetails::OnGetVersionMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.h, строка 27 · prototype

```
TSharedRef<SWidget> FNiagaraFunctionCallNodeDetails::OnGetVersionMenuContent()
```

[Разбор связанной реализации](symbols-0381.md#sym-380948)

<a id="sym-380959"></a>

## FNiagaraFunctionCallNodeDetails::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.h, строка 28 · prototype

```
void FNiagaraFunctionCallNodeDetails::SwitchToVersion(FNiagaraAssetVersion Version)
```

[Разбор связанной реализации](symbols-0381.md#sym-380949)

<a id="sym-380960"></a>

## FNiagaraFunctionCallNodeDetails::IsVersionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.h, строка 29 · prototype

```
bool FNiagaraFunctionCallNodeDetails::IsVersionSelected(FNiagaraAssetVersion Version) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380950)

<a id="sym-380961"></a>

## FNiagaraFunctionCallNodeDetails::GetVersionMenuLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.h, строка 30 · prototype

```
FText FNiagaraFunctionCallNodeDetails::GetVersionMenuLabel(FNiagaraAssetVersion Version) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380951)

<a id="sym-380962"></a>

## FNiagaraFunctionCallNodeDetails::GetNodeGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.h, строка 32 · prototype

```
UNiagaraGraph * FNiagaraFunctionCallNodeDetails::GetNodeGraph()
```

[Разбор связанной реализации](symbols-0381.md#sym-380952)

<a id="sym-380963"></a>

## FNiagaraFunctionCallNodeDetails::GetCalledGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraFunctionCallNodeDetails.h, строка 33 · prototype

```
UNiagaraGraph * FNiagaraFunctionCallNodeDetails::GetCalledGraph()
```

[Разбор связанной реализации](symbols-0381.md#sym-380953)

<a id="sym-380964"></a>

## SNiagaraOutlinerTreeItem::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 49 · function

```
SNiagaraOutlinerTreeItem::SLATE_BEGIN_ARGS(SNiagaraOutlinerTreeItem)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-380965"></a>

## SNiagaraOutlinerTreeItem::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 63 · function

```
void SNiagaraOutlinerTreeItem::Construct(const FArguments & InArgs)
```

AST · строки 63–72

```
65 Записывает в Item значение InArgs._Item
66 Записывает в HighlightText значение InArgs._HighlightText
67 Записывает в Owner значение InArgs._Owner
69 Записывает в Item->Widget значение SharedThis(this)
71 Вызывает RefreshContent()
```

<a id="sym-380966"></a>

## SNiagaraOutlinerTreeItem::RefreshContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 75 · function

```
void SNiagaraOutlinerTreeItem::RefreshContent()
```

AST · строки 75–119

```
77 Если (!Item->bVisible && Item->GetType() != ENiagaraOutlinerTreeItemType::World)
79   Операция — ChildSlot .Padding(0.0f) [ SNullWidget::NullWidget ]
84   Завершает вызов без значения
87 Объявляет — TSharedRef<SWidget> ItemHeaderWidget = Item->GetHeaderWidget();
88 Операция — ChildSlot .Padding(2, 2.0f, 2.0f, 2.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(6.0, 3.0f, 6.0f, 3.0f)) .ToolTipText(this, &SNiagaraOutlinerTreeItem::HandleBorderToolTipText) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SNiagaraOutlinerTreeItem::HandleNameText) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .HighlightText(Owner->GetSearchText()) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ ItemHeaderWidget ] ] ] ]
```

<a id="sym-380967"></a>

## SNiagaraOutlinerTreeItem::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 121 · function

```
FReply SNiagaraOutlinerTreeItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 121–133

```
123 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
125   Вызывает Owner->ToggleItemExpansion(Item)
127   Возвращает FReply::Unhandled()
129 Иначе
131   Возвращает FReply::Unhandled()
```

<a id="sym-380968"></a>

## SNiagaraOutlinerTreeItem::HandleNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 136 · function

```
FText SNiagaraOutlinerTreeItem::HandleNameText() const
```

Возвращает результат Item->GetShortNameText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает Item->GetShortNameText()
```

<a id="sym-380969"></a>

## SNiagaraOutlinerTreeItem::HandleBorderToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 142 · function

```
FText SNiagaraOutlinerTreeItem::HandleBorderToolTipText() const
```

Возвращает результат Item->GetFullNameText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Item->GetFullNameText()
```

<a id="sym-380970"></a>

## SNiagaraOutlinerTree::OutlinerItemToStringDebug

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 157 · function

```
FString SNiagaraOutlinerTree::OutlinerItemToStringDebug(TSharedRef<FNiagaraOutlinerTreeItem> Item)
```

AST · строки 157–171

```
159 Объявляет — FString Ret;
161 Выбор ветви — switch(Item->GetType())
163   Ветка ENiagaraOutlinerTreeItemType::World
163     Обновляет Ret операцией += с TEXT("World: ")
163     Выходит из ближайшего цикла или switch — break;
164   Ветка ENiagaraOutlinerTreeItemType::System
164     Обновляет Ret операцией += с TEXT("System: ")
164     Выходит из ближайшего цикла или switch — break;
165   Ветка ENiagaraOutlinerTreeItemType::Component
165     Обновляет Ret операцией += с TEXT("Component: ")
165     Выходит из ближайшего цикла или switch — break;
166   Ветка ENiagaraOutlinerTreeItemType::Emitter
166     Обновляет Ret операцией += с TEXT("Emitter: ")
166     Выходит из ближайшего цикла или switch — break;
169 Обновляет Ret операцией += с Item->GetFullName()
170 Возвращает Ret
```

<a id="sym-380971"></a>

## SNiagaraOutlinerTree::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 174 · function

```
void SNiagaraOutlinerTree::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraDebugger> InDebugger)
```

AST · строки 174–256

```
176 Записывает в Debugger значение InDebugger
178 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
180   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
182   Объявляет — FDetailsViewArgs ViewArgs;
183   Записывает в ViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
184   Записывает в ViewArgs.bAllowSearch значение false
185   Записывает в ViewArgs.bHideSelectionTip значение true
186   Записывает в SelectedItemDetails значение PropertyEditorModule.CreateStructureDetailView( ViewArgs, FStructureDetailsViewArgs(), nullptr)
191   Вызывает Outliner->OnChangedDelegate.AddSP(this, &SNiagaraOutlinerTree::RequestRefresh)
193   Записывает в TreeView значение SNew(STreeView<TSharedRef<FNiagaraOutlinerTreeItem>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&RootEntries) .OnGenerateRow(this, &SNiagaraOutlinerTree::OnGenerateRow) .OnGetChildren(this, &SNiagaraOutlinerTree::OnGetChildren) .OnExpansionChanged(this, &SNiagaraOutlinerTree::HandleExpansionChanged) .OnSelectionChanged(this, &SNiagaraOutlinerTree::HandleSelectionChanged) .OnItemToString_Debug(this, &SNiagaraOutlinerTree::OutlinerItemToStringDebug)
202   Операция — ChildSlot [ SNew(SSplitter) + SSplitter::Slot() .SizeRule(SSplitter::ESizeRule::FractionOfParent) .Value(0.65) [ SNew(SBox) .Padding(2.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // Search box allows for filtering SAssignNew(SearchBox, SSearchBox) .OnTextChanged_Lambda([this](const FText& InText) { SearchText = InText; RefreshTree(); }) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, TreeView.ToSharedRef()) [ TreeView.ToSharedRef() ] ] ] ] ] + SSplitter::Slot() .SizeRule(SSplitter::ESizeRule::FractionOfParent) .Value(0.35) [ SNew(SBox) .Padding(2.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SelectedItemDetails->GetWidget().ToSharedRef()//TODO: Maybe shunt this out into the main outliner details somehow? ] ] ] ]
251   Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox)
252   Вызывает FSlateApplication::Get().SetUserFocus(0, SearchBox)
254   Вызывает RefreshTree()
```

<a id="sym-380972"></a>

## SNiagaraOutlinerTree::Construct::__anon4df8cc420102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 221 · function

```
SNiagaraOutlinerTree::Construct::__anon4df8cc420102(const FText& InText)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this]
221 Записывает в SearchText значение InText
221 Вызывает RefreshTree()
```

<a id="sym-380973"></a>

## SNiagaraOutlinerTree::ToggleItemExpansion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 258 · function

```
void SNiagaraOutlinerTree::ToggleItemExpansion(TSharedPtr<FNiagaraOutlinerTreeItem> & Item)
```

AST · строки 258–261

```
260 Вызывает TreeView->SetItemExpansion(Item.ToSharedRef(), Item->Expansion != ENiagaraOutlinerSystemExpansionState::Expanded)
```

<a id="sym-380974"></a>

## SNiagaraOutlinerTree::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 263 · function

```
void SNiagaraOutlinerTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 263–272

```
265 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
267 Если (bNeedsRefresh)
269   Записывает в bNeedsRefresh значение false
270   Вызывает RefreshTree()
```

<a id="sym-380975"></a>

## SNiagaraOutlinerTree::OnGenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 274 · function

```
TSharedRef<ITableRow> SNiagaraOutlinerTree::OnGenerateRow(TSharedRef<FNiagaraOutlinerTreeItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 274–294

```
276 Объявляет — static const char* ItemStyles[] = { "NiagaraEditor.Outliner.WorldItem", "NiagaraEditor.Outliner.SystemItem", "NiagaraEditor.Outliner.ComponentItem", "NiagaraEditor.Outliner.EmitterItem", };
284 Объявляет — ENiagaraOutlinerTreeItemType StyleType = InItem->GetType();
286 Возвращает SNew(STableRow<TSharedRef<FNiagaraOutlinerTreeItem>>, InOwnerTable) .Style(FNiagaraEditorStyle::Get(), ItemStyles[(int32)StyleType]) [ SNew(SNiagaraOutlinerTreeItem) .Item(InItem) .HighlightText(SearchText) .Owner(SharedThis(this)) ]
```

<a id="sym-380976"></a>

## SNiagaraOutlinerTree::OnGetChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 296 · function

```
void SNiagaraOutlinerTree::OnGetChildren(TSharedRef<FNiagaraOutlinerTreeItem> InItem,TArray<TSharedRef<FNiagaraOutlinerTreeItem>> & OutChildren)
```

AST · строки 296–305

```
298 Перебор — for(const TSharedRef<FNiagaraOutlinerTreeItem>& ChildItem : InItem->Children)
300   Если (ChildItem->bVisible)
302     Вызывает OutChildren.Add(ChildItem)
```

<a id="sym-380977"></a>

## SNiagaraOutlinerTree::HandleExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 307 · function

```
void SNiagaraOutlinerTree::HandleExpansionChanged(TSharedRef<FNiagaraOutlinerTreeItem> InItem,bool bExpanded)
```

AST · строки 307–310

```
309 Записывает в InItem->Expansion значение bExpanded ? ENiagaraOutlinerSystemExpansionState::Expanded : ENiagaraOutlinerSystemExpansionState::Collapsed
```

<a id="sym-380978"></a>

## SNiagaraOutlinerTree::HandleSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 312 · function

```
void SNiagaraOutlinerTree::HandleSelectionChanged(TSharedPtr<FNiagaraOutlinerTreeItem> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 312–325

```
314 Если (SelectedItemDetails.IsValid())
316   Если (SelectedItem.IsValid())
318     Вызывает SelectedItemDetails->SetStructureData(SelectedItem->GetDetailsViewContent())
320   Иначе
322     Вызывает SelectedItemDetails->SetStructureData(nullptr)
```

<a id="sym-380979"></a>

## SNiagaraOutlinerTree::AddChildItemToEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 328 · function

```
TSharedPtr<FNiagaraOutlinerTreeItem> SNiagaraOutlinerTree::AddChildItemToEntry(TArray<TSharedRef<FNiagaraOutlinerTreeItem>> & ExistingEntries,const TSharedPtr<FNiagaraOutlinerTreeItem> & InItem,FString ChildName,bool DefaultVisibility,ENiagaraOutlinerSystemExpansionState DefaultExpansion)
```

AST · строки 328–364

```
330 Объявляет — TSharedPtr<FNiagaraOutlinerTreeItem> NewTreeEntry;
331 Если (TSharedRef<FNiagaraOutlinerTreeItem>* ExistingTreeEntry = ExistingEntries.FindByPredicate([&](const auto& Existing) { return Existing->Name == ChildName; }))
333   Записывает в NewTreeEntry значение *ExistingTreeEntry
335 Иначе
337   Записывает в NewTreeEntry значение MakeShared<ChildItemType>()
338   Записывает в NewTreeEntry->Name значение ChildName
339   Записывает в NewTreeEntry->Expansion значение DefaultExpansion
340   Записывает в NewTreeEntry->bVisible значение DefaultVisibility
343 Записывает в NewTreeEntry->OwnerTree значение SharedThis(this)
344 Записывает в NewTreeEntry->Parent значение InItem
346 Записывает в NewTreeEntry->bMatchesSearch значение InItem.IsValid() && InItem->bMatchesSearch
347 Если (SearchText.IsEmpty() == false)
349   Обновляет NewTreeEntry->bMatchesSearch операцией |= с NewTreeEntry->GetFullName().Contains(*SearchText.ToString())
352 Вызывает RefreshTree_Helper(NewTreeEntry)
354 Вызывает NewTreeEntry->RefreshWidget()
356 Если (InItem.IsValid())
358   Вызывает InItem->Children.Add(NewTreeEntry.ToSharedRef())
359   Обновляет InItem->bAnyChildrenVisible операцией |= с NewTreeEntry->bVisible
363 Возвращает NewTreeEntry
```

<a id="sym-380980"></a>

## SNiagaraOutlinerTree::AddChildItemToEntry::__anon4df8cc420202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 331 · function

```
SNiagaraOutlinerTree::AddChildItemToEntry::__anon4df8cc420202(const auto& Existing)
```

Лямбда AST · строки 331–331

```
331 Захват лямбды — [&]
331 Возвращает Existing->Name == ChildName
```

<a id="sym-380981"></a>

## SNiagaraOutlinerTree::RefreshTree_Helper

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 366 · function

```
void SNiagaraOutlinerTree::RefreshTree_Helper(const TSharedPtr<FNiagaraOutlinerTreeItem> & InTreeEntry)
```

AST · строки 366–519

```
368 Если (UNiagaraOutliner* Outliner = Debugger->GetOutliner())
370   Если (InTreeEntry.IsValid() == false)
372     Объявляет — TArray<TSharedRef<FNiagaraOutlinerTreeItem>> ExistingItems = MoveTemp(RootEntries);
375     Перебор — for (TPair<FString, FNiagaraOutlinerWorldData>& WorldData : Outliner->Data.WorldData)
377       Объявляет — FString WorldName = WorldData.Key;
378       Объявляет — TSharedPtr<FNiagaraOutlinerTreeItem> NewRootEntry = AddChildItemToEntry<FNiagaraOutlinerTreeWorldItem>(ExistingItems, InTreeEntry, WorldName, true, ENiagaraOutlinerSystemExpansionState::Collapsed);
379       Вызывает RootEntries.Add(NewRootEntry.ToSharedRef())
381       Объявляет — bool bSortDecending = Outliner->ViewSettings.bSortDescending;
382       Объявляет — auto SortWorldsByAverageTime = [bSortDecending](const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B) { check(A->GetType() == ENiagaraOutlinerTreeItemType::World); check(B->GetType() == ENiagaraOutlinerTreeItemType::World); const FNiagaraOutlinerWorldData* AData = (const FNiagaraOutlinerWorldData*)A->GetData(); const FNiagaraOutlinerWorldData* BData = (const FNiagaraOutlinerWorldData*)B->GetData(); if (AData && BData) { return (AData->AveragePerFrameTime.GameThread < BData->AveragePerFrameTime.GameThread) != bSortDecending; } return false; };
394       Объявляет — auto SortWorldsByMaxTime = [bSortDecending](const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B) { check(A->GetType() == ENiagaraOutlinerTreeItemType::World); check(B->GetType() == ENiagaraOutlinerTreeItemType::World); const FNiagaraOutlinerWorldData* AData = (const FNiagaraOutlinerWorldData*)A->GetData(); const FNiagaraOutlinerWorldData* BData = (const FNiagaraOutlinerWorldData*)B->GetData(); if (AData && BData) { return (AData->MaxPerFrameTime.GameThread < BData->MaxPerFrameTime.GameThread) != bSortDecending; } return false; };
406       Объявляет — auto SortWorldsByMatchingFilteredChildren = [bSortDecending](const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B) { check(A->GetType() == ENiagaraOutlinerTreeItemType::World); check(B->GetType() == ENiagaraOutlinerTreeItemType::World); return (A->Children.Num() < B->Children.Num()) != bSortDecending; };
413       Объявляет — TFunction<bool(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)> SortFunc;
414       Выбор ветви — switch (Outliner->ViewSettings.GetSortMode())
416         Ветка ENiagaraOutlinerSortMode::AverageTime
416           Записывает в SortFunc значение SortWorldsByAverageTime
416           Выходит из ближайшего цикла или switch — break;
417         Ветка ENiagaraOutlinerSortMode::MaxTime
417           Записывает в SortFunc значение SortWorldsByMaxTime
417           Выходит из ближайшего цикла или switch — break;
418         Ветка default
418           Записывает в SortFunc значение SortWorldsByMatchingFilteredChildren
418           Выходит из ближайшего цикла или switch — break;
421       Вызывает RootEntries.Sort(SortFunc)
424   Иначе
427     Объявляет — TArray<TSharedRef<FNiagaraOutlinerTreeItem>> ExistingItems = MoveTemp(InTreeEntry->Children);
428     Объявляет — ENiagaraOutlinerTreeItemType Type = InTreeEntry->GetType();
430     Записывает в InTreeEntry->bVisible значение false
431     Записывает в InTreeEntry->bAnyChildrenVisible значение false
432     Объявляет — bool bFiltered = false;
434     Если (Type == ENiagaraOutlinerTreeItemType::World)
437       Если (FNiagaraOutlinerWorldData* WorldData = (FNiagaraOutlinerWorldData*)InTreeEntry->GetData())
439         Перебор — for (TPair<FString, FNiagaraOutlinerSystemData>& SystemData : WorldData->Systems)
441           Объявляет — FString SystemName = SystemData.Key;
442           Вызывает AddChildItemToEntry<FNiagaraOutlinerTreeSystemItem>(ExistingItems, InTreeEntry, SystemName, true, ENiagaraOutlinerSystemExpansionState::Collapsed)
444         Вызывает InTreeEntry->SortChildren()
448       Записывает в bFiltered значение InTreeEntry->bAnyChildrenVisible == false
450     Иначе
450       Если (Type == ENiagaraOutlinerTreeItemType::System)
453         Если (FNiagaraOutlinerSystemData* SystemData = (FNiagaraOutlinerSystemData*)InTreeEntry->GetData())
455           Перебор — for (FNiagaraOutlinerSystemInstanceData& InstData : SystemData->SystemInstances)
457             Объявляет — FString ComponentName = InstData.ComponentName;
458             Вызывает AddChildItemToEntry<FNiagaraOutlinerTreeComponentItem>(ExistingItems, InTreeEntry, ComponentName, true, ENiagaraOutlinerSystemExpansionState::Collapsed)
460           Вызывает InTreeEntry->SortChildren()
464         Записывает в bFiltered значение InTreeEntry->bAnyChildrenVisible == false
466       Иначе
466         Если (Type == ENiagaraOutlinerTreeItemType::Component)
469           Если (FNiagaraOutlinerSystemInstanceData* InstData = (FNiagaraOutlinerSystemInstanceData*)InTreeEntry->GetData())
471             Перебор — for (FNiagaraOutlinerEmitterInstanceData& EmtitterData : InstData->Emitters)
473               Объявляет — FString EmitterName = EmtitterData.EmitterName;
474               Вызывает AddChildItemToEntry<FNiagaraOutlinerTreeEmitterItem>(ExistingItems, InTreeEntry, EmitterName, true, ENiagaraOutlinerSystemExpansionState::Collapsed)
476             Вызывает InTreeEntry->SortChildren()
479             Если ((Outliner->ViewSettings.FilterSettings.bFilterBySystemExecutionState && Outliner->ViewSettings.FilterSettings.SystemExecutionState != InstData->ActualExecutionState) || (Outliner->ViewSettings.FilterSettings.bFilterBySystemCullState && Outliner->ViewSettings.FilterSettings.bSystemCullState != InstData->ScalabilityState.bCulled) )
482               Записывает в bFiltered значение true
486         Иначе
486           Если (Type == ENiagaraOutlinerTreeItemType::Emitter)
489             Если (FNiagaraOutlinerEmitterInstanceData* EmitterData = (FNiagaraOutlinerEmitterInstanceData*)InTreeEntry->GetData())
491               Записывает в bFiltered значение (Outliner->ViewSettings.FilterSettings.bFilterByEmitterExecutionState && Outliner->ViewSettings.FilterSettings.EmitterExecutionState != EmitterData->ExecState) || (Outliner->ViewSettings.FilterSettings.bFilterByEmitterSimTarget && Outliner->ViewSettings.FilterSettings.EmitterSimTarget != EmitterData->SimTarget)
496     Объявляет — bool bIsLeaf = (Type == ENiagaraOutlinerTreeItemType::Emitter);
497     Объявляет — bool bAnyFiltersActive = SearchText.IsEmpty() == false || Outliner->ViewSettings.FilterSettings.AnyActive();
499     Объявляет — bool bVisible = false;
500     Если (bFiltered)
502       Записывает в bVisible значение false
504     Иначе
506       Если (bIsLeaf)
508         Записывает в bVisible значение SearchText.IsEmpty() || InTreeEntry->bMatchesSearch
510       Иначе
512         Записывает в bVisible значение InTreeEntry->bMatchesSearch || (!bAnyFiltersActive || InTreeEntry->bAnyChildrenVisible)
515     Записывает в InTreeEntry->bVisible значение bVisible
516     Вызывает TreeView->SetItemExpansion(InTreeEntry.ToSharedRef(), InTreeEntry->Expansion == ENiagaraOutlinerSystemExpansionState::Expanded)
```

<a id="sym-380982"></a>

## SNiagaraOutlinerTree::RefreshTree_Helper::__anon4df8cc420302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 383 · function

```
SNiagaraOutlinerTree::RefreshTree_Helper::__anon4df8cc420302(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)
```

Лямбда AST · строки 383–393

```
382 Захват лямбды — [bSortDecending]
384 Вызывает check(A->GetType() == ENiagaraOutlinerTreeItemType::World)
385 Вызывает check(B->GetType() == ENiagaraOutlinerTreeItemType::World)
386 Объявляет — const FNiagaraOutlinerWorldData* AData = (const FNiagaraOutlinerWorldData*)A->GetData();
387 Объявляет — const FNiagaraOutlinerWorldData* BData = (const FNiagaraOutlinerWorldData*)B->GetData();
388 Если (AData && BData)
390   Возвращает (AData->AveragePerFrameTime.GameThread < BData->AveragePerFrameTime.GameThread) != bSortDecending
392 Возвращает false
```

<a id="sym-380983"></a>

## SNiagaraOutlinerTree::RefreshTree_Helper::__anon4df8cc420402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 395 · function

```
SNiagaraOutlinerTree::RefreshTree_Helper::__anon4df8cc420402(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)
```

Лямбда AST · строки 395–405

```
394 Захват лямбды — [bSortDecending]
396 Вызывает check(A->GetType() == ENiagaraOutlinerTreeItemType::World)
397 Вызывает check(B->GetType() == ENiagaraOutlinerTreeItemType::World)
398 Объявляет — const FNiagaraOutlinerWorldData* AData = (const FNiagaraOutlinerWorldData*)A->GetData();
399 Объявляет — const FNiagaraOutlinerWorldData* BData = (const FNiagaraOutlinerWorldData*)B->GetData();
400 Если (AData && BData)
402   Возвращает (AData->MaxPerFrameTime.GameThread < BData->MaxPerFrameTime.GameThread) != bSortDecending
404 Возвращает false
```

<a id="sym-380984"></a>

## SNiagaraOutlinerTree::RefreshTree_Helper::__anon4df8cc420502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 407 · function

```
SNiagaraOutlinerTree::RefreshTree_Helper::__anon4df8cc420502(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)
```

Лямбда AST · строки 407–411

```
406 Захват лямбды — [bSortDecending]
408 Вызывает check(A->GetType() == ENiagaraOutlinerTreeItemType::World)
409 Вызывает check(B->GetType() == ENiagaraOutlinerTreeItemType::World)
410 Возвращает (A->Children.Num() < B->Children.Num()) != bSortDecending
```

<a id="sym-380985"></a>

## SNiagaraOutlinerTree::RefreshTree

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 521 · function

```
void SNiagaraOutlinerTree::RefreshTree()
```

AST · строки 521–525

```
523 Вызывает RefreshTree_Helper(nullptr)
524 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-380986"></a>

## SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 532 · function

```
SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_BEGIN_ARGS(SNiagaraOutlinerTreeItemHeaderDataWidget)
```

AST · строки 532–535

```
533 Инициализирует — : _MinDesiredWidth(FOptionalSize())
534 Пустое тело функции.
```

<a id="sym-380987"></a>

## SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 537 · function

```
SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_ARGUMENT(FText,LabelText)
```

Границы Ctags · строки 537–586

```
545 Объявляет — T Data = InArgs._Data;
546 Объявляет — FText ValueText = FText::AsNumber(Data);
547 Объявляет — FText Label = InArgs._LabelText;
549 Объявляет — TSharedRef<SSplitter> HeaderWidget = SNew(SSplitter).PhysicalSplitterHandleSize(1);
551 Если (Label.IsEmpty() == false)
553   Операция — HeaderWidget->AddSlot() .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew(STextBlock) .Text(Label) .ToolTipText(InArgs._ToolTipText) .Justification(ETextJustify::Center) ]
563 Операция — HeaderWidget->AddSlot() .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew(STextBlock) .Text(ValueText) .ToolTipText(InArgs._ToolTipText) .Justification(ETextJustify::Center) ]
572 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(InArgs._MinDesiredWidth) .ToolTipText(InArgs._ToolTipText) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .HAlign(HAlign_Center) [ HeaderWidget ] ] ]
```

<a id="sym-380988"></a>

## SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 592 · function

```
SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_BEGIN_ARGS(SNiagaraOutlinerTreeItemHeaderDataWidget)
```

AST · строки 592–595

```
593 Инициализирует — : _MinDesiredWidth(FOptionalSize())
594 Пустое тело функции.
```

<a id="sym-380989"></a>

## SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 597 · function

```
SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_ARGUMENT(FText,LabelText)
```

Границы Ctags · строки 597–643

```
605 Объявляет — FText Label = InArgs._LabelText;
606 Объявляет — TSharedRef<SSplitter> HeaderWidget = SNew(SSplitter).PhysicalSplitterHandleSize(1);
608 Если (Label.IsEmpty() == false)
610   Операция — HeaderWidget->AddSlot() .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew(STextBlock) .Text(Label) .ToolTipText(InArgs._ToolTipText) .Justification(ETextJustify::Center) ]
620 Операция — HeaderWidget->AddSlot() .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew(STextBlock) .Text(InArgs._Data) .ToolTipText(InArgs._ToolTipText) .Justification(ETextJustify::Center) ]
629 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(InArgs._MinDesiredWidth) .ToolTipText(InArgs._ToolTipText) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .HAlign(HAlign_Center) [ HeaderWidget ] ] ]
```

<a id="sym-380990"></a>

## SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 649 · function

```
SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_BEGIN_ARGS(SNiagaraOutlinerTreeItemHeaderDataWidget)
```

AST · строки 649–652

```
650 Инициализирует — : _MinDesiredWidth(FOptionalSize())
651 Пустое тело функции.
```

<a id="sym-380991"></a>

## SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 654 · function

```
SNiagaraOutlinerTreeItemHeaderDataWidget::SLATE_ARGUMENT(FText,LabelText)
```

Границы Ctags · строки 654–740

```
662 Объявляет — FText Label = InArgs._LabelText;
663 Объявляет — FNiagaraOutlinerTimingData Data = InArgs._Data;
665 Объявляет — float GTVal = Data.GameThread;
666 Объявляет — float RTVal = Data.RenderThread;
668 Если (ViewSettings.TimeUnits == ENiagaraOutlinerTimeUnits::Milliseconds)
670   Обновляет GTVal операцией /= с 1000.0f
671   Обновляет RTVal операцией /= с 1000.0f
673 Иначе
673   Если (ViewSettings.TimeUnits == ENiagaraOutlinerTimeUnits::Seconds)
675     Обновляет GTVal операцией /= с 1000000.0f
676     Обновляет RTVal операцией /= с 1000000.0f
679 Объявляет — FText GameThread = FText::AsNumber(GTVal);
680 Объявляет — FText RenderThread = FText::AsNumber(RTVal);
682 Объявляет — FText TooltipFmt = LOCTEXT("TimingDataTooltipFmt", "{0} ({1})");
683 Объявляет — FText GTTooltip = FText::Format(TooltipFmt, InArgs._ToolTipText, LOCTEXT("TimingDataGameThread","Game Thread"));
684 Объявляет — FText RTTooltip = FText::Format(TooltipFmt, InArgs._ToolTipText, LOCTEXT("TimingDataRenderThread", "Render Thread"));
686 Объявляет — TSharedRef<SSplitter> HeaderWidget = SNew(SSplitter) .PhysicalSplitterHandleSize(2) .Style(FAppStyle::Get(), "SplitterDark");
690 Если (Label.IsEmpty() == false)
692   Операция — HeaderWidget->AddSlot() .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew(STextBlock) .Text(Label) .ToolTipText(InArgs._ToolTipText) .Justification(ETextJustify::Center) ]
702 Операция — HeaderWidget->AddSlot() .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew(SBox) .Padding(FMargin(4, 0, 4, 0)) .MinDesiredWidth(InArgs._MinDesiredWidth) [ SNew(STextBlock) .Text(GameThread) .ToolTipText(GTTooltip) .Justification(ETextJustify::Center) ] ]
716 Операция — HeaderWidget->AddSlot() .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew(SBox) .Padding(FMargin(4, 0, 4, 0)) .MinDesiredWidth(InArgs._MinDesiredWidth) [ SNew(STextBlock) .Text(RenderThread) .ToolTipText(RTTooltip) .Justification(ETextJustify::Center) ] ]
730 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .ToolTipText(InArgs._ToolTipText) .HAlign(HAlign_Center) [ HeaderWidget ] ]
```

<a id="sym-380992"></a>

## FNiagaraOutlinerTreeItem::RefreshWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 744 · function

```
void FNiagaraOutlinerTreeItem::RefreshWidget()
```

AST · строки 744–750

```
746 Если (TSharedPtr<SNiagaraOutlinerTreeItem> PinnedWidget = Widget.Pin())
748   Вызывает PinnedWidget->RefreshContent()
```

<a id="sym-380993"></a>

## FNiagaraOutlinerTreeItem::GetHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 752 · function

```
TSharedRef<SWidget> FNiagaraOutlinerTreeItem::GetHeaderWidget()
```

AST · строки 752–755

```
754 Возвращает SNullWidget::NullWidget
```

<a id="sym-380994"></a>

## FNiagaraOutlinerTreeItem::GetDetailsViewContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 757 · function

```
TSharedPtr<FStructOnScope> & FNiagaraOutlinerTreeItem::GetDetailsViewContent()
```

Границы Ctags · строки 757–796

```
759 Если (DetailsViewData == nullptr)
761   Записывает в DetailsViewData значение MakeShared<FStructOnScope>()
763   Объявляет — const void* Data = GetData();
764   Вызывает check(Data)
766   Объявляет — ENiagaraOutlinerTreeItemType Type = GetType();
767   Выбор ветви — switch (Type)
769     Ветка ENiagaraOutlinerTreeItemType::World
771       Вызывает DetailsViewData->Initialize(FNiagaraOutlinerWorldDataCustomizationWrapper::StaticStruct())
772       Вызывает FNiagaraOutlinerWorldData::StaticStruct()->CopyScriptStruct(DetailsViewData->GetStructMemory(), Data)
774       Выходит из ближайшего цикла или switch — break;
775     Ветка ENiagaraOutlinerTreeItemType::System
777       Вызывает DetailsViewData->Initialize(FNiagaraOutlinerSystemDataCustomizationWrapper::StaticStruct())
778       Вызывает FNiagaraOutlinerSystemData::StaticStruct()->CopyScriptStruct(DetailsViewData->GetStructMemory(), Data)
780       Выходит из ближайшего цикла или switch — break;
781     Ветка ENiagaraOutlinerTreeItemType::Component
783       Вызывает DetailsViewData->Initialize(FNiagaraOutlinerSystemInstanceDataCustomizationWrapper::StaticStruct())
784       Вызывает FNiagaraOutlinerSystemInstanceData::StaticStruct()->CopyScriptStruct(DetailsViewData->GetStructMemory(), Data)
786       Выходит из ближайшего цикла или switch — break;
787     Ветка ENiagaraOutlinerTreeItemType::Emitter
789       Вызывает DetailsViewData->Initialize(FNiagaraOutlinerEmitterInstanceDataCustomizationWrapper::StaticStruct())
790       Вызывает FNiagaraOutlinerEmitterInstanceData::StaticStruct()->CopyScriptStruct(DetailsViewData->GetStructMemory(), Data)
792       Выходит из ближайшего цикла или switch — break;
795 Возвращает DetailsViewData
```

<a id="sym-380995"></a>

## FNiagaraOutlinerTreeWorldItem::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 798 · function

```
void FNiagaraOutlinerTreeWorldItem::SortChildren()
```

AST · строки 798–847

```
800 Если (TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin())
802   Если (UNiagaraOutliner* Outliner = Tree->GetDebugger()->GetOutliner())
804     Объявляет — bool bSortDecending = Outliner->ViewSettings.bSortDescending;
805     Объявляет — auto SortSystemsByAverageTime = [bSortDecending](const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B) { check(A->GetType() == ENiagaraOutlinerTreeItemType::System); check(B->GetType() == ENiagaraOutlinerTreeItemType::System); const FNiagaraOutlinerSystemData* AData = (const FNiagaraOutlinerSystemData*)A->GetData(); const FNiagaraOutlinerSystemData* BData = (const FNiagaraOutlinerSystemData*)B->GetData(); if (AData && BData) { return (AData->AveragePerFrameTime.GameThread < BData->AveragePerFrameTime.GameThread) != bSortDecending; } return false; };
817     Объявляет — auto SortSystemsByMaxTime = [bSortDecending](const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B) { check(A->GetType() == ENiagaraOutlinerTreeItemType::System); check(B->GetType() == ENiagaraOutlinerTreeItemType::System); const FNiagaraOutlinerSystemData* AData = (const FNiagaraOutlinerSystemData*)A->GetData(); const FNiagaraOutlinerSystemData* BData = (const FNiagaraOutlinerSystemData*)B->GetData(); if (AData && BData) { return (AData->MaxPerFrameTime.GameThread < BData->MaxPerFrameTime.GameThread) != bSortDecending; } return false; };
829     Объявляет — auto SortSystemsByMatchingFilteredChildren = [bSortDecending](const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B) { check(A->GetType() == ENiagaraOutlinerTreeItemType::System); check(B->GetType() == ENiagaraOutlinerTreeItemType::System); return (A->Children.Num() < B->Children.Num()) != bSortDecending; };
836     Объявляет — TFunction<bool(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)> SortFunc;
837     Выбор ветви — switch (Outliner->ViewSettings.GetSortMode())
839       Ветка ENiagaraOutlinerSortMode::AverageTime
839         Записывает в SortFunc значение SortSystemsByAverageTime
839         Выходит из ближайшего цикла или switch — break;
840       Ветка ENiagaraOutlinerSortMode::MaxTime
840         Записывает в SortFunc значение SortSystemsByMaxTime
840         Выходит из ближайшего цикла или switch — break;
841       Ветка default
841         Записывает в SortFunc значение SortSystemsByMatchingFilteredChildren
841         Выходит из ближайшего цикла или switch — break;
844     Вызывает Children.Sort(SortFunc)
```

<a id="sym-380996"></a>

## FNiagaraOutlinerTreeWorldItem::SortChildren::__anon4df8cc420602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 806 · function

```
FNiagaraOutlinerTreeWorldItem::SortChildren::__anon4df8cc420602(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)
```

Лямбда AST · строки 806–816

```
805 Захват лямбды — [bSortDecending]
807 Вызывает check(A->GetType() == ENiagaraOutlinerTreeItemType::System)
808 Вызывает check(B->GetType() == ENiagaraOutlinerTreeItemType::System)
809 Объявляет — const FNiagaraOutlinerSystemData* AData = (const FNiagaraOutlinerSystemData*)A->GetData();
810 Объявляет — const FNiagaraOutlinerSystemData* BData = (const FNiagaraOutlinerSystemData*)B->GetData();
811 Если (AData && BData)
813   Возвращает (AData->AveragePerFrameTime.GameThread < BData->AveragePerFrameTime.GameThread) != bSortDecending
815 Возвращает false
```

<a id="sym-380997"></a>

## FNiagaraOutlinerTreeWorldItem::SortChildren::__anon4df8cc420702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 818 · function

```
FNiagaraOutlinerTreeWorldItem::SortChildren::__anon4df8cc420702(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)
```

Лямбда AST · строки 818–828

```
817 Захват лямбды — [bSortDecending]
819 Вызывает check(A->GetType() == ENiagaraOutlinerTreeItemType::System)
820 Вызывает check(B->GetType() == ENiagaraOutlinerTreeItemType::System)
821 Объявляет — const FNiagaraOutlinerSystemData* AData = (const FNiagaraOutlinerSystemData*)A->GetData();
822 Объявляет — const FNiagaraOutlinerSystemData* BData = (const FNiagaraOutlinerSystemData*)B->GetData();
823 Если (AData && BData)
825   Возвращает (AData->MaxPerFrameTime.GameThread < BData->MaxPerFrameTime.GameThread) != bSortDecending
827 Возвращает false
```

<a id="sym-380998"></a>

## FNiagaraOutlinerTreeWorldItem::SortChildren::__anon4df8cc420802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 830 · function

```
FNiagaraOutlinerTreeWorldItem::SortChildren::__anon4df8cc420802(const TSharedRef<FNiagaraOutlinerTreeItem>& A, const TSharedRef<FNiagaraOutlinerTreeItem>& B)
```

Лямбда AST · строки 830–834

```
829 Захват лямбды — [bSortDecending]
831 Вызывает check(A->GetType() == ENiagaraOutlinerTreeItemType::System)
832 Вызывает check(B->GetType() == ENiagaraOutlinerTreeItemType::System)
833 Возвращает (A->Children.Num() < B->Children.Num()) != bSortDecending
```

<a id="sym-380999"></a>

## FNiagaraOutlinerTreeWorldItem::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 849 · function

```
const void * FNiagaraOutlinerTreeWorldItem::GetData() const
```

AST · строки 849–860

```
851 Если (TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin())
853   Если (UNiagaraOutliner* Outliner = Tree->GetDebugger()->GetOutliner())
855     Объявляет — const FString& WorldName = GetFullName();
856     Возвращает Outliner->FindWorldData(WorldName)
859 Возвращает nullptr
```

<a id="sym-381000"></a>

## FNiagaraOutlinerTreeWorldItem::GetHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraOutlinerCustomization.cpp, строка 862 · function

```
TSharedRef<SWidget> FNiagaraOutlinerTreeWorldItem::GetHeaderWidget()
```

AST · строки 862–958

```
864 Если (FNiagaraOutlinerWorldData* Data = (FNiagaraOutlinerWorldData*)GetData())
866   Объявляет — TSharedPtr<SNiagaraOutlinerTree> Tree = OwnerTree.Pin();
867   Вызывает check(Tree.IsValid())
868   Объявляет — TSharedPtr<FNiagaraDebugger>& Debugger = Tree->GetDebugger();
869   Вызывает check(Debugger.IsValid())
870   Объявляет — UNiagaraOutliner* Outliner = Debugger->GetOutliner();
871   Вызывает check(Outliner)
873   Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
875   Если (Outliner->ViewSettings.ViewMode == ENiagaraOutlinerViewModes::State)
878     Объявляет — int32 NumMatchingInstances = 0;
879     Перебор — for (const TSharedRef<FNiagaraOutlinerTreeItem>& SystemItem : Children)
881       Если (SystemItem->GetType() == ENiagaraOutlinerTreeItemType::System && SystemItem->bVisible)
883         Перебор — for (const TSharedRef<FNiagaraOutlinerTreeItem>& InstItem : SystemItem->Children)
885           Если (InstItem->GetType() == ENiagaraOutlinerTreeItemType::Component && InstItem->bVisible)
887             Операция — ++NumMatchingInstances
893     Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FText>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("WorldHeaderTooltip_WorldType", "World Type")) .Data(FText::FromString(LexToString((EWorldType::Type)Data->WorldType))) ]
902     Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FText>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("WorldHeaderTooltip_NetMode", "Net Mode")) .Data(FText::FromString(ToString((ENetMode)Data->NetMode))) ]
911     Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FText>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("WorldHeaderTooltip_BegunPlay", "Has Begun Play")) .Data(Data->bHasBegunPlay ? FText(LOCTEXT("True", "True")) : FText(LOCTEXT("False", "False"))) .MinDesiredWidth(50.0f) ]
921     Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<int32>, Outliner->ViewSettings) .ToolTipText(LOCTEXT("VisibleSystemsHeaderName", "Num instances matching current search and filters.")) .Data(NumMatchingInstances) ]
930   Иначе
930     Если (Outliner->ViewSettings.ViewMode == ENiagaraOutlinerViewModes::Performance)
932       Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FNiagaraOutlinerTimingData>, Outliner->ViewSettings) //.LabelText(LOCTEXT("WorldAvgPerFrameTime","Frame Avg")) .ToolTipText(LOCTEXT("WorldAvgPerFrameTimeToolTip", "Average frame time for all FX work in this World.")) .Data(Data->AveragePerFrameTime) .MinDesiredWidth(50) ]
943       Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(HeaderPadding, 0.0f, HeaderPadding, 0.0f)) [ SNew(SNiagaraOutlinerTreeItemHeaderDataWidget<FNiagaraOutlinerTimingData>, Outliner->ViewSettings) //.LabelText(LOCTEXT("WorldMaxPerFrameTime", "Frame Max")) .ToolTipText(LOCTEXT("WorldMaxPerFrameTimeToolTip", "Max frame time for all FX work in this World.")) .Data(Data->MaxPerFrameTime) .MinDesiredWidth(50) ]
955   Возвращает Box
957 Возвращает SNullWidget::NullWidget
```


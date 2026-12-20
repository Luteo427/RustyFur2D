# Записи 1471001–1472000

[По модулям](README.md) · [Предыдущий том](symbols-1471.md) · [Следующий том](symbols-1473.md)

<a id="sym-1471001"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 259 · prototype

```
double UE::MovieScene::Interpolation::FCubicInterpolation::Evaluate(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467589)

Комментарий исходника

```
Evaluate the expression
```

<a id="sym-1471002"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::Solve

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 264 · prototype

```
int32 UE::MovieScene::Interpolation::FCubicInterpolation::Solve(double Value,TInterpSolutions<FFrameTime,3> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467590)

Комментарий исходника

```
Attempt to solve this interpolation for x
```

<a id="sym-1471003"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::SolveWithin

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 269 · prototype

```
int32 UE::MovieScene::Interpolation::FCubicInterpolation::SolveWithin(FFrameTime Start,FFrameTime End,double Value,TInterpSolutions<FFrameTime,3> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467591)

Комментарий исходника

```
Attempt to solve this interpolation for x within limits
```

<a id="sym-1471004"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::Derivative

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 274 · prototype

```
FQuadraticInterpolation UE::MovieScene::Interpolation::FCubicInterpolation::Derivative() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467592)

Комментарий исходника

```
Compute this expression's derivative
```

<a id="sym-1471005"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::Integral

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 279 · prototype

```
FQuarticInterpolation UE::MovieScene::Interpolation::FCubicInterpolation::Integral(double ConstantOffset=0.0) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467593)

Комментарий исходника

```
Compute this expression's integral with an optional constant offset
```

<a id="sym-1471006"></a>

## UE::MovieScene::Interpolation::FQuarticInterpolation::FQuarticInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 297 · function

```
UE::MovieScene::Interpolation::FQuarticInterpolation::FQuarticInterpolation(FFrameNumber InOrigin,double InA,double InB,double InC,double InD,double InConstant,double InDX=1.0)
```

AST · строки 297–302

```
298 Инициализирует — : A(InA), B(InB), C(InC), D(InD) , Constant(InConstant) , DX(InDX) , Origin(InOrigin)
302 Пустое тело функции.
```

<a id="sym-1471007"></a>

## UE::MovieScene::Interpolation::FQuarticInterpolation::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 307 · prototype

```
double UE::MovieScene::Interpolation::FQuarticInterpolation::Evaluate(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467594)

Комментарий исходника

```
Evaluate the expression
```

<a id="sym-1471008"></a>

## UE::MovieScene::Interpolation::FQuarticInterpolation::Solve

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 312 · prototype

```
int32 UE::MovieScene::Interpolation::FQuarticInterpolation::Solve(double Value,TInterpSolutions<FFrameTime,4> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467596)

Комментарий исходника

```
Attempt to solve this interpolation for x
```

<a id="sym-1471009"></a>

## UE::MovieScene::Interpolation::FQuarticInterpolation::SolveWithin

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 317 · prototype

```
int32 UE::MovieScene::Interpolation::FQuarticInterpolation::SolveWithin(FFrameTime Start,FFrameTime End,double Value,TInterpSolutions<FFrameTime,4> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467597)

Комментарий исходника

```
Attempt to solve this interpolation for x within limits
```

<a id="sym-1471010"></a>

## UE::MovieScene::Interpolation::FQuarticInterpolation::Derivative

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 322 · prototype

```
FCubicInterpolation UE::MovieScene::Interpolation::FQuarticInterpolation::Derivative() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467595)

Комментарий исходника

```
Compute this expression's derivative
```

<a id="sym-1471011"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::FCubicBezierInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 337 · prototype

```
UE::MovieScene::Interpolation::FCubicBezierInterpolation::FCubicBezierInterpolation(FFrameNumber InOrigin,double InDX,double InStartValue,double InEndValue,double InStartTangent,double InEndTangent)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467598)

<a id="sym-1471012"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::AsCubic

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 345 · prototype

```
FCubicInterpolation UE::MovieScene::Interpolation::FCubicBezierInterpolation::AsCubic() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467599)

<a id="sym-1471013"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 350 · prototype

```
double UE::MovieScene::Interpolation::FCubicBezierInterpolation::Evaluate(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467600)

Комментарий исходника

```
Evaluate the expression
```

<a id="sym-1471014"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::Solve

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 355 · prototype

```
int32 UE::MovieScene::Interpolation::FCubicBezierInterpolation::Solve(double InValue,TInterpSolutions<FFrameTime,4> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467603)

Комментарий исходника

```
Attempt to solve this interpolation for x
```

<a id="sym-1471015"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::Derivative

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 360 · prototype

```
FQuadraticInterpolation UE::MovieScene::Interpolation::FCubicBezierInterpolation::Derivative() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467601)

Комментарий исходника

```
Compute this expression's derivative
```

<a id="sym-1471016"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::Integral

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 365 · prototype

```
FQuarticInterpolation UE::MovieScene::Interpolation::FCubicBezierInterpolation::Integral(double ConstantOffset=0.0) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467602)

Комментарий исходника

```
Compute this expression's integral with an optional constant offset
```

<a id="sym-1471017"></a>

## UE::MovieScene::Interpolation::FWeightedCubicInterpolation::FWeightedCubicInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 386 · prototype

```
UE::MovieScene::Interpolation::FWeightedCubicInterpolation::FWeightedCubicInterpolation(FFrameRate TickResolution,FFrameNumber InOrigin,FFrameNumber StartTime,double StartValue,double StartTangent,double StartTangentWeight,bool bStartIsWeighted,FFrameNumber EndTime,double EndValue,double EndTangent,double EndTangentWeight,bool bEndIsWeighted)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467604)

<a id="sym-1471018"></a>

## UE::MovieScene::Interpolation::FWeightedCubicInterpolation::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 402 · prototype

```
double UE::MovieScene::Interpolation::FWeightedCubicInterpolation::Evaluate(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467605)

<a id="sym-1471019"></a>

## UE::MovieScene::Interpolation::FWeightedCubicInterpolation::Solve

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 408 · prototype

```
int32 UE::MovieScene::Interpolation::FWeightedCubicInterpolation::Solve(double Value,TInterpSolutions<FFrameTime,4> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467606)

Комментарий исходника

```
Attempt to solve this interpolation for x
```

<a id="sym-1471020"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Empty

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 417 · prototype

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::Empty()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467551)

Комментарий исходника

```
Make an empty range
```

<a id="sym-1471021"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Finite

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 419 · prototype

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::Finite(FFrameNumber InStart,FFrameNumber InEnd)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467552)

Комментарий исходника

```
Make finite range from InStart to InEnd, not including the end frame
```

<a id="sym-1471022"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Infinite

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 421 · prototype

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::Infinite()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467553)

Комментарий исходника

```
Make an infinite range
```

<a id="sym-1471023"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Only

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 424 · prototype

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::Only(FFrameNumber InTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467554)

Комментарий исходника

```
Make a range that only contains the specified time
```

<a id="sym-1471024"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::From

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 426 · prototype

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::From(FFrameNumber InStart)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467555)

Комментарий исходника

```
Make a range that covers all times from (and including) the specified start
```

<a id="sym-1471025"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Until

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 428 · prototype

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::Until(FFrameNumber InEnd)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467556)

Комментарий исходника

```
Make a range that covers all times up to (but not including) the specified end
```

<a id="sym-1471026"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Clamp

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 430 · function

```
FFrameNumber UE::MovieScene::Interpolation::FCachedInterpolationRange::Clamp(FFrameNumber In) const
```

Возвращает результат FMath::Clamp с аргументами  In.Value, Start.Value, End.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–436

```
432 Возвращает FMath::Clamp( In.Value, Start.Value, End.Value)
```

<a id="sym-1471027"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Clamp

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 437 · function

```
FFrameTime UE::MovieScene::Interpolation::FCachedInterpolationRange::Clamp(FFrameTime In) const
```

AST · строки 437–443

```
439 Возвращает FMath::Clamp( In, FFrameTime(Start), FFrameTime(End))
```

<a id="sym-1471028"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Contains

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 445 · prototype

```
bool UE::MovieScene::Interpolation::FCachedInterpolationRange::Contains(FFrameNumber FrameNumber) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467557)

<a id="sym-1471029"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::IsEmpty

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 447 · prototype

```
bool UE::MovieScene::Interpolation::FCachedInterpolationRange::IsEmpty() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467558)

<a id="sym-1471030"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 462 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467559)

Комментарий исходника

```
Default construction to an invalid state. Calling Evaluate will always return false
```

<a id="sym-1471031"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 464 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FConstantValue & Constant)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467560)

Комментарий исходника

```
Construction as a constant value
```

<a id="sym-1471032"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 466 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FLinearInterpolation & Linear)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467561)

Комментарий исходника

```
Construction as a linear interpolation
```

<a id="sym-1471033"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 468 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FQuadraticInterpolation & Quadratic)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467562)

Комментарий исходника

```
Construction as a quadratic interpolation
```

<a id="sym-1471034"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 470 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FCubicInterpolation & Cubic)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467563)

Комментарий исходника

```
Construction as a cubic interpolation
```

<a id="sym-1471035"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 472 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FQuarticInterpolation & Quartic)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467564)

Комментарий исходника

```
Construction as a quartic interpolation
```

<a id="sym-1471036"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 474 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FCubicBezierInterpolation & CubicBezier)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467565)

Комментарий исходника

```
Construction as a cubic interpolation
```

<a id="sym-1471037"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 476 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FWeightedCubicInterpolation & WeightedCubic)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467566)

Комментарий исходника

```
Construction as a weighted cubic interpolation
```

<a id="sym-1471038"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::IsValid

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 481 · prototype

```
bool UE::MovieScene::Interpolation::FCachedInterpolation::IsValid() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467567)

Комментарий исходника

```
Check whether this cache is valid (ie, has a valid range and interpolation)
```

<a id="sym-1471039"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::IsCacheValidForTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 487 · prototype

```
bool UE::MovieScene::Interpolation::FCachedInterpolation::IsCacheValidForTime(FFrameNumber FrameNumber) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467568)

Комментарий исходника

```
Check whether this cache is still valid for the specified frame number.
@return true if this interpolation is relevant to the frame, or false if it should be re-generated
```

<a id="sym-1471040"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::GetRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 492 · prototype

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolation::GetRange() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467569)

Комментарий исходника

```
Retrieve the range that this interpolation applies to
```

<a id="sym-1471041"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 501 · prototype

```
bool UE::MovieScene::Interpolation::FCachedInterpolation::Evaluate(FFrameTime FrameTime,double & OutResult) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467572)

Комментарий исходника

```
Evaluate this interpolation for the specified frame time

@param FrameTime  The time to evaluate at
@param OutResult  Reference to recieve the resulting value. Only written to if this function returns true.
@return true if this interpolation evaluated successfully (and the result written to OutResult), false otherwise.
```

<a id="sym-1471042"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::ComputeIntegral

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 503 · prototype

```
TOptional<FCachedInterpolation> UE::MovieScene::Interpolation::FCachedInterpolation::ComputeIntegral(double ConstantOffset=0.0) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467574)

<a id="sym-1471043"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::ComputeDerivative

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 505 · prototype

```
TOptional<FCachedInterpolation> UE::MovieScene::Interpolation::FCachedInterpolation::ComputeDerivative() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467575)

<a id="sym-1471044"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::InverseEvaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 507 · prototype

```
int32 UE::MovieScene::Interpolation::FCachedInterpolation::InverseEvaluate(double InValue,TInterpSolutions<FFrameTime,4> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467576)

<a id="sym-1471045"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::ComputeExtents

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 509 · prototype

```
FInterpolationExtents UE::MovieScene::Interpolation::FCachedInterpolation::ComputeExtents(FFrameTime From,FFrameTime To) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467571)

<a id="sym-1471046"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::ComputeExtents

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 510 · prototype

```
FInterpolationExtents UE::MovieScene::Interpolation::FCachedInterpolation::ComputeExtents() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467570)

<a id="sym-1471047"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::Offset

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 512 · prototype

```
void UE::MovieScene::Interpolation::FCachedInterpolation::Offset(double Amount)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467573)

<a id="sym-1471048"></a>

## FMovieSceneObjectPathChannelKeyValue::FMovieSceneObjectPathChannelKeyValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 20 · function

```
FMovieSceneObjectPathChannelKeyValue::FMovieSceneObjectPathChannelKeyValue()
```

AST · строки 20–22

```
21 Инициализирует — : HardPtr(nullptr)
22 Пустое тело функции.
```

<a id="sym-1471049"></a>

## FMovieSceneObjectPathChannelKeyValue::FMovieSceneObjectPathChannelKeyValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 25 · prototype

```
FMovieSceneObjectPathChannelKeyValue::FMovieSceneObjectPathChannelKeyValue(UObject * InObject)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467608)

Комментарий исходника

```
Construction from an object pointer
```

<a id="sym-1471050"></a>

## FMovieSceneObjectPathChannelKeyValue::operator =

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 30 · prototype

```
FMovieSceneObjectPathChannelKeyValue & FMovieSceneObjectPathChannelKeyValue::operator =(UObject * NewObject)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467609)

Комментарий исходника

```
Assignment from a raw object pointer
```

<a id="sym-1471051"></a>

## operator ==

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 32 · function

```
bool operator ==(const FMovieSceneObjectPathChannelKeyValue & A,const FMovieSceneObjectPathChannelKeyValue & B)
```

Результат определяет оператор == для левого операнда A.SoftPtr и правого операнда B.SoftPtr.

AST · строки 32–35

```
34 Возвращает A.SoftPtr == B.SoftPtr
```

<a id="sym-1471052"></a>

## FMovieSceneObjectPathChannelKeyValue::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 42 · prototype

```
bool FMovieSceneObjectPathChannelKeyValue::SerializeFromMismatchedTag(FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

Комментарий исходника

```
Legacy conversion from a TSoftObjectPtr<>
```

<a id="sym-1471053"></a>

## FMovieSceneObjectPathChannelKeyValue::GetSoftPtr

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 47 · function

```
const TSoftObjectPtr<> & FMovieSceneObjectPathChannelKeyValue::GetSoftPtr() const
```

Границы Ctags · строки 47–50

```
49 Возвращает SoftPtr
```

<a id="sym-1471054"></a>

## FMovieSceneObjectPathChannelKeyValue::Get

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 55 · prototype

```
UObject * FMovieSceneObjectPathChannelKeyValue::Get() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467610)

Комментарий исходника

```
Attempt to find this object either by returning the internally kept raw pointer, or by resolving (but not loading) the soft object path
```

<a id="sym-1471055"></a>

## FMovieSceneObjectPathChannelKeyValue::GetValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 57 · function

```
UObject * FMovieSceneObjectPathChannelKeyValue::GetValue() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Get()
```

<a id="sym-1471056"></a>

## FMovieSceneObjectPathChannel::FMovieSceneObjectPathChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 87 · function

```
FMovieSceneObjectPathChannel::FMovieSceneObjectPathChannel()
```

AST · строки 87–89

```
88 Инициализирует — : PropertyClass(nullptr)
89 Пустое тело функции.
```

<a id="sym-1471057"></a>

## FMovieSceneObjectPathChannel::SetPropertyClass

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 91 · function

```
void FMovieSceneObjectPathChannel::SetPropertyClass(UClass * InPropertyClass)
```

Выполняет присваивание PropertyClass из InPropertyClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в PropertyClass значение InPropertyClass
```

<a id="sym-1471058"></a>

## FMovieSceneObjectPathChannel::GetPropertyClass

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 96 · function

```
UClass * FMovieSceneObjectPathChannel::GetPropertyClass() const
```

AST · строки 96–99

```
98 Возвращает PropertyClass
```

<a id="sym-1471059"></a>

## FMovieSceneObjectPathChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 106 · function

```
TMovieSceneChannelData<FMovieSceneObjectPathChannelKeyValue> FMovieSceneObjectPathChannel::GetData()
```

AST · строки 106–109

```
108 Возвращает TMovieSceneChannelData<FMovieSceneObjectPathChannelKeyValue>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-1471060"></a>

## FMovieSceneObjectPathChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 116 · function

```
TMovieSceneChannelData<const FMovieSceneObjectPathChannelKeyValue> FMovieSceneObjectPathChannel::GetData() const
```

AST · строки 116–119

```
118 Возвращает TMovieSceneChannelData<const FMovieSceneObjectPathChannelKeyValue>(&Times, &Values)
```

<a id="sym-1471061"></a>

## FMovieSceneObjectPathChannel::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 128 · prototype

```
bool FMovieSceneObjectPathChannel::Evaluate(FFrameTime InTime,UObject * & OutValue) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467611)

Комментарий исходника

```
Evaluate this channel

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-1471062"></a>

## FMovieSceneObjectPathChannel::GetKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 133 · prototype

```
void FMovieSceneObjectPathChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467612)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1471063"></a>

## FMovieSceneObjectPathChannel::GetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 134 · prototype

```
void FMovieSceneObjectPathChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467613)

<a id="sym-1471064"></a>

## FMovieSceneObjectPathChannel::SetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 135 · prototype

```
void FMovieSceneObjectPathChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467614)

<a id="sym-1471065"></a>

## FMovieSceneObjectPathChannel::DuplicateKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 136 · prototype

```
void FMovieSceneObjectPathChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467615)

<a id="sym-1471066"></a>

## FMovieSceneObjectPathChannel::DeleteKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 137 · prototype

```
void FMovieSceneObjectPathChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467617)

<a id="sym-1471067"></a>

## FMovieSceneObjectPathChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 138 · prototype

```
void FMovieSceneObjectPathChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467616)

<a id="sym-1471068"></a>

## FMovieSceneObjectPathChannel::RemapTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 139 · prototype

```
void FMovieSceneObjectPathChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467618)

<a id="sym-1471069"></a>

## FMovieSceneObjectPathChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 140 · prototype

```
TRange<FFrameNumber> FMovieSceneObjectPathChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467619)

<a id="sym-1471070"></a>

## FMovieSceneObjectPathChannel::GetNumKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 141 · prototype

```
int32 FMovieSceneObjectPathChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467620)

<a id="sym-1471071"></a>

## FMovieSceneObjectPathChannel::Reset

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 142 · prototype

```
void FMovieSceneObjectPathChannel::Reset()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467621)

<a id="sym-1471072"></a>

## FMovieSceneObjectPathChannel::Offset

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 143 · prototype

```
void FMovieSceneObjectPathChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467622)

<a id="sym-1471073"></a>

## FMovieSceneObjectPathChannel::Optimize

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 144 · prototype

```
void FMovieSceneObjectPathChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467625)

<a id="sym-1471074"></a>

## FMovieSceneObjectPathChannel::ClearDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 145 · prototype

```
void FMovieSceneObjectPathChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467626)

<a id="sym-1471075"></a>

## FMovieSceneObjectPathChannel::GetHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 146 · prototype

```
FKeyHandle FMovieSceneObjectPathChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467623)

<a id="sym-1471076"></a>

## FMovieSceneObjectPathChannel::GetIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 147 · prototype

```
int32 FMovieSceneObjectPathChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467624)

<a id="sym-1471077"></a>

## FMovieSceneObjectPathChannel::SetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 156 · function

```
void FMovieSceneObjectPathChannel::SetDefault(UObject * InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1471078"></a>

## FMovieSceneObjectPathChannel::SetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 160 · prototype

```
void FMovieSceneObjectPathChannel::SetDefault(const FMovieSceneObjectPathChannelKeyValue & InDefaultValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467627)

<a id="sym-1471079"></a>

## FMovieSceneObjectPathChannel::GetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 167 · function

```
const FMovieSceneObjectPathChannelKeyValue & FMovieSceneObjectPathChannel::GetDefault() const
```

Границы Ctags · строки 167–170

```
169 Возвращает DefaultValue
```

<a id="sym-1471080"></a>

## FMovieSceneObjectPathChannel::RemoveDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 175 · function

```
void FMovieSceneObjectPathChannel::RemoveDefault()
```

Выполняет присваивание DefaultValue из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в DefaultValue значение nullptr
```

<a id="sym-1471081"></a>

## GetChannelDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 199 · function

```
bool GetChannelDefault(const FMovieSceneObjectPathChannel * Channel,FMovieSceneObjectPathChannelKeyValue & OutDefaultValue)
```

AST · строки 199–203

```
201 Записывает в OutDefaultValue значение Channel->GetDefault()
202 Возвращает true
```

<a id="sym-1471082"></a>

## EvaluateChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneObjectPathChannel.h, строка 204 · function

```
bool EvaluateChannel(const FMovieSceneObjectPathChannel * InChannel,FFrameTime InTime,FMovieSceneObjectPathChannelKeyValue & OutValue)
```

AST · строки 204–213

```
206 Объявляет — UObject* Object = nullptr;
207 Если (InChannel->Evaluate(InTime, Object))
209   Записывает в OutValue значение Object
210   Возвращает true
212 Возвращает false
```

<a id="sym-1471083"></a>

## UE::MovieScene::FPiecewiseCurve::Integral

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 32 · prototype

```
FPiecewiseCurve UE::MovieScene::FPiecewiseCurve::Integral() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467628)

Комментарий исходника

```
Compute the integral of this curve (ie, the cumulative area under this curve), returning the result as another piecewise curve
```

<a id="sym-1471084"></a>

## UE::MovieScene::FPiecewiseCurve::Derivative

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 38 · prototype

```
FPiecewiseCurve UE::MovieScene::FPiecewiseCurve::Derivative() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467629)

Комментарий исходника

```
Compute the integral of this curve (ie, the slope of this curve), returning the result as another piecewise curve
```

<a id="sym-1471085"></a>

## UE::MovieScene::FPiecewiseCurve::Offset

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 47 · prototype

```
void UE::MovieScene::FPiecewiseCurve::Offset(double Amount)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467630)

Комментарий исходника

```
Offset this curve in the (y) direction by a certain amount.
The resulting state of this curve, f(x), is g(x) = f(x) + c

@param Amount        The constant offset to apply to this curve
```

<a id="sym-1471086"></a>

## UE::MovieScene::FPiecewiseCurve::GetInterpolationForTime

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 55 · prototype

```
Interpolation::FCachedInterpolation UE::MovieScene::FPiecewiseCurve::GetInterpolationForTime(FFrameTime Time) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467631)

Комментарий исходника

```
Get the interpolation for a specific time

@param Time          The time (x-value) to retrieve an interpolation for
```

<a id="sym-1471087"></a>

## UE::MovieScene::FPiecewiseCurve::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 65 · prototype

```
bool UE::MovieScene::FPiecewiseCurve::Evaluate(FFrameTime Time,double & OutResult) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467632)

Комментарий исходника

```
Evaluate this curve at the specified time

@param Time          The time (x-value) to evaluate at
@param OutResult     Value to receieve the evaluated result
@return true if the curve was evaluated successfully and OutResult was written to, false otherwise.
```

<a id="sym-1471088"></a>

## UE::MovieScene::FPiecewiseCurve::InverseEvaluate

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 76 · prototype

```
TOptional<FFrameTime> UE::MovieScene::FPiecewiseCurve::InverseEvaluate(double Value,FFrameTime TimeHint,EInverseEvaluateFlags Flags) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467633)

Комментарий исходника

```
Solve this curve for a given (y). Where more than one solution exists, TimeHint will be used to find the solution closest to the hint.

@param Value         The result to solve for
@param TimeHint      Predicate time to use for locating the most relevant solution
@param Flags         Flag structure used to control how to solve the curve
@return The solution if one exists, false otherwise
```

<a id="sym-1471089"></a>

## UE::MovieScene::FPiecewiseCurve::InverseEvaluateBetween

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 88 · prototype

```
bool UE::MovieScene::FPiecewiseCurve::InverseEvaluateBetween(double Value,FFrameTime StartTime,FFrameTime EndTime,const TFunctionRef<bool (FFrameTime)> & Visitor) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467635)

Комментарий исходника

```
Solve this curve for a given (y), only considering solutions that lie within a certain range.

@param Value         The result to solve for
@param StartTime     Start time before which solutions will not be considered
@param EndTime       End time after which solutions will not be considered
@param Visitor       Callback that is invoked for each solution. Returning true allows the algorithm to continue, false will terminate the algorithm.
@return False if any invocation of Visitor returned false, true otherwise.
```

<a id="sym-1471090"></a>

## UE::MovieScene::FPiecewiseCurveData::HasDefaultValue

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 100 · prototype

```
UE_API bool UE::MovieScene::FPiecewiseCurveData::HasDefaultValue() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467636)

<a id="sym-1471091"></a>

## UE::MovieScene::FPiecewiseCurveData::GetDefaultValue

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 101 · prototype

```
UE_API double UE::MovieScene::FPiecewiseCurveData::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467637)

<a id="sym-1471092"></a>

## UE::MovieScene::FPiecewiseCurveData::PreExtrapolate

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 102 · prototype

```
UE_API double UE::MovieScene::FPiecewiseCurveData::PreExtrapolate(const FFrameTime & Time) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467638)

<a id="sym-1471093"></a>

## UE::MovieScene::FPiecewiseCurveData::PostExtrapolate

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 103 · prototype

```
UE_API double UE::MovieScene::FPiecewiseCurveData::PostExtrapolate(const FFrameTime & Time) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467639)

<a id="sym-1471094"></a>

## UE::MovieScene::FPiecewiseCurveData::NumPieces

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 104 · prototype

```
UE_API int32 UE::MovieScene::FPiecewiseCurveData::NumPieces() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467640)

<a id="sym-1471095"></a>

## UE::MovieScene::FPiecewiseCurveData::GetIndexOfPieceByTime

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 105 · prototype

```
UE_API int32 UE::MovieScene::FPiecewiseCurveData::GetIndexOfPieceByTime(const FFrameTime & Time) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467641)

<a id="sym-1471096"></a>

## UE::MovieScene::FPiecewiseCurveData::GetPieceByIndex

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 106 · prototype

```
UE_API Interpolation::FCachedInterpolation UE::MovieScene::FPiecewiseCurveData::GetPieceByIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467643)

<a id="sym-1471097"></a>

## UE::MovieScene::FPiecewiseCurveData::GetPieceByTime

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 107 · prototype

```
UE_API Interpolation::FCachedInterpolation UE::MovieScene::FPiecewiseCurveData::GetPieceByTime(const FFrameTime & Time) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467644)

<a id="sym-1471098"></a>

## UE::MovieScene::FPiecewiseCurveData::GetFiniteStart

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 108 · prototype

```
UE_API FFrameNumber UE::MovieScene::FPiecewiseCurveData::GetFiniteStart() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467645)

<a id="sym-1471099"></a>

## UE::MovieScene::FPiecewiseCurveData::GetFiniteEnd

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 109 · prototype

```
UE_API FFrameNumber UE::MovieScene::FPiecewiseCurveData::GetFiniteEnd() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467646)

<a id="sym-1471100"></a>

## UE::MovieScene::FPiecewiseCurveData::GetPreExtrapolation

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 110 · prototype

```
UE_API ERichCurveExtrapolation UE::MovieScene::FPiecewiseCurveData::GetPreExtrapolation() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467647)

<a id="sym-1471101"></a>

## UE::MovieScene::FPiecewiseCurveData::GetPostExtrapolation

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 111 · prototype

```
UE_API ERichCurveExtrapolation UE::MovieScene::FPiecewiseCurveData::GetPostExtrapolation() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467648)

<a id="sym-1471102"></a>

## UE::MovieScene::FPiecewiseCurveData::GetStartingValue

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 112 · prototype

```
UE_API double UE::MovieScene::FPiecewiseCurveData::GetStartingValue() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467649)

<a id="sym-1471103"></a>

## UE::MovieScene::FPiecewiseCurveData::GetEndingValue

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurve.h, строка 113 · prototype

```
UE_API double UE::MovieScene::FPiecewiseCurveData::GetEndingValue() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467650)

<a id="sym-1471104"></a>

## UE::MovieScene::Interpolation::ComputeExtentsWithinBounds

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurveUtils.inl, строка 19 · function

```
UE::MovieScene::Interpolation::FInterpolationExtents UE::MovieScene::Interpolation::ComputeExtentsWithinBounds(const PiecewiseDataType & PiecewiseData,FFrameTime StartTime,FFrameTime EndTime)
```

AST · строки 19–52

```
21 Объявляет — using namespace UE::MovieScene;
23 Объявляет — const int32 NumPieces = PiecewiseData.NumPieces();
24 Объявляет — const FFrameNumber FiniteSplineStart = PiecewiseData.GetFiniteStart();
25 Объявляет — const FFrameNumber FiniteSplineEnd = PiecewiseData.GetFiniteEnd();
27 Вызывает check(NumPieces > 0 && StartTime >= FiniteSplineStart && StartTime <= FiniteSplineEnd && EndTime >= FiniteSplineStart && EndTime <= FiniteSplineEnd )
33 Объявляет — const int32 StartIndex = PiecewiseData.GetIndexOfPieceByTime(StartTime);
35 Объявляет — Interpolation::FInterpolationExtents Extents;
37 Цикл — for (int32 PieceIndex = StartIndex; PieceIndex >= 0 && PieceIndex < NumPieces; ++PieceIndex)
39   Объявляет — Interpolation::FCachedInterpolation Interp = PiecewiseData.GetPieceByIndex(PieceIndex);
41   Если (Interp.GetRange().Start > EndTime)
43     Выходит из ближайшего цикла или switch — break;
46   Объявляет — FFrameTime EvalTime1 = Interp.GetRange().Clamp(StartTime);
47   Объявляет — FFrameTime EvalTime2 = Interp.GetRange().Clamp(EndTime);
48   Вызывает Extents.Combine(Interp.ComputeExtents(EvalTime1, EvalTime2))
51 Возвращает Extents
```

<a id="sym-1471105"></a>

## UE::MovieScene::Interpolation::ComputePiecewiseExtents

Source/Runtime/MovieScene/Public/Channels/MovieScenePiecewiseCurveUtils.inl, строка 55 · function

```
UE::MovieScene::Interpolation::FInterpolationExtents UE::MovieScene::Interpolation::ComputePiecewiseExtents(const PiecewiseDataType & PiecewiseData,FFrameTime StartTime,FFrameTime EndTime)
```

AST · строки 55–286

```
57 Объявляет — using namespace UE::MovieScene;
58 Объявляет — using namespace UE::MovieScene::Interpolation;
60 Если (!ensure(StartTime <= EndTime))
62   Возвращает FInterpolationExtents{ 0, 0, 0, 0 }
65 Вызывает check(StartTime <= EndTime)
67 Объявляет — const int32 NumPieces = PiecewiseData.NumPieces();
69 Если (NumPieces == 0)
71   Объявляет — FInterpolationExtents Extents;
72   Если (PiecewiseData.HasDefaultValue())
74     Вызывает Extents.AddPoint(PiecewiseData.GetDefaultValue(), StartTime)
75     Вызывает Extents.AddPoint(PiecewiseData.GetDefaultValue(), EndTime)
78   Возвращает Extents
81 Объявляет — FFrameNumber FiniteSplineStart = PiecewiseData.GetFiniteStart();
82 Объявляет — FFrameNumber FiniteSplineEnd = PiecewiseData.GetFiniteEnd();
84 Объявляет — FInterpolationExtents FinalExtents;
87 Если (PiecewiseData.GetPreExtrapolation() == RCCE_Linear && StartTime.FrameNumber.Value < FiniteSplineStart)
89   Объявляет — const int32 FirstKeyTime = FiniteSplineStart.Value;
90   Объявляет — const int32 Min = StartTime.FrameNumber.Value;
91   Объявляет — const int32 Max = FMath::Min(FirstKeyTime, EndTime.FrameNumber.Value);
93   Объявляет — const double MinPreExtrap = PiecewiseData.PreExtrapolate(Min);
94   Объявляет — const double MaxPreExtrap = PiecewiseData.PreExtrapolate(Max);
96   Вызывает FinalExtents.AddPoint(MinPreExtrap, Min)
97   Вызывает FinalExtents.AddPoint(MaxPreExtrap, Max)
99   Если (EndTime.FrameNumber.Value <= FirstKeyTime)
101     Возвращает FinalExtents
105   Записывает в StartTime значение FiniteSplineStart
108 Если (PiecewiseData.GetPostExtrapolation() == RCCE_Linear && EndTime.FrameNumber.Value > FiniteSplineEnd)
110   Объявляет — const int32 LastKeyTime = FiniteSplineEnd.Value;
111   Объявляет — const int32 Min = FMath::Max(LastKeyTime, StartTime.FrameNumber.Value);
112   Объявляет — const int32 Max = EndTime.FrameNumber.Value;
114   Объявляет — const double MinPostExtrap = PiecewiseData.PostExtrapolate(Min);
115   Объявляет — const double MaxPostExtrap = PiecewiseData.PostExtrapolate(Max);
117   Вызывает FinalExtents.AddPoint(MinPostExtrap, Min)
118   Вызывает FinalExtents.AddPoint(MaxPostExtrap, Max)
120   Если (StartTime.FrameNumber.Value >= LastKeyTime)
122     Возвращает FinalExtents
126   Записывает в EndTime значение FiniteSplineEnd
129 Объявляет — FCycleParams StartCycled = CycleTime(FiniteSplineStart, FiniteSplineEnd, StartTime);
130 Объявляет — FCycleParams EndCycled = CycleTime(FiniteSplineStart, FiniteSplineEnd, EndTime);
132 Объявляет — const double StartValue = PiecewiseData.GetStartingValue();
133 Объявляет — const double EndValue = PiecewiseData.GetEndingValue();
136 Если (StartTime < FFrameTime(FiniteSplineStart))
138   Выбор ветви — switch (PiecewiseData.GetPreExtrapolation())
140     Ветка RCCE_Linear
140       Записывает в StartCycled.CycleCount значение 0
140       Выходит из ближайшего цикла или switch — break;
141     Ветка RCCE_Cycle
141       Выходит из ближайшего цикла или switch — break;
142     Ветка RCCE_CycleWithOffset
142       Вызывает StartCycled.ComputePreValueOffset(StartValue, EndValue)
142       Выходит из ближайшего цикла или switch — break;
143     Ветка RCCE_Oscillate
143       Вызывает StartCycled.Oscillate(FiniteSplineStart.Value, FiniteSplineEnd.Value)
143       Выходит из ближайшего цикла или switch — break;
144     Ветка RCCE_Constant
144       Записывает в StartCycled.Time значение FiniteSplineStart
144       Записывает в StartCycled.CycleCount значение 0
144       Выходит из ближайшего цикла или switch — break;
145     Ветка RCCE_None
145       Записывает в StartCycled.Time значение FiniteSplineStart
145       Записывает в StartCycled.CycleCount значение 0
145       Выходит из ближайшего цикла или switch — break;
148 Иначе
148   Если (StartTime > FFrameTime(FiniteSplineEnd))
150     Выбор ветви — switch (PiecewiseData.GetPostExtrapolation())
152       Ветка RCCE_Linear
152         Записывает в StartCycled.CycleCount значение 0
152         Выходит из ближайшего цикла или switch — break;
153       Ветка RCCE_Cycle
153         Выходит из ближайшего цикла или switch — break;
154       Ветка RCCE_CycleWithOffset
154         Вызывает StartCycled.ComputePostValueOffset(StartValue, EndValue)
154         Выходит из ближайшего цикла или switch — break;
155       Ветка RCCE_Oscillate
155         Вызывает StartCycled.Oscillate(FiniteSplineStart.Value, FiniteSplineEnd.Value)
155         Выходит из ближайшего цикла или switch — break;
156       Ветка RCCE_Constant
156         Записывает в StartCycled.Time значение FiniteSplineEnd
156         Записывает в StartCycled.CycleCount значение 0
156         Выходит из ближайшего цикла или switch — break;
157       Ветка RCCE_None
157         Записывает в StartCycled.Time значение FiniteSplineEnd
157         Записывает в StartCycled.CycleCount значение 0
157         Выходит из ближайшего цикла или switch — break;
162 Если (EndTime < FFrameTime(FiniteSplineStart))
164   Выбор ветви — switch (PiecewiseData.GetPreExtrapolation())
166     Ветка RCCE_Linear
166       Записывает в EndCycled.CycleCount значение 0
166       Выходит из ближайшего цикла или switch — break;
167     Ветка RCCE_Cycle
167       Выходит из ближайшего цикла или switch — break;
168     Ветка RCCE_CycleWithOffset
168       Вызывает EndCycled.ComputePreValueOffset(StartValue, EndValue)
168       Выходит из ближайшего цикла или switch — break;
169     Ветка RCCE_Oscillate
169       Вызывает EndCycled.Oscillate(FiniteSplineStart.Value, FiniteSplineEnd.Value)
169       Выходит из ближайшего цикла или switch — break;
170     Ветка RCCE_Constant
170       Записывает в EndCycled.Time значение FiniteSplineStart
170       Записывает в EndCycled.CycleCount значение 0
170       Выходит из ближайшего цикла или switch — break;
171     Ветка RCCE_None
171       Записывает в EndCycled.Time значение FiniteSplineStart
171       Записывает в EndCycled.CycleCount значение 0
171       Выходит из ближайшего цикла или switch — break;
174 Иначе
174   Если (EndTime > FFrameTime(FiniteSplineEnd))
176     Выбор ветви — switch (PiecewiseData.GetPostExtrapolation())
178       Ветка RCCE_Linear
178         Записывает в EndCycled.CycleCount значение 0
178         Выходит из ближайшего цикла или switch — break;
179       Ветка RCCE_Cycle
179         Выходит из ближайшего цикла или switch — break;
180       Ветка RCCE_CycleWithOffset
180         Вызывает EndCycled.ComputePostValueOffset(StartValue, EndValue)
180         Выходит из ближайшего цикла или switch — break;
181       Ветка RCCE_Oscillate
181         Вызывает EndCycled.Oscillate(FiniteSplineStart.Value, FiniteSplineEnd.Value)
181         Выходит из ближайшего цикла или switch — break;
182       Ветка RCCE_Constant
182         Записывает в EndCycled.Time значение FiniteSplineEnd
182         Записывает в EndCycled.CycleCount значение 0
182         Выходит из ближайшего цикла или switch — break;
183       Ветка RCCE_None
183         Записывает в EndCycled.Time значение FiniteSplineEnd
183         Записывает в EndCycled.CycleCount значение 0
183         Выходит из ближайшего цикла или switch — break;
187 Если (StartCycled.CycleCount != EndCycled.CycleCount)
189   Объявляет — const double OffsetPerCycle = (EndValue - StartValue);
190   Объявляет — const FFrameTime CycleDuration = (FiniteSplineEnd - FiniteSplineStart);
192   Объявляет — FInterpolationExtents StartCycleExtents = ComputeExtentsWithinBounds( PiecewiseData, StartCycled.bMirrorCurve ? FiniteSplineStart : StartCycled.Time, StartCycled.bMirrorCurve ? StartCycled.Time : FiniteSplineEnd);
197   Обновляет StartCycleExtents.MinValue операцией += с StartCycled.ValueOffset
198   Обновляет StartCycleExtents.MaxValue операцией += с StartCycled.ValueOffset
199   Обновляет StartCycleExtents.MinValueTime операцией += с StartCycled.CycleCount * CycleDuration
200   Обновляет StartCycleExtents.MaxValueTime операцией += с StartCycled.CycleCount * CycleDuration
202   Объявляет — FInterpolationExtents EndCycleExtents = ComputeExtentsWithinBounds( PiecewiseData, EndCycled.bMirrorCurve ? EndCycled.Time : FiniteSplineStart, EndCycled.bMirrorCurve ? FiniteSplineEnd : EndCycled.Time);
207   Обновляет EndCycleExtents.MinValue операцией += с EndCycled.ValueOffset
208   Обновляет EndCycleExtents.MaxValue операцией += с EndCycled.ValueOffset
209   Обновляет EndCycleExtents.MinValueTime операцией += с EndCycled.CycleCount * CycleDuration
210   Обновляет EndCycleExtents.MaxValueTime операцией += с EndCycled.CycleCount * CycleDuration
212   Вызывает FinalExtents.Combine(StartCycleExtents)
213   Вызывает FinalExtents.Combine(EndCycleExtents)
215   Если (EndCycled.CycleCount - StartCycled.CycleCount > 1)
217     Объявляет — const bool bHasPreExtrapCycles = PiecewiseData.GetPreExtrapolation() == RCCE_CycleWithOffset && StartCycled.CycleCount < 0;
218     Объявляет — const bool bHasPostExtrapCycles = PiecewiseData.GetPostExtrapolation() == RCCE_CycleWithOffset && EndCycled.CycleCount > 0;
220     Объявляет — const int32 NumFullPreExtrapCycles = bHasPreExtrapCycles ? -(StartCycled.CycleCount - FMath::Min(EndCycled.CycleCount, 0))-1 : 0;
221     Объявляет — const int32 NumFullPostExtrapCycles = bHasPostExtrapCycles ? (EndCycled.CycleCount - FMath::Max(StartCycled.CycleCount, 0))-1 : 0;
223     Объявляет — FInterpolationExtents FullExtents = ComputeExtentsWithinBounds(PiecewiseData, FiniteSplineStart, FiniteSplineEnd);
225     Если (NumFullPreExtrapCycles + NumFullPostExtrapCycles > 0)
227       Объявляет — FInterpolationExtents PreExtents;
228       Объявляет — FInterpolationExtents PostExtents;
229       Вызывает PostExtents.AddPoint( FullExtents.MaxValue + OffsetPerCycle * NumFullPostExtrapCycles, FullExtents.MaxValueTime + CycleDuration * NumFullPostExtrapCycles)
232       Вызывает PostExtents.AddPoint( FullExtents.MinValue + OffsetPerCycle * NumFullPostExtrapCycles, FullExtents.MinValueTime + CycleDuration * NumFullPostExtrapCycles)
236       Вызывает PreExtents.AddPoint( FullExtents.MaxValue - OffsetPerCycle * NumFullPreExtrapCycles, FullExtents.MaxValueTime - CycleDuration * NumFullPreExtrapCycles)
239       Вызывает PreExtents.AddPoint( FullExtents.MinValue - OffsetPerCycle * NumFullPreExtrapCycles, FullExtents.MinValueTime - CycleDuration * NumFullPreExtrapCycles)
243       Вызывает FullExtents.Combine(PreExtents)
244       Вызывает FullExtents.Combine(PostExtents)
247     Вызывает FinalExtents.Combine(FullExtents)
250 Иначе
250   Если (EndCycled.Time == StartCycled.Time)
252     Объявляет — double Value = 0.0;
254     Если (StartCycled.Time < FiniteSplineStart)
256       Записывает в Value значение PiecewiseData.PreExtrapolate(StartCycled.Time)
258     Иначе
258       Если (StartCycled.Time >= FiniteSplineEnd)
260         Записывает в Value значение PiecewiseData.PostExtrapolate(StartCycled.Time)
262       Иначе
264         Вызывает PiecewiseData.GetPieceByTime(StartCycled.Time).Evaluate(StartCycled.Time, Value)
267     Объявляет — FInterpolationExtents Extents;
268     Вызывает Extents.AddPoint(Value, StartTime)
269     Возвращает Extents
271   Иначе
274     Объявляет — FInterpolationExtents Extents = ComputeExtentsWithinBounds( PiecewiseData, StartCycled.bMirrorCurve ? EndCycled.Time : StartCycled.Time, StartCycled.bMirrorCurve ? StartCycled.Time : EndCycled.Time);
279     Обновляет Extents.MinValue операцией += с StartCycled.ValueOffset
280     Обновляет Extents.MaxValue операцией += с StartCycled.ValueOffset
282     Вызывает FinalExtents.Combine(Extents)
285 Возвращает FinalExtents
```

<a id="sym-1471106"></a>

## UMovieSceneSectionChannelOverrideRegistry::UMovieSceneSectionChannelOverrideRegistry

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 48 · prototype

```
UMovieSceneSectionChannelOverrideRegistry::UMovieSceneSectionChannelOverrideRegistry()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467651)

<a id="sym-1471107"></a>

## UMovieSceneSectionChannelOverrideRegistry::AddChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 55 · prototype

```
void UMovieSceneSectionChannelOverrideRegistry::AddChannel(FName ChannelName,UMovieSceneChannelOverrideContainer * ChannelContainer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467652)

Комментарий исходника

```
Add channel to the registry 
@param ChannelName		The name of the channel to override
@param Data				The container that owns a overriden channel instanse
```

<a id="sym-1471108"></a>

## UMovieSceneSectionChannelOverrideRegistry::ContainsChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 62 · prototype

```
bool UMovieSceneSectionChannelOverrideRegistry::ContainsChannel(FName ChannelName) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467653)

Комментарий исходника

```
Returns if the channel is overriden
@param ChannelName	Name of the channel
@return	Whether this channel is overriden
```

<a id="sym-1471109"></a>

## UMovieSceneSectionChannelOverrideRegistry::NumChannels

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 68 · prototype

```
int32 UMovieSceneSectionChannelOverrideRegistry::NumChannels() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467654)

Комментарий исходника

```
Returns the number of override channels in this registry
@return	The number of override channels
```

<a id="sym-1471110"></a>

## UMovieSceneSectionChannelOverrideRegistry::GetChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 75 · prototype

```
UMovieSceneChannelOverrideContainer * UMovieSceneSectionChannelOverrideRegistry::GetChannel(FName ChannelName) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467655)

Комментарий исходника

```
Returns the channel override for a given name, or nullptr if not found
@param ChannelName	Name of the channel
@return	The channel override container
```

<a id="sym-1471111"></a>

## UMovieSceneSectionChannelOverrideRegistry::GetChannels

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 81 · function

```
void UMovieSceneSectionChannelOverrideRegistry::GetChannels(TArray<ChannelContainerType * > & OutChannels) const
```

AST · строки 81–91

```
83 Перебор — for (TPair<FName, TObjectPtr<UMovieSceneChannelOverrideContainer>> Pair : Overrides)
85   Объявляет — ChannelContainerType* TypedContainer = Cast<ChannelContainerType>(Pair.Value);
86   Если (TypedContainer)
88     Вызывает OutChannels.Add(TypedContainer)
```

<a id="sym-1471112"></a>

## UMovieSceneSectionChannelOverrideRegistry::RemoveChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 97 · prototype

```
void UMovieSceneSectionChannelOverrideRegistry::RemoveChannel(FName ChannelName)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467656)

Комментарий исходника

```
Removes a channel from the registry
@param ChannelName		The name of the channel whose override to remove
```

<a id="sym-1471113"></a>

## UMovieSceneSectionChannelOverrideRegistry::ImportEntityImpl

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 102 · prototype

```
void UMovieSceneSectionChannelOverrideRegistry::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & OverrideParams,const UE::MovieScene::FEntityImportParams & ImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467657)

Комментарий исходника

```
Forward ImportEntityImpl calls to an overriden channel
```

<a id="sym-1471114"></a>

## UMovieSceneSectionChannelOverrideRegistry::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 107 · prototype

```
void UMovieSceneSectionChannelOverrideRegistry::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder,UMovieSceneSection & OwnerSection)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467658)

Комментарий исходника

```
Called when overridden channels should populate evaluation field
```

<a id="sym-1471115"></a>

## UMovieSceneSectionChannelOverrideRegistry::OnPostPaste

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 114 · prototype

```
void UMovieSceneSectionChannelOverrideRegistry::OnPostPaste()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467659)

Комментарий исходника

```
Called by the owning section after it has been created for a paste operation.
```

<a id="sym-1471116"></a>

## UMovieSceneSectionChannelOverrideRegistry::PostEditUndo

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 119 · prototype

```
void UMovieSceneSectionChannelOverrideRegistry::PostEditUndo()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467660)

Комментарий исходника

```
Called when an undo/redo operation has affected this override registry.
```

<a id="sym-1471117"></a>

## UE::MovieScene::IsChannelOverriden

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 136 · function

```
bool UE::MovieScene::IsChannelOverriden(const UMovieSceneSectionChannelOverrideRegistry * OverrideRegistry,FName ChannelName)
```

AST · строки 136–139

```
138 Возвращает OverrideRegistry && OverrideRegistry->ContainsChannel(ChannelName)
```

<a id="sym-1471118"></a>

## UE::MovieScene::GetChannelOverride

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 142 · function

```
UMovieSceneChannelOverrideContainer * UE::MovieScene::GetChannelOverride(const UMovieSceneSectionChannelOverrideRegistry * OverrideRegistry,FName ChannelName)
```

AST · строки 142–145

```
144 Возвращает OverrideRegistry ? OverrideRegistry->GetChannel(ChannelName) : nullptr
```

<a id="sym-1471119"></a>

## UE::MovieScene::AddChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 154 · function

```
void UE::MovieScene::AddChannelProxy(FMovieSceneChannelProxyData & ProxyData,const UMovieSceneSectionChannelOverrideRegistry * OverrideRegistry,FName ChannelName,ChannelType & DefaultChannel,const FMovieSceneChannelMetaData & InMetaData,ExtendedEditorDataType && InExtendedEditorData)
```

AST · строки 154–172

```
159 Объявляет — UMovieSceneChannelOverrideContainer* OverrideContainer = GetChannelOverride(OverrideRegistry, ChannelName);
160 Если (OverrideContainer)
165   Объявляет — FMovieSceneChannelHandle ChannelHandle = OverrideContainer->AddChannelProxy(ChannelName, ProxyData, InMetaData);
166   Вызывает ProxyData.SetExtendedEditorData<ChannelType>(ChannelHandle, InExtendedEditorData)
168 Иначе
170   Вызывает ProxyData.Add(DefaultChannel, InMetaData, InExtendedEditorData)
```

<a id="sym-1471120"></a>

## UE::MovieScene::MakeChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 178 · function

```
TSharedPtr<FMovieSceneChannelProxy> UE::MovieScene::MakeChannelProxy(const UMovieSceneSectionChannelOverrideRegistry * OverrideRegistry,ChannelType & DefaultChannel,const FMovieSceneChannelMetaData & InMetaData,ExtendedEditorDataType && InExtendedEditorData)
```

AST · строки 178–198

```
185 Объявляет — const FName ChannelName(NAME_None);
186 Объявляет — FMovieSceneChannelProxyData ProxyData;
187 Объявляет — UMovieSceneChannelOverrideContainer* OverrideContainer = GetChannelOverride(OverrideRegistry, ChannelName);
188 Если (OverrideContainer)
190   Объявляет — FMovieSceneChannelHandle ChannelHandle = OverrideContainer->AddChannelProxy(ChannelName, ProxyData, InMetaData);
191   Вызывает ProxyData.SetExtendedEditorData<ChannelType>(ChannelHandle, InExtendedEditorData)
193 Иначе
195   Вызывает ProxyData.Add(DefaultChannel, InMetaData, InExtendedEditorData)
197 Возвращает MakeShared<FMovieSceneChannelProxy>(MoveTemp(ProxyData))
```

<a id="sym-1471121"></a>

## UE::MovieScene::AddChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 206 · function

```
void UE::MovieScene::AddChannelProxy(FMovieSceneChannelProxyData & ProxyData,const UMovieSceneSectionChannelOverrideRegistry * OverrideRegistry,FName ChannelName,ChannelType & DefaultChannel)
```

AST · строки 206–219

```
210 Объявляет — UMovieSceneChannelOverrideContainer* OverrideContainer = GetChannelOverride(OverrideRegistry, ChannelName);
211 Если (OverrideContainer)
213   Вызывает OverrideContainer->AddChannelProxy(ChannelName, ProxyData)
215 Иначе
217   Вызывает ProxyData.Add(DefaultChannel)
```

<a id="sym-1471122"></a>

## UE::MovieScene::MakeChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneSectionChannelOverrideRegistry.h, строка 225 · function

```
TSharedPtr<FMovieSceneChannelProxy> UE::MovieScene::MakeChannelProxy(const UMovieSceneSectionChannelOverrideRegistry * OverrideRegistry,ChannelType & DefaultChannel)
```

AST · строки 225–241

```
229 Объявляет — const FName ChannelName(NAME_None);
230 Объявляет — FMovieSceneChannelProxyData ProxyData;
231 Объявляет — UMovieSceneChannelOverrideContainer* OverrideContainer = GetChannelOverride(OverrideRegistry, ChannelName);
232 Если (OverrideContainer)
234   Вызывает OverrideContainer->AddChannelProxy(ChannelName, ProxyData)
236 Иначе
238   Вызывает ProxyData.Add(DefaultChannel)
240 Возвращает MakeShared<FMovieSceneChannelProxy>(MoveTemp(ProxyData))
```

<a id="sym-1471123"></a>

## Dilate

Source/Runtime/MovieScene/Public/Channels/MovieSceneTimeWarpChannel.h, строка 30 · prototype

```
void Dilate(FMovieSceneTimeWarpChannel * InChannel,FFrameNumber Origin,double DilationFactor)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467661)

<a id="sym-1471124"></a>

## GetTimeWarpMode

Source/Runtime/MovieScene/Public/Channels/MovieSceneTimeWarpChannel.h, строка 32 · function

```
EMovieSceneKeyInterpolation GetTimeWarpMode(FMovieSceneDoubleChannel * InChannel,const FFrameNumber & InTime,EMovieSceneKeyInterpolation DefaultInterpolationMode)
```

AST · строки 32–35

```
34 Возвращает GetInterpolationMode(static_cast<FMovieSceneDoubleChannel*>(InChannel), InTime, DefaultInterpolationMode)
```

<a id="sym-1471125"></a>

## AddKeyToChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneTimeWarpChannel.h, строка 36 · function

```
FKeyHandle AddKeyToChannel(FMovieSceneTimeWarpChannel * Channel,FFrameNumber InFrameNumber,double InValue,EMovieSceneKeyInterpolation Interpolation)
```

AST · строки 36–39

```
38 Возвращает AddKeyToChannel(static_cast<FMovieSceneDoubleChannel*>(Channel), InFrameNumber, InValue, Interpolation)
```

<a id="sym-1471126"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneTimeWarpChannel.h, строка 40 · function

```
bool ValueExistsAtTime(const FMovieSceneTimeWarpChannel * InChannel,FFrameNumber InFrameNumber,const FMovieSceneDoubleValue & InValue)
```

AST · строки 40–43

```
42 Возвращает ValueExistsAtTime(static_cast<const FMovieSceneDoubleChannel*>(InChannel), InFrameNumber, InValue)
```

<a id="sym-1471127"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneTimeWarpChannel.h, строка 44 · function

```
bool ValueExistsAtTime(const FMovieSceneTimeWarpChannel * InChannel,FFrameNumber InFrameNumber,double Value)
```

AST · строки 44–47

```
46 Возвращает ValueExistsAtTime(static_cast<const FMovieSceneDoubleChannel*>(InChannel), InFrameNumber, Value)
```

<a id="sym-1471128"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneTimeWarpChannel.h, строка 48 · function

```
bool ValueExistsAtTime(const FMovieSceneTimeWarpChannel * InChannel,FFrameNumber InFrameNumber,float Value)
```

AST · строки 48–51

```
50 Возвращает ValueExistsAtTime(static_cast<const FMovieSceneDoubleChannel*>(InChannel), InFrameNumber, Value)
```

<a id="sym-1471129"></a>

## AssignValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneTimeWarpChannel.h, строка 52 · function

```
void AssignValue(FMovieSceneTimeWarpChannel * InChannel,FKeyHandle InKeyHandle,double InValue)
```

AST · строки 52–55

```
54 Вызывает AssignValue(static_cast<FMovieSceneDoubleChannel*>(InChannel), InKeyHandle, InValue)
```

<a id="sym-1471130"></a>

## AssignValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneTimeWarpChannel.h, строка 56 · function

```
void AssignValue(FMovieSceneTimeWarpChannel * InChannel,FKeyHandle InKeyHandle,float InValue)
```

AST · строки 56–59

```
58 Вызывает AssignValue(static_cast<FMovieSceneDoubleChannel*>(InChannel), InKeyHandle, InValue)
```

<a id="sym-1471131"></a>

## UE::MovieScene::IChannelValue::~IChannelValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 23 · prototype

```
UE::MovieScene::IChannelValue::~IChannelValue()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471132"></a>

## UE::MovieScene::IChannelValue::RetrieveChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 28 · prototype

```
FMovieSceneChannel * UE::MovieScene::IChannelValue::RetrieveChannel(FMovieSceneChannelProxy & Proxy) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471133"></a>

## UE::MovieScene::IChannelValue::AlreadyExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 33 · prototype

```
bool UE::MovieScene::IChannelValue::AlreadyExistsAtTime(const FMovieSceneChannel * InChannel,FFrameNumber InTime) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471134"></a>

## UE::MovieScene::IChannelValue::IsAlreadyDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 38 · prototype

```
bool UE::MovieScene::IChannelValue::IsAlreadyDefault(const FMovieSceneChannel * Channel) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471135"></a>

## UE::MovieScene::IChannelValue::AddKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 43 · prototype

```
void UE::MovieScene::IChannelValue::AddKey(FMovieSceneChannel * Channel,FFrameNumber InTime,EMovieSceneKeyInterpolation InterpolationMode) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471136"></a>

## UE::MovieScene::IChannelValue::SetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 48 · prototype

```
void UE::MovieScene::IChannelValue::SetDefault(FMovieSceneChannel * Channel) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471137"></a>

## UE::MovieScene::TChannelValue::TChannelValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 57 · function

```
UE::MovieScene::TChannelValue::TChannelValue(U && InValue)
```

AST · строки 57–59

```
58 Инициализирует — : Value(Forward<U>(InValue))
59 Пустое тело функции.
```

<a id="sym-1471138"></a>

## UE::MovieScene::TChannelValue::AlreadyExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 61 · function

```
bool UE::MovieScene::TChannelValue::AlreadyExistsAtTime(const FMovieSceneChannel * InChannel,FFrameNumber InTime) const
```

AST · строки 61–65

```
63 Объявляет — const ChannelType* TypedChannel = static_cast<const ChannelType*>(InChannel);
64 Возвращает ValueExistsAtTime(TypedChannel, InTime, Value)
```

<a id="sym-1471139"></a>

## UE::MovieScene::TChannelValue::IsAlreadyDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 67 · function

```
bool UE::MovieScene::TChannelValue::IsAlreadyDefault(const FMovieSceneChannel * InChannel) const
```

AST · строки 67–82

```
69 Объявляет — using namespace UE::MovieScene;
71 Если (TModels_V<CEqualityComparable, ValueType>)
73   Объявляет — const ChannelType* TypedChannel = static_cast<const ChannelType*>(InChannel);
75   Объявляет — ValueType DefaultValue;
76   Возвращает GetChannelDefault(TypedChannel, DefaultValue) && DefaultValue == Value
78 Иначе
80   Возвращает false
```

<a id="sym-1471140"></a>

## UE::MovieScene::TChannelValue::AddKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 84 · function

```
void UE::MovieScene::TChannelValue::AddKey(FMovieSceneChannel * InChannel,FFrameNumber InTime,EMovieSceneKeyInterpolation InterpolationMode) const
```

AST · строки 84–90

```
86 Объявляет — ChannelType* TypedChannel = static_cast<ChannelType*>(InChannel);
88 Записывает в InterpolationMode значение GetInterpolationMode(TypedChannel, InTime, InterpolationMode)
89 Вызывает AddKeyToChannel(TypedChannel, InTime, Value, InterpolationMode)
```

<a id="sym-1471141"></a>

## UE::MovieScene::TChannelValue::SetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 92 · function

```
void UE::MovieScene::TChannelValue::SetDefault(FMovieSceneChannel * InChannel) const
```

AST · строки 92–96

```
94 Объявляет — ChannelType* TypedChannel = static_cast<ChannelType*>(InChannel);
95 Вызывает SetChannelDefault(TypedChannel, Value)
```

<a id="sym-1471142"></a>

## UE::MovieScene::TIndexedChannelValue::TIndexedChannelValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 107 · function

```
UE::MovieScene::TIndexedChannelValue::TIndexedChannelValue(U && InValue,int32 InChannelIndex)
```

AST · строки 107–110

```
108 Инициализирует — : TChannelValue<ChannelType>(Forward<U>(InValue)) , ChannelIndex(InChannelIndex)
110 Пустое тело функции.
```

<a id="sym-1471143"></a>

## UE::MovieScene::TIndexedChannelValue::RetrieveChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 112 · function

```
FMovieSceneChannel * UE::MovieScene::TIndexedChannelValue::RetrieveChannel(FMovieSceneChannelProxy & Proxy) const
```

AST · строки 112–115

```
114 Возвращает Proxy.GetChannel<ChannelType>(ChannelIndex)
```

<a id="sym-1471144"></a>

## UE::MovieScene::FUnpackedChannelValue::FUnpackedChannelValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 127 · function

```
UE::MovieScene::FUnpackedChannelValue::FUnpackedChannelValue(TIndexedChannelValue<ChannelType> && InChannelValue,FName InPropertyPath)
```

AST · строки 127–130

```
128 Инициализирует — : PropertyPath(InPropertyPath) , ChannelValue(MoveTemp(InChannelValue))
130 Пустое тело функции.
```

<a id="sym-1471145"></a>

## UE::MovieScene::FUnpackedChannelValue::operator ->

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 132 · function

```
const IChannelValue * UE::MovieScene::FUnpackedChannelValue::operator ->() const
```

Возвращает результат ChannelValue.GetPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает ChannelValue.GetPtr()
```

<a id="sym-1471146"></a>

## UE::MovieScene::FUnpackedChannelValue::GetPropertyPath

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 137 · function

```
FName UE::MovieScene::FUnpackedChannelValue::GetPropertyPath() const
```

AST · строки 137–140

```
139 Возвращает PropertyPath
```

<a id="sym-1471147"></a>

## UE::MovieScene::FUnpackedChannelValues::Add

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 165 · function

```
void UE::MovieScene::FUnpackedChannelValues::Add(FUnpackedChannelValue && InValue)
```

AST · строки 165–168

```
167 Вызывает Values.Emplace(MoveTemp(InValue))
```

<a id="sym-1471148"></a>

## UE::MovieScene::FUnpackedChannelValues::Num

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 173 · function

```
int32 UE::MovieScene::FUnpackedChannelValues::Num() const
```

Возвращает результат Values.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает Values.Num()
```

<a id="sym-1471149"></a>

## UE::MovieScene::FUnpackedChannelValues::operator []

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 182 · function

```
const FUnpackedChannelValue & UE::MovieScene::FUnpackedChannelValues::operator [](int32 Index) const
```

Возвращает результат индексирования Values значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

Границы Ctags · строки 182–185

```
184 Возвращает Values[Index]
```

<a id="sym-1471150"></a>

## UE::MovieScene::FUnpackedChannelValues::StealAtIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 191 · function

```
FUnpackedChannelValue UE::MovieScene::FUnpackedChannelValues::StealAtIndex(int32 Index)
```

AST · строки 191–196

```
193 Объявляет — FUnpackedChannelValue Value = MoveTemp(Values[Index]);
194 Вызывает Values.RemoveAt(Index, 1, EAllowShrinking::No)
195 Возвращает Value
```

<a id="sym-1471151"></a>

## UE::MovieScene::FUnpackedChannelValues::GetValues

Source/Runtime/MovieScene/Public/Channels/MovieSceneUnpackedChannelValues.h, строка 201 · function

```
TArrayView<FUnpackedChannelValue> UE::MovieScene::FUnpackedChannelValues::GetValues()
```

AST · строки 201–204

```
203 Возвращает Values
```

<a id="sym-1471152"></a>

## IMovieSceneDeterminismSource::PopulateDeterminismData

Source/Runtime/MovieScene/Public/Compilation/IMovieSceneDeterminismSource.h, строка 56 · prototype

```
void IMovieSceneDeterminismSource::PopulateDeterminismData(FMovieSceneDeterminismData & OutData,const TRange<FFrameNumber> & Range) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471153"></a>

## IMovieSceneTemplateGenerator::AddOwnedTrack

Source/Runtime/MovieScene/Public/Compilation/IMovieSceneTemplateGenerator.h, строка 28 · prototype

```
void IMovieSceneTemplateGenerator::AddOwnedTrack(FMovieSceneEvaluationTrack && InTrackTemplate,const UMovieSceneTrack & SourceTrack)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471154"></a>

## IMovieSceneTemplateGenerator::~IMovieSceneTemplateGenerator

Source/Runtime/MovieScene/Public/Compilation/IMovieSceneTemplateGenerator.h, строка 31 · prototype

```
IMovieSceneTemplateGenerator::~IMovieSceneTemplateGenerator()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471155"></a>

## FMovieSceneTrackCompilerArgs::FMovieSceneTrackCompilerArgs

Source/Runtime/MovieScene/Public/Compilation/IMovieSceneTrackTemplateProducer.h, строка 29 · prototype

```
FMovieSceneTrackCompilerArgs::FMovieSceneTrackCompilerArgs(UMovieSceneTrack * InTrack,IMovieSceneTemplateGenerator * InGenerator)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467662)

<a id="sym-1471156"></a>

## IMovieSceneTrackTemplateProducer::GenerateTemplate

Source/Runtime/MovieScene/Public/Compilation/IMovieSceneTrackTemplateProducer.h, строка 80 · prototype

```
void IMovieSceneTrackTemplateProducer::GenerateTemplate(const FMovieSceneTrackCompilerArgs & Args) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467665)

Комментарий исходника

```
Generate a template for this track

@param Args 			Compilation arguments
```

<a id="sym-1471157"></a>

## IMovieSceneTrackTemplateProducer::GenerateTrackTemplate

Source/Runtime/MovieScene/Public/Compilation/IMovieSceneTrackTemplateProducer.h, строка 85 · prototype

```
FMovieSceneEvaluationTrack IMovieSceneTrackTemplateProducer::GenerateTrackTemplate(UMovieSceneTrack * SourceTrack) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467663)

Комментарий исходника

```
Get a raw compiled copy of this track with no additional shared tracks or compiler parameters
```

<a id="sym-1471158"></a>

## IMovieSceneTrackTemplateProducer::CustomCompile

Source/Runtime/MovieScene/Public/Compilation/IMovieSceneTrackTemplateProducer.h, строка 97 · function

```
EMovieSceneCompileResult IMovieSceneTrackTemplateProducer::CustomCompile(FMovieSceneEvaluationTrack & Track,const FMovieSceneTrackCompilerArgs & Args) const
```

AST · строки 97–97

```
97 Возвращает EMovieSceneCompileResult::Unimplemented
```

<a id="sym-1471159"></a>

## IMovieSceneTrackTemplateProducer::PostCompile

Source/Runtime/MovieScene/Public/Compilation/IMovieSceneTrackTemplateProducer.h, строка 105 · function

```
void IMovieSceneTrackTemplateProducer::PostCompile(FMovieSceneEvaluationTrack & Track,const FMovieSceneTrackCompilerArgs & Args) const
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1471160"></a>

## IMovieSceneTrackTemplateProducer::CreateTemplateForSection

Source/Runtime/MovieScene/Public/Compilation/IMovieSceneTrackTemplateProducer.h, строка 115 · prototype

```
FMovieSceneEvalTemplatePtr IMovieSceneTrackTemplateProducer::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471161"></a>

## IMovieSceneTrackTemplateProducer::Compile

Source/Runtime/MovieScene/Public/Compilation/IMovieSceneTrackTemplateProducer.h, строка 124 · prototype

```
EMovieSceneCompileResult IMovieSceneTrackTemplateProducer::Compile(FMovieSceneEvaluationTrack & Track,const FMovieSceneTrackCompilerArgs & Args) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467666)

Комментарий исходника

```
Compile this movie scene track into an efficient runtime structure

@param Track 		Destination track to compile into
@param Args 			Compilation arguments
@return Compilation result
```

<a id="sym-1471162"></a>

## FMovieSceneCompiledDataID::FMovieSceneCompiledDataID

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataID.h, строка 9 · function

```
FMovieSceneCompiledDataID::FMovieSceneCompiledDataID()
```

AST · строки 9–11

```
10 Инициализирует — : Value(INDEX_NONE)
11 Пустое тело функции.
```

<a id="sym-1471163"></a>

## FMovieSceneCompiledDataID::FMovieSceneCompiledDataID

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataID.h, строка 13 · function

```
FMovieSceneCompiledDataID::FMovieSceneCompiledDataID(int32 SuppliedIndex)
```

AST · строки 13–15

```
14 Инициализирует — : Value(SuppliedIndex)
15 Пустое тело функции.
```

<a id="sym-1471164"></a>

## FMovieSceneCompiledDataID::IsValid

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataID.h, строка 17 · function

```
bool FMovieSceneCompiledDataID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INDEX_NONE.

AST · строки 17–20

```
19 Возвращает Value != INDEX_NONE
```

<a id="sym-1471165"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 61 · prototype

```
ENUM_CLASS_FLAGS(EMovieSceneSequenceCompilerMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1471166"></a>

## FMovieSceneCompiledSequenceFlagStruct::FMovieSceneCompiledSequenceFlagStruct

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 69 · function

```
FMovieSceneCompiledSequenceFlagStruct::FMovieSceneCompiledSequenceFlagStruct()
```

AST · строки 69–72

```
70 Инициализирует — : bParentSequenceRequiresLowerFence(0) , bParentSequenceRequiresUpperFence(0)
72 Пустое тело функции.
```

<a id="sym-1471167"></a>

## UMovieSceneCompiledData::UMovieSceneCompiledData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 91 · prototype

```
UMovieSceneCompiledData::UMovieSceneCompiledData()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467683)

<a id="sym-1471168"></a>

## UMovieSceneCompiledData::Reset

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 93 · prototype

```
void UMovieSceneCompiledData::Reset()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467684)

<a id="sym-1471169"></a>

## UMovieSceneCompiledData::AppendToClassSchema

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 96 · prototype

```
void UMovieSceneCompiledData::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467685)

<a id="sym-1471170"></a>

## FMovieSceneCompiledDataEntry::FMovieSceneCompiledDataEntry

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 149 · prototype

```
FMovieSceneCompiledDataEntry::FMovieSceneCompiledDataEntry()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467681)

<a id="sym-1471171"></a>

## FMovieSceneCompiledDataEntry::GetSequence

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 151 · prototype

```
UMovieSceneSequence * FMovieSceneCompiledDataEntry::GetSequence() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467682)

<a id="sym-1471172"></a>

## UMovieSceneCompiledDataManager::UMovieSceneCompiledDataManager

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 185 · prototype

```
UMovieSceneCompiledDataManager::UMovieSceneCompiledDataManager()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467686)

<a id="sym-1471173"></a>

## UMovieSceneCompiledDataManager::GetPrecompiledData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 188 · prototype

```
UMovieSceneCompiledDataManager * UMovieSceneCompiledDataManager::GetPrecompiledData(EMovieSceneServerClientMask EmulatedMask=EMovieSceneServerClientMask::All)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467700)

<a id="sym-1471174"></a>

## UMovieSceneCompiledDataManager::GetPrecompiledData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 190 · prototype

```
UMovieSceneCompiledDataManager * UMovieSceneCompiledDataManager::GetPrecompiledData()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467701)

<a id="sym-1471175"></a>

## UMovieSceneCompiledDataManager::ReportSequenceDestroyed

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 193 · prototype

```
void UMovieSceneCompiledDataManager::ReportSequenceDestroyed(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467689)

<a id="sym-1471176"></a>

## UMovieSceneCompiledDataManager::MakeCompiledData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 195 · prototype

```
UMovieSceneCompiledData * UMovieSceneCompiledDataManager::MakeCompiledData(UMovieSceneSequence * Sequence) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1471177"></a>

## UMovieSceneCompiledDataManager::GetNetworkMask

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 197 · function

```
EMovieSceneServerClientMask UMovieSceneCompiledDataManager::GetNetworkMask() const
```

AST · строки 197–197

```
197 Возвращает NetworkMask
```

<a id="sym-1471178"></a>

## UMovieSceneCompiledDataManager::SetEmulatedNetworkMask

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 199 · prototype

```
void UMovieSceneCompiledDataManager::SetEmulatedNetworkMask(EMovieSceneServerClientMask NewMask)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467695)

<a id="sym-1471179"></a>

## UMovieSceneCompiledDataManager::Reset

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 201 · prototype

```
void UMovieSceneCompiledDataManager::Reset(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467696)

<a id="sym-1471180"></a>

## UMovieSceneCompiledDataManager::DestroyAllData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 203 · prototype

```
void UMovieSceneCompiledDataManager::DestroyAllData()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467690)

<a id="sym-1471181"></a>

## UMovieSceneCompiledDataManager::GetDataID

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 205 · prototype

```
FMovieSceneCompiledDataID UMovieSceneCompiledDataManager::GetDataID(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467698)

<a id="sym-1471182"></a>

## UMovieSceneCompiledDataManager::FindDataID

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 207 · prototype

```
FMovieSceneCompiledDataID UMovieSceneCompiledDataManager::FindDataID(UMovieSceneSequence * Sequence) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467697)

<a id="sym-1471183"></a>

## UMovieSceneCompiledDataManager::DestroyTemplate

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 209 · prototype

```
void UMovieSceneCompiledDataManager::DestroyTemplate(FMovieSceneCompiledDataID DataID)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467703)

<a id="sym-1471184"></a>

## UMovieSceneCompiledDataManager::IsDirty

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 211 · prototype

```
bool UMovieSceneCompiledDataManager::IsDirty(UMovieSceneSequence * Sequence) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467706)

<a id="sym-1471185"></a>

## UMovieSceneCompiledDataManager::IsDirty

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 213 · prototype

```
bool UMovieSceneCompiledDataManager::IsDirty(FMovieSceneCompiledDataID CompiledDataID) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467705)

<a id="sym-1471186"></a>

## UMovieSceneCompiledDataManager::IsDirty

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 215 · prototype

```
bool UMovieSceneCompiledDataManager::IsDirty(const FMovieSceneCompiledDataEntry & Entry) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467704)

<a id="sym-1471187"></a>

## UMovieSceneCompiledDataManager::ValidateEntry

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 217 · prototype

```
bool UMovieSceneCompiledDataManager::ValidateEntry(FMovieSceneCompiledDataID DataID,UMovieSceneSequence * Sequence) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467707)

<a id="sym-1471188"></a>

## UMovieSceneCompiledDataManager::GetEntryRef

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 223 · function

```
const FMovieSceneCompiledDataEntry & UMovieSceneCompiledDataManager::GetEntryRef(FMovieSceneCompiledDataID DataID) const
```

Границы Ctags · строки 223–227

```
225 Вызывает check(CompiledDataEntries.IsValidIndex(DataID.Value))
226 Возвращает CompiledDataEntries[DataID.Value]
```

<a id="sym-1471189"></a>

## UMovieSceneCompiledDataManager::GetSubDataID

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 229 · prototype

```
FMovieSceneCompiledDataID UMovieSceneCompiledDataManager::GetSubDataID(FMovieSceneCompiledDataID DataID,FMovieSceneSequenceID SubSequenceID)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467699)

<a id="sym-1471190"></a>

## UMovieSceneCompiledDataManager::GetReallocationVersion

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 231 · function

```
uint32 UMovieSceneCompiledDataManager::GetReallocationVersion() const
```

AST · строки 231–234

```
233 Возвращает ReallocationVersion
```

<a id="sym-1471191"></a>

## UMovieSceneCompiledDataManager::FindHierarchy

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 236 · function

```
const FMovieSceneSequenceHierarchy * UMovieSceneCompiledDataManager::FindHierarchy(FMovieSceneCompiledDataID DataID) const
```

Возвращает результат Hierarchies.Find с аргументами DataID.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает Hierarchies.Find(DataID.Value)
```

<a id="sym-1471192"></a>

## UMovieSceneCompiledDataManager::FindTrackTemplate

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 237 · function

```
const FMovieSceneEvaluationTemplate * UMovieSceneCompiledDataManager::FindTrackTemplate(FMovieSceneCompiledDataID DataID) const
```

Возвращает результат TrackTemplates.Find с аргументами DataID.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает TrackTemplates.Find(DataID.Value)
```

<a id="sym-1471193"></a>

## UMovieSceneCompiledDataManager::FindTrackTemplateField

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 238 · function

```
const FMovieSceneEvaluationField * UMovieSceneCompiledDataManager::FindTrackTemplateField(FMovieSceneCompiledDataID DataID) const
```

Возвращает результат TrackTemplateFields.Find с аргументами DataID.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает TrackTemplateFields.Find(DataID.Value)
```

<a id="sym-1471194"></a>

## UMovieSceneCompiledDataManager::FindEntityComponentField

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 239 · function

```
const FMovieSceneEntityComponentField * UMovieSceneCompiledDataManager::FindEntityComponentField(FMovieSceneCompiledDataID DataID) const
```

Возвращает результат EntityComponentFields.Find с аргументами DataID.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает EntityComponentFields.Find(DataID.Value)
```

<a id="sym-1471195"></a>

## UMovieSceneCompiledDataManager::GetHierarchyChecked

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 241 · function

```
const FMovieSceneSequenceHierarchy & UMovieSceneCompiledDataManager::GetHierarchyChecked(FMovieSceneCompiledDataID DataID) const
```

Возвращает результат Hierarchies.FindChecked с аргументами DataID.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 241–241

```
241 Возвращает Hierarchies.FindChecked(DataID.Value)
```

<a id="sym-1471196"></a>

## UMovieSceneCompiledDataManager::GetTrackTemplateChecked

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 242 · function

```
const FMovieSceneEvaluationTemplate & UMovieSceneCompiledDataManager::GetTrackTemplateChecked(FMovieSceneCompiledDataID DataID) const
```

Возвращает результат TrackTemplates.FindChecked с аргументами DataID.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 242–242

```
242 Возвращает TrackTemplates.FindChecked(DataID.Value)
```

<a id="sym-1471197"></a>

## UMovieSceneCompiledDataManager::GetTrackTemplateFieldChecked

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 243 · function

```
const FMovieSceneEvaluationField & UMovieSceneCompiledDataManager::GetTrackTemplateFieldChecked(FMovieSceneCompiledDataID DataID) const
```

Возвращает результат TrackTemplateFields.FindChecked с аргументами DataID.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 243–243

```
243 Возвращает TrackTemplateFields.FindChecked(DataID.Value)
```

<a id="sym-1471198"></a>

## UMovieSceneCompiledDataManager::GetEntityComponentFieldChecked

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 244 · function

```
const FMovieSceneEntityComponentField & UMovieSceneCompiledDataManager::GetEntityComponentFieldChecked(FMovieSceneCompiledDataID DataID) const
```

Возвращает результат EntityComponentFields.FindChecked с аргументами DataID.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 244–244

```
244 Возвращает EntityComponentFields.FindChecked(DataID.Value)
```

<a id="sym-1471199"></a>

## UMovieSceneCompiledDataManager::Compile

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 246 · prototype

```
void UMovieSceneCompiledDataManager::Compile(FMovieSceneCompiledDataID DataID)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467708)

<a id="sym-1471200"></a>

## UMovieSceneCompiledDataManager::Compile

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 248 · prototype

```
void UMovieSceneCompiledDataManager::Compile(FMovieSceneCompiledDataID DataID,EMovieSceneServerClientMask InNetworkMask)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467709)

<a id="sym-1471201"></a>

## UMovieSceneCompiledDataManager::Compile

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 250 · prototype

```
FMovieSceneCompiledDataID UMovieSceneCompiledDataManager::Compile(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467710)

<a id="sym-1471202"></a>

## UMovieSceneCompiledDataManager::Compile

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 252 · prototype

```
void UMovieSceneCompiledDataManager::Compile(FMovieSceneCompiledDataID DataID,UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467711)

<a id="sym-1471203"></a>

## UMovieSceneCompiledDataManager::Compile

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 254 · prototype

```
void UMovieSceneCompiledDataManager::Compile(FMovieSceneCompiledDataID DataID,UMovieSceneSequence * Sequence,EMovieSceneServerClientMask InNetworkMask)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467712)

<a id="sym-1471204"></a>

## UMovieSceneCompiledDataManager::CompileHierarchy

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 256 · prototype

```
bool UMovieSceneCompiledDataManager::CompileHierarchy(UMovieSceneSequence * Sequence,FMovieSceneSequenceHierarchy * InOutHierarchy,EMovieSceneServerClientMask NetworkMask)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467723)

<a id="sym-1471205"></a>

## UMovieSceneCompiledDataManager::CopyCompiledData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 258 · prototype

```
void UMovieSceneCompiledDataManager::CopyCompiledData(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467692)

<a id="sym-1471206"></a>

## UMovieSceneCompiledDataManager::LoadCompiledData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 259 · prototype

```
void UMovieSceneCompiledDataManager::LoadCompiledData(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467693)

<a id="sym-1471207"></a>

## UMovieSceneCompiledDataManager::CanMarkSignedObjectAsChangedDuringCook

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 265 · prototype

```
bool UMovieSceneCompiledDataManager::CanMarkSignedObjectAsChangedDuringCook(UMovieSceneSequence * Sequence) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467694)

<a id="sym-1471208"></a>

## UMovieSceneCompiledDataManager::Gather

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 269 · prototype

```
void UMovieSceneCompiledDataManager::Gather(const FMovieSceneCompiledDataEntry & Entry,UMovieSceneSequence * Sequence,const FTrackGatherParameters & Params,FMovieSceneGatheredCompilerData * OutCompilerData) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467713)

<a id="sym-1471209"></a>

## UMovieSceneCompiledDataManager::CompileTrack

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 271 · prototype

```
void UMovieSceneCompiledDataManager::CompileTrack(FMovieSceneCompiledDataEntry * OutEntry,const FMovieSceneBinding * ObjectBinding,UMovieSceneTrack * Track,const FTrackGatherParameters & Params,TSet<FGuid> * OutCompiledSignatures,FMovieSceneGatheredCompilerData * OutCompilerData)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467719)

<a id="sym-1471210"></a>

## UMovieSceneCompiledDataManager::GatherTrack

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 273 · prototype

```
void UMovieSceneCompiledDataManager::GatherTrack(const FMovieSceneBinding * ObjectBinding,UMovieSceneTrack * Track,const FTrackGatherParameters & Params,const FMovieSceneEvaluationTemplate * TrackTemplate,FMovieSceneGatheredCompilerData * OutCompilerData) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467720)

<a id="sym-1471211"></a>

## UMovieSceneCompiledDataManager::CompileSubSequences

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 275 · prototype

```
void UMovieSceneCompiledDataManager::CompileSubSequences(const FMovieSceneSequenceHierarchy & Hierarchy,const FTrackGatherParameters & Params,FMovieSceneGatheredCompilerData * OutCompilerData)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467714)

<a id="sym-1471212"></a>

## UMovieSceneCompiledDataManager::CompileHierarchy

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 277 · prototype

```
bool UMovieSceneCompiledDataManager::CompileHierarchy(UMovieSceneSequence * Sequence,const FGatherParameters & Params,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467724)

<a id="sym-1471213"></a>

## UMovieSceneCompiledDataManager::CompileHierarchyImpl

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 279 · prototype

```
bool UMovieSceneCompiledDataManager::CompileHierarchyImpl(UMovieSceneSequence * Sequence,const FGatherParameters & Params,const FMovieSceneEvaluationOperand & Operand,UE::MovieScene::FSubSequencePath * RootPath,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1471214"></a>

## UMovieSceneCompiledDataManager::GenerateSubSequenceData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 281 · prototype

```
bool UMovieSceneCompiledDataManager::GenerateSubSequenceData(UMovieSceneSequence * SubSequence,const FGatherParameters & Params,const FMovieSceneEvaluationOperand & Operand,UE::MovieScene::FSubSequencePath * RootPath,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467725)

<a id="sym-1471215"></a>

## UMovieSceneCompiledDataManager::GenerateSubSequenceData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 282 · prototype

```
bool UMovieSceneCompiledDataManager::GenerateSubSequenceData(UMovieSceneSubTrack * SubTrack,const FGatherParameters & Params,const FMovieSceneEvaluationOperand & Operand,UE::MovieScene::FSubSequencePath * RootPath,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467726)

<a id="sym-1471216"></a>

## UMovieSceneCompiledDataManager::PopulateSubSequenceTree

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 284 · prototype

```
void UMovieSceneCompiledDataManager::PopulateSubSequenceTree(UMovieSceneSequence * SubSequence,const FGatherParameters & Params,UE::MovieScene::FSubSequencePath * RootPath,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467727)

<a id="sym-1471217"></a>

## UMovieSceneCompiledDataManager::PopulateSubSequenceTree

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 285 · prototype

```
void UMovieSceneCompiledDataManager::PopulateSubSequenceTree(UMovieSceneSubTrack * SubTrack,const FGatherParameters & Params,UE::MovieScene::FSubSequencePath * RootPath,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467728)

<a id="sym-1471218"></a>

## UMovieSceneCompiledDataManager::GetLoopingSubSectionEndTime

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 287 · prototype

```
TOptional<FFrameNumber> UMovieSceneCompiledDataManager::GetLoopingSubSectionEndTime(const UMovieSceneSequence * InRootSequence,const UMovieSceneSubSection * SubSection,const FGatherParameters & Params)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467730)

<a id="sym-1471219"></a>

## UMovieSceneCompiledDataManager::CompileTrackTemplateField

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 289 · prototype

```
void UMovieSceneCompiledDataManager::CompileTrackTemplateField(FMovieSceneCompiledDataEntry * OutEntry,const FMovieSceneSequenceHierarchy & Hierarchy,FMovieSceneGatheredCompilerData * InCompilerData)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467716)

<a id="sym-1471220"></a>

## UMovieSceneCompiledDataManager::PopulateEvaluationGroup

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 291 · prototype

```
void UMovieSceneCompiledDataManager::PopulateEvaluationGroup(const TArray<FCompileOnTheFlyData> & SortedCompileData,FMovieSceneEvaluationGroup * OutGroup)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467717)

<a id="sym-1471221"></a>

## UMovieSceneCompiledDataManager::PopulateMetaData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 293 · prototype

```
void UMovieSceneCompiledDataManager::PopulateMetaData(const FMovieSceneSequenceHierarchy & RootHierarchy,const TArray<FCompileOnTheFlyData> & SortedCompileData,TMovieSceneEvaluationTreeDataIterator<FMovieSceneSubSequenceTreeEntry> SubSequences,FMovieSceneEvaluationMetaData * OutMetaData)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467718)

<a id="sym-1471222"></a>

## UMovieSceneCompiledDataManager::ProcessTrack

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 295 · prototype

```
void UMovieSceneCompiledDataManager::ProcessTrack(FMovieSceneCompiledDataEntry * OutEntry,const FMovieSceneBinding * ObjectBinding,UMovieSceneTrack * Track,const FTrackGatherParameters & Params,FMovieSceneGatheredCompilerData * OutCompilerData,TSet<FGuid> * OutCompiledSignatures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1471223"></a>

## UMovieSceneCompiledDataManager::ProcessSubTrack

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 297 · prototype

```
void UMovieSceneCompiledDataManager::ProcessSubTrack(FMovieSceneCompiledDataEntry * OutEntry,UMovieSceneSubTrack * SubTrack,const FGuid & ObjectBindingId,const FTrackGatherParameters & Params,FMovieSceneGatheredCompilerData * OutCompilerData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1471224"></a>

## UMovieSceneCompiledDataManager::DestroyData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 299 · prototype

```
void UMovieSceneCompiledDataManager::DestroyData(FMovieSceneCompiledDataID DataID)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467702)

<a id="sym-1471225"></a>

## UMovieSceneCompiledDataManager::BeginDestroy

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 301 · prototype

```
void UMovieSceneCompiledDataManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467688)

<a id="sym-1471226"></a>

## UMovieSceneCompiledDataManager::GetEntryPtr

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 305 · function

```
FMovieSceneCompiledDataEntry * UMovieSceneCompiledDataManager::GetEntryPtr(FMovieSceneCompiledDataID DataID)
```

AST · строки 305–309

```
307 Вызывает check(CompiledDataEntries.IsValidIndex(DataID.Value))
308 Возвращает &CompiledDataEntries[DataID.Value]
```

<a id="sym-1471227"></a>

## UMovieSceneCompiledDataManager::GetEntryPtr

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 311 · function

```
const FMovieSceneCompiledDataEntry * UMovieSceneCompiledDataManager::GetEntryPtr(FMovieSceneCompiledDataID DataID) const
```

AST · строки 311–315

```
313 Вызывает check(CompiledDataEntries.IsValidIndex(DataID.Value))
314 Возвращает &CompiledDataEntries[DataID.Value]
```

<a id="sym-1471228"></a>

## UMovieSceneCompiledDataManager::ConsoleVariableSink

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledDataManager.h, строка 317 · prototype

```
void UMovieSceneCompiledDataManager::ConsoleVariableSink()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467691)

<a id="sym-1471229"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::Construct

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledVolatilityManager.h, строка 24 · prototype

```
TUniquePtr<FCompiledDataVolatilityManager> UE::MovieScene::FCompiledDataVolatilityManager::Construct(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467732)

<a id="sym-1471230"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::FCompiledDataVolatilityManager

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledVolatilityManager.h, строка 26 · prototype

```
UE::MovieScene::FCompiledDataVolatilityManager::FCompiledDataVolatilityManager(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467733)

<a id="sym-1471231"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::ConditionalRecompile

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledVolatilityManager.h, строка 28 · prototype

```
bool UE::MovieScene::FCompiledDataVolatilityManager::ConditionalRecompile()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467736)

<a id="sym-1471232"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::HasBeenRecompiled

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledVolatilityManager.h, строка 32 · prototype

```
bool UE::MovieScene::FCompiledDataVolatilityManager::HasBeenRecompiled() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467734)

<a id="sym-1471233"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::HasSequenceBeenRecompiled

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledVolatilityManager.h, строка 34 · prototype

```
bool UE::MovieScene::FCompiledDataVolatilityManager::HasSequenceBeenRecompiled(FMovieSceneCompiledDataID DataID,FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467735)

<a id="sym-1471234"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::UpdateCachedSignatures

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompiledVolatilityManager.h, строка 36 · prototype

```
void UE::MovieScene::FCompiledDataVolatilityManager::UpdateCachedSignatures()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467737)

<a id="sym-1471235"></a>

## MovieSceneSegmentCompiler::EvaluateNearestSegment

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompilerRules.h, строка 15 · prototype

```
TOptional<FMovieSceneSegment> MovieSceneSegmentCompiler::EvaluateNearestSegment(const TRange<FFrameNumber> & Range,const FMovieSceneSegment * PreviousSegment,const FMovieSceneSegment * NextSegment)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467738)

<a id="sym-1471236"></a>

## MovieSceneSegmentCompiler::AlwaysEvaluateSection

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompilerRules.h, строка 17 · prototype

```
bool MovieSceneSegmentCompiler::AlwaysEvaluateSection(const FMovieSceneSectionData & InSectionData)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467739)

<a id="sym-1471237"></a>

## MovieSceneSegmentCompiler::FilterOutUnderlappingSections

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompilerRules.h, строка 19 · prototype

```
void MovieSceneSegmentCompiler::FilterOutUnderlappingSections(FSegmentBlendData & BlendData)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467740)

<a id="sym-1471238"></a>

## MovieSceneSegmentCompiler::ChooseLowestRowIndex

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompilerRules.h, строка 21 · prototype

```
void MovieSceneSegmentCompiler::ChooseLowestRowIndex(FSegmentBlendData & BlendData)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467741)

<a id="sym-1471239"></a>

## MovieSceneSegmentCompiler::BlendSegmentLegacySectionOrder

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompilerRules.h, строка 24 · prototype

```
void MovieSceneSegmentCompiler::BlendSegmentLegacySectionOrder(FSegmentBlendData & BlendData)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467742)

Комментарий исходника

```
Reduces the evaluated sections to only the section that resides last in the source data. Legacy behaviour from various track instances.
```

<a id="sym-1471240"></a>

## FDefaultTrackRowSegmentBlender::Blend

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompilerRules.h, строка 30 · function

```
void FDefaultTrackRowSegmentBlender::Blend(FSegmentBlendData & BlendData) const
```

Передаёт управление MovieSceneSegmentCompiler::FilterOutUnderlappingSections с аргументами BlendData. Сам вызов записан как отдельная инструкция.

AST · строки 30–34

```
33 Вызывает MovieSceneSegmentCompiler::FilterOutUnderlappingSections(BlendData)
```

<a id="sym-1471241"></a>

## FEvaluateNearestSegmentBlender::FEvaluateNearestSegmentBlender

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompilerRules.h, строка 40 · function

```
FEvaluateNearestSegmentBlender::FEvaluateNearestSegmentBlender()
```

Выполняет присваивание bCanFillEmptySpace из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в bCanFillEmptySpace значение true
```

<a id="sym-1471242"></a>

## FEvaluateNearestSegmentBlender::InsertEmptySpace

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompilerRules.h, строка 45 · function

```
TOptional<FMovieSceneSegment> FEvaluateNearestSegmentBlender::InsertEmptySpace(const TRange<FFrameNumber> & Range,const FMovieSceneSegment * PreviousSegment,const FMovieSceneSegment * NextSegment) const
```

Возвращает результат MovieSceneSegmentCompiler::EvaluateNearestSegment с аргументами Range, PreviousSegment, NextSegment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает MovieSceneSegmentCompiler::EvaluateNearestSegment(Range, PreviousSegment, NextSegment)
```

<a id="sym-1471243"></a>

## FMovieSceneAdditiveCameraTrackBlender::Blend

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompilerRules.h, строка 53 · function

```
void FMovieSceneAdditiveCameraTrackBlender::Blend(FSegmentBlendData & BlendData) const
```

Передаёт управление BlendData.Sort с аргументами SortByStartTime. Сам вызов записан как отдельная инструкция.

AST · строки 53–57

```
56 Вызывает BlendData.Sort(SortByStartTime)
```

<a id="sym-1471244"></a>

## FMovieSceneAdditiveCameraTrackBlender::SortByStartTime

Source/Runtime/MovieScene/Public/Compilation/MovieSceneCompilerRules.h, строка 61 · prototype

```
bool FMovieSceneAdditiveCameraTrackBlender::SortByStartTime(const FMovieSceneSectionData & A,const FMovieSceneSectionData & B)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467753)

<a id="sym-1471245"></a>

## FMovieSceneDeterminismFence::FMovieSceneDeterminismFence

Source/Runtime/MovieScene/Public/Compilation/MovieSceneDeterminismFence.h, строка 15 · function

```
FMovieSceneDeterminismFence::FMovieSceneDeterminismFence()
```

AST · строки 15–17

```
16 Инициализирует — : bInclusive(false)
17 Пустое тело функции.
```

<a id="sym-1471246"></a>

## FMovieSceneDeterminismFence::FMovieSceneDeterminismFence

Source/Runtime/MovieScene/Public/Compilation/MovieSceneDeterminismFence.h, строка 19 · function

```
FMovieSceneDeterminismFence::FMovieSceneDeterminismFence(FFrameNumber InFrameNumber,bool bInInclusive=false)
```

AST · строки 19–22

```
20 Инициализирует — : FrameNumber(InFrameNumber) , bInclusive(bInInclusive)
22 Пустое тело функции.
```

<a id="sym-1471247"></a>

## operator ==

Source/Runtime/MovieScene/Public/Compilation/MovieSceneDeterminismFence.h, строка 24 · function

```
bool operator ==(FMovieSceneDeterminismFence A,FMovieSceneDeterminismFence B)
```

AST · строки 24–27

```
26 Возвращает A.FrameNumber == B.FrameNumber && A.bInclusive == B.bInclusive
```

<a id="sym-1471248"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::FSortedSection::FSortedSection

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 33 · function

```
UE::MovieScene::FEvaluationTreePopulationRules::FSortedSection::FSortedSection(const UMovieSceneSection & InSection,int32 InSectionIndex)
```

AST · строки 33–33

```
33 Инициализирует — : Section(InSection), Index(InSectionIndex)
33 Пустое тело функции.
```

<a id="sym-1471249"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::FSortedSection::Row

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 35 · function

```
int32 UE::MovieScene::FEvaluationTreePopulationRules::FSortedSection::Row() const
```

Возвращает результат Section.GetRowIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает Section.GetRowIndex()
```

<a id="sym-1471250"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::FSortedSection::OverlapPriority

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 36 · function

```
int32 UE::MovieScene::FEvaluationTreePopulationRules::FSortedSection::OverlapPriority() const
```

Возвращает результат Section.GetOverlapPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Section.GetOverlapPriority()
```

<a id="sym-1471251"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::FSortedSection::SortByOverlapPriorityAndRow

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 40 · function

```
bool UE::MovieScene::FEvaluationTreePopulationRules::FSortedSection::SortByOverlapPriorityAndRow(const FSortedSection & A,const FSortedSection & B)
```

AST · строки 40–47

```
42 Если (A.Row() == B.Row())
44   Возвращает A.OverlapPriority() > B.OverlapPriority()
46 Возвращает A.Row() < B.Row()
```

<a id="sym-1471252"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::Blended

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 55 · prototype

```
void UE::MovieScene::FEvaluationTreePopulationRules::Blended(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467744)

Комментарий исходника

```
Adds all active and non-empty sections to the evaluation tree.
```

<a id="sym-1471253"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::Blended

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 60 · prototype

```
void UE::MovieScene::FEvaluationTreePopulationRules::Blended(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree,FSectionSortPredicate Predicate)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467745)

Комментарий исходника

```
As above, but with custom sorting for the sections before they're added to the evaluation tree.
```

<a id="sym-1471254"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::HighPass

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 67 · prototype

```
void UE::MovieScene::FEvaluationTreePopulationRules::HighPass(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467746)

Комментарий исходника

```
Adds active and non-empty sections to the evaluation tree based on priority: top rows have priority over bottom rows,
and overlapping sections have priority over underlapped sections.
Sections that have a valid blend type are always added to the tree.
```

<a id="sym-1471255"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::HighPassPerRow

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 74 · prototype

```
void UE::MovieScene::FEvaluationTreePopulationRules::HighPassPerRow(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467747)

Комментарий исходника

```
Adds active and non-empty sections to the evaluation tree based on priority: overlapping sections have priority over 
underlapped sections.
Sections that have a valid blend type are always added to the tree.
```

<a id="sym-1471256"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustom

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 81 · prototype

```
void UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustom(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree,FSectionSortPredicate Predicate)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467748)

Комментарий исходника

```
Adds active and non-empty sections to the evaluation tree based on the priority defined in the given predicate.
For any time range, only the first section (based on the given predicate's sorting) will be added to the evaluation tree, and others will be discarded.
Sections that have a valid blend type are always added to the tree.
```

<a id="sym-1471257"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustomPerRow

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 88 · prototype

```
void UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustomPerRow(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree,FSectionSortPredicate Predicate)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467750)

Комментарий исходника

```
Adds active and non-empty sections to the evaluation tree based on the priority defined in the given predicate.
For any time range, only the first section of each row (based on the given predicate's sorting) will be added to the evaluation tree, and others will be discarded.
Sections that have a valid blend type are always added to the tree.
```

<a id="sym-1471258"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::PopulateNearestSection

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 93 · prototype

```
void UE::MovieScene::FEvaluationTreePopulationRules::PopulateNearestSection(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467752)

Комментарий исходника

```
Runs the logic to populate empty ranges in the field with the nearest section
```

<a id="sym-1471259"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::SortSections

Source/Runtime/MovieScene/Public/Compilation/MovieSceneEvaluationTreePopulationRules.h, строка 96 · prototype

```
void UE::MovieScene::FEvaluationTreePopulationRules::SortSections(TArrayView<UMovieSceneSection * const> Sections,TArray<FSortedSection,TInlineAllocator<16>> & SortedSections,FSectionSortPredicate Predicate)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467743)

<a id="sym-1471260"></a>

## FMovieSceneSectionData::FMovieSceneSectionData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 24 · function

```
FMovieSceneSectionData::FMovieSceneSectionData()
```

AST · строки 24–26

```
25 Инициализирует — : Section(nullptr), TemplateIndex(INDEX_NONE), Flags(ESectionEvaluationFlags::None)
26 Пустое тело функции.
```

<a id="sym-1471261"></a>

## FMovieSceneSectionData::FMovieSceneSectionData

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 29 · function

```
FMovieSceneSectionData::FMovieSceneSectionData(const UMovieSceneSection * InSection,int32 InTemplateIndex,ESectionEvaluationFlags InFlags)
```

AST · строки 29–31

```
30 Инициализирует — : Section(InSection), TemplateIndex(InTemplateIndex), Flags(InFlags)
31 Пустое тело функции.
```

<a id="sym-1471262"></a>

## FSegmentBlendData::AddToSegment

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 53 · function

```
void FSegmentBlendData::AddToSegment(FMovieSceneSegment & Segment) const
```

AST · строки 53–59

```
55 Перебор — for (const FMovieSceneSectionData& SectionData : *this)
57   Вызывает Segment.Impls.Add(FSectionEvaluationData(SectionData.TemplateIndex, SectionData.Flags))
```

<a id="sym-1471263"></a>

## FMovieSceneTrackRowSegmentBlender::~FMovieSceneTrackRowSegmentBlender

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 73 · prototype

```
FMovieSceneTrackRowSegmentBlender::~FMovieSceneTrackRowSegmentBlender()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471264"></a>

## FMovieSceneTrackRowSegmentBlender::Blend

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 80 · function

```
void FMovieSceneTrackRowSegmentBlender::Blend(FSegmentBlendData & BlendData) const
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-1471265"></a>

## FMovieSceneTrackSegmentBlender::FMovieSceneTrackSegmentBlender

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 91 · function

```
FMovieSceneTrackSegmentBlender::FMovieSceneTrackSegmentBlender()
```

AST · строки 91–95

```
93 Записывает в bCanFillEmptySpace значение false
94 Записывает в bAllowEmptySegments значение false
```

<a id="sym-1471266"></a>

## FMovieSceneTrackSegmentBlender::~FMovieSceneTrackSegmentBlender

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 97 · prototype

```
FMovieSceneTrackSegmentBlender::~FMovieSceneTrackSegmentBlender()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471267"></a>

## FMovieSceneTrackSegmentBlender::AllowEmptySegments

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 103 · function

```
bool FMovieSceneTrackSegmentBlender::AllowEmptySegments() const
```

AST · строки 103–106

```
105 Возвращает bAllowEmptySegments
```

<a id="sym-1471268"></a>

## FMovieSceneTrackSegmentBlender::CanFillEmptySpace

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 112 · function

```
bool FMovieSceneTrackSegmentBlender::CanFillEmptySpace() const
```

AST · строки 112–115

```
114 Возвращает bCanFillEmptySpace
```

<a id="sym-1471269"></a>

## FMovieSceneTrackSegmentBlender::InsertEmptySpace

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 126 · function

```
TOptional<FMovieSceneSegment> FMovieSceneTrackSegmentBlender::InsertEmptySpace(const TRange<FFrameNumber> & Range,const FMovieSceneSegment * PreviousSegment,const FMovieSceneSegment * NextSegment) const
```

AST · строки 126–129

```
128 Возвращает TOptional<FMovieSceneSegment>()
```

<a id="sym-1471270"></a>

## FMovieSceneTrackSegmentBlender::Blend

Source/Runtime/MovieScene/Public/Compilation/MovieSceneSegmentCompiler.h, строка 136 · function

```
void FMovieSceneTrackSegmentBlender::Blend(FSegmentBlendData & BlendData) const
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-1471271"></a>

## FMovieSceneInterrogationKey::FMovieSceneInterrogationKey

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 26 · function

```
FMovieSceneInterrogationKey::FMovieSceneInterrogationKey(FMovieSceneAnimTypeID InAnimTypeID)
```

AST · строки 26–28

```
27 Инициализирует — : AnimTypeID(InAnimTypeID)
28 Пустое тело функции.
```

<a id="sym-1471272"></a>

## operator ==

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 30 · function

```
bool operator ==(FMovieSceneInterrogationKey A,FMovieSceneInterrogationKey B)
```

Результат определяет оператор == для левого операнда A.AnimTypeID и правого операнда B.AnimTypeID.

AST · строки 30–33

```
32 Возвращает A.AnimTypeID == B.AnimTypeID
```

<a id="sym-1471273"></a>

## operator !=

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 34 · function

```
bool operator !=(FMovieSceneInterrogationKey A,FMovieSceneInterrogationKey B)
```

Результат определяет оператор != для левого операнда A.AnimTypeID и правого операнда B.AnimTypeID.

AST · строки 34–37

```
36 Возвращает A.AnimTypeID != B.AnimTypeID
```

<a id="sym-1471274"></a>

## FMovieSceneInterrogationKey::GetTransformInterrogationKey

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 43 · prototype

```
FMovieSceneInterrogationKey FMovieSceneInterrogationKey::GetTransformInterrogationKey()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469902)

Комментарий исходника

```
Access the interrogation key for transform data - any interrogation data stored with this key is guaranteed to be of type 'FTransform'
to be used by various editors and sections that reference transforms
```

<a id="sym-1471275"></a>

## IMovieSceneInterrogationToken::IMovieSceneInterrogationToken

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 50 · function

```
IMovieSceneInterrogationToken::IMovieSceneInterrogationToken(FMovieSceneInterrogationKey InKey)
```

AST · строки 50–50

```
50 Инициализирует — : Key(InKey)
50 Пустое тело функции.
```

<a id="sym-1471276"></a>

## TMovieSceneInterrogationToken::TMovieSceneInterrogationToken

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 58 · function

```
TMovieSceneInterrogationToken::TMovieSceneInterrogationToken(U && In,FMovieSceneInterrogationKey InKey)
```

AST · строки 58–62

```
59 Инициализирует — : IMovieSceneInterrogationToken(InKey) , Data(Forward<U>(In))
61 Пустое тело функции.
```

<a id="sym-1471277"></a>

## FMovieSceneInterrogationData::Add

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 76 · function

```
void FMovieSceneInterrogationData::Add(T && InData,FMovieSceneInterrogationKey Key)
```

AST · строки 76–79

```
78 Вызывает TokenData.Add(TMovieSceneInterrogationToken<typename TDecay<T>::Type>(Forward<T>(InData), Key))
```

<a id="sym-1471278"></a>

## FMovieSceneInterrogationData::Iterate

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 83 · function

```
TArray<TInlineValue<IMovieSceneInterrogationToken>>::TConstIterator FMovieSceneInterrogationData::Iterate() const
```

Возвращает результат TokenData.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TokenData.CreateConstIterator()
```

<a id="sym-1471279"></a>

## FMovieSceneInterrogationData::Iterate

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 93 · function

```
TMovieSceneInterrogationIterator<T> FMovieSceneInterrogationData::Iterate(FMovieSceneInterrogationKey Key) const
```

AST · строки 93–96

```
95 Возвращает TMovieSceneInterrogationIterator<T>(*this, Key)
```

<a id="sym-1471280"></a>

## FMovieSceneInterrogationData::Finalize

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 98 · prototype

```
void FMovieSceneInterrogationData::Finalize(const FMovieSceneContext & Context,UObject * BindingOverride)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469900)

<a id="sym-1471281"></a>

## FMovieSceneInterrogationData::GetAccumulator

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 100 · prototype

```
FMovieSceneBlendingAccumulator & FMovieSceneInterrogationData::GetAccumulator()
```

[Разбор связанной реализации](symbols-1470.md#sym-1469901)

<a id="sym-1471282"></a>

## TMovieSceneInterrogationIterator::TMovieSceneInterrogationIterator

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 115 · function

```
TMovieSceneInterrogationIterator::TMovieSceneInterrogationIterator(const FMovieSceneInterrogationData & InContainer,FMovieSceneInterrogationKey InPredicateKey)
```

AST · строки 115–121

```
116 Инициализирует — : Container(InContainer) , PredicateKey(InPredicateKey) , Index(-1)
120 Вызывает NextElement()
```

<a id="sym-1471283"></a>

## TMovieSceneInterrogationIterator::operator ++

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 123 · function

```
TMovieSceneInterrogationIterator & TMovieSceneInterrogationIterator::operator ++()
```

Границы Ctags · строки 123–127

```
125 Вызывает NextElement()
126 Возвращает *this
```

<a id="sym-1471284"></a>

## TMovieSceneInterrogationIterator::operator *

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 129 · function

```
const DataType & TMovieSceneInterrogationIterator::operator *() const
```

Границы Ctags · строки 129–132

```
131 Возвращает static_cast<const TMovieSceneInterrogationToken<DataType>&>(Container.TokenData[Index].GetValue()).Data
```

<a id="sym-1471285"></a>

## TMovieSceneInterrogationIterator::operator ->

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 134 · function

```
const DataType * TMovieSceneInterrogationIterator::operator ->() const
```

AST · строки 134–137

```
136 Возвращает &static_cast<const TMovieSceneInterrogationToken<DataType>&>(Container.TokenData[Index].GetValue()).Data
```

<a id="sym-1471286"></a>

## TMovieSceneInterrogationIterator::operator bool

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 139 · function

```
TMovieSceneInterrogationIterator::operator bool() const
```

Возвращает результат Container.TokenData.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 139–142

```
141 Возвращает Container.TokenData.IsValidIndex(Index)
```

<a id="sym-1471287"></a>

## TMovieSceneInterrogationIterator::operator !

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 144 · function

```
bool TMovieSceneInterrogationIterator::operator !() const
```

AST · строки 144–147

```
146 Возвращает !(bool)*this
```

<a id="sym-1471288"></a>

## operator ==

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 149 · function

```
bool operator ==(const TMovieSceneInterrogationIterator & LHS,const TMovieSceneInterrogationIterator & RHS)
```

AST · строки 149–149

```
149 Возвращает &LHS.Container == &RHS.Container && LHS.Index == RHS.Index
```

<a id="sym-1471289"></a>

## operator !=

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 150 · function

```
bool operator !=(const TMovieSceneInterrogationIterator & LHS,const TMovieSceneInterrogationIterator & RHS)
```

AST · строки 150–150

```
150 Возвращает &LHS.Container != &RHS.Container || LHS.Index != RHS.Index
```

<a id="sym-1471290"></a>

## begin

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 152 · function

```
TMovieSceneInterrogationIterator<DataType> begin(const TMovieSceneInterrogationIterator<DataType> & In)
```

AST · строки 152–152

```
152 Возвращает In
```

<a id="sym-1471291"></a>

## end

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 153 · function

```
TMovieSceneInterrogationIterator<DataType> end(const TMovieSceneInterrogationIterator<DataType> & In)
```

AST · строки 153–153

```
153 Объявляет — TMovieSceneInterrogationIterator<DataType> New = In;
153 Записывает в New.Index значение -1
153 Возвращает New
```

<a id="sym-1471292"></a>

## TMovieSceneInterrogationIterator::NextElement

Source/Runtime/MovieScene/Public/Compilation/MovieSceneTemplateInterrogation.h, строка 155 · function

```
void TMovieSceneInterrogationIterator::NextElement()
```

AST · строки 155–169

```
157 Цикл с условием — while (Container.TokenData.IsValidIndex(++Index))
159   Если (!PredicateKey.IsSet() || Container.TokenData[Index]->Key == PredicateKey)
161     Выходит из ближайшего цикла или switch — break;
165 Если (!Container.TokenData.IsValidIndex(Index))
167   Записывает в Index значение -1
```

<a id="sym-1471293"></a>

## UMovieSceneCondition::EvaluateCondition

Source/Runtime/MovieScene/Public/Conditions/MovieSceneCondition.h, строка 94 · prototype

```
bool UMovieSceneCondition::EvaluateCondition(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467754)

Комментарий исходника

```
Called by Sequencer code to evaluate this condition, passing relevant context. Note that BindingGuid will be invalid for conditions on global sections/tracks.
```

<a id="sym-1471294"></a>

## UMovieSceneCondition::ComputeCacheKey

Source/Runtime/MovieScene/Public/Conditions/MovieSceneCondition.h, строка 100 · prototype

```
uint32 UMovieSceneCondition::ComputeCacheKey(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * EntityOwner) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467755)

Комментарий исходника

```
Called by Sequencer to compute a cache key for this condition given the passed in context.
 By default, this key will be computed based on the Binding Scope, and if relevant, the binding and entity owner.
If a condition returns the same cache key given the same or different contexts, it will not be rechecked, and a cached value may be used.
```

<a id="sym-1471295"></a>

## UMovieSceneCondition::CanCacheResult

Source/Runtime/MovieScene/Public/Conditions/MovieSceneCondition.h, строка 102 · prototype

```
bool UMovieSceneCondition::CanCacheResult(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467762)

<a id="sym-1471296"></a>

## UMovieSceneCondition::GetConditionScope

Source/Runtime/MovieScene/Public/Conditions/MovieSceneCondition.h, строка 104 · prototype

```
EMovieSceneConditionScope UMovieSceneCondition::GetConditionScope() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467763)

<a id="sym-1471297"></a>

## UMovieSceneCondition::BP_EvaluateCondition

Source/Runtime/MovieScene/Public/Conditions/MovieSceneCondition.h, строка 118 · prototype

```
bool UMovieSceneCondition::BP_EvaluateCondition(const FMovieSceneConditionContext & ConditionContext) const
```

Явное объявление · строки 118–118

```
118 Объявляет событие UMovieSceneCondition::BP_EvaluateCondition для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1471298"></a>

## UMovieSceneCondition::EvaluateConditionInternal

Source/Runtime/MovieScene/Public/Conditions/MovieSceneCondition.h, строка 121 · prototype

```
bool UMovieSceneCondition::EvaluateConditionInternal(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467756)

Комментарий исходника

```
Override in native code to implement your condition. Note that BindingGuid will be invalid for conditions on global sections/tracks.
```

<a id="sym-1471299"></a>

## UMovieSceneCondition::BP_GetScope

Source/Runtime/MovieScene/Public/Conditions/MovieSceneCondition.h, строка 125 · prototype

```
EMovieSceneConditionScope UMovieSceneCondition::BP_GetScope() const
```

Явное объявление · строки 125–125

```
125 Событие UMovieSceneCondition::BP_GetScope допускает переопределение в Blueprint. Нативная точка реализации — BP_GetScope_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1468.md#sym-1467758)

<a id="sym-1471300"></a>

## UMovieSceneCondition::GetScopeInternal

Source/Runtime/MovieScene/Public/Conditions/MovieSceneCondition.h, строка 128 · prototype

```
EMovieSceneConditionScope UMovieSceneCondition::GetScopeInternal() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467759)

Комментарий исходника

```
Returns the scope of the condition, which determines whether the condition needs to be re-evaluated for different bindings or entities in the Sequence.
```

<a id="sym-1471301"></a>

## UMovieSceneCondition::BP_GetCheckFrequency

Source/Runtime/MovieScene/Public/Conditions/MovieSceneCondition.h, строка 132 · prototype

```
EMovieSceneConditionCheckFrequency UMovieSceneCondition::BP_GetCheckFrequency() const
```

Явное объявление · строки 132–132

```
132 Событие UMovieSceneCondition::BP_GetCheckFrequency допускает переопределение в Blueprint. Нативная точка реализации — BP_GetCheckFrequency_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1468.md#sym-1467760)

<a id="sym-1471302"></a>

## UMovieSceneCondition::GetCheckFrequencyInternal

Source/Runtime/MovieScene/Public/Conditions/MovieSceneCondition.h, строка 135 · prototype

```
EMovieSceneConditionCheckFrequency UMovieSceneCondition::GetCheckFrequencyInternal() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467761)

Комментарий исходника

```
Returns the check frequency of the condition, which determines whether the condition result can change during playback and needs to get re-evaluated.
```

<a id="sym-1471303"></a>

## UMovieSceneGroupCondition::ComputeCacheKey

Source/Runtime/MovieScene/Public/Conditions/MovieSceneGroupCondition.h, строка 51 · prototype

```
UE_API uint32 UMovieSceneGroupCondition::ComputeCacheKey(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * EntityOwner) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467764)

Комментарий исходника

```
Cache Key overridden to combine cache keys of sub conditions
```

<a id="sym-1471304"></a>

## UMovieSceneGroupCondition::EvaluateConditionInternal

Source/Runtime/MovieScene/Public/Conditions/MovieSceneGroupCondition.h, строка 56 · prototype

```
UE_API bool UMovieSceneGroupCondition::EvaluateConditionInternal(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467765)

Комментарий исходника

```
UMovieSceneCondition overrides
```

<a id="sym-1471305"></a>

## UMovieSceneGroupCondition::CanCacheResult

Source/Runtime/MovieScene/Public/Conditions/MovieSceneGroupCondition.h, строка 58 · prototype

```
UE_API bool UMovieSceneGroupCondition::CanCacheResult(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467766)

<a id="sym-1471306"></a>

## UE::MovieScene::Private::CountTrailingZeros

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 32 · function

```
uint32 UE::MovieScene::Private::CountTrailingZeros(uint8 In)
```

AST · строки 32–36

```
34 Объявляет — const uint32 X = 0xFFFFFF00 | uint32(In);
35 Возвращает FMath::CountTrailingZeros(X)
```

<a id="sym-1471307"></a>

## UE::MovieScene::Private::CountTrailingZeros

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 37 · function

```
uint32 UE::MovieScene::Private::CountTrailingZeros(uint16 In)
```

AST · строки 37–41

```
39 Объявляет — const uint32 X = 0xFFFF0000 | uint32(In);
40 Возвращает FMath::CountTrailingZeros(X)
```

<a id="sym-1471308"></a>

## UE::MovieScene::Private::CountTrailingZeros

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 42 · function

```
uint32 UE::MovieScene::Private::CountTrailingZeros(uint32 In)
```

Возвращает результат FMath::CountTrailingZeros с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FMath::CountTrailingZeros(In)
```

<a id="sym-1471309"></a>

## UE::MovieScene::Private::CountTrailingZeros

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 46 · function

```
uint32 UE::MovieScene::Private::CountTrailingZeros(uint64 In)
```

AST · строки 46–49

```
48 Возвращает static_cast<uint32>(FMath::CountTrailingZeros64(In))
```

<a id="sym-1471310"></a>

## UE::MovieScene::Private::CountBits

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 52 · function

```
int32 UE::MovieScene::Private::CountBits(T In)
```

AST · строки 52–62

```
54 Если (sizeof(T) > 4)
56   Возвращает FMath::CountBits64(In)
58 Иначе
60   Возвращает FMath::CountBits(In)
```

<a id="sym-1471311"></a>

## UE::MovieScene::Private::BitOffsetToLowBitMask

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 66 · function

```
T UE::MovieScene::Private::BitOffsetToLowBitMask(U BitOffset)
```

AST · строки 66–71

```
68 Объявляет — constexpr T One(1);
69 Объявляет — const T Index = static_cast<T>(BitOffset);
70 Возвращает (One << Index)-One
```

<a id="sym-1471312"></a>

## UE::MovieScene::Private::BitOffsetToHighBitMask

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 75 · function

```
T UE::MovieScene::Private::BitOffsetToHighBitMask(U BitOffset)
```

AST · строки 75–78

```
77 Возвращает ~BitOffsetToLowBitMask<T>(BitOffset)
```

<a id="sym-1471313"></a>

## UE::MovieScene::TFixedSparseBitSet::TFixedSparseBitSet

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 99 · function

```
UE::MovieScene::TFixedSparseBitSet::TFixedSparseBitSet()
```

AST · строки 99–101

```
100 Инициализирует — : BucketHash(0)
101 Пустое тело функции.
```

<a id="sym-1471314"></a>

## UE::MovieScene::TFixedSparseBitSet::TFixedSparseBitSet

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 104 · function

```
UE::MovieScene::TFixedSparseBitSet::TFixedSparseBitSet(StorageArgs &&...Storage)
```

AST · строки 104–107

```
105 Инициализирует — : Buckets(Forward<StorageArgs>(Storage)...) , BucketHash(0)
107 Пустое тело функции.
```

<a id="sym-1471315"></a>

## UE::MovieScene::TFixedSparseBitSet::TFixedSparseBitSet

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 109 · prototype

```
UE::MovieScene::TFixedSparseBitSet::TFixedSparseBitSet(const TFixedSparseBitSet &)
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471316"></a>

## UE::MovieScene::TFixedSparseBitSet::operator =

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 110 · prototype

```
TFixedSparseBitSet & UE::MovieScene::TFixedSparseBitSet::operator =(const TFixedSparseBitSet &)
```

Явное объявление · строки 110–110

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1471317"></a>

## UE::MovieScene::TFixedSparseBitSet::TFixedSparseBitSet

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 112 · prototype

```
UE::MovieScene::TFixedSparseBitSet::TFixedSparseBitSet(TFixedSparseBitSet &&)
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471318"></a>

## UE::MovieScene::TFixedSparseBitSet::operator =

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 113 · prototype

```
TFixedSparseBitSet & UE::MovieScene::TFixedSparseBitSet::operator =(TFixedSparseBitSet &&)
```

Явное объявление · строки 113–113

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1471319"></a>

## UE::MovieScene::TFixedSparseBitSet::CopyTo

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 116 · function

```
void UE::MovieScene::TFixedSparseBitSet::CopyTo(TFixedSparseBitSet<OtherHashType,OtherStorageType> & Other) const
```

AST · строки 116–124

```
118 Операция — static_assert(TFixedSparseBitSet<OtherHashType, OtherStorageType>::BucketSize == BucketSize, "Cannot copy sparse bitsets of different bucket sizes");
121 Объявляет — const uint32 NumBuckets = Private::CountBits(Other.BucketHash);
122 Вызывает Other.Buckets.SetNum(NumBuckets)
123 Вызывает CopyToUnsafe(Other, NumBuckets)
```

<a id="sym-1471320"></a>

## UE::MovieScene::TFixedSparseBitSet::CopyToUnsafe

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 128 · function

```
void UE::MovieScene::TFixedSparseBitSet::CopyToUnsafe(TFixedSparseBitSet<OtherHashType,OtherStorageType> & Other,uint32 OtherBucketCapacity) const
```

AST · строки 128–140

```
130 Операция — static_assert(TFixedSparseBitSet<OtherHashType, OtherStorageType>::BucketSize == BucketSize, "Cannot copy sparse bitsets of different bucket sizes");
132 Объявляет — const uint32 ThisNumBuckets = this->NumBuckets();
133 Вызывает checkf(OtherBucketCapacity >= ThisNumBuckets, TEXT("Attempting to copy a sparse bitset without enough capacity in the destination (%d, required %d)"), OtherBucketCapacity, ThisNumBuckets)
136 Записывает в Other.BucketHash значение this->BucketHash
139 Вызывает FMemory::Memcpy(Other.Buckets.GetData(), this->Buckets.Storage.GetData(), sizeof(typename BucketStorage::BucketType)*ThisNumBuckets)
```

<a id="sym-1471321"></a>

## UE::MovieScene::TFixedSparseBitSet::operator |=

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 142 · function

```
TFixedSparseBitSet & UE::MovieScene::TFixedSparseBitSet::operator |=(const TFixedSparseBitSet & Other)
```

Границы Ctags · строки 142–177

```
144 Объявляет — using namespace Private;
146 Объявляет — HashType One(1u);
147 Объявляет — HashType NewHash = Other.BucketHash | BucketHash;
148 Объявляет — HashType OtherHash = Other.BucketHash;
150 Объявляет — uint32 OtherBucketIndex = 0;
151 Объявляет — uint32 OtherBucketBitIndex = Private::CountTrailingZeros(OtherHash);
153 Цикл с условием — while (OtherBucketBitIndex < HashSize)
155   Объявляет — const HashType HashBit = HashType(1) << OtherBucketBitIndex;
156   Объявляет — const uint32 ThisBucketIndex = Private::CountBits(BucketHash & (HashBit-1));
158   Если ((BucketHash & HashBit) == 0)
160     Вызывает Buckets.Insert(Other.Buckets.Get(OtherBucketIndex), ThisBucketIndex)
162   Иначе
164     Обновляет Buckets.Get(ThisBucketIndex) операцией |= с Other.Buckets.Get(OtherBucketIndex)
167   Обновляет BucketHash операцией |= с HashBit
169   Операция — ++OtherBucketIndex
172   Обновляет OtherHash операцией &= с ~(One << OtherBucketBitIndex)
173   Записывает в OtherBucketBitIndex значение Private::CountTrailingZeros(OtherHash)
176 Возвращает *this
```

<a id="sym-1471322"></a>

## UE::MovieScene::TFixedSparseBitSet::NumBuckets

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 182 · function

```
uint32 UE::MovieScene::TFixedSparseBitSet::NumBuckets() const
```

Возвращает результат Private::CountBits с аргументами this->BucketHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает Private::CountBits(this->BucketHash)
```

<a id="sym-1471323"></a>

## UE::MovieScene::TFixedSparseBitSet::CountSetBits

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 187 · function

```
uint32 UE::MovieScene::TFixedSparseBitSet::CountSetBits() const
```

AST · строки 187–196

```
189 Объявляет — uint32 Total = 0;
190 Объявляет — const uint32 TotalNumBuckets = NumBuckets();
191 Цикл — for (uint32 Index = 0; Index < TotalNumBuckets; ++Index)
193   Обновляет Total операцией += с Private::CountBits(Buckets.Get(Index))
195 Возвращает Total
```

<a id="sym-1471324"></a>

## UE::MovieScene::TFixedSparseBitSet::GetMaxNumBits

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 198 · function

```
uint32 UE::MovieScene::TFixedSparseBitSet::GetMaxNumBits() const
```

AST · строки 198–201

```
200 Возвращает MaxNumBits
```

<a id="sym-1471325"></a>

## UE::MovieScene::TFixedSparseBitSet::IsEmpty

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 203 · function

```
bool UE::MovieScene::TFixedSparseBitSet::IsEmpty() const
```

Результат определяет оператор == для левого операнда this->BucketHash и правого операнда 0.

AST · строки 203–206

```
205 Возвращает this->BucketHash == 0
```

<a id="sym-1471326"></a>

## UE::MovieScene::TFixedSparseBitSet::SetBit

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 214 · function

```
ESparseBitSetBitResult UE::MovieScene::TFixedSparseBitSet::SetBit(uint32 BitIndex)
```

AST · строки 214–234

```
216 Вызывает CheckIndex(BitIndex)
218 Объявляет — FBitOffsets Offsets(BucketHash, BitIndex);
221 Если ( (BucketHash & Offsets.HashBit) == 0)
223   Обновляет BucketHash операцией |= с Offsets.HashBit
224   Вызывает Buckets.Insert(Offsets.BitMaskWithinBucket, Offsets.BucketIndex)
225   Возвращает ESparseBitSetBitResult::NewlySet
227 Иначе
227   Если ((Buckets.Get(Offsets.BucketIndex) & Offsets.BitMaskWithinBucket) == 0)
229     Обновляет Buckets.Get(Offsets.BucketIndex) операцией |= с Offsets.BitMaskWithinBucket
230     Возвращает ESparseBitSetBitResult::NewlySet
233 Возвращает ESparseBitSetBitResult::AlreadySet
```

<a id="sym-1471327"></a>

## UE::MovieScene::TFixedSparseBitSet::IsBitSet

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 239 · function

```
bool UE::MovieScene::TFixedSparseBitSet::IsBitSet(uint32 BitIndex) const
```

AST · строки 239–254

```
241 Вызывает CheckIndex(BitIndex)
243 Объявляет — const uint32 Hash = BitIndex / BucketSize;
244 Объявляет — const HashType HashBit = (HashType(1) << Hash);
245 Если (BucketHash & HashBit)
247   Объявляет — const uint32 BucketIndex = Private::CountBits(BucketHash & (HashBit-1));
248   Объявляет — const uint32 ThisBitIndex = (BitIndex-BucketSize*Hash);
249   Объявляет — const BucketType ThisBitMask = BucketType(1u) << ThisBitIndex;
251   Возвращает Buckets.Get(BucketIndex) & ThisBitMask
253 Возвращает false
```

<a id="sym-1471328"></a>

## UE::MovieScene::TFixedSparseBitSet::GetSparseBucketIndex

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 259 · function

```
int32 UE::MovieScene::TFixedSparseBitSet::GetSparseBucketIndex(uint32 BitIndex) const
```

AST · строки 259–288

```
261 Вызывает CheckIndex(BitIndex)
263 Объявляет — const uint32 Hash = BitIndex / BucketSize;
264 Объявляет — const HashType HashBit = (HashType(1) << Hash);
265 Если (BucketHash & HashBit)
267   Объявляет — uint32 BucketIndex = Private::CountBits(BucketHash & (HashBit-1));
269   Объявляет — const uint32 ThisBitIndex = (BitIndex-BucketSize*Hash);
270   Объявляет — const BucketType ThisBitMask = static_cast<BucketType>(BucketType(1u) << ThisBitIndex);
272   Объявляет — BucketType ThisBucket = Buckets.Get(BucketIndex);
273   Если (ThisBucket & ThisBitMask)
276     Объявляет — int32 SparseIndex = Private::CountBits(ThisBucket & (ThisBitMask-1));
279     Цикл с условием — while (BucketIndex > 0)
281       Операция — --BucketIndex
282       Обновляет SparseIndex операцией += с Private::CountBits(Buckets.Get(BucketIndex))
284     Возвращает SparseIndex
287 Возвращает INDEX_NONE
```

<a id="sym-1471329"></a>

## UE::MovieScene::TFixedSparseBitSet::FIterator::FIterator

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 292 · function

```
UE::MovieScene::TFixedSparseBitSet::FIterator::FIterator()
```

AST · строки 292–298

```
293 Инициализирует — : BitSet(nullptr) , BucketBitIndex(0) , IndexWithinBucket(0) , CurrentBucket(0)
297 Пустое тело функции.
```

<a id="sym-1471330"></a>

## UE::MovieScene::TFixedSparseBitSet::FIterator::Begin

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 300 · function

```
FIterator UE::MovieScene::TFixedSparseBitSet::FIterator::Begin(const TFixedSparseBitSet<HashType,BucketStorage> * InBitSet)
```

AST · строки 300–318

```
302 Объявляет — FIterator It;
303 Записывает в It.BitSet значение InBitSet
304 Записывает в It.CurrentBucket значение 0
306 Если (InBitSet->BucketHash != 0)
308   Записывает в It.BucketBitIndex значение Private::CountTrailingZeros(InBitSet->BucketHash)
309   Записывает в It.CurrentBucket значение InBitSet->Buckets.Get(0)
310   Записывает в It.IndexWithinBucket значение Private::CountTrailingZeros(It.CurrentBucket)
312 Иначе
314   Записывает в It.BucketBitIndex значение HashSize
315   Записывает в It.IndexWithinBucket значение 0
317 Возвращает It
```

<a id="sym-1471331"></a>

## UE::MovieScene::TFixedSparseBitSet::FIterator::End

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 319 · function

```
FIterator UE::MovieScene::TFixedSparseBitSet::FIterator::End(const TFixedSparseBitSet<HashType,BucketStorage> * InBitSet)
```

AST · строки 319–327

```
321 Объявляет — FIterator It;
322 Записывает в It.BitSet значение InBitSet
323 Записывает в It.CurrentBucket значение 0
324 Записывает в It.BucketBitIndex значение HashSize
325 Записывает в It.IndexWithinBucket значение 0
326 Возвращает It
```

<a id="sym-1471332"></a>

## UE::MovieScene::TFixedSparseBitSet::FIterator::operator ++

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 329 · function

```
void UE::MovieScene::TFixedSparseBitSet::FIterator::operator ++()
```

AST · строки 329–365

```
331 Объявляет — using namespace Private;
334 Записывает в CurrentBucket значение CurrentBucket & (CurrentBucket - 1)
336 Если (CurrentBucket != 0)
338   Записывает в IndexWithinBucket значение CountTrailingZeros(CurrentBucket)
340 Иначе
343   Если (BucketBitIndex == HashSize-1)
345     Записывает в IndexWithinBucket значение 0
346     Записывает в BucketBitIndex значение HashSize
347     Завершает вызов без значения
350   Объявляет — HashType UnvisitedBucketBitMask = BitOffsetToHighBitMask<HashType>(BucketBitIndex+1);
351   Записывает в BucketBitIndex значение CountTrailingZeros(HashType(BitSet->BucketHash & UnvisitedBucketBitMask))
354   Если (BucketBitIndex == HashSize)
356     Записывает в IndexWithinBucket значение 0
358   Иначе
360     Объявляет — const uint8 NextBucketIndex = Private::CountBits(BitSet->BucketHash & BitOffsetToLowBitMask<HashType>(BucketBitIndex));
361     Записывает в CurrentBucket значение BitSet->Buckets.Get(NextBucketIndex)
362     Записывает в IndexWithinBucket значение CountTrailingZeros(CurrentBucket)
```

<a id="sym-1471333"></a>

## UE::MovieScene::TFixedSparseBitSet::FIterator::operator *

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 367 · function

```
int32 UE::MovieScene::TFixedSparseBitSet::FIterator::operator *() const
```

AST · строки 367–370

```
369 Возвращает BucketSize*BucketBitIndex + IndexWithinBucket
```

<a id="sym-1471334"></a>

## UE::MovieScene::TFixedSparseBitSet::FIterator::operator bool

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 372 · function

```
UE::MovieScene::TFixedSparseBitSet::FIterator::operator bool() const
```

Результат определяет оператор < для левого операнда BucketBitIndex и правого операнда HashSize.

Границы Ctags · строки 372–375

```
374 Возвращает BucketBitIndex < HashSize
```

<a id="sym-1471335"></a>

## UE::MovieScene::TFixedSparseBitSet::operator ==

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 377 · function

```
bool UE::MovieScene::TFixedSparseBitSet::operator ==(const FIterator & A,const FIterator & B)
```

AST · строки 377–380

```
379 Возвращает A.BitSet == B.BitSet && A.BucketBitIndex == B.BucketBitIndex && A.IndexWithinBucket == B.IndexWithinBucket
```

<a id="sym-1471336"></a>

## UE::MovieScene::TFixedSparseBitSet::operator !=

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 381 · function

```
bool UE::MovieScene::TFixedSparseBitSet::operator !=(const FIterator & A,const FIterator & B)
```

AST · строки 381–384

```
383 Возвращает !(A == B)
```

<a id="sym-1471337"></a>

## UE::MovieScene::begin

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 394 · function

```
FIterator UE::MovieScene::begin(const TFixedSparseBitSet<HashType,BucketStorage> & In)
```

Возвращает результат FIterator::Begin с аргументами &In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает FIterator::Begin(&In)
```

<a id="sym-1471338"></a>

## UE::MovieScene::end

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 395 · function

```
FIterator UE::MovieScene::end(const TFixedSparseBitSet<HashType,BucketStorage> & In)
```

Возвращает результат FIterator::End с аргументами &In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–395

```
395 Возвращает FIterator::End(&In)
```

<a id="sym-1471339"></a>

## UE::MovieScene::TFixedSparseBitSet::CheckIndex

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 402 · function

```
void UE::MovieScene::TFixedSparseBitSet::CheckIndex(uint32 BitIndex) const
```

AST · строки 402–405

```
404 Вызывает checkfSlow(BitIndex < MaxNumBits, TEXT("Invalid index (%d) specified for a sparse bitset of maximum size (%d)"), BitIndex, MaxNumBits)
```

<a id="sym-1471340"></a>

## UE::MovieScene::TFixedSparseBitSet::FBitOffsets::FBitOffsets

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 412 · function

```
UE::MovieScene::TFixedSparseBitSet::FBitOffsets::FBitOffsets(HashType InBucketHash,uint32 BitIndex)
```

AST · строки 412–421

```
414 Объявляет — const HashType Hash(BitIndex / BucketSize);
415 Записывает в HashBit значение HashType(1) << Hash
417 Записывает в BucketIndex значение Private::CountBits(InBucketHash & (HashBit-1u))
419 Объявляет — const uint32 ThisBitIndex = (BitIndex-BucketSize*Hash);
420 Записывает в BitMaskWithinBucket значение BucketType(1u) << ThisBitIndex
```

<a id="sym-1471341"></a>

## UE::MovieScene::TDynamicSparseBitSetBucketStorage::Insert

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 437 · function

```
void UE::MovieScene::TDynamicSparseBitSetBucketStorage::Insert(BucketType InitialValue,int32 Index)
```

Передаёт управление Storage.Insert с аргументами InitialValue, Index. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает Storage.Insert(InitialValue, Index)
```

<a id="sym-1471342"></a>

## UE::MovieScene::TDynamicSparseBitSetBucketStorage::GetData

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 442 · function

```
BucketType * UE::MovieScene::TDynamicSparseBitSetBucketStorage::GetData()
```

Возвращает результат Storage.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–442

```
442 Возвращает Storage.GetData()
```

<a id="sym-1471343"></a>

## UE::MovieScene::TDynamicSparseBitSetBucketStorage::Get

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 444 · function

```
BucketType & UE::MovieScene::TDynamicSparseBitSetBucketStorage::Get(int32 Index)
```

Возвращает результат индексирования Storage значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Storage.

Границы Ctags · строки 444–444

```
444 Возвращает Storage[Index]
```

<a id="sym-1471344"></a>

## UE::MovieScene::TDynamicSparseBitSetBucketStorage::Get

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 445 · function

```
BucketType UE::MovieScene::TDynamicSparseBitSetBucketStorage::Get(int32 Index) const
```

Возвращает результат индексирования Storage значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Storage.

AST · строки 445–445

```
445 Возвращает Storage[Index]
```

<a id="sym-1471345"></a>

## UE::MovieScene::TDynamicSparseBitSetBucketStorage::Insert

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 455 · function

```
void UE::MovieScene::TDynamicSparseBitSetBucketStorage::Insert(BucketType InitialValue,int32 Index)
```

Передаёт управление Storage.Insert с аргументами InitialValue, Index. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает Storage.Insert(InitialValue, Index)
```

<a id="sym-1471346"></a>

## UE::MovieScene::TDynamicSparseBitSetBucketStorage::GetData

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 460 · function

```
BucketType * UE::MovieScene::TDynamicSparseBitSetBucketStorage::GetData()
```

Возвращает результат Storage.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–460

```
460 Возвращает Storage.GetData()
```

<a id="sym-1471347"></a>

## UE::MovieScene::TDynamicSparseBitSetBucketStorage::Get

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 462 · function

```
BucketType & UE::MovieScene::TDynamicSparseBitSetBucketStorage::Get(int32 Index)
```

Возвращает результат индексирования Storage значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Storage.

Границы Ctags · строки 462–462

```
462 Возвращает Storage[Index]
```

<a id="sym-1471348"></a>

## UE::MovieScene::TDynamicSparseBitSetBucketStorage::Get

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 463 · function

```
BucketType UE::MovieScene::TDynamicSparseBitSetBucketStorage::Get(int32 Index) const
```

Возвращает результат индексирования Storage значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Storage.

AST · строки 463–463

```
463 Возвращает Storage[Index]
```

<a id="sym-1471349"></a>

## UE::MovieScene::TFixedSparseBitSetBucketStorage::TFixedSparseBitSetBucketStorage

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 471 · function

```
UE::MovieScene::TFixedSparseBitSetBucketStorage::TFixedSparseBitSetBucketStorage()
```

AST · строки 471–473

```
472 Инициализирует — : Storage(nullptr)
473 Пустое тело функции.
```

<a id="sym-1471350"></a>

## UE::MovieScene::TFixedSparseBitSetBucketStorage::TFixedSparseBitSetBucketStorage

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 475 · function

```
UE::MovieScene::TFixedSparseBitSetBucketStorage::TFixedSparseBitSetBucketStorage(BucketType * StoragePtr)
```

AST · строки 475–477

```
476 Инициализирует — : Storage(StoragePtr)
477 Пустое тело функции.
```

<a id="sym-1471351"></a>

## UE::MovieScene::TFixedSparseBitSetBucketStorage::TFixedSparseBitSetBucketStorage

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 479 · prototype

```
UE::MovieScene::TFixedSparseBitSetBucketStorage::TFixedSparseBitSetBucketStorage(const TFixedSparseBitSetBucketStorage &)
```

Явное объявление · строки 479–479

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1471352"></a>

## UE::MovieScene::TFixedSparseBitSetBucketStorage::operator =

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 480 · prototype

```
void UE::MovieScene::TFixedSparseBitSetBucketStorage::operator =(const TFixedSparseBitSetBucketStorage &)
```

Явное объявление · строки 480–480

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1471353"></a>

## UE::MovieScene::TFixedSparseBitSetBucketStorage::TFixedSparseBitSetBucketStorage

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 482 · prototype

```
UE::MovieScene::TFixedSparseBitSetBucketStorage::TFixedSparseBitSetBucketStorage(TFixedSparseBitSetBucketStorage &&)
```

Явное объявление · строки 482–482

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1471354"></a>

## UE::MovieScene::TFixedSparseBitSetBucketStorage::operator =

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 483 · prototype

```
void UE::MovieScene::TFixedSparseBitSetBucketStorage::operator =(TFixedSparseBitSetBucketStorage &&)
```

Явное объявление · строки 483–483

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1471355"></a>

## UE::MovieScene::TFixedSparseBitSetBucketStorage::GetData

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 487 · function

```
BucketType * UE::MovieScene::TFixedSparseBitSetBucketStorage::GetData()
```

AST · строки 487–487

```
487 Возвращает Storage
```

<a id="sym-1471356"></a>

## UE::MovieScene::TFixedSparseBitSetBucketStorage::Get

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 489 · function

```
BucketType & UE::MovieScene::TFixedSparseBitSetBucketStorage::Get(int32 Index)
```

Возвращает результат индексирования Storage значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Storage.

Границы Ctags · строки 489–489

```
489 Возвращает Storage[Index]
```

<a id="sym-1471357"></a>

## UE::MovieScene::TFixedSparseBitSetBucketStorage::Get

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 490 · function

```
BucketType UE::MovieScene::TFixedSparseBitSetBucketStorage::Get(int32 Index) const
```

Возвращает результат индексирования Storage значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Storage.

AST · строки 490–490

```
490 Возвращает Storage[Index]
```

<a id="sym-1471358"></a>

## UE::MovieScene::TDynamicSparseBitSet::GetMaxNumBits

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 505 · function

```
uint32 UE::MovieScene::TDynamicSparseBitSet::GetMaxNumBits() const
```

AST · строки 505–508

```
507 Возвращает MAX_uint32
```

<a id="sym-1471359"></a>

## UE::MovieScene::TDynamicSparseBitSet::SetBit

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 517 · function

```
ESparseBitSetBitResult UE::MovieScene::TDynamicSparseBitSet::SetBit(uint32 Bit)
```

AST · строки 517–542

```
519 Объявляет — const uint32 Bucket = Bit / NumBitsInBucket;
521 Обновляет Bit операцией -= с Bucket*NumBitsInBucket
523 Объявляет — FEntry* EntrPtr = Entries.GetData();
525 Объявляет — const int32 Num = Entries.Num();
526 Цикл — for (int32 EntryIndex = 0; EntryIndex < Num; ++EntryIndex)
528   Если (EntrPtr[EntryIndex].Offset == Bucket)
530     Возвращает EntrPtr[EntryIndex].Bits.SetBit(Bit)
532   Иначе
532     Если (EntrPtr[EntryIndex].Offset > Bucket)
534       Вызывает Entries.InsertUninitialized(EntryIndex)
535       Операция — new(&Entries[EntryIndex]) FEntry(Bucket, Bit)
536       Возвращает ESparseBitSetBitResult::NewlySet
540 Вызывает Entries.Emplace(Bucket, Bit)
541 Возвращает ESparseBitSetBitResult::NewlySet
```

<a id="sym-1471360"></a>

## UE::MovieScene::TDynamicSparseBitSet::IsEmpty

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 548 · function

```
bool UE::MovieScene::TDynamicSparseBitSet::IsEmpty() const
```

AST · строки 548–551

```
550 Возвращает Entries.Num() == 0
```

<a id="sym-1471361"></a>

## UE::MovieScene::TDynamicSparseBitSet::IsBitSet

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 557 · function

```
bool UE::MovieScene::TDynamicSparseBitSet::IsBitSet(uint32 Bit) const
```

AST · строки 557–577

```
559 Объявляет — const uint32 Bucket = Bit / NumBitsInBucket;
561 Объявляет — const FEntry* EntrPtr = Entries.GetData();
563 Объявляет — const int32 Num = Entries.Num();
564 Цикл — for (int32 EntryIndex = 0; EntryIndex < Num; ++EntryIndex)
566   Если (EntrPtr[EntryIndex].Offset == Bucket)
568     Возвращает EntrPtr[EntryIndex].Bits.IsBitSet(Bit)
570   Если (EntrPtr[EntryIndex].Offset > Bucket)
572     Возвращает false
576 Возвращает false
```

<a id="sym-1471362"></a>

## UE::MovieScene::TDynamicSparseBitSet::CountSetBits

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 582 · function

```
uint32 UE::MovieScene::TDynamicSparseBitSet::CountSetBits() const
```

AST · строки 582–590

```
584 Объявляет — uint32 SetBits = 0;
585 Перебор — for (const FEntry& Entry : Entries)
587   Обновляет SetBits операцией += с Entry.Bits.CountSetBits()
589 Возвращает SetBits
```

<a id="sym-1471363"></a>

## UE::MovieScene::TDynamicSparseBitSet::operator |=

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 593 · function

```
TDynamicSparseBitSet<HashType,BucketStorage> & UE::MovieScene::TDynamicSparseBitSet::operator |=(const TDynamicSparseBitSet<HashType,BucketStorage> & Other)
```

Границы Ctags · строки 593–640

```
595 Если (Other.Entries.Num() == 0)
597   Возвращает *this
600 Если (Entries.Num() == 0)
602   Записывает в *this значение Other
603   Возвращает *this
607 Объявляет — int32 ThisIndex = 0;
608 Объявляет — int32 OtherIndex = 0;
610 Цикл с условием — while (OtherIndex < Other.Entries.Num() && Other.Entries[OtherIndex].Offset < Entries[0].Offset)
612   Операция — ++OtherIndex
615 Если (OtherIndex > 0)
617   Вызывает Entries.Insert(Other.Entries.GetData(), OtherIndex, 0)
620 Цикл с условием — while (OtherIndex < Other.Entries.Num() && ThisIndex < Entries.Num())
622   Если (Other.Entries[OtherIndex].Offset < Entries[ThisIndex].Offset)
624     Вызывает Entries.Insert(Other.Entries[OtherIndex], ThisIndex)
625     Операция — ++OtherIndex
627   Иначе
627     Если (Other.Entries[OtherIndex].Offset == Entries[ThisIndex].Offset)
629       Обновляет Entries[ThisIndex].Bits операцией |= с Other.Entries[OtherIndex].Bits
630       Операция — ++OtherIndex
631       Операция — ++ThisIndex
633     Иначе
635       Операция — ++ThisIndex
639 Возвращает *this
```

<a id="sym-1471364"></a>

## UE::MovieScene::TDynamicSparseBitSet::FEntry::FEntry

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 651 · function

```
UE::MovieScene::TDynamicSparseBitSet::FEntry::FEntry(uint32 InOffset)
```

AST · строки 651–654

```
652 Инициализирует — : Offset(InOffset)
653 Пустое тело функции.
```

<a id="sym-1471365"></a>

## UE::MovieScene::TDynamicSparseBitSet::FEntry::FEntry

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 655 · function

```
UE::MovieScene::TDynamicSparseBitSet::FEntry::FEntry(uint32 InOffset,uint32 InBit)
```

AST · строки 655–660

```
656 Инициализирует — : Offset(InOffset)
658 Вызывает checkSlow(InBit < FBucketBitSet::MaxNumBits)
659 Вызывает Bits.SetBit(InBit)
```

<a id="sym-1471366"></a>

## UE::MovieScene::TDynamicSparseBitSet::FIterator::Begin

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 670 · function

```
FIterator UE::MovieScene::TDynamicSparseBitSet::FIterator::Begin(const TDynamicSparseBitSet<HashType,BucketStorage> * InBitSet)
```

AST · строки 670–684

```
672 Объявляет — FIterator It;
673 Записывает в It.Entries значение InBitSet->Entries.GetData()
674 Записывает в It.NumEntries значение InBitSet->Entries.Num()
675 Записывает в It.EntryIndex значение 0
676 Записывает в It.CurrentOffsetInBits значение 0
678 Если (It.NumEntries != 0)
680   Записывает в It.CurrentOffsetInBits значение It.Entries[0].Offset * NumBitsInBucket
681   Записывает в It.BucketIt значение BucketIterator::Begin(&It.Entries[0].Bits)
683 Возвращает It
```

<a id="sym-1471367"></a>

## UE::MovieScene::TDynamicSparseBitSet::FIterator::End

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 685 · function

```
FIterator UE::MovieScene::TDynamicSparseBitSet::FIterator::End(const TDynamicSparseBitSet<HashType,BucketStorage> * InBitSet)
```

AST · строки 685–693

```
687 Объявляет — FIterator It;
688 Записывает в It.Entries значение InBitSet->Entries.GetData()
689 Записывает в It.NumEntries значение InBitSet->Entries.Num()
690 Записывает в It.EntryIndex значение It.NumEntries
691 Записывает в It.CurrentOffsetInBits значение 0
692 Возвращает It
```

<a id="sym-1471368"></a>

## UE::MovieScene::TDynamicSparseBitSet::FIterator::operator ++

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 695 · function

```
void UE::MovieScene::TDynamicSparseBitSet::FIterator::operator ++()
```

AST · строки 695–714

```
697 Объявляет — using namespace Private;
699 Операция — ++BucketIt
700 Если (!BucketIt)
702   Операция — ++EntryIndex
703   Если (EntryIndex < NumEntries)
705     Записывает в CurrentOffsetInBits значение Entries[EntryIndex].Offset * NumBitsInBucket
706     Записывает в BucketIt значение BucketIterator::Begin(&Entries[EntryIndex].Bits)
708   Иначе
710     Записывает в CurrentOffsetInBits значение 0
711     Записывает в BucketIt значение BucketIterator()
```

<a id="sym-1471369"></a>

## UE::MovieScene::TDynamicSparseBitSet::FIterator::operator *

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 716 · function

```
int32 UE::MovieScene::TDynamicSparseBitSet::FIterator::operator *() const
```

AST · строки 716–719

```
718 Возвращает CurrentOffsetInBits + *BucketIt
```

<a id="sym-1471370"></a>

## UE::MovieScene::TDynamicSparseBitSet::FIterator::operator bool

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 721 · function

```
UE::MovieScene::TDynamicSparseBitSet::FIterator::operator bool() const
```

Результат определяет оператор < для левого операнда EntryIndex и правого операнда NumEntries.

Границы Ctags · строки 721–724

```
723 Возвращает EntryIndex < NumEntries
```

<a id="sym-1471371"></a>

## UE::MovieScene::TDynamicSparseBitSet::operator ==

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 726 · function

```
bool UE::MovieScene::TDynamicSparseBitSet::operator ==(const FIterator & A,const FIterator & B)
```

AST · строки 726–729

```
728 Возвращает A.Entries == B.Entries && A.EntryIndex == B.EntryIndex && A.BucketIt == B.BucketIt
```

<a id="sym-1471372"></a>

## UE::MovieScene::TDynamicSparseBitSet::operator !=

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 730 · function

```
bool UE::MovieScene::TDynamicSparseBitSet::operator !=(const FIterator & A,const FIterator & B)
```

AST · строки 730–733

```
732 Возвращает !(A == B)
```

<a id="sym-1471373"></a>

## UE::MovieScene::TDynamicSparseBitSet::FIterator::FIterator

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 735 · prototype

```
UE::MovieScene::TDynamicSparseBitSet::FIterator::FIterator()
```

Явное объявление · строки 735–735

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471374"></a>

## UE::MovieScene::begin

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 746 · function

```
FIterator UE::MovieScene::begin(const TDynamicSparseBitSet<HashType,BucketStorage> & In)
```

Возвращает результат FIterator::Begin с аргументами &In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–746

```
746 Возвращает FIterator::Begin(&In)
```

<a id="sym-1471375"></a>

## UE::MovieScene::end

Source/Runtime/MovieScene/Public/Containers/SparseBitSet.h, строка 747 · function

```
FIterator UE::MovieScene::end(const TDynamicSparseBitSet<HashType,BucketStorage> & In)
```

Возвращает результат FIterator::End с аргументами &In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–747

```
747 Возвращает FIterator::End(&In)
```

<a id="sym-1471376"></a>

## IMovieSceneChannelDecoration::PopulateChannelProxy

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneChannelDecoration.h, строка 32 · function

```
EMovieSceneChannelProxyType IMovieSceneChannelDecoration::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData)
```

AST · строки 32–35

```
34 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-1471377"></a>

## IMovieSceneChannelDecoration::InvalidateDecorationChannelProxy

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneChannelDecoration.h, строка 39 · function

```
void IMovieSceneChannelDecoration::InvalidateDecorationChannelProxy()
```

Выполняет присваивание bDecorationChannelProxyDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bDecorationChannelProxyDirty значение true
```

<a id="sym-1471378"></a>

## IMovieSceneChannelDecoration::ConsumeDecorationChannelProxyDirty

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneChannelDecoration.h, строка 42 · function

```
bool IMovieSceneChannelDecoration::ConsumeDecorationChannelProxyDirty()
```

AST · строки 42–47

```
44 Объявляет — bool bWasDirty = bDecorationChannelProxyDirty;
45 Записывает в bDecorationChannelProxyDirty значение false
46 Возвращает bWasDirty
```

<a id="sym-1471379"></a>

## IMovieSceneDecoration::OnDecorationAdded

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneDecoration.h, строка 36 · function

```
void IMovieSceneDecoration::OnDecorationAdded(UMovieScene * MovieScene)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1471380"></a>

## IMovieSceneDecoration::OnDecorationRemoved

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneDecoration.h, строка 44 · function

```
void IMovieSceneDecoration::OnDecorationRemoved()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1471381"></a>

## IMovieSceneDecoration::OnPreDecorationCompiled

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneDecoration.h, строка 52 · function

```
void IMovieSceneDecoration::OnPreDecorationCompiled()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1471382"></a>

## IMovieSceneDecoration::OnPostDecorationCompiled

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneDecoration.h, строка 60 · function

```
void IMovieSceneDecoration::OnPostDecorationCompiled()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1471383"></a>

## IMovieSceneLifetimeDecoration::OnReconstruct

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneLifetimeDecoration.h, строка 33 · function

```
void IMovieSceneLifetimeDecoration::OnReconstruct(UMovieScene * MovieScene)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1471384"></a>

## IMovieSceneLifetimeDecoration::OnDestroy

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneLifetimeDecoration.h, строка 41 · function

```
void IMovieSceneLifetimeDecoration::OnDestroy(UMovieScene * MovieScene)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1471385"></a>

## IMovieSceneSectionDecoration::OnDecorationAdded

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneSectionDecoration.h, строка 34 · function

```
void IMovieSceneSectionDecoration::OnDecorationAdded(UMovieSceneSection * Section)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1471386"></a>

## IMovieSceneSectionDecoration::OnDecorationRemoved

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneSectionDecoration.h, строка 42 · function

```
void IMovieSceneSectionDecoration::OnDecorationRemoved()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1471387"></a>

## IMovieSceneSectionProviderDecoration::GetSections

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneSectionProviderDecoration.h, строка 29 · prototype

```
TArrayView<TObjectPtr<UMovieSceneSection>> IMovieSceneSectionProviderDecoration::GetSections()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471388"></a>

## IMovieSceneSectionProviderDecoration::SupportsMultipleSections

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneSectionProviderDecoration.h, строка 31 · function

```
bool IMovieSceneSectionProviderDecoration::SupportsMultipleSections()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1471389"></a>

## IMovieSceneSectionProviderDecoration::GetHostedSectionClass

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneSectionProviderDecoration.h, строка 34 · function

```
TSubclassOf<UMovieSceneSection> IMovieSceneSectionProviderDecoration::GetHostedSectionClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–34

```
34 Возвращает nullptr
```

<a id="sym-1471390"></a>

## IMovieSceneSectionProviderDecoration::CreateNewSection

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneSectionProviderDecoration.h, строка 36 · function

```
UMovieSceneSection * IMovieSceneSectionProviderDecoration::CreateNewSection()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-1471391"></a>

## IMovieSceneSectionProviderDecoration::AddSection

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneSectionProviderDecoration.h, строка 38 · function

```
void IMovieSceneSectionProviderDecoration::AddSection(UMovieSceneSection * InSection)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1471392"></a>

## IMovieSceneSectionProviderDecoration::RemoveSection

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneSectionProviderDecoration.h, строка 40 · function

```
void IMovieSceneSectionProviderDecoration::RemoveSection(UMovieSceneSection & SectionToRemove)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1471393"></a>

## IMovieSceneSectionProviderDecoration::MarkStructureChanged

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneSectionProviderDecoration.h, строка 43 · function

```
void IMovieSceneSectionProviderDecoration::MarkStructureChanged()
```

Выполняет присваивание bStructureDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в bStructureDirty значение true
```

<a id="sym-1471394"></a>

## IMovieSceneSectionProviderDecoration::ConsumeStructureChanged

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneSectionProviderDecoration.h, строка 45 · function

```
bool IMovieSceneSectionProviderDecoration::ConsumeStructureChanged()
```

AST · строки 45–50

```
47 Объявляет — const bool bWasDirty = bStructureDirty;
48 Записывает в bStructureDirty значение false
49 Возвращает bWasDirty
```

<a id="sym-1471395"></a>

## IMovieSceneTrackDecoration::OnDecorationAdded

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneTrackDecoration.h, строка 34 · function

```
void IMovieSceneTrackDecoration::OnDecorationAdded(UMovieSceneTrack * Track)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1471396"></a>

## IMovieSceneTrackDecoration::OnDecorationRemoved

Source/Runtime/MovieScene/Public/Decorations/IMovieSceneTrackDecoration.h, строка 42 · function

```
void IMovieSceneTrackDecoration::OnDecorationRemoved()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1471397"></a>

## FMovieSceneDecorationContainer::FindDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 25 · prototype

```
UObject * FMovieSceneDecorationContainer::FindDecoration(const TSubclassOf<UObject> & InClass) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467768)

Комментарий исходника

```
Find meta-data of a particular type for this level sequence instance.
@param InClass - Class that you wish to find the metadata object for.
@return An instance of this class if it already exists as metadata on this Level Sequence, otherwise null.
```

<a id="sym-1471398"></a>

## FMovieSceneDecorationContainer::AddDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 32 · prototype

```
void FMovieSceneDecorationContainer::AddDecoration(UObject * InDecoration,UObject * Outer,TFunctionRef<void (UObject *)> Event)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467769)

Комментарий исходника

```
Find meta-data of a particular type for this level sequence instance, adding it if it doesn't already exist.
@param InClass - Class that you wish to find or create the metadata object for.
@return An instance of this class as metadata on this Level Sequence.
```

<a id="sym-1471399"></a>

## FMovieSceneDecorationContainer::GetOrCreateDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 39 · prototype

```
UObject * FMovieSceneDecorationContainer::GetOrCreateDecoration(const TSubclassOf<UObject> & InClass,UObject * Outer,TFunctionRef<void (UObject *)> Event)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467770)

Комментарий исходника

```
Find meta-data of a particular type for this level sequence instance, adding it if it doesn't already exist.
@param InClass - Class that you wish to find or create the metadata object for.
@return An instance of this class as metadata on this Level Sequence.
```

<a id="sym-1471400"></a>

## FMovieSceneDecorationContainer::RemoveDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 45 · prototype

```
void FMovieSceneDecorationContainer::RemoveDecoration(const TSubclassOf<UObject> & InClass,TFunctionRef<void (UObject *)> Event)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467771)

Комментарий исходника

```
Remove meta-data of a particular type for this level sequence instance, if it exists
@param InClass - The class type that you wish to remove the metadata for
```

<a id="sym-1471401"></a>

## FMovieSceneDecorationContainer::GetDecorations

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 50 · prototype

```
TArrayView<const TObjectPtr<UObject>> FMovieSceneDecorationContainer::GetDecorations() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467772)

Комментарий исходника

```
Retrieve all modular Decorations
```

<a id="sym-1471402"></a>

## FMovieSceneDecorationContainer::FindDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 56 · function

```
DecorationType * FMovieSceneDecorationContainer::FindDecoration() const
```

AST · строки 56–70

```
58 Объявляет — UObject* Found = nullptr;
60 Если (TIsIInterface<DecorationType>::Value)
62   Записывает в Found значение FindDecoration(DecorationType::UClassType::StaticClass())
64 Иначе
66   Записывает в Found значение FindDecoration(DecorationType::StaticClass())
69 Возвращает CastChecked<DecorationType>(Found, ECastCheckedType::NullAllowed)
```

<a id="sym-1471403"></a>

## FMovieSceneDecorationContainer::GetOrCreateDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 77 · function

```
DecorationType * FMovieSceneDecorationContainer::GetOrCreateDecoration(UObject * Outer,TFunctionRef<void (UObject *)> Event)
```

AST · строки 77–81

```
79 Объявляет — UObject* Found = GetOrCreateDecoration(DecorationType::StaticClass(), Event);
80 Возвращает CastChecked<DecorationType>(Found)
```

<a id="sym-1471404"></a>

## FMovieSceneDecorationContainer::RemoveDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 87 · function

```
void FMovieSceneDecorationContainer::RemoveDecoration()
```

AST · строки 87–90

```
89 Вызывает RemoveDecoration(DecorationType::StaticClass())
```

<a id="sym-1471405"></a>

## FMovieSceneDecorationContainer::RemoveNulls

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 95 · function

```
bool FMovieSceneDecorationContainer::RemoveNulls()
```

AST · строки 95–98

```
97 Возвращает Decorations.Remove(nullptr) > 0
```

<a id="sym-1471406"></a>

## UMovieSceneDecorationContainerObject::FindDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 120 · function

```
UObject * UMovieSceneDecorationContainerObject::FindDecoration(const TSubclassOf<UObject> & InClass) const
```

Возвращает результат Decorations.FindDecoration с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Decorations.FindDecoration(InClass)
```

<a id="sym-1471407"></a>

## UMovieSceneDecorationContainerObject::AddDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 125 · prototype

```
void UMovieSceneDecorationContainerObject::AddDecoration(UObject * InDecoration)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467774)

<a id="sym-1471408"></a>

## UMovieSceneDecorationContainerObject::GetOrCreateDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 132 · prototype

```
UObject * UMovieSceneDecorationContainerObject::GetOrCreateDecoration(const TSubclassOf<UObject> & InClass)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467776)

Комментарий исходника

```
Find meta-data of a particular type for this level sequence instance, adding it if it doesn't already exist.
@param InClass - Class that you wish to find or create the metadata object for.
@return An instance of this class as metadata on this Level Sequence.
```

<a id="sym-1471409"></a>

## UMovieSceneDecorationContainerObject::RemoveDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 138 · prototype

```
void UMovieSceneDecorationContainerObject::RemoveDecoration(const TSubclassOf<UObject> & InClass)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467778)

Комментарий исходника

```
Remove meta-data of a particular type for this level sequence instance, if it exists
@param InClass - The class type that you wish to remove the metadata for
```

<a id="sym-1471410"></a>

## UMovieSceneDecorationContainerObject::GetDecorations

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 144 · function

```
TArrayView<const TObjectPtr<UObject>> UMovieSceneDecorationContainerObject::GetDecorations() const
```

Возвращает результат Decorations.GetDecorations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Decorations.GetDecorations()
```

<a id="sym-1471411"></a>

## UMovieSceneDecorationContainerObject::FindDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 153 · function

```
DecorationType * UMovieSceneDecorationContainerObject::FindDecoration() const
```

AST · строки 153–156

```
155 Возвращает Decorations.FindDecoration<DecorationType>()
```

<a id="sym-1471412"></a>

## UMovieSceneDecorationContainerObject::GetOrCreateDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 163 · function

```
DecorationType * UMovieSceneDecorationContainerObject::GetOrCreateDecoration()
```

AST · строки 163–166

```
165 Возвращает CastChecked<DecorationType>(GetOrCreateDecoration(DecorationType::StaticClass()))
```

<a id="sym-1471413"></a>

## UMovieSceneDecorationContainerObject::RemoveDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 172 · function

```
void UMovieSceneDecorationContainerObject::RemoveDecoration()
```

AST · строки 172–175

```
174 Возвращает RemoveDecoration(DecorationType::StaticClass())
```

<a id="sym-1471414"></a>

## UMovieSceneDecorationContainerObject::GetCompatibleUserDecorations

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 180 · function

```
void UMovieSceneDecorationContainerObject::GetCompatibleUserDecorations(TSet<UClass * > & OutClasses) const
```

Передаёт управление GetCompatibleUserDecorationsImpl с аргументами OutClasses. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает GetCompatibleUserDecorationsImpl(OutClasses)
```

<a id="sym-1471415"></a>

## UMovieSceneDecorationContainerObject::IsDecorationMuted

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 185 · prototype

```
bool UMovieSceneDecorationContainerObject::IsDecorationMuted(const UObject * Decoration) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467780)

<a id="sym-1471416"></a>

## UMovieSceneDecorationContainerObject::SetDecorationMuted

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 186 · prototype

```
void UMovieSceneDecorationContainerObject::SetDecorationMuted(UObject * Decoration,bool bMuted)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467781)

<a id="sym-1471417"></a>

## UMovieSceneDecorationContainerObject::IsDecorationDisabled

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 188 · prototype

```
bool UMovieSceneDecorationContainerObject::IsDecorationDisabled(const UObject * Decoration) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467782)

<a id="sym-1471418"></a>

## UMovieSceneDecorationContainerObject::SetDecorationDisabled

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 189 · prototype

```
void UMovieSceneDecorationContainerObject::SetDecorationDisabled(UObject * Decoration,bool bDisabled)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467783)

<a id="sym-1471419"></a>

## UMovieSceneDecorationContainerObject::IsDecorationActive

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 192 · prototype

```
bool UMovieSceneDecorationContainerObject::IsDecorationActive(const UObject * Decoration) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467784)

Комментарий исходника

```
Returns true if the decoration is neither muted nor disabled
```

<a id="sym-1471420"></a>

## UMovieSceneDecorationContainerObject::GetActiveDecorations

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 195 · prototype

```
TArray<UObject * > UMovieSceneDecorationContainerObject::GetActiveDecorations() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467785)

Комментарий исходника

```
Returns only decorations that are neither muted nor disabled
```

<a id="sym-1471421"></a>

## UMovieSceneDecorationContainerObject::OnDecorationAdded

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 199 · function

```
void UMovieSceneDecorationContainerObject::OnDecorationAdded(UObject * Decoration)
```

AST · строки 199–200

```
200 Пустое тело функции.
```

<a id="sym-1471422"></a>

## UMovieSceneDecorationContainerObject::OnDecorationRemoved

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 202 · function

```
void UMovieSceneDecorationContainerObject::OnDecorationRemoved(UObject * Decoration)
```

AST · строки 202–203

```
203 Пустое тело функции.
```

<a id="sym-1471423"></a>

## UMovieSceneDecorationContainerObject::GetCompatibleUserDecorationsImpl

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 205 · function

```
void UMovieSceneDecorationContainerObject::GetCompatibleUserDecorationsImpl(TSet<UClass * > & OutClasses) const
```

AST · строки 205–206

```
206 Пустое тело функции.
```

<a id="sym-1471424"></a>

## UMovieSceneDecorationContainerObject::Serialize

Source/Runtime/MovieScene/Public/Decorations/MovieSceneDecorationContainer.h, строка 210 · prototype

```
void UMovieSceneDecorationContainerObject::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467773)

<a id="sym-1471425"></a>

## UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset

Source/Runtime/MovieScene/Public/Decorations/MovieSceneLanguagePreviewDecoration.h, строка 26 · prototype

```
UObject * UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset(UObject * InUnlocalizedAsset) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467787)

Комментарий исходника

```
Find the localized asset for this preview language based on the specified reference asset
```

<a id="sym-1471426"></a>

## UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset

Source/Runtime/MovieScene/Public/Decorations/MovieSceneLanguagePreviewDecoration.h, строка 32 · prototype

```
UObject * UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset(UObject * InUnlocalizedAsset,const UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467786)

Комментарий исходника

```
Find the localized asset for a preview language based on the specified reference asset and section.
@note This function uses the UMovieSceneLanguagePreviewDecoration on the specified section's MovieScene, if present
```

<a id="sym-1471427"></a>

## UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset

Source/Runtime/MovieScene/Public/Decorations/MovieSceneLanguagePreviewDecoration.h, строка 39 · function

```
AssetClass * UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset(TObjectPtr<AssetClass> InUnlocalizedAsset,const UMovieSceneSection * Section)
```

AST · строки 39–43

```
41 Объявляет — UObject* UntypedResult = FindLocalizedAsset(static_cast<UObject*>(InUnlocalizedAsset), Section);
42 Возвращает CastChecked<AssetClass>(UntypedResult, ECastCheckedType::NullAllowed)
```

<a id="sym-1471428"></a>

## UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset

Source/Runtime/MovieScene/Public/Decorations/MovieSceneLanguagePreviewDecoration.h, строка 50 · function

```
AssetClass * UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset(AssetClass * InUnlocalizedAsset,const UMovieSceneSection * Section)
```

AST · строки 50–54

```
52 Объявляет — UObject* UntypedResult = FindLocalizedAsset(static_cast<UObject*>(InUnlocalizedAsset), Section);
53 Возвращает CastChecked<AssetClass>(UntypedResult, ECastCheckedType::NullAllowed)
```

<a id="sym-1471429"></a>

## UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset

Source/Runtime/MovieScene/Public/Decorations/MovieSceneLanguagePreviewDecoration.h, строка 60 · function

```
AssetClass * UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset(TObjectPtr<AssetClass> InUnlocalizedAsset) const
```

AST · строки 60–64

```
62 Объявляет — UObject* UntypedResult = FindLocalizedAsset(static_cast<UObject*>(InUnlocalizedAsset));
63 Возвращает CastChecked<AssetClass>(UntypedResult, ECastCheckedType::NullAllowed)
```

<a id="sym-1471430"></a>

## UMovieSceneMuteSoloDecoration::UMovieSceneMuteSoloDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneMuteSoloDecoration.h, строка 24 · prototype

```
UMovieSceneMuteSoloDecoration::UMovieSceneMuteSoloDecoration()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467788)

<a id="sym-1471431"></a>

## UMovieSceneMuteSoloDecoration::SetMuted

Source/Runtime/MovieScene/Public/Decorations/MovieSceneMuteSoloDecoration.h, строка 28 · function

```
void UMovieSceneMuteSoloDecoration::SetMuted(bool bMuted)
```

Выполняет присваивание MuteSoloData.bMuted из bMuted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в MuteSoloData.bMuted значение bMuted
```

<a id="sym-1471432"></a>

## UMovieSceneMuteSoloDecoration::IsMuted

Source/Runtime/MovieScene/Public/Decorations/MovieSceneMuteSoloDecoration.h, строка 29 · function

```
bool UMovieSceneMuteSoloDecoration::IsMuted() const
```

AST · строки 29–29

```
29 Возвращает MuteSoloData.bMuted
```

<a id="sym-1471433"></a>

## UMovieSceneMuteSoloDecoration::SetSoloed

Source/Runtime/MovieScene/Public/Decorations/MovieSceneMuteSoloDecoration.h, строка 31 · function

```
void UMovieSceneMuteSoloDecoration::SetSoloed(bool bSoloed)
```

Выполняет присваивание MuteSoloData.bSoloed из bSoloed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в MuteSoloData.bSoloed значение bSoloed
```

<a id="sym-1471434"></a>

## UMovieSceneMuteSoloDecoration::IsSoloed

Source/Runtime/MovieScene/Public/Decorations/MovieSceneMuteSoloDecoration.h, строка 32 · function

```
bool UMovieSceneMuteSoloDecoration::IsSoloed() const
```

AST · строки 32–32

```
32 Возвращает MuteSoloData.bSoloed
```

<a id="sym-1471435"></a>

## IMovieSceneScalingDriver::PopulateInitialAnchors

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 57 · function

```
void IMovieSceneScalingDriver::PopulateInitialAnchors(TMap<FGuid,FMovieSceneScalingAnchor> & OutAnchors)
```

Передаёт управление PopulateAnchors с аргументами OutAnchors. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает PopulateAnchors(OutAnchors)
```

<a id="sym-1471436"></a>

## IMovieSceneScalingDriver::PopulateAnchors

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 65 · prototype

```
void IMovieSceneScalingDriver::PopulateAnchors(TMap<FGuid,FMovieSceneScalingAnchor> & OutAnchors)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471437"></a>

## UMovieSceneScalingAnchors::UMovieSceneScalingAnchors

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 99 · prototype

```
UMovieSceneScalingAnchors::UMovieSceneScalingAnchors()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467789)

<a id="sym-1471438"></a>

## UMovieSceneScalingAnchors::AddScalingDriver

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 112 · prototype

```
void UMovieSceneScalingAnchors::AddScalingDriver(TScriptInterface<IMovieSceneScalingDriver> InScalingDriver)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467798)

Комментарий исходника

```
Add a scaling driver to this anchor registry

@param InScalingDriver     The scaling driver to add to this registry. Must not be null.
```

<a id="sym-1471439"></a>

## UMovieSceneScalingAnchors::RemoveScalingDriver

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 118 · prototype

```
void UMovieSceneScalingAnchors::RemoveScalingDriver(TScriptInterface<IMovieSceneScalingDriver> InScalingDriver)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467799)

Комментарий исходника

```
Remove a  scaling driver to this anchor registry
```

<a id="sym-1471440"></a>

## UMovieSceneScalingAnchors::HasAnyScalingDrivers

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 120 · prototype

```
bool UMovieSceneScalingAnchors::HasAnyScalingDrivers() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467800)

<a id="sym-1471441"></a>

## UMovieSceneScalingAnchors::GetOrCreateScalingGroup

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 127 · prototype

```
FMovieSceneAnchorsScalingGroup & UMovieSceneScalingAnchors::GetOrCreateScalingGroup(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467801)

Комментарий исходника

```
Retrieve a scaling group of the specified identifier, creating it if necessary
```

<a id="sym-1471442"></a>

## UMovieSceneScalingAnchors::FindScalingGroup

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 132 · prototype

```
FMovieSceneAnchorsScalingGroup * UMovieSceneScalingAnchors::FindScalingGroup(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467802)

Комментарий исходника

```
Retrieve a scaling group by its ID
```

<a id="sym-1471443"></a>

## UMovieSceneScalingAnchors::RemoveScalingGroup

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 137 · prototype

```
void UMovieSceneScalingAnchors::RemoveScalingGroup(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467805)

Комментарий исходника

```
Destroy a scaling group by its ID
```

<a id="sym-1471444"></a>

## UMovieSceneScalingAnchors::GetScalingGroups

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 142 · prototype

```
const TMap<FGuid,FMovieSceneAnchorsScalingGroup> & UMovieSceneScalingAnchors::GetScalingGroups() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467806)

Комментарий исходника

```
Retrieve all scaling groups
```

<a id="sym-1471445"></a>

## UMovieSceneScalingAnchors::GetInitialAnchors

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 149 · prototype

```
const TMap<FGuid,FMovieSceneScalingAnchor> & UMovieSceneScalingAnchors::GetInitialAnchors() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467803)

Комментарий исходника

```
Retrieve the initial anchors stored in this registry that act as the unscaled basis for the scaling
```

<a id="sym-1471446"></a>

## UMovieSceneScalingAnchors::GetCurrentAnchors

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 155 · prototype

```
const TMap<FGuid,FMovieSceneScalingAnchor> & UMovieSceneScalingAnchors::GetCurrentAnchors() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467804)

Комментарий исходника

```
Retrieve the current, scaled anchors stored in this registry
```

<a id="sym-1471447"></a>

## UMovieSceneScalingAnchors::Serialize

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 160 · prototype

```
void UMovieSceneScalingAnchors::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467790)

Комментарий исходника

```
~ Begin UObject Implementation
```

<a id="sym-1471448"></a>

## UMovieSceneScalingAnchors::RemapTime

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 164 · prototype

```
FFrameTime UMovieSceneScalingAnchors::RemapTime(FFrameTime In) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467816)

Комментарий исходника

```
~ Begin UMovieSceneTimeWarpGetter Implementation
```

<a id="sym-1471449"></a>

## UMovieSceneScalingAnchors::InverseRemapTimeCycled

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 165 · prototype

```
TOptional<FFrameTime> UMovieSceneScalingAnchors::InverseRemapTimeCycled(FFrameTime InValue,FFrameTime InTimeHint,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467817)

<a id="sym-1471450"></a>

## UMovieSceneScalingAnchors::ComputeTraversedHull

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 166 · prototype

```
TRange<FFrameTime> UMovieSceneScalingAnchors::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467815)

<a id="sym-1471451"></a>

## UMovieSceneScalingAnchors::InverseRemapTimeWithinRange

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 167 · prototype

```
bool UMovieSceneScalingAnchors::InverseRemapTimeWithinRange(FFrameTime InTime,FFrameTime RangeStart,FFrameTime RangeEnd,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467818)

<a id="sym-1471452"></a>

## UMovieSceneScalingAnchors::PopulateChannelProxy

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 168 · prototype

```
EMovieSceneChannelProxyType UMovieSceneScalingAnchors::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData,EAllowTopLevelChannels AllowTopLevel)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467808)

<a id="sym-1471453"></a>

## UMovieSceneScalingAnchors::DeleteChannel

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 169 · prototype

```
bool UMovieSceneScalingAnchors::DeleteChannel(FMovieSceneTimeWarpVariant & OutVariant,FName ChannelName)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467809)

<a id="sym-1471454"></a>

## UMovieSceneScalingAnchors::ScaleBy

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 170 · prototype

```
void UMovieSceneScalingAnchors::ScaleBy(double UnwarpedScaleFactor)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467819)

<a id="sym-1471455"></a>

## UMovieSceneScalingAnchors::OnDecorationAdded

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 174 · prototype

```
void UMovieSceneScalingAnchors::OnDecorationAdded(UMovieScene * MovieScene)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467791)

Комментарий исходника

```
~ Begin IMovieSceneDecoration Implementation
```

<a id="sym-1471456"></a>

## UMovieSceneScalingAnchors::OnDecorationRemoved

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 175 · prototype

```
void UMovieSceneScalingAnchors::OnDecorationRemoved()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467792)

<a id="sym-1471457"></a>

## UMovieSceneScalingAnchors::OnPreDecorationCompiled

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 176 · prototype

```
void UMovieSceneScalingAnchors::OnPreDecorationCompiled()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467807)

<a id="sym-1471458"></a>

## UMovieSceneScalingAnchors::GenerateTimeWarpTransform

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 180 · prototype

```
FMovieSceneNestedSequenceTransform UMovieSceneScalingAnchors::GenerateTimeWarpTransform()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467794)

Комментарий исходника

```
~ Begin IMovieSceneTimeWarpSource Implementation
```

<a id="sym-1471459"></a>

## UMovieSceneScalingAnchors::IsTimeWarpActive

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 181 · prototype

```
bool UMovieSceneScalingAnchors::IsTimeWarpActive() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467795)

<a id="sym-1471460"></a>

## UMovieSceneScalingAnchors::SetIsTimeWarpActive

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 182 · prototype

```
void UMovieSceneScalingAnchors::SetIsTimeWarpActive(bool bInActive)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467796)

<a id="sym-1471461"></a>

## UMovieSceneScalingAnchors::GetTimeWarpSortOrder

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 183 · prototype

```
int32 UMovieSceneScalingAnchors::GetTimeWarpSortOrder() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467797)

<a id="sym-1471462"></a>

## UMovieSceneScalingAnchors::Initialize

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 188 · prototype

```
UMovieScenePlayRateCurve * UMovieSceneScalingAnchors::Initialize(TSharedPtr<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467813)

<a id="sym-1471463"></a>

## UMovieSceneScalingAnchors::UpdateCurve

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 190 · prototype

```
void UMovieSceneScalingAnchors::UpdateCurve(UMovieScenePlayRateCurve * Curve) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467810)

<a id="sym-1471464"></a>

## UMovieSceneScalingAnchors::UpdateFromSource

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 192 · prototype

```
void UMovieSceneScalingAnchors::UpdateFromSource() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467814)

<a id="sym-1471465"></a>

## UMovieSceneScalingAnchors::ResetScaling

Source/Runtime/MovieScene/Public/Decorations/MovieSceneScalingAnchors.h, строка 194 · prototype

```
void UMovieSceneScalingAnchors::ResetScaling()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467793)

<a id="sym-1471466"></a>

## UMovieSceneSectionAnchorsDecoration::OnReconstruct

Source/Runtime/MovieScene/Public/Decorations/MovieSceneSectionAnchorsDecoration.h, строка 29 · prototype

```
void UMovieSceneSectionAnchorsDecoration::OnReconstruct(UMovieScene * MovieScene)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467820)

<a id="sym-1471467"></a>

## UMovieSceneSectionAnchorsDecoration::OnDestroy

Source/Runtime/MovieScene/Public/Decorations/MovieSceneSectionAnchorsDecoration.h, строка 30 · prototype

```
void UMovieSceneSectionAnchorsDecoration::OnDestroy(UMovieScene * MovieScene)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467821)

<a id="sym-1471468"></a>

## UMovieSceneSectionAnchorsDecoration::PopulateInitialAnchors

Source/Runtime/MovieScene/Public/Decorations/MovieSceneSectionAnchorsDecoration.h, строка 32 · prototype

```
void UMovieSceneSectionAnchorsDecoration::PopulateInitialAnchors(TMap<FGuid,FMovieSceneScalingAnchor> & OutAnchors)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467822)

<a id="sym-1471469"></a>

## UMovieSceneSectionAnchorsDecoration::PopulateAnchors

Source/Runtime/MovieScene/Public/Decorations/MovieSceneSectionAnchorsDecoration.h, строка 33 · prototype

```
void UMovieSceneSectionAnchorsDecoration::PopulateAnchors(TMap<FGuid,FMovieSceneScalingAnchor> & OutAnchors)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467823)

<a id="sym-1471470"></a>

## UMovieSceneSectionAnchorsDecoration::PostEditImport

Source/Runtime/MovieScene/Public/Decorations/MovieSceneSectionAnchorsDecoration.h, строка 35 · prototype

```
void UMovieSceneSectionAnchorsDecoration::PostEditImport()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467824)

<a id="sym-1471471"></a>

## IMovieSceneTimeWarpSource::GenerateTimeWarpTransform

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 27 · prototype

```
FMovieSceneNestedSequenceTransform IMovieSceneTimeWarpSource::GenerateTimeWarpTransform()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471472"></a>

## IMovieSceneTimeWarpSource::IsTimeWarpActive

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 29 · prototype

```
bool IMovieSceneTimeWarpSource::IsTimeWarpActive() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471473"></a>

## IMovieSceneTimeWarpSource::SetIsTimeWarpActive

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 31 · prototype

```
void IMovieSceneTimeWarpSource::SetIsTimeWarpActive(bool bInActive)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471474"></a>

## IMovieSceneTimeWarpSource::GetTimeWarpSortOrder

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 33 · prototype

```
int32 IMovieSceneTimeWarpSource::GetTimeWarpSortOrder() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471475"></a>

## UMovieSceneTimeWarpDecoration::GenerateTransform

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 46 · prototype

```
FMovieSceneSequenceTransform UMovieSceneTimeWarpDecoration::GenerateTransform() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467825)

<a id="sym-1471476"></a>

## UMovieSceneTimeWarpDecoration::OnCompiled

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 48 · prototype

```
void UMovieSceneTimeWarpDecoration::OnCompiled()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467826)

<a id="sym-1471477"></a>

## UMovieSceneTimeWarpDecoration::AddTimeWarpSource

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 50 · prototype

```
void UMovieSceneTimeWarpDecoration::AddTimeWarpSource(TScriptInterface<IMovieSceneTimeWarpSource> InSource)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467827)

<a id="sym-1471478"></a>

## UMovieSceneTimeWarpDecoration::RemoveTimeWarpSource

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 52 · prototype

```
void UMovieSceneTimeWarpDecoration::RemoveTimeWarpSource(TScriptInterface<IMovieSceneTimeWarpSource> InSource)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467828)

<a id="sym-1471479"></a>

## UMovieSceneTimeWarpDecoration::HasAnySources

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 54 · function

```
bool UMovieSceneTimeWarpDecoration::HasAnySources() const
```

AST · строки 54–54

```
54 Возвращает !Sources.IsEmpty()
```

<a id="sym-1471480"></a>

## UMovieSceneTimeWarpDecoration::ImportEntityImpl

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 58 · prototype

```
void UMovieSceneTimeWarpDecoration::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467829)

<a id="sym-1471481"></a>

## UMovieSceneTimeWarpDecoration::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 59 · prototype

```
bool UMovieSceneTimeWarpDecoration::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467830)

<a id="sym-1471482"></a>

## UMovieSceneTimeWarpDecoration::Serialize

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTimeWarpDecoration.h, строка 61 · prototype

```
void UMovieSceneTimeWarpDecoration::Serialize(FArchive & AR)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467831)

<a id="sym-1471483"></a>

## UMovieSceneTrackRowDecoration::UMovieSceneTrackRowDecoration

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTrackRowDecoration.h, строка 21 · prototype

```
UMovieSceneTrackRowDecoration::UMovieSceneTrackRowDecoration()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467832)

<a id="sym-1471484"></a>

## UMovieSceneTrackRowDecoration::SetMuted

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTrackRowDecoration.h, строка 23 · prototype

```
UE_API void UMovieSceneTrackRowDecoration::SetMuted(int32 InRowIndex,bool bMuted)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467833)

<a id="sym-1471485"></a>

## UMovieSceneTrackRowDecoration::IsMuted

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTrackRowDecoration.h, строка 24 · prototype

```
UE_API bool UMovieSceneTrackRowDecoration::IsMuted(int32 InRowIndex) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467834)

<a id="sym-1471486"></a>

## UMovieSceneTrackRowDecoration::SetSoloed

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTrackRowDecoration.h, строка 26 · prototype

```
UE_API void UMovieSceneTrackRowDecoration::SetSoloed(int32 InRowIndex,bool bSoloed)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467835)

<a id="sym-1471487"></a>

## UMovieSceneTrackRowDecoration::IsSoloed

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTrackRowDecoration.h, строка 27 · prototype

```
UE_API bool UMovieSceneTrackRowDecoration::IsSoloed(int32 InRowIndex) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467836)

<a id="sym-1471488"></a>

## UMovieSceneTrackRowDecoration::OnRowIndicesChanged

Source/Runtime/MovieScene/Public/Decorations/MovieSceneTrackRowDecoration.h, строка 29 · prototype

```
UE_API void UMovieSceneTrackRowDecoration::OnRowIndicesChanged(const TMap<int32,int32> & NewToOldRowIndices)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467837)

<a id="sym-1471489"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 20 · prototype

```
ENUM_CLASS_FLAGS(ENavigationToolItemFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1471490"></a>

## FNavigationToolSerializedItem::FNavigationToolSerializedItem

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 27 · prototype

```
FNavigationToolSerializedItem::FNavigationToolSerializedItem()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471491"></a>

## FNavigationToolSerializedItem::FNavigationToolSerializedItem

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 29 · function

```
FNavigationToolSerializedItem::FNavigationToolSerializedItem(const FString & InId)
```

Выполняет присваивание Id из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в Id значение InId
```

<a id="sym-1471492"></a>

## FNavigationToolSerializedItem::IsValid

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 34 · function

```
bool FNavigationToolSerializedItem::IsValid() const
```

AST · строки 34–37

```
36 Возвращает !Id.IsEmpty()
```

<a id="sym-1471493"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 39 · function

```
uint32 GetTypeHash(const FNavigationToolSerializedItem & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает GetTypeHash(InItem.Id)
```

<a id="sym-1471494"></a>

## FNavigationToolSerializedItem::operator ==

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 44 · function

```
bool FNavigationToolSerializedItem::operator ==(const FNavigationToolSerializedItem & InOther) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InOther.Id.

AST · строки 44–47

```
46 Возвращает Id == InOther.Id
```

<a id="sym-1471495"></a>

## FNavigationToolSerializedTreeNode::GetLocalIndex

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 61 · function

```
int32 FNavigationToolSerializedTreeNode::GetLocalIndex() const
```

AST · строки 61–61

```
61 Возвращает LocalIndex
```

<a id="sym-1471496"></a>

## FNavigationToolSerializedTreeNode::GetGlobalIndex

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 62 · function

```
int32 FNavigationToolSerializedTreeNode::GetGlobalIndex() const
```

AST · строки 62–62

```
62 Возвращает GlobalIndex
```

<a id="sym-1471497"></a>

## FNavigationToolSerializedTreeNode::GetParentIndex

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 63 · function

```
int32 FNavigationToolSerializedTreeNode::GetParentIndex() const
```

AST · строки 63–63

```
63 Возвращает ParentIndex
```

<a id="sym-1471498"></a>

## FNavigationToolSerializedTreeNode::GetChildrenIndices

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 65 · function

```
TConstArrayView<int32> FNavigationToolSerializedTreeNode::GetChildrenIndices() const
```

AST · строки 65–65

```
65 Возвращает ChildrenIndices
```

<a id="sym-1471499"></a>

## FNavigationToolSerializedTreeNode::GetParentTreeNode

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 67 · prototype

```
UE_API const FNavigationToolSerializedTreeNode * FNavigationToolSerializedTreeNode::GetParentTreeNode() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467838)

<a id="sym-1471500"></a>

## FNavigationToolSerializedTreeNode::CalculateHeight

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 69 · prototype

```
UE_API int32 FNavigationToolSerializedTreeNode::CalculateHeight() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467839)

<a id="sym-1471501"></a>

## FNavigationToolSerializedTreeNode::FindPath

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 71 · prototype

```
UE_API TArray<const FNavigationToolSerializedTreeNode * > FNavigationToolSerializedTreeNode::FindPath(const TArray<const FNavigationToolSerializedTreeNode * > & InItems) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467840)

<a id="sym-1471502"></a>

## FNavigationToolSerializedTreeNode::Reset

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 73 · prototype

```
UE_API void FNavigationToolSerializedTreeNode::Reset()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467841)

<a id="sym-1471503"></a>

## FNavigationToolSerializedTree::FNavigationToolSerializedTree

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 101 · prototype

```
UE_API FNavigationToolSerializedTree::FNavigationToolSerializedTree()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467842)

<a id="sym-1471504"></a>

## FNavigationToolSerializedTree::PostSerialize

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 103 · prototype

```
UE_API void FNavigationToolSerializedTree::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467843)

<a id="sym-1471505"></a>

## FNavigationToolSerializedTree::GetRootNode

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 105 · function

```
FNavigationToolSerializedTreeNode & FNavigationToolSerializedTree::GetRootNode()
```

Границы Ctags · строки 105–105

```
105 Возвращает RootNode
```

<a id="sym-1471506"></a>

## FNavigationToolSerializedTree::GetRootNode

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 106 · function

```
const FNavigationToolSerializedTreeNode & FNavigationToolSerializedTree::GetRootNode() const
```

Границы Ctags · строки 106–106

```
106 Возвращает RootNode
```

<a id="sym-1471507"></a>

## FNavigationToolSerializedTree::FindTreeNode

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 108 · prototype

```
UE_API FNavigationToolSerializedTreeNode * FNavigationToolSerializedTree::FindTreeNode(const FNavigationToolSerializedItem & InItem)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467844)

<a id="sym-1471508"></a>

## FNavigationToolSerializedTree::FindTreeNode

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 109 · prototype

```
UE_API const FNavigationToolSerializedTreeNode * FNavigationToolSerializedTree::FindTreeNode(const FNavigationToolSerializedItem & InItem) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467845)

<a id="sym-1471509"></a>

## FNavigationToolSerializedTree::GetItemAtIndex

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 111 · prototype

```
UE_API const FNavigationToolSerializedItem * FNavigationToolSerializedTree::GetItemAtIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467846)

<a id="sym-1471510"></a>

## FNavigationToolSerializedTree::GetOrAddTreeNode

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 113 · prototype

```
UE_API FNavigationToolSerializedTreeNode & FNavigationToolSerializedTree::GetOrAddTreeNode(const FNavigationToolSerializedItem & InItem,const FNavigationToolSerializedItem & InParentItem)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467847)

<a id="sym-1471511"></a>

## FNavigationToolSerializedTree::FindLowestCommonAncestor

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 115 · prototype

```
UE_API const FNavigationToolSerializedTreeNode * FNavigationToolSerializedTree::FindLowestCommonAncestor(const TArray<const FNavigationToolSerializedTreeNode * > & InItems)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467848)

<a id="sym-1471512"></a>

## FNavigationToolSerializedTree::CompareTreeItemOrder

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 117 · prototype

```
UE_API bool FNavigationToolSerializedTree::CompareTreeItemOrder(const FNavigationToolSerializedTreeNode * InA,const FNavigationToolSerializedTreeNode * InB)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467849)

<a id="sym-1471513"></a>

## FNavigationToolSerializedTree::Reset

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 119 · prototype

```
UE_API void FNavigationToolSerializedTree::Reset()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467850)

<a id="sym-1471514"></a>

## FNavigationToolSerializedTree::UpdateTreeNodes

Source/Runtime/MovieScene/Public/EditorSequenceNavigationDefs.h, строка 122 · prototype

```
UE_API void FNavigationToolSerializedTree::UpdateTreeNodes()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467851)

<a id="sym-1471515"></a>

## UE::MovieScene::FSourceBoolChannel::FSourceBoolChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 129 · function

```
UE::MovieScene::FSourceBoolChannel::FSourceBoolChannel()
```

AST · строки 129–131

```
130 Инициализирует — : Source(nullptr)
131 Пустое тело функции.
```

<a id="sym-1471516"></a>

## UE::MovieScene::FSourceBoolChannel::FSourceBoolChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 133 · function

```
UE::MovieScene::FSourceBoolChannel::FSourceBoolChannel(const FMovieSceneBoolChannel * InSource)
```

AST · строки 133–135

```
134 Инициализирует — : Source(InSource)
135 Пустое тело функции.
```

<a id="sym-1471517"></a>

## UE::MovieScene::FSourceByteChannel::FSourceByteChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 145 · function

```
UE::MovieScene::FSourceByteChannel::FSourceByteChannel()
```

AST · строки 145–147

```
146 Инициализирует — : Source(nullptr)
147 Пустое тело функции.
```

<a id="sym-1471518"></a>

## UE::MovieScene::FSourceByteChannel::FSourceByteChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 149 · function

```
UE::MovieScene::FSourceByteChannel::FSourceByteChannel(const FMovieSceneByteChannel * InSource)
```

AST · строки 149–151

```
150 Инициализирует — : Source(InSource)
151 Пустое тело функции.
```

<a id="sym-1471519"></a>

## UE::MovieScene::FSourceIntegerChannel::FSourceIntegerChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 161 · function

```
UE::MovieScene::FSourceIntegerChannel::FSourceIntegerChannel()
```

AST · строки 161–163

```
162 Инициализирует — : Source(nullptr)
163 Пустое тело функции.
```

<a id="sym-1471520"></a>

## UE::MovieScene::FSourceIntegerChannel::FSourceIntegerChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 165 · function

```
UE::MovieScene::FSourceIntegerChannel::FSourceIntegerChannel(const FMovieSceneIntegerChannel * InSource)
```

AST · строки 165–167

```
166 Инициализирует — : Source(InSource)
167 Пустое тело функции.
```

<a id="sym-1471521"></a>

## UE::MovieScene::FSourceFloatChannel::FSourceFloatChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 177 · function

```
UE::MovieScene::FSourceFloatChannel::FSourceFloatChannel()
```

AST · строки 177–179

```
178 Инициализирует — : Source(nullptr)
179 Пустое тело функции.
```

<a id="sym-1471522"></a>

## UE::MovieScene::FSourceFloatChannel::FSourceFloatChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 181 · function

```
UE::MovieScene::FSourceFloatChannel::FSourceFloatChannel(const FMovieSceneFloatChannel * InSource)
```

AST · строки 181–183

```
182 Инициализирует — : Source(InSource)
183 Пустое тело функции.
```

<a id="sym-1471523"></a>

## UE::MovieScene::FSourceDoubleChannel::FSourceDoubleChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 193 · function

```
UE::MovieScene::FSourceDoubleChannel::FSourceDoubleChannel()
```

AST · строки 193–195

```
194 Инициализирует — : Source(nullptr)
195 Пустое тело функции.
```

<a id="sym-1471524"></a>

## UE::MovieScene::FSourceDoubleChannel::FSourceDoubleChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 197 · function

```
UE::MovieScene::FSourceDoubleChannel::FSourceDoubleChannel(const FMovieSceneDoubleChannel * InSource)
```

AST · строки 197–199

```
198 Инициализирует — : Source(InSource)
199 Пустое тело функции.
```

<a id="sym-1471525"></a>

## UE::MovieScene::FSourceStringChannel::FSourceStringChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 209 · function

```
UE::MovieScene::FSourceStringChannel::FSourceStringChannel()
```

AST · строки 209–211

```
210 Инициализирует — : Source(nullptr)
211 Пустое тело функции.
```

<a id="sym-1471526"></a>

## UE::MovieScene::FSourceStringChannel::FSourceStringChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 213 · function

```
UE::MovieScene::FSourceStringChannel::FSourceStringChannel(const FMovieSceneStringChannel * InSource)
```

AST · строки 213–215

```
214 Инициализирует — : Source(InSource)
215 Пустое тело функции.
```

<a id="sym-1471527"></a>

## UE::MovieScene::FSourceTextChannel::FSourceTextChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 225 · function

```
UE::MovieScene::FSourceTextChannel::FSourceTextChannel()
```

AST · строки 225–227

```
226 Инициализирует — : Source(nullptr)
227 Пустое тело функции.
```

<a id="sym-1471528"></a>

## UE::MovieScene::FSourceTextChannel::FSourceTextChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 229 · function

```
UE::MovieScene::FSourceTextChannel::FSourceTextChannel(const FMovieSceneTextChannel * InSource)
```

AST · строки 229–231

```
230 Инициализирует — : Source(InSource)
231 Пустое тело функции.
```

<a id="sym-1471529"></a>

## UE::MovieScene::FSourceObjectPathChannel::FSourceObjectPathChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 243 · function

```
UE::MovieScene::FSourceObjectPathChannel::FSourceObjectPathChannel()
```

AST · строки 243–245

```
244 Инициализирует — : Source(nullptr)
245 Пустое тело функции.
```

<a id="sym-1471530"></a>

## UE::MovieScene::FSourceObjectPathChannel::FSourceObjectPathChannel

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 247 · function

```
UE::MovieScene::FSourceObjectPathChannel::FSourceObjectPathChannel(const FMovieSceneObjectPathChannel * InSource)
```

AST · строки 247–249

```
248 Инициализирует — : Source(InSource)
249 Пустое тело функции.
```

<a id="sym-1471531"></a>

## UE::MovieScene::FObjectComponent::FObjectComponent

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 257 · function

```
UE::MovieScene::FObjectComponent::FObjectComponent()
```

AST · строки 257–259

```
258 Инициализирует — : ObjectPtr(nullptr)
259 Пустое тело функции.
```

<a id="sym-1471532"></a>

## UE::MovieScene::FObjectComponent::Null

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 262 · function

```
FObjectComponent UE::MovieScene::FObjectComponent::Null()
```

AST · строки 262–265

```
264 Возвращает FObjectComponent{ nullptr, FObjectKey() }
```

<a id="sym-1471533"></a>

## UE::MovieScene::FObjectComponent::Strong

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 268 · function

```
FObjectComponent UE::MovieScene::FObjectComponent::Strong(UObject * InObject)
```

AST · строки 268–271

```
270 Возвращает FObjectComponent{ InObject, FObjectKey() }
```

<a id="sym-1471534"></a>

## UE::MovieScene::FObjectComponent::Weak

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 274 · function

```
FObjectComponent UE::MovieScene::FObjectComponent::Weak(UObject * InObject)
```

AST · строки 274–277

```
276 Возвращает FObjectComponent{ InObject, InObject }
```

<a id="sym-1471535"></a>

## UE::MovieScene::FObjectComponent::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 280 · function

```
UE::MovieScene::FObjectComponent::operator bool() const
```

Результат определяет оператор != для левого операнда ObjectPtr и правого операнда nullptr.

Границы Ctags · строки 280–283

```
282 Возвращает ObjectPtr != nullptr
```

<a id="sym-1471536"></a>

## UE::MovieScene::FObjectComponent::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 286 · function

```
bool UE::MovieScene::FObjectComponent::operator ==(UObject * InObject) const
```

Результат определяет оператор == для левого операнда ObjectPtr и правого операнда InObject.

AST · строки 286–289

```
288 Возвращает ObjectPtr == InObject
```

<a id="sym-1471537"></a>

## UE::MovieScene::FObjectComponent::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 292 · function

```
bool UE::MovieScene::FObjectComponent::operator !=(UObject * InObject) const
```

Результат определяет оператор != для левого операнда ObjectPtr и правого операнда InObject.

AST · строки 292–295

```
294 Возвращает ObjectPtr != InObject
```

<a id="sym-1471538"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 298 · function

```
bool UE::MovieScene::operator ==(const FObjectComponent & A,const FObjectComponent & B)
```

AST · строки 298–306

```
300 Если (A.ObjectKey != FObjectKey() || B.ObjectKey != FObjectKey())
302   Возвращает A.ObjectKey == B.ObjectKey
305 Возвращает A.ObjectPtr == B.ObjectPtr
```

<a id="sym-1471539"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 309 · function

```
uint32 UE::MovieScene::GetTypeHash(const FObjectComponent & In)
```

AST · строки 309–317

```
311 Если (In.ObjectKey != FObjectKey())
313   Возвращает GetTypeHash(In.ObjectKey)
316 Возвращает GetTypeHash(In.ObjectPtr)
```

<a id="sym-1471540"></a>

## UE::MovieScene::FObjectComponent::operator ->

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 319 · function

```
UObject * UE::MovieScene::FObjectComponent::operator ->() const
```

AST · строки 319–324

```
321 Объявляет — UObject* Object = GetObject();
322 Вызывает checkSlow(Object)
323 Возвращает Object
```

<a id="sym-1471541"></a>

## UE::MovieScene::FObjectComponent::GetObject

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 326 · prototype

```
UObject * UE::MovieScene::FObjectComponent::GetObject() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467869)

<a id="sym-1471542"></a>

## UE::MovieScene::FObjectComponent::FObjectComponent

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 333 · function

```
UE::MovieScene::FObjectComponent::FObjectComponent(UObject * InObject,const FObjectKey & InObjectKey)
```

AST · строки 333–336

```
334 Инициализирует — : ObjectPtr(InObject) , ObjectKey(InObjectKey)
336 Пустое тело функции.
```

<a id="sym-1471543"></a>

## UE::MovieScene::FObjectComponent::IsStrongReference

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 338 · prototype

```
bool UE::MovieScene::FObjectComponent::IsStrongReference() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467868)

<a id="sym-1471544"></a>

## UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 370 · prototype

```
UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467852)

Комментарий исходника

```
Default Constructor
```

<a id="sym-1471545"></a>

## UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 372 · prototype

```
UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget(const FHierarchicalBlendTarget & RHS)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467853)

<a id="sym-1471546"></a>

## UE::MovieScene::FHierarchicalBlendTarget::operator =

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 373 · prototype

```
FHierarchicalBlendTarget & UE::MovieScene::FHierarchicalBlendTarget::operator =(const FHierarchicalBlendTarget & RHS)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467854)

<a id="sym-1471547"></a>

## UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 375 · prototype

```
UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget(FHierarchicalBlendTarget && RHS)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467855)

<a id="sym-1471548"></a>

## UE::MovieScene::FHierarchicalBlendTarget::operator =

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 376 · prototype

```
FHierarchicalBlendTarget & UE::MovieScene::FHierarchicalBlendTarget::operator =(FHierarchicalBlendTarget && RHS)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467856)

<a id="sym-1471549"></a>

## UE::MovieScene::FHierarchicalBlendTarget::~FHierarchicalBlendTarget

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 378 · prototype

```
UE::MovieScene::FHierarchicalBlendTarget::~FHierarchicalBlendTarget()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467857)

<a id="sym-1471550"></a>

## UE::MovieScene::FHierarchicalBlendTarget::Add

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 384 · prototype

```
void UE::MovieScene::FHierarchicalBlendTarget::Add(int16 HBias)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467860)

Комментарий исходника

```
Add the specified HBias to this blend target.
Duplicates are not supported - if the HBias already exists in this chain, this function does nothing.
```

<a id="sym-1471551"></a>

## UE::MovieScene::FHierarchicalBlendTarget::Num

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 389 · prototype

```
int32 UE::MovieScene::FHierarchicalBlendTarget::Num() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467861)

Комментарий исходника

```
Return the number of hbiases that contribute to this blend target
```

<a id="sym-1471552"></a>

## UE::MovieScene::FHierarchicalBlendTarget::operator []

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 394 · prototype

```
int16 UE::MovieScene::FHierarchicalBlendTarget::operator [](int32 Index) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467862)

Комментарий исходника

```
Return the HBias at the specified index. Out of bounds indices will fail an assertion
```

<a id="sym-1471553"></a>

## UE::MovieScene::FHierarchicalBlendTarget::AsArray

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 399 · prototype

```
TArrayView<const int16> UE::MovieScene::FHierarchicalBlendTarget::AsArray() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467867)

Комментарий исходника

```
Convert this blend target into an array view
```

<a id="sym-1471554"></a>

## UE::MovieScene::FHierarchicalBlendTarget::GetCapacity

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 404 · function

```
uint16 UE::MovieScene::FHierarchicalBlendTarget::GetCapacity() const
```

AST · строки 404–407

```
406 Возвращает Capacity
```

<a id="sym-1471555"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 411 · function

```
uint32 UE::MovieScene::GetTypeHash(const FHierarchicalBlendTarget & In)
```

AST · строки 411–436

```
414 Объявляет — const void* Memory = In.GetMemory();
415 Объявляет — const uint32* Data32 = static_cast<const uint32*>(Memory);
417 Если (In.Capacity == InlineCapacity)
419   Операция — static_assert(sizeof(FHierarchicalBlendTarget) == sizeof(uint32)*4);
423   Возвращает HashCombine(Data32[0], Data32[1]) ^ HashCombine(Data32[2], Data32[3])
425 Иначе
427   Операция — static_assert(GrowAmount%4 == 0, "GrowAmount is not a multiple of 2 which is required for this loop to work");
428   Вызывает check(In.Capacity%4 == 0)
429   Объявляет — uint32 Hash = 0;
430   Цикл — for (int32 Index = 0; Index < In.Capacity/4; Index += 4)
432     Обновляет Hash операцией ^= с HashCombine(Data32[Index+0], Data32[Index+1]) ^ HashCombine(Data32[Index+2], Data32[Index+3])
434   Возвращает Hash
```

<a id="sym-1471556"></a>

## UE::MovieScene::operator <

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 437 · function

```
bool UE::MovieScene::operator <(const FHierarchicalBlendTarget & A,const FHierarchicalBlendTarget & B)
```

AST · строки 437–444

```
439 Если (A.Capacity != B.Capacity)
441   Возвращает A.Capacity < B.Capacity
443 Возвращает FMemory::Memcmp(A.GetMemory(), B.GetMemory(), sizeof(int16)*A.Capacity) < 0
```

<a id="sym-1471557"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 445 · function

```
bool UE::MovieScene::operator ==(const FHierarchicalBlendTarget & A,const FHierarchicalBlendTarget & B)
```

AST · строки 445–452

```
447 Если (A.Capacity != B.Capacity)
449   Возвращает false
451 Возвращает FMemory::Memcmp(A.GetMemory(), B.GetMemory(), sizeof(int16)*A.Capacity) == 0
```

<a id="sym-1471558"></a>

## UE::MovieScene::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 453 · function

```
bool UE::MovieScene::operator !=(const FHierarchicalBlendTarget & A,const FHierarchicalBlendTarget & B)
```

AST · строки 453–460

```
455 Если (A.Capacity != B.Capacity)
457   Возвращает true
459 Возвращает FMemory::Memcmp(A.GetMemory(), B.GetMemory(), sizeof(int16)*A.Capacity) != 0
```

<a id="sym-1471559"></a>

## UE::MovieScene::FHierarchicalBlendTarget::FreeAllocation

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 464 · prototype

```
void UE::MovieScene::FHierarchicalBlendTarget::FreeAllocation()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467858)

<a id="sym-1471560"></a>

## UE::MovieScene::FHierarchicalBlendTarget::GetMemory

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 466 · prototype

```
int16 * UE::MovieScene::FHierarchicalBlendTarget::GetMemory()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467863)

<a id="sym-1471561"></a>

## UE::MovieScene::FHierarchicalBlendTarget::GetMemory

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 467 · prototype

```
const int16 * UE::MovieScene::FHierarchicalBlendTarget::GetMemory() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467864)

<a id="sym-1471562"></a>

## UE::MovieScene::FHierarchicalBlendTarget::GetAllEntries

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 469 · prototype

```
TArrayView<int16> UE::MovieScene::FHierarchicalBlendTarget::GetAllEntries()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467865)

<a id="sym-1471563"></a>

## UE::MovieScene::FHierarchicalBlendTarget::GetAllEntries

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 470 · prototype

```
TArrayView<const int16> UE::MovieScene::FHierarchicalBlendTarget::GetAllEntries() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467866)

<a id="sym-1471564"></a>

## UE::MovieScene::FHierarchicalBlendTarget::Grow

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 472 · prototype

```
void UE::MovieScene::FHierarchicalBlendTarget::Grow(uint16 NewCapacity)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467859)

<a id="sym-1471565"></a>

## UE::MovieScene::FEntityGroupingPolicyKey::Invalid

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 496 · function

```
const FEntityGroupingPolicyKey UE::MovieScene::FEntityGroupingPolicyKey::Invalid()
```

Возвращает результат FEntityGroupingPolicyKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–496

```
496 Возвращает FEntityGroupingPolicyKey()
```

<a id="sym-1471566"></a>

## UE::MovieScene::FEntityGroupingPolicyKey::FEntityGroupingPolicyKey

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 498 · function

```
UE::MovieScene::FEntityGroupingPolicyKey::FEntityGroupingPolicyKey()
```

AST · строки 498–498

```
498 Пустое тело функции.
```

<a id="sym-1471567"></a>

## UE::MovieScene::FEntityGroupingPolicyKey::FEntityGroupingPolicyKey

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 499 · function

```
UE::MovieScene::FEntityGroupingPolicyKey::FEntityGroupingPolicyKey(int32 FromIndex)
```

AST · строки 499–499

```
499 Инициализирует — : Index(FromIndex)
499 Пустое тело функции.
```

<a id="sym-1471568"></a>

## UE::MovieScene::FEntityGroupingPolicyKey::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 501 · function

```
bool UE::MovieScene::FEntityGroupingPolicyKey::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 501–504

```
503 Возвращает Index != INDEX_NONE
```

<a id="sym-1471569"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 506 · function

```
uint32 UE::MovieScene::GetTypeHash(const FEntityGroupingPolicyKey & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает GetTypeHash(Key.Index)
```

<a id="sym-1471570"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 511 · function

```
bool UE::MovieScene::operator ==(const FEntityGroupingPolicyKey & A,const FEntityGroupingPolicyKey & B)
```

Результат определяет оператор == для левого операнда A.Index и правого операнда B.Index.

AST · строки 511–514

```
513 Возвращает A.Index == B.Index
```

<a id="sym-1471571"></a>

## UE::MovieScene::ENUM_CLASS_FLAGS

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 528 · prototype

```
UE::MovieScene::ENUM_CLASS_FLAGS(EEntityGroupFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1471572"></a>

## UE::MovieScene::FEntityGroupID::Invalid

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 535 · function

```
const FEntityGroupID UE::MovieScene::FEntityGroupID::Invalid()
```

Возвращает результат FEntityGroupID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–535

```
535 Возвращает FEntityGroupID()
```

<a id="sym-1471573"></a>

## UE::MovieScene::FEntityGroupID::FEntityGroupID

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 541 · function

```
UE::MovieScene::FEntityGroupID::FEntityGroupID()
```

AST · строки 541–541

```
541 Пустое тело функции.
```

<a id="sym-1471574"></a>

## UE::MovieScene::FEntityGroupID::FEntityGroupID

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 542 · function

```
UE::MovieScene::FEntityGroupID::FEntityGroupID(const FEntityGroupingPolicyKey InPolicyKey,int32 InGroupIndex)
```

AST · строки 542–542

```
542 Инициализирует — : PolicyKey(InPolicyKey), GroupIndex(InGroupIndex)
542 Пустое тело функции.
```

<a id="sym-1471575"></a>

## UE::MovieScene::FEntityGroupID::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 547 · function

```
bool UE::MovieScene::FEntityGroupID::IsValid() const
```

AST · строки 547–550

```
549 Возвращает PolicyKey.IsValid() && GroupIndex != INDEX_NONE
```

<a id="sym-1471576"></a>

## UE::MovieScene::FEntityGroupID::HasGroup

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 558 · function

```
bool UE::MovieScene::FEntityGroupID::HasGroup() const
```

AST · строки 558–561

```
560 Возвращает PolicyKey.IsValid() && GroupIndex != INDEX_NONE && !EnumHasAnyFlags(Flags, EEntityGroupFlags::RemovedFromGroup)
```

<a id="sym-1471577"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 563 · function

```
uint32 UE::MovieScene::GetTypeHash(const FEntityGroupID & GroupID)
```

AST · строки 563–566

```
565 Возвращает HashCombine(GetTypeHash(GroupID.PolicyKey.Index), GetTypeHash(GroupID.GroupIndex))
```

<a id="sym-1471578"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 568 · function

```
bool UE::MovieScene::operator ==(const FEntityGroupID & A,const FEntityGroupID & B)
```

AST · строки 568–571

```
570 Возвращает A.PolicyKey == B.PolicyKey && A.GroupIndex == B.GroupIndex
```

<a id="sym-1471579"></a>

## UE::MovieScene::FBuiltInComponentTypes::~FBuiltInComponentTypes

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 579 · prototype

```
UE::MovieScene::FBuiltInComponentTypes::~FBuiltInComponentTypes()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467874)

<a id="sym-1471580"></a>

## UE::MovieScene::FBuiltInComponentTypes::Destroy

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 844 · prototype

```
void UE::MovieScene::FBuiltInComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467875)

<a id="sym-1471581"></a>

## UE::MovieScene::FBuiltInComponentTypes::Get

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 846 · prototype

```
FBuiltInComponentTypes * UE::MovieScene::FBuiltInComponentTypes::Get()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467876)

<a id="sym-1471582"></a>

## UE::MovieScene::FBuiltInComponentTypes::IsBoundObjectGarbage

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 848 · function

```
bool UE::MovieScene::FBuiltInComponentTypes::IsBoundObjectGarbage(UObject * InObject)
```

AST · строки 848–851

```
850 Возвращает InObject == nullptr || !IsValidChecked(InObject) || InObject->IsUnreachable()
```

<a id="sym-1471583"></a>

## UE::MovieScene::FBuiltInComponentTypes::GetBaseValueComponentType

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 853 · prototype

```
FComponentTypeID UE::MovieScene::FBuiltInComponentTypes::GetBaseValueComponentType(const FComponentTypeID & InResultComponentType)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467877)

<a id="sym-1471584"></a>

## UE::MovieScene::FBuiltInComponentTypes::FBuiltInComponentTypes

Source/Runtime/MovieScene/Public/EntitySystem/BuiltInComponentTypes.h, строка 857 · prototype

```
UE::MovieScene::FBuiltInComponentTypes::FBuiltInComponentTypes()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467872)

<a id="sym-1471585"></a>

## UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 27 · prototype

```
UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator(const FEntityManager * InManager)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467878)

Комментарий исходника

```
End iterator constructor
```

<a id="sym-1471586"></a>

## UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 35 · prototype

```
UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator(const FEntityManager * InManager,const FEntityComponentFilter * InFilter)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467879)

Комментарий исходника

```
Construction from the entity manager to iterate, and a filter

@param InManager        The entity manager to iterate
@param InFilter         Filter that defines the components to match. Copied into this object.
```

<a id="sym-1471587"></a>

## UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 37 · prototype

```
UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator(FEntityAllocationIterator &&)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467880)

<a id="sym-1471588"></a>

## UE::MovieScene::FEntityAllocationIterator::operator =

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 38 · prototype

```
FEntityAllocationIterator & UE::MovieScene::FEntityAllocationIterator::operator =(FEntityAllocationIterator &&)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467881)

<a id="sym-1471589"></a>

## UE::MovieScene::FEntityAllocationIterator::~FEntityAllocationIterator

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 43 · prototype

```
UE::MovieScene::FEntityAllocationIterator::~FEntityAllocationIterator()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467882)

Комментарий исходника

```
Destructor
```

<a id="sym-1471590"></a>

## UE::MovieScene::FEntityAllocationIterator::operator *

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 49 · prototype

```
FEntityAllocationIteratorItem UE::MovieScene::FEntityAllocationIterator::operator *() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467885)

Комментарий исходника

```
Retrieve the entity allocation that this iterator represents. Only valid if this iterator != end()
```

<a id="sym-1471591"></a>

## UE::MovieScene::FEntityAllocationIterator::operator ++

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 55 · prototype

```
FEntityAllocationIterator & UE::MovieScene::FEntityAllocationIterator::operator ++()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467884)

Комментарий исходника

```
Increment this iterator to the next matching allocation. Only valid if this iterator != end()
```

<a id="sym-1471592"></a>

## UE::MovieScene::FEntityAllocationIterator::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 61 · prototype

```
bool UE::MovieScene::FEntityAllocationIterator::operator !=(const FEntityAllocationIterator & Other) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467883)

Комментарий исходника

```
Test whether this iterator is valid (ie not at the end of the iteration)
```

<a id="sym-1471593"></a>

## UE::MovieScene::FEntityAllocationIterator::FindMatchingAllocationStartingAt

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 68 · prototype

```
int32 UE::MovieScene::FEntityAllocationIterator::FindMatchingAllocationStartingAt(int32 Index) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467886)

Комментарий исходника

```
Find the index of the next allocation that matches our filter
```

<a id="sym-1471594"></a>

## UE::MovieScene::FEntityAllocationIteratorProxy::FEntityAllocationIteratorProxy

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 86 · function

```
UE::MovieScene::FEntityAllocationIteratorProxy::FEntityAllocationIteratorProxy(const FEntityManager * InManager,const FEntityComponentFilter * InFilter)
```

AST · строки 86–88

```
87 Инициализирует — : Manager(InManager), Filter(InFilter)
88 Пустое тело функции.
```

<a id="sym-1471595"></a>

## UE::MovieScene::FEntityAllocationIteratorProxy::begin

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 91 · function

```
FEntityAllocationIterator UE::MovieScene::FEntityAllocationIteratorProxy::begin() const
```

Возвращает результат FEntityAllocationIterator с аргументами Manager, Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает FEntityAllocationIterator(Manager, Filter)
```

<a id="sym-1471596"></a>

## UE::MovieScene::FEntityAllocationIteratorProxy::end

Source/Runtime/MovieScene/Public/EntitySystem/EntityAllocationIterator.h, строка 92 · function

```
FEntityAllocationIterator UE::MovieScene::FEntityAllocationIteratorProxy::end() const
```

Возвращает результат FEntityAllocationIterator с аргументами Manager. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает FEntityAllocationIterator(Manager)
```

<a id="sym-1471597"></a>

## IMovieSceneBlenderSystemSupport::GetBlenderSystem

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneBlenderSystemSupport.h, строка 30 · prototype

```
TSubclassOf<UMovieSceneBlenderSystem> IMovieSceneBlenderSystemSupport::GetBlenderSystem() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471598"></a>

## IMovieSceneBlenderSystemSupport::SetBlenderSystem

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneBlenderSystemSupport.h, строка 31 · prototype

```
void IMovieSceneBlenderSystemSupport::SetBlenderSystem(TSubclassOf<UMovieSceneBlenderSystem> BlenderSystemClass)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471599"></a>

## IMovieSceneBlenderSystemSupport::GetSupportedBlenderSystems

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneBlenderSystemSupport.h, строка 32 · prototype

```
void IMovieSceneBlenderSystemSupport::GetSupportedBlenderSystems(TArray<TSubclassOf<UMovieSceneBlenderSystem>> & OutSystemClasses) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471600"></a>

## IMovieSceneEntityDecorator::ExtendEntity

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityDecorator.h, строка 29 · function

```
void IMovieSceneEntityDecorator::ExtendEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

Передаёт управление ExtendEntityImpl с аргументами EntityLinker, Params, OutImportedEntity. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает ExtendEntityImpl(EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1471601"></a>

## IMovieSceneEntityDecorator::ExtendEntityImpl

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityDecorator.h, строка 36 · prototype

```
void IMovieSceneEntityDecorator::ExtendEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471602"></a>

## UE::MovieScene::FImportedEntity::IsEmpty

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 48 · function

```
bool UE::MovieScene::FImportedEntity::IsEmpty() const
```

AST · строки 48–51

```
50 Возвращает Builders.Num() == 0
```

<a id="sym-1471603"></a>

## UE::MovieScene::FImportedEntity::AddBuilder

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 54 · function

```
void UE::MovieScene::FImportedEntity::AddBuilder(BuilderType && InBuilder)
```

AST · строки 54–57

```
56 Вызывает Builders.Add(Forward<BuilderType>(InBuilder))
```

<a id="sym-1471604"></a>

## UE::MovieScene::FImportedEntity::Manufacture

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 59 · prototype

```
FMovieSceneEntityID UE::MovieScene::FImportedEntity::Manufacture(const FEntityImportParams & Params,FEntityManager * EntityManager)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467888)

<a id="sym-1471605"></a>

## UE::MovieScene::FEntityImportSequenceParams::FEntityImportSequenceParams

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 68 · function

```
UE::MovieScene::FEntityImportSequenceParams::FEntityImportSequenceParams()
```

AST · строки 68–76

```
69 Инициализирует — : HierarchicalBias(0) , SequenceID(MovieSceneSequenceID::Root) , DefaultCompletionMode(EMovieSceneCompletionMode::KeepState) , SubSectionFlags(EMovieSceneSubSectionFlags::None) , bPreRoll(false) , bPostRoll(false) , bDynamicWeighting(false)
76 Пустое тело функции.
```

<a id="sym-1471606"></a>

## UE::MovieScene::FEntityImportParams::GetObjectBindingID

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 104 · prototype

```
FGuid UE::MovieScene::FEntityImportParams::GetObjectBindingID() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467887)

<a id="sym-1471607"></a>

## IMovieSceneEntityProvider::PopulateEvaluationField

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 135 · function

```
bool IMovieSceneEntityProvider::PopulateEvaluationField(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

Возвращает результат PopulateEvaluationFieldImpl с аргументами EffectiveRange, InMetaData, OutFieldBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает PopulateEvaluationFieldImpl(EffectiveRange, InMetaData, OutFieldBuilder)
```

<a id="sym-1471608"></a>

## IMovieSceneEntityProvider::ImportEntity

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 141 · prototype

```
void IMovieSceneEntityProvider::ImportEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467889)

<a id="sym-1471609"></a>

## IMovieSceneEntityProvider::InterrogateEntity

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 142 · prototype

```
void IMovieSceneEntityProvider::InterrogateEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467890)

<a id="sym-1471610"></a>

## IMovieSceneEntityProvider::ImportEntityImpl

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 146 · prototype

```
void IMovieSceneEntityProvider::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471611"></a>

## IMovieSceneEntityProvider::InterrogateEntityImpl

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 147 · function

```
void IMovieSceneEntityProvider::InterrogateEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

Передаёт управление ImportEntityImpl с аргументами EntityLinker, Params, OutImportedEntity. Сам вызов записан как отдельная инструкция.

AST · строки 147–147

```
147 Вызывает ImportEntityImpl(EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1471612"></a>

## IMovieSceneEntityProvider::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneEntityProvider.h, строка 150 · function

```
bool IMovieSceneEntityProvider::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–150

```
150 Возвращает false
```

<a id="sym-1471613"></a>

## UE::MovieScene::FPropertyComponentView::FPropertyComponentView

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 41 · function

```
UE::MovieScene::FPropertyComponentView::FPropertyComponentView(T & InData)
```

AST · строки 41–41

```
41 Инициализирует — : Data(&InData), DataSizeof(sizeof(T))
41 Пустое тело функции.
```

<a id="sym-1471614"></a>

## UE::MovieScene::FPropertyComponentView::FPropertyComponentView

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 44 · function

```
UE::MovieScene::FPropertyComponentView::FPropertyComponentView(void * InData,int32 InDataSizeof)
```

AST · строки 44–44

```
44 Инициализирует — : Data(InData), DataSizeof(InDataSizeof)
44 Пустое тело функции.
```

<a id="sym-1471615"></a>

## UE::MovieScene::FPropertyComponentView::Sizeof

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 49 · function

```
int32 UE::MovieScene::FPropertyComponentView::Sizeof() const
```

AST · строки 49–49

```
49 Возвращает DataSizeof
```

<a id="sym-1471616"></a>

## UE::MovieScene::FPropertyComponentView::ReinterpretCast

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 55 · function

```
T & UE::MovieScene::FPropertyComponentView::ReinterpretCast() const
```

Границы Ctags · строки 55–55

```
55 Вызывает check(sizeof(T) <= DataSizeof)
55 Возвращает *static_cast<T*>(Data)
```

<a id="sym-1471617"></a>

## UE::MovieScene::FConstPropertyComponentView::FConstPropertyComponentView

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 67 · function

```
UE::MovieScene::FConstPropertyComponentView::FConstPropertyComponentView(const T & InData)
```

AST · строки 67–67

```
67 Инициализирует — : Data(&InData), DataSizeof(sizeof(T))
67 Пустое тело функции.
```

<a id="sym-1471618"></a>

## UE::MovieScene::FConstPropertyComponentView::FConstPropertyComponentView

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 70 · function

```
UE::MovieScene::FConstPropertyComponentView::FConstPropertyComponentView(const void * InData,int32 InDataSizeof)
```

AST · строки 70–70

```
70 Инициализирует — : Data(InData), DataSizeof(InDataSizeof)
70 Пустое тело функции.
```

<a id="sym-1471619"></a>

## UE::MovieScene::FConstPropertyComponentView::Sizeof

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 75 · function

```
int32 UE::MovieScene::FConstPropertyComponentView::Sizeof() const
```

AST · строки 75–75

```
75 Возвращает DataSizeof
```

<a id="sym-1471620"></a>

## UE::MovieScene::FConstPropertyComponentView::ReinterpretCast

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 81 · function

```
const T & UE::MovieScene::FConstPropertyComponentView::ReinterpretCast() const
```

Границы Ctags · строки 81–81

```
81 Вызывает check(sizeof(T) <= DataSizeof)
81 Возвращает *static_cast<const T*>(Data)
```

<a id="sym-1471621"></a>

## UE::MovieScene::FPropertyComponentArrayView::FPropertyComponentArrayView

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 94 · function

```
UE::MovieScene::FPropertyComponentArrayView::FPropertyComponentArrayView(TArray<T,Allocator> & InRange)
```

AST · строки 94–98

```
95 Инициализирует — : Data(InRange.GetData()) , DataSizeof(sizeof(T)) , ArrayNum(InRange.Num())
98 Пустое тело функции.
```

<a id="sym-1471622"></a>

## UE::MovieScene::FPropertyComponentArrayView::Num

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 101 · function

```
int32 UE::MovieScene::FPropertyComponentArrayView::Num() const
```

AST · строки 101–104

```
103 Возвращает ArrayNum
```

<a id="sym-1471623"></a>

## UE::MovieScene::FPropertyComponentArrayView::Sizeof

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 107 · function

```
int32 UE::MovieScene::FPropertyComponentArrayView::Sizeof() const
```

AST · строки 107–110

```
109 Возвращает DataSizeof
```

<a id="sym-1471624"></a>

## UE::MovieScene::FPropertyComponentArrayView::ReinterpretCast

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 114 · function

```
TArrayView<T> UE::MovieScene::FPropertyComponentArrayView::ReinterpretCast() const
```

AST · строки 114–118

```
116 Вызывает check(sizeof(T) == DataSizeof)
117 Возвращает MakeArrayView(static_cast<T*>(Data), ArrayNum)
```

<a id="sym-1471625"></a>

## UE::MovieScene::FPropertyComponentArrayView::operator []

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 121 · function

```
FPropertyComponentView UE::MovieScene::FPropertyComponentArrayView::operator [](int32 Index)
```

AST · строки 121–125

```
123 Вызывает check(Index < ArrayNum)
124 Возвращает FPropertyComponentView(static_cast<uint8*>(Data) + DataSizeof*Index, DataSizeof)
```

<a id="sym-1471626"></a>

## UE::MovieScene::FPropertyComponentArrayView::operator []

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 128 · function

```
FConstPropertyComponentView UE::MovieScene::FPropertyComponentArrayView::operator [](int32 Index) const
```

AST · строки 128–132

```
130 Вызывает check(Index < ArrayNum)
131 Возвращает FConstPropertyComponentView(static_cast<uint8*>(Data) + DataSizeof*Index, DataSizeof)
```

<a id="sym-1471627"></a>

## UE::MovieScene::IInitialValueProcessor::~IInitialValueProcessor

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 143 · prototype

```
UE::MovieScene::IInitialValueProcessor::~IInitialValueProcessor()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471628"></a>

## UE::MovieScene::IInitialValueProcessor::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 146 · prototype

```
void UE::MovieScene::IInitialValueProcessor::Initialize(UMovieSceneEntitySystemLinker * Linker,FInitialValueCache * InitialValueCache)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471629"></a>

## UE::MovieScene::IInitialValueProcessor::PopulateFilter

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 148 · prototype

```
void UE::MovieScene::IInitialValueProcessor::PopulateFilter(FEntityComponentFilter & OutFilter) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471630"></a>

## UE::MovieScene::IInitialValueProcessor::Process

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 150 · prototype

```
void UE::MovieScene::IInitialValueProcessor::Process(const FEntityAllocation * Allocation,const FComponentMask & AllocationType)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471631"></a>

## UE::MovieScene::IInitialValueProcessor::Finalize

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 152 · prototype

```
void UE::MovieScene::IInitialValueProcessor::Finalize()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471632"></a>

## UE::MovieScene::IPropertyComponentHandler::~IPropertyComponentHandler

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 158 · prototype

```
UE::MovieScene::IPropertyComponentHandler::~IPropertyComponentHandler()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471633"></a>

## UE::MovieScene::IPropertyComponentHandler::SupportsProperty

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 160 · prototype

```
bool UE::MovieScene::IPropertyComponentHandler::SupportsProperty(const FPropertyDefinition & Definition,const FProperty & InProperty) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471634"></a>

## UE::MovieScene::IPropertyComponentHandler::CoercePropertyValue

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 161 · prototype

```
FIntermediatePropertyValue UE::MovieScene::IPropertyComponentHandler::CoercePropertyValue(const FPropertyDefinition & Definition,const FProperty & InProperty,const FSourcePropertyValue & InPropertyValue) const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471635"></a>

## UE::MovieScene::IPropertyComponentHandler::UnpackChannels

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 162 · prototype

```
void UE::MovieScene::IPropertyComponentHandler::UnpackChannels(const FPropertyDefinition & Definition,const FProperty & Property,const FIntermediatePropertyValueConstRef & Value,FUnpackedChannelValues & OutUnpackedValues) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471636"></a>

## UE::MovieScene::IPropertyComponentHandler::ScheduleSetterTasks

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 174 · prototype

```
void UE::MovieScene::IPropertyComponentHandler::ScheduleSetterTasks(const FPropertyDefinition & Definition,TArrayView<const FPropertyCompositeDefinition> Composites,const FPropertyStats & Stats,IEntitySystemScheduler * TaskScheduler,UMovieSceneEntitySystemLinker * Linker)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471637"></a>

## UE::MovieScene::IPropertyComponentHandler::DispatchSetterTasks

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 175 · prototype

```
void UE::MovieScene::IPropertyComponentHandler::DispatchSetterTasks(const FPropertyDefinition & Definition,TArrayView<const FPropertyCompositeDefinition> Composites,const FPropertyStats & Stats,FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents,UMovieSceneEntitySystemLinker * Linker)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471638"></a>

## UE::MovieScene::IPropertyComponentHandler::DispatchInitializePropertyMetaDataTasks

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 186 · function

```
void UE::MovieScene::IPropertyComponentHandler::DispatchInitializePropertyMetaDataTasks(const FPropertyDefinition & Definition,FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents,UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1471639"></a>

## UE::MovieScene::IPropertyComponentHandler::GetPreAnimatedStateStorage

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 194 · function

```
TSharedPtr<IPreAnimatedStorage> UE::MovieScene::IPropertyComponentHandler::GetPreAnimatedStateStorage(const FPropertyDefinition & Definition,FPreAnimatedStateExtension * Container)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 194–194

```
194 Возвращает nullptr
```

<a id="sym-1471640"></a>

## UE::MovieScene::IPropertyComponentHandler::RecomposeBlendOperational

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 206 · prototype

```
void UE::MovieScene::IPropertyComponentHandler::RecomposeBlendOperational(const FPropertyDefinition & Definition,TArrayView<const FPropertyCompositeDefinition> Composites,const FValueDecompositionParams & Params,UMovieSceneBlenderSystem * Blender,const FIntermediatePropertyValueConstRef & InCurrentValue,TArrayView<FIntermediatePropertyValue> OutResult)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471641"></a>

## UE::MovieScene::IPropertyComponentHandler::RecomposeBlendChannel

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 218 · prototype

```
void UE::MovieScene::IPropertyComponentHandler::RecomposeBlendChannel(const FPropertyDefinition & Definition,TArrayView<const FPropertyCompositeDefinition> Composites,int32 CompositeIndex,const FValueDecompositionParams & Params,UMovieSceneBlenderSystem * Blender,double InCurrentValue,TArrayView<double> OutResults)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471642"></a>

## UE::MovieScene::IPropertyComponentHandler::RebuildOperational

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 229 · prototype

```
void UE::MovieScene::IPropertyComponentHandler::RebuildOperational(const FPropertyDefinition & Definition,TArrayView<const FPropertyCompositeDefinition> Composites,const TArrayView<FMovieSceneEntityID> & EntityIDs,UMovieSceneEntitySystemLinker * Linker,FPropertyComponentArrayView OutResult)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471643"></a>

## UE::MovieScene::IPropertyComponentHandler::MakeInitialValueProcessor

Source/Runtime/MovieScene/Public/EntitySystem/IMovieScenePropertyComponentHandler.h, строка 234 · prototype

```
TSharedPtr<IInitialValueProcessor> UE::MovieScene::IPropertyComponentHandler::MakeInitialValueProcessor(const FPropertyDefinition & Definition)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471644"></a>

## UE::MovieScene::FTaskID::FTaskID

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 24 · function

```
UE::MovieScene::FTaskID::FTaskID()
```

AST · строки 24–26

```
25 Инициализирует — : Index(INDEX_NONE)
26 Пустое тело функции.
```

<a id="sym-1471645"></a>

## UE::MovieScene::FTaskID::FTaskID

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 28 · function

```
UE::MovieScene::FTaskID::FTaskID(int32 InIndex)
```

AST · строки 28–30

```
29 Инициализирует — : Index(InIndex)
30 Пустое тело функции.
```

<a id="sym-1471646"></a>

## UE::MovieScene::FTaskID::None

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 32 · function

```
FTaskID UE::MovieScene::FTaskID::None()
```

Возвращает результат FTaskID с аргументами INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FTaskID(INDEX_NONE)
```

<a id="sym-1471647"></a>

## UE::MovieScene::FTaskID::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 37 · function

```
UE::MovieScene::FTaskID::operator bool() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

Границы Ctags · строки 37–40

```
39 Возвращает Index != INDEX_NONE
```

<a id="sym-1471648"></a>

## UE::MovieScene::FTaskParams::FTaskParams

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 45 · function

```
UE::MovieScene::FTaskParams::FTaskParams(const TStatId & InStatId)
```

Границы Ctags · строки 45–57

```
52 Записывает в bForceGameThread значение false
53 Записывает в bSerialTasks значение false
54 Записывает в bForcePropagateDownstream значение false
55 Записывает в bForceConsumeUpstream значение false
56 Записывает в bForcePrePostTask значение false
```

<a id="sym-1471649"></a>

## UE::MovieScene::FTaskParams::FTaskParams

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 59 · function

```
UE::MovieScene::FTaskParams::FTaskParams(const TCHAR * InDebugName,const TStatId & InStatId=TStatId ())
```

Границы Ctags · строки 59–71

```
66 Записывает в bForceGameThread значение false
67 Записывает в bSerialTasks значение false
68 Записывает в bForcePropagateDownstream значение false
69 Записывает в bForceConsumeUpstream значение false
70 Записывает в bForcePrePostTask значение false
```

<a id="sym-1471650"></a>

## UE::MovieScene::FTaskParams::Stat

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 76 · function

```
FTaskParams & UE::MovieScene::FTaskParams::Stat(const TStatId & InStatId)
```

Границы Ctags · строки 76–80

```
78 Записывает в StatId значение InStatId
79 Возвращает *this
```

<a id="sym-1471651"></a>

## UE::MovieScene::FTaskParams::ForceGameThread

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 85 · function

```
FTaskParams & UE::MovieScene::FTaskParams::ForceGameThread()
```

Границы Ctags · строки 85–89

```
87 Записывает в bForceGameThread значение true
88 Возвращает *this
```

<a id="sym-1471652"></a>

## UE::MovieScene::FTaskParams::ForcePrePostTask

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 94 · function

```
FTaskParams & UE::MovieScene::FTaskParams::ForcePrePostTask()
```

Границы Ctags · строки 94–98

```
96 Записывает в bForcePrePostTask значение true
97 Возвращает *this
```

<a id="sym-1471653"></a>

## UE::MovieScene::ITaskContext::~ITaskContext

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 114 · prototype

```
UE::MovieScene::ITaskContext::~ITaskContext()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471654"></a>

## UE::MovieScene::TAnonTaskWrapper::TAnonTaskWrapper

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 123 · function

```
UE::MovieScene::TAnonTaskWrapper::TAnonTaskWrapper(ArgTypes &&...InArgs)
```

AST · строки 123–125

```
124 Инициализирует — : Task{ Forward<ArgTypes>(InArgs)... }
125 Пустое тело функции.
```

<a id="sym-1471655"></a>

## UE::MovieScene::TAnonTaskWrapper::Execute

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 127 · function

```
void UE::MovieScene::TAnonTaskWrapper::Execute(const ITaskContext * Context,FEntityAllocationWriteContext WriteContext)
```

AST · строки 127–130

```
129 Вызывает static_cast<const TAnonTaskWrapper<TaskType>*>(Context)->Task.Run(WriteContext)
```

<a id="sym-1471656"></a>

## UE::MovieScene::TMemberFunctionTaskWrapper::TMemberFunctionTaskWrapper

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 141 · function

```
UE::MovieScene::TMemberFunctionTaskWrapper::TMemberFunctionTaskWrapper(ClassType * InClassPtr,MemberFunctionPtr InFunctionPtr)
```

AST · строки 141–144

```
142 Инициализирует — : ClassPtr(InClassPtr) , FunctionPtr(InFunctionPtr)
144 Пустое тело функции.
```

<a id="sym-1471657"></a>

## UE::MovieScene::TMemberFunctionTaskWrapper::Execute

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 146 · function

```
void UE::MovieScene::TMemberFunctionTaskWrapper::Execute(const ITaskContext * Context,FEntityAllocationWriteContext WriteContext)
```

AST с фрагментами · строки 146–150

```
148 Объявляет — const TMemberFunctionTaskWrapper<ClassType>* This = static_cast<const TMemberFunctionTaskWrapper<ClassType>*>(Context);
149 Вызывает (This->ClassPtr->*This->FunctionPtr)()
```

<a id="sym-1471658"></a>

## UE::MovieScene::IEntitySystemScheduler::AddTask

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 173 · function

```
FTaskID UE::MovieScene::IEntitySystemScheduler::AddTask(const FTaskParams & InParams,TaskArgTypes &&...Args)
```

AST · строки 173–177

```
175 Объявляет — TaskFunctionPtr Function(TInPlaceType<UnboundTaskFunctionPtr>(), TAnonTaskWrapper<TaskType>::Execute);
176 Возвращает AddTask(InParams, MakeShared<TAnonTaskWrapper<TaskType>>(Forward<TaskArgTypes>(Args)...), Function)
```

<a id="sym-1471659"></a>

## UE::MovieScene::IEntitySystemScheduler::AddMemberFunctionTask

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 186 · function

```
FTaskID UE::MovieScene::IEntitySystemScheduler::AddMemberFunctionTask(const FTaskParams & InParams,TaskType * Instance,typename TMemberFunctionTaskWrapper<TaskType>::MemberFunctionPtr FunctionPtr)
```

AST · строки 186–190

```
188 Объявляет — TaskFunctionPtr Function(TInPlaceType<UnboundTaskFunctionPtr>(), TMemberFunctionTaskWrapper<TaskType>::Execute);
189 Возвращает AddTask(InParams, MakeShared<TMemberFunctionTaskWrapper<TaskType>>(Instance, FunctionPtr), Function)
```

<a id="sym-1471660"></a>

## UE::MovieScene::IEntitySystemScheduler::AddNullTask

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 195 · prototype

```
FTaskID UE::MovieScene::IEntitySystemScheduler::AddNullTask()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467891)

Комментарий исходника

```
Add a 'null' task that can be used to join many tasks into a single dependency
```

<a id="sym-1471661"></a>

## UE::MovieScene::IEntitySystemScheduler::AddTask

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 200 · prototype

```
FTaskID UE::MovieScene::IEntitySystemScheduler::AddTask(const FTaskParams & InParams,TSharedPtr<ITaskContext> InTaskContext,TaskFunctionPtr InTaskFunction)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467892)

Комментарий исходника

```
Add an anonymous unbound task for doing non-ecs work
```

<a id="sym-1471662"></a>

## UE::MovieScene::IEntitySystemScheduler::CreateForkedAllocationTask

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 205 · prototype

```
FTaskID UE::MovieScene::IEntitySystemScheduler::CreateForkedAllocationTask(const FTaskParams & InParams,TSharedPtr<ITaskContext> InTaskContext,TaskFunctionPtr InTaskFunction,TFunctionRef<void (FEntityAllocationIteratorItem,TArray<FPreLockedDataPtr> &)> InPreLockFunc,const FEntityComponentFilter & Filter,const FComponentMask & ReadDeps,const FComponentMask & WriteDeps)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467893)

Комментарий исходника

```
Create one task for each of the entity allocations that match the specified filter
```

<a id="sym-1471663"></a>

## UE::MovieScene::IEntitySystemScheduler::AddPrerequisite

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 210 · prototype

```
void UE::MovieScene::IEntitySystemScheduler::AddPrerequisite(FTaskID Prerequisite,FTaskID Subsequent)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467894)

Комментарий исходника

```
Define a prerequisite for the given task
```

<a id="sym-1471664"></a>

## UE::MovieScene::IEntitySystemScheduler::AddChildBack

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 215 · prototype

```
void UE::MovieScene::IEntitySystemScheduler::AddChildBack(FTaskID Parent,FTaskID Child)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467895)

Комментарий исходника

```
Add a child to the front of a previously created 'forked' task. Used for defining 'PreTask' work
```

<a id="sym-1471665"></a>

## UE::MovieScene::IEntitySystemScheduler::AddChildFront

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 220 · prototype

```
void UE::MovieScene::IEntitySystemScheduler::AddChildFront(FTaskID Parent,FTaskID Child)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467896)

Комментарий исходника

```
Add a child to the back of a previously created 'forked' task. Used for defining 'PostTask' work
```

<a id="sym-1471666"></a>

## UE::MovieScene::IEntitySystemScheduler::IEntitySystemScheduler

Source/Runtime/MovieScene/Public/EntitySystem/IMovieSceneTaskScheduler.h, строка 224 · prototype

```
UE::MovieScene::IEntitySystemScheduler::IEntitySystemScheduler()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471667"></a>

## UMovieSceneBindingLifetimeSystem::UMovieSceneBindingLifetimeSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBindingLifetimeSystem.h, строка 22 · prototype

```
UMovieSceneBindingLifetimeSystem::UMovieSceneBindingLifetimeSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467897)

<a id="sym-1471668"></a>

## UMovieSceneBindingLifetimeSystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBindingLifetimeSystem.h, строка 26 · prototype

```
void UMovieSceneBindingLifetimeSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467898)

<a id="sym-1471669"></a>

## UMovieSceneBlenderSystem::GetBlenderSystemClass

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystem.h, строка 56 · prototype

```
TSubclassOf<UMovieSceneBlenderSystem> UMovieSceneBlenderSystem::GetBlenderSystemClass(FMovieSceneBlenderSystemID InSystemID)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467901)

Комментарий исходника

```
Get a blender system class, given a blender system ID.
```

<a id="sym-1471670"></a>

## UMovieSceneBlenderSystem::GetBlenderSystemID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystem.h, строка 62 · function

```
FMovieSceneBlenderSystemID UMovieSceneBlenderSystem::GetBlenderSystemID()
```

AST · строки 62–67

```
64 Объявляет — UMovieSceneBlenderSystem* DefaultObject = BlenderSystemClass::StaticClass()->template GetDefaultObject<UMovieSceneBlenderSystem>();
65 Вызывает check(DefaultObject)
66 Возвращает DefaultObject->SystemID
```

<a id="sym-1471671"></a>

## UMovieSceneBlenderSystem::GetBlenderSystemID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystem.h, строка 72 · prototype

```
FMovieSceneBlenderSystemID UMovieSceneBlenderSystem::GetBlenderSystemID() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467903)

Комментарий исходника

```
Get the unique ID for this blender system's underlying type.
```

<a id="sym-1471672"></a>

## UMovieSceneBlenderSystem::AllocateBlendChannel

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystem.h, строка 78 · prototype

```
FMovieSceneBlendChannelID UMovieSceneBlenderSystem::AllocateBlendChannel()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467904)

Комментарий исходника

```
Allocate a new blend channel.
@note Must be released when it is no longer needed in order to prevent leaking channels.
```

<a id="sym-1471673"></a>

## UMovieSceneBlenderSystem::ReleaseBlendChannel

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystem.h, строка 83 · prototype

```
void UMovieSceneBlenderSystem::ReleaseBlendChannel(FMovieSceneBlendChannelID BlendChannelID)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467905)

Комментарий исходника

```
Release a previously allocated blend channel.
```

<a id="sym-1471674"></a>

## UMovieSceneBlenderSystem::GetSelectionPriority

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystem.h, строка 88 · function

```
int32 UMovieSceneBlenderSystem::GetSelectionPriority() const
```

AST · строки 88–91

```
90 Возвращает SelectionPriority
```

<a id="sym-1471675"></a>

## UMovieSceneBlenderSystem::GetBlenderTypeTag

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystem.h, строка 96 · function

```
UE::MovieScene::FComponentTypeID UMovieSceneBlenderSystem::GetBlenderTypeTag() const
```

AST · строки 96–99

```
98 Возвращает BlenderTypeTag
```

<a id="sym-1471676"></a>

## UMovieSceneBlenderSystem::UMovieSceneBlenderSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystem.h, строка 103 · prototype

```
UMovieSceneBlenderSystem::UMovieSceneBlenderSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467902)

<a id="sym-1471677"></a>

## UMovieSceneBlenderSystem::IsRelevantImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystem.h, строка 105 · prototype

```
bool UMovieSceneBlenderSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467906)

<a id="sym-1471678"></a>

## UMovieSceneBlenderSystem::CompactBlendChannels

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystem.h, строка 107 · prototype

```
void UMovieSceneBlenderSystem::CompactBlendChannels()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467907)

<a id="sym-1471679"></a>

## FMovieSceneBlenderSystemID::FMovieSceneBlenderSystemID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 23 · function

```
FMovieSceneBlenderSystemID::FMovieSceneBlenderSystemID()
```

AST · строки 23–23

```
23 Инициализирует — : Value(TNumericLimits<uint8>::Max())
23 Пустое тело функции.
```

<a id="sym-1471680"></a>

## FMovieSceneBlenderSystemID::FMovieSceneBlenderSystemID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 24 · function

```
FMovieSceneBlenderSystemID::FMovieSceneBlenderSystemID(uint8 InValue)
```

AST · строки 24–24

```
24 Инициализирует — : Value(InValue)
24 Пустое тело функции.
```

<a id="sym-1471681"></a>

## FMovieSceneBlenderSystemID::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 26 · function

```
bool FMovieSceneBlenderSystemID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда Invalid.Value.

AST · строки 26–26

```
26 Возвращает Value != Invalid.Value
```

<a id="sym-1471682"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 28 · function

```
uint32 GetTypeHash(FMovieSceneBlenderSystemID SystemID)
```

Возвращает результат GetTypeHash с аргументами SystemID.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetTypeHash(SystemID.Value)
```

<a id="sym-1471683"></a>

## operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 33 · function

```
bool operator ==(FMovieSceneBlenderSystemID A,FMovieSceneBlenderSystemID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 33–36

```
35 Возвращает A.Value == B.Value
```

<a id="sym-1471684"></a>

## operator <

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 38 · function

```
bool operator <(FMovieSceneBlenderSystemID A,FMovieSceneBlenderSystemID B)
```

Результат определяет оператор < для левого операнда A.Value и правого операнда B.Value.

AST · строки 38–41

```
40 Возвращает A.Value < B.Value
```

<a id="sym-1471685"></a>

## FMovieSceneBlendChannelID::FMovieSceneBlendChannelID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 56 · function

```
FMovieSceneBlendChannelID::FMovieSceneBlendChannelID()
```

AST · строки 56–56

```
56 Инициализирует — : ChannelID(INVALID_BLEND_CHANNEL)
56 Пустое тело функции.
```

<a id="sym-1471686"></a>

## FMovieSceneBlendChannelID::FMovieSceneBlendChannelID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 58 · function

```
FMovieSceneBlendChannelID::FMovieSceneBlendChannelID(FMovieSceneBlenderSystemID InSystemID,uint16 InChannelID)
```

AST · строки 58–58

```
58 Инициализирует — : SystemID(InSystemID), ChannelID(InChannelID)
58 Пустое тело функции.
```

<a id="sym-1471687"></a>

## FMovieSceneBlendChannelID::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 61 · function

```
bool FMovieSceneBlendChannelID::IsValid() const
```

Результат определяет оператор != для левого операнда ChannelID и правого операнда INVALID_BLEND_CHANNEL.

AST · строки 61–61

```
61 Возвращает ChannelID != INVALID_BLEND_CHANNEL
```

<a id="sym-1471688"></a>

## FMovieSceneBlendChannelID::GetSystemClass

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 64 · prototype

```
TSubclassOf<UMovieSceneBlenderSystem> FMovieSceneBlendChannelID::GetSystemClass() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467908)

Комментарий исходника

```
Returns the blender system type
```

<a id="sym-1471689"></a>

## FMovieSceneBlendChannelID::FindSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 67 · prototype

```
UMovieSceneBlenderSystem * FMovieSceneBlendChannelID::FindSystem(const UMovieSceneEntitySystemLinker * Linker) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467909)

Комментарий исходника

```
Returns the blender system instance found in a given linker
```

<a id="sym-1471690"></a>

## FMovieSceneBlendChannelID::FindSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 71 · function

```
BlenderSystemClass * FMovieSceneBlendChannelID::FindSystem(const UMovieSceneEntitySystemLinker * Linker) const
```

AST · строки 71–74

```
73 Возвращает CastChecked<BlenderSystemClass>(FindSystem(Linker))
```

<a id="sym-1471691"></a>

## operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 76 · function

```
bool operator ==(const FMovieSceneBlendChannelID A,const FMovieSceneBlendChannelID B)
```

AST · строки 76–79

```
78 Возвращает (A.SystemID == B.SystemID && A.ChannelID == B.ChannelID)
```

<a id="sym-1471692"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBlenderSystemTypes.h, строка 81 · function

```
uint32 GetTypeHash(const FMovieSceneBlendChannelID A)
```

AST · строки 81–84

```
83 Возвращает HashCombine(GetTypeHash(A.SystemID), GetTypeHash(A.ChannelID))
```

<a id="sym-1471693"></a>

## UMovieSceneGenericBoundObjectInstantiator::UMovieSceneGenericBoundObjectInstantiator

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBoundObjectInstantiator.h, строка 20 · prototype

```
UMovieSceneGenericBoundObjectInstantiator::UMovieSceneGenericBoundObjectInstantiator(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467910)

<a id="sym-1471694"></a>

## UMovieSceneGenericBoundObjectInstantiator::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBoundObjectInstantiator.h, строка 24 · prototype

```
void UMovieSceneGenericBoundObjectInstantiator::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467911)

<a id="sym-1471695"></a>

## UMovieSceneBoundSceneComponentInstantiator::UMovieSceneBoundSceneComponentInstantiator

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBoundSceneComponentInstantiator.h, строка 20 · prototype

```
UMovieSceneBoundSceneComponentInstantiator::UMovieSceneBoundSceneComponentInstantiator(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467912)

<a id="sym-1471696"></a>

## UMovieSceneBoundSceneComponentInstantiator::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneBoundSceneComponentInstantiator.h, строка 24 · prototype

```
void UMovieSceneBoundSceneComponentInstantiator::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467913)

<a id="sym-1471697"></a>

## UE::MovieScene::FCachedEntityManagerState::Update

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneCachedEntityFilterResult.h, строка 39 · prototype

```
ECachedEntityManagerState UE::MovieScene::FCachedEntityManagerState::Update(const FEntityManager & InEntityManager)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467916)

Комментарий исходника

```
Check our system version number against the current structural number in the entity manager.
@return UpToDate if the structure has not changed, Stale if it has
```

<a id="sym-1471698"></a>

## UE::MovieScene::FCachedEntityManagerState::Invalidate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneCachedEntityFilterResult.h, строка 44 · function

```
void UE::MovieScene::FCachedEntityManagerState::Invalidate()
```

Выполняет присваивание LastSystemVersion из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в LastSystemVersion значение 0
```

<a id="sym-1471699"></a>

## UE::MovieScene::FCachedEntityManagerState::GetSerial

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneCachedEntityFilterResult.h, строка 52 · function

```
uint64 UE::MovieScene::FCachedEntityManagerState::GetSerial() const
```

AST · строки 52–55

```
54 Возвращает LastSystemVersion
```

<a id="sym-1471700"></a>

## UE::MovieScene::FCachedEntityFilterResult_Match::Matches

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneCachedEntityFilterResult.h, строка 71 · prototype

```
bool UE::MovieScene::FCachedEntityFilterResult_Match::Matches(const FEntityManager & InEntityManager)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467917)

<a id="sym-1471701"></a>

## UE::MovieScene::FCachedEntityFilterResult_Match::Invalidate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneCachedEntityFilterResult.h, строка 73 · prototype

```
void UE::MovieScene::FCachedEntityFilterResult_Match::Invalidate()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467918)

<a id="sym-1471702"></a>

## UE::MovieScene::FCachedEntityFilterResult_Allocations::GetMatchingAllocations

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneCachedEntityFilterResult.h, строка 91 · prototype

```
TArrayView<FEntityAllocation * const> UE::MovieScene::FCachedEntityFilterResult_Allocations::GetMatchingAllocations(const FEntityManager & InEntityManager)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467919)

<a id="sym-1471703"></a>

## UE::MovieScene::FCachedEntityFilterResult_Allocations::Invalidate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneCachedEntityFilterResult.h, строка 93 · prototype

```
void UE::MovieScene::FCachedEntityFilterResult_Allocations::Invalidate()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467920)

<a id="sym-1471704"></a>

## UE::MovieScene::FComponentAccess::PreLockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 34 · function

```
void UE::MovieScene::FComponentAccess::PreLockComponentData(const FEntityAllocation * Allocation,FPreLockedDataPtr * PrelockedComponentData) const
```

AST · строки 34–39

```
37 Объявляет — const FComponentHeader& Header = Allocation->GetComponentHeaderChecked(ComponentType);
38 Вызывает PrelockedComponentData->Reset(Allocation->GetComponentDataAddress(), Header.Components)
```

<a id="sym-1471705"></a>

## UE::MovieScene::FReadAccess::FReadAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 43 · function

```
UE::MovieScene::FReadAccess::FReadAccess(FComponentTypeID InComponentType)
```

AST · строки 43–43

```
43 Инициализирует — : FComponentAccess{ InComponentType }
43 Пустое тело функции.
```

<a id="sym-1471706"></a>

## UE::MovieScene::FWriteAccess::FWriteAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 47 · function

```
UE::MovieScene::FWriteAccess::FWriteAccess(FComponentTypeID InComponentType)
```

AST · строки 47–47

```
47 Инициализирует — : FComponentAccess{ InComponentType }
47 Пустое тело функции.
```

<a id="sym-1471707"></a>

## UE::MovieScene::FOptionalComponentAccess::PreLockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 56 · function

```
void UE::MovieScene::FOptionalComponentAccess::PreLockComponentData(FEntityAllocationIteratorItem Item,FPreLockedDataPtr * PrelockedComponentData) const
```

AST · строки 56–71

```
58 Если (!Condition.Passes(Item.GetAllocationType()))
60   Завершает вызов без значения
63 Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
65 Объявляет — const FComponentHeader* Header = Allocation->FindComponentHeader(ComponentType);
66 Если (Header)
69   Вызывает PrelockedComponentData->Reset(Allocation->GetComponentDataAddress(), Header->Components)
```

<a id="sym-1471708"></a>

## UE::MovieScene::FOptionalReadAccess::FOptionalReadAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 75 · function

```
UE::MovieScene::FOptionalReadAccess::FOptionalReadAccess(FComponentTypeID InComponentType,FComponentTypeIDFilter InConditionType=FComponentTypeIDFilter ())
```

AST · строки 75–75

```
75 Инициализирует — : FOptionalComponentAccess{ InComponentType, InConditionType }
75 Пустое тело функции.
```

<a id="sym-1471709"></a>

## UE::MovieScene::FOptionalWriteAccess::FOptionalWriteAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 79 · function

```
UE::MovieScene::FOptionalWriteAccess::FOptionalWriteAccess(FComponentTypeID InComponentType,FComponentTypeIDFilter InConditionType=FComponentTypeIDFilter ())
```

AST · строки 79–79

```
79 Инициализирует — : FOptionalComponentAccess{ InComponentType, InConditionType }
79 Пустое тело функции.
```

<a id="sym-1471710"></a>

## UE::MovieScene::FEntityIDAccess::PreLockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 89 · function

```
void UE::MovieScene::FEntityIDAccess::PreLockComponentData(const FEntityAllocation * Allocation,FPreLockedDataPtr * PrelockedComponentData) const
```

AST · строки 89–93

```
92 Вызывает PrelockedComponentData->Reset(Allocation, Allocation->GetRawEntityIDs())
```

<a id="sym-1471711"></a>

## UE::MovieScene::FEntityIDAccess::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 94 · function

```
TRead<FMovieSceneEntityID> UE::MovieScene::FEntityIDAccess::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * Ptr,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 94–98

```
97 Возвращает TRead<FMovieSceneEntityID>(Ptr->Resolve<FMovieSceneEntityID>(Allocation))
```

<a id="sym-1471712"></a>

## UE::MovieScene::FEntityIDAccess::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 100 · function

```
TRead<FMovieSceneEntityID> UE::MovieScene::FEntityIDAccess::LockComponentData(const FEntityAllocation * Allocation,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 100–103

```
102 Возвращает TRead<FMovieSceneEntityID>(Allocation->GetRawEntityIDs())
```

<a id="sym-1471713"></a>

## UE::MovieScene::FFilterMatchPassthrough::PreLockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 111 · function

```
void UE::MovieScene::FFilterMatchPassthrough::PreLockComponentData(FEntityAllocationIteratorItem Item,FPreLockedDataPtr * PrelockedComponentData) const
```

AST · строки 111–126

```
114 Объявляет — const bool bFilterMatch = Filter.Match(Item.GetAllocationType());
117 Если (bFilterMatch)
119   Вызывает PrelockedComponentData->Reset(nullptr)
121 Иначе
123   Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
124   Вызывает PrelockedComponentData->Reset(Allocation, Allocation)
```

<a id="sym-1471714"></a>

## UE::MovieScene::FFilterMatchPassthrough::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 127 · function

```
bool UE::MovieScene::FFilterMatchPassthrough::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * Ptr,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 127–130

```
129 Возвращает Ptr->Resolve<FEntityAllocation>(Allocation) != nullptr
```

<a id="sym-1471715"></a>

## UE::MovieScene::FFilterMatchPassthrough::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 132 · function

```
bool UE::MovieScene::FFilterMatchPassthrough::LockComponentData(FEntityAllocationIteratorItem Item,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 132–135

```
134 Возвращает Filter.Match(Item.GetAllocationType())
```

<a id="sym-1471716"></a>

## UE::MovieScene::TReadAccess::TReadAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 146 · function

```
UE::MovieScene::TReadAccess::TReadAccess(FComponentTypeID InComponentTypeID)
```

AST · строки 146–148

```
147 Инициализирует — : FReadAccess{ InComponentTypeID }
148 Пустое тело функции.
```

<a id="sym-1471717"></a>

## UE::MovieScene::TReadAccess::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 150 · function

```
TRead<T> UE::MovieScene::TReadAccess::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * Ptr,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 150–154

```
153 Возвращает TRead<T>(Ptr->Resolve<const T>(Allocation->GetComponentDataAddress()))
```

<a id="sym-1471718"></a>

## UE::MovieScene::TReadAccess::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 155 · function

```
TComponentLock<TRead<T>> UE::MovieScene::TReadAccess::LockComponentData(const FEntityAllocation * Allocation,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 155–158

```
157 Возвращает Allocation->ReadComponents(ComponentType.ReinterpretCast<T>())
```

<a id="sym-1471719"></a>

## UE::MovieScene::FErasedReadAccess::FErasedReadAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 166 · function

```
UE::MovieScene::FErasedReadAccess::FErasedReadAccess(FComponentTypeID InComponentTypeID)
```

AST · строки 166–168

```
167 Инициализирует — : FReadAccess{ InComponentTypeID }
168 Пустое тело функции.
```

<a id="sym-1471720"></a>

## UE::MovieScene::FErasedReadAccess::PreLockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 170 · function

```
void UE::MovieScene::FErasedReadAccess::PreLockComponentData(const FEntityAllocation * Allocation,FPreLockedDataPtr * PrelockedComponentData) const
```

AST · строки 170–175

```
173 Объявляет — const FComponentHeader& Header = Allocation->GetComponentHeaderChecked(ComponentType);
174 Вызывает PrelockedComponentData->Reset(Allocation, &Header)
```

<a id="sym-1471721"></a>

## UE::MovieScene::FErasedReadAccess::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 176 · function

```
FReadErased UE::MovieScene::FErasedReadAccess::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * Ptr,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 176–180

```
179 Возвращает FReadErased(Ptr->Resolve<const FComponentHeader>(Allocation))
```

<a id="sym-1471722"></a>

## UE::MovieScene::FErasedReadAccess::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 181 · function

```
FComponentReader UE::MovieScene::FErasedReadAccess::LockComponentData(const FEntityAllocation * Allocation,FEntityAllocationWriteContext WriteContext) const
```

Возвращает результат Allocation->ReadComponentsErased с аргументами ComponentType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает Allocation->ReadComponentsErased(ComponentType)
```

<a id="sym-1471723"></a>

## UE::MovieScene::FErasedOptionalReadAccess::FErasedOptionalReadAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 192 · function

```
UE::MovieScene::FErasedOptionalReadAccess::FErasedOptionalReadAccess(FComponentTypeID InComponentTypeID,FComponentTypeIDFilter InCondition)
```

AST · строки 192–195

```
193 Инициализирует — : FReadAccess{ InComponentTypeID } , Condition(InCondition)
195 Пустое тело функции.
```

<a id="sym-1471724"></a>

## UE::MovieScene::FErasedOptionalReadAccess::PreLockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 197 · function

```
void UE::MovieScene::FErasedOptionalReadAccess::PreLockComponentData(FEntityAllocationIteratorItem Item,FPreLockedDataPtr * PrelockedComponentData) const
```

AST · строки 197–211

```
199 Если (!Condition.Passes(Item.GetAllocationType()))
201   Завершает вызов без значения
204 Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
205 Объявляет — const FComponentHeader* Header = Allocation->FindComponentHeader(ComponentType);
206 Если (Header)
209   Вызывает PrelockedComponentData->Reset(Allocation, Header)
```

<a id="sym-1471725"></a>

## UE::MovieScene::FErasedOptionalReadAccess::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 212 · function

```
FReadErasedOptional UE::MovieScene::FErasedOptionalReadAccess::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * Ptr,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 212–216

```
215 Возвращает FReadErasedOptional(Ptr->Resolve<const FComponentHeader>(Allocation))
```

<a id="sym-1471726"></a>

## UE::MovieScene::FErasedOptionalReadAccess::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 217 · function

```
FOptionalComponentReader UE::MovieScene::FErasedOptionalReadAccess::LockComponentData(FEntityAllocationIteratorItem Item,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 217–225

```
219 Если (!Condition.Passes(Item.GetAllocationType()))
221   Возвращает FOptionalComponentReader()
224 Возвращает Item.GetAllocation()->TryReadComponentsErased(ComponentType)
```

<a id="sym-1471727"></a>

## UE::MovieScene::FErasedWriteAccess::FErasedWriteAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 232 · function

```
UE::MovieScene::FErasedWriteAccess::FErasedWriteAccess(FComponentTypeID InComponentTypeID)
```

AST · строки 232–234

```
233 Инициализирует — : FWriteAccess{ InComponentTypeID }
234 Пустое тело функции.
```

<a id="sym-1471728"></a>

## UE::MovieScene::FErasedWriteAccess::PreLockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 236 · function

```
void UE::MovieScene::FErasedWriteAccess::PreLockComponentData(const FEntityAllocation * Allocation,FPreLockedDataPtr * PrelockedComponentData) const
```

AST · строки 236–241

```
238 Объявляет — const FComponentHeader& Header = Allocation->GetComponentHeaderChecked(ComponentType);
240 Вызывает PrelockedComponentData->Reset(Allocation, &Header)
```

<a id="sym-1471729"></a>

## UE::MovieScene::FErasedWriteAccess::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 242 · function

```
FWriteErased UE::MovieScene::FErasedWriteAccess::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * Ptr,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 242–246

```
245 Возвращает FWriteErased(Ptr->Resolve<FComponentHeader>(Allocation))
```

<a id="sym-1471730"></a>

## UE::MovieScene::FErasedWriteAccess::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 247 · function

```
FComponentWriter UE::MovieScene::FErasedWriteAccess::LockComponentData(const FEntityAllocation * Allocation,FEntityAllocationWriteContext WriteContext) const
```

Возвращает результат Allocation->WriteComponentsErased с аргументами ComponentType, WriteContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает Allocation->WriteComponentsErased(ComponentType, WriteContext)
```

<a id="sym-1471731"></a>

## UE::MovieScene::TWriteAccess::TWriteAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 262 · function

```
UE::MovieScene::TWriteAccess::TWriteAccess(FComponentTypeID InComponentTypeID)
```

AST · строки 262–264

```
263 Инициализирует — : FWriteAccess{ InComponentTypeID }
264 Пустое тело функции.
```

<a id="sym-1471732"></a>

## UE::MovieScene::TWriteAccess::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 266 · function

```
TWrite<T> UE::MovieScene::TWriteAccess::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * Ptr,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 266–270

```
269 Возвращает TWrite<T>(Ptr->Resolve<T>(Allocation->GetComponentDataAddress()))
```

<a id="sym-1471733"></a>

## UE::MovieScene::TWriteAccess::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 271 · function

```
TComponentLock<TWrite<T>> UE::MovieScene::TWriteAccess::LockComponentData(const FEntityAllocation * Allocation,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 271–274

```
273 Возвращает Allocation->WriteComponents(ComponentType.ReinterpretCast<T>(), WriteContext)
```

<a id="sym-1471734"></a>

## UE::MovieScene::TOptionalReadAccess::TOptionalReadAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 286 · function

```
UE::MovieScene::TOptionalReadAccess::TOptionalReadAccess(FComponentTypeID InComponentTypeID,FComponentTypeIDFilter InConditionType=FComponentTypeIDFilter ())
```

AST · строки 286–288

```
287 Инициализирует — : FOptionalReadAccess{InComponentTypeID, InConditionType}
288 Пустое тело функции.
```

<a id="sym-1471735"></a>

## UE::MovieScene::TOptionalReadAccess::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 290 · function

```
TReadOptional<T> UE::MovieScene::TOptionalReadAccess::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * Ptr,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 290–294

```
293 Возвращает TReadOptional<T>(Ptr->Resolve<T>(Allocation->GetComponentDataAddress()))
```

<a id="sym-1471736"></a>

## UE::MovieScene::TOptionalReadAccess::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 295 · function

```
TComponentLock<TReadOptional<T>> UE::MovieScene::TOptionalReadAccess::LockComponentData(const FEntityAllocation * Allocation,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 295–298

```
297 Возвращает Allocation->TryReadComponents(ComponentType.ReinterpretCast<T>())
```

<a id="sym-1471737"></a>

## UE::MovieScene::TOptionalWriteAccess::TOptionalWriteAccess

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 310 · function

```
UE::MovieScene::TOptionalWriteAccess::TOptionalWriteAccess(FComponentTypeID InComponentTypeID,FComponentTypeIDFilter InConditionType=FComponentTypeIDFilter ())
```

AST · строки 310–312

```
311 Инициализирует — : FOptionalWriteAccess{ InComponentTypeID, InConditionType }
312 Пустое тело функции.
```

<a id="sym-1471738"></a>

## UE::MovieScene::TOptionalWriteAccess::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 314 · function

```
TWriteOptional<T> UE::MovieScene::TOptionalWriteAccess::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * Ptr,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 314–318

```
317 Возвращает TWriteOptional<T>(Ptr->Resolve<T>(Allocation->GetComponentDataAddress()))
```

<a id="sym-1471739"></a>

## UE::MovieScene::TOptionalWriteAccess::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 319 · function

```
TComponentLock<TWriteOptional<T>> UE::MovieScene::TOptionalWriteAccess::LockComponentData(const FEntityAllocation * Allocation,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 319–322

```
321 Возвращает Allocation->TryWriteComponents(ComponentType.ReinterpretCast<T>(), WriteContext)
```

<a id="sym-1471740"></a>

## UE::MovieScene::TUnpackMultiComponentData::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 332 · function

```
TMultiComponentData<TReadOptional<T>...> UE::MovieScene::TUnpackMultiComponentData::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FOptionalReadAccess * ComponentTypes,const FPreLockedDataPtr * PrelockedComponentData,FEntityAllocationWriteContext WriteContext)
```

AST · строки 332–337

```
334 Возвращает TMultiComponentData<TReadOptional<T>...>( TOptionalReadAccess<T>(ComponentTypes[Indices].ComponentType).ResolvePreLockedComponentData(Allocation, &PrelockedComponentData[Indices], WriteContext)... )
```

<a id="sym-1471741"></a>

## UE::MovieScene::TUnpackMultiComponentData::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 338 · function

```
TMultiComponentLock<TReadOptional<T>...> UE::MovieScene::TUnpackMultiComponentData::LockComponentData(const FEntityAllocation * Allocation,const FOptionalReadAccess * ComponentTypes,FEntityAllocationWriteContext WriteContext)
```

AST · строки 338–343

```
340 Возвращает TMultiComponentLock<TReadOptional<T>...>( TOptionalReadAccess<T>(ComponentTypes[Indices].ComponentType).LockComponentData(Allocation, WriteContext)... )
```

<a id="sym-1471742"></a>

## UE::MovieScene::TReadOneOfAccessor::TReadOneOfAccessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 352 · function

```
UE::MovieScene::TReadOneOfAccessor::TReadOneOfAccessor(TComponentTypeID<T>...InComponentTypeIDs)
```

AST · строки 352–354

```
353 Инициализирует — : ComponentTypes{ InComponentTypeIDs... }
354 Пустое тело функции.
```

<a id="sym-1471743"></a>

## UE::MovieScene::TReadOneOfAccessor::PreLockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 356 · function

```
void UE::MovieScene::TReadOneOfAccessor::PreLockComponentData(FEntityAllocationIteratorItem Item,FPreLockedDataPtr * PrelockedComponentData) const
```

AST · строки 356–362

```
358 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
360   Вызывает ComponentTypes[Index].PreLockComponentData(Item, &PrelockedComponentData[Index])
```

<a id="sym-1471744"></a>

## UE::MovieScene::TReadOneOfAccessor::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 364 · function

```
TMultiComponentData<TReadOptional<T>...> UE::MovieScene::TReadOneOfAccessor::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * PrelockedComponentData,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 364–368

```
366 Возвращает TUnpackMultiComponentData<TMakeIntegerSequence<int, sizeof...(T)>, T...> ::ResolvePreLockedComponentData(Allocation, ComponentTypes, PrelockedComponentData, WriteContext)
```

<a id="sym-1471745"></a>

## UE::MovieScene::TReadOneOfAccessor::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 370 · function

```
TMultiComponentLock<TReadOptional<T>...> UE::MovieScene::TReadOneOfAccessor::LockComponentData(const FEntityAllocation * Allocation,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 370–374

```
372 Возвращает TUnpackMultiComponentData<TMakeIntegerSequence<int, sizeof...(T)>, T...> ::LockComponentData(Allocation, ComponentTypes, WriteContext)
```

<a id="sym-1471746"></a>

## UE::MovieScene::TReadOneOrMoreOfAccessor::TReadOneOrMoreOfAccessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 388 · function

```
UE::MovieScene::TReadOneOrMoreOfAccessor::TReadOneOrMoreOfAccessor(TComponentTypeID<T>...InComponentTypeIDs)
```

AST · строки 388–390

```
389 Инициализирует — : ComponentTypes{ InComponentTypeIDs... }
390 Пустое тело функции.
```

<a id="sym-1471747"></a>

## UE::MovieScene::TReadOneOrMoreOfAccessor::PreLockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 392 · function

```
void UE::MovieScene::TReadOneOrMoreOfAccessor::PreLockComponentData(FEntityAllocationIteratorItem Item,FPreLockedDataPtr * PrelockedComponentData) const
```

AST · строки 392–398

```
394 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
396   Вызывает ComponentTypes[Index].PreLockComponentData(Item, &PrelockedComponentData[Index])
```

<a id="sym-1471748"></a>

## UE::MovieScene::TReadOneOrMoreOfAccessor::ResolvePreLockedComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 400 · function

```
TMultiComponentData<TReadOptional<T>...> UE::MovieScene::TReadOneOrMoreOfAccessor::ResolvePreLockedComponentData(const FEntityAllocation * Allocation,const FPreLockedDataPtr * PrelockedComponentData,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 400–404

```
402 Возвращает TUnpackMultiComponentData<TMakeIntegerSequence<int, sizeof...(T)>, T...> ::ResolvePreLockedComponentData(Allocation, ComponentTypes, PrelockedComponentData, WriteContext)
```

<a id="sym-1471749"></a>

## UE::MovieScene::TReadOneOrMoreOfAccessor::LockComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 406 · function

```
TMultiComponentLock<TReadOptional<T>...> UE::MovieScene::TReadOneOrMoreOfAccessor::LockComponentData(const FEntityAllocation * Allocation,FEntityAllocationWriteContext WriteContext) const
```

AST · строки 406–410

```
408 Возвращает TUnpackMultiComponentData<TMakeIntegerSequence<int, sizeof...(T)>, T...> ::LockComponentData(Allocation, ComponentTypes, WriteContext)
```

<a id="sym-1471750"></a>

## UE::MovieScene::AddAccessorToFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 416 · function

```
void UE::MovieScene::AddAccessorToFilter(const FEntityIDAccess *,FEntityComponentFilter * OutFilter)
```

AST · строки 416–418

```
417 Пустое тело функции.
```

<a id="sym-1471751"></a>

## UE::MovieScene::AddAccessorToFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 419 · function

```
void UE::MovieScene::AddAccessorToFilter(const FFilterMatchPassthrough *,FEntityComponentFilter * OutFilter)
```

AST · строки 419–421

```
420 Пустое тело функции.
```

<a id="sym-1471752"></a>

## UE::MovieScene::AddAccessorToFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 422 · function

```
void UE::MovieScene::AddAccessorToFilter(const FComponentAccess * In,FEntityComponentFilter * OutFilter)
```

AST · строки 422–426

```
424 Вызывает check(In->ComponentType)
425 Вызывает OutFilter->All({ In->ComponentType })
```

<a id="sym-1471753"></a>

## UE::MovieScene::AddAccessorToFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 427 · function

```
void UE::MovieScene::AddAccessorToFilter(const FOptionalComponentAccess * In,FEntityComponentFilter * OutFilter)
```

AST · строки 427–429

```
428 Пустое тело функции.
```

<a id="sym-1471754"></a>

## UE::MovieScene::AddAccessorToFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 431 · function

```
void UE::MovieScene::AddAccessorToFilter(const TReadOneOfAccessor<T...> * In,FEntityComponentFilter * OutFilter)
```

AST · строки 431–445

```
433 Объявляет — FComponentMask Mask;
434 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
436   Объявляет — FComponentTypeID Component = In->ComponentTypes[Index].ComponentType;
437   Если (Component)
439     Вызывает Mask.Set(Component)
443 Вызывает check(Mask.NumComponents() != 0)
444 Вызывает OutFilter->Complex(Mask, EComplexFilterMode::OneOf)
```

<a id="sym-1471755"></a>

## UE::MovieScene::AddAccessorToFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 447 · function

```
void UE::MovieScene::AddAccessorToFilter(const TReadOneOrMoreOfAccessor<T...> * In,FEntityComponentFilter * OutFilter)
```

AST · строки 447–461

```
449 Объявляет — FComponentMask Mask;
450 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
452   Объявляет — FComponentTypeID Component = In->ComponentTypes[Index].ComponentType;
453   Если (Component)
455     Вызывает Mask.Set(Component)
459 Вызывает check(Mask.NumComponents() != 0)
460 Вызывает OutFilter->Complex(Mask, EComplexFilterMode::OneOrMoreOf)
```

<a id="sym-1471756"></a>

## UE::MovieScene::PopulatePrerequisites

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 464 · function

```
void UE::MovieScene::PopulatePrerequisites(const FEntityIDAccess *,const FSystemTaskPrerequisites & InPrerequisites,FGraphEventArray * OutGatheredPrereqs)
```

AST · строки 464–466

```
465 Пустое тело функции.
```

<a id="sym-1471757"></a>

## UE::MovieScene::PopulatePrerequisites

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 467 · function

```
void UE::MovieScene::PopulatePrerequisites(const FComponentAccess * In,const FSystemTaskPrerequisites & InPrerequisites,FGraphEventArray * OutGatheredPrereqs)
```

AST · строки 467–471

```
469 Вызывает check(In->ComponentType)
470 Вызывает InPrerequisites.FilterByComponent(*OutGatheredPrereqs, In->ComponentType)
```

<a id="sym-1471758"></a>

## UE::MovieScene::PopulatePrerequisites

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 472 · function

```
void UE::MovieScene::PopulatePrerequisites(const FOptionalComponentAccess * In,const FSystemTaskPrerequisites & InPrerequisites,FGraphEventArray * OutGatheredPrereqs)
```

AST · строки 472–479

```
474 Если (In->ComponentType)
476   Вызывает check(In->ComponentType)
477   Вызывает InPrerequisites.FilterByComponent(*OutGatheredPrereqs, In->ComponentType)
```

<a id="sym-1471759"></a>

## UE::MovieScene::PopulatePrerequisites

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 481 · function

```
void UE::MovieScene::PopulatePrerequisites(const TReadOneOfAccessor<T...> * In,const FSystemTaskPrerequisites & InPrerequisites,FGraphEventArray * OutGatheredPrereqs)
```

AST · строки 481–487

```
483 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
485   Вызывает PopulatePrerequisites(&In->ComponentTypes[Index], InPrerequisites, OutGatheredPrereqs)
```

<a id="sym-1471760"></a>

## UE::MovieScene::PopulatePrerequisites

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 489 · function

```
void UE::MovieScene::PopulatePrerequisites(const TReadOneOrMoreOfAccessor<T...> * In,const FSystemTaskPrerequisites & InPrerequisites,FGraphEventArray * OutGatheredPrereqs)
```

AST · строки 489–495

```
491 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
493   Вызывает PopulatePrerequisites(&In->ComponentTypes[Index], InPrerequisites, OutGatheredPrereqs)
```

<a id="sym-1471761"></a>

## UE::MovieScene::PopulateSubsequents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 499 · function

```
void UE::MovieScene::PopulateSubsequents(const FWriteAccess * In,const FGraphEventRef & InEvent,FSystemSubsequentTasks & OutSubsequents)
```

AST · строки 499–503

```
501 Вызывает check(In->ComponentType)
502 Вызывает OutSubsequents.AddComponentTask(In->ComponentType, InEvent)
```

<a id="sym-1471762"></a>

## UE::MovieScene::PopulateSubsequents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 504 · function

```
void UE::MovieScene::PopulateSubsequents(const FOptionalWriteAccess * In,const FGraphEventRef & InEvent,FSystemSubsequentTasks & OutSubsequents)
```

AST · строки 504–510

```
506 Если (In->ComponentType)
508   Вызывает OutSubsequents.AddComponentTask(In->ComponentType, InEvent)
```

<a id="sym-1471763"></a>

## UE::MovieScene::PopulateSubsequents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 511 · function

```
void UE::MovieScene::PopulateSubsequents(const void * In,const FGraphEventRef & InEvent,FSystemSubsequentTasks & OutSubsequents)
```

AST · строки 511–513

```
512 Пустое тело функции.
```

<a id="sym-1471764"></a>

## UE::MovieScene::PopulateReadWriteDependencies

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 517 · function

```
void UE::MovieScene::PopulateReadWriteDependencies(const FEntityIDAccess *,FComponentMask & OutReadDependencies,FComponentMask & OutWriteDependencies)
```

AST · строки 517–519

```
518 Пустое тело функции.
```

<a id="sym-1471765"></a>

## UE::MovieScene::PopulateReadWriteDependencies

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 520 · function

```
void UE::MovieScene::PopulateReadWriteDependencies(const FReadAccess * In,FComponentMask & OutReadDependencies,FComponentMask & OutWriteDependencies)
```

AST · строки 520–524

```
522 Вызывает checkSlow(In->ComponentType)
523 Вызывает OutReadDependencies.Set(In->ComponentType)
```

<a id="sym-1471766"></a>

## UE::MovieScene::PopulateReadWriteDependencies

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 525 · function

```
void UE::MovieScene::PopulateReadWriteDependencies(const FOptionalReadAccess * In,FComponentMask & OutReadDependencies,FComponentMask & OutWriteDependencies)
```

AST · строки 525–531

```
527 Если (In->ComponentType)
529   Вызывает OutReadDependencies.Set(In->ComponentType)
```

<a id="sym-1471767"></a>

## UE::MovieScene::PopulateReadWriteDependencies

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 532 · function

```
void UE::MovieScene::PopulateReadWriteDependencies(const FWriteAccess * In,FComponentMask & OutReadDependencies,FComponentMask & OutWriteDependencies)
```

AST · строки 532–536

```
534 Вызывает checkSlow(In->ComponentType)
535 Вызывает OutWriteDependencies.Set(In->ComponentType)
```

<a id="sym-1471768"></a>

## UE::MovieScene::PopulateReadWriteDependencies

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 537 · function

```
void UE::MovieScene::PopulateReadWriteDependencies(const FOptionalWriteAccess * In,FComponentMask & OutReadDependencies,FComponentMask & OutWriteDependencies)
```

AST · строки 537–543

```
539 Если (In->ComponentType)
541   Вызывает OutWriteDependencies.Set(In->ComponentType)
```

<a id="sym-1471769"></a>

## UE::MovieScene::PopulateReadWriteDependencies

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 545 · function

```
void UE::MovieScene::PopulateReadWriteDependencies(const TReadOneOfAccessor<T...> * In,FComponentMask & OutReadDependencies,FComponentMask & OutWriteDependencies)
```

AST · строки 545–551

```
547 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
549   Вызывает PopulateReadWriteDependencies(&In->ComponentTypes[Index], OutReadDependencies, OutWriteDependencies)
```

<a id="sym-1471770"></a>

## UE::MovieScene::PopulateReadWriteDependencies

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 553 · function

```
void UE::MovieScene::PopulateReadWriteDependencies(const TReadOneOrMoreOfAccessor<T...> * In,FComponentMask & OutReadDependencies,FComponentMask & OutWriteDependencies)
```

AST · строки 553–559

```
555 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
557   Вызывает PopulateReadWriteDependencies(&In->ComponentTypes[Index], OutReadDependencies, OutWriteDependencies)
```

<a id="sym-1471771"></a>

## UE::MovieScene::HasBeenWrittenToSince

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 563 · function

```
bool UE::MovieScene::HasBeenWrittenToSince(const FEntityIDAccess * In,FEntityAllocation * Allocation,uint64 InSystemSerial)
```

Возвращает результат Allocation->HasStructureChangedSince с аргументами InSystemSerial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает Allocation->HasStructureChangedSince(InSystemSerial)
```

<a id="sym-1471772"></a>

## UE::MovieScene::HasBeenWrittenToSince

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 567 · function

```
bool UE::MovieScene::HasBeenWrittenToSince(const FComponentAccess * In,FEntityAllocation * Allocation,uint64 InSystemSerial)
```

AST · строки 567–570

```
569 Возвращает Allocation->GetComponentHeaderChecked(In->ComponentType).HasBeenWrittenToSince(InSystemSerial)
```

<a id="sym-1471773"></a>

## UE::MovieScene::HasBeenWrittenToSince

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 571 · function

```
bool UE::MovieScene::HasBeenWrittenToSince(const FOptionalComponentAccess * In,FEntityAllocation * Allocation,uint64 InSystemSerial)
```

AST · строки 571–578

```
573 Если (FComponentHeader* Header = Allocation->FindComponentHeader(In->ComponentType))
575   Возвращает Header->HasBeenWrittenToSince(InSystemSerial)
577 Возвращает false
```

<a id="sym-1471774"></a>

## UE::MovieScene::HasBeenWrittenToSince

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 580 · function

```
bool UE::MovieScene::HasBeenWrittenToSince(const TReadOneOfAccessor<T...> * In,FEntityAllocation * Allocation,uint64 InSystemSerial)
```

AST · строки 580–588

```
582 Объявляет — bool bAnyWrittenTo = false;
583 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
585   Обновляет bAnyWrittenTo операцией |= с HasBeenWrittenToSince(&In->ComponentTypes[Index], Allocation, InSystemSerial)
587 Возвращает bAnyWrittenTo
```

<a id="sym-1471775"></a>

## UE::MovieScene::HasBeenWrittenToSince

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 590 · function

```
bool UE::MovieScene::HasBeenWrittenToSince(const TReadOneOrMoreOfAccessor<T...> * In,FEntityAllocation * Allocation,uint64 InSystemSerial)
```

AST · строки 590–598

```
592 Объявляет — bool bAnyWrittenTo = false;
593 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
595   Обновляет bAnyWrittenTo операцией |= с HasBeenWrittenToSince(&In->ComponentTypes[Index], Allocation, InSystemSerial)
597 Возвращает bAnyWrittenTo
```

<a id="sym-1471776"></a>

## UE::MovieScene::GetComponentAtIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 601 · function

```
decltype(DeclVal<T> ().ComponentAtIndex (0)) UE::MovieScene::GetComponentAtIndex(T * InAccessor,int32 Index)
```

Возвращает результат InAccessor->ComponentAtIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–605

```
604 Возвращает InAccessor->ComponentAtIndex(Index)
```

<a id="sym-1471777"></a>

## UE::MovieScene::GetComponentAtIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 607 · function

```
bool UE::MovieScene::GetComponentAtIndex(const bool * BoolPassthrough,int32 Index)
```

AST · строки 607–610

```
609 Возвращает *BoolPassthrough
```

<a id="sym-1471778"></a>

## UE::MovieScene::IsAccessorValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 612 · function

```
bool UE::MovieScene::IsAccessorValid(const FEntityIDAccess *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 612–615

```
614 Возвращает true
```

<a id="sym-1471779"></a>

## UE::MovieScene::IsAccessorValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 616 · function

```
bool UE::MovieScene::IsAccessorValid(const FFilterMatchPassthrough *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 616–619

```
618 Возвращает true
```

<a id="sym-1471780"></a>

## UE::MovieScene::IsAccessorValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 620 · function

```
bool UE::MovieScene::IsAccessorValid(const FComponentAccess * In)
```

AST · строки 620–623

```
622 Возвращает In->ComponentType != FComponentTypeID::Invalid()
```

<a id="sym-1471781"></a>

## UE::MovieScene::IsAccessorValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 624 · function

```
bool UE::MovieScene::IsAccessorValid(const FOptionalComponentAccess * In)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 624–627

```
626 Возвращает true
```

<a id="sym-1471782"></a>

## UE::MovieScene::IsAccessorValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 629 · function

```
bool UE::MovieScene::IsAccessorValid(const TReadOneOfAccessor<T...> * In)
```

AST · строки 629–637

```
631 Объявляет — bool bValid = false;
632 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
634   Обновляет bValid операцией |= с IsAccessorValid(&In->ComponentTypes[Index])
636 Возвращает bValid
```

<a id="sym-1471783"></a>

## UE::MovieScene::IsAccessorValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 639 · function

```
bool UE::MovieScene::IsAccessorValid(const TReadOneOrMoreOfAccessor<T...> * In)
```

AST · строки 639–647

```
641 Объявляет — bool bValid = false;
642 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
644   Обновляет bValid операцией |= с IsAccessorValid(&In->ComponentTypes[Index])
646 Возвращает bValid
```

<a id="sym-1471784"></a>

## UE::MovieScene::HasAccessorWork

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 651 · function

```
bool UE::MovieScene::HasAccessorWork(const FEntityManager *,const FEntityIDAccess *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 651–654

```
653 Возвращает true
```

<a id="sym-1471785"></a>

## UE::MovieScene::HasAccessorWork

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 655 · function

```
bool UE::MovieScene::HasAccessorWork(const FEntityManager * EntityManager,const FComponentAccess * In)
```

Возвращает результат EntityManager->ContainsComponent с аргументами In->ComponentType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает EntityManager->ContainsComponent(In->ComponentType)
```

<a id="sym-1471786"></a>

## UE::MovieScene::HasAccessorWork

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 659 · function

```
bool UE::MovieScene::HasAccessorWork(const FEntityManager * EntityManager,const FOptionalComponentAccess * In)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 659–662

```
661 Возвращает true
```

<a id="sym-1471787"></a>

## UE::MovieScene::HasAccessorWork

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 664 · function

```
bool UE::MovieScene::HasAccessorWork(const FEntityManager * EntityManager,const TReadOneOfAccessor<T...> * In)
```

AST · строки 664–672

```
666 Объявляет — bool bAnyWork = false;
667 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
669   Обновляет bAnyWork операцией |= с HasAccessorWork(EntityManager, &In->ComponentTypes[Index])
671 Возвращает bAnyWork
```

<a id="sym-1471788"></a>

## UE::MovieScene::HasAccessorWork

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 674 · function

```
bool UE::MovieScene::HasAccessorWork(const FEntityManager * EntityManager,const TReadOneOrMoreOfAccessor<T...> * In)
```

AST · строки 674–682

```
676 Объявляет — bool bAnyWork = false;
677 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
679   Обновляет bAnyWork операцией |= с HasAccessorWork(EntityManager, &In->ComponentTypes[Index])
681 Возвращает bAnyWork
```

<a id="sym-1471789"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 686 · prototype

```
void UE::MovieScene::AccessorToString(const FReadAccess * In,FEntityManager * EntityManager,FString & OutString)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467921)

<a id="sym-1471790"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 687 · prototype

```
void UE::MovieScene::AccessorToString(const FWriteAccess * In,FEntityManager * EntityManager,FString & OutString)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467922)

<a id="sym-1471791"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 688 · prototype

```
void UE::MovieScene::AccessorToString(const FOptionalReadAccess * In,FEntityManager * EntityManager,FString & OutString)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467923)

<a id="sym-1471792"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 689 · prototype

```
void UE::MovieScene::AccessorToString(const FOptionalWriteAccess * In,FEntityManager * EntityManager,FString & OutString)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467924)

<a id="sym-1471793"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 690 · prototype

```
void UE::MovieScene::AccessorToString(const FEntityIDAccess *,FEntityManager * EntityManager,FString & OutString)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467925)

<a id="sym-1471794"></a>

## UE::MovieScene::OneOfAccessorToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 691 · prototype

```
void UE::MovieScene::OneOfAccessorToString(const FOptionalReadAccess * In,FEntityManager * EntityManager,FString & OutString)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467926)

<a id="sym-1471795"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 694 · function

```
void UE::MovieScene::AccessorToString(const TReadOneOfAccessor<T...> * In,FEntityManager * EntityManager,FString & OutString)
```

AST · строки 694–704

```
696 Объявляет — TArray<FString> Strings;
698 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
700   Вызывает OneOfAccessorToString(&In->ComponentTypes[Index], EntityManager, Strings.Emplace_GetRef())
703 Обновляет OutString операцией += с FString::Printf(TEXT("\n\tRead One Of: [ %s ]"), *FString::Join(Strings, TEXT(",")))
```

<a id="sym-1471796"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentAccessors.h, строка 707 · function

```
void UE::MovieScene::AccessorToString(const TReadOneOrMoreOfAccessor<T...> * In,FEntityManager * EntityManager,FString & OutString)
```

AST · строки 707–717

```
709 Объявляет — TArray<FString> Strings;
711 Цикл — for (int32 Index = 0; Index < sizeof...(T); ++Index)
713   Вызывает OneOfAccessorToString(&In->ComponentTypes[Index], EntityManager, Strings.Emplace_GetRef())
716 Обновляет OutString операцией += с FString::Printf(TEXT("\n\tRead One Or More Of: [ %s ]"), *FString::Join(Strings, TEXT(",")))
```

<a id="sym-1471797"></a>

## UE::MovieScene::IComponentDebuggingTypedPtr::~IComponentDebuggingTypedPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentDebug.h, строка 24 · prototype

```
UE::MovieScene::IComponentDebuggingTypedPtr::~IComponentDebuggingTypedPtr()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471798"></a>

## UE::MovieScene::TComponentDebuggingTypedPtr::TComponentDebuggingTypedPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentDebug.h, строка 30 · function

```
UE::MovieScene::TComponentDebuggingTypedPtr::TComponentDebuggingTypedPtr()
```

AST · строки 30–33

```
32 Операция — static_assert(sizeof(TComponentDebuggingTypedPtr) == sizeof(IComponentDebuggingTypedPtr), "Size must match");
```

<a id="sym-1471799"></a>

## UE::MovieScene::TComponentHeader::TComponentHeader

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentDebug.h, строка 39 · function

```
UE::MovieScene::TComponentHeader::TComponentHeader()
```

AST · строки 39–42

```
41 Операция — static_assert(sizeof(TComponentHeader<T>) == sizeof(FComponentHeader), "Size must match!");
```

<a id="sym-1471800"></a>

## UE::MovieScene::FComponentTypeDebugInfo::~FComponentTypeDebugInfo

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentDebug.h, строка 53 · prototype

```
UE::MovieScene::FComponentTypeDebugInfo::~FComponentTypeDebugInfo()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471801"></a>

## UE::MovieScene::FComponentTypeDebugInfo::InitializeComponentHeader

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentDebug.h, строка 54 · function

```
void UE::MovieScene::FComponentTypeDebugInfo::InitializeComponentHeader(void * Ptr) const
```

AST · строки 54–57

```
56 Операция — new (Ptr) FComponentHeader()
```

<a id="sym-1471802"></a>

## UE::MovieScene::FComponentTypeDebugInfo::InitializeDebugComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentDebug.h, строка 58 · function

```
void UE::MovieScene::FComponentTypeDebugInfo::InitializeDebugComponentData(FComponentHeader & Header,uint8 Capacity) const
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1471803"></a>

## UE::MovieScene::TComponentTypeDebugInfo::InitializeComponentHeader

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentDebug.h, строка 66 · function

```
void UE::MovieScene::TComponentTypeDebugInfo::InitializeComponentHeader(void * Ptr) const
```

AST · строки 66–69

```
68 Операция — new (Ptr) TComponentHeader<T>()
```

<a id="sym-1471804"></a>

## UE::MovieScene::TComponentTypeDebugInfo::InitializeDebugComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentDebug.h, строка 71 · function

```
void UE::MovieScene::TComponentTypeDebugInfo::InitializeDebugComponentData(FComponentHeader & Header,uint8 Capacity) const
```

AST · строки 71–81

```
73 Объявляет — TComponentDebuggingTypedPtr<T>* TypedComponents = new TComponentDebuggingTypedPtr<T>[Capacity];
75 Цикл — for (int32 Index = 0; Index < Capacity; ++Index)
77   Записывает в TypedComponents[Index].Ptr значение static_cast<T*>(Header.GetValuePtr(Index))
80 Записывает в Header.DebugComponents значение TypedComponents
```

<a id="sym-1471805"></a>

## UE::MovieScene::TComponentPtr::TComponentPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 21 · function

```
UE::MovieScene::TComponentPtr::TComponentPtr()
```

AST · строки 21–24

```
22 Инициализирует — : ComponentPtr(nullptr)
23 Пустое тело функции.
```

<a id="sym-1471806"></a>

## UE::MovieScene::TComponentPtr::TComponentPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 26 · function

```
UE::MovieScene::TComponentPtr::TComponentPtr(T * InComponentPtr)
```

AST · строки 26–29

```
27 Инициализирует — : ComponentPtr(InComponentPtr)
28 Пустое тело функции.
```

<a id="sym-1471807"></a>

## UE::MovieScene::TComponentPtr::TComponentPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 31 · prototype

```
UE::MovieScene::TComponentPtr::TComponentPtr(const TComponentPtr & RHS)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471808"></a>

## UE::MovieScene::TComponentPtr::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 32 · prototype

```
TComponentPtr & UE::MovieScene::TComponentPtr::operator =(const TComponentPtr & RHS)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1471809"></a>

## UE::MovieScene::TComponentPtr::TComponentPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 34 · function

```
UE::MovieScene::TComponentPtr::TComponentPtr(TComponentPtr && RHS)
```

AST · строки 34–38

```
35 Инициализирует — : ComponentPtr(RHS.ComponentPtr)
37 Записывает в RHS.ComponentPtr значение nullptr
```

<a id="sym-1471810"></a>

## UE::MovieScene::TComponentPtr::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 40 · function

```
TComponentPtr & UE::MovieScene::TComponentPtr::operator =(TComponentPtr && RHS)
```

Границы Ctags · строки 40–45

```
42 Записывает в ComponentPtr значение RHS.ComponentPtr
43 Записывает в RHS.ComponentPtr значение nullptr
44 Возвращает *this
```

<a id="sym-1471811"></a>

## UE::MovieScene::TComponentPtr::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 47 · function

```
UE::MovieScene::TComponentPtr::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–50

```
49 Возвращает IsValid()
```

<a id="sym-1471812"></a>

## UE::MovieScene::TComponentPtr::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 52 · function

```
bool UE::MovieScene::TComponentPtr::IsValid() const
```

Результат определяет оператор != для левого операнда ComponentPtr и правого операнда nullptr.

AST · строки 52–55

```
54 Возвращает ComponentPtr != nullptr
```

<a id="sym-1471813"></a>

## UE::MovieScene::TComponentPtr::AsPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 58 · function

```
T * UE::MovieScene::TComponentPtr::AsPtr() const
```

AST · строки 58–61

```
60 Возвращает ComponentPtr
```

<a id="sym-1471814"></a>

## UE::MovieScene::TComponentPtr::AsArray

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 64 · function

```
TArrayView<T> UE::MovieScene::TComponentPtr::AsArray(int32 Num) const
```

Возвращает результат MakeArrayView с аргументами ComponentPtr, Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает MakeArrayView(ComponentPtr, Num)
```

<a id="sym-1471815"></a>

## UE::MovieScene::TComponentPtr::Slice

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 70 · function

```
TArrayView<T> UE::MovieScene::TComponentPtr::Slice(int32 StartIndex,int32 Num) const
```

Возвращает результат MakeArrayView с аргументами ComponentPtr + StartIndex, Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает MakeArrayView(ComponentPtr + StartIndex, Num)
```

<a id="sym-1471816"></a>

## UE::MovieScene::TComponentPtr::operator ->

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 75 · function

```
T * UE::MovieScene::TComponentPtr::operator ->() const
```

AST · строки 75–78

```
77 Возвращает ComponentPtr
```

<a id="sym-1471817"></a>

## UE::MovieScene::TComponentPtr::operator *

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 80 · function

```
ValueType UE::MovieScene::TComponentPtr::operator *() const
```

AST · строки 80–83

```
82 Возвращает *ComponentPtr
```

<a id="sym-1471818"></a>

## UE::MovieScene::TComponentPtr::operator []

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 85 · function

```
ValueType UE::MovieScene::TComponentPtr::operator [](int32 Index) const
```

Возвращает результат индексирования ComponentPtr значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа ComponentPtr.

AST · строки 85–88

```
87 Возвращает ComponentPtr[Index]
```

<a id="sym-1471819"></a>

## UE::MovieScene::TComponentPtr::ComponentAtIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 90 · function

```
ValueType UE::MovieScene::TComponentPtr::ComponentAtIndex(int32 Index) const
```

AST · строки 90–93

```
92 Возвращает (*this)[Index]
```

<a id="sym-1471820"></a>

## UE::MovieScene::TComponentPtr::operator T*

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 95 · function

```
UE::MovieScene::TComponentPtr::operator T*() const
```

Границы Ctags · строки 95–98

```
97 Возвращает ComponentPtr
```

<a id="sym-1471821"></a>

## UE::MovieScene::TComponentLockMixin::TComponentLockMixin

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 115 · prototype

```
UE::MovieScene::TComponentLockMixin::TComponentLockMixin()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471822"></a>

## UE::MovieScene::TComponentLockMixin::TComponentLockMixin

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 116 · function

```
UE::MovieScene::TComponentLockMixin::TComponentLockMixin(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode)
```

AST · строки 116–118

```
117 Инициализирует — : Lock(InHeader, InLockMode)
118 Пустое тело функции.
```

<a id="sym-1471823"></a>

## UE::MovieScene::TComponentLockMixin::TComponentLockMixin

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 127 · prototype

```
UE::MovieScene::TComponentLockMixin::TComponentLockMixin()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471824"></a>

## UE::MovieScene::TComponentLockMixin::TComponentLockMixin

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 128 · function

```
UE::MovieScene::TComponentLockMixin::TComponentLockMixin(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,FEntityAllocationWriteContext InWriteContext)
```

AST · строки 128–130

```
129 Инициализирует — : Lock(InHeader, InLockMode, InWriteContext)
130 Пустое тело функции.
```

<a id="sym-1471825"></a>

## UE::MovieScene::FReadErased::FReadErased

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 138 · function

```
UE::MovieScene::FReadErased::FReadErased(const FComponentHeader * InHeader,int32 ComponentOffset=0)
```

AST · строки 138–141

```
139 Инициализирует — : ComponentPtr(InHeader->Components + ComponentOffset*InHeader->Sizeof) , Sizeof(InHeader->Sizeof)
141 Пустое тело функции.
```

<a id="sym-1471826"></a>

## UE::MovieScene::FReadErased::AsPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 143 · function

```
const void * UE::MovieScene::FReadErased::AsPtr() const
```

AST · строки 143–146

```
145 Возвращает ComponentPtr
```

<a id="sym-1471827"></a>

## UE::MovieScene::FReadErased::operator []

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 147 · function

```
const void * UE::MovieScene::FReadErased::operator [](int32 Index) const
```

AST · строки 147–150

```
149 Возвращает ComponentPtr + Sizeof*Index
```

<a id="sym-1471828"></a>

## UE::MovieScene::FReadErased::ComponentAtIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 151 · function

```
const void * UE::MovieScene::FReadErased::ComponentAtIndex(int32 Index) const
```

AST · строки 151–154

```
153 Возвращает ComponentPtr + Sizeof*Index
```

<a id="sym-1471829"></a>

## UE::MovieScene::FReadErased::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 155 · function

```
bool UE::MovieScene::FReadErased::IsValid() const
```

Результат определяет оператор != для левого операнда ComponentPtr и правого операнда nullptr.

AST · строки 155–158

```
157 Возвращает ComponentPtr != nullptr
```

<a id="sym-1471830"></a>

## UE::MovieScene::FReadErased::FReadErased

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 161 · function

```
UE::MovieScene::FReadErased::FReadErased()
```

AST · строки 161–164

```
162 Инициализирует — : ComponentPtr(nullptr) , Sizeof(0)
164 Пустое тело функции.
```

<a id="sym-1471831"></a>

## UE::MovieScene::FReadErasedOptional::FReadErasedOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 172 · prototype

```
UE::MovieScene::FReadErasedOptional::FReadErasedOptional()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471832"></a>

## UE::MovieScene::FReadErasedOptional::FReadErasedOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 173 · function

```
UE::MovieScene::FReadErasedOptional::FReadErasedOptional(const FComponentHeader * InHeader,int32 ComponentOffset=0)
```

AST · строки 173–185

```
175 Если (InHeader)
177   Записывает в ComponentPtr значение InHeader->Components + ComponentOffset*InHeader->Sizeof
178   Записывает в Sizeof значение InHeader->Sizeof
180 Иначе
182   Записывает в ComponentPtr значение nullptr
183   Записывает в Sizeof значение 0
```

<a id="sym-1471833"></a>

## UE::MovieScene::FReadErasedOptional::ComponentAtIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 187 · function

```
const void * UE::MovieScene::FReadErasedOptional::ComponentAtIndex(int32 Index) const
```

AST · строки 187–190

```
189 Возвращает this->ComponentPtr ? FReadErased::ComponentAtIndex(Index) : nullptr
```

<a id="sym-1471834"></a>

## UE::MovieScene::TRead::TRead

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 196 · prototype

```
UE::MovieScene::TRead::TRead()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471835"></a>

## UE::MovieScene::TRead::TRead

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 197 · function

```
UE::MovieScene::TRead::TRead(const T * ComponentPtr,int32 ComponentOffset=0)
```

AST · строки 197–199

```
198 Инициализирует — : TComponentPtr<const T>(ComponentPtr + ComponentOffset)
199 Пустое тело функции.
```

<a id="sym-1471836"></a>

## UE::MovieScene::TRead::TRead

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 200 · function

```
UE::MovieScene::TRead::TRead(const FComponentHeader * InHeader,int32 ComponentOffset=0)
```

AST · строки 200–202

```
201 Инициализирует — : TComponentPtr<const T>(reinterpret_cast<const T*>(InHeader->Components) + ComponentOffset)
202 Пустое тело функции.
```

<a id="sym-1471837"></a>

## UE::MovieScene::TReadOptional::TReadOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 209 · prototype

```
UE::MovieScene::TReadOptional::TReadOptional()
```

Явное объявление · строки 209–209

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471838"></a>

## UE::MovieScene::TReadOptional::TReadOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 210 · function

```
UE::MovieScene::TReadOptional::TReadOptional(const T * InData,int32 ComponentOffset=0)
```

AST · строки 210–216

```
212 Если (InData)
214   Записывает в this->ComponentPtr значение InData + ComponentOffset
```

<a id="sym-1471839"></a>

## UE::MovieScene::TReadOptional::TReadOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 217 · function

```
UE::MovieScene::TReadOptional::TReadOptional(const FComponentHeader * InHeader,int32 ComponentOffset=0)
```

AST · строки 217–223

```
219 Если (InHeader)
221   Записывает в this->ComponentPtr значение reinterpret_cast<const T*>(InHeader->Components) + ComponentOffset
```

<a id="sym-1471840"></a>

## UE::MovieScene::TReadOptional::ComponentAtIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 225 · function

```
const T * UE::MovieScene::TReadOptional::ComponentAtIndex(int32 Index) const
```

AST · строки 225–228

```
227 Возвращает this->ComponentPtr ? &this->ComponentPtr[Index] : nullptr
```

<a id="sym-1471841"></a>

## UE::MovieScene::FWriteErased::FWriteErased

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 234 · function

```
UE::MovieScene::FWriteErased::FWriteErased()
```

AST · строки 234–237

```
235 Инициализирует — : ComponentPtr(nullptr) , Sizeof(0)
237 Пустое тело функции.
```

<a id="sym-1471842"></a>

## UE::MovieScene::FWriteErased::FWriteErased

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 238 · function

```
UE::MovieScene::FWriteErased::FWriteErased(const FComponentHeader * InHeader,int32 ComponentOffset=0)
```

AST · строки 238–241

```
239 Инициализирует — : ComponentPtr(InHeader->Components + ComponentOffset*InHeader->Sizeof) , Sizeof(InHeader->Sizeof)
241 Пустое тело функции.
```

<a id="sym-1471843"></a>

## UE::MovieScene::FWriteErased::AsPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 242 · function

```
void * UE::MovieScene::FWriteErased::AsPtr() const
```

AST · строки 242–245

```
244 Возвращает ComponentPtr
```

<a id="sym-1471844"></a>

## UE::MovieScene::FWriteErased::operator []

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 246 · function

```
void * UE::MovieScene::FWriteErased::operator [](int32 Index) const
```

AST · строки 246–249

```
248 Возвращает ComponentPtr + Sizeof*Index
```

<a id="sym-1471845"></a>

## UE::MovieScene::FWriteErased::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 250 · function

```
bool UE::MovieScene::FWriteErased::IsValid() const
```

Результат определяет оператор != для левого операнда ComponentPtr и правого операнда nullptr.

AST · строки 250–253

```
252 Возвращает ComponentPtr != nullptr
```

<a id="sym-1471846"></a>

## UE::MovieScene::FWriteErased::ComponentAtIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 254 · function

```
void * UE::MovieScene::FWriteErased::ComponentAtIndex(int32 Index) const
```

AST · строки 254–257

```
256 Возвращает (*this)[Index]
```

<a id="sym-1471847"></a>

## UE::MovieScene::FWriteErasedOptional::FWriteErasedOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 266 · prototype

```
UE::MovieScene::FWriteErasedOptional::FWriteErasedOptional()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471848"></a>

## UE::MovieScene::FWriteErasedOptional::FWriteErasedOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 267 · function

```
UE::MovieScene::FWriteErasedOptional::FWriteErasedOptional(const FComponentHeader * InHeader,int32 ComponentOffset=0)
```

AST · строки 267–279

```
269 Если (InHeader)
271   Записывает в ComponentPtr значение InHeader->Components + ComponentOffset*InHeader->Sizeof
272   Записывает в Sizeof значение InHeader->Sizeof
274 Иначе
276   Записывает в ComponentPtr значение nullptr
277   Записывает в Sizeof значение 0
```

<a id="sym-1471849"></a>

## UE::MovieScene::FWriteErasedOptional::ComponentAtIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 280 · function

```
void * UE::MovieScene::FWriteErasedOptional::ComponentAtIndex(int32 Index) const
```

AST · строки 280–283

```
282 Возвращает ComponentPtr ? (*this)[Index] : nullptr
```

<a id="sym-1471850"></a>

## UE::MovieScene::TWrite::TWrite

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 289 · prototype

```
UE::MovieScene::TWrite::TWrite()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471851"></a>

## UE::MovieScene::TWrite::TWrite

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 290 · function

```
UE::MovieScene::TWrite::TWrite(T * InData,int32 ComponentOffset=0)
```

AST · строки 290–292

```
291 Инициализирует — : TComponentPtr<T>(InData + ComponentOffset)
292 Пустое тело функции.
```

<a id="sym-1471852"></a>

## UE::MovieScene::TWrite::TWrite

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 293 · function

```
UE::MovieScene::TWrite::TWrite(const FComponentHeader * InHeader,int32 ComponentOffset=0)
```

AST · строки 293–295

```
294 Инициализирует — : TComponentPtr<T>(reinterpret_cast<T*>(InHeader->Components) + ComponentOffset)
295 Пустое тело функции.
```

<a id="sym-1471853"></a>

## UE::MovieScene::TWriteOptional::TWriteOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 301 · prototype

```
UE::MovieScene::TWriteOptional::TWriteOptional()
```

Явное объявление · строки 301–301

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471854"></a>

## UE::MovieScene::TWriteOptional::TWriteOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 302 · function

```
UE::MovieScene::TWriteOptional::TWriteOptional(T * InData,int32 ComponentOffset=0)
```

AST · строки 302–308

```
304 Если (InData)
306   Записывает в this->ComponentPtr значение InData + ComponentOffset
```

<a id="sym-1471855"></a>

## UE::MovieScene::TWriteOptional::TWriteOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 309 · function

```
UE::MovieScene::TWriteOptional::TWriteOptional(const FComponentHeader * InHeader,int32 ComponentOffset=0)
```

AST · строки 309–315

```
311 Если (InHeader)
313   Записывает в this->ComponentPtr значение reinterpret_cast<T*>(InHeader->Components) + ComponentOffset
```

<a id="sym-1471856"></a>

## UE::MovieScene::TWriteOptional::ComponentAtIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 317 · function

```
T * UE::MovieScene::TWriteOptional::ComponentAtIndex(int32 Index) const
```

AST · строки 317–320

```
319 Возвращает this->ComponentPtr ? &this->ComponentPtr[Index] : nullptr
```

<a id="sym-1471857"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 330 · function

```
UE::MovieScene::TComponentLock::TComponentLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,int32 ComponentOffset=0)
```

AST · строки 330–333

```
331 Инициализирует — : TComponentLockMixin<FScopedHeaderReadLock>(InHeader, InLockMode) , FReadErased(InHeader, ComponentOffset)
333 Пустое тело функции.
```

<a id="sym-1471858"></a>

## UE::MovieScene::TComponentLock::ComponentAtIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 335 · function

```
const void * UE::MovieScene::TComponentLock::ComponentAtIndex(int32 Index) const
```

AST · строки 335–338

```
337 Возвращает (*this)[Index]
```

<a id="sym-1471859"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 343 · prototype

```
UE::MovieScene::TComponentLock::TComponentLock()
```

Явное объявление · строки 343–343

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471860"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 344 · function

```
UE::MovieScene::TComponentLock::TComponentLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,int32 ComponentOffset=0)
```

AST · строки 344–351

```
346 Если (InHeader)
348   Записывает в *static_cast<TComponentLockMixin<FScopedHeaderReadLock>*>(this) значение TComponentLockMixin<FScopedHeaderReadLock>(InHeader, InLockMode)
349   Записывает в *static_cast<FReadErasedOptional*>(this) значение FReadErasedOptional(InHeader, ComponentOffset)
```

<a id="sym-1471861"></a>

## UE::MovieScene::TComponentLock::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 353 · function

```
UE::MovieScene::TComponentLock::operator bool() const
```

Результат определяет оператор != для левого операнда this->ComponentPtr и правого операнда nullptr.

Границы Ctags · строки 353–356

```
355 Возвращает this->ComponentPtr != nullptr
```

<a id="sym-1471862"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 361 · function

```
UE::MovieScene::TComponentLock::TComponentLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,FEntityAllocationWriteContext InWriteContext,int32 ComponentOffset=0)
```

AST · строки 361–364

```
362 Инициализирует — : TComponentLockMixin<FScopedHeaderWriteLock>(InHeader, InLockMode, InWriteContext) , FWriteErased(InHeader, ComponentOffset)
364 Пустое тело функции.
```

<a id="sym-1471863"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 369 · prototype

```
UE::MovieScene::TComponentLock::TComponentLock()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471864"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 370 · function

```
UE::MovieScene::TComponentLock::TComponentLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,FEntityAllocationWriteContext InWriteContext,int32 ComponentOffset=0)
```

AST · строки 370–377

```
372 Если (InHeader)
374   Записывает в *static_cast<TComponentLockMixin<FScopedHeaderWriteLock>*>(this) значение TComponentLockMixin<FScopedHeaderWriteLock>(InHeader, InLockMode, InWriteContext)
375   Записывает в *static_cast<FWriteErasedOptional*>(this) значение FWriteErasedOptional(InHeader, ComponentOffset)
```

<a id="sym-1471865"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 382 · function

```
UE::MovieScene::TComponentLock::TComponentLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,int32 ComponentOffset=0)
```

AST · строки 382–385

```
383 Инициализирует — : TComponentLockMixin<FScopedHeaderReadLock>(InHeader, InLockMode) , TRead<T>(InHeader, ComponentOffset)
385 Пустое тело функции.
```

<a id="sym-1471866"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 391 · prototype

```
UE::MovieScene::TComponentLock::TComponentLock()
```

Явное объявление · строки 391–391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471867"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 392 · function

```
UE::MovieScene::TComponentLock::TComponentLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,int32 ComponentOffset=0)
```

AST · строки 392–399

```
394 Если (InHeader)
396   Записывает в *static_cast<TComponentLockMixin<FScopedHeaderReadLock>*>(this) значение TComponentLockMixin<FScopedHeaderReadLock>(InHeader, InLockMode)
397   Записывает в *static_cast<TReadOptional<T>*>(this) значение TReadOptional<T>(InHeader, ComponentOffset)
```

<a id="sym-1471868"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 404 · function

```
UE::MovieScene::TComponentLock::TComponentLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,FEntityAllocationWriteContext InWriteContext,int32 ComponentOffset=0)
```

AST · строки 404–407

```
405 Инициализирует — : TComponentLockMixin<FScopedHeaderWriteLock>(InHeader, InLockMode, InWriteContext) , TWrite<T>(InHeader, ComponentOffset)
407 Пустое тело функции.
```

<a id="sym-1471869"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 413 · prototype

```
UE::MovieScene::TComponentLock::TComponentLock()
```

Явное объявление · строки 413–413

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471870"></a>

## UE::MovieScene::TComponentLock::TComponentLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 414 · function

```
UE::MovieScene::TComponentLock::TComponentLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,FEntityAllocationWriteContext InWriteContext,int32 ComponentOffset=0)
```

AST · строки 414–421

```
416 Если (InHeader)
418   Записывает в *static_cast<TComponentLockMixin<FScopedHeaderWriteLock>*>(this) значение TComponentLockMixin<FScopedHeaderWriteLock>(InHeader, InLockMode, InWriteContext)
419   Записывает в *static_cast<TWriteOptional<T>*>(this) значение TWriteOptional<T>(InHeader, ComponentOffset)
```

<a id="sym-1471871"></a>

## UE::MovieScene::TMultiComponentData::TMultiComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 440 · function

```
UE::MovieScene::TMultiComponentData::TMultiComponentData(T...InData)
```

AST · строки 440–442

```
441 Инициализирует — : Data(InData...)
442 Пустое тело функции.
```

<a id="sym-1471872"></a>

## UE::MovieScene::TMultiComponentData::TMultiComponentData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 444 · function

```
UE::MovieScene::TMultiComponentData::TMultiComponentData(const TMultiComponentLock<T...> & InAggregateLock)
```

AST · строки 444–454

```
446 Объявляет — auto Init = [](const auto& InLock, auto& OutData) { if (InLock) { OutData = InLock; } };
453 Вызывает VisitTupleElements(Init, InAggregateLock, this->Data)
```

<a id="sym-1471873"></a>

## UE::MovieScene::TMultiComponentData::TMultiComponentData::__anon4183d8610102

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 447 · function

```
UE::MovieScene::TMultiComponentData::TMultiComponentData::__anon4183d8610102(const auto& InLock, auto& OutData)
```

Лямбда AST · строки 447–452

```
446 Захват лямбды — []
448 Если (InLock)
450   Записывает в OutData значение InLock
```

<a id="sym-1471874"></a>

## UE::MovieScene::TMultiComponentData::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 457 · function

```
auto * UE::MovieScene::TMultiComponentData::Get() const
```

AST · строки 457–460

```
459 Возвращает Data.template Get<Index>().AsPtr()
```

<a id="sym-1471875"></a>

## UE::MovieScene::TMultiComponentData::GetAsArray

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentPtr.h, строка 463 · function

```
auto UE::MovieScene::TMultiComponentData::GetAsArray(int32 ArraySize) const
```

AST · строки 463–467

```
465 Объявляет — auto* ComponentPtr = Data.template Get<Index>().AsPtr();
466 Возвращает MakeArrayView(ComponentPtr, ComponentPtr ? ArraySize : 0)
```

<a id="sym-1471876"></a>

## UE::MovieScene::FNewComponentTypeParams::FNewComponentTypeParams

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 25 · function

```
UE::MovieScene::FNewComponentTypeParams::FNewComponentTypeParams()
```

AST · строки 25–28

```
26 Инициализирует — : ReferenceCollectionCallback(nullptr) , Flags(EComponentTypeFlags::None)
28 Пустое тело функции.
```

<a id="sym-1471877"></a>

## UE::MovieScene::FNewComponentTypeParams::FNewComponentTypeParams

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 31 · function

```
UE::MovieScene::FNewComponentTypeParams::FNewComponentTypeParams(EComponentTypeFlags InFlags)
```

AST · строки 31–34

```
32 Инициализирует — : ReferenceCollectionCallback(nullptr) , Flags(InFlags)
34 Пустое тело функции.
```

<a id="sym-1471878"></a>

## UE::MovieScene::FNewComponentTypeParams::FNewComponentTypeParams

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 36 · function

```
UE::MovieScene::FNewComponentTypeParams::FNewComponentTypeParams(FComponentReferenceCollectionPtr RefCollectionPtr,EComponentTypeFlags InFlags)
```

AST · строки 36–39

```
37 Инициализирует — : ReferenceCollectionCallback(RefCollectionPtr) , Flags(InFlags)
39 Пустое тело функции.
```

<a id="sym-1471879"></a>

## UE::MovieScene::FComponentRegistry::FComponentRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 50 · prototype

```
UE::MovieScene::FComponentRegistry::FComponentRegistry()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471880"></a>

## UE::MovieScene::FComponentRegistry::FComponentRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 52 · prototype

```
UE::MovieScene::FComponentRegistry::FComponentRegistry(const FComponentRegistry &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1471881"></a>

## UE::MovieScene::FComponentRegistry::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 53 · prototype

```
FComponentRegistry & UE::MovieScene::FComponentRegistry::operator =(const FComponentRegistry &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1471882"></a>

## UE::MovieScene::FComponentRegistry::FComponentRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 55 · prototype

```
UE::MovieScene::FComponentRegistry::FComponentRegistry(FComponentRegistry &&)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1471883"></a>

## UE::MovieScene::FComponentRegistry::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 56 · prototype

```
FComponentRegistry & UE::MovieScene::FComponentRegistry::operator =(FComponentRegistry &&)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1471884"></a>

## UE::MovieScene::FComponentRegistry::NewTag

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 68 · prototype

```
FComponentTypeID UE::MovieScene::FComponentRegistry::NewTag(const TCHAR * const DebugName,EComponentTypeFlags Flags=EComponentTypeFlags::None)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467927)

Комментарий исходника

```
Define a new tag type using the specified information. Tags have 0 memory overhead.
@note Transitory tag types must be unregistered when no longer required by calling DestroyComponentTypeSafe or Unsafe to prevent leaking component type IDs

@param DebugName      A developer friendly name that accompanies this component type for debugging purposes
@param Flags          Flags relating to the new component type
@return A new component type identifier for the tag
```

<a id="sym-1471885"></a>

## UE::MovieScene::FComponentRegistry::NewComponentType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 80 · prototype

```
TComponentTypeID<T> UE::MovieScene::FComponentRegistry::NewComponentType(const TCHAR * const DebugName,const FNewComponentTypeParams & Params=FNewComponentTypeParams ())
```

[Разбор связанной реализации](symbols-1473.md#sym-1472062)

Комментарий исходника

```
Define a new transient tag type using the specified information. Tags have 0 memory overhead.
@note Transitory tag types must be unregistered when no longer required by calling DestroyComponentTypeSafe or Unsafe to prevent leaking component type IDs

@param DebugName      A developer friendly name that accompanies this component type for debugging purposes
@param Params         (Optional) Parameters for the type including component flags
@return A new component type identifier for the tag
```

<a id="sym-1471886"></a>

## UE::MovieScene::FComponentRegistry::NewComponentTypeNoAddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 86 · prototype

```
TComponentTypeID<T> UE::MovieScene::FComponentRegistry::NewComponentTypeNoAddReferencedObjects(const TCHAR * const DebugName,const FNewComponentTypeParams & Params=FNewComponentTypeParams ())
```

[Разбор связанной реализации](symbols-1473.md#sym-1472063)

Комментарий исходника

```
Same as NewComponentType but specifically does not expose the component type to the reference graph. Use with caution!
```

<a id="sym-1471887"></a>

## UE::MovieScene::FComponentRegistry::NewComponentType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 89 · function

```
void UE::MovieScene::FComponentRegistry::NewComponentType(TComponentTypeID<T> * Ref,const TCHAR * const DebugName,const FNewComponentTypeParams & Params=FNewComponentTypeParams ())
```

AST · строки 89–92

```
91 Записывает в *Ref значение NewComponentType<T>(DebugName, Params)
```

<a id="sym-1471888"></a>

## UE::MovieScene::FComponentRegistry::NewComponentTypeNoAddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 95 · function

```
void UE::MovieScene::FComponentRegistry::NewComponentTypeNoAddReferencedObjects(TComponentTypeID<T> * Ref,const TCHAR * const DebugName,const FNewComponentTypeParams & Params=FNewComponentTypeParams ())
```

AST · строки 95–98

```
97 Записывает в *Ref значение NewComponentTypeNoAddReferencedObjects<T>(DebugName, Params)
```

<a id="sym-1471889"></a>

## UE::MovieScene::FComponentRegistry::NewPropertyType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 101 · function

```
void UE::MovieScene::FComponentRegistry::NewPropertyType(TPropertyComponents<PropertyTraits> & OutComponents,const TCHAR * DebugName)
```

AST · строки 101–112

```
103 Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
104   Объявляет — FString InitialValueDebugName = FString("Initial ") + DebugName;
106   Записывает в OutComponents.PropertyTag значение NewTag(DebugName, EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
107   Вызывает NewComponentType(&OutComponents.InitialValue, *InitialValueDebugName, EComponentTypeFlags::Preserved | EComponentTypeFlags::MigrateToOutput)
108   Ветка препроцессора — #else
109     Записывает в OutComponents.PropertyTag значение NewTag(nullptr, EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
110     Вызывает NewComponentType(&OutComponents.InitialValue, nullptr, EComponentTypeFlags::Preserved | EComponentTypeFlags::MigrateToOutput)
```

<a id="sym-1471890"></a>

## UE::MovieScene::FComponentRegistry::GetComponentTypeChecked

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 114 · prototype

```
const FComponentTypeInfo & UE::MovieScene::FComponentRegistry::GetComponentTypeChecked(FComponentTypeID ComponentTypeID) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467929)

<a id="sym-1471891"></a>

## UE::MovieScene::FComponentRegistry::DestroyComponentTypeSafe

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 125 · prototype

```
void UE::MovieScene::FComponentRegistry::DestroyComponentTypeSafe(FComponentTypeID ComponentTypeID)
```

Комментарий исходника

```
Destroy a component type by first removing it from all existing entities
@note Will not invalidate any cached FComponentTypeID or TComponentTypeID structures

@param ComponentTypeID The component type to destroy
```

<a id="sym-1471892"></a>

## UE::MovieScene::FComponentRegistry::DestroyComponentUnsafeFast

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 134 · prototype

```
void UE::MovieScene::FComponentRegistry::DestroyComponentUnsafeFast(FComponentTypeID ComponentTypeID)
```

Комментарий исходника

```
Destroy a component type that definitely does not exist on any entities or is cached elsewhere
@note Will not invalidate any cached FComponentTypeID or TComponentTypeID structures

@param ComponentTypeID The component type to destroy
```

<a id="sym-1471893"></a>

## UE::MovieScene::FComponentRegistry::GetDataComponentTypes

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 141 · function

```
const FComponentMask & UE::MovieScene::FComponentRegistry::GetDataComponentTypes() const
```

Границы Ctags · строки 141–144

```
143 Возвращает NonTagComponentMask
```

<a id="sym-1471894"></a>

## UE::MovieScene::FComponentRegistry::GetPreservationMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 149 · function

```
const FComponentMask & UE::MovieScene::FComponentRegistry::GetPreservationMask() const
```

Границы Ctags · строки 149–152

```
151 Возвращает PreservationMask
```

<a id="sym-1471895"></a>

## UE::MovieScene::FComponentRegistry::GetMigrationMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 157 · function

```
const FComponentMask & UE::MovieScene::FComponentRegistry::GetMigrationMask() const
```

Границы Ctags · строки 157–160

```
159 Возвращает MigrationMask
```

<a id="sym-1471896"></a>

## UE::MovieScene::FComponentRegistry::GetCopyAndMigrationMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 165 · function

```
const FComponentMask & UE::MovieScene::FComponentRegistry::GetCopyAndMigrationMask() const
```

Границы Ctags · строки 165–168

```
167 Возвращает CopyAndMigrationMask
```

<a id="sym-1471897"></a>

## UE::MovieScene::FComponentRegistry::NewComponentTypeInternal

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 172 · prototype

```
FComponentTypeID UE::MovieScene::FComponentRegistry::NewComponentTypeInternal(FComponentTypeInfo && TypeInfo)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467928)

<a id="sym-1471898"></a>

## UE::MovieScene::FComponentRegistry::MakeComponentTypeInfoWithoutComponentOps

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentRegistry.h, строка 175 · prototype

```
FComponentTypeInfo UE::MovieScene::FComponentRegistry::MakeComponentTypeInfoWithoutComponentOps(const TCHAR * const DebugName,const FNewComponentTypeParams & Params)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472061)

<a id="sym-1471899"></a>

## UE::MovieScene::IComponentTypeHandler::~IComponentTypeHandler

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeHandler.h, строка 22 · prototype

```
UE::MovieScene::IComponentTypeHandler::~IComponentTypeHandler()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471900"></a>

## UE::MovieScene::IComponentTypeHandler::InitializeComponentType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeHandler.h, строка 32 · prototype

```
FComponentTypeID UE::MovieScene::IComponentTypeHandler::InitializeComponentType(FEntityManager * EntityManager)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471901"></a>

## UE::MovieScene::IComponentTypeHandler::GetScriptStruct

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeHandler.h, строка 34 · function

```
UScriptStruct * UE::MovieScene::IComponentTypeHandler::GetScriptStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–34

```
34 Возвращает nullptr
```

<a id="sym-1471902"></a>

## UE::MovieScene::Private::TComponentGetter::GetImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeIDs.h, строка 24 · function

```
TComponentTypeID<Deduced> UE::MovieScene::Private::TComponentGetter::GetImpl(const TComponentGetterElement<Deduced,Index> &,TArrayView<const FComponentTypeID> Values)
```

AST · строки 24–27

```
26 Возвращает Values[Index].template ReinterpretCast<Deduced>()
```

<a id="sym-1471903"></a>

## UE::MovieScene::Private::TComponentGetter::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeIDs.h, строка 30 · function

```
auto UE::MovieScene::Private::TComponentGetter::Get(const DerivedType & In)
```

AST · строки 30–33

```
32 Возвращает GetImpl(In, In.GetTypes())
```

<a id="sym-1471904"></a>

## UE::MovieScene::Private::TComponentTypeIDsImpl::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeIDs.h, строка 39 · function

```
void UE::MovieScene::Private::TComponentTypeIDsImpl::Initialize()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1471905"></a>

## UE::MovieScene::Private::TComponentTypeIDsImpl::GetType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeIDs.h, строка 43 · function

```
void UE::MovieScene::Private::TComponentTypeIDsImpl::GetType() const
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1471906"></a>

## UE::MovieScene::Private::TComponentTypeIDsImpl::GetTypes

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeIDs.h, строка 46 · function

```
TArrayView<const FComponentTypeID> UE::MovieScene::Private::TComponentTypeIDsImpl::GetTypes()
```

AST · строки 46–49

```
48 Возвращает TArrayView<const FComponentTypeID>()
```

<a id="sym-1471907"></a>

## UE::MovieScene::Private::TComponentTypeIDsImpl::GetType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeIDs.h, строка 57 · function

```
auto UE::MovieScene::Private::TComponentTypeIDsImpl::GetType() const
```

AST · строки 57–61

```
59 Операция — static_assert(Index < sizeof...(Indices), "Unable to retrieve a component type for an invalid index");
60 Возвращает Private::TComponentGetter<Index>::Get(*this)
```

<a id="sym-1471908"></a>

## UE::MovieScene::Private::TComponentTypeIDsImpl::GetType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeIDs.h, строка 63 · function

```
FComponentTypeID UE::MovieScene::Private::TComponentTypeIDsImpl::GetType(int Index) const
```

Возвращает результат индексирования Values значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

AST · строки 63–66

```
65 Возвращает Values[Index]
```

<a id="sym-1471909"></a>

## UE::MovieScene::Private::TComponentTypeIDsImpl::GetTypes

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeIDs.h, строка 67 · function

```
TArrayView<const FComponentTypeID> UE::MovieScene::Private::TComponentTypeIDsImpl::GetTypes() const
```

Возвращает результат MakeArrayView с аргументами Values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает MakeArrayView(Values)
```

<a id="sym-1471910"></a>

## UE::MovieScene::Private::TComponentTypeIDsImpl::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeIDs.h, строка 71 · function

```
void UE::MovieScene::Private::TComponentTypeIDsImpl::Initialize(TComponentTypeID<T>...InTypes)
```

AST · строки 71–74

```
73 Операция — (..., (Values[Indices] = InTypes))
```

<a id="sym-1471911"></a>

## UE::MovieScene::AddReferencedObjectForComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 31 · function

```
FNotImplemented * UE::MovieScene::AddReferencedObjectForComponent(...)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-1471912"></a>

## UE::MovieScene::AddReferencedObjectForComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 35 · function

```
TEnableIf<TPointerIsConvertibleFromTo<T,UObject>::Value>::Type UE::MovieScene::AddReferencedObjectForComponent(FReferenceCollector * ReferenceCollector,T ** Component)
```

AST · строки 35–40

```
38 Объявляет — constexpr bool bTypeDependentFalse = !std::is_same_v<T, T>;
39 Операция — static_assert(bTypeDependentFalse, "Raw object pointers are no longer supported. Please use TObjectPtr<T> instead.");
```

<a id="sym-1471913"></a>

## UE::MovieScene::AddReferencedObjectForComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 43 · function

```
void UE::MovieScene::AddReferencedObjectForComponent(FReferenceCollector * ReferenceCollector,TObjectPtr<T> * Component)
```

Передаёт управление ReferenceCollector->AddReferencedObject с аргументами *Component. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает ReferenceCollector->AddReferencedObject(*Component)
```

<a id="sym-1471914"></a>

## UE::MovieScene::AddReferencedObjectForComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 49 · function

```
void UE::MovieScene::AddReferencedObjectForComponent(FReferenceCollector * ReferenceCollector,FObjectKey * Component)
```

AST · строки 49–50

```
50 Пустое тело функции.
```

<a id="sym-1471915"></a>

## UE::MovieScene::AddReferencedObjectForComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 53 · function

```
void UE::MovieScene::AddReferencedObjectForComponent(FReferenceCollector * ReferenceCollector,TObjectKey<T> * Component)
```

AST · строки 53–54

```
54 Пустое тело функции.
```

<a id="sym-1471916"></a>

## UE::MovieScene::AddReferencedObjectForComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 57 · function

```
void UE::MovieScene::AddReferencedObjectForComponent(FReferenceCollector * ReferenceCollector,T * Component)
```

AST · строки 57–63

```
59 Цикл — for (TPropertyValueIterator<const FObjectProperty> It(T::StaticStruct(), Component); It; ++It)
61   Вызывает ReferenceCollector->AddReferencedObject(It.Key()->GetObjectPtrPropertyValueRef(It.Value()))
```

<a id="sym-1471917"></a>

## UE::MovieScene::IComplexComponentOps::~IComplexComponentOps

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 76 · prototype

```
UE::MovieScene::IComplexComponentOps::~IComplexComponentOps()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471918"></a>

## UE::MovieScene::IComplexComponentOps::ConstructItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 77 · prototype

```
void UE::MovieScene::IComplexComponentOps::ConstructItems(void * Dest,int32 Num) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471919"></a>

## UE::MovieScene::IComplexComponentOps::DestructItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 78 · prototype

```
void UE::MovieScene::IComplexComponentOps::DestructItems(void * Dest,int32 Num) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471920"></a>

## UE::MovieScene::IComplexComponentOps::CopyItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 79 · prototype

```
void UE::MovieScene::IComplexComponentOps::CopyItems(void * Dest,const void * Src,int32 Num) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471921"></a>

## UE::MovieScene::IComplexComponentOps::RelocateConstructItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 80 · prototype

```
void UE::MovieScene::IComplexComponentOps::RelocateConstructItems(void * Dest,void * Src,int32 Num) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471922"></a>

## UE::MovieScene::IComplexComponentOps::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 81 · prototype

```
void UE::MovieScene::IComplexComponentOps::AddReferencedObjects(FReferenceCollector & ReferenceCollector,void * ComponentStart,int32 Num)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471923"></a>

## UE::MovieScene::FComponentTypeInfo::FComponentTypeInfo

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 92 · function

```
UE::MovieScene::FComponentTypeInfo::FComponentTypeInfo()
```

AST · строки 92–100

```
93 Инициализирует — : bIsZeroConstructType(0) , bIsTriviallyDestructable(0) , bIsTriviallyCopyAssignable(0) , bIsPreserved(0) , bIsCopiedToOutput(0) , bIsMigratedToOutput(0) , bHasReferencedObjects(0)
100 Пустое тело функции.
```

<a id="sym-1471924"></a>

## UE::MovieScene::FComponentTypeInfo::IsTag

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 126 · function

```
bool UE::MovieScene::FComponentTypeInfo::IsTag() const
```

Результат определяет оператор == для левого операнда Sizeof и правого операнда 0.

AST · строки 126–126

```
126 Возвращает Sizeof == 0
```

<a id="sym-1471925"></a>

## UE::MovieScene::FComponentTypeInfo::ConstructItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 131 · function

```
void UE::MovieScene::FComponentTypeInfo::ConstructItems(void * Components,int32 Num) const
```

AST · строки 131–142

```
133 Если (bIsZeroConstructType)
135   Вызывает FMemory::Memset(Components, 0, Sizeof * Num)
137 Иначе
139   Вызывает checkSlow(ComplexComponentOps.IsValid())
140   Вызывает ComplexComponentOps->ConstructItems(Components, Num)
```

<a id="sym-1471926"></a>

## UE::MovieScene::FComponentTypeInfo::DestructItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 147 · function

```
void UE::MovieScene::FComponentTypeInfo::DestructItems(void * Components,int32 Num) const
```

AST · строки 147–154

```
149 Если (!bIsTriviallyDestructable)
151   Вызывает checkSlow(ComplexComponentOps.IsValid())
152   Вызывает ComplexComponentOps->DestructItems(Components, Num)
```

<a id="sym-1471927"></a>

## UE::MovieScene::FComponentTypeInfo::CopyItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 159 · function

```
void UE::MovieScene::FComponentTypeInfo::CopyItems(void * Dest,const void * Source,int32 Num) const
```

AST · строки 159–170

```
161 Если (bIsTriviallyCopyAssignable)
163   Вызывает FMemory::Memcpy(Dest, Source, Sizeof * Num)
165 Иначе
167   Вызывает checkSlow(ComplexComponentOps.IsValid())
168   Вызывает ComplexComponentOps->CopyItems(Dest, Source, Num)
```

<a id="sym-1471928"></a>

## UE::MovieScene::FComponentTypeInfo::RelocateConstructItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 175 · function

```
void UE::MovieScene::FComponentTypeInfo::RelocateConstructItems(void * Dest,void * Source,int32 Num) const
```

AST · строки 175–186

```
177 Если (bIsTriviallyCopyAssignable && bIsTriviallyDestructable)
179   Вызывает FMemory::Memmove(Dest, Source, Sizeof * Num)
181 Иначе
183   Вызывает checkSlow(ComplexComponentOps.IsValid())
184   Вызывает ComplexComponentOps->RelocateConstructItems(Dest, Source, Num)
```

<a id="sym-1471929"></a>

## UE::MovieScene::FComponentTypeInfo::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 191 · function

```
void UE::MovieScene::FComponentTypeInfo::AddReferencedObjects(FReferenceCollector & ReferenceCollector,void * ComponentStart,int32 Num) const
```

AST · строки 191–197

```
193 Если (ComplexComponentOps.IsValid())
195   Вызывает ComplexComponentOps->AddReferencedObjects(ReferenceCollector, ComponentStart, Num)
```

<a id="sym-1471930"></a>

## UE::MovieScene::FComponentTypeInfo::MakeComplexComponentOps

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 203 · function

```
void UE::MovieScene::FComponentTypeInfo::MakeComplexComponentOps()
```

AST · строки 203–206

```
205 Записывает в ComplexComponentOps значение MakeUnique<TComplexComponentOps<T>>()
```

<a id="sym-1471931"></a>

## UE::MovieScene::FComponentTypeInfo::MakeComplexComponentOpsNoAddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 212 · function

```
void UE::MovieScene::FComponentTypeInfo::MakeComplexComponentOpsNoAddReferencedObjects()
```

AST · строки 212–215

```
214 Записывает в ComplexComponentOps значение MakeUnique<TComplexComponentOpsBase<T>>()
```

<a id="sym-1471932"></a>

## UE::MovieScene::FComponentTypeInfo::MakeComplexComponentOps

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 221 · function

```
void UE::MovieScene::FComponentTypeInfo::MakeComplexComponentOps(FComponentReferenceCollectionPtr RefCollectionPtr)
```

AST · строки 221–224

```
223 Записывает в ComplexComponentOps значение MakeUnique<TComplexComponentOpsCustomRefCollection<T>>(RefCollectionPtr)
```

<a id="sym-1471933"></a>

## UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsBase::ConstructItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 231 · function

```
void UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsBase::ConstructItems(void * Components,int32 Num) const
```

AST · строки 231–235

```
233 Объявляет — T* TypedComponents = static_cast<T*>(Components);
234 Вызывает ::DefaultConstructItems<T>(TypedComponents, Num)
```

<a id="sym-1471934"></a>

## UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsBase::DestructItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 236 · function

```
void UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsBase::DestructItems(void * Components,int32 Num) const
```

AST · строки 236–240

```
238 Объявляет — T* TypedComponents = static_cast<T*>(Components);
239 Вызывает ::DestructItems<T>(TypedComponents, Num)
```

<a id="sym-1471935"></a>

## UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsBase::CopyItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 241 · function

```
void UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsBase::CopyItems(void * Dest,const void * Source,int32 Num) const
```

AST · строки 241–250

```
243 Объявляет — T* TypedDst = static_cast<T*>(Dest);
244 Объявляет — const T* TypedSrc = static_cast<const T*>(Source);
246 Цикл с условием — while (Num-- > 0)
248   Записывает в (*TypedDst++) значение (*TypedSrc++)
```

<a id="sym-1471936"></a>

## UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsBase::RelocateConstructItems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 251 · function

```
void UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsBase::RelocateConstructItems(void * Dest,void * Source,int32 Num) const
```

AST с фрагментами · строки 251–266

```
253 Операция — typedef T RelocateItemsElementTypeTypedef;
255 Объявляет — T* TypedDst = static_cast<T*>(Dest);
256 Объявляет — T* TypedSrc = static_cast<T*>(Source);
258 Цикл с условием — while (Num-- > 0)
260   Операция — new (TypedDst) T(MoveTemp(*TypedSrc))
261   Вызывает TypedSrc->RelocateItemsElementTypeTypedef::~RelocateItemsElementTypeTypedef()
263   Операция — ++TypedDst
264   Операция — ++TypedSrc
```

<a id="sym-1471937"></a>

## UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsBase::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 267 · function

```
void UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsBase::AddReferencedObjects(FReferenceCollector & ReferenceCollector,void * ComponentStart,int32 Num)
```

AST · строки 267–268

```
268 Пустое тело функции.
```

<a id="sym-1471938"></a>

## UE::MovieScene::FComponentTypeInfo::TComplexComponentOps::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 273 · function

```
void UE::MovieScene::FComponentTypeInfo::TComplexComponentOps::AddReferencedObjects(FReferenceCollector & ReferenceCollector,void * ComponentStart,int32 Num)
```

AST · строки 273–282

```
275 Объявляет — T* ComponentData = static_cast<T*>(ComponentStart);
276 Цикл с условием — while (Num-- > 0)
278   Вызывает AddReferencedObjectForComponent(&ReferenceCollector, ComponentData)
280   Операция — ++ComponentData
```

<a id="sym-1471939"></a>

## UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsCustomRefCollection::TComplexComponentOpsCustomRefCollection

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 288 · function

```
UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsCustomRefCollection::TComplexComponentOpsCustomRefCollection(FComponentReferenceCollectionPtr InRefCollectionPtr)
```

AST · строки 288–290

```
289 Инициализирует — : RefCollectionPtr(InRefCollectionPtr)
290 Пустое тело функции.
```

<a id="sym-1471940"></a>

## UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsCustomRefCollection::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneComponentTypeInfo.h, строка 292 · function

```
void UE::MovieScene::FComponentTypeInfo::TComplexComponentOpsCustomRefCollection::AddReferencedObjects(FReferenceCollector & ReferenceCollector,void * ComponentStart,int32 Num)
```

AST · строки 292–295

```
294 Вызывает (*RefCollectionPtr)(ReferenceCollector, ComponentStart, Num)
```

<a id="sym-1471941"></a>

## UE::MovieScene::FWeightedValue::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 58 · function

```
double UE::MovieScene::FWeightedValue::Get() const
```

AST · строки 58–61

```
60 Возвращает (Value - BaseValue) * Weight
```

<a id="sym-1471942"></a>

## UE::MovieScene::FWeightedValue::operator <

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 62 · function

```
bool UE::MovieScene::FWeightedValue::operator <(const FWeightedValue & RHS) const
```

Результат определяет оператор < для левого операнда BlendingOrder и правого операнда RHS.BlendingOrder.

AST · строки 62–65

```
64 Возвращает BlendingOrder < RHS.BlendingOrder
```

<a id="sym-1471943"></a>

## UE::MovieScene::FAccumulatedWeightedValue::Normalize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 77 · function

```
FORCENOINLINE double UE::MovieScene::FAccumulatedWeightedValue::Normalize() const
```

AST · строки 77–80

```
79 Возвращает TotalWeight != 0.f ? Total / TotalWeight : Total
```

<a id="sym-1471944"></a>

## UE::MovieScene::FAccumulatedWeightedValue::AccumulateThis

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 83 · function

```
FORCENOINLINE FAccumulatedWeightedValue & UE::MovieScene::FAccumulatedWeightedValue::AccumulateThis(const FWeightedValue & Other)
```

Границы Ctags · строки 83–88

```
85 Обновляет Total операцией += с Other.Get()
86 Обновляет TotalWeight операцией += с Other.Weight
87 Возвращает *this
```

<a id="sym-1471945"></a>

## UE::MovieScene::FAccumulatedWeightedValue::AccumulateThis

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 90 · function

```
FORCENOINLINE FAccumulatedWeightedValue & UE::MovieScene::FAccumulatedWeightedValue::AccumulateThis(const FAccumulatedWeightedValue & Other)
```

Границы Ctags · строки 90–95

```
92 Обновляет Total операцией += с Other.Total
93 Обновляет TotalWeight операцией += с Other.TotalWeight
94 Возвращает *this
```

<a id="sym-1471946"></a>

## UE::MovieScene::FAccumulatedWeightedValue::Accumulate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 97 · function

```
FORCENOINLINE FAccumulatedWeightedValue UE::MovieScene::FAccumulatedWeightedValue::Accumulate(const FWeightedValue & Other) const
```

AST · строки 97–100

```
99 Возвращает FAccumulatedWeightedValue{ Total + Other.Get(), TotalWeight + Other.Weight }
```

<a id="sym-1471947"></a>

## UE::MovieScene::FAccumulatedWeightedValue::Accumulate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 102 · function

```
FORCENOINLINE FAccumulatedWeightedValue UE::MovieScene::FAccumulatedWeightedValue::Accumulate(const FAccumulatedWeightedValue & Other) const
```

AST · строки 102–105

```
104 Возвращает FAccumulatedWeightedValue{ Total + Other.Total, TotalWeight + Other.TotalWeight }
```

<a id="sym-1471948"></a>

## UE::MovieScene::FDecomposedValue::Recompose

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 149 · prototype

```
double UE::MovieScene::FDecomposedValue::Recompose(FMovieSceneEntityID EntityID,double CurrentValue,const double * InitialValue) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467932)

Комментарий исходника

```
Get the value that the channel behind the given entity should have in order for the combined blended values
of all known channels to produce the desired current value.

@param EntityID The entity matching the channel we want to determine the value of
@param CurrentValue The desired current value for the overall property animated by the channel (among other
				   channels)
@param InitialValue An optional pointer to the initial value of the property
@return The value that the entity's channel should have to produce the desired current value
```

<a id="sym-1471949"></a>

## UE::MovieScene::FDecomposedValue::Decompose

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 164 · prototype

```
void UE::MovieScene::FDecomposedValue::Decompose(FMovieSceneEntityID EntityID,FWeightedValue & ThisValue,EDecomposedValueBlendType & OutBlendType,FAccumulatedWeightedValue & Absolutes,FAccumulatedWeightedValue & Additives) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467930)

Комментарий исходника

```
The current structure keeps track of more than one channel/entity we're interested in. This method will
reduce it to just one particular channel/entity, throwing the other ones in the per-blend-type outputs.
```

<a id="sym-1471950"></a>

## UE::MovieScene::MS_ALIGN

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 172 · function

```
meta:struct UE::MovieScene::MS_ALIGN(PLATFORM_CACHE_LINE_SIZE)
```

[Одноимённые определения макроса](macros.md#macro-1568)

Комментарий исходника

```
Align results to cache lines so there's no contention between cores
```

<a id="sym-1471951"></a>

## UE::MovieScene::GCC_ALIGN

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 175 · prototype

```
UE::MovieScene::GCC_ALIGN(PLATFORM_CACHE_LINE_SIZE)
```

[Одноимённые определения макроса](macros.md#macro-574)

<a id="sym-1471952"></a>

## UE::MovieScene::TRecompositionResult::TRecompositionResult

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 189 · function

```
UE::MovieScene::TRecompositionResult::TRecompositionResult(const PropertyType & InCurrentValue,int32 Num)
```

AST · строки 189–195

```
191 Цикл с условием — while (--Num >= 0)
193   Вызывает Values.Add(InCurrentValue)
```

<a id="sym-1471953"></a>

## IMovieSceneValueDecomposer::DispatchDecomposeTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneDecompositionQuery.h, строка 221 · prototype

```
FGraphEventRef IMovieSceneValueDecomposer::DispatchDecomposeTask(const UE::MovieScene::FValueDecompositionParams & Params,UE::MovieScene::FAlignedDecomposedValue * Output)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471954"></a>

## UE::MovieScene::FTypelessMutation::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 44 · function

```
FTypelessMutation & UE::MovieScene::FTypelessMutation::Add(std::initializer_list<FComponentTypeID> TypeIDs)
```

Границы Ctags · строки 44–48

```
46 Вызывает AddMask.SetAll(TypeIDs)
47 Возвращает *this
```

<a id="sym-1471955"></a>

## UE::MovieScene::FTypelessMutation::Remove

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 53 · function

```
FTypelessMutation & UE::MovieScene::FTypelessMutation::Remove(std::initializer_list<FComponentTypeID> TypeIDs)
```

Границы Ctags · строки 53–57

```
55 Вызывает RemoveMask.SetAll(TypeIDs)
56 Возвращает *this
```

<a id="sym-1471956"></a>

## UE::MovieScene::FTypelessMutation::RemoveAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 62 · function

```
FTypelessMutation & UE::MovieScene::FTypelessMutation::RemoveAll()
```

Границы Ctags · строки 62–66

```
64 Записывает в bRemoveAll значение true
65 Возвращает *this
```

<a id="sym-1471957"></a>

## UE::MovieScene::FTypelessMutation::MutateType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 71 · prototype

```
FComponentMask UE::MovieScene::FTypelessMutation::MutateType(const FComponentMask & Current) const
```

[Разбор связанной реализации](symbols-1473.md#sym-1472006)

Комментарий исходника

```
Combine our masks into the specified pre-existing mask
```

<a id="sym-1471958"></a>

## UE::MovieScene::IEntityBuilder::~IEntityBuilder

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 77 · prototype

```
UE::MovieScene::IEntityBuilder::~IEntityBuilder()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1471959"></a>

## UE::MovieScene::IEntityBuilder::Create

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 79 · prototype

```
FMovieSceneEntityID UE::MovieScene::IEntityBuilder::Create(FEntityManager * EntityManager)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471960"></a>

## UE::MovieScene::IEntityBuilder::GenerateType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 80 · prototype

```
void UE::MovieScene::IEntityBuilder::GenerateType(FEntityManager * EntityManager,FComponentMask & OutMask,bool & OutAddMutualComponents)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471961"></a>

## UE::MovieScene::IEntityBuilder::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 81 · prototype

```
void UE::MovieScene::IEntityBuilder::Initialize(FEntityManager * EntityManager,const FEntityInfo & EntityInfo)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1471962"></a>

## UE::MovieScene::TEntityBuilder::TEntityBuilder

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 116 · function

```
UE::MovieScene::TEntityBuilder::TEntityBuilder()
```

AST · строки 116–119

```
118 Операция — static_assert(sizeof...(T) == 0, "Default construction is only supported for TEntityBuilder<>");
```

<a id="sym-1471963"></a>

## UE::MovieScene::TEntityBuilder::TEntityBuilder

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 122 · function

```
UE::MovieScene::TEntityBuilder::TEntityBuilder(Args &&...InTypes)
```

AST · строки 122–124

```
123 Инициализирует — : Super(Forward<Args>(InTypes)...)
124 Пустое тело функции.
```

<a id="sym-1471964"></a>

## UE::MovieScene::TEntityBuilderImpl::AddDefaulted

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 137 · prototype

```
TEntityBuilder<FAdd> UE::MovieScene::TEntityBuilderImpl::AddDefaulted(FComponentTypeID ComponentType)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472007)

Комментарий исходника

```
Add the specified default-constructed component type to the entity

@param ComponentType  A valid component type or tag ID to add. Must be valid.
@return A new builder that includes the new component
```

<a id="sym-1471965"></a>

## UE::MovieScene::TEntityBuilderImpl::AddMany

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 145 · prototype

```
TEntityBuilder<FAddMany> UE::MovieScene::TEntityBuilderImpl::AddMany(const FComponentMask & InComponentsToAdd)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472008)

Комментарий исходника

```
Add all the specified default-constructed component type to the entity

@param InComponentsToAdd  A (possibly empty) component mask that defines all the components to add
@return A new builder that includes the new component
```

<a id="sym-1471966"></a>

## UE::MovieScene::TEntityBuilderImpl::AddTag

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 153 · prototype

```
TEntityBuilder<FAdd> UE::MovieScene::TEntityBuilderImpl::AddTag(FComponentTypeID TagType)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472009)

Комментарий исходника

```
Add the specified tag to the entity. Equivalent to AddDefaulted.

@param Tag  A valid component tag ID to add. Must be valid.
@return A new builder that includes the new component
```

<a id="sym-1471967"></a>

## UE::MovieScene::TEntityBuilderImpl::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 163 · prototype

```
TEntityBuilder<TAdd<U>> UE::MovieScene::TEntityBuilderImpl::Add(TComponentTypeID<U> ComponentType,PayloadType && InPayload)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472012)

Комментарий исходника

```
Add a component to the entity with a specific value

@param ComponentType  The component type ID to add to the entity. Must be valid.
@param InPayload      User-specified data to forward into the component
@return A new builder that includes the new component and payload
```

<a id="sym-1471968"></a>

## UE::MovieScene::TEntityBuilderImpl::AddConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 174 · prototype

```
TEntityBuilder<TAddConditional<U>> UE::MovieScene::TEntityBuilderImpl::AddConditional(TComponentTypeID<U> ComponentType,PayloadType && InPayload,bool bCondition)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472013)

Комментарий исходника

```
Conditionally add a component to the entity with a specific value

@param ComponentType  The component type ID to add to the entity. Must be valid if bCondition is true.
@param InPayload      User-specified data to forward into the component
@param bCondition     Condition specifying whether this component should be added or not
@return A new builder that includes the new component and payload
```

<a id="sym-1471969"></a>

## UE::MovieScene::TEntityBuilderImpl::AddDefaultedConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 183 · prototype

```
TEntityBuilder<FAddConditional> UE::MovieScene::TEntityBuilderImpl::AddDefaultedConditional(FComponentTypeID ComponentType,bool bCondition)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472010)

Комментарий исходника

```
Add the specified default-constructed component to the entity if a condition is met

@param ComponentType  A valid component type ID to add. Must be valid.
@param bCondition     Condition specifying whether this tag should be added or not
@return A new builder that includes the new component
```

<a id="sym-1471970"></a>

## UE::MovieScene::TEntityBuilderImpl::AddTagConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 192 · prototype

```
TEntityBuilder<FAddConditional> UE::MovieScene::TEntityBuilderImpl::AddTagConditional(FComponentTypeID TagType,bool bCondition)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472011)

Комментарий исходника

```
Add the specified tag to the entity if a condition is met

@param Tag         A valid component tag ID to add. Must be valid.
@param bCondition  Condition specifying whether this tag should be added or not
@return A new builder that includes the new component
```

<a id="sym-1471971"></a>

## UE::MovieScene::TEntityBuilderImpl::Append

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 200 · prototype

```
TEntityBuilder<U> UE::MovieScene::TEntityBuilderImpl::Append(U && InOther)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472014)

Комментарий исходника

```
Append another component type to this builder

@return A new builder that includes the new component
```

<a id="sym-1471972"></a>

## UE::MovieScene::FEntityBuilderImplBase::CreateEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 213 · function

```
FMovieSceneEntityID UE::MovieScene::FEntityBuilderImplBase::CreateEntity(FEntityManager * EntityManager,FComponentMask NewType=FComponentMask ())
```

AST · строки 213–232

```
215 Объявляет — bool bLocalAddMutualComponents = false;
216 Вызывает GenerateType(EntityManager, NewType, bLocalAddMutualComponents)
218 Объявляет — FMutualComponentInitializers MutualInitializers;
219 Объявляет — FEntityAllocationWriteContext WriteContext(*EntityManager);
220 Объявляет — EMutuallyInclusiveComponentType MutualTypes = bLocalAddMutualComponents ? EMutuallyInclusiveComponentType::All : EMutuallyInclusiveComponentType::Mandatory;
222 Вызывает EntityManager->GetComponents()->Factories.ComputeMutuallyInclusiveComponents(MutualTypes, NewType, MutualInitializers)
224 Объявляет — FEntityInfo Entry = EntityManager->AllocateEntity(NewType);
225 Вызывает Initialize(EntityManager, Entry)
229 Вызывает MutualInitializers.Execute(Entry.Data.AsRange(), WriteContext)
231 Возвращает Entry.EntityID
```

<a id="sym-1471973"></a>

## UE::MovieScene::TEntityBuilderImpl::Create

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 238 · function

```
FMovieSceneEntityID UE::MovieScene::TEntityBuilderImpl::Create(FEntityManager * EntityManager)
```

Возвращает результат CreateEntity с аргументами EntityManager. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает CreateEntity(EntityManager)
```

<a id="sym-1471974"></a>

## UE::MovieScene::TEntityBuilderImpl::GenerateType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 243 · function

```
void UE::MovieScene::TEntityBuilderImpl::GenerateType(FEntityManager * EntityManager,FComponentMask & OutMask,bool & OutAddMutualComponents)
```

AST · строки 243–251

```
245 Вызывает VisitTupleElements([&OutMask](auto& In){ In.AccumulateMask(OutMask); }, this->Payload)
247 Если (bAddMutualComponents)
249   Записывает в OutAddMutualComponents значение true
```

<a id="sym-1471975"></a>

## UE::MovieScene::TEntityBuilderImpl::GenerateType::__anon93b4a77c0102

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 245 · function

```
UE::MovieScene::TEntityBuilderImpl::GenerateType::__anon93b4a77c0102(auto& In)
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — [&OutMask]
245 Вызывает In.AccumulateMask(OutMask)
```

<a id="sym-1471976"></a>

## UE::MovieScene::TEntityBuilderImpl::Initialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 253 · function

```
void UE::MovieScene::TEntityBuilderImpl::Initialize(FEntityManager * EntityManager,const FEntityInfo & Entity)
```

AST · строки 253–259

```
255 Если (Entity.Data.Allocation != nullptr)
257   Вызывает VisitTupleElements([Entity](auto& In){ In.Apply(Entity.Data.Allocation, Entity.Data.ComponentOffset); }, this->Payload)
```

<a id="sym-1471977"></a>

## UE::MovieScene::TEntityBuilderImpl::Initialize::__anon93b4a77c0202

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 257 · function

```
UE::MovieScene::TEntityBuilderImpl::Initialize::__anon93b4a77c0202(auto& In)
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [Entity]
257 Вызывает In.Apply(Entity.Data.Allocation, Entity.Data.ComponentOffset)
```

<a id="sym-1471978"></a>

## UE::MovieScene::TEntityBuilderImpl::ReplaceEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 271 · function

```
void UE::MovieScene::TEntityBuilderImpl::ReplaceEntity(FEntityManager * EntityManager,FMovieSceneEntityID & InOutEntityID,FComponentMask NewType=FComponentMask ())
```

AST · строки 271–275

```
273 Объявляет — FMovieSceneEntityID NewEntityID = CreateEntity(EntityManager, NewType);
274 Вызывает EntityManager->ReplaceEntityID(InOutEntityID, NewEntityID)
```

<a id="sym-1471979"></a>

## UE::MovieScene::TEntityBuilderImpl::MutateExisting

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 286 · function

```
void UE::MovieScene::TEntityBuilderImpl::MutateExisting(FEntityManager * EntityManager,FMovieSceneEntityID EntityID,const FTypelessMutation & Base=FTypelessMutation ())
```

AST · строки 286–314

```
288 Объявляет — FComponentMask OldMask = EntityManager->GetEntityType(EntityID);
289 Объявляет — FComponentMask NewMask = Base.MutateType(OldMask);
291 Вызывает VisitTupleElements([&NewMask](auto& In){ In.AccumulateMask(NewMask); }, this->Payload)
293 Объявляет — FMutualComponentInitializers MutualInitializers;
294 Объявляет — FEntityAllocationWriteContext WriteContext(*EntityManager);
296 Объявляет — EMutuallyInclusiveComponentType MutualTypes = bAddMutualComponents ? EMutuallyInclusiveComponentType::All : EMutuallyInclusiveComponentType::Mandatory;
297 Вызывает EntityManager->GetComponents()->Factories.ComputeMutuallyInclusiveComponents(MutualTypes, NewMask, MutualInitializers)
299 Если (!NewMask.CompareSetBits(OldMask))
301   Вызывает EntityManager->ChangeEntityType(EntityID, NewMask)
304 Объявляет — FEntityInfo Entry = EntityManager->GetEntity(EntityID);
306 Если (Entry.Data.Allocation != nullptr)
308   Вызывает VisitTupleElements([Entry](auto& In){ In.Apply(Entry.Data.Allocation, Entry.Data.ComponentOffset); }, this->Payload)
312   Вызывает MutualInitializers.Execute(Entry.Data.AsRange(), WriteContext)
```

<a id="sym-1471980"></a>

## UE::MovieScene::TEntityBuilderImpl::MutateExisting::__anon93b4a77c0302

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 291 · function

```
UE::MovieScene::TEntityBuilderImpl::MutateExisting::__anon93b4a77c0302(auto& In)
```

Лямбда AST · строки 291–291

```
291 Захват лямбды — [&NewMask]
291 Вызывает In.AccumulateMask(NewMask)
```

<a id="sym-1471981"></a>

## UE::MovieScene::TEntityBuilderImpl::MutateExisting::__anon93b4a77c0402

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 308 · function

```
UE::MovieScene::TEntityBuilderImpl::MutateExisting::__anon93b4a77c0402(auto& In)
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [Entry]
308 Вызывает In.Apply(Entry.Data.Allocation, Entry.Data.ComponentOffset)
```

<a id="sym-1471982"></a>

## UE::MovieScene::TEntityBuilderImpl::CreateOrUpdate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 324 · function

```
void UE::MovieScene::TEntityBuilderImpl::CreateOrUpdate(FEntityManager * EntityManager,FMovieSceneEntityID & InOutEntityID,const FTypelessMutation & Base=FTypelessMutation ().RemoveAll ())
```

AST · строки 324–334

```
326 Если (InOutEntityID)
328   Вызывает MutateExisting(EntityManager, InOutEntityID, Base)
330 Иначе
332   Записывает в InOutEntityID значение CreateEntity(EntityManager, Base.AddMask)
```

<a id="sym-1471983"></a>

## UE::MovieScene::TEntityBuilderImpl::AddDefaulted

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 342 · prototype

```
TEntityBuilder<T...,FAdd> UE::MovieScene::TEntityBuilderImpl::AddDefaulted(FComponentTypeID ComponentType)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472015)

Комментарий исходника

```
Add the specified default-constructed component type to the entity

@param ComponentType  A valid component type or tag ID to add. Must be valid.
@return A new builder that includes the new component
```

<a id="sym-1471984"></a>

## UE::MovieScene::TEntityBuilderImpl::AddMany

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 350 · prototype

```
TEntityBuilder<T...,FAddMany> UE::MovieScene::TEntityBuilderImpl::AddMany(const FComponentMask & InComponentsToAdd)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472016)

Комментарий исходника

```
Add all the specified default-constructed component type to the entity

@param InComponentsToAdd  A (possibly empty) component mask that defines all the components to add
@return A new builder that includes the new component
```

<a id="sym-1471985"></a>

## UE::MovieScene::TEntityBuilderImpl::AddTag

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 358 · prototype

```
TEntityBuilder<T...,FAdd> UE::MovieScene::TEntityBuilderImpl::AddTag(FComponentTypeID TagType)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472017)

Комментарий исходника

```
Add the specified tag to the entity. Equivalent to AddDefaulted.

@param Tag  A valid component tag ID to add. Must be valid.
@return A new builder that includes the new component
```

<a id="sym-1471986"></a>

## UE::MovieScene::TEntityBuilderImpl::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 368 · prototype

```
TEntityBuilder<T...,TAdd<U>> UE::MovieScene::TEntityBuilderImpl::Add(TComponentTypeID<U> ComponentType,PayloadType && InPayload)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472018)

Комментарий исходника

```
Add a component to the entity with a specific value

@param ComponentType  The component type ID to add to the entity. Must be valid.
@param InPayload      User-specified data to forward into the component
@return A new builder that includes the new component and payload
```

<a id="sym-1471987"></a>

## UE::MovieScene::TEntityBuilderImpl::AddConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 379 · prototype

```
TEntityBuilder<T...,TAddConditional<U>> UE::MovieScene::TEntityBuilderImpl::AddConditional(TComponentTypeID<U> ComponentType,PayloadType && InPayload,bool bCondition)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472019)

Комментарий исходника

```
Conditionally add a component to the entity with a specific value

@param ComponentType  The component type ID to add to the entity. Must be valid if bCondition is true.
@param InPayload      User-specified data to forward into the component
@param bCondition     Condition specifying whether this component should be added or not
@return A new builder that includes the new component and payload
```

<a id="sym-1471988"></a>

## UE::MovieScene::TEntityBuilderImpl::AddDefaultedConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 388 · prototype

```
TEntityBuilder<T...,FAddConditional> UE::MovieScene::TEntityBuilderImpl::AddDefaultedConditional(FComponentTypeID ComponentType,bool bCondition)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472020)

Комментарий исходника

```
Add the specified default-constructed component to the entity if a condition is met

@param ComponentType  A valid component type ID to add. Must be valid.
@param bCondition     Condition specifying whether this tag should be added or not
@return A new builder that includes the new component
```

<a id="sym-1471989"></a>

## UE::MovieScene::TEntityBuilderImpl::AddTagConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 397 · prototype

```
TEntityBuilder<T...,FAddConditional> UE::MovieScene::TEntityBuilderImpl::AddTagConditional(FComponentTypeID TagType,bool bCondition)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472021)

Комментарий исходника

```
Add the specified tag to the entity. Equivalent to AddDefaulted.

@param Tag         A valid component tag ID to add. Must be valid.
@param bCondition  Condition specifying whether this tag should be added or not
@return A new builder that includes the new component
```

<a id="sym-1471990"></a>

## UE::MovieScene::TEntityBuilderImpl::Append

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 406 · prototype

```
TEntityBuilder<T...,U> UE::MovieScene::TEntityBuilderImpl::Append(U && InOther)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472022)

Комментарий исходника

```
Append another component type to this builder

@return A new builder that includes the new component
```

<a id="sym-1471991"></a>

## UE::MovieScene::TEntityBuilderImpl::AddMutualComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 412 · prototype

```
TEntityBuilder<T...> UE::MovieScene::TEntityBuilderImpl::AddMutualComponents()
```

[Разбор связанной реализации](symbols-1473.md#sym-1472023)

Комментарий исходника

```
Add any mutual components defined by the entity factory
```

<a id="sym-1471992"></a>

## UE::MovieScene::TEntityBuilderImpl::TEntityBuilderImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 416 · function

```
UE::MovieScene::TEntityBuilderImpl::TEntityBuilderImpl(T &&...InArgs,bool bInAddMutualComponents)
```

AST · строки 416–419

```
417 Инициализирует — : Payload(MoveTemp(InArgs)...) , bAddMutualComponents(bInAddMutualComponents)
419 Пустое тело функции.
```

<a id="sym-1471993"></a>

## UE::MovieScene::FAddMany::FAddMany

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 435 · function

```
UE::MovieScene::FAddMany::FAddMany(const FComponentMask & InBaseComponentMask)
```

AST · строки 435–437

```
436 Инициализирует — : BaseComponentMask(InBaseComponentMask)
437 Пустое тело функции.
```

<a id="sym-1471994"></a>

## UE::MovieScene::FAddMany::AccumulateMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 439 · function

```
void UE::MovieScene::FAddMany::AccumulateMask(FComponentMask & OutMask) const
```

Передаёт управление OutMask.CombineWithBitwiseOR с аргументами BaseComponentMask, EBitwiseOperatorFlags::MaxSize. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает OutMask.CombineWithBitwiseOR(BaseComponentMask, EBitwiseOperatorFlags::MaxSize)
```

<a id="sym-1471995"></a>

## UE::MovieScene::FAddMany::Apply

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 444 · function

```
void UE::MovieScene::FAddMany::Apply(FEntityAllocation * Allocation,int32 ComponentOffset)
```

AST · строки 444–446

```
445 Пустое тело функции.
```

<a id="sym-1471996"></a>

## UE::MovieScene::FAdd::FAdd

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 454 · function

```
UE::MovieScene::FAdd::FAdd(FComponentTypeID InComponentTypeID)
```

AST · строки 454–456

```
455 Инициализирует — : ComponentTypeID(InComponentTypeID)
456 Пустое тело функции.
```

<a id="sym-1471997"></a>

## UE::MovieScene::FAdd::AccumulateMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 458 · function

```
void UE::MovieScene::FAdd::AccumulateMask(FComponentMask & OutMask) const
```

Передаёт управление OutMask.Set с аргументами ComponentTypeID. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает OutMask.Set(ComponentTypeID)
```

<a id="sym-1471998"></a>

## UE::MovieScene::FAdd::Apply

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 463 · function

```
void UE::MovieScene::FAdd::Apply(FEntityAllocation * Allocation,int32 ComponentOffset)
```

AST · строки 463–465

```
464 Пустое тело функции.
```

<a id="sym-1471999"></a>

## UE::MovieScene::FAddConditional::FAddConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 474 · function

```
UE::MovieScene::FAddConditional::FAddConditional(FComponentTypeID InComponentTypeID,bool bInCondition)
```

AST · строки 474–477

```
475 Инициализирует — : ComponentTypeID(InComponentTypeID) , bCondition(bInCondition)
477 Пустое тело функции.
```

<a id="sym-1472000"></a>

## UE::MovieScene::FAddConditional::AccumulateMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 479 · function

```
void UE::MovieScene::FAddConditional::AccumulateMask(FComponentMask & OutMask) const
```

AST · строки 479–485

```
481 Если (bCondition)
483   Вызывает OutMask.Set(ComponentTypeID)
```


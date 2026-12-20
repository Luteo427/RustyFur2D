# Записи 1469001–1470000

[По модулям](README.md) · [Предыдущий том](symbols-1469.md) · [Следующий том](symbols-1471.md)

<a id="sym-1469001"></a>

## UE::MovieScene::TranslateRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 17 · function

```
TRange<FFrameTime> UE::MovieScene::TranslateRange(const TRange<FFrameTime> & InRange,FFrameTime Offset)
```

AST · строки 17–29

```
19 Объявляет — TRange<FFrameTime> Result = InRange;
20 Если (InRange.HasLowerBound())
22   Вызывает Result.SetLowerBoundValue(InRange.GetLowerBoundValue() + Offset)
24 Если (InRange.HasUpperBound())
26   Вызывает Result.SetUpperBoundValue(InRange.GetUpperBoundValue() + Offset)
28 Возвращает Result
```

<a id="sym-1469002"></a>

## UE::MovieScene::CorrectInsideOutRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 31 · function

```
void UE::MovieScene::CorrectInsideOutRange(TRange<FFrameTime> & InOutRange)
```

AST · строки 31–42

```
33 Если (InOutRange.HasUpperBound() && InOutRange.HasLowerBound())
35   Объявляет — FFrameTime LowerBoundValue = InOutRange.GetLowerBoundValue();
36   Если (LowerBoundValue > InOutRange.GetUpperBoundValue())
38     Вызывает InOutRange.SetLowerBoundValue(InOutRange.GetUpperBoundValue())
39     Вызывает InOutRange.SetUpperBoundValue(LowerBoundValue)
```

<a id="sym-1469003"></a>

## UE::MovieScene::FTransformTimeParams::HarvestBreadcrumbs

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 44 · function

```
FTransformTimeParams & UE::MovieScene::FTransformTimeParams::HarvestBreadcrumbs(FMovieSceneTransformBreadcrumbs & OutBreadcrumbs)
```

Границы Ctags · строки 44–49

```
46 Вызывает OutBreadcrumbs.Reset()
47 Записывает в Breadcrumbs значение &OutBreadcrumbs
48 Возвращает *this
```

<a id="sym-1469004"></a>

## UE::MovieScene::FTransformTimeParams::AppendBreadcrumbs

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 51 · function

```
FTransformTimeParams & UE::MovieScene::FTransformTimeParams::AppendBreadcrumbs(FMovieSceneTransformBreadcrumbs & OutBreadcrumbs)
```

Границы Ctags · строки 51–55

```
53 Записывает в Breadcrumbs значение &OutBreadcrumbs
54 Возвращает *this
```

<a id="sym-1469005"></a>

## UE::MovieScene::FTransformTimeParams::TrackCycleCounts

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 57 · function

```
FTransformTimeParams & UE::MovieScene::FTransformTimeParams::TrackCycleCounts(TOptional<int32> * OutCycleCounter)
```

Границы Ctags · строки 57–61

```
59 Записывает в CycleCount значение OutCycleCounter
60 Возвращает *this
```

<a id="sym-1469006"></a>

## UE::MovieScene::FTransformTimeParams::IgnoreClamps

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 63 · function

```
FTransformTimeParams & UE::MovieScene::FTransformTimeParams::IgnoreClamps()
```

Границы Ctags · строки 63–67

```
65 Записывает в bIgnoreClamps значение true
66 Возвращает *this
```

<a id="sym-1469007"></a>

## LexToString

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 71 · function

```
FString LexToString(const FMovieSceneSequenceTransform & InTransform)
```

AST · строки 71–91

```
73 Объявляет — TStringBuilder<256> Builder;
75 Вызывает Builder.Append(LexToString(InTransform.LinearTransform))
77 Объявляет — int32 NestedIndex = 0;
78 Перебор — for (const FMovieSceneNestedSequenceTransform& Nested : InTransform.NestedTransforms)
80   Если (Nested.IsIdentity())
82     Вызывает Builder.Appendf(TEXT(" [ %d = "), NestedIndex)
83     Вызывает Nested.ToString(Builder)
84     Вызывает Builder.Append(TEXT(" ]"))
87   Операция — ++NestedIndex
90 Возвращает Builder.ToString()
```

<a id="sym-1469008"></a>

## LexToString

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 93 · function

```
FString LexToString(const FMovieSceneWarpCounter & InCounter)
```

AST · строки 93–117

```
95 Если (InCounter.Num() == 0)
97   Возвращает FString("[]")
100 Объявляет — TStringBuilder<256> Builder;
102 Вызывает Builder.Append(TEXT("["))
103 Объявляет — int32 Index = 0;
104 Перебор — for (FFrameTime Breadcrumb : InCounter)
106   Если (Index > 0)
108     Вызывает Builder.Append(TEXT(","))
110   Вызывает Builder.Appendf(TEXT("%.3f"), Breadcrumb.AsDecimal())
111   Операция — ++Index
113 Вызывает Builder.Append(TEXT("]"))
115 Объявляет — FString OutString = Builder.ToString();
116 Возвращает OutString
```

<a id="sym-1469009"></a>

## operator *

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 119 · function

```
FFrameTime operator *(FFrameTime InTime,const FMovieSceneSequenceTransform & RHS)
```

AST · строки 119–135

```
121 Объявляет — const uint32 NestedTransformsSize = RHS.NestedTransforms.Num();
122 Если (NestedTransformsSize == 0)
124   Возвращает InTime * RHS.LinearTransform
126 Иначе
128   Объявляет — FFrameTime OutTime = InTime * RHS.LinearTransform;
129   Перебор — for (const FMovieSceneNestedSequenceTransform& NestedTransform : RHS.NestedTransforms)
131     Записывает в OutTime значение NestedTransform.TransformTime(OutTime)
133   Возвращает OutTime
```

<a id="sym-1469010"></a>

## FMovieSceneTransformBreadcrumbs::operator TArrayView<const FFrameTime>

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 137 · function

```
FMovieSceneTransformBreadcrumbs::operator TArrayView<const FFrameTime>() const
```

Границы Ctags · строки 137–140

```
139 Возвращает Breadcrumbs
```

<a id="sym-1469011"></a>

## FMovieSceneWarpCounter::FMovieSceneWarpCounter

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 143 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMovieSceneWarpCounter::FMovieSceneWarpCounter()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1469012"></a>

## FMovieSceneWarpCounter::FMovieSceneWarpCounter

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 144 · prototype

```
FMovieSceneWarpCounter::FMovieSceneWarpCounter(const FMovieSceneWarpCounter &)
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1469013"></a>

## FMovieSceneWarpCounter::operator =

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 145 · prototype

```
FMovieSceneWarpCounter & FMovieSceneWarpCounter::operator =(const FMovieSceneWarpCounter &)
```

Явное объявление · строки 145–145

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1469014"></a>

## FMovieSceneWarpCounter::FMovieSceneWarpCounter

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 146 · prototype

```
FMovieSceneWarpCounter::FMovieSceneWarpCounter(FMovieSceneWarpCounter &&)
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1469015"></a>

## FMovieSceneWarpCounter::operator =

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 147 · prototype

```
FMovieSceneWarpCounter & FMovieSceneWarpCounter::operator =(FMovieSceneWarpCounter &&)
```

Явное объявление · строки 147–147

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1469016"></a>

## FMovieSceneWarpCounter::~FMovieSceneWarpCounter

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 148 · prototype

```
FMovieSceneWarpCounter::~FMovieSceneWarpCounter()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1469017"></a>

## FMovieSceneNestedSequenceTransform::PostSerialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 151 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FMovieSceneNestedSequenceTransform::PostSerialize(const FArchive & Ar)
```

AST · строки 151–157

```
153 Если (Ar.IsLoading())
155   Вызывает TimeScale.MakeWeakUnsafe()
```

<a id="sym-1469018"></a>

## FMovieSceneNestedSequenceTransform::ToString

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 159 · function

```
void FMovieSceneNestedSequenceTransform::ToString(TStringBuilderBase<TCHAR> & OutBuilder) const
```

AST · строки 159–215

```
161 Выбор ветви — switch (TimeScale.GetType())
163   Ветка EMovieSceneTimeWarpType::FixedPlayRate
164     Вызывает OutBuilder.Append(LexToString(FMovieSceneTimeTransform(Offset, TimeScale.AsFixedPlayRateFloat())))
165     Завершает вызов без значения
167   Ветка EMovieSceneTimeWarpType::FixedTime
169     Объявляет — FMovieSceneTimeWarpFixedFrame Value = TimeScale.AsFixedTime();
170     Вызывает OutBuilder.Appendf(TEXT("Fixed Frame: %s"), *LexToString(FFrameTime(Value.FrameNumber) + Offset))
172     Выходит из ближайшего цикла или switch — break;
173   Ветка EMovieSceneTimeWarpType::FrameRate
175     Объявляет — FFrameRate FrameRate = TimeScale.AsFrameRate().GetFrameRate();
176     Вызывает OutBuilder.Appendf(TEXT("Frame Rate: [%i/%i]"), FrameRate.Numerator, FrameRate.Denominator)
178     Выходит из ближайшего цикла или switch — break;
179   Ветка EMovieSceneTimeWarpType::Loop
181     Объявляет — FMovieSceneTimeWarpLoop Value = TimeScale.AsLoop();
182     Вызывает OutBuilder.Appendf(TEXT("Loop [%s:%s)"), *LexToString(-Offset), *LexToString(-Offset+Value.Duration))
184     Выходит из ближайшего цикла или switch — break;
185   Ветка EMovieSceneTimeWarpType::Clamp
187     Объявляет — FMovieSceneTimeWarpClamp Value = TimeScale.AsClamp();
188     Вызывает OutBuilder.Appendf(TEXT("Clamp [%s:%s)"), *LexToString(-Offset), *LexToString(-Offset+Value.Max))
190     Выходит из ближайшего цикла или switch — break;
191   Ветка EMovieSceneTimeWarpType::LoopFloat
193     Объявляет — FMovieSceneTimeWarpLoopFloat Value = TimeScale.AsLoopFloat();
194     Вызывает OutBuilder.Appendf(TEXT("Loop [%s:%s)"), *LexToString(-Offset), *LexToString(-Offset+FFrameTime::FromDecimal(Value.Duration)))
196     Выходит из ближайшего цикла или switch — break;
197   Ветка EMovieSceneTimeWarpType::ClampFloat
199     Объявляет — FMovieSceneTimeWarpClampFloat Value = TimeScale.AsClampFloat();
200     Вызывает OutBuilder.Appendf(TEXT("Clamp [%s:%s)"), *LexToString(-Offset), *LexToString(-Offset+FFrameTime::FromDecimal(Value.Max)))
202     Выходит из ближайшего цикла или switch — break;
203   Ветка EMovieSceneTimeWarpType::Custom
204     Если (UMovieSceneTimeWarpGetter* Custom = TimeScale.AsCustom())
206       Вызывает OutBuilder.Append(Custom->GetName())
208     Выходит из ближайшего цикла или switch — break;
211 Если (Offset != 0)
213   Вызывает OutBuilder.Appendf(TEXT(" + %s"), *LexToString(Offset))
```

<a id="sym-1469019"></a>

## FMovieSceneNestedSequenceTransform::TransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 217 · function

```
FFrameTime FMovieSceneNestedSequenceTransform::TransformTime(FFrameTime InTime) const
```

AST · строки 217–251

```
219 Выбор ветви — switch (TimeScale.GetType())
221   Ветка EMovieSceneTimeWarpType::FixedPlayRate
222     Возвращает InTime * FMovieSceneTimeTransform(Offset, TimeScale.AsFixedPlayRateFloat())
224   Ветка EMovieSceneTimeWarpType::FixedTime
225     Возвращает TimeScale.AsFixedTime().FrameNumber + Offset
227   Ветка EMovieSceneTimeWarpType::FrameRate
228     Возвращает ConvertFrameTime(InTime + Offset, TimeScale.AsFrameRate().GetFrameRate(), FFrameRate(1, 1))
230   Ветка EMovieSceneTimeWarpType::Loop
231     Возвращает TimeScale.AsLoop().LoopTime(InTime + Offset) - Offset
233   Ветка EMovieSceneTimeWarpType::Clamp
234     Возвращает TimeScale.AsClamp().Clamp(InTime + Offset) - Offset
236   Ветка EMovieSceneTimeWarpType::LoopFloat
237     Возвращает TimeScale.AsLoopFloat().LoopTime(InTime + Offset) - Offset
239   Ветка EMovieSceneTimeWarpType::ClampFloat
240     Возвращает TimeScale.AsClampFloat().Clamp(InTime + Offset) - Offset
242   Ветка EMovieSceneTimeWarpType::Custom
243     Если (UMovieSceneTimeWarpGetter* Custom = TimeScale.AsCustom())
245       Возвращает Custom->RemapTime(InTime + Offset)
247     Выходит из ближайшего цикла или switch — break;
250 Возвращает InTime
```

<a id="sym-1469020"></a>

## FMovieSceneNestedSequenceTransform::TransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 253 · function

```
FFrameTime FMovieSceneNestedSequenceTransform::TransformTime(FFrameTime InTime,const UE::MovieScene::FTransformTimeParams & Params) const
```

AST · строки 253–303

```
255 Выбор ветви — switch (TimeScale.GetType())
257   Ветка EMovieSceneTimeWarpType::FixedPlayRate
258     Возвращает InTime * FMovieSceneTimeTransform(Offset, TimeScale.AsFixedPlayRateFloat())
260   Ветка EMovieSceneTimeWarpType::FixedTime
261     Возвращает TimeScale.AsFixedTime().FrameNumber + Offset
263   Ветка EMovieSceneTimeWarpType::FrameRate
264     Возвращает ConvertFrameTime(InTime + Offset, TimeScale.AsFrameRate().GetFrameRate(), FFrameRate(1, 1))
266   Ветка EMovieSceneTimeWarpType::Loop
267     Если (Params.CycleCount)
269       Записывает в *Params.CycleCount значение 0
270       Возвращает TimeScale.AsLoop().LoopTime(InTime + Offset, Params.CycleCount->GetValue()) - Offset
272     Иначе
274       Возвращает TimeScale.AsLoop().LoopTime(InTime + Offset) - Offset
277   Ветка EMovieSceneTimeWarpType::Clamp
278     Если (Params.bIgnoreClamps)
280       Выходит из ближайшего цикла или switch — break;
282     Возвращает TimeScale.AsClamp().Clamp(InTime + Offset) - Offset
284   Ветка EMovieSceneTimeWarpType::LoopFloat
285     Возвращает TimeScale.AsLoopFloat().LoopTime(InTime + Offset) - Offset
287   Ветка EMovieSceneTimeWarpType::ClampFloat
288     Если (Params.bIgnoreClamps)
290       Выходит из ближайшего цикла или switch — break;
292     Возвращает TimeScale.AsClampFloat().Clamp(InTime + Offset) - Offset
294   Ветка EMovieSceneTimeWarpType::Custom
295     Если (UMovieSceneTimeWarpGetter* Custom = TimeScale.AsCustom())
297       Возвращает Custom->RemapTime(InTime + Offset)
299     Выходит из ближайшего цикла или switch — break;
302 Возвращает InTime
```

<a id="sym-1469021"></a>

## FMovieSceneNestedSequenceTransform::ComputeTraversedHull

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 305 · function

```
TRange<FFrameTime> FMovieSceneNestedSequenceTransform::ComputeTraversedHull(const TRange<FFrameTime> & InRange) const
```

AST · строки 305–379

```
307 Объявляет — using namespace UE::MovieScene;
309 Объявляет — EMovieSceneTimeWarpType Type = TimeScale.GetType();
310 Если (Type == EMovieSceneTimeWarpType::FixedPlayRate)
312   Объявляет — FMovieSceneTimeTransform LinearTransform(Offset, TimeScale.AsFixedPlayRate());
314   Объявляет — TRange<FFrameTime> Result = InRange * LinearTransform;
315   Вызывает CorrectInsideOutRange(Result)
316   Возвращает Result
318 Иначе
318   Если (Type == EMovieSceneTimeWarpType::FixedTime)
320     Объявляет — FFrameTime FixedFrame = Offset + TimeScale.AsFixedTime().FrameNumber;
321     Возвращает TRange<FFrameTime>::Inclusive(FixedFrame, FixedFrame)
323   Иначе
323     Если (Type == EMovieSceneTimeWarpType::FrameRate)
325       Объявляет — FFrameRate Rate = TimeScale.AsFrameRate().GetFrameRate();
327       Объявляет — TRange<FFrameTime> Result = InRange;
328       Если (Result.HasLowerBound())
330         Вызывает Result.SetLowerBoundValue(ConvertFrameTime(Result.GetLowerBoundValue() + Offset, Rate, FFrameRate(1, 1)))
332       Если (Result.HasUpperBound())
334         Вызывает Result.SetUpperBoundValue(ConvertFrameTime(Result.GetUpperBoundValue() + Offset, Rate, FFrameRate(1, 1)))
336       Возвращает Result
340 Объявляет — TRange<FFrameTime> OffsetRange = TranslateRange(InRange, Offset);
342 Выбор ветви — switch (Type)
345   Ветка EMovieSceneTimeWarpType::Loop
347     Записывает в OffsetRange значение TimeScale.AsLoop().ComputeTraversedHull(OffsetRange)
348     Выходит из ближайшего цикла или switch — break;
351   Ветка EMovieSceneTimeWarpType::Clamp
353     Записывает в OffsetRange значение TimeScale.AsClamp().ComputeTraversedHull(OffsetRange)
354     Выходит из ближайшего цикла или switch — break;
357   Ветка EMovieSceneTimeWarpType::LoopFloat
359     Записывает в OffsetRange значение TimeScale.AsLoopFloat().ComputeTraversedHull(OffsetRange)
360     Выходит из ближайшего цикла или switch — break;
363   Ветка EMovieSceneTimeWarpType::ClampFloat
365     Записывает в OffsetRange значение TimeScale.AsClampFloat().ComputeTraversedHull(OffsetRange)
366     Выходит из ближайшего цикла или switch — break;
369   Ветка EMovieSceneTimeWarpType::Custom
370     Если (UMovieSceneTimeWarpGetter* Custom = TimeScale.AsCustom())
372       Записывает в OffsetRange значение Custom->ComputeTraversedHull(OffsetRange)
374     Возвращает OffsetRange
377 Записывает в OffsetRange значение TranslateRange(OffsetRange, -Offset)
378 Возвращает OffsetRange
```

<a id="sym-1469022"></a>

## FMovieSceneNestedSequenceTransform::ExtractBoundariesWithinRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 381 · function

```
bool FMovieSceneNestedSequenceTransform::ExtractBoundariesWithinRange(const TRange<FFrameTime> & Range,const TFunctionRef<bool (FFrameTime)> & InVisitor) const
```

AST · строки 381–405

```
383 Объявляет — EMovieSceneTimeWarpType WarpType = TimeScale.GetType();
385 Объявляет — auto VisitorOffsetWrapper = [this, Range, InVisitor](FFrameTime Time) { // Factor the loop offset Time -= this->Offset; if (Range.Contains(Time)) { return InVisitor(Time); } return true; };
396 Выбор ветви — switch (WarpType)
398   Ветка EMovieSceneTimeWarpType::Loop
399     Возвращает TimeScale.AsLoop().ExtractBoundariesWithinRange(Range, VisitorOffsetWrapper)
400   Ветка EMovieSceneTimeWarpType::LoopFloat
401     Возвращает TimeScale.AsLoopFloat().ExtractBoundariesWithinRange(Range, VisitorOffsetWrapper)
402   Ветка default
403     Возвращает false
```

<a id="sym-1469023"></a>

## FMovieSceneNestedSequenceTransform::ExtractBoundariesWithinRange::__anon6188337a0102

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 386 · function

```
FMovieSceneNestedSequenceTransform::ExtractBoundariesWithinRange::__anon6188337a0102(FFrameTime Time)
```

Лямбда AST · строки 386–394

```
385 Захват лямбды — [this, Range, InVisitor]
388 Обновляет Time операцией -= с this->Offset
389 Если (Range.Contains(Time))
391   Возвращает InVisitor(Time)
393 Возвращает true
```

<a id="sym-1469024"></a>

## FMovieSceneNestedSequenceTransform::SupportsBoundaries

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 407 · function

```
bool FMovieSceneNestedSequenceTransform::SupportsBoundaries() const
```

AST · строки 407–418

```
409 Выбор ветви — switch (TimeScale.GetType())
411   Ветка EMovieSceneTimeWarpType::Loop
412   Ветка EMovieSceneTimeWarpType::LoopFloat
413     Возвращает true
415   Ветка default
416     Возвращает false
```

<a id="sym-1469025"></a>

## FMovieSceneNestedSequenceTransform::GetWarpDomain

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 420 · function

```
TOptional<UE::MovieScene::ETimeWarpChannelDomain> FMovieSceneNestedSequenceTransform::GetWarpDomain() const
```

AST · строки 420–432

```
422 Объявляет — UMovieSceneTimeWarpGetter* Getter = TimeScale.GetType() == EMovieSceneTimeWarpType::Custom ? TimeScale.AsCustom() : nullptr;
426 Если (Getter)
428   Возвращает Getter->GetDomain()
431 Возвращает TOptional<UE::MovieScene::ETimeWarpChannelDomain>()
```

<a id="sym-1469026"></a>

## FMovieSceneNestedSequenceTransform::Inverse

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 434 · function

```
FMovieSceneInverseNestedSequenceTransform FMovieSceneNestedSequenceTransform::Inverse() const
```

AST · строки 434–451

```
436 Если (TimeScale.GetType() == EMovieSceneTimeWarpType::FixedPlayRate)
438   Объявляет — const double PlayRate = TimeScale.AsFixedPlayRate();
439   Вызывает checkf(!FMath::IsNearlyZero(PlayRate), TEXT("Play rate cannot be zero! This should be expressed as a nullptr TimeScale with FLAG_Zero."))
441   Объявляет — FMovieSceneInverseNestedSequenceTransform InverseTransform;
442   Записывает в InverseTransform.Offset значение -Offset / PlayRate
443   Записывает в InverseTransform.TimeScale значение 1.0 / PlayRate
444   Возвращает InverseTransform
447 Объявляет — FMovieSceneInverseNestedSequenceTransform InverseTransform;
448 Записывает в InverseTransform.Offset значение Offset
449 Записывает в InverseTransform.TimeScale значение TimeScale
450 Возвращает InverseTransform
```

<a id="sym-1469027"></a>

## FMovieSceneInverseNestedSequenceTransform::AsLinear

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 453 · function

```
FMovieSceneTimeTransform FMovieSceneInverseNestedSequenceTransform::AsLinear() const
```

AST · строки 453–458

```
455 Объявляет — const float PlayRate = TimeScale.AsFixedPlayRateFloat();
456 Вызывает checkf(!FMath::IsNearlyZero(PlayRate), TEXT("Play rate cannot be zero! This should be expressed as a nullptr TimeScale with FLAG_Zero."))
457 Возвращает FMovieSceneTimeTransform(Offset, TimeScale.AsFixedPlayRateFloat())
```

<a id="sym-1469028"></a>

## FMovieSceneInverseNestedSequenceTransform::TransformTimeWithinRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 460 · function

```
bool FMovieSceneInverseNestedSequenceTransform::TransformTimeWithinRange(FFrameTime InTime,const TFunctionRef<bool (FFrameTime)> & InVisitor,FFrameTime RangeStart,FFrameTime RangeEnd) const
```

AST · строки 460–538

```
462 Объявляет — auto OffsetVisitor = [this, &InVisitor](FFrameTime VisitTime) { return InVisitor(VisitTime - this->Offset); };
467 Объявляет — FFrameTime TransformedTime;
468 Выбор ветви — switch (TimeScale.GetType())
470   Ветка EMovieSceneTimeWarpType::FixedPlayRate
471     Записывает в TransformedTime значение InTime * AsLinear()
472     Выходит из ближайшего цикла или switch — break;
474   Ветка EMovieSceneTimeWarpType::FixedTime
475     Записывает в TransformedTime значение TimeScale.AsFixedTime().FrameNumber + Offset
476     Выходит из ближайшего цикла или switch — break;
478   Ветка EMovieSceneTimeWarpType::FrameRate
479     Записывает в TransformedTime значение ConvertFrameTime(InTime + Offset, FFrameRate(1, 1), TimeScale.AsFrameRate().GetFrameRate())
480     Выходит из ближайшего цикла или switch — break;
482   Ветка EMovieSceneTimeWarpType::Loop
483     Если (RangeStart.FrameNumber.Value != MIN_int32)
485       Обновляет RangeStart операцией += с Offset
487     Если (RangeEnd.FrameNumber.Value != MAX_int32)
489       Обновляет RangeEnd операцией += с Offset
492     Возвращает TimeScale.AsLoop().InverseRemapTimeWithinRange(InTime + Offset, RangeStart, RangeEnd, OffsetVisitor)
494   Ветка EMovieSceneTimeWarpType::Clamp
495     Если (InTime < -Offset || InTime > TimeScale.AsClamp().Max - Offset)
497       Возвращает true
500     Записывает в TransformedTime значение InTime
501     Выходит из ближайшего цикла или switch — break;
503   Ветка EMovieSceneTimeWarpType::LoopFloat
504     Если (RangeStart.FrameNumber.Value != MIN_int32)
506       Обновляет RangeStart операцией += с Offset
508     Если (RangeEnd.FrameNumber.Value != MAX_int32)
510       Обновляет RangeEnd операцией += с Offset
513     Возвращает TimeScale.AsLoopFloat().InverseRemapTimeWithinRange(InTime + Offset, RangeStart, RangeEnd, OffsetVisitor)
515   Ветка EMovieSceneTimeWarpType::ClampFloat
516     Если (InTime < -Offset || InTime > FFrameTime::FromDecimal(TimeScale.AsClampFloat().Max) - Offset)
518       Возвращает true
521     Записывает в TransformedTime значение InTime
522     Выходит из ближайшего цикла или switch — break;
524   Ветка EMovieSceneTimeWarpType::Custom
525     Если (UMovieSceneTimeWarpGetter* Custom = TimeScale.AsCustom())
527       Возвращает Custom->InverseRemapTimeWithinRange(InTime, RangeStart, RangeEnd, OffsetVisitor)
529     Возвращает true
532 Если (TransformedTime >= RangeStart && TransformedTime <= RangeEnd)
534   Возвращает InVisitor(TransformedTime)
537 Возвращает true
```

<a id="sym-1469029"></a>

## FMovieSceneInverseNestedSequenceTransform::TransformTimeWithinRange::__anon6188337a0202

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 463 · function

```
FMovieSceneInverseNestedSequenceTransform::TransformTimeWithinRange::__anon6188337a0202(FFrameTime VisitTime)
```

Лямбда AST · строки 463–465

```
462 Захват лямбды — [this, &InVisitor]
464 Возвращает InVisitor(VisitTime - this->Offset)
```

<a id="sym-1469030"></a>

## FMovieSceneInverseNestedSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 540 · function

```
TOptional<FFrameTime> FMovieSceneInverseNestedSequenceTransform::TryTransformTime(FFrameTime InTime,FFrameTime Breadcrumb) const
```

AST · строки 540–543

```
542 Возвращает TryTransformTime(InTime, Breadcrumb, UE::MovieScene::FInverseTransformTimeParams())
```

<a id="sym-1469031"></a>

## FMovieSceneInverseNestedSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 545 · function

```
TOptional<FFrameTime> FMovieSceneInverseNestedSequenceTransform::TryTransformTime(FFrameTime InTime,FFrameTime Breadcrumb,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

AST · строки 545–611

```
547 Объявляет — using namespace UE::MovieScene;
549 Выбор ветви — switch (TimeScale.GetType())
551   Ветка EMovieSceneTimeWarpType::FixedPlayRate
552     Возвращает InTime * FMovieSceneTimeTransform(Offset, TimeScale.AsFixedPlayRateFloat())
554   Ветка EMovieSceneTimeWarpType::FixedTime
555     Если (InTime == TimeScale.AsFixedTime().FrameNumber + Offset)
557       Возвращает InTime
559     Выходит из ближайшего цикла или switch — break;
561   Ветка EMovieSceneTimeWarpType::FrameRate
562     Возвращает ConvertFrameTime(InTime, FFrameRate(1, 1), TimeScale.AsFrameRate().GetFrameRate()) - Offset
564   Ветка EMovieSceneTimeWarpType::Loop
566     Объявляет — TOptional<FFrameTime> Result = TimeScale.AsLoop().InverseRemapTimeCycled(InTime + Offset, Breadcrumb + Offset, Params);
567     Если (Result)
569       Возвращает Result.GetValue() - Offset
572     Выходит из ближайшего цикла или switch — break;
574   Ветка EMovieSceneTimeWarpType::Clamp
575     Если (EnumHasAnyFlags(Params.Flags, EInverseEvaluateFlags::IgnoreClamps) || ( InTime >= -Offset && InTime <= TimeScale.AsClamp().Max - Offset) )
577       Возвращает InTime
579     Выходит из ближайшего цикла или switch — break;
581   Ветка EMovieSceneTimeWarpType::LoopFloat
583     Объявляет — TOptional<FFrameTime> Result = TimeScale.AsLoopFloat().InverseRemapTimeCycled(InTime + Offset, Breadcrumb + Offset, Params);
584     Если (Result)
586       Возвращает Result.GetValue() - Offset
589     Выходит из ближайшего цикла или switch — break;
591   Ветка EMovieSceneTimeWarpType::ClampFloat
592     Если (EnumHasAnyFlags(Params.Flags, EInverseEvaluateFlags::IgnoreClamps) || ( InTime >= -Offset && InTime <= FFrameTime::FromDecimal(TimeScale.AsClampFloat().Max) - Offset) )
594       Возвращает InTime
596     Выходит из ближайшего цикла или switch — break;
598   Ветка EMovieSceneTimeWarpType::Custom
599     Если (UMovieSceneTimeWarpGetter* Custom = TimeScale.AsCustom())
601       Объявляет — TOptional<FFrameTime> Result = Custom->InverseRemapTimeCycled(InTime, Breadcrumb, Params);
602       Если (Result)
604         Возвращает Result.GetValue() - Offset
607     Выходит из ближайшего цикла или switch — break;
610 Возвращает TOptional<FFrameTime>()
```

<a id="sym-1469032"></a>

## FMovieSceneInverseSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 613 · function

```
TOptional<FFrameTime> FMovieSceneInverseSequenceTransform::TryTransformTime(FFrameTime InTime) const
```

AST · строки 613–616

```
615 Возвращает TryTransformTime(InTime, UE::MovieScene::FInverseTransformTimeParams())
```

<a id="sym-1469033"></a>

## FMovieSceneInverseSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 618 · function

```
TOptional<FFrameTime> FMovieSceneInverseSequenceTransform::TryTransformTime(FFrameTime InTime,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

AST · строки 618–635

```
620 Объявляет — FFrameTime OutTime = InTime;
622 Перебор — for (const FMovieSceneInverseNestedSequenceTransform& NestedTransform : NestedTransforms)
624   Объявляет — FFrameTime Breadcrumb;
626   Объявляет — TOptional<FFrameTime> NewTime = NestedTransform.TryTransformTime(OutTime, Breadcrumb, Params);
627   Если (!NewTime)
629     Возвращает TOptional<FFrameTime>()
631   Записывает в OutTime значение NewTime.GetValue()
634 Возвращает OutTime * LinearTransform
```

<a id="sym-1469034"></a>

## FMovieSceneInverseSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 639 · function

```
TOptional<FFrameTime> FMovieSceneInverseSequenceTransform::TryTransformTime(FFrameTime InTime,const FMovieSceneTransformBreadcrumbs & InBreadcrumbs) const
```

AST · строки 639–642

```
641 Возвращает TryTransformTime(InTime, InBreadcrumbs, UE::MovieScene::FInverseTransformTimeParams())
```

<a id="sym-1469035"></a>

## FMovieSceneInverseSequenceTransform::TryTransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 644 · function

```
TOptional<FFrameTime> FMovieSceneInverseSequenceTransform::TryTransformTime(FFrameTime InTime,const FMovieSceneTransformBreadcrumbs & InBreadcrumbs,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

AST · строки 644–668

```
646 Объявляет — FFrameTime OutTime = InTime;
648 Объявляет — int32 BreadcrumbIndex = InBreadcrumbs.Num() - 1;
649 Перебор — for (const FMovieSceneInverseNestedSequenceTransform& NestedTransform : NestedTransforms)
651   Объявляет — FFrameTime Breadcrumb;
653   Объявляет — const bool bShouldHaveBreadcrumb = (InBreadcrumbs.GetMode() == EMovieSceneBreadcrumbMode::Dense || NestedTransform.NeedsBreadcrumb());
654   Если (bShouldHaveBreadcrumb && InBreadcrumbs.IsValidIndex(BreadcrumbIndex))
656     Записывает в Breadcrumb значение InBreadcrumbs[BreadcrumbIndex--]
659   Объявляет — TOptional<FFrameTime> NewTime = NestedTransform.TryTransformTime(OutTime, Breadcrumb, Params);
660   Если (!NewTime)
662     Возвращает TOptional<FFrameTime>()
664   Записывает в OutTime значение NewTime.GetValue()
667 Возвращает OutTime * LinearTransform
```

<a id="sym-1469036"></a>

## FMovieSceneInverseSequenceTransform::RecursiveTransformTimeWithinRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 670 · function

```
bool FMovieSceneInverseSequenceTransform::RecursiveTransformTimeWithinRange(int32 NestingIndex,FFrameTime InTime,const TFunctionRef<bool (FFrameTime)> & FinalVisitor,TArrayView<const FFrameTime> StartBreadcrumbs,TArrayView<const FFrameTime> EndBreadcrumbs) const
```

AST · строки 670–708

```
672 Цикл — for ( ; NestingIndex < NestedTransforms.Num(); ++NestingIndex)
674   Объявляет — const FMovieSceneInverseNestedSequenceTransform& NestedTransform = NestedTransforms[NestingIndex];
677   Если (NestedTransform.IsLinear())
679     Записывает в InTime значение InTime * NestedTransform.AsLinear()
683   Иначе
683     Если (ensureMsgf(StartBreadcrumbs.Num() > 0 && EndBreadcrumbs.Num() > 0, TEXT("Breadcrumb count mismatch in inverse transform computation")))
686       Объявляет — auto TransformNext = [this, FinalVisitor, NestingIndex, StartBreadcrumbs, EndBreadcrumbs](FFrameTime NextTime) { return this->RecursiveTransformTimeWithinRange( NestingIndex+1, NextTime, FinalVisitor, StartBreadcrumbs.LeftChop(1), EndBreadcrumbs.LeftChop(1) ); };
698       Возвращает NestedTransform.TransformTimeWithinRange( InTime, TransformNext, StartBreadcrumbs.Last(), EndBreadcrumbs.Last() )
707 Возвращает FinalVisitor(InTime * LinearTransform)
```

<a id="sym-1469037"></a>

## FMovieSceneInverseSequenceTransform::RecursiveTransformTimeWithinRange::__anon6188337a0302

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 687 · function

```
FMovieSceneInverseSequenceTransform::RecursiveTransformTimeWithinRange::__anon6188337a0302(FFrameTime NextTime)
```

Лямбда AST · строки 687–695

```
686 Захват лямбды — [this, FinalVisitor, NestingIndex, StartBreadcrumbs, EndBreadcrumbs]
688 Возвращает this->RecursiveTransformTimeWithinRange( NestingIndex+1, NextTime, FinalVisitor, StartBreadcrumbs.LeftChop(1), EndBreadcrumbs.LeftChop(1) )
```

<a id="sym-1469038"></a>

## FMovieSceneInverseSequenceTransform::TransformFiniteRangeWithinRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 710 · function

```
bool FMovieSceneInverseSequenceTransform::TransformFiniteRangeWithinRange(const TRange<FFrameTime> & InRange,TFunctionRef<bool (TRange<FFrameTime>)> InVisitor,const FMovieSceneTransformBreadcrumbs & StartBreadcrumbs,const FMovieSceneTransformBreadcrumbs & EndBreadcrumbs) const
```

AST · строки 710–827

```
712 Вызывает check(!InRange.GetLowerBound().IsOpen() && !InRange.GetUpperBound().IsOpen())
714 Если (NestedTransforms.Num() == 0)
717   Возвращает InVisitor(InRange * LinearTransform)
720 Объявляет — TArray<FFrameTime> LowerBounds, UpperBounds;
723 Объявляет — auto VisitLower = [&LowerBounds](FFrameTime InFrameTime) { LowerBounds.Add(InFrameTime); return true; };
728 Вызывает TransformTimeWithinRange(InRange.GetLowerBoundValue(), VisitLower, StartBreadcrumbs, EndBreadcrumbs)
731 Объявляет — auto VisitUpper = [&UpperBounds](FFrameTime InFrameTime) { UpperBounds.Add(InFrameTime); return true; };
736 Вызывает TransformTimeWithinRange(InRange.GetUpperBoundValue(), VisitUpper, StartBreadcrumbs, EndBreadcrumbs)
738 Вызывает Algo::Sort(LowerBounds)
739 Вызывает Algo::Sort(UpperBounds)
741 Объявляет — int32 LwrIndex = 0, UprIndex = 0;
744 Цикл с условием — while (UprIndex < UpperBounds.Num())
746   Если (LwrIndex < LowerBounds.Num() && UpperBounds[UprIndex] >= LowerBounds[LwrIndex])
748     Выходит из ближайшего цикла или switch — break;
752   Объявляет — TRange<FFrameTime> Result = InRange;
753   Если (UprIndex < UpperBounds.Num() - 1)
755     Объявляет — TRangeBound<FFrameTime> NewLower = Result.GetUpperBound();
756     Вызывает NewLower.SetValue(UpperBounds[UprIndex + 1])
757     Вызывает Result.SetLowerBound(TRangeBound<FFrameTime>::FlipInclusion(NewLower))
759   Иначе
761     Вызывает Result.SetLowerBound(TRangeBound<FFrameTime>::Open())
764   Вызывает Result.SetUpperBoundValue(UpperBounds[UprIndex])
765   Если (!InVisitor(Result))
767     Возвращает false
770   Операция — ++UprIndex
774 Цикл с условием — while (LwrIndex < LowerBounds.Num() && UprIndex < UpperBounds.Num())
776   Объявляет — FFrameTime LowerBound = LowerBounds[LwrIndex];
778   Объявляет — TRange<FFrameTime> Result = InRange;
779   Вызывает Result.SetLowerBoundValue(LowerBound)
782   Цикл с условием — while (UprIndex < UpperBounds.Num() && UpperBounds[UprIndex] <= LowerBound)
784     Операция — ++UprIndex
787   Если (UprIndex < UpperBounds.Num())
789     Вызывает Result.SetUpperBoundValue(UpperBounds[UprIndex])
790     Если (!Result.IsEmpty() && !InVisitor(Result))
792       Возвращает false
796   Операция — ++LwrIndex
797   Операция — ++UprIndex
802 Цикл с условием — while (LwrIndex < LowerBounds.Num())
805   Объявляет — TRange<FFrameTime> Result = InRange;
806   Вызывает Result.SetLowerBoundValue(LowerBounds[LwrIndex])
807   Если (LwrIndex < LowerBounds.Num()-1)
809     Объявляет — TRangeBound<FFrameTime> NewUpper = Result.GetLowerBound();
810     Вызывает NewUpper.SetValue(LowerBounds[LwrIndex + 1])
811     Вызывает Result.SetUpperBound(TRangeBound<FFrameTime>::FlipInclusion(NewUpper))
813   Иначе
815     Вызывает Result.SetUpperBound(TRangeBound<FFrameTime>::Open())
818   Если (!Result.IsEmpty() && !InVisitor(Result))
820     Возвращает false
823   Операция — ++LwrIndex
826 Возвращает true
```

<a id="sym-1469039"></a>

## FMovieSceneInverseSequenceTransform::TransformFiniteRangeWithinRange::__anon6188337a0402

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 724 · function

```
FMovieSceneInverseSequenceTransform::TransformFiniteRangeWithinRange::__anon6188337a0402(FFrameTime InFrameTime)
```

Лямбда AST · строки 724–727

```
723 Захват лямбды — [&LowerBounds]
725 Вызывает LowerBounds.Add(InFrameTime)
726 Возвращает true
```

<a id="sym-1469040"></a>

## FMovieSceneInverseSequenceTransform::TransformFiniteRangeWithinRange::__anon6188337a0502

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 732 · function

```
FMovieSceneInverseSequenceTransform::TransformFiniteRangeWithinRange::__anon6188337a0502(FFrameTime InFrameTime)
```

Лямбда AST · строки 732–735

```
731 Захват лямбды — [&UpperBounds]
733 Вызывает UpperBounds.Add(InFrameTime)
734 Возвращает true
```

<a id="sym-1469041"></a>

## FMovieSceneInverseSequenceTransform::TransformTimeWithinRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 829 · function

```
bool FMovieSceneInverseSequenceTransform::TransformTimeWithinRange(FFrameTime InTime,const TFunctionRef<bool (FFrameTime)> & InVisitor,const FMovieSceneTransformBreadcrumbs & StartBreadcrumbs,const FMovieSceneTransformBreadcrumbs & EndBreadcrumbs) const
```

Возвращает результат RecursiveTransformTimeWithinRange с аргументами 0, InTime, InVisitor, StartBreadcrumbs, EndBreadcrumbs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–832

```
831 Возвращает RecursiveTransformTimeWithinRange(0, InTime, InVisitor, StartBreadcrumbs, EndBreadcrumbs)
```

<a id="sym-1469042"></a>

## FMovieSceneInverseSequenceTransform::AsLegacyLinearTimeTransform

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 834 · function

```
FMovieSceneTimeTransform FMovieSceneInverseSequenceTransform::AsLegacyLinearTimeTransform() const
```

AST · строки 834–846

```
836 Объявляет — FMovieSceneTimeTransform Result;
837 Перебор — for (const FMovieSceneInverseNestedSequenceTransform& Nested : NestedTransforms)
839   Если (Nested.IsLinear())
841     Записывает в Result значение Result * Nested.AsLinear()
845 Возвращает LinearTransform * Result
```

<a id="sym-1469043"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 849 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform()
```

Явное объявление · строки 849–849

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1469044"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 850 · prototype

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform(const FMovieSceneNestedSequenceTransform &)
```

Явное объявление · строки 850–850

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1469045"></a>

## FMovieSceneNestedSequenceTransform::operator =

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 851 · prototype

```
FMovieSceneNestedSequenceTransform & FMovieSceneNestedSequenceTransform::operator =(const FMovieSceneNestedSequenceTransform &)
```

Явное объявление · строки 851–851

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1469046"></a>

## FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 852 · prototype

```
FMovieSceneNestedSequenceTransform::FMovieSceneNestedSequenceTransform(FMovieSceneNestedSequenceTransform &&)
```

Явное объявление · строки 852–852

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1469047"></a>

## FMovieSceneNestedSequenceTransform::operator =

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 853 · prototype

```
FMovieSceneNestedSequenceTransform & FMovieSceneNestedSequenceTransform::operator =(FMovieSceneNestedSequenceTransform &&)
```

Явное объявление · строки 853–853

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1469048"></a>

## FMovieSceneNestedSequenceTransform::~FMovieSceneNestedSequenceTransform

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 854 · prototype

```
FMovieSceneNestedSequenceTransform::~FMovieSceneNestedSequenceTransform()
```

Явное объявление · строки 854–854

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1469049"></a>

## FMovieSceneSequenceTransform::Add

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 857 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FMovieSceneSequenceTransform::Add(FMovieSceneTimeTransform InTransform)
```

AST · строки 857–872

```
859 Если (InTransform.IsIdentity())
861   Завершает вызов без значения
864 Если (IsLinear())
866   Записывает в LinearTransform значение InTransform * LinearTransform
868 Иначе
870   Вызывает NestedTransforms.Emplace(InTransform)
```

<a id="sym-1469050"></a>

## FMovieSceneSequenceTransform::Add

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 874 · function

```
void FMovieSceneSequenceTransform::Add(FMovieSceneNestedSequenceTransform InTransform)
```

AST · строки 874–889

```
876 Если (InTransform.IsIdentity())
878   Завершает вызов без значения
881 Если (IsLinear() && InTransform.IsLinear())
883   Записывает в LinearTransform значение InTransform.AsLinear() * LinearTransform
885 Иначе
887   Вызывает NestedTransforms.Emplace(MoveTemp(InTransform))
```

<a id="sym-1469051"></a>

## FMovieSceneSequenceTransform::Add

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 891 · function

```
void FMovieSceneSequenceTransform::Add(FFrameTime InOffset,FMovieSceneTimeWarpVariant && InTimeWarp)
```

AST · строки 891–910

```
893 Если (InTimeWarp.GetType() == EMovieSceneTimeWarpType::FixedPlayRate)
895   Вызывает Add(FMovieSceneTimeTransform(InOffset, InTimeWarp.AsFixedPlayRateFloat()))
897 Иначе
899   Если (InTimeWarp.GetType() == EMovieSceneTimeWarpType::Custom)
901     Объявляет — UMovieSceneTimeWarpGetter* Getter = InTimeWarp.AsCustom();
902     Если (Getter && Getter->IsMuted())
904       Завершает вызов без значения
908   Вызывает NestedTransforms.Emplace(InOffset, MoveTemp(InTimeWarp))
```

<a id="sym-1469052"></a>

## FMovieSceneSequenceTransform::TransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 912 · function

```
FFrameTime FMovieSceneSequenceTransform::TransformTime(FFrameTime InTime) const
```

AST · строки 912–925

```
914 Если (NestedTransforms.Num() == 0)
916   Возвращает InTime * LinearTransform
919 Объявляет — FFrameTime OutTime = InTime * LinearTransform;
920 Перебор — for (const FMovieSceneNestedSequenceTransform& NestedTransform : NestedTransforms)
922   Записывает в OutTime значение NestedTransform.TransformTime(OutTime)
924 Возвращает OutTime
```

<a id="sym-1469053"></a>

## FMovieSceneSequenceTransform::TransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 927 · function

```
FFrameTime FMovieSceneSequenceTransform::TransformTime(FFrameTime InTime,const UE::MovieScene::FTransformTimeParams & Params) const
```

AST · строки 927–950

```
929 Объявляет — FFrameTime OutTime = InTime * LinearTransform;
930 Если (Params.Breadcrumbs && Params.Breadcrumbs->GetMode() == EMovieSceneBreadcrumbMode::Dense)
932   Вызывает Params.Breadcrumbs->AddBreadcrumb(OutTime)
935 Если (NestedTransforms.Num() == 0)
937   Возвращает OutTime
940 Перебор — for (const FMovieSceneNestedSequenceTransform& NestedTransform : NestedTransforms)
942   Если (Params.Breadcrumbs && (Params.Breadcrumbs->GetMode() == EMovieSceneBreadcrumbMode::Dense || NestedTransform.NeedsBreadcrumb()) )
944     Вызывает Params.Breadcrumbs->AddBreadcrumb(OutTime)
947   Записывает в OutTime значение NestedTransform.TransformTime(OutTime, Params)
949 Возвращает OutTime
```

<a id="sym-1469054"></a>

## FMovieSceneSequenceTransform::ComputeTraversedHull

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 952 · function

```
TRange<FFrameTime> FMovieSceneSequenceTransform::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

AST · строки 952–969

```
954 Объявляет — using namespace UE::MovieScene;
956 Объявляет — TRange<FFrameTime> Result = Range * LinearTransform;
957 Вызывает CorrectInsideOutRange(Result)
959 Перебор — for (const FMovieSceneNestedSequenceTransform& NestedTransform : NestedTransforms)
961   Записывает в Result значение NestedTransform.ComputeTraversedHull(Result)
962   Если (Result.IsEmpty())
964     Возвращает Result
968 Возвращает Result
```

<a id="sym-1469055"></a>

## FMovieSceneSequenceTransform::ComputeTraversedHull

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 970 · function

```
TRange<FFrameTime> FMovieSceneSequenceTransform::ComputeTraversedHull(const TRange<FFrameNumber> & Range) const
```

AST · строки 970–973

```
972 Возвращает ComputeTraversedHull(UE::MovieScene::ConvertToFrameTimeRange(Range))
```

<a id="sym-1469056"></a>

## FMovieSceneSequenceTransform::ExtractBoundariesWithinRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 975 · function

```
bool FMovieSceneSequenceTransform::ExtractBoundariesWithinRange(FFrameTime Start,FFrameTime End,const TFunctionRef<bool (FFrameTime)> & InVisitor) const
```

AST · строки 975–1026

```
977 Объявляет — using namespace UE::MovieScene;
979 Объявляет — FMovieSceneInverseSequenceTransform Inverse;
981 Объявляет — FMovieSceneTransformBreadcrumbs StartBreadcrumbs, EndBreadcrumbs;
983 Объявляет — TRange<FFrameTime> TraversedHull = TRange<FFrameTime>::All();
985 Если (Start != MIN_int32)
987   Вызывает TraversedHull.SetLowerBound(Start * LinearTransform)
989 Если (End != MAX_int32)
991   Вызывает TraversedHull.SetUpperBound(End * LinearTransform)
993 Вызывает CorrectInsideOutRange(TraversedHull)
995 Цикл — for (int32 NestedIndex = 0; NestedIndex < NestedTransforms.Num(); ++NestedIndex)
997   Объявляет — const FMovieSceneNestedSequenceTransform& NestedTransform = NestedTransforms[NestedIndex];
1000   Если (!NestedTransform.SupportsBoundaries())
1002     Если (NestedTransform.NeedsBreadcrumb())
1004       Вызывает StartBreadcrumbs.AddBreadcrumb(TraversedHull.HasLowerBound() ? TraversedHull.GetLowerBoundValue() : FFrameTime(MIN_int32))
1005       Вызывает EndBreadcrumbs.AddBreadcrumb(TraversedHull.HasUpperBound() ? TraversedHull.GetUpperBoundValue() : FFrameTime(MAX_int32))
1007     Записывает в TraversedHull значение NestedTransform.ComputeTraversedHull(TraversedHull)
1008     Переходит к следующей итерации — continue;
1012   Объявляет — FMovieSceneSequenceTransform RootToParentTransform = *this;
1013   Вызывает RootToParentTransform.NestedTransforms.SetNum(NestedIndex)
1015   Объявляет — FMovieSceneInverseSequenceTransform ParentToRootTransform = RootToParentTransform.Inverse();
1017   Объявляет — auto VisitWrapper = [&InVisitor, &ParentToRootTransform, &StartBreadcrumbs, &EndBreadcrumbs](FFrameTime InBoundary) { return ParentToRootTransform.TransformTimeWithinRange(InBoundary, InVisitor, StartBreadcrumbs, EndBreadcrumbs); };
1022   Возвращает NestedTransform.ExtractBoundariesWithinRange(TraversedHull, VisitWrapper)
1025 Возвращает false
```

<a id="sym-1469057"></a>

## FMovieSceneSequenceTransform::ExtractBoundariesWithinRange::__anon6188337a0602

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1018 · function

```
FMovieSceneSequenceTransform::ExtractBoundariesWithinRange::__anon6188337a0602(FFrameTime InBoundary)
```

Лямбда AST · строки 1018–1020

```
1017 Захват лямбды — [&InVisitor, &ParentToRootTransform, &StartBreadcrumbs, &EndBreadcrumbs]
1019 Возвращает ParentToRootTransform.TransformTimeWithinRange(InBoundary, InVisitor, StartBreadcrumbs, EndBreadcrumbs)
```

<a id="sym-1469058"></a>

## FMovieSceneSequenceTransform::FindFirstWarpDomain

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1028 · function

```
TOptional<UE::MovieScene::ETimeWarpChannelDomain> FMovieSceneSequenceTransform::FindFirstWarpDomain() const
```

AST · строки 1028–1040

```
1030 Перебор — for (const FMovieSceneNestedSequenceTransform& NestedTransform : NestedTransforms)
1032   Объявляет — TOptional<UE::MovieScene::ETimeWarpChannelDomain> Domain = NestedTransform.GetWarpDomain();
1033   Если (Domain)
1035     Возвращает Domain
1039 Возвращает TOptional<UE::MovieScene::ETimeWarpChannelDomain>()
```

<a id="sym-1469059"></a>

## FMovieSceneSequenceTransform::AddLoop

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1042 · function

```
void FMovieSceneSequenceTransform::AddLoop(FFrameNumber InStart,FFrameNumber InEnd)
```

AST · строки 1042–1047

```
1044 Вызывает check(InStart < InEnd)
1046 Вызывает NestedTransforms.Emplace(-InStart, FMovieSceneTimeWarpVariant(FMovieSceneTimeWarpLoop{ InEnd - InStart }))
```

<a id="sym-1469060"></a>

## FMovieSceneSequenceTransform::IsIdentity

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1049 · function

```
bool FMovieSceneSequenceTransform::IsIdentity() const
```

AST · строки 1049–1053

```
1051 Возвращает LinearTransform.IsIdentity() && Algo::AllOf(NestedTransforms, &FMovieSceneNestedSequenceTransform::IsIdentity)
```

<a id="sym-1469061"></a>

## FMovieSceneSequenceTransform::Inverse

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1055 · function

```
FMovieSceneInverseSequenceTransform FMovieSceneSequenceTransform::Inverse() const
```

AST · строки 1055–1094

```
1057 Объявляет — FMovieSceneInverseSequenceTransform Result;
1059 Если (NestedTransforms.Num() == 0)
1061   Записывает в Result.LinearTransform значение LinearTransform.Inverse()
1062   Возвращает Result
1066 Вызывает Result.NestedTransforms.Reserve(NestedTransforms.Num())
1068 Цикл — for(int Index = NestedTransforms.Num() - 1; Index >= 0; --Index)
1070   Объявляет — const FMovieSceneNestedSequenceTransform& Nested = NestedTransforms[Index];
1071   Если (Nested.IsLinear())
1073     Записывает в Result.LinearTransform значение Nested.AsLinear().Inverse() * Result.LinearTransform
1074     Переходит к следующей итерации — continue;
1077   Если (!Result.LinearTransform.IsIdentity())
1080     Вызывает Result.NestedTransforms.Add(Result.LinearTransform)
1081     Записывает в Result.LinearTransform значение FMovieSceneTimeTransform()
1084   Вызывает Result.NestedTransforms.Add(NestedTransforms[Index].Inverse())
1088 Если (!LinearTransform.IsIdentity())
1090   Записывает в Result.LinearTransform значение LinearTransform.Inverse() * Result.LinearTransform
1093 Возвращает Result
```

<a id="sym-1469062"></a>

## FMovieSceneSequenceTransform::Append

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1097 · function

```
void FMovieSceneSequenceTransform::Append(const FMovieSceneSequenceTransform & Tail)
```

AST · строки 1097–1112

```
1099 Если (IsLinear())
1101   Если (!Tail.LinearTransform.IsIdentity())
1103     Записывает в LinearTransform значение Tail.LinearTransform * LinearTransform
1106 Иначе
1106   Если (!Tail.LinearTransform.IsIdentity())
1108     Вызывает NestedTransforms.Add(Tail.LinearTransform)
1111 Вызывает NestedTransforms.Append(Tail.NestedTransforms)
```

<a id="sym-1469063"></a>

## FMovieSceneSequenceTransform::operator *

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1114 · function

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::operator *(const FMovieSceneSequenceTransform & RHS) const
```

AST · строки 1114–1166

```
1116 Если (IsLinear() && RHS.IsLinear())
1119   Возвращает FMovieSceneSequenceTransform(LinearTransform * RHS.LinearTransform)
1121 Иначе
1121   Если (IsLinear())
1127     Объявляет — FMovieSceneSequenceTransform Result(RHS);
1128     Если (!LinearTransform.IsIdentity())
1130       Объявляет — FMovieSceneNestedSequenceTransform& LastNested = Result.NestedTransforms.Last();
1131       Если (LastNested.IsLinear())
1133         Объявляет — FMovieSceneTimeTransform NewLinear = LinearTransform * LastNested.AsLinear();
1134         Записывает в LastNested значение FMovieSceneNestedSequenceTransform(NewLinear)
1136       Иначе
1138         Вызывает Result.NestedTransforms.Emplace(LinearTransform)
1141     Возвращает Result
1143   Иначе
1143     Если (RHS.IsLinear())
1147       Объявляет — FMovieSceneSequenceTransform Result;
1148       Записывает в Result.LinearTransform значение LinearTransform * RHS.LinearTransform
1149       Записывает в Result.NestedTransforms значение NestedTransforms
1150       Возвращает Result
1152     Иначе
1157       Объявляет — FMovieSceneSequenceTransform Result(RHS);
1158       Объявляет — const bool bHasOnlyNested = LinearTransform.IsIdentity();
1159       Если (!bHasOnlyNested)
1161         Вызывает Result.NestedTransforms.Add(FMovieSceneNestedSequenceTransform(LinearTransform))
1163       Вызывает Result.NestedTransforms.Append(NestedTransforms)
1164       Возвращает Result
```

<a id="sym-1469064"></a>

## FMovieSceneSequenceTransform::IsLooping

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1169 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FMovieSceneSequenceTransform::IsLooping() const
```

Возвращает результат Algo::AnyOf с аргументами NestedTransforms, &FMovieSceneNestedSequenceTransform::IsLooping. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1169–1172

```
1171 Возвращает Algo::AnyOf(NestedTransforms, &FMovieSceneNestedSequenceTransform::IsLooping)
```

<a id="sym-1469065"></a>

## FMovieSceneSequenceTransform::TransformTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1173 · function

```
void FMovieSceneSequenceTransform::TransformTime(FFrameTime InTime,FFrameTime & OutTime,FMovieSceneWarpCounter & OutWarpCounter) const
```

AST · строки 1173–1176

```
1175 Записывает в OutTime значение TransformTime(InTime, UE::MovieScene::FTransformTimeParams().HarvestBreadcrumbs(OutWarpCounter))
```

<a id="sym-1469066"></a>

## FMovieSceneSequenceTransform::GetTimeScale

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1177 · function

```
float FMovieSceneSequenceTransform::GetTimeScale() const
```

AST · строки 1177–1188

```
1179 Объявляет — float TimeScale = LinearTransform.TimeScale;
1180 Перебор — for (const FMovieSceneNestedSequenceTransform& NestedTransform : NestedTransforms)
1182   Если (NestedTransform.IsLinear())
1184     Обновляет TimeScale операцией *= с NestedTransform.AsLinear().TimeScale
1187 Возвращает TimeScale
```

<a id="sym-1469067"></a>

## FMovieSceneSequenceTransform::TransformRangeConstrained

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1189 · function

```
TRange<FFrameTime> FMovieSceneSequenceTransform::TransformRangeConstrained(const TRange<FFrameTime> & Range) const
```

Возвращает результат ComputeTraversedHull с аргументами Range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1189–1192

```
1191 Возвращает ComputeTraversedHull(Range)
```

<a id="sym-1469068"></a>

## FMovieSceneSequenceTransform::TransformRangePure

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1193 · function

```
TRange<FFrameTime> FMovieSceneSequenceTransform::TransformRangePure(const TRange<FFrameTime> & Range) const
```

Возвращает результат ComputeTraversedHull с аргументами Range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1193–1196

```
1195 Возвращает ComputeTraversedHull(Range)
```

<a id="sym-1469069"></a>

## FMovieSceneSequenceTransform::TransformRangeUnwarped

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1197 · function

```
TRange<FFrameTime> FMovieSceneSequenceTransform::TransformRangeUnwarped(const TRange<FFrameTime> & Range) const
```

Возвращает результат ComputeTraversedHull с аргументами Range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1197–1200

```
1199 Возвращает ComputeTraversedHull(Range)
```

<a id="sym-1469070"></a>

## FMovieSceneSequenceTransform::TransformRangePure

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1201 · function

```
TRange<FFrameNumber> FMovieSceneSequenceTransform::TransformRangePure(const TRange<FFrameNumber> & Range) const
```

AST · строки 1201–1207

```
1203 Объявляет — using namespace UE::MovieScene;
1205 Объявляет — TRange<FFrameTime> TimeRange = TransformRangePure(ConvertRange<FFrameNumber, FFrameTime>(Range));
1206 Возвращает ConvertRange<FFrameTime, FFrameNumber>(TimeRange)
```

<a id="sym-1469071"></a>

## FMovieSceneSequenceTransform::TransformRangeUnwarped

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1208 · function

```
TRange<FFrameNumber> FMovieSceneSequenceTransform::TransformRangeUnwarped(const TRange<FFrameNumber> & Range) const
```

AST · строки 1208–1215

```
1210 Объявляет — using namespace UE::MovieScene;
1212 Объявляет — TRange<FFrameTime> TimeRange = ConvertRange<FFrameNumber, FFrameTime>(Range);
1213 Записывает в TimeRange значение TransformRangeUnwarped(TimeRange)
1214 Возвращает ConvertRange<FFrameTime, FFrameNumber>(TimeRange)
```

<a id="sym-1469072"></a>

## FMovieSceneSequenceTransform::TransformRangeConstrained

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1216 · function

```
TRange<FFrameNumber> FMovieSceneSequenceTransform::TransformRangeConstrained(const TRange<FFrameNumber> & Range) const
```

AST · строки 1216–1223

```
1218 Объявляет — using namespace UE::MovieScene;
1220 Объявляет — TRange<FFrameTime> TimeRange = ConvertRange<FFrameNumber, FFrameTime>(Range);
1221 Записывает в TimeRange значение TransformRangeConstrained(TimeRange)
1222 Возвращает ConvertRange<FFrameTime, FFrameNumber>(TimeRange)
```

<a id="sym-1469073"></a>

## FMovieSceneSequenceTransform::InverseLinearOnly

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1224 · function

```
FMovieSceneTimeTransform FMovieSceneSequenceTransform::InverseLinearOnly() const
```

AST · строки 1224–1228

```
1226 Вызывает ensureMsgf(!FMath::IsNearlyZero(LinearTransform.TimeScale), TEXT("Inverse of a zero timescale transform is undefined in a FMovieSceneTimeTransform. Please use InverseNoLooping for proper behavior."))
1227 Возвращает LinearTransform.Inverse()
```

<a id="sym-1469074"></a>

## FMovieSceneSequenceTransform::InverseNoLooping

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1229 · function

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::InverseNoLooping() const
```

Возвращает результат FMovieSceneSequenceTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1229–1232

```
1231 Возвращает FMovieSceneSequenceTransform()
```

<a id="sym-1469075"></a>

## FMovieSceneSequenceTransform::InverseFromAllFirstWarps

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1233 · function

```
FMovieSceneTimeTransform FMovieSceneSequenceTransform::InverseFromAllFirstWarps() const
```

Возвращает результат FMovieSceneTimeTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1233–1236

```
1235 Возвращает FMovieSceneTimeTransform()
```

<a id="sym-1469076"></a>

## FMovieSceneSequenceTransform::InverseFromAllFirstLoops

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1237 · function

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::InverseFromAllFirstLoops() const
```

Возвращает результат FMovieSceneSequenceTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1237–1240

```
1239 Возвращает FMovieSceneSequenceTransform()
```

<a id="sym-1469077"></a>

## FMovieSceneSequenceTransform::InverseFromWarp

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1241 · function

```
FMovieSceneTimeTransform FMovieSceneSequenceTransform::InverseFromWarp(const FMovieSceneWarpCounter & WarpCounter) const
```

Возвращает результат FMovieSceneTimeTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1241–1244

```
1243 Возвращает FMovieSceneTimeTransform()
```

<a id="sym-1469078"></a>

## FMovieSceneSequenceTransform::InverseFromWarp

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1245 · function

```
FMovieSceneTimeTransform FMovieSceneSequenceTransform::InverseFromWarp(const TArrayView<const uint32> & WarpCounts) const
```

Возвращает результат FMovieSceneTimeTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1245–1248

```
1247 Возвращает FMovieSceneTimeTransform()
```

<a id="sym-1469079"></a>

## FMovieSceneSequenceTransform::InverseFromLoop

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1249 · function

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::InverseFromLoop(const FMovieSceneWarpCounter & LoopCounter) const
```

Возвращает результат FMovieSceneSequenceTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1249–1252

```
1251 Возвращает FMovieSceneSequenceTransform()
```

<a id="sym-1469080"></a>

## FMovieSceneSequenceTransform::InverseFromLoop

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1254 · function

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::InverseFromLoop(const TArrayView<const FFrameTime> & Breadcrumbs) const
```

Возвращает результат FMovieSceneSequenceTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1254–1257

```
1256 Возвращает FMovieSceneSequenceTransform()
```

<a id="sym-1469081"></a>

## FMovieSceneSequenceTransform::InverseFromLoop

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceTransform.cpp, строка 1259 · function

```
FMovieSceneSequenceTransform FMovieSceneSequenceTransform::InverseFromLoop(const TArrayView<const uint32> & LoopCounts) const
```

Возвращает результат FMovieSceneSequenceTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1259–1262

```
1261 Возвращает FMovieSceneSequenceTransform()
```

<a id="sym-1469082"></a>

## UE::MovieScene::FSequenceWeights::FSequenceWeights

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceWeights.cpp, строка 10 · function

```
UE::MovieScene::FSequenceWeights::FSequenceWeights(UMovieSceneEntitySystemLinker * InLinker,FRootInstanceHandle InRootInstanceHandle)
```

AST · строки 10–14

```
11 Инициализирует — : WeakLinker(InLinker) , RootInstanceHandle(InRootInstanceHandle)
13 Пустое тело функции.
```

<a id="sym-1469083"></a>

## UE::MovieScene::FSequenceWeights::~FSequenceWeights

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceWeights.cpp, строка 16 · function

```
UE::MovieScene::FSequenceWeights::~FSequenceWeights()
```

AST · строки 16–27

```
18 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
19 Если (Linker)
21   Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
22   Перебор — for (TPair<FMovieSceneSequenceID, FMovieSceneEntityID> Pair : WeightEntitiesBySequenceID)
24     Вызывает Linker->EntityManager.AddComponent(Pair.Value, BuiltInComponents->Tags.NeedsUnlink)
```

<a id="sym-1469084"></a>

## UE::MovieScene::FSequenceWeights::SetWeight

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceWeights.cpp, строка 29 · function

```
void UE::MovieScene::FSequenceWeights::SetWeight(FMovieSceneSequenceID InSequenceID,double Weight)
```

AST · строки 29–60

```
31 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
32 Если (!ensureAlways(Linker))
34   Завершает вызов без значения
37 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
39 Объявляет — FMovieSceneEntityID EntityID = WeightEntitiesBySequenceID.FindRef(InSequenceID);
40 Если (!EntityID)
42   Записывает в EntityID значение FEntityBuilder() .Add(BuiltInComponents->RootInstanceHandle, RootInstanceHandle) .Add(BuiltInComponents->HierarchicalEasingProvider, InSequenceID) .Add(BuiltInComponents->WeightResult, Weight) .Add(BuiltInComponents->WeightAndEasingResult, Weight) .AddTag(BuiltInComponents->Tags.NeedsLink) .CreateEntity(&Linker->EntityManager)
50   Вызывает WeightEntitiesBySequenceID.Add(InSequenceID, EntityID)
52 Иначе
54   Объявляет — TOptionalComponentWriter<double> WeightComponent = Linker->EntityManager.WriteComponent(EntityID, BuiltInComponents->WeightResult);
55   Если (WeightComponent)
57     Записывает в *WeightComponent значение Weight
```

<a id="sym-1469085"></a>

## UE::MovieScene::FSequenceWeights::SetWeights

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceWeights.cpp, строка 62 · function

```
void UE::MovieScene::FSequenceWeights::SetWeights(const TSortedMap<FMovieSceneSequenceID,double> & Weights)
```

AST · строки 62–95

```
64 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
65 Если (!ensureAlways(Linker))
67   Завершает вызов без значения
70 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
71 Перебор — for (TPair<FMovieSceneSequenceID, double> Pair : Weights)
73   Объявляет — FMovieSceneEntityID EntityID = WeightEntitiesBySequenceID.FindRef(Pair.Key);
74   Если (!EntityID)
76     Записывает в EntityID значение FEntityBuilder() .Add(BuiltInComponents->RootInstanceHandle, RootInstanceHandle) .Add(BuiltInComponents->HierarchicalEasingProvider, Pair.Key) .Add(BuiltInComponents->WeightResult, Pair.Value) .Add(BuiltInComponents->WeightAndEasingResult, Pair.Value) .AddTag(BuiltInComponents->Tags.NeedsLink) .CreateEntity(&Linker->EntityManager)
84     Вызывает WeightEntitiesBySequenceID.Add(Pair.Key, EntityID)
86   Иначе
88     Объявляет — TOptionalComponentWriter<double> WeightComponent = Linker->EntityManager.WriteComponent(EntityID, BuiltInComponents->WeightResult);
89     Если (WeightComponent)
91       Записывает в *WeightComponent значение Pair.Value
```

<a id="sym-1469086"></a>

## UE::MovieScene::FSequenceWeights::RemoveWeight

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceWeights.cpp, строка 97 · function

```
void UE::MovieScene::FSequenceWeights::RemoveWeight(FMovieSceneSequenceID InSequenceID)
```

AST · строки 97–107

```
99 Объявляет — FMovieSceneEntityID EntityID = WeightEntitiesBySequenceID.FindRef(InSequenceID);
100 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
102 Если (EntityID && ensureAlways(Linker))
104   Вызывает Linker->EntityManager.AddComponent(EntityID, FBuiltInComponentTypes::Get()->Tags.NeedsUnlink)
105   Вызывает WeightEntitiesBySequenceID.Remove(InSequenceID)
```

<a id="sym-1469087"></a>

## FMovieSceneTrackImplementationPtr::Serialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneTrackImplementation.cpp, строка 9 · function

```
bool FMovieSceneTrackImplementationPtr::Serialize(FArchive & Ar)
```

AST · строки 9–13

```
11 Объявляет — bool bShouldWarn = !WITH_EDITORONLY_DATA;
12 Возвращает SerializeInlineValue(*this, Ar, bShouldWarn)
```

<a id="sym-1469088"></a>

## FPersistentEvaluationData::FPersistentEvaluationData

Source/Runtime/MovieScene/Private/Evaluation/PersistentEvaluationData.cpp, строка 8 · function

```
FPersistentEvaluationData::FPersistentEvaluationData(IMovieScenePlayer & InPlayer)
```

AST · строки 8–20

```
9 Инициализирует — : Player(InPlayer) , EntityData(nullptr) , SharedData(nullptr)
14 Объявляет — FMovieSceneEvaluationState* EvaluationState = Player.GetEvaluationState();
15 Если (EvaluationState)
17   Записывает в EntityData значение &EvaluationState->PersistentEntityData
18   Записывает в SharedData значение &EvaluationState->PersistentSharedData
```

<a id="sym-1469089"></a>

## FPersistentEvaluationData::GetInstanceData

Source/Runtime/MovieScene/Private/Evaluation/PersistentEvaluationData.cpp, строка 22 · function

```
const FMovieSceneSequenceInstanceData * FPersistentEvaluationData::GetInstanceData() const
```

AST · строки 22–33

```
24 Объявляет — FMovieSceneRootEvaluationTemplateInstance& Instance = Player.GetEvaluationTemplate();
25 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = Instance.GetCompiledDataManager()->FindHierarchy(Instance.GetCompiledDataID());
26 Если (!Hierarchy)
28   Возвращает nullptr
31 Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy->FindSubData(TrackKey.SequenceID);
32 Возвращает SubData && SubData->InstanceData.IsValid() ? &SubData->InstanceData.GetValue() : nullptr
```

<a id="sym-1469090"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.cpp, строка 11 · function

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneEvaluationKey & InEvalKey,bool bInWantsRestoreState)
```

AST · строки 11–20

```
12 Инициализирует — : Variant(TInPlaceType<FPreAnimatedEvaluationKeyType>(), FPreAnimatedEvaluationKeyType{ InEvalKey, SharedPlaybackState->GetRootInstanceHandle() }) , RootInstanceHandle(SharedPlaybackState->GetRootInstanceHandle()) , WeakLinker(SharedPlaybackState->GetLinker()) , bWantsRestoreState(bInWantsRestoreState)
17 Объявляет — FScopedPreAnimatedCaptureSource*& CaptureSourcePtr = GetCaptureSourcePtr();
18 Записывает в PrevCaptureSource значение CaptureSourcePtr
19 Записывает в CaptureSourcePtr значение this
```

<a id="sym-1469091"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.cpp, строка 21 · function

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(FMovieScenePreAnimatedState * InPreAnimatedState,const FMovieSceneEvaluationKey & InEvalKey,bool bInWantsRestoreState)
```

AST · строки 21–30

```
22 Инициализирует — : Variant(TInPlaceType<FPreAnimatedEvaluationKeyType>(), FPreAnimatedEvaluationKeyType{ InEvalKey, InPreAnimatedState->InstanceHandle }) , RootInstanceHandle(InPreAnimatedState->InstanceHandle) , WeakLinker(InPreAnimatedState->GetLinker()) , bWantsRestoreState(bInWantsRestoreState)
27 Объявляет — FScopedPreAnimatedCaptureSource*& CaptureSourcePtr = GetCaptureSourcePtr();
28 Записывает в PrevCaptureSource значение CaptureSourcePtr
29 Записывает в CaptureSourcePtr значение this
```

<a id="sym-1469092"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.cpp, строка 31 · function

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const UObject * InEvalHook,FMovieSceneSequenceID InSequenceID,bool bInWantsRestoreState)
```

AST · строки 31–40

```
32 Инициализирует — : Variant(TInPlaceType<FPreAnimatedEvalHookKeyType>(), FPreAnimatedEvalHookKeyType{ InEvalHook, SharedPlaybackState->GetRootInstanceHandle(), InSequenceID } ) , RootInstanceHandle(SharedPlaybackState->GetRootInstanceHandle()) , WeakLinker(SharedPlaybackState->GetLinker()) , bWantsRestoreState(bInWantsRestoreState)
37 Объявляет — FScopedPreAnimatedCaptureSource*& CaptureSourcePtr = GetCaptureSourcePtr();
38 Записывает в PrevCaptureSource значение CaptureSourcePtr
39 Записывает в CaptureSourcePtr значение this
```

<a id="sym-1469093"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.cpp, строка 41 · function

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(FMovieScenePreAnimatedState * InPreAnimatedState,const UObject * InEvalHook,FMovieSceneSequenceID InSequenceID,bool bInWantsRestoreState)
```

AST · строки 41–50

```
42 Инициализирует — : Variant(TInPlaceType<FPreAnimatedEvalHookKeyType>(), FPreAnimatedEvalHookKeyType{InEvalHook, InPreAnimatedState->InstanceHandle, InSequenceID} ) , RootInstanceHandle(InPreAnimatedState->InstanceHandle) , WeakLinker(InPreAnimatedState ? InPreAnimatedState->GetLinker() : nullptr) , bWantsRestoreState(bInWantsRestoreState)
47 Объявляет — FScopedPreAnimatedCaptureSource*& CaptureSourcePtr = GetCaptureSourcePtr();
48 Записывает в PrevCaptureSource значение CaptureSourcePtr
49 Записывает в CaptureSourcePtr значение this
```

<a id="sym-1469094"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.cpp, строка 51 · function

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(UMovieSceneEntitySystemLinker * InLinker,UMovieSceneTrackInstance * InTrackInstance,bool bInWantsRestoreState)
```

AST · строки 51–59

```
52 Инициализирует — : Variant(TInPlaceType<UMovieSceneTrackInstance*>(), InTrackInstance) , WeakLinker(InLinker) , bWantsRestoreState(bInWantsRestoreState)
56 Объявляет — FScopedPreAnimatedCaptureSource*& CaptureSourcePtr = GetCaptureSourcePtr();
57 Записывает в PrevCaptureSource значение CaptureSourcePtr
58 Записывает в CaptureSourcePtr значение this
```

<a id="sym-1469095"></a>

## FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.cpp, строка 60 · function

```
FScopedPreAnimatedCaptureSource::FScopedPreAnimatedCaptureSource(UMovieSceneEntitySystemLinker * InLinker,const FMovieSceneTrackInstanceInput & TrackInstanceInput)
```

AST · строки 60–74

```
61 Инициализирует — : Variant(TInPlaceType<FMovieSceneTrackInstanceInput>(), TrackInstanceInput) , WeakLinker(InLinker)
64 Объявляет — EMovieSceneCompletionMode CompletionMode = TrackInstanceInput.Section->GetCompletionMode();
65 Если (CompletionMode == EMovieSceneCompletionMode::ProjectDefault)
67   Записывает в CompletionMode значение TrackInstanceInput.Section->GetTypedOuter<UMovieSceneSequence>()->DefaultCompletionMode
69 Записывает в bWantsRestoreState значение (CompletionMode == EMovieSceneCompletionMode::RestoreState)
71 Объявляет — FScopedPreAnimatedCaptureSource*& CaptureSourcePtr = GetCaptureSourcePtr();
72 Записывает в PrevCaptureSource значение CaptureSourcePtr
73 Записывает в CaptureSourcePtr значение this
```

<a id="sym-1469096"></a>

## FScopedPreAnimatedCaptureSource::~FScopedPreAnimatedCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.cpp, строка 76 · function

```
FScopedPreAnimatedCaptureSource::~FScopedPreAnimatedCaptureSource()
```

AST · строки 76–79

```
78 Записывает в GetCaptureSourcePtr() значение PrevCaptureSource
```

<a id="sym-1469097"></a>

## FScopedPreAnimatedCaptureSource::GetCaptureSourcePtr

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.cpp, строка 81 · function

```
FScopedPreAnimatedCaptureSource * & FScopedPreAnimatedCaptureSource::GetCaptureSourcePtr()
```

Границы Ctags · строки 81–87

```
85 Объявляет — static thread_local FScopedPreAnimatedCaptureSource* GCaptureSource = nullptr;
86 Возвращает GCaptureSource
```

<a id="sym-1469098"></a>

## FScopedPreAnimatedCaptureSource::GetRootInstanceHandle

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.cpp, строка 89 · function

```
UE::MovieScene::FRootInstanceHandle FScopedPreAnimatedCaptureSource::GetRootInstanceHandle(UMovieSceneEntitySystemLinker * Linker) const
```

AST · строки 89–100

```
91 Если (RootInstanceHandle.IsValid())
93   Возвращает RootInstanceHandle
95 Если (const FMovieSceneTrackInstanceInput* TrackInstanceInput = Variant.TryGet<FMovieSceneTrackInstanceInput>())
97   Возвращает Linker->GetInstanceRegistry()->GetInstance(TrackInstanceInput->InstanceHandle).GetRootInstanceHandle()
99 Возвращает UE::MovieScene::FRootInstanceHandle()
```

<a id="sym-1469099"></a>

## FScopedPreAnimatedCaptureSource::BeginTracking

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSource.cpp, строка 102 · function

```
void FScopedPreAnimatedCaptureSource::BeginTracking(const UE::MovieScene::FPreAnimatedStateMetaData & MetaData,UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 102–133

```
104 Объявляет — using namespace UE::MovieScene;
106 Вызывает ensureMsgf(!WeakLinker.IsValid() || WeakLinker.Get() == Linker, TEXT("Attempting to track state on a capture source related to a different linker. Are you missing setting a scoped capture source?"))
111 Если (FPreAnimatedEvaluationKeyType* EvalKey = Variant.TryGet<FPreAnimatedEvaluationKeyType>())
113   Объявляет — FPreAnimatedTemplateCaptureSources* TemplateMetaData = Linker->PreAnimatedState.GetOrCreateTemplateMetaData();
114   Вызывает ensureMsgf(EvalKey->RootInstanceHandle == MetaData.RootInstanceHandle, TEXT("Mismatched root handles between the scoped evaluation key and the given metadata"))
115   Вызывает TemplateMetaData->BeginTrackingCaptureSource(*EvalKey, MetaData)
117 Иначе
117   Если (FPreAnimatedEvalHookKeyType* EvalHook = Variant.TryGet<FPreAnimatedEvalHookKeyType>())
119     Объявляет — FPreAnimatedEvaluationHookCaptureSources* EvaluationHookMetaData = Linker->PreAnimatedState.GetOrCreateEvaluationHookMetaData();
120     Вызывает ensureMsgf(EvalHook->RootInstanceHandle == MetaData.RootInstanceHandle, TEXT("Mismatched root handles between the scoped evaluation hook and the given metadata"))
121     Вызывает EvaluationHookMetaData->BeginTrackingCaptureSource(*EvalHook, MetaData)
123   Иначе
123     Если (UMovieSceneTrackInstance* const * TrackInstance = Variant.TryGet<UMovieSceneTrackInstance*>())
125       Объявляет — FPreAnimatedTrackInstanceCaptureSources* TrackInstanceMetaData = Linker->PreAnimatedState.GetOrCreateTrackInstanceMetaData();
126       Вызывает TrackInstanceMetaData->BeginTrackingCaptureSource(*TrackInstance, MetaData)
128     Иначе
128       Если (const FMovieSceneTrackInstanceInput* TrackInstanceInput = Variant.TryGet<FMovieSceneTrackInstanceInput>())
130         Объявляет — FPreAnimatedTrackInstanceInputCaptureSources* TrackInstanceInputMetaData = Linker->PreAnimatedState.GetOrCreateTrackInstanceInputMetaData();
131         Вызывает TrackInstanceInputMetaData->BeginTrackingCaptureSource(*TrackInstanceInput, MetaData)
```

<a id="sym-1469100"></a>

## UE::MovieScene::FPreAnimatedEntityCaptureSource::FPreAnimatedEntityCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 22 · function

```
UE::MovieScene::FPreAnimatedEntityCaptureSource::FPreAnimatedEntityCaptureSource(FPreAnimatedStateExtension * InOwner)
```

AST · строки 22–24

```
23 Инициализирует — : TPreAnimatedCaptureSources<FMovieSceneEntityID>(InOwner)
24 Пустое тело функции.
```

<a id="sym-1469101"></a>

## UE::MovieScene::FPreAnimatedEntityCaptureSource::BeginTrackingEntity

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 26 · function

```
void UE::MovieScene::FPreAnimatedEntityCaptureSource::BeginTrackingEntity(const FPreAnimatedStateEntry & Entry,FMovieSceneEntityID EntityID,FRootInstanceHandle RootInstanceHandle,bool bWantsRestoreState)
```

AST · строки 26–30

```
28 Объявляет — FPreAnimatedStateMetaData MetaData{ Entry, RootInstanceHandle, bWantsRestoreState };
29 Вызывает BeginTrackingCaptureSource(EntityID, MetaData)
```

<a id="sym-1469102"></a>

## UE::MovieScene::FPreAnimatedTemplateCaptureSources::FPreAnimatedTemplateCaptureSources

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 32 · function

```
UE::MovieScene::FPreAnimatedTemplateCaptureSources::FPreAnimatedTemplateCaptureSources(FPreAnimatedStateExtension * InOwner)
```

AST · строки 32–34

```
33 Инициализирует — : TPreAnimatedCaptureSources<FPreAnimatedEvaluationKeyType>(InOwner)
34 Пустое тело функции.
```

<a id="sym-1469103"></a>

## UE::MovieScene::FPreAnimatedTemplateCaptureSources::BeginTrackingCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 36 · function

```
EPreAnimatedCaptureSourceState UE::MovieScene::FPreAnimatedTemplateCaptureSources::BeginTrackingCaptureSource(const FMovieSceneEvaluationKey & EvaluationKey,const FPreAnimatedStateMetaData & MetaData)
```

AST · строки 36–39

```
38 Возвращает TPreAnimatedCaptureSources<FPreAnimatedEvaluationKeyType>::BeginTrackingCaptureSource(FPreAnimatedEvaluationKeyType{ EvaluationKey, MetaData.RootInstanceHandle }, MetaData)
```

<a id="sym-1469104"></a>

## UE::MovieScene::FPreAnimatedTemplateCaptureSources::StopTrackingCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 41 · function

```
void UE::MovieScene::FPreAnimatedTemplateCaptureSources::StopTrackingCaptureSource(const FMovieSceneEvaluationKey & EvaluationKey,FRootInstanceHandle RootInstanceHandle)
```

AST · строки 41–44

```
43 Вызывает TPreAnimatedCaptureSources<FPreAnimatedEvaluationKeyType>::StopTrackingCaptureSource(FPreAnimatedEvaluationKeyType{ EvaluationKey, RootInstanceHandle })
```

<a id="sym-1469105"></a>

## UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::FPreAnimatedEvaluationHookCaptureSources

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 46 · function

```
UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::FPreAnimatedEvaluationHookCaptureSources(FPreAnimatedStateExtension * InOwner)
```

AST · строки 46–48

```
47 Инициализирует — : TPreAnimatedCaptureSources<FPreAnimatedEvalHookKeyType>(InOwner)
48 Пустое тело функции.
```

<a id="sym-1469106"></a>

## UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::BeginTrackingCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 50 · function

```
EPreAnimatedCaptureSourceState UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::BeginTrackingCaptureSource(const UObject * Hook,FMovieSceneSequenceID SequenceID,const FPreAnimatedStateMetaData & MetaData)
```

AST · строки 50–53

```
52 Возвращает TPreAnimatedCaptureSources<FPreAnimatedEvalHookKeyType>::BeginTrackingCaptureSource(FPreAnimatedEvalHookKeyType{ Hook, MetaData.RootInstanceHandle, SequenceID }, MetaData)
```

<a id="sym-1469107"></a>

## UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::StopTrackingCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 55 · function

```
void UE::MovieScene::FPreAnimatedEvaluationHookCaptureSources::StopTrackingCaptureSource(const UObject * Hook,FRootInstanceHandle RootInstanceHandle,FMovieSceneSequenceID SequenceID)
```

AST · строки 55–58

```
57 Вызывает TPreAnimatedCaptureSources<FPreAnimatedEvalHookKeyType>::StopTrackingCaptureSource(FPreAnimatedEvalHookKeyType{ Hook, RootInstanceHandle, SequenceID })
```

<a id="sym-1469108"></a>

## UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::FPreAnimatedTrackInstanceCaptureSources

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 60 · function

```
UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::FPreAnimatedTrackInstanceCaptureSources(FPreAnimatedStateExtension * InOwner)
```

AST · строки 60–62

```
61 Инициализирует — : TPreAnimatedCaptureSources<FObjectKey>(InOwner)
62 Пустое тело функции.
```

<a id="sym-1469109"></a>

## UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::BeginTrackingCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 64 · function

```
EPreAnimatedCaptureSourceState UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::BeginTrackingCaptureSource(UMovieSceneTrackInstance * TrackInstance,const FPreAnimatedStateMetaData & MetaData)
```

AST · строки 64–68

```
66 Объявляет — FObjectKey Key(TrackInstance);
67 Возвращает TPreAnimatedCaptureSources<FObjectKey>::BeginTrackingCaptureSource(Key, MetaData)
```

<a id="sym-1469110"></a>

## UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::StopTrackingCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 70 · function

```
void UE::MovieScene::FPreAnimatedTrackInstanceCaptureSources::StopTrackingCaptureSource(UMovieSceneTrackInstance * TrackInstance)
```

AST · строки 70–74

```
72 Объявляет — FObjectKey Key(TrackInstance);
73 Вызывает TPreAnimatedCaptureSources<FObjectKey>::StopTrackingCaptureSource(Key)
```

<a id="sym-1469111"></a>

## UE::MovieScene::FPreAnimatedTrackInstanceInputCaptureSources::FPreAnimatedTrackInstanceInputCaptureSources

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.cpp, строка 76 · function

```
UE::MovieScene::FPreAnimatedTrackInstanceInputCaptureSources::FPreAnimatedTrackInstanceInputCaptureSources(FPreAnimatedStateExtension * InOwner)
```

AST · строки 76–78

```
77 Инициализирует — : TPreAnimatedCaptureSources<FMovieSceneTrackInstanceInput>(InOwner)
78 Пустое тело функции.
```

<a id="sym-1469112"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::TPreAnimatedCaptureSources

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.inl, строка 16 · function

```
UE::MovieScene::TPreAnimatedCaptureSources::TPreAnimatedCaptureSources(FPreAnimatedStateExtension * InOwner)
```

AST · строки 16–18

```
17 Инициализирует — : Owner(InOwner)
18 Пустое тело функции.
```

<a id="sym-1469113"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::BeginTrackingCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.inl, строка 21 · function

```
EPreAnimatedCaptureSourceState UE::MovieScene::TPreAnimatedCaptureSources::BeginTrackingCaptureSource(const KeyType & InKey,const FPreAnimatedStateMetaData & MetaData)
```

AST · строки 21–40

```
23 Объявляет — FPreAnimatedStateMetaDataArray& Array = KeyToMetaData.FindOrAdd(InKey);
24 Если (FPreAnimatedStateMetaData* Existing = Algo::FindBy(Array, MetaData.Entry, &FPreAnimatedStateMetaData::Entry))
26   Если (Existing->bWantsRestoreState != MetaData.bWantsRestoreState)
28     Записывает в Existing->bWantsRestoreState значение MetaData.bWantsRestoreState
29     Вызывает Owner->UpdateMetaData(*Existing)
31     Возвращает EPreAnimatedCaptureSourceState::Updated
34   Возвращает EPreAnimatedCaptureSourceState::UpToDate
37 Вызывает Array.Add(MetaData)
38 Вызывает Owner->AddMetaData(MetaData)
39 Возвращает EPreAnimatedCaptureSourceState::New
```

<a id="sym-1469114"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::StopTrackingCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.inl, строка 43 · function

```
void UE::MovieScene::TPreAnimatedCaptureSources::StopTrackingCaptureSource(const KeyType & InKey,FPreAnimatedStorageID InStorageID)
```

AST · строки 43–63

```
45 Объявляет — FPreAnimatedStateMetaDataArray* Array = KeyToMetaData.Find(InKey);
46 Если (Array)
48   Цикл — for (int32 Index = Array->Num()-1; Index >= 0; --Index)
50     Объявляет — const FPreAnimatedStateMetaData& MetaData = (*Array)[Index];
51     Если (MetaData.Entry.ValueHandle.TypeID == InStorageID)
53       Вызывает Owner->RemoveMetaData(MetaData)
54       Вызывает Array->RemoveAt(Index, EAllowShrinking::No)
58   Если (Array->Num() == 0)
60     Вызывает KeyToMetaData.Remove(InKey)
```

<a id="sym-1469115"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::StopTrackingCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.inl, строка 66 · function

```
void UE::MovieScene::TPreAnimatedCaptureSources::StopTrackingCaptureSource(const KeyType & InKey)
```

AST · строки 66–78

```
68 Объявляет — FPreAnimatedStateMetaDataArray* Array = KeyToMetaData.Find(InKey);
69 Если (Array)
71   Цикл — for (int32 Index = Array->Num()-1; Index >= 0; --Index)
73     Вызывает Owner->RemoveMetaData((*Array)[Index])
76   Вызывает KeyToMetaData.Remove(InKey)
```

<a id="sym-1469116"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::Reset

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.inl, строка 81 · function

```
void UE::MovieScene::TPreAnimatedCaptureSources::Reset()
```

Передаёт управление KeyToMetaData.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает KeyToMetaData.Empty()
```

<a id="sym-1469117"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveExpiredMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.inl, строка 87 · function

```
void UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveExpiredMetaData(const FRestoreStateParams & Params,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

AST · строки 87–116

```
89 Объявляет — FInstanceHandle InstanceHandle = Params.TerminalInstanceHandle;
90 Если (!InstanceHandle.IsValid())
92   Цикл — for (auto It = KeyToMetaData.CreateIterator(); It; ++It)
94     Вызывает OutExpiredMetaData.Append(It.Value())
96   Вызывает KeyToMetaData.Empty()
98 Иначе
98   Цикл — for (auto It = KeyToMetaData.CreateIterator(); It; ++It)
100     Объявляет — FPreAnimatedStateMetaDataArray& Array = It.Value();
101     Цикл — for (int32 Index = Array.Num()-1; Index >= 0; --Index)
103       Объявляет — FPreAnimatedStateMetaData& MetaData = Array[Index];
104       Если (MetaData.RootInstanceHandle == InstanceHandle)
106         Вызывает OutExpiredMetaData.Add(MetaData)
107         Вызывает Array.RemoveAt(Index, 1, EAllowShrinking::No)
111     Если (Array.Num() == 0)
113       Вызывает It.RemoveCurrent()
```

<a id="sym-1469118"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForGroup

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.inl, строка 119 · function

```
void UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForGroup(FPreAnimatedStorageGroupHandle Group,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

AST · строки 119–139

```
121 Цикл — for (auto It = KeyToMetaData.CreateIterator(); It; ++It)
123   Объявляет — FPreAnimatedStateMetaDataArray& Array = It.Value();
124   Цикл — for (int32 Index = Array.Num()-1; Index >= 0; --Index)
126     Объявляет — const FPreAnimatedStateMetaData& MetaData = Array[Index];
127     Если (MetaData.Entry.GroupHandle == Group)
129       Вызывает OutExpiredMetaData.Add(MetaData)
130       Вызывает Array.RemoveAt(Index, 1, EAllowShrinking::No)
134   Если (Array.Num() == 0)
136     Вызывает It.RemoveCurrent()
```

<a id="sym-1469119"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForStorage

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.inl, строка 142 · function

```
void UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForStorage(FPreAnimatedStorageID StorageID,FPreAnimatedStorageIndex StorageIndex,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

AST · строки 142–163

```
144 Цикл — for (auto It = KeyToMetaData.CreateIterator(); It; ++It)
146   Объявляет — FPreAnimatedStateMetaDataArray& Array = It.Value();
147   Цикл — for (int32 Index = Array.Num()-1; Index >= 0; --Index)
149     Объявляет — const FPreAnimatedStateMetaData& MetaData = Array[Index];
150     Если (MetaData.Entry.ValueHandle.TypeID == StorageID && (!StorageIndex.IsValid() || MetaData.Entry.ValueHandle.StorageIndex == StorageIndex))
153       Вызывает OutExpiredMetaData.Add(MetaData)
154       Вызывает Array.RemoveAt(Index, 1, EAllowShrinking::No)
158   Если (Array.Num() == 0)
160     Вызывает It.RemoveCurrent()
```

<a id="sym-1469120"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForRootInstance

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.inl, строка 166 · function

```
void UE::MovieScene::TPreAnimatedCaptureSources::GatherAndRemoveMetaDataForRootInstance(FRootInstanceHandle InstanceHandle,TArray<FPreAnimatedStateMetaData> & OutExpiredMetaData)
```

AST · строки 166–186

```
168 Цикл — for (auto It = KeyToMetaData.CreateIterator(); It; ++It)
170   Объявляет — FPreAnimatedStateMetaDataArray& Array = It.Value();
171   Цикл — for (int32 Index = Array.Num()-1; Index >= 0; --Index)
173     Объявляет — const FPreAnimatedStateMetaData& MetaData = Array[Index];
174     Если (MetaData.RootInstanceHandle == InstanceHandle)
176       Вызывает OutExpiredMetaData.Add(MetaData)
177       Вызывает Array.RemoveAt(Index, 1, EAllowShrinking::No)
181   Если (Array.Num() == 0)
183     Вызывает It.RemoveCurrent()
```

<a id="sym-1469121"></a>

## UE::MovieScene::TPreAnimatedCaptureSources::ContainsInstanceHandle

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedCaptureSources.inl, строка 189 · function

```
bool UE::MovieScene::TPreAnimatedCaptureSources::ContainsInstanceHandle(FRootInstanceHandle RootInstanceHandle) const
```

AST · строки 189–202

```
191 Перебор — for (const TPair<KeyType, FPreAnimatedStateMetaDataArray>& Pair : KeyToMetaData)
193   Перебор — for (const FPreAnimatedStateMetaData& MetaData : Pair.Value)
195     Если (MetaData.RootInstanceHandle == RootInstanceHandle)
197       Возвращает true
201 Возвращает false
```

<a id="sym-1469122"></a>

## UE::MovieScene::FPreAnimatedObjectGroupManager::OnObjectsReplaced

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectGroupManager.cpp, строка 14 · function

```
void UE::MovieScene::FPreAnimatedObjectGroupManager::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 14–40

```
16 Объявляет — TMap<FObjectKey, FPreAnimatedStorageGroupHandle> OldStorageGroupsByKey = MoveTemp(StorageGroupsByKey);
17 Вызывает StorageGroupsByKey.Reset()
18 Вызывает StorageGroupsByKey.Reserve(OldStorageGroupsByKey.Num())
20 Цикл — for (auto It = OldStorageGroupsByKey.CreateIterator(); It; ++It)
22   Объявляет — FPreAnimatedStorageGroupHandle GroupHandle = It.Value();
24   Объявляет — UObject* Object = It.Key().ResolveObjectPtrEvenIfGarbage();
25   Если (UObject* ReplacedObject = ReplacementMap.FindRef(Object))
27     Объявляет — FObjectKey NewKey(ReplacedObject);
29     Вызывает StorageGroupsByKey.Add(NewKey, GroupHandle)
31     Вызывает StorageGroupsToKey.Add(GroupHandle, NewKey)
33     Вызывает Extension->ReplaceObjectForGroup(GroupHandle, It.Key(), NewKey)
35   Иначе
37     Вызывает StorageGroupsByKey.Add(It.Key(), It.Value())
```

<a id="sym-1469123"></a>

## UE::MovieScene::FPreAnimatedObjectGroupManager::GetGroupsByClass

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectGroupManager.cpp, строка 42 · function

```
void UE::MovieScene::FPreAnimatedObjectGroupManager::GetGroupsByClass(UClass * GeneratedClass,TArray<FPreAnimatedStorageGroupHandle> & OutGroupHandles)
```

AST · строки 42–52

```
44 Цикл — for (auto It = StorageGroupsByKey.CreateConstIterator(); It; ++It)
46   Объявляет — UObject* Object = It.Key().ResolveObjectPtrEvenIfGarbage();
47   Если (Object && Object->IsA(GeneratedClass))
49     Вызывает OutGroupHandles.Add(It.Value())
```

<a id="sym-1469124"></a>

## UE::MovieScene::FPreAnimatedObjectGroupManager::GatherStaleStorageGroups

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectGroupManager.cpp, строка 54 · function

```
void UE::MovieScene::FPreAnimatedObjectGroupManager::GatherStaleStorageGroups(TArray<FPreAnimatedStorageGroupHandle> & StaleGroupStorage) const
```

AST · строки 54–63

```
56 Цикл — for (auto It = StorageGroupsByKey.CreateConstIterator(); It; ++It)
58   Если (FBuiltInComponentTypes::IsBoundObjectGarbage(It.Key().ResolveObjectPtr()))
60     Вызывает StaleGroupStorage.Add(It.Value())
```

<a id="sym-1469125"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::Initialize

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.cpp, строка 12 · function

```
void UE::MovieScene::FBoundObjectPreAnimatedStateTraits::Initialize(FPreAnimatedStorageID InStorageID,FPreAnimatedStateExtension * InParentExtension)
```

AST · строки 12–15

```
14 Записывает в ObjectGroupManager значение InParentExtension->GetOrCreateGroupManager<FPreAnimatedObjectGroupManager>()
```

<a id="sym-1469126"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroupImpl

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.cpp, строка 17 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroupImpl(UObject * BoundObject)
```

Возвращает результат ObjectGroupManager->FindGroupForKey с аргументами BoundObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает ObjectGroupManager->FindGroupForKey(BoundObject)
```

<a id="sym-1469127"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroupImpl

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.cpp, строка 22 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::FindGroupImpl(const FObjectComponent & BoundObject)
```

AST · строки 22–25

```
24 Возвращает ObjectGroupManager->FindGroupForKey(BoundObject.GetObject())
```

<a id="sym-1469128"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroupImpl

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.cpp, строка 27 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroupImpl(UObject * BoundObject)
```

Возвращает результат ObjectGroupManager->MakeGroupForKey с аргументами BoundObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает ObjectGroupManager->MakeGroupForKey(BoundObject)
```

<a id="sym-1469129"></a>

## UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroupImpl

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectStorage.cpp, строка 32 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FBoundObjectPreAnimatedStateTraits::MakeGroupImpl(const FObjectComponent & BoundObject)
```

AST · строки 32–35

```
34 Возвращает ObjectGroupManager->MakeGroupForKey(BoundObject.GetObject())
```

<a id="sym-1469130"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateObjectStorage::FindEntry

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectTokenStorage.cpp, строка 14 · function

```
FPreAnimatedStateEntry UE::MovieScene::FAnimTypePreAnimatedStateObjectStorage::FindEntry(UObject * Object,FMovieSceneAnimTypeID AnimTypeID)
```

AST · строки 14–25

```
16 Объявляет — FPreAnimatedObjectTokenTraits::KeyType Key{ Object, AnimTypeID };
19 Объявляет — FPreAnimatedStorageGroupHandle Group = this->Traits.FindGroup(Object);
22 Объявляет — FPreAnimatedStorageIndex StorageIndex = FindStorageIndex(Key);
24 Возвращает FPreAnimatedStateEntry{ Group, FPreAnimatedStateCachedValueHandle{ StorageID, StorageIndex } }
```

<a id="sym-1469131"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateObjectStorage::MakeEntry

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedObjectTokenStorage.cpp, строка 27 · function

```
FPreAnimatedStateEntry UE::MovieScene::FAnimTypePreAnimatedStateObjectStorage::MakeEntry(UObject * Object,FMovieSceneAnimTypeID AnimTypeID)
```

AST · строки 27–38

```
29 Объявляет — FPreAnimatedObjectTokenTraits::KeyType Key{ Object, AnimTypeID };
32 Объявляет — FPreAnimatedStorageGroupHandle Group = this->Traits.MakeGroup(Object);
35 Объявляет — FPreAnimatedStorageIndex StorageIndex = GetOrCreateStorageIndex(Key);
37 Возвращает FPreAnimatedStateEntry{ Group, FPreAnimatedStateCachedValueHandle{ StorageID, StorageIndex } }
```

<a id="sym-1469132"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::Initialize

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedRootTokenStorage.cpp, строка 13 · function

```
void UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::Initialize(FPreAnimatedStorageID InStorageID,FPreAnimatedStateExtension * InParentExtension)
```

AST · строки 13–16

```
15 Вызывает TPreAnimatedStateStorage<FPreAnimatedRootTokenTraits>::Initialize(InStorageID, InParentExtension)
```

<a id="sym-1469133"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::FindEntry

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedRootTokenStorage.cpp, строка 18 · function

```
FPreAnimatedStateEntry UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::FindEntry(FMovieSceneAnimTypeID AnimTypeID)
```

AST · строки 18–23

```
21 Объявляет — FPreAnimatedStorageIndex StorageIndex = FindStorageIndex(AnimTypeID);
22 Возвращает FPreAnimatedStateEntry{ FPreAnimatedStorageGroupHandle(), FPreAnimatedStateCachedValueHandle{ StorageID, StorageIndex } }
```

<a id="sym-1469134"></a>

## UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::MakeEntry

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedRootTokenStorage.cpp, строка 25 · function

```
FPreAnimatedStateEntry UE::MovieScene::FAnimTypePreAnimatedStateRootStorage::MakeEntry(FMovieSceneAnimTypeID AnimTypeID)
```

AST · строки 25–30

```
28 Объявляет — FPreAnimatedStorageIndex StorageIndex = GetOrCreateStorageIndex(AnimTypeID);
29 Возвращает FPreAnimatedStateEntry{ FPreAnimatedStorageGroupHandle(), FPreAnimatedStateCachedValueHandle{ StorageID, StorageIndex } }
```

<a id="sym-1469135"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FPreAnimatedStateExtension

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 23 · function

```
UE::MovieScene::FPreAnimatedStateExtension::FPreAnimatedStateExtension()
```

AST · строки 23–27

```
24 Инициализирует — : NumRequestsForGlobalState(0) , Linker(nullptr) , bEntriesInvalidated(false)
27 Пустое тело функции.
```

<a id="sym-1469136"></a>

## UE::MovieScene::FPreAnimatedStateExtension::Initialize

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 29 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::Initialize(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 29–33

```
31 Записывает в Linker значение InLinker
32 Вызывает InLinker->Events.AddReferencedObjects.AddRaw(this, &FPreAnimatedStateExtension::AddReferencedObjects)
```

<a id="sym-1469137"></a>

## UE::MovieScene::FPreAnimatedStateExtension::~FPreAnimatedStateExtension

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 35 · function

```
UE::MovieScene::FPreAnimatedStateExtension::~FPreAnimatedStateExtension()
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-1469138"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RegisterStorageInternal

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 38 · function

```
FPreAnimatedStorageID UE::MovieScene::FPreAnimatedStateExtension::RegisterStorageInternal()
```

AST · строки 38–42

```
40 Объявляет — static uint32 NextID = 0;
41 Возвращает FPreAnimatedStorageID(++NextID)
```

<a id="sym-1469139"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AllocateGroup

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 44 · function

```
FPreAnimatedStorageGroupHandle UE::MovieScene::FPreAnimatedStateExtension::AllocateGroup(TSharedPtr<IPreAnimatedStateGroupManager> GroupManager)
```

AST · строки 44–51

```
46 Объявляет — FPreAnimatedGroupMetaData NewEntry;
47 Записывает в NewEntry.GroupManagerPtr значение GroupManager
49 Объявляет — const int32 NewIndex = GroupMetaData.Add(MoveTemp(NewEntry));
50 Возвращает FPreAnimatedStorageGroupHandle{NewIndex}
```

<a id="sym-1469140"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FreeGroup

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 53 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::FreeGroup(FPreAnimatedStorageGroupHandle Handle)
```

AST · строки 53–59

```
55 Вызывает check(Handle)
56 Вызывает ensure(GroupMetaData[Handle.Value].AggregateMetaData.Num() == 0)
58 Вызывает FreeGroupInternal(Handle)
```

<a id="sym-1469141"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FreeGroupInternal

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 61 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::FreeGroupInternal(FPreAnimatedStorageGroupHandle Handle)
```

AST · строки 61–66

```
63 Объявляет — FPreAnimatedGroupMetaData& Group = GroupMetaData[Handle.Value];
64 Вызывает Group.GroupManagerPtr->OnGroupDestroyed(Handle)
65 Вызывает GroupMetaData.RemoveAt(Handle.Value)
```

<a id="sym-1469142"></a>

## UE::MovieScene::FPreAnimatedStateExtension::ReplaceObjectForGroup

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 68 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::ReplaceObjectForGroup(FPreAnimatedStorageGroupHandle GroupHandle,const FObjectKey & OldObject,const FObjectKey & NewObject)
```

AST · строки 68–77

```
70 Объявляет — FPreAnimatedGroupMetaData& Group = GroupMetaData[GroupHandle.Value];
72 Перебор — for (FAggregatePreAnimatedStateMetaData& MetaData : Group.AggregateMetaData)
74   Объявляет — TSharedPtr<IPreAnimatedStorage> Storage = GetStorageChecked(MetaData.ValueHandle.TypeID);
75   Вызывает Storage->OnObjectReplaced(MetaData.ValueHandle.StorageIndex, OldObject, NewObject)
```

<a id="sym-1469143"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FindMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 79 · function

```
FPreAnimatedStateExtension::FAggregatePreAnimatedStateMetaData * UE::MovieScene::FPreAnimatedStateExtension::FindMetaData(const FPreAnimatedStateEntry & Entry)
```

AST · строки 79–92

```
81 Если (Entry.GroupHandle.IsValid())
83   Объявляет — FPreAnimatedGroupMetaData& Group = GroupMetaData[Entry.GroupHandle.Value];
84   Объявляет — FAggregatePreAnimatedStateMetaData* Aggregate = Algo::FindBy(Group.AggregateMetaData, Entry.ValueHandle, &FAggregatePreAnimatedStateMetaData::ValueHandle);
86   Возвращает Aggregate
88 Иначе
90   Возвращает UngroupedMetaData.Find(Entry.ValueHandle)
```

<a id="sym-1469144"></a>

## UE::MovieScene::FPreAnimatedStateExtension::FindMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 94 · function

```
const FPreAnimatedStateExtension::FAggregatePreAnimatedStateMetaData * UE::MovieScene::FPreAnimatedStateExtension::FindMetaData(const FPreAnimatedStateEntry & Entry) const
```

AST · строки 94–107

```
96 Если (Entry.GroupHandle.IsValid())
98   Объявляет — const FPreAnimatedGroupMetaData& Group = GroupMetaData[Entry.GroupHandle.Value];
99   Объявляет — const FAggregatePreAnimatedStateMetaData* Aggregate = Algo::FindBy(Group.AggregateMetaData, Entry.ValueHandle, &FAggregatePreAnimatedStateMetaData::ValueHandle);
101   Возвращает Aggregate
103 Иначе
105   Возвращает UngroupedMetaData.Find(Entry.ValueHandle)
```

<a id="sym-1469145"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrAddMetaDataInternal

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 109 · function

```
FPreAnimatedStateExtension::FAggregatePreAnimatedStateMetaData * UE::MovieScene::FPreAnimatedStateExtension::GetOrAddMetaDataInternal(const FPreAnimatedStateEntry & Entry)
```

AST · строки 109–125

```
111 Объявляет — FAggregatePreAnimatedStateMetaData* Aggregate = FindMetaData(Entry);
112 Если (!Aggregate)
114   Если (Entry.GroupHandle.IsValid())
116     Записывает в Aggregate значение &GroupMetaData[Entry.GroupHandle.Value].AggregateMetaData.Emplace_GetRef(Entry.ValueHandle)
118   Иначе
120     Записывает в Aggregate значение &UngroupedMetaData.Add(Entry.ValueHandle, FAggregatePreAnimatedStateMetaData{Entry.ValueHandle})
124 Возвращает Aggregate
```

<a id="sym-1469146"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetStorageRequirement

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 127 · function

```
EPreAnimatedStorageRequirement UE::MovieScene::FPreAnimatedStateExtension::GetStorageRequirement(const FPreAnimatedStateEntry & Entry) const
```

AST · строки 127–140

```
129 Объявляет — const FAggregatePreAnimatedStateMetaData* Aggregate = FindMetaData(Entry);
131 Если (ensure(Aggregate))
133   Если (Aggregate->NumRestoreContributors != 0)
135     Возвращает EPreAnimatedStorageRequirement::Transient
137   Возвращает EPreAnimatedStorageRequirement::Persistent
139 Возвращает EPreAnimatedStorageRequirement::None
```

<a id="sym-1469147"></a>

## UE::MovieScene::FPreAnimatedStateExtension::EnsureMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 142 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::EnsureMetaData(const FPreAnimatedStateEntry & Entry)
```

Передаёт управление GetOrAddMetaDataInternal с аргументами Entry. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает GetOrAddMetaDataInternal(Entry)
```

<a id="sym-1469148"></a>

## UE::MovieScene::FPreAnimatedStateExtension::MetaDataExists

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 147 · function

```
bool UE::MovieScene::FPreAnimatedStateExtension::MetaDataExists(const FPreAnimatedStateEntry & Entry) const
```

AST · строки 147–150

```
149 Возвращает FindMetaData(Entry) != nullptr
```

<a id="sym-1469149"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AddMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 152 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::AddMetaData(const FPreAnimatedStateMetaData & MetaData)
```

AST · строки 152–162

```
154 Объявляет — FAggregatePreAnimatedStateMetaData* Aggregate = GetOrAddMetaDataInternal(MetaData.Entry);
156 Операция — ++Aggregate->NumContributors
157 Если (MetaData.bWantsRestoreState)
159   Операция — ++Aggregate->NumRestoreContributors
160   Записывает в Aggregate->bWantedRestore значение true
```

<a id="sym-1469150"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RemoveMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 164 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::RemoveMetaData(const FPreAnimatedStateMetaData & MetaData)
```

AST · строки 164–242

```
166 Объявляет — FAggregatePreAnimatedStateMetaData* Aggregate = FindMetaData(MetaData.Entry);
168 Если (!Aggregate)
170   Завершает вызов без значения
173 Объявляет — const int32 TotalNum = --Aggregate->NumContributors;
174 Если (MetaData.bWantsRestoreState)
176   Если (--Aggregate->NumRestoreContributors == 0)
178     Объявляет — EPreAnimatedStorageRequirement NewRequirement = EPreAnimatedStorageRequirement::None;
180     Объявляет — FRestoreStateParams Params = {Linker, MetaData.RootInstanceHandle};
181     Объявляет — FPreAnimatedStorageIndex StorageIndex = MetaData.Entry.ValueHandle.StorageIndex;
182     Объявляет — TSharedPtr<IPreAnimatedStorage> Storage = GetStorageChecked(MetaData.Entry.ValueHandle.TypeID);
183     Если (TotalNum == 0)
187       Объявляет — EPreAnimatedStorageRequirement SourceRequirement = EPreAnimatedStorageRequirement::Transient;
188       Объявляет — EPreAnimatedStorageRequirement TargetRequirement = EPreAnimatedStorageRequirement::None;
189       Записывает в NewRequirement значение Storage->RestorePreAnimatedStateStorage(StorageIndex, SourceRequirement, TargetRequirement, Params)
191     Иначе
198       Если (IsCapturingGlobalState())
200         Записывает в NewRequirement значение Storage->DiscardPreAnimatedStateStorage(StorageIndex, EPreAnimatedStorageRequirement::Transient)
202       Иначе
204         Записывает в NewRequirement значение EPreAnimatedStorageRequirement::None
210     Если (TotalNum == 0 && NewRequirement == EPreAnimatedStorageRequirement::None)
212       Если (MetaData.Entry.GroupHandle.IsValid())
214         Объявляет — FPreAnimatedGroupMetaData& Group = GroupMetaData[MetaData.Entry.GroupHandle.Value];
215         Если (Group.AggregateMetaData.Num() == 1)
218           Вызывает FreeGroupInternal(MetaData.Entry.GroupHandle.Value)
220         Иначе
222           Объявляет — const int32 AggregateIndex = Aggregate - Group.AggregateMetaData.GetData();
224           Вызывает Group.AggregateMetaData.RemoveAt(AggregateIndex, EAllowShrinking::No)
227       Иначе
229         Вызывает UngroupedMetaData.Remove(MetaData.Entry.ValueHandle)
232       Завершает вызов без значения
237 Если (TotalNum == 0)
239   Записывает в Aggregate->bWantedRestore значение false
240   Записывает в Aggregate->TerminalInstanceHandle значение MetaData.RootInstanceHandle
```

<a id="sym-1469151"></a>

## UE::MovieScene::FPreAnimatedStateExtension::UpdateMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 244 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::UpdateMetaData(const FPreAnimatedStateMetaData & MetaData)
```

AST · строки 244–259

```
246 Объявляет — FAggregatePreAnimatedStateMetaData* Aggregate = FindMetaData(MetaData.Entry);
247 Если (ensure(Aggregate))
249   Если (MetaData.bWantsRestoreState)
251     Операция — ++Aggregate->NumRestoreContributors
252     Записывает в Aggregate->bWantedRestore значение true
254   Иначе
256     Операция — --Aggregate->NumRestoreContributors
```

<a id="sym-1469152"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetEntityMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 261 · function

```
FPreAnimatedEntityCaptureSource * UE::MovieScene::FPreAnimatedStateExtension::GetEntityMetaData() const
```

Возвращает результат EntityCaptureSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает EntityCaptureSource.Get()
```

<a id="sym-1469153"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateEntityMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 266 · function

```
FPreAnimatedEntityCaptureSource * UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateEntityMetaData()
```

AST · строки 266–273

```
268 Если (!EntityCaptureSource)
270   Записывает в EntityCaptureSource значение MakeUnique<FPreAnimatedEntityCaptureSource>(this)
272 Возвращает EntityCaptureSource.Get()
```

<a id="sym-1469154"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetTrackInstanceMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 275 · function

```
FPreAnimatedTrackInstanceCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetTrackInstanceMetaData() const
```

Возвращает результат TrackInstanceCaptureSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает TrackInstanceCaptureSource.Get()
```

<a id="sym-1469155"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTrackInstanceMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 280 · function

```
FPreAnimatedTrackInstanceCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTrackInstanceMetaData()
```

AST · строки 280–287

```
282 Если (!TrackInstanceCaptureSource)
284   Записывает в TrackInstanceCaptureSource значение MakeUnique<FPreAnimatedTrackInstanceCaptureSources>(this)
286 Возвращает TrackInstanceCaptureSource.Get()
```

<a id="sym-1469156"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetTrackInstanceInputMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 289 · function

```
FPreAnimatedTrackInstanceInputCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetTrackInstanceInputMetaData() const
```

Возвращает результат TrackInstanceInputCaptureSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает TrackInstanceInputCaptureSource.Get()
```

<a id="sym-1469157"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTrackInstanceInputMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 294 · function

```
FPreAnimatedTrackInstanceInputCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTrackInstanceInputMetaData()
```

AST · строки 294–301

```
296 Если (!TrackInstanceInputCaptureSource)
298   Записывает в TrackInstanceInputCaptureSource значение MakeUnique<FPreAnimatedTrackInstanceInputCaptureSources>(this)
300 Возвращает TrackInstanceInputCaptureSource.Get()
```

<a id="sym-1469158"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetTemplateMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 303 · function

```
FPreAnimatedTemplateCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetTemplateMetaData() const
```

Возвращает результат TemplateCaptureSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает TemplateCaptureSource.Get()
```

<a id="sym-1469159"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTemplateMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 308 · function

```
FPreAnimatedTemplateCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateTemplateMetaData()
```

AST · строки 308–315

```
310 Если (!TemplateCaptureSource)
312   Записывает в TemplateCaptureSource значение MakeUnique<FPreAnimatedTemplateCaptureSources>(this)
314 Возвращает TemplateCaptureSource.Get()
```

<a id="sym-1469160"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetEvaluationHookMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 317 · function

```
FPreAnimatedEvaluationHookCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetEvaluationHookMetaData() const
```

Возвращает результат EvaluationHookCaptureSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает EvaluationHookCaptureSource.Get()
```

<a id="sym-1469161"></a>

## UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateEvaluationHookMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 322 · function

```
FPreAnimatedEvaluationHookCaptureSources * UE::MovieScene::FPreAnimatedStateExtension::GetOrCreateEvaluationHookMetaData()
```

AST · строки 322–329

```
324 Если (!EvaluationHookCaptureSource)
326   Записывает в EvaluationHookCaptureSource значение MakeUnique<FPreAnimatedEvaluationHookCaptureSources>(this)
328 Возвращает EvaluationHookCaptureSource.Get()
```

<a id="sym-1469162"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AddWeakCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 331 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::AddWeakCaptureSource(TWeakPtr<IPreAnimatedCaptureSource> InWeakCaptureSource)
```

Передаёт управление WeakExternalCaptureSources.Add с аргументами InWeakCaptureSource. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает WeakExternalCaptureSources.Add(InWeakCaptureSource)
```

<a id="sym-1469163"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RemoveWeakCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 336 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::RemoveWeakCaptureSource(TWeakPtr<IPreAnimatedCaptureSource> InWeakCaptureSource)
```

Передаёт управление WeakExternalCaptureSources.Remove с аргументами InWeakCaptureSource. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает WeakExternalCaptureSources.Remove(InWeakCaptureSource)
```

<a id="sym-1469164"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RestoreStateForGroup

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 341 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::RestoreStateForGroup(FPreAnimatedStorageGroupHandle GroupHandle,const FRestoreStateParams & Params)
```

AST · строки 341–353

```
343 Объявляет — FPreAnimatedGroupMetaData& Group = GroupMetaData[GroupHandle.Value];
346 Цикл — for (int32 AggregateIndex = Group.AggregateMetaData.Num()-1; AggregateIndex >= 0; --AggregateIndex)
348   Объявляет — FAggregatePreAnimatedStateMetaData& Aggregate = Group.AggregateMetaData[AggregateIndex];
350   Объявляет — TSharedPtr<IPreAnimatedStorage> Storage = GetStorageChecked(Aggregate.ValueHandle.TypeID);
351   Вызывает Storage->RestorePreAnimatedStateStorage(Aggregate.ValueHandle.StorageIndex, EPreAnimatedStorageRequirement::Persistent, EPreAnimatedStorageRequirement::NoChange, Params)
```

<a id="sym-1469165"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RestoreGlobalState

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 355 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::RestoreGlobalState(const FRestoreStateParams & Params)
```

AST · строки 355–415

```
357 Объявляет — TArray<FPreAnimatedStateMetaData> ExpiredMetaData;
359 Если (FPreAnimatedEntityCaptureSource* EntityMetaData = GetEntityMetaData())
361   Вызывает EntityMetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
364 Если (FPreAnimatedTrackInstanceCaptureSources* TrackInstanceMetaData = GetTrackInstanceMetaData())
366   Вызывает TrackInstanceMetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
369 Если (FPreAnimatedTrackInstanceInputCaptureSources* TrackInstanceInputMetaData = GetTrackInstanceInputMetaData())
371   Вызывает TrackInstanceInputMetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
374 Если (FPreAnimatedTemplateCaptureSources* TemplateMetaData = GetTemplateMetaData())
376   Вызывает TemplateMetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
379 Если (FPreAnimatedEvaluationHookCaptureSources* EvaluationHookMetaData = GetEvaluationHookMetaData())
381   Вызывает EvaluationHookMetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
384 Цикл — for (int32 Index = WeakExternalCaptureSources.Num()-1; Index >= 0; --Index)
386   Объявляет — TSharedPtr<IPreAnimatedCaptureSource> MetaData = WeakExternalCaptureSources[Index].Pin();
387   Если (MetaData)
389     Вызывает MetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
391   Иначе
394     Вызывает WeakExternalCaptureSources.RemoveAtSwap(Index, 1)
398 Вызывает HandleMetaDataToRemove(Params, ExpiredMetaData, [Params](IPreAnimatedStorage& Storage, FPreAnimatedStorageIndex StorageIndex) { Storage.RestorePreAnimatedStateStorage(StorageIndex, EPreAnimatedStorageRequirement::Persistent, EPreAnimatedStorageRequirement::None, Params); })
407 Если (Params.TerminalInstanceHandle.IsValid() && ensureMsgf( Linker->GetInstanceRegistry()->IsHandleValid(Params.TerminalInstanceHandle), TEXT("Terminal instance handle is not valid anymore, was the sequence destroyed?")))
412   Объявляет — FSequenceInstance& TerminalInstance = Linker->GetInstanceRegistry()->MutateInstance(Params.TerminalInstanceHandle);
413   Вызывает TerminalInstance.InvalidateCachedData(ESequenceInstanceInvalidationType::All)
```

<a id="sym-1469166"></a>

## UE::MovieScene::FPreAnimatedStateExtension::RestoreGlobalState::__anon0aafa1470102

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 400 · function

```
UE::MovieScene::FPreAnimatedStateExtension::RestoreGlobalState::__anon0aafa1470102(IPreAnimatedStorage& Storage, FPreAnimatedStorageIndex StorageIndex)
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — [Params]
401 Вызывает Storage.RestorePreAnimatedStateStorage(StorageIndex, EPreAnimatedStorageRequirement::Persistent, EPreAnimatedStorageRequirement::None, Params)
```

<a id="sym-1469167"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardStaleObjectState

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 417 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::DiscardStaleObjectState()
```

AST · строки 417–436

```
419 Объявляет — TArray<FPreAnimatedStorageGroupHandle> StaleStorageGroups;
421 Цикл — for (auto It = GroupManagers.CreateIterator(); It; ++It)
423   Объявляет — TWeakPtr<IPreAnimatedStateGroupManager> GroupManager = It.Value();
424   Если (auto GroupManagerPtr = GroupManager.Pin())
426     Вызывает GroupManagerPtr->GatherStaleStorageGroups(StaleStorageGroups)
430 Перебор — for (FPreAnimatedStorageGroupHandle GroupHandle : StaleStorageGroups)
432   Вызывает DiscardStateForGroup(GroupHandle)
435 Записывает в bEntriesInvalidated значение true
```

<a id="sym-1469168"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardGlobalState

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 438 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::DiscardGlobalState(const FRestoreStateParams & Params)
```

AST · строки 438–486

```
440 Объявляет — TArray<FPreAnimatedStateMetaData> ExpiredMetaData;
442 Если (FPreAnimatedEntityCaptureSource* EntityMetaData = GetEntityMetaData())
444   Вызывает EntityMetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
447 Если (FPreAnimatedTrackInstanceCaptureSources* TrackInstanceMetaData = GetTrackInstanceMetaData())
449   Вызывает TrackInstanceMetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
452 Если (FPreAnimatedTrackInstanceInputCaptureSources* TrackInstanceInputMetaData = GetTrackInstanceInputMetaData())
454   Вызывает TrackInstanceInputMetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
457 Если (FPreAnimatedTemplateCaptureSources* TemplateMetaData = GetTemplateMetaData())
459   Вызывает TemplateMetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
462 Если (FPreAnimatedEvaluationHookCaptureSources* EvaluationHookMetaData = GetEvaluationHookMetaData())
464   Вызывает EvaluationHookMetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
467 Цикл — for (int32 Index = WeakExternalCaptureSources.Num() - 1; Index >= 0; --Index)
469   Объявляет — TSharedPtr<IPreAnimatedCaptureSource> MetaData = WeakExternalCaptureSources[Index].Pin();
470   Если (MetaData)
472     Вызывает MetaData->GatherAndRemoveExpiredMetaData(Params, ExpiredMetaData)
474   Иначе
477     Вызывает WeakExternalCaptureSources.RemoveAtSwap(Index, 1)
481 Вызывает HandleMetaDataToRemove(Params, ExpiredMetaData, [](IPreAnimatedStorage& Storage, FPreAnimatedStorageIndex StorageIndex) { Storage.DiscardPreAnimatedStateStorage(StorageIndex, EPreAnimatedStorageRequirement::Persistent); })
```

<a id="sym-1469169"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardGlobalState::__anon0aafa1470202

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 483 · function

```
UE::MovieScene::FPreAnimatedStateExtension::DiscardGlobalState::__anon0aafa1470202(IPreAnimatedStorage& Storage, FPreAnimatedStorageIndex StorageIndex)
```

Лямбда AST · строки 483–485

```
482 Захват лямбды — []
484 Вызывает Storage.DiscardPreAnimatedStateStorage(StorageIndex, EPreAnimatedStorageRequirement::Persistent)
```

<a id="sym-1469170"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardTransientState

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 488 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::DiscardTransientState()
```

AST · строки 488–544

```
490 Если (FPreAnimatedEntityCaptureSource* EntityMetaData = GetEntityMetaData())
492   Вызывает EntityMetaData->Reset()
495 Если (FPreAnimatedTrackInstanceCaptureSources* TrackInstanceMetaData = GetTrackInstanceMetaData())
497   Вызывает TrackInstanceMetaData->Reset()
500 Если (FPreAnimatedTrackInstanceInputCaptureSources* TrackInstanceInputMetaData = GetTrackInstanceInputMetaData())
502   Вызывает TrackInstanceInputMetaData->Reset()
505 Если (FPreAnimatedTemplateCaptureSources* TemplateMetaData = GetTemplateMetaData())
507   Вызывает TemplateMetaData->Reset()
510 Если (FPreAnimatedEvaluationHookCaptureSources* EvaluationHookMetaData = GetEvaluationHookMetaData())
512   Вызывает EvaluationHookMetaData->Reset()
515 Цикл — for (int32 Index = WeakExternalCaptureSources.Num()-1; Index >= 0; --Index)
517   Если (TSharedPtr<IPreAnimatedCaptureSource> MetaData = WeakExternalCaptureSources[Index].Pin())
519     Вызывает MetaData->Reset()
524 Перебор — for (FPreAnimatedGroupMetaData& Group : GroupMetaData)
526   Перебор — for (FAggregatePreAnimatedStateMetaData& Aggregate : Group.AggregateMetaData)
528     Записывает в Aggregate значение FAggregatePreAnimatedStateMetaData(Aggregate.ValueHandle)
530     Объявляет — TSharedPtr<IPreAnimatedStorage> Storage = GetStorageChecked(Aggregate.ValueHandle.TypeID);
531     Вызывает Storage->DiscardPreAnimatedStateStorage(Aggregate.ValueHandle.StorageIndex, EPreAnimatedStorageRequirement::Transient)
534 Перебор — for (TPair<FPreAnimatedStateCachedValueHandle, FAggregatePreAnimatedStateMetaData> Pair : UngroupedMetaData)
536   Объявляет — FAggregatePreAnimatedStateMetaData& Aggregate = Pair.Value;
538   Записывает в Aggregate значение FAggregatePreAnimatedStateMetaData(Pair.Key)
540   Объявляет — TSharedPtr<IPreAnimatedStorage> Storage = GetStorageChecked(Pair.Key.TypeID);
541   Вызывает Storage->DiscardPreAnimatedStateStorage(Pair.Key.StorageIndex, EPreAnimatedStorageRequirement::Transient)
543 Записывает в bEntriesInvalidated значение true
```

<a id="sym-1469171"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardStateForGroup

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 546 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::DiscardStateForGroup(FPreAnimatedStorageGroupHandle GroupHandle)
```

AST · строки 546–596

```
548 Объявляет — TArray<FPreAnimatedStateMetaData> MetaDataToRemove;
550 Если (FPreAnimatedEntityCaptureSource* EntityMetaData = GetEntityMetaData())
552   Вызывает EntityMetaData->GatherAndRemoveMetaDataForGroup(GroupHandle, MetaDataToRemove)
555 Если (FPreAnimatedTrackInstanceCaptureSources* TrackInstanceMetaData = GetTrackInstanceMetaData())
557   Вызывает TrackInstanceMetaData->GatherAndRemoveMetaDataForGroup(GroupHandle, MetaDataToRemove)
560 Если (FPreAnimatedTrackInstanceInputCaptureSources* TrackInstanceInputMetaData = GetTrackInstanceInputMetaData())
562   Вызывает TrackInstanceInputMetaData->GatherAndRemoveMetaDataForGroup(GroupHandle, MetaDataToRemove)
565 Если (FPreAnimatedTemplateCaptureSources* TemplateMetaData = GetTemplateMetaData())
567   Вызывает TemplateMetaData->GatherAndRemoveMetaDataForGroup(GroupHandle, MetaDataToRemove)
570 Если (FPreAnimatedEvaluationHookCaptureSources* EvaluationHookMetaData = GetEvaluationHookMetaData())
572   Вызывает EvaluationHookMetaData->GatherAndRemoveMetaDataForGroup(GroupHandle, MetaDataToRemove)
575 Цикл — for (int32 Index = WeakExternalCaptureSources.Num()-1; Index >= 0; --Index)
577   Если (TSharedPtr<IPreAnimatedCaptureSource> MetaData = WeakExternalCaptureSources[Index].Pin())
579     Вызывает MetaData->GatherAndRemoveMetaDataForGroup(GroupHandle, MetaDataToRemove)
584 Объявляет — FPreAnimatedGroupMetaData& Group = GroupMetaData[GroupHandle.Value];
586 Перебор — for (FAggregatePreAnimatedStateMetaData& Aggregate : Group.AggregateMetaData)
588   Объявляет — TSharedPtr<IPreAnimatedStorage> Storage = GetStorageChecked(Aggregate.ValueHandle.TypeID);
589   Вызывает Storage->DiscardPreAnimatedStateStorage(Aggregate.ValueHandle.StorageIndex, EPreAnimatedStorageRequirement::Persistent)
592 Вызывает Group.GroupManagerPtr->OnGroupDestroyed(GroupHandle.Value)
593 Вызывает GroupMetaData.RemoveAt(GroupHandle.Value, 1)
595 Записывает в bEntriesInvalidated значение true
```

<a id="sym-1469172"></a>

## UE::MovieScene::FPreAnimatedStateExtension::DiscardStateForStorage

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 598 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::DiscardStateForStorage(FPreAnimatedStorageID StorageID,FPreAnimatedStorageIndex StorageIndex)
```

AST · строки 598–705

```
600 Объявляет — TArray<FPreAnimatedStateMetaData> MetaDataToRemove;
602 Если (FPreAnimatedEntityCaptureSource* EntityMetaData = GetEntityMetaData())
604   Вызывает EntityMetaData->GatherAndRemoveMetaDataForStorage(StorageID, StorageIndex, MetaDataToRemove)
607 Если (FPreAnimatedTrackInstanceCaptureSources* TrackInstanceMetaData = GetTrackInstanceMetaData())
609   Вызывает TrackInstanceMetaData->GatherAndRemoveMetaDataForStorage(StorageID, StorageIndex, MetaDataToRemove)
612 Если (FPreAnimatedTrackInstanceInputCaptureSources* TrackInstanceInputMetaData = GetTrackInstanceInputMetaData())
614   Вызывает TrackInstanceInputMetaData->GatherAndRemoveMetaDataForStorage(StorageID, StorageIndex, MetaDataToRemove)
617 Если (FPreAnimatedTemplateCaptureSources* TemplateMetaData = GetTemplateMetaData())
619   Вызывает TemplateMetaData->GatherAndRemoveMetaDataForStorage(StorageID, StorageIndex, MetaDataToRemove)
622 Если (FPreAnimatedEvaluationHookCaptureSources* EvaluationHookMetaData = GetEvaluationHookMetaData())
624   Вызывает EvaluationHookMetaData->GatherAndRemoveMetaDataForStorage(StorageID, StorageIndex, MetaDataToRemove)
627 Цикл — for (int32 Index = WeakExternalCaptureSources.Num()-1; Index >= 0; --Index)
629   Если (TSharedPtr<IPreAnimatedCaptureSource> MetaData = WeakExternalCaptureSources[Index].Pin())
631     Вызывает MetaData->GatherAndRemoveMetaDataForStorage(StorageID, StorageIndex, MetaDataToRemove)
636 Перебор — for (const FPreAnimatedStateMetaData& MetaData : MetaDataToRemove)
638   Объявляет — FAggregatePreAnimatedStateMetaData* Aggregate = FindMetaData(MetaData.Entry);
639   Если (ensure(Aggregate))
641     Объявляет — const int32 TotalNum = --Aggregate->NumContributors;
642     Если (MetaData.bWantsRestoreState)
644       Операция — --Aggregate->NumRestoreContributors
647     Если (TotalNum == 0)
649       Записывает в Aggregate->bWantedRestore значение false
650       Записывает в Aggregate->TerminalInstanceHandle значение MetaData.RootInstanceHandle
655 Объявляет — TSharedPtr<IPreAnimatedStorage> Storage = GetStorageChecked(StorageID);
658 Цикл — for (int32 Index = 0; Index < GroupMetaData.GetMaxIndex(); ++Index)
660   Если (!GroupMetaData.IsAllocated(Index))
662     Переходит к следующей итерации — continue;
665   Объявляет — FPreAnimatedGroupMetaData& Group = GroupMetaData[Index];
667   Цикл — for (int32 AggregateIndex = Group.AggregateMetaData.Num() - 1; AggregateIndex >= 0; --AggregateIndex)
669     Объявляет — FAggregatePreAnimatedStateMetaData& Aggregate = Group.AggregateMetaData[AggregateIndex];
670     Если (Aggregate.ValueHandle.TypeID == StorageID && Aggregate.NumContributors == 0 && (!StorageIndex.IsValid() || Aggregate.ValueHandle.StorageIndex == StorageIndex))
674       Вызывает Storage->DiscardPreAnimatedStateStorage(Aggregate.ValueHandle.StorageIndex, EPreAnimatedStorageRequirement::Persistent)
676       Вызывает Group.AggregateMetaData.RemoveAt(AggregateIndex, EAllowShrinking::No)
679     Если (Group.AggregateMetaData.Num() == 0)
682       Вызывает Group.GroupManagerPtr->OnGroupDestroyed(Index)
683       Вызывает GroupMetaData.RemoveAt(Index)
689 Цикл — for (auto UngroupedIt = UngroupedMetaData.CreateIterator(); UngroupedIt; ++UngroupedIt)
691   Объявляет — FAggregatePreAnimatedStateMetaData& Aggregate = UngroupedIt.Value();
692   Если (Aggregate.ValueHandle.TypeID == StorageID && Aggregate.NumContributors == 0 && (!StorageIndex.IsValid() || Aggregate.ValueHandle.StorageIndex == StorageIndex))
696     Вызывает Storage->DiscardPreAnimatedStateStorage(Aggregate.ValueHandle.StorageIndex, EPreAnimatedStorageRequirement::Persistent)
698     Вызывает UngroupedIt.RemoveCurrent()
702 Вызывает GroupMetaData.Shrink()
704 Записывает в bEntriesInvalidated значение true
```

<a id="sym-1469173"></a>

## UE::MovieScene::FPreAnimatedStateExtension::ContainsAnyStateForInstanceHandle

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 707 · function

```
bool UE::MovieScene::FPreAnimatedStateExtension::ContainsAnyStateForInstanceHandle(FRootInstanceHandle RootInstanceHandle) const
```

AST · строки 707–759

```
709 Если (FPreAnimatedEntityCaptureSource* EntityMetaData = GetEntityMetaData())
711   Если (EntityMetaData->ContainsInstanceHandle(RootInstanceHandle))
713     Возвращает true
717 Если (FPreAnimatedTrackInstanceCaptureSources* TrackInstanceMetaData = GetTrackInstanceMetaData())
719   Если (TrackInstanceMetaData->ContainsInstanceHandle(RootInstanceHandle))
721     Возвращает true
725 Если (FPreAnimatedTrackInstanceInputCaptureSources* TrackInstanceInputMetaData = GetTrackInstanceInputMetaData())
727   Если (TrackInstanceInputMetaData->ContainsInstanceHandle(RootInstanceHandle))
729     Возвращает true
733 Если (FPreAnimatedTemplateCaptureSources* TemplateMetaData = GetTemplateMetaData())
735   Если (TemplateMetaData->ContainsInstanceHandle(RootInstanceHandle))
737     Возвращает true
741 Если (FPreAnimatedEvaluationHookCaptureSources* EvaluationHookMetaData = GetEvaluationHookMetaData())
743   Если (EvaluationHookMetaData->ContainsInstanceHandle(RootInstanceHandle))
745     Возвращает true
749 Цикл — for (int32 Index = WeakExternalCaptureSources.Num()-1; Index >= 0; --Index)
751   Объявляет — TSharedPtr<IPreAnimatedCaptureSource> MetaData = WeakExternalCaptureSources[Index].Pin();
752   Если (MetaData && MetaData->ContainsInstanceHandle(RootInstanceHandle))
754     Возвращает true
758 Возвращает false
```

<a id="sym-1469174"></a>

## UE::MovieScene::FPreAnimatedStateExtension::HandleMetaDataToRemove

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 761 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::HandleMetaDataToRemove(const FRestoreStateParams & Params,TArrayView<FPreAnimatedStateMetaData> MetaDataToRemove,FContributionRemover RemoveFunc)
```

AST · строки 761–828

```
764 Перебор — for (const FPreAnimatedStateMetaData& MetaData : MetaDataToRemove)
766   Объявляет — FAggregatePreAnimatedStateMetaData* Aggregate = FindMetaData(MetaData.Entry);
767   Если (ensure(Aggregate))
769     Объявляет — const int32 TotalNum = --Aggregate->NumContributors;
770     Если (MetaData.bWantsRestoreState)
772       Операция — --Aggregate->NumRestoreContributors
775     Если (TotalNum == 0)
777       Записывает в Aggregate->bWantedRestore значение false
778       Записывает в Aggregate->TerminalInstanceHandle значение MetaData.RootInstanceHandle
784 Цикл — for (int32 Index = 0; Index < GroupMetaData.GetMaxIndex(); ++Index)
786   Если (!GroupMetaData.IsAllocated(Index))
788     Переходит к следующей итерации — continue;
791   Объявляет — FPreAnimatedGroupMetaData& Group = GroupMetaData[Index];
793   Цикл — for (int32 AggregateIndex = Group.AggregateMetaData.Num() - 1; AggregateIndex >= 0; --AggregateIndex)
795     Объявляет — FAggregatePreAnimatedStateMetaData& Aggregate = Group.AggregateMetaData[AggregateIndex];
796     Если (Aggregate.NumContributors == 0 && (!Aggregate.TerminalInstanceHandle.IsValid() || Aggregate.TerminalInstanceHandle == Params.TerminalInstanceHandle))
798       Объявляет — TSharedPtr<IPreAnimatedStorage> Storage = GetStorageChecked(Aggregate.ValueHandle.TypeID);
799       Вызывает RemoveFunc(*Storage.Get(), Aggregate.ValueHandle.StorageIndex)
801       Вызывает Group.AggregateMetaData.RemoveAt(AggregateIndex, EAllowShrinking::No)
804     Если (Group.AggregateMetaData.Num() == 0)
807       Вызывает Group.GroupManagerPtr->OnGroupDestroyed(Index)
808       Вызывает GroupMetaData.RemoveAt(Index)
813 Цикл — for (auto UngroupedIt = UngroupedMetaData.CreateIterator(); UngroupedIt; ++UngroupedIt)
815   Объявляет — FAggregatePreAnimatedStateMetaData& Aggregate = UngroupedIt.Value();
816   Если (Aggregate.NumContributors == 0 && (!Aggregate.TerminalInstanceHandle.IsValid() || Aggregate.TerminalInstanceHandle == Params.TerminalInstanceHandle))
818     Объявляет — TSharedPtr<IPreAnimatedStorage> Storage = GetStorageChecked(Aggregate.ValueHandle.TypeID);
819     Вызывает RemoveFunc(*Storage.Get(), Aggregate.ValueHandle.StorageIndex)
821     Вызывает UngroupedIt.RemoveCurrent()
825 Вызывает GroupMetaData.Shrink()
827 Записывает в bEntriesInvalidated значение true
```

<a id="sym-1469175"></a>

## UE::MovieScene::FPreAnimatedStateExtension::HasActiveCaptureSource

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 830 · function

```
bool UE::MovieScene::FPreAnimatedStateExtension::HasActiveCaptureSource() const
```

AST · строки 830–836

```
832 Объявляет — FScopedPreAnimatedCaptureSource* CaptureSource = FScopedPreAnimatedCaptureSource::GetCaptureSourcePtr();
833 Вызывает ensureMsgf(!CaptureSource || CaptureSource->WeakLinker.Get() == Linker, TEXT("The current capture source is related to a different linker. Are you missing setting a scope capture source?"))
835 Возвращает (CaptureSource && CaptureSource->bWantsRestoreState)
```

<a id="sym-1469176"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AddSourceMetaData

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 838 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::AddSourceMetaData(const UE::MovieScene::FPreAnimatedStateEntry & Entry)
```

AST · строки 838–858

```
840 Объявляет — using namespace UE::MovieScene;
842 Объявляет — FScopedPreAnimatedCaptureSource* CaptureSource = FScopedPreAnimatedCaptureSource::GetCaptureSourcePtr();
843 Вызывает ensureMsgf(!CaptureSource || CaptureSource->WeakLinker.Get() == Linker, TEXT("The current capture source is related to a different linker. Are you missing setting a scope capture source?"))
845 Если (!CaptureSource)
847   Вызывает EnsureMetaData(Entry)
849 Иначе
851   Объявляет — FPreAnimatedStateMetaData MetaData;
852   Записывает в MetaData.Entry значение Entry
853   Записывает в MetaData.RootInstanceHandle значение CaptureSource->GetRootInstanceHandle(Linker)
854   Записывает в MetaData.bWantsRestoreState значение CaptureSource->bWantsRestoreState
856   Вызывает CaptureSource->BeginTracking(MetaData, Linker)
```

<a id="sym-1469177"></a>

## UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 860 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedState(UObject & InObject,FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedTokenProducer & Producer)
```

AST · строки 860–866

```
862 Если (HasActiveCaptureSource() || IsCapturingGlobalState())
864   Вызывает SavePreAnimatedStateDirectly(InObject, InTokenType, Producer)
```

<a id="sym-1469178"></a>

## UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedStateDirectly

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 868 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedStateDirectly(UObject & InObject,FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedTokenProducer & Producer)
```

AST · строки 868–897

```
870 Объявляет — TSharedPtr<FAnimTypePreAnimatedStateObjectStorage> ObjectStorage = WeakGenericObjectStorage.Pin();
871 Если (!ObjectStorage)
873   Записывает в ObjectStorage значение GetOrCreateStorage<FAnimTypePreAnimatedStateObjectStorage>()
874   Записывает в WeakGenericObjectStorage значение ObjectStorage
877 Объявляет — FPreAnimatedStateEntry Entry = ObjectStorage->MakeEntry(&InObject, InTokenType);
878 Объявляет — FPreAnimatedStorageIndex StorageIndex = Entry.ValueHandle.StorageIndex;
880 Вызывает AddSourceMetaData(Entry)
882 Объявляет — EPreAnimatedStorageRequirement StorageRequirement = GetStorageRequirement(Entry);
883 Если (!ObjectStorage->IsStorageRequirementSatisfied(StorageIndex, StorageRequirement))
885   Объявляет — IMovieScenePreAnimatedTokenPtr Token = Producer.CacheExistingState(InObject);
886   Если (Token.IsValid())
888     Объявляет — const bool bHasEverAninmated = ObjectStorage->HasEverAnimated(StorageIndex);
889     Если (!bHasEverAninmated)
891       Вызывает Producer.InitializeObjectForAnimation(InObject)
894     Вызывает ObjectStorage->AssignPreAnimatedValue(StorageIndex, StorageRequirement, MoveTemp(Token))
```

<a id="sym-1469179"></a>

## UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 899 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedState(FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedGlobalTokenProducer & Producer)
```

AST · строки 899–905

```
901 Если (HasActiveCaptureSource() || IsCapturingGlobalState())
903   Вызывает SavePreAnimatedStateDirectly(InTokenType, Producer)
```

<a id="sym-1469180"></a>

## UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedStateDirectly

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 907 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::SavePreAnimatedStateDirectly(FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedGlobalTokenProducer & Producer)
```

AST · строки 907–938

```
909 Объявляет — using namespace UE::MovieScene;
911 Объявляет — TSharedPtr<FAnimTypePreAnimatedStateRootStorage> RootStorage = WeakGenericRootStorage.Pin();
912 Если (!RootStorage)
914   Записывает в RootStorage значение GetOrCreateStorage<FAnimTypePreAnimatedStateRootStorage>()
915   Записывает в WeakGenericRootStorage значение RootStorage
918 Объявляет — FPreAnimatedStateEntry Entry = RootStorage->MakeEntry(InTokenType);
919 Объявляет — FPreAnimatedStorageIndex StorageIndex = Entry.ValueHandle.StorageIndex;
921 Вызывает AddSourceMetaData(Entry)
923 Объявляет — EPreAnimatedStorageRequirement StorageRequirement = GetStorageRequirement(Entry);
924 Если (!RootStorage->IsStorageRequirementSatisfied(StorageIndex, StorageRequirement))
926   Объявляет — IMovieScenePreAnimatedGlobalTokenPtr Token = Producer.CacheExistingState();
927   Если (Token.IsValid())
929     Объявляет — const bool bHasEverAninmated = RootStorage->HasEverAnimated(StorageIndex);
930     Если (!bHasEverAninmated)
932       Вызывает Producer.InitializeForAnimation()
935     Вызывает RootStorage->AssignPreAnimatedValue(StorageIndex, StorageRequirement, MoveTemp(Token))
```

<a id="sym-1469181"></a>

## UE::MovieScene::FPreAnimatedStateExtension::AddReferencedObjects

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 940 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::AddReferencedObjects(UMovieSceneEntitySystemLinker *,FReferenceCollector & ReferenceCollector)
```

AST · строки 940–946

```
942 Перебор — for (TPair<FPreAnimatedStorageID, TSharedPtr<IPreAnimatedStorage>>& Pair : StorageImplementations)
944   Вызывает Pair.Value->AddReferencedObjects(ReferenceCollector)
```

<a id="sym-1469182"></a>

## UE::MovieScene::FPreAnimatedStateExtension::OnObjectsReplaced

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateExtension.cpp, строка 948 · function

```
void UE::MovieScene::FPreAnimatedStateExtension::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 948–955

```
950 Объявляет — TSharedPtr<FPreAnimatedObjectGroupManager> ObjectGroupManager = FindGroupManager<FPreAnimatedObjectGroupManager>();
951 Если (ObjectGroupManager)
953   Вызывает ObjectGroupManager->OnObjectsReplaced(ReplacementMap)
```

<a id="sym-1469183"></a>

## UE::MovieScene::FPreAnimatedTrackerParams::FPreAnimatedTrackerParams

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieScenePreAnimatedStateStorage.cpp, строка 15 · function

```
UE::MovieScene::FPreAnimatedTrackerParams::FPreAnimatedTrackerParams(FEntityAllocationProxy Item)
```

AST · строки 15–19

```
17 Записывает в Num значение Item.GetAllocation()->Num()
18 Записывает в bWantsRestoreState значение Item.GetAllocationType().Contains(FBuiltInComponentTypes::Get()->Tags.RestoreState)
```

<a id="sym-1469184"></a>

## UE::MovieScene::FRestoreStateParams::GetTerminalPlayer

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieSceneRestoreStateParams.cpp, строка 15 · function

```
IMovieScenePlayer * UE::MovieScene::FRestoreStateParams::GetTerminalPlayer() const
```

AST · строки 15–25

```
17 Если (Linker && TerminalInstanceHandle.IsValid())
19   Объявляет — const FSequenceInstance& Instance = Linker->GetInstanceRegistry()->GetInstance(TerminalInstanceHandle);
20   Возвращает UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(Instance.GetSharedPlaybackState())
23 Вызывает ensureAlways(false)
24 Возвращает nullptr
```

<a id="sym-1469185"></a>

## UE::MovieScene::FRestoreStateParams::GetTerminalPlaybackState

Source/Runtime/MovieScene/Private/Evaluation/PreAnimatedState/MovieSceneRestoreStateParams.cpp, строка 27 · function

```
TSharedPtr<FSharedPlaybackState> UE::MovieScene::FRestoreStateParams::GetTerminalPlaybackState() const
```

AST · строки 27–37

```
29 Если (Linker && TerminalInstanceHandle.IsValid())
31   Объявляет — const FSequenceInstance& TerminalInstance = Linker->GetInstanceRegistry()->GetInstance(TerminalInstanceHandle);
32   Возвращает TerminalInstance.GetSharedPlaybackState().ToSharedPtr()
35 Вызывает ensureAlways(false)
36 Возвращает nullptr
```

<a id="sym-1469186"></a>

## UE::MovieScene::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY

Source/Runtime/MovieScene/Private/Evaluation/SequenceDirectorPlaybackCapability.cpp, строка 13 · function

```
UE::MovieScene::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY(FSequenceDirectorPlaybackCapability)
```

Возвращает результат TEXT с аргументами "FSequenceDirectorPlaybackCapability". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13–18

```
17 Возвращает TEXT("FSequenceDirectorPlaybackCapability")
```

<a id="sym-1469187"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::FDirectorInstanceCache::AddReferencedObjects

Source/Runtime/MovieScene/Private/Evaluation/SequenceDirectorPlaybackCapability.cpp, строка 20 · function

```
void UE::MovieScene::FSequenceDirectorPlaybackCapability::FDirectorInstanceCache::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 20–26

```
22 Перебор — for (auto& Pair : DirectorInstances)
24   Вызывает Collector.AddReferencedObject(Pair.Value)
```

<a id="sym-1469188"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::ResetDirectorInstances

Source/Runtime/MovieScene/Private/Evaluation/SequenceDirectorPlaybackCapability.cpp, строка 28 · function

```
void UE::MovieScene::FSequenceDirectorPlaybackCapability::ResetDirectorInstances()
```

AST · строки 28–35

```
30 Если (Cache)
32   Вызывает Cache->DirectorInstances.Reset()
34 Вызывает WeakCache.Reset()
```

<a id="sym-1469189"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::InvalidateCachedData

Source/Runtime/MovieScene/Private/Evaluation/SequenceDirectorPlaybackCapability.cpp, строка 37 · function

```
void UE::MovieScene::FSequenceDirectorPlaybackCapability::InvalidateCachedData(UMovieSceneEntitySystemLinker * Linker)
```

Передаёт управление ResetDirectorInstances без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает ResetDirectorInstances()
```

<a id="sym-1469190"></a>

## UE::MovieScene::FSequenceDirectorPlaybackCapability::GetOrCreateDirectorInstance

Source/Runtime/MovieScene/Private/Evaluation/SequenceDirectorPlaybackCapability.cpp, строка 42 · function

```
UObject * UE::MovieScene::FSequenceDirectorPlaybackCapability::GetOrCreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceIDRef SequenceID)
```

AST · строки 42–96

```
44 Если (bUseStrongCache && !Cache)
46   Записывает в Cache значение MakeUnique<FDirectorInstanceCache>()
49 Объявляет — UObject* ExistingDirectorInstance = bUseStrongCache ? Cache->DirectorInstances.FindRef(SequenceID).Get() : WeakCache.FindRef(SequenceID).Get();
52 Ветка препроцессора — #if WITH_EDITOR
53   Если (ExistingDirectorInstance)
56     Объявляет — UClass* DirectorClass = ExistingDirectorInstance->GetClass();
57     Если (!DirectorClass || DirectorClass->HasAnyClassFlags(CLASS_NewerVersionExists))
59       Записывает в ExistingDirectorInstance значение nullptr
63 Если (ExistingDirectorInstance)
65   Возвращает ExistingDirectorInstance
68 Объявляет — UObject* NewDirectorInstance = nullptr;
69 Если (SequenceID == MovieSceneSequenceID::Root)
71   Если (UMovieSceneSequence* Sequence = SharedPlaybackState->GetRootSequence())
73     Записывает в NewDirectorInstance значение Sequence->CreateDirectorInstance(SharedPlaybackState, SequenceID)
76 Иначе
76   Если (const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy())
78     Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy->FindSubData(SequenceID);
79     Вызывает check(SubData)
80     Записывает в NewDirectorInstance значение SubData->GetSequence()->CreateDirectorInstance(SharedPlaybackState, SequenceID)
83 Если (NewDirectorInstance)
85   Если (bUseStrongCache)
87     Вызывает Cache->DirectorInstances.Add(SequenceID, NewDirectorInstance)
89   Иначе
91     Вызывает WeakCache.Add(SequenceID, NewDirectorInstance)
95 Возвращает NewDirectorInstance
```

<a id="sym-1469191"></a>

## IMovieSceneEasingFunction::EvaluateWith

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 8 · function

```
float IMovieSceneEasingFunction::EvaluateWith(const TScriptInterface<IMovieSceneEasingFunction> & ScriptInterface,float Time)
```

AST · строки 8–11

```
10 Возвращает ScriptInterface.GetInterface() ? ScriptInterface->Evaluate(Time) : Execute_OnEvaluate(ScriptInterface.GetObject(), Time)
```

<a id="sym-1469192"></a>

## UMovieSceneBuiltInEasingFunction::UMovieSceneBuiltInEasingFunction

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 13 · function

```
UMovieSceneBuiltInEasingFunction::UMovieSceneBuiltInEasingFunction(const FObjectInitializer & Initiailizer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(Initiailizer)
16 Записывает в Type значение EMovieSceneBuiltInEasing::Linear
```

<a id="sym-1469193"></a>

## Impl::SinOut

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 21 · function

```
float Impl::SinOut(float InTime)
```

Возвращает результат FMath::Sin с аргументами .5f*PI*InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FMath::Sin(.5f*PI*InTime)
```

<a id="sym-1469194"></a>

## Impl::SinIn

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 25 · function

```
float Impl::SinIn(float InTime)
```

AST · строки 25–28

```
27 Возвращает 1.f - SinOut(1.f - InTime)
```

<a id="sym-1469195"></a>

## Impl::PowIn

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 29 · function

```
float Impl::PowIn(float InTime,float Power)
```

Возвращает результат FMath::Pow с аргументами InTime, Power. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FMath::Pow(InTime, Power)
```

<a id="sym-1469196"></a>

## Impl::PowOut

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 33 · function

```
float Impl::PowOut(float InTime,float Power)
```

AST · строки 33–36

```
35 Возвращает 1.f - FMath::Pow(1.f - InTime, Power)
```

<a id="sym-1469197"></a>

## Impl::ExpIn

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 37 · function

```
float Impl::ExpIn(float InTime)
```

AST · строки 37–40

```
39 Возвращает FMath::Pow(2, 10*(InTime - 1.f))
```

<a id="sym-1469198"></a>

## Impl::ExpOut

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 41 · function

```
float Impl::ExpOut(float InTime)
```

AST · строки 41–44

```
43 Возвращает 1.f - ExpIn(1.f - InTime)
```

<a id="sym-1469199"></a>

## Impl::CircIn

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 45 · function

```
float Impl::CircIn(float InTime)
```

AST · строки 45–48

```
47 Возвращает 1.f-FMath::Sqrt(1-InTime*InTime)
```

<a id="sym-1469200"></a>

## Impl::CircOut

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 49 · function

```
float Impl::CircOut(float InTime)
```

AST · строки 49–52

```
51 Возвращает 1.f - CircIn(1.f - InTime)
```

<a id="sym-1469201"></a>

## UMovieSceneBuiltInEasingFunction::Evaluate

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 55 · function

```
float UMovieSceneBuiltInEasingFunction::Evaluate(float Interp) const
```

AST · строки 55–100

```
57 Объявляет — using namespace Impl;
60 Объявляет — const float InTime = Interp * 2.f;
61 Объявляет — const float OutTime = (Interp - .5f) * 2.f;
63 Выбор ветви — switch (Type)
65   Ветка EMovieSceneBuiltInEasing::SinIn
65     Возвращает SinIn(Interp)
66   Ветка EMovieSceneBuiltInEasing::SinOut
66     Возвращает SinOut(Interp)
67   Ветка EMovieSceneBuiltInEasing::SinInOut
67     Возвращает InTime < 1.f ? .5f*SinIn(InTime) : .5f + .5f*SinOut(OutTime)
69   Ветка EMovieSceneBuiltInEasing::QuadIn
69     Возвращает PowIn(Interp,2)
70   Ветка EMovieSceneBuiltInEasing::QuadOut
70     Возвращает PowOut(Interp,2)
71   Ветка EMovieSceneBuiltInEasing::QuadInOut
71     Возвращает InTime < 1.f ? .5f*PowIn(InTime,2) : .5f + .5f*PowOut(OutTime,2)
73   Ветка EMovieSceneBuiltInEasing::Cubic
73     Возвращает FMath::Clamp<float>(FMath::CubicInterp<float>(0.f, 0.f, 1.f, 0.f, Interp), 0.f, 1.f)
74   Ветка EMovieSceneBuiltInEasing::CubicIn
74     Возвращает PowIn(Interp,3)
75   Ветка EMovieSceneBuiltInEasing::CubicOut
75     Возвращает PowOut(Interp,3)
76   Ветка EMovieSceneBuiltInEasing::CubicInOut
76     Возвращает InTime < 1.f ? .5f*PowIn(InTime,3) : .5f + .5f*PowOut(OutTime,3)
78   Ветка EMovieSceneBuiltInEasing::HermiteCubicInOut
78     Возвращает FMath::Clamp<float>(FMath::SmoothStep(0.0f, 1.0f, Interp), 0.0f, 1.0f)
80   Ветка EMovieSceneBuiltInEasing::QuartIn
80     Возвращает PowIn(Interp,4)
81   Ветка EMovieSceneBuiltInEasing::QuartOut
81     Возвращает PowOut(Interp,4)
82   Ветка EMovieSceneBuiltInEasing::QuartInOut
82     Возвращает InTime < 1.f ? .5f*PowIn(InTime,4) : .5f + .5f*PowOut(OutTime,4)
84   Ветка EMovieSceneBuiltInEasing::QuintIn
84     Возвращает PowIn(Interp,5)
85   Ветка EMovieSceneBuiltInEasing::QuintOut
85     Возвращает PowOut(Interp,5)
86   Ветка EMovieSceneBuiltInEasing::QuintInOut
86     Возвращает InTime < 1.f ? .5f*PowIn(InTime,5) : .5f + .5f*PowOut(OutTime,5)
88   Ветка EMovieSceneBuiltInEasing::ExpoIn
88     Возвращает ExpIn(Interp)
89   Ветка EMovieSceneBuiltInEasing::ExpoOut
89     Возвращает ExpOut(Interp)
90   Ветка EMovieSceneBuiltInEasing::ExpoInOut
90     Возвращает InTime < 1.f ? .5f*ExpIn(InTime) : .5f + .5f*ExpOut(OutTime)
92   Ветка EMovieSceneBuiltInEasing::CircIn
92     Возвращает CircIn(Interp)
93   Ветка EMovieSceneBuiltInEasing::CircOut
93     Возвращает CircOut(Interp)
94   Ветка EMovieSceneBuiltInEasing::CircInOut
94     Возвращает InTime < 1.f ? .5f*CircIn(InTime) : .5f + .5f*CircOut(OutTime)
96   Ветка EMovieSceneBuiltInEasing::Linear
97   Ветка default
98     Возвращает Interp
```

<a id="sym-1469202"></a>

## UMovieSceneEasingExternalCurve::Evaluate

Source/Runtime/MovieScene/Private/Generators/MovieSceneEasingCurves.cpp, строка 102 · function

```
float UMovieSceneEasingExternalCurve::Evaluate(float InTime) const
```

AST · строки 102–105

```
104 Возвращает Curve ? Curve->GetFloatValue(InTime) : 0.f
```

<a id="sym-1469203"></a>

## UE::MovieScene::IRetimingInterface::RemapTime

Source/Runtime/MovieScene/Private/IMovieSceneRetimingInterface.cpp, строка 10 · function

```
FFrameNumber UE::MovieScene::IRetimingInterface::RemapTime(FFrameNumber InTime) const
```

AST · строки 10–13

```
12 Возвращает RemapTime(FFrameTime(InTime)).RoundToFrame()
```

<a id="sym-1469204"></a>

## UE::MovieScene::FFrameRateRetiming::FFrameRateRetiming

Source/Runtime/MovieScene/Private/IMovieSceneRetimingInterface.cpp, строка 15 · function

```
UE::MovieScene::FFrameRateRetiming::FFrameRateRetiming(FFrameRate InSourceRate,FFrameRate InDestinationRate)
```

AST · строки 15–18

```
16 Инициализирует — : SourceRate(InSourceRate) , DestinationRate(InDestinationRate)
18 Пустое тело функции.
```

<a id="sym-1469205"></a>

## UE::MovieScene::FFrameRateRetiming::GetScale

Source/Runtime/MovieScene/Private/IMovieSceneRetimingInterface.cpp, строка 20 · function

```
double UE::MovieScene::FFrameRateRetiming::GetScale() const
```

AST · строки 20–23

```
22 Возвращает DestinationRate.AsInterval() / SourceRate.AsInterval()
```

<a id="sym-1469206"></a>

## UE::MovieScene::FFrameRateRetiming::RemapTime

Source/Runtime/MovieScene/Private/IMovieSceneRetimingInterface.cpp, строка 25 · function

```
FFrameTime UE::MovieScene::FFrameRateRetiming::RemapTime(FFrameTime InTime) const
```

Возвращает результат ConvertFrameTime с аргументами InTime, SourceRate, DestinationRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает ConvertFrameTime(InTime, SourceRate, DestinationRate)
```

<a id="sym-1469207"></a>

## UE::MovieScene::FFrameRateRetiming::RecurseInto

Source/Runtime/MovieScene/Private/IMovieSceneRetimingInterface.cpp, строка 30 · function

```
TUniquePtr<IRetimingInterface> UE::MovieScene::FFrameRateRetiming::RecurseInto(UMovieScene * InMovieScene) const
```

AST · строки 30–33

```
32 Возвращает MakeUnique<FFrameRateRetiming>(InMovieScene->GetTickResolution(), DestinationRate)
```

<a id="sym-1469208"></a>

## UE::MovieScene::FFrameRateRetiming::Begin

Source/Runtime/MovieScene/Private/IMovieSceneRetimingInterface.cpp, строка 35 · function

```
void UE::MovieScene::FFrameRateRetiming::Begin(UMovieScene * InMovieScene) const
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-1469209"></a>

## UE::MovieScene::FFrameRateRetiming::End

Source/Runtime/MovieScene/Private/IMovieSceneRetimingInterface.cpp, строка 40 · function

```
void UE::MovieScene::FFrameRateRetiming::End(UMovieScene * InMovieScene) const
```

Передаёт управление InMovieScene->SetTickResolutionDirectly с аргументами DestinationRate. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает InMovieScene->SetTickResolutionDirectly(DestinationRate)
```

<a id="sym-1469210"></a>

## UNodeAndChannelMappings::UNodeAndChannelMappings

Source/Runtime/MovieScene/Private/INodeAndChannelMappings.cpp, строка 6 · function

```
UNodeAndChannelMappings::UNodeAndChannelMappings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–9

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-1469211"></a>

## UE::MovieScene::ShotMetaDataDetail::ParseAssetTag

Source/Runtime/MovieScene/Private/MetaData/MovieSceneShotMetaData.cpp, строка 16 · function

```
bool UE::MovieScene::ShotMetaDataDetail::ParseAssetTag(const FAssetData & InAssetData,FName InTag,TTagValue & Value)
```

AST · строки 16–29

```
18 Объявляет — FString StringValue;
19 Вызывает InAssetData.GetTagValue(InTag, StringValue)
22 Если (StringValue.IsNumeric())
24   Записывает в Value значение static_cast<TTagValue>(FCString::Atoi(*StringValue))
25   Возвращает true
28 Возвращает false
```

<a id="sym-1469212"></a>

## UE::MovieScene::ShotMetaDataDetail::ConvertBoolToYesNoString

Source/Runtime/MovieScene/Private/MetaData/MovieSceneShotMetaData.cpp, строка 31 · function

```
const TCHAR * UE::MovieScene::ShotMetaDataDetail::ConvertBoolToYesNoString(bool bInValue)
```

AST · строки 31–34

```
33 Возвращает bInValue ? TEXT("Yes") : TEXT("No")
```

<a id="sym-1469213"></a>

## UE::MovieScene::ShotMetaDataDetail::ParseAssetTag

Source/Runtime/MovieScene/Private/MetaData/MovieSceneShotMetaData.cpp, строка 38 · function

```
bool UE::MovieScene::ShotMetaDataDetail::ParseAssetTag(const FAssetData & InAssetData,FName InTag,bool & Value)
```

AST · строки 38–64

```
40 Объявляет — FString StringValue;
41 Вызывает InAssetData.GetTagValue(InTag, StringValue)
44 Если (StringValue == ConvertBoolToYesNoString(true))
46   Записывает в Value значение true
47   Возвращает true
49 Если (StringValue == ConvertBoolToYesNoString(false))
51   Записывает в Value значение false
52   Возвращает true
56 Если (StringValue.IsNumeric())
59   Записывает в Value значение static_cast<bool>(FCString::Atoi(*StringValue))
60   Возвращает true
63 Возвращает false
```

<a id="sym-1469214"></a>

## UMovieSceneShotMetaData::GetIsNoGoodByAssetData

Source/Runtime/MovieScene/Private/MetaData/MovieSceneShotMetaData.cpp, строка 73 · function

```
bool UMovieSceneShotMetaData::GetIsNoGoodByAssetData(const FAssetData & InAssetData,bool & bOutNoGood)
```

Возвращает результат UE::MovieScene::ShotMetaDataDetail::ParseAssetTag с аргументами InAssetData, AssetRegistryTag_bIsNoGood, bOutNoGood. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает UE::MovieScene::ShotMetaDataDetail::ParseAssetTag(InAssetData, AssetRegistryTag_bIsNoGood, bOutNoGood)
```

<a id="sym-1469215"></a>

## UMovieSceneShotMetaData::GetIsFlaggedByAssetData

Source/Runtime/MovieScene/Private/MetaData/MovieSceneShotMetaData.cpp, строка 78 · function

```
bool UMovieSceneShotMetaData::GetIsFlaggedByAssetData(const FAssetData & InAssetData,bool & bOutIsFlagged)
```

Возвращает результат UE::MovieScene::ShotMetaDataDetail::ParseAssetTag с аргументами InAssetData, AssetRegistryTag_bIsFlagged, bOutIsFlagged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает UE::MovieScene::ShotMetaDataDetail::ParseAssetTag(InAssetData, AssetRegistryTag_bIsFlagged, bOutIsFlagged)
```

<a id="sym-1469216"></a>

## UMovieSceneShotMetaData::GetIsRecordedByAssetData

Source/Runtime/MovieScene/Private/MetaData/MovieSceneShotMetaData.cpp, строка 83 · function

```
bool UMovieSceneShotMetaData::GetIsRecordedByAssetData(const FAssetData & InAssetData,bool & bOutIsRecorded)
```

Возвращает результат UE::MovieScene::ShotMetaDataDetail::ParseAssetTag с аргументами InAssetData, AssetRegistryTag_bIsRecorded, bOutIsRecorded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает UE::MovieScene::ShotMetaDataDetail::ParseAssetTag(InAssetData, AssetRegistryTag_bIsRecorded, bOutIsRecorded)
```

<a id="sym-1469217"></a>

## UMovieSceneShotMetaData::GetIsSubSequenceByAssetData

Source/Runtime/MovieScene/Private/MetaData/MovieSceneShotMetaData.cpp, строка 88 · function

```
bool UMovieSceneShotMetaData::GetIsSubSequenceByAssetData(const FAssetData & InAssetData,bool & bOutIsSubSequence)
```

Возвращает результат UE::MovieScene::ShotMetaDataDetail::ParseAssetTag с аргументами InAssetData, AssetRegistryTag_bIsSubSequence, bOutIsSubSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает UE::MovieScene::ShotMetaDataDetail::ParseAssetTag(InAssetData, AssetRegistryTag_bIsSubSequence, bOutIsSubSequence)
```

<a id="sym-1469218"></a>

## UMovieSceneShotMetaData::GetFavoriteRatingByAssetData

Source/Runtime/MovieScene/Private/MetaData/MovieSceneShotMetaData.cpp, строка 93 · function

```
bool UMovieSceneShotMetaData::GetFavoriteRatingByAssetData(const FAssetData & InAssetData,int32 & OutFavoriteRating)
```

Возвращает результат UE::MovieScene::ShotMetaDataDetail::ParseAssetTag с аргументами InAssetData, AssetRegistryTag_FavoriteRating, OutFavoriteRating. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает UE::MovieScene::ShotMetaDataDetail::ParseAssetTag(InAssetData, AssetRegistryTag_FavoriteRating, OutFavoriteRating)
```

<a id="sym-1469219"></a>

## UMovieSceneShotMetaData::ExtendAssetRegistryTags

Source/Runtime/MovieScene/Private/MetaData/MovieSceneShotMetaData.cpp, строка 98 · function

```
void UMovieSceneShotMetaData::ExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 98–122

```
100 Объявляет — using namespace UE::MovieScene::ShotMetaDataDetail;
102 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_bIsNoGood, bIsNoGood.IsSet() ? ConvertBoolToYesNoString(*bIsNoGood) : TEXT(""), FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None ))
106 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_bIsFlagged, bIsFlagged.IsSet() ? ConvertBoolToYesNoString(*bIsFlagged) : TEXT(""), FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None ))
110 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_bIsRecorded, bIsRecorded.IsSet() ? ConvertBoolToYesNoString(*bIsRecorded) : TEXT(""), FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None ))
114 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_bIsSubSequence, bIsSubSequence.IsSet() ? ConvertBoolToYesNoString(*bIsSubSequence) : TEXT(""), FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None ))
118 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_FavoriteRating, FavoriteRating.IsSet() ? FString::FromInt(*FavoriteRating) : TEXT(""), FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None ))
```

<a id="sym-1469220"></a>

## UMovieSceneShotMetaData::ExtendAssetRegistryTagMetaData

Source/Runtime/MovieScene/Private/MetaData/MovieSceneShotMetaData.cpp, строка 125 · function

```
void UMovieSceneShotMetaData::ExtendAssetRegistryTagMetaData(TMap<FName,UObject::FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 125–147

```
127 Вызывает OutMetadata.Add(AssetRegistryTag_bIsNoGood, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("IsNoGood.Label", "Is No Good")) .SetTooltip(LOCTEXT("IsNoGood.Description", "Whether this shot does not fulfill your requirements.")) )
131 Вызывает OutMetadata.Add(AssetRegistryTag_bIsFlagged, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("IsFlagged.Label", "Is Flagged")) .SetTooltip(LOCTEXT("IsFlagged.Description", "Whether this shot was highlighted")) )
135 Вызывает OutMetadata.Add(AssetRegistryTag_bIsRecorded, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("IsRecorded.Label", "Is Recorded")) .SetTooltip(LOCTEXT("IsRecorded.Description", "If this sequence was recorded.")) )
139 Вызывает OutMetadata.Add(AssetRegistryTag_bIsSubSequence, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("IsSubSequence.Label", "Is SubSequence")) .SetTooltip(LOCTEXT("IsSubSequence.Description", "If this was recorded as a subsequence.")) )
143 Вызывает OutMetadata.Add(AssetRegistryTag_FavoriteRating, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("FavoriteRating.Label", "Rating")) .SetTooltip(LOCTEXT("FavoriteRating.Description", "A star rating, usually ranging 1-3 and 0 meaning no rating, yet.")) )
```

<a id="sym-1469221"></a>

## GetMaxUpperBound

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 27 · function

```
TOptional<TRangeBound<FFrameNumber>> GetMaxUpperBound(const UMovieSceneTrack * Track)
```

AST · строки 27–42

```
29 Объявляет — TOptional<TRangeBound<FFrameNumber>> MaxBound;
32 Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
34   Объявляет — TRangeBound<FFrameNumber> SectionUpper = Section->GetRange().GetUpperBound();
35   Если (SectionUpper.IsClosed())
37     Записывает в MaxBound значение TRangeBound<FFrameNumber>::MaxUpper(MaxBound.Get(SectionUpper), SectionUpper)
41 Возвращает MaxBound
```

<a id="sym-1469222"></a>

## UMovieScene::IsTrackClassAllowed

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 55 · function

```
bool UMovieScene::IsTrackClassAllowed(UClass * InClass)
```

AST · строки 55–63

```
57 Если (IsTrackClassAllowedEvent.IsBound() && !IsTrackClassAllowedEvent.Execute(InClass))
59   Возвращает false
62 Возвращает true
```

<a id="sym-1469223"></a>

## UMovieScene::IsCustomBindingClassAllowed

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 65 · function

```
bool UMovieScene::IsCustomBindingClassAllowed(UClass * InClass)
```

AST · строки 65–73

```
67 Если (IsCustomBindingClassAllowedEvent.IsBound() && !IsCustomBindingClassAllowedEvent.Execute(InClass))
69   Возвращает false
72 Возвращает true
```

<a id="sym-1469224"></a>

## UMovieScene::IsConditionClassAllowed

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 75 · function

```
bool UMovieScene::IsConditionClassAllowed(const UClass * InClass)
```

AST · строки 75–83

```
77 Если (IsConditionClassAllowedEvent.IsBound() && !IsConditionClassAllowedEvent.Execute(InClass))
79   Возвращает false
82 Возвращает true
```

<a id="sym-1469225"></a>

## UMovieScene::UMovieScene

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 87 · function

```
UMovieScene::UMovieScene(const FObjectInitializer & ObjectInitializer)
```

AST · строки 87–115

```
88 Инициализирует — : Super(ObjectInitializer)
90 Записывает в EvaluationType значение EMovieSceneEvaluationType::WithSubFrames
91 Записывает в ClockSource значение EUpdateClockSource::Tick
93 Если (!HasAnyFlags(RF_ClassDefaultObject) && GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::FloatToIntConversion)
95   Записывает в TickResolution значение GetLegacyConversionFrameRate()
98 Ветка препроцессора — #if WITH_EDITORONLY_DATA
99   Записывает в bReadOnly значение false
100   Записывает в bPlaybackRangeLocked значение false
101   Записывает в bMarkedFramesLocked значение false
102   Записывает в PlaybackRange.MigrationDefault значение FFloatRange::Empty()
103   Записывает в EditorData.WorkingRange_DEPRECATED значение EditorData.ViewRange_DEPRECATED = TRange<float>::Empty()
105   Записывает в bForceFixedFrameIntervalPlayback_DEPRECATED значение false
106   Записывает в FixedFrameInterval_DEPRECATED значение 0.0f
108   Записывает в NodeGroupCollection значение CreateEditorOnlyDefaultSubobject<UMovieSceneNodeGroupCollection>("NodeGroupCollection")
110   Записывает в InTime_DEPRECATED значение FLT_MAX
111   Записывает в OutTime_DEPRECATED значение -FLT_MAX
112   Записывает в StartTime_DEPRECATED значение FLT_MAX
113   Записывает в EndTime_DEPRECATED значение -FLT_MAX
```

<a id="sym-1469226"></a>

## UMovieScene::IsPostLoadThreadSafe

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 117 · function

```
bool UMovieScene::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–120

```
119 Возвращает true
```

<a id="sym-1469227"></a>

## UMovieScene::PostInitProperties

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 122 · function

```
void UMovieScene::PostInitProperties()
```

AST · строки 122–127

```
124 Вызывает SetFlags(RF_Transactional)
126 Вызывает Super::PostInitProperties()
```

<a id="sym-1469228"></a>

## UMovieScene::PostLoad

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 129 · function

```
void UMovieScene::PostLoad()
```

AST · строки 129–155

```
131 Вызывает SortMarkedFrames()
133 Ветка препроцессора — #if WITH_EDITORONLY_DATA
135   Если (!CustomClockSourcePath_DEPRECATED.IsNull())
137     Объявляет — UMovieSceneExternalClock* ExternalClock = NewObject<UMovieSceneExternalClock>(this);
138     Записывает в ExternalClock->CustomClockSourcePath значение CustomClockSourcePath_DEPRECATED
139     Вызывает SetCustomClock(ExternalClock)
142   Перебор — for (FMovieSceneMarkedFrame& MarkedFrame : MarkedFrames)
144     Объявляет — const FLinearColor DefaultDeprecatedColor(0.f, 1.f, 1.f, 0.4f);
146     Если (MarkedFrame.Color_DEPRECATED != DefaultDeprecatedColor)
148       Записывает в MarkedFrame.bUseCustomColor значение true
149       Записывает в MarkedFrame.CustomColor значение MarkedFrame.Color_DEPRECATED
154 Вызывает Super::PostLoad()
```

<a id="sym-1469229"></a>

## UMovieScene::DeclareConstructClasses

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 158 · function

```
void UMovieScene::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 158–162

```
160 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
161 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(TEXT("/Script/MovieScene.MovieSceneNodeGroupCollection")))
```

<a id="sym-1469230"></a>

## UMovieScene::Serialize

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 165 · function

```
void UMovieScene::Serialize(FArchive & Ar)
```

AST · строки 165–272

```
167 Вызывает Ar.UsingCustomVersion(FMovieSceneEvaluationCustomVersion::GUID)
168 Вызывает Ar.UsingCustomVersion(FSequencerObjectVersion::GUID)
169 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
172 Вызывает Super::Serialize(Ar)
174 Ветка препроцессора — #if WITH_EDITOR
175   Если (Ar.IsLoading())
177     Если (MasterTracks_DEPRECATED.Num())
179       Записывает в Tracks значение MasterTracks_DEPRECATED
180       Вызывает MasterTracks_DEPRECATED.Empty()
183     Вызывает UpgradeTimeRanges()
184     Вызывает RemoveNullTracks()
186     Объявляет — const bool bUpgradeSpawnables = Ar.CustomVer(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::SpawnableImprovements;
188     Перебор — for (FMovieSceneSpawnable& Spawnable : Spawnables)
190       Если (UObject* Template = Spawnable.GetObjectTemplate())
193         Вызывает Template->ClearFlags(RF_ArchetypeObject)
195         Вызывает FMovieSceneSpawnable::MarkSpawnableTemplate(*Template)
198       Если (bUpgradeSpawnables)
200         Вызывает Spawnable.AutoSetNetAddressableName()
206 Ветка препроцессора — #if WITH_EDITORONLY_DATA
207   Если (Ar.CustomVer(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::FloatToIntConversion)
209     Если (bForceFixedFrameIntervalPlayback_DEPRECATED)
211       Записывает в EvaluationType значение EMovieSceneEvaluationType::FrameLocked
215     Если (FixedFrameInterval_DEPRECATED == 1 / 15.0f)
215       Записывает в DisplayRate значение FCommonFrameRates::FPS_15()
216     Иначе
216       Если (FixedFrameInterval_DEPRECATED == 1 / 24.0f)
216         Записывает в DisplayRate значение FCommonFrameRates::FPS_24()
217       Иначе
217         Если (FixedFrameInterval_DEPRECATED == 1 / 25.0f)
217           Записывает в DisplayRate значение FCommonFrameRates::FPS_25()
218         Иначе
218           Если (FixedFrameInterval_DEPRECATED == 1 / 29.97)
218             Записывает в DisplayRate значение FCommonFrameRates::NTSC_30()
219           Иначе
219             Если (FixedFrameInterval_DEPRECATED == 1 / 30.0f)
219               Записывает в DisplayRate значение FCommonFrameRates::FPS_30()
220             Иначе
220               Если (FixedFrameInterval_DEPRECATED == 1 / 48.0f)
220                 Записывает в DisplayRate значение FCommonFrameRates::FPS_48()
221               Иначе
221                 Если (FixedFrameInterval_DEPRECATED == 1 / 50.0f)
221                   Записывает в DisplayRate значение FCommonFrameRates::FPS_50()
222                 Иначе
222                   Если (FixedFrameInterval_DEPRECATED == 1 / 59.94)
222                     Записывает в DisplayRate значение FCommonFrameRates::NTSC_60()
223                   Иначе
223                     Если (FixedFrameInterval_DEPRECATED == 1 / 60.0f)
223                       Записывает в DisplayRate значение FCommonFrameRates::FPS_60()
224                     Иначе
224                       Если (FixedFrameInterval_DEPRECATED == 1 / 120.0f)
224                         Записывает в DisplayRate значение FCommonFrameRates::FPS_120()
225                       Иначе
225                         Если (FixedFrameInterval_DEPRECATED != 0.f)
227                           Объявляет — uint32 Numerator = FMath::RoundToInt(1000.f / FixedFrameInterval_DEPRECATED);
228                           Записывает в DisplayRate значение FFrameRate(Numerator, 1000)
230                         Иначе
234                           Объявляет — UObject* Outer = GetOuter();
235                           Если (Outer && Outer->GetClass()->GetFName() == "WidgetAnimation")
238                             Записывает в DisplayRate значение FFrameRate(20, 1)
240                           Иначе
240                             Если (Outer && Outer->GetClass()->GetFName() == "ActorSequence")
243                               Записывает в DisplayRate значение FFrameRate(10, 1)
245                             Иначе
248                               Записывает в DisplayRate значение FFrameRate(30, 1)
254 Если (Ar.IsLoading())
256   Объявляет — const bool bSortBindings = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MovieSceneSortedBindings;
257   Если (bSortBindings)
259     Вызывает Possessables.Sort()
260     Вызывает Spawnables.Sort()
261     Вызывает ObjectBindings.Sort()
265 Ветка препроцессора — #if WITH_EDITORONLY_DATA
266   Если (Ar.IsSaving())
268     Вызывает MuteNodes_DEPRECATED.Empty()
269     Вызывает SoloNodes_DEPRECATED.Empty()
```

<a id="sym-1469231"></a>

## UMovieScene::PostEditUndo

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 275 · function

```
void UMovieScene::PostEditUndo()
```

AST · строки 275–280

```
277 Вызывает RemoveNullTracks()
279 Вызывает Super::PostEditUndo()
```

<a id="sym-1469232"></a>

## InsertSorted

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 284 · function

```
decltype(GetNum (Range)) InsertSorted(RangeType & Range,ValueType && Value)
```

AST · строки 284–290

```
286 Объявляет — auto InsertIndex = Algo::LowerBound(Range, Value);
287 Вызывает check(InsertIndex >= 0 && InsertIndex <= GetNum(Range))
288 Вызывает Range.Insert(Value, InsertIndex)
289 Возвращает InsertIndex
```

<a id="sym-1469233"></a>

## UMovieScene::AddSpawnable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 293 · function

```
FGuid UMovieScene::AddSpawnable(const FString & Name,UObject & ObjectTemplate)
```

AST · строки 293–311

```
295 Вызывает Modify()
297 Объявляет — FMovieSceneSpawnable NewSpawnable( Name, ObjectTemplate );
298 Вызывает NewSpawnable.AutoSetNetAddressableName()
301 Объявляет — int32 NewSpawnableIndex = InsertSorted(Spawnables, MoveTemp(NewSpawnable));
303 Вызывает check(Spawnables.IsValidIndex(NewSpawnableIndex))
306 Объявляет — int32 NewBindingIndex = InsertSorted(ObjectBindings, FMovieSceneBinding(Spawnables[NewSpawnableIndex].GetGuid()));
308 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingAdded, ObjectBindings[NewBindingIndex])
310 Возвращает Spawnables[NewSpawnableIndex].GetGuid()
```

<a id="sym-1469234"></a>

## UMovieScene::AddSpawnable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 313 · function

```
void UMovieScene::AddSpawnable(const FMovieSceneSpawnable & InNewSpawnable,const FMovieSceneBinding & InNewBinding)
```

AST · строки 313–341

```
315 Вызывает Modify()
317 Объявляет — FMovieSceneSpawnable NewSpawnable;
318 Записывает в NewSpawnable значение InNewSpawnable
319 Вызывает NewSpawnable.AutoSetNetAddressableName()
322 Вызывает InsertSorted(Spawnables, MoveTemp(NewSpawnable))
324 Объявляет — FMovieSceneBinding NewBinding = InNewBinding;
325 Перебор — for (UMovieSceneTrack* Track : NewBinding.GetTracks())
327   Если (!Track->IsIn(this))
329     Объявляет — FName NewName = MakeUniqueObjectName(this, Track->GetClass(), *Track->GetName());
330     Вызывает Track->Rename(*NewName.ToString(), this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
333 Объявляет — int32 NewBindingIndex = InsertSorted(ObjectBindings, MoveTemp(NewBinding));
335 Перебор — for (UMovieSceneTrack* Track : ObjectBindings[NewBindingIndex].GetTracks())
337   Вызывает Track->OnAddedToMovieScene(this)
340 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingAdded, ObjectBindings[NewBindingIndex])
```

<a id="sym-1469235"></a>

## UMovieScene::RemoveSpawnable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 343 · function

```
bool UMovieScene::RemoveSpawnable(const FGuid & Guid)
```

AST · строки 343–362

```
345 Объявляет — bool bAnythingRemoved = false;
346 Если ( ensure( Guid.IsValid() ) )
348   Объявляет — int32 Index = IndexOfSpawnable(Guid);
349   Если (Index != INDEX_NONE)
351     Вызывает Modify()
352     Вызывает RemoveBinding(Guid)
353     Вызывает Spawnables.RemoveAt(Index)
355     Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingRemoved, Guid)
357     Записывает в bAnythingRemoved значение true
361 Возвращает bAnythingRemoved
```

<a id="sym-1469236"></a>

## UMovieScene::FindSpawnable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 364 · function

```
FMovieSceneSpawnable * UMovieScene::FindSpawnable(const TFunctionRef<bool (FMovieSceneSpawnable &)> & InPredicate)
```

Возвращает результат Spawnables.FindByPredicate с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает Spawnables.FindByPredicate(InPredicate)
```

<a id="sym-1469237"></a>

## UMovieScene::GetSpawnable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 369 · function

```
FMovieSceneSpawnable & UMovieScene::GetSpawnable(int32 Index)
```

Возвращает результат индексирования Spawnables значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Spawnables.

Границы Ctags · строки 369–372

```
371 Возвращает Spawnables[Index]
```

<a id="sym-1469238"></a>

## UMovieScene::GetSpawnableCount

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 374 · function

```
int32 UMovieScene::GetSpawnableCount() const
```

Возвращает результат Spawnables.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает Spawnables.Num()
```

<a id="sym-1469239"></a>

## UMovieScene::FindSpawnable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 379 · function

```
FMovieSceneSpawnable * UMovieScene::FindSpawnable(const FGuid & Guid)
```

AST · строки 379–387

```
381 Объявляет — int32 Index = IndexOfSpawnable(Guid);
382 Если (Index != INDEX_NONE)
384   Возвращает &Spawnables[Index]
386 Возвращает nullptr
```

<a id="sym-1469240"></a>

## UMovieScene::AddPossessable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 390 · function

```
FGuid UMovieScene::AddPossessable(const FString & Name,UClass * Class)
```

AST · строки 390–402

```
392 Вызывает Modify()
394 Объявляет — int32 NewPossessableIndex = InsertSorted(Possessables, FMovieScenePossessable(Name, Class));
395 Вызывает check(Possessables.IsValidIndex(NewPossessableIndex))
397 Объявляет — int32 NewBindingIndex = InsertSorted(ObjectBindings, FMovieSceneBinding(Possessables[NewPossessableIndex].GetGuid()));
398 Вызывает check(ObjectBindings.IsValidIndex(NewBindingIndex))
399 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingAdded, ObjectBindings[NewBindingIndex])
401 Возвращает Possessables[NewPossessableIndex].GetGuid()
```

<a id="sym-1469241"></a>

## UMovieScene::AddPossessable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 405 · function

```
void UMovieScene::AddPossessable(const FMovieScenePossessable & InNewPossessable,const FMovieSceneBinding & InNewBinding)
```

AST · строки 405–447

```
407 Объявляет — const FGuid PossessableID = InNewPossessable.GetGuid();
408 Объявляет — const FGuid BindingID = InNewBinding.GetObjectGuid();
410 Объявляет — FGuid FinalID = PossessableID.IsValid() ? PossessableID : BindingID;
412 Вызывает Modify()
414 Объявляет — FMovieScenePossessable NewPossessable = InNewPossessable;
415 Объявляет — FMovieSceneBinding NewBinding = InNewBinding;
417 Если (!ensureMsgf(FinalID.IsValid() && PossessableID == BindingID, TEXT("GUIDs for possessable and binding objects are Invalid or do not match")))
419   Если (!FinalID.IsValid())
421     Записывает в FinalID значение FGuid::NewGuid()
424   Вызывает NewBinding.SetObjectGuid_Private(FinalID)
425   Вызывает NewPossessable.SetGuid(FinalID)
428 Вызывает InsertSorted(Possessables, MoveTemp(NewPossessable))
430 Перебор — for (UMovieSceneTrack* Track : NewBinding.GetTracks())
432   Если (!Track->IsIn(this))
434     Объявляет — FName NewName = MakeUniqueObjectName(this, Track->GetClass(), *Track->GetName());
435     Вызывает Track->Rename(*NewName.ToString(), this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
438 Объявляет — int32 NewBindingIndex = InsertSorted(ObjectBindings, MoveTemp(NewBinding));
439 Вызывает check(ObjectBindings.IsValidIndex(NewBindingIndex))
441 Перебор — for (UMovieSceneTrack* Track : ObjectBindings[NewBindingIndex].GetTracks())
443   Вызывает Track->OnAddedToMovieScene(this)
446 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingAdded, ObjectBindings[NewBindingIndex])
```

<a id="sym-1469242"></a>

## UMovieScene::RemovePossessable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 450 · function

```
bool UMovieScene::RemovePossessable(const FGuid & PossessableGuid)
```

AST · строки 450–481

```
452 Объявляет — bool bAnythingRemoved = false;
454 Объявляет — int32 Index = IndexOfPossessable(PossessableGuid);
455 Если (Index != INDEX_NONE)
457   Объявляет — const FMovieScenePossessable& FoundPossessable = Possessables[Index];
458   Вызывает Modify()
461   Если (FoundPossessable.GetParent().IsValid())
463     Объявляет — FMovieSceneSpawnable* ParentSpawnable = FindSpawnable(FoundPossessable.GetParent());
464     Если (ParentSpawnable)
466       Вызывает ParentSpawnable->RemoveChildPossessable(PossessableGuid)
471   Вызывает Possessables.RemoveAt(Index)
473   Вызывает RemoveBinding(PossessableGuid)
475   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingRemoved, PossessableGuid)
477   Записывает в bAnythingRemoved значение true
480 Возвращает bAnythingRemoved
```

<a id="sym-1469243"></a>

## UMovieScene::ReplacePossessable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 484 · function

```
bool UMovieScene::ReplacePossessable(const FGuid & OldGuid,const FMovieScenePossessable & InNewPosessable)
```

AST · строки 484–519

```
486 Объявляет — bool bAnythingReplaced = false;
488 Если (FMovieScenePossessable* OldPossessable = FindPossessable(OldGuid))
490   Вызывает Modify()
492   Объявляет — bool bNullPossessedObjectClass = true;
493   Ветка препроцессора — #if WITH_EDITORONLY_DATA
494     Записывает в bNullPossessedObjectClass значение InNewPosessable.GetPossessedObjectClass() == nullptr
498   Если (bNullPossessedObjectClass)
503     Вызывает OldPossessable->SetGuid(InNewPosessable.GetGuid())
504     Вызывает OldPossessable->SetName(InNewPosessable.GetName())
506   Иначе
508     Записывает в *OldPossessable значение InNewPosessable
512   Вызывает Possessables.Sort()
514   Вызывает ReplaceBinding( OldGuid, InNewPosessable.GetGuid(), InNewPosessable.GetName() )
515   Записывает в bAnythingReplaced значение true
518 Возвращает bAnythingReplaced
```

<a id="sym-1469244"></a>

## UMovieScene::FindPossessable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 522 · function

```
FMovieScenePossessable * UMovieScene::FindPossessable(const FGuid & Guid)
```

AST · строки 522–530

```
524 Объявляет — int32 Index = IndexOfPossessable(Guid);
525 Если (Index != INDEX_NONE)
527   Возвращает &Possessables[Index]
529 Возвращает nullptr
```

<a id="sym-1469245"></a>

## UMovieScene::FindPossessable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 532 · function

```
FMovieScenePossessable * UMovieScene::FindPossessable(const TFunctionRef<bool (FMovieScenePossessable &)> & InPredicate)
```

Возвращает результат Possessables.FindByPredicate с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает Possessables.FindByPredicate(InPredicate)
```

<a id="sym-1469246"></a>

## UMovieScene::GetPossessableCount

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 537 · function

```
int32 UMovieScene::GetPossessableCount() const
```

Возвращает результат Possessables.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает Possessables.Num()
```

<a id="sym-1469247"></a>

## UMovieScene::GetPossessable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 543 · function

```
FMovieScenePossessable & UMovieScene::GetPossessable(const int32 Index)
```

Возвращает результат индексирования Possessables значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Possessables.

Границы Ctags · строки 543–546

```
545 Возвращает Possessables[Index]
```

<a id="sym-1469248"></a>

## UMovieScene::GetObjectDisplayName

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 549 · function

```
FText UMovieScene::GetObjectDisplayName(const FGuid & ObjectId) const
```

AST · строки 549–573

```
551 Ветка препроцессора — #if WITH_EDITORONLY_DATA
552   Объявляет — const FText* Result = ObjectsToDisplayNames.Find(ObjectId.ToString());
554   Если (Result && !Result->IsEmpty())
556     Возвращает *Result
559   Объявляет — int32 SpawnableIndex = IndexOfSpawnable(ObjectId);
560   Если (SpawnableIndex != INDEX_NONE)
562     Возвращает FText::FromString(Spawnables[SpawnableIndex].GetName())
565   Объявляет — int32 PossessableIndex = IndexOfPossessable(ObjectId);
566   Если (PossessableIndex != INDEX_NONE)
568     Возвращает FText::FromString(Possessables[PossessableIndex].GetName())
572 Возвращает FText::GetEmpty()
```

<a id="sym-1469249"></a>

## UMovieScene::SetTickResolutionDirectly

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 576 · function

```
void UMovieScene::SetTickResolutionDirectly(FFrameRate InTickResolution)
```

AST · строки 576–584

```
578 Объявляет — FFrameRate PreviousTickResolution = TickResolution;
579 Записывает в TickResolution значение InTickResolution
580 Если (CustomClock)
582   Вызывает CustomClock->HandleTickResolutionChange(PreviousTickResolution, TickResolution)
```

<a id="sym-1469250"></a>

## UMovieScene::AddNewBindingTag

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 586 · function

```
void UMovieScene::AddNewBindingTag(const FName & NewTag)
```

AST · строки 586–591

```
588 Вызывает Modify()
590 Вызывает BindingGroups.Add(NewTag)
```

<a id="sym-1469251"></a>

## UMovieScene::TagBinding

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 593 · function

```
void UMovieScene::TagBinding(const FName & NewTag,const UE::MovieScene::FFixedObjectBindingID & BindingToTag)
```

AST · строки 593–599

```
595 Вызывает Modify()
597 Объявляет — FMovieSceneObjectBindingID SerializedID = BindingToTag;
598 Вызывает BindingGroups.FindOrAdd(NewTag).IDs.AddUnique(SerializedID)
```

<a id="sym-1469252"></a>

## UMovieScene::UntagBinding

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 601 · function

```
void UMovieScene::UntagBinding(const FName & Tag,const UE::MovieScene::FFixedObjectBindingID & Binding)
```

AST · строки 601–614

```
603 Объявляет — FMovieSceneObjectBindingID PredicateID = Binding;
604 Если (FMovieSceneObjectBindingIDs* Array = BindingGroups.Find(Tag))
606   Вызывает Modify()
608   Вызывает Array->IDs.Remove(PredicateID)
609   Если (Array->IDs.Num() == 0)
611     Вызывает BindingGroups.Remove(Tag)
```

<a id="sym-1469253"></a>

## UMovieScene::RemoveTag

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 616 · function

```
void UMovieScene::RemoveTag(const FName & TagToRemove)
```

AST · строки 616–621

```
618 Вызывает Modify()
620 Вызывает BindingGroups.Remove(TagToRemove)
```

<a id="sym-1469254"></a>

## UMovieScene::SetObjectDisplayName

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 624 · function

```
void UMovieScene::SetObjectDisplayName(const FGuid & ObjectId,const FText & DisplayName)
```

AST · строки 624–634

```
626 Если (DisplayName.IsEmpty())
628   Вызывает ObjectsToDisplayNames.Remove(ObjectId.ToString())
630 Иначе
632   Вызывает ObjectsToDisplayNames.Add(ObjectId.ToString(), DisplayName)
```

<a id="sym-1469255"></a>

## UMovieScene::GetRootFolders

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 637 · function

```
TArrayView<UMovieSceneFolder * const> UMovieScene::GetRootFolders()
```

AST · строки 637–640

```
639 Возвращает RootFolders
```

<a id="sym-1469256"></a>

## UMovieScene::GetRootFolders

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 642 · function

```
void UMovieScene::GetRootFolders(TArray<UMovieSceneFolder * > & InRootFolders)
```

Передаёт управление InRootFolders.Append с аргументами RootFolders. Сам вызов записан как отдельная инструкция.

AST · строки 642–645

```
644 Вызывает InRootFolders.Append(RootFolders)
```

<a id="sym-1469257"></a>

## UMovieScene::GetNumRootFolders

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 647 · function

```
int32 UMovieScene::GetNumRootFolders() const
```

Возвращает результат RootFolders.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает RootFolders.Num()
```

<a id="sym-1469258"></a>

## UMovieScene::GetRootFolder

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 652 · function

```
UMovieSceneFolder * UMovieScene::GetRootFolder(int32 FolderIndex) const
```

Возвращает результат индексирования RootFolders значением FolderIndex. Проверка допустимости индекса внутри оператора [] зависит от типа RootFolders.

AST · строки 652–655

```
654 Возвращает RootFolders[FolderIndex]
```

<a id="sym-1469259"></a>

## UMovieScene::AddRootFolder

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 657 · function

```
void UMovieScene::AddRootFolder(UMovieSceneFolder * Folder)
```

AST · строки 657–664

```
659 Если (!RootFolders.Contains(Folder))
661   Вызывает RootFolders.Add(Folder)
662   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnRootFolderAdded, Folder)
```

<a id="sym-1469260"></a>

## UMovieScene::RemoveRootFolder

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 666 · function

```
int32 UMovieScene::RemoveRootFolder(UMovieSceneFolder * Folder)
```

AST · строки 666–674

```
668 Объявляет — const int32 NumRemoved = RootFolders.Remove(Folder);
669 Если (NumRemoved != 0)
671   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnRootFolderRemoved, Folder)
673 Возвращает NumRemoved
```

<a id="sym-1469261"></a>

## UMovieScene::RemoveRootFolder

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 676 · function

```
bool UMovieScene::RemoveRootFolder(int32 FolderIndex)
```

AST · строки 676–686

```
678 Если (RootFolders.IsValidIndex(FolderIndex))
680   Объявляет — UMovieSceneFolder* Folder = RootFolders[FolderIndex];
681   Вызывает RootFolders.RemoveAt(FolderIndex)
682   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnRootFolderRemoved, Folder)
683   Возвращает true
685 Возвращает false
```

<a id="sym-1469262"></a>

## UMovieScene::EmptyRootFolders

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 688 · function

```
void UMovieScene::EmptyRootFolders()
```

AST · строки 688–699

```
690 Объявляет — TArray<TObjectPtr<UMovieSceneFolder>> OldFolders;
691 Вызывает Swap(RootFolders, OldFolders)
693 Вызывает RootFolders.Empty()
695 Перебор — for (UMovieSceneFolder* Folder : OldFolders)
697   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnRootFolderRemoved, Folder)
```

<a id="sym-1469263"></a>

## UMovieScene::SetPlaybackRange

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 704 · function

```
void UMovieScene::SetPlaybackRange(FFrameNumber Start,int32 Duration,bool bAlwaysMarkDirty)
```

AST · строки 704–708

```
707 Вызывает SetPlaybackRange(TRange<FFrameNumber>(Start, Start + Duration), bAlwaysMarkDirty)
```

<a id="sym-1469264"></a>

## UMovieScene::SetPlaybackRange

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 710 · function

```
void UMovieScene::SetPlaybackRange(const TRange<FFrameNumber> & NewRange,bool bAlwaysMarkDirty)
```

AST · строки 710–749

```
712 Вызывает check(NewRange.GetLowerBound().IsClosed() && NewRange.GetUpperBound().IsClosed())
714 Если (PlaybackRange.Value == NewRange)
716   Завершает вызов без значения
719 Если (bAlwaysMarkDirty)
721   Вызывает Modify()
724 Записывает в PlaybackRange.Value значение NewRange
726 Ветка препроцессора — #if WITH_EDITORONLY_DATA
728   Объявляет — const double RangeStartSeconds = NewRange.GetLowerBoundValue() / TickResolution;
729   Объявляет — const double RangeEndSeconds = NewRange.GetUpperBoundValue() / TickResolution;
732   Объявляет — const double OutputChange = (RangeEndSeconds - RangeStartSeconds) * 0.1;
734   Объявляет — double ExpandedStart = RangeStartSeconds - OutputChange;
735   Объявляет — double ExpandedEnd = RangeEndSeconds + OutputChange;
737   Если (EditorData.WorkStart >= EditorData.WorkEnd)
739     Записывает в EditorData.WorkStart значение ExpandedStart
740     Записывает в EditorData.WorkEnd значение ExpandedEnd
743   Если (EditorData.ViewStart >= EditorData.ViewEnd)
745     Записывает в EditorData.ViewStart значение ExpandedStart
746     Записывает в EditorData.ViewEnd значение ExpandedEnd
```

<a id="sym-1469265"></a>

## UMovieScene::SetWorkingRange

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 751 · function

```
void UMovieScene::SetWorkingRange(double Start,double End)
```

AST · строки 751–757

```
753 Ветка препроцессора — #if WITH_EDITORONLY_DATA
754   Записывает в EditorData.WorkStart значение Start
755   Записывает в EditorData.WorkEnd значение End
```

<a id="sym-1469266"></a>

## UMovieScene::SetViewRange

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 759 · function

```
void UMovieScene::SetViewRange(double Start,double End)
```

AST · строки 759–765

```
761 Ветка препроцессора — #if WITH_EDITORONLY_DATA
762   Записывает в EditorData.ViewStart значение Start
763   Записывает в EditorData.ViewEnd значение End
```

<a id="sym-1469267"></a>

## UMovieScene::IsPlaybackRangeLocked

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 768 · function

```
bool UMovieScene::IsPlaybackRangeLocked() const
```

AST · строки 768–771

```
770 Возвращает bPlaybackRangeLocked
```

<a id="sym-1469268"></a>

## UMovieScene::SetPlaybackRangeLocked

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 773 · function

```
void UMovieScene::SetPlaybackRangeLocked(bool bLocked)
```

Выполняет присваивание bPlaybackRangeLocked из bLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 773–776

```
775 Записывает в bPlaybackRangeLocked значение bLocked
```

<a id="sym-1469269"></a>

## UMovieScene::AreMarkedFramesLocked

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 778 · function

```
bool UMovieScene::AreMarkedFramesLocked() const
```

AST · строки 778–781

```
780 Возвращает bMarkedFramesLocked
```

<a id="sym-1469270"></a>

## UMovieScene::SetMarkedFramesLocked

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 783 · function

```
void UMovieScene::SetMarkedFramesLocked(bool bLocked)
```

Выполняет присваивание bMarkedFramesLocked из bLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 783–786

```
785 Записывает в bMarkedFramesLocked значение bLocked
```

<a id="sym-1469271"></a>

## FMovieSceneSectionGroup::Contains

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 792 · function

```
bool FMovieSceneSectionGroup::Contains(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–795

```
794 Возвращает Sections.Contains(&Section)
```

<a id="sym-1469272"></a>

## FMovieSceneSectionGroup::Add

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 797 · function

```
void FMovieSceneSectionGroup::Add(UMovieSceneSection & Section)
```

Передаёт управление Sections.AddUnique с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 797–800

```
799 Вызывает Sections.AddUnique(&Section)
```

<a id="sym-1469273"></a>

## FMovieSceneSectionGroup::Append

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 802 · function

```
void FMovieSceneSectionGroup::Append(const FMovieSceneSectionGroup & SectionGroup)
```

AST · строки 802–818

```
804 Если (SectionGroup == *this)
806   Завершает вызов без значения
810 Вызывает Sections.Reserve(Sections.Num() + SectionGroup.Num())
811 Перебор — for (TWeakObjectPtr<UMovieSceneSection> Section : SectionGroup)
813   Если (Section.IsValid())
815     Вызывает Sections.AddUnique(Section)
```

<a id="sym-1469274"></a>

## FMovieSceneSectionGroup::Remove

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 820 · function

```
void FMovieSceneSectionGroup::Remove(const UMovieSceneSection & Section)
```

AST · строки 820–823

```
822 Вызывает Sections.RemoveSingle(const_cast<UMovieSceneSection*>(&Section))
```

<a id="sym-1469275"></a>

## FMovieSceneSectionGroup::Clean

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 825 · function

```
void FMovieSceneSectionGroup::Clean()
```

AST · строки 825–828

```
827 Вызывает Sections.RemoveAll([](TWeakObjectPtr<UMovieSceneSection>& Section) { return !(Section.IsValid()); })
```

<a id="sym-1469276"></a>

## FMovieSceneSectionGroup::Clean::__anonb04db43e0102

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 827 · function

```
FMovieSceneSectionGroup::Clean::__anonb04db43e0102(TWeakObjectPtr<UMovieSceneSection>& Section)
```

Лямбда AST · строки 827–827

```
827 Захват лямбды — []
827 Возвращает !(Section.IsValid())
```

<a id="sym-1469277"></a>

## UMovieSceneNodeGroup::AddNode

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 830 · function

```
void UMovieSceneNodeGroup::AddNode(const FString & Path)
```

AST · строки 830–836

```
832 Вызывает Modify()
834 Вызывает Nodes.AddUnique(Path)
835 Вызывает OnNodeGroupChangedEvent.Broadcast()
```

<a id="sym-1469278"></a>

## UMovieSceneNodeGroup::RemoveNode

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 838 · function

```
void UMovieSceneNodeGroup::RemoveNode(const FString & Path)
```

AST · строки 838–844

```
840 Вызывает Modify()
842 Вызывает Nodes.Remove(Path)
843 Вызывает OnNodeGroupChangedEvent.Broadcast()
```

<a id="sym-1469279"></a>

## UMovieSceneNodeGroup::ContainsNode

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 846 · function

```
bool UMovieSceneNodeGroup::ContainsNode(const FString & Path) const
```

Возвращает результат Nodes.Contains с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–849

```
848 Возвращает Nodes.Contains(Path)
```

<a id="sym-1469280"></a>

## UMovieSceneNodeGroup::UpdateNodePath

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 851 · function

```
void UMovieSceneNodeGroup::UpdateNodePath(const FString & OldPath,const FString & NewPath)
```

AST · строки 851–885

```
853 Если (!OldPath.Equals(NewPath))
856   Если (Nodes.Remove(OldPath))
858     Вызывает Nodes.Add(NewPath)
862   Объявляет — FString PathPrefix = OldPath + '.';
864   Объявляет — TArray<FString> PathsToRename;
865   Перебор — for (const FString& NodePath : Nodes)
867     Если (NodePath.StartsWith(PathPrefix))
869       Вызывает PathsToRename.Add(NodePath)
873   Перебор — for (const FString& NodePath : PathsToRename)
875     Объявляет — FString NewNodePath = NodePath;
876     Если (NewNodePath.RemoveFromStart(PathPrefix))
878       Записывает в NewNodePath значение NewPath + '.' + NewNodePath
879       Вызывает Nodes.Remove(NodePath)
880       Вызывает Nodes.Add(NewNodePath)
```

<a id="sym-1469281"></a>

## UMovieSceneNodeGroup::SetName

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 887 · function

```
void UMovieSceneNodeGroup::SetName(const FName & InName)
```

AST · строки 887–893

```
889 Вызывает Modify()
891 Записывает в Name значение InName
892 Вызывает OnNodeGroupChangedEvent.Broadcast()
```

<a id="sym-1469282"></a>

## UMovieSceneNodeGroup::SetEnableFilter

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 895 · function

```
void UMovieSceneNodeGroup::SetEnableFilter(bool bInEnableFilter)
```

AST · строки 895–902

```
897 Если (bEnableFilter != bInEnableFilter)
899   Записывает в bEnableFilter значение bInEnableFilter
900   Вызывает OnNodeGroupChangedEvent.Broadcast()
```

<a id="sym-1469283"></a>

## UMovieSceneNodeGroupCollection::Refresh

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 904 · function

```
void UMovieSceneNodeGroupCollection::Refresh()
```

AST · строки 904–916

```
906 Записывает в bAnyActiveFilter значение false
907 Перебор — for (UMovieSceneNodeGroup* NodeGroup : NodeGroups)
909   Вызывает NodeGroup->OnNodeGroupChanged().AddUObject(this, &UMovieSceneNodeGroupCollection::OnNodeGroupChanged)
911   Если (NodeGroup->GetEnableFilter())
913     Записывает в bAnyActiveFilter значение true
```

<a id="sym-1469284"></a>

## UMovieSceneNodeGroupCollection::PostLoad

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 918 · function

```
void UMovieSceneNodeGroupCollection::PostLoad()
```

AST · строки 918–923

```
920 Вызывает Refresh()
922 Вызывает Super::PostLoad()
```

<a id="sym-1469285"></a>

## UMovieSceneNodeGroupCollection::PostEditUndo

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 925 · function

```
void UMovieSceneNodeGroupCollection::PostEditUndo()
```

AST · строки 925–930

```
927 Вызывает Refresh()
929 Вызывает Super::PostEditUndo()
```

<a id="sym-1469286"></a>

## UMovieSceneNodeGroupCollection::AddNodeGroup

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 932 · function

```
void UMovieSceneNodeGroupCollection::AddNodeGroup(UMovieSceneNodeGroup * NodeGroup)
```

AST · строки 932–943

```
934 Вызывает Modify()
936 Если (!NodeGroups.Contains(NodeGroup))
938   Вызывает NodeGroups.Add(NodeGroup)
939   Вызывает NodeGroup->OnNodeGroupChanged().AddUObject(this, &UMovieSceneNodeGroupCollection::OnNodeGroupChanged)
941   Вызывает OnNodeGroupChanged()
```

<a id="sym-1469287"></a>

## UMovieSceneNodeGroupCollection::RemoveNodeGroup

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 945 · function

```
void UMovieSceneNodeGroupCollection::RemoveNodeGroup(UMovieSceneNodeGroup * NodeGroup)
```

AST · строки 945–955

```
947 Вызывает Modify()
949 Вызывает NodeGroup->OnNodeGroupChanged().RemoveAll(this)
951 Если (NodeGroups.RemoveSingle(NodeGroup))
953   Вызывает OnNodeGroupChanged()
```

<a id="sym-1469288"></a>

## UMovieSceneNodeGroupCollection::UpdateNodePath

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 957 · function

```
void UMovieSceneNodeGroupCollection::UpdateNodePath(const FString & OldPath,const FString & NewPath)
```

AST · строки 957–963

```
959 Перебор — for (UMovieSceneNodeGroup* NodeGroup : NodeGroups)
961   Вызывает NodeGroup->UpdateNodePath(OldPath, NewPath)
```

<a id="sym-1469289"></a>

## UMovieSceneNodeGroupCollection::OnNodeGroupChanged

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 965 · function

```
void UMovieSceneNodeGroupCollection::OnNodeGroupChanged()
```

AST · строки 965–978

```
967 Записывает в bAnyActiveFilter значение false
968 Перебор — for (const UMovieSceneNodeGroup* NodeGroup : NodeGroups)
970   Если (NodeGroup->GetEnableFilter())
972     Записывает в bAnyActiveFilter значение true
973     Выходит из ближайшего цикла или switch — break;
977 Вызывает OnNodeGroupCollectionChangedEvent.Broadcast()
```

<a id="sym-1469290"></a>

## UMovieScene::IsSectionInGroup

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 980 · function

```
bool UMovieScene::IsSectionInGroup(const UMovieSceneSection & InSection) const
```

AST · строки 980–990

```
982 Перебор — for (const FMovieSceneSectionGroup& Group : SectionGroups)
984   Если (Group.Contains(InSection))
986     Возвращает true
989 Возвращает false
```

<a id="sym-1469291"></a>

## UMovieScene::GroupSections

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 992 · function

```
void UMovieScene::GroupSections(const TArray<UMovieSceneSection * > InSections)
```

AST · строки 992–1052

```
994 Если (InSections.Num() < 2)
996   Завершает вызов без значения
999 Вызывает Modify()
1001 Объявляет — FMovieSceneSectionGroup* Group = nullptr;
1004 Перебор — for (FMovieSceneSectionGroup& ExistingGroup : SectionGroups)
1006   Если (ExistingGroup.Contains(*InSections[0]))
1008     Записывает в Group значение &ExistingGroup
1009     Выходит из ближайшего цикла или switch — break;
1014 Если (!Group)
1016   Объявляет — int32 Index = SectionGroups.AddDefaulted(1);
1017   Записывает в Group значение &SectionGroups[Index]
1018   Вызывает Group->Add(*InSections[0])
1022 Цикл — for (int32 Index = 1; Index < InSections.Num(); ++Index)
1024   Объявляет — UMovieSceneSection* Section = InSections[Index];
1027   Перебор — for (FMovieSceneSectionGroup& ExistingGroup : SectionGroups)
1030     Если (&ExistingGroup == Group)
1032       Переходит к следующей итерации — continue;
1035     Если (ExistingGroup.Contains(*Section))
1039       Вызывает ExistingGroup.Append(*Group)
1040       Вызывает SectionGroups.RemoveSingle(*Group)
1041       Записывает в Group значение &ExistingGroup
1042       Выходит из ближайшего цикла или switch — break;
1047   Если (!Group->Contains(*Section))
1049     Вызывает Group->Add(*Section)
```

<a id="sym-1469292"></a>

## UMovieScene::UngroupSection

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1054 · function

```
void UMovieScene::UngroupSection(const UMovieSceneSection & InSection)
```

AST · строки 1054–1066

```
1056 Перебор — for (FMovieSceneSectionGroup& ExistingGroup : SectionGroups)
1058   Если (ExistingGroup.Contains(InSection))
1060     Вызывает Modify()
1061     Вызывает ExistingGroup.Remove(InSection)
1062     Выходит из ближайшего цикла или switch — break;
1065 Вызывает CleanSectionGroups()
```

<a id="sym-1469293"></a>

## UMovieScene::GetSectionGroup

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1068 · function

```
const FMovieSceneSectionGroup * UMovieScene::GetSectionGroup(const UMovieSceneSection & InSection) const
```

AST · строки 1068–1078

```
1070 Перебор — for (const FMovieSceneSectionGroup& Group : SectionGroups)
1072   Если (Group.Contains(InSection))
1074     Возвращает &Group
1077 Возвращает nullptr
```

<a id="sym-1469294"></a>

## UMovieScene::CleanSectionGroups

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1080 · function

```
void UMovieScene::CleanSectionGroups()
```

AST · строки 1080–1088

```
1082 Перебор — for (FMovieSceneSectionGroup& SectionGroup : SectionGroups)
1084   Вызывает SectionGroup.Clean()
1087 Вызывает SectionGroups.RemoveAll([](FMovieSceneSectionGroup& SectionGroup) { return SectionGroup.Num() < 2; })
```

<a id="sym-1469295"></a>

## UMovieScene::CleanSectionGroups::__anonb04db43e0202

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1087 · function

```
UMovieScene::CleanSectionGroups::__anonb04db43e0202(FMovieSceneSectionGroup& SectionGroup)
```

Лямбда AST · строки 1087–1087

```
1087 Захват лямбды — []
1087 Возвращает SectionGroup.Num() < 2
```

<a id="sym-1469296"></a>

## UMovieScene::GetAllSections

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1092 · function

```
TArray<UMovieSceneSection * > UMovieScene::GetAllSections() const
```

AST · строки 1092–1118

```
1094 Объявляет — TArray<UMovieSceneSection*> OutSections;
1097 Цикл — for( int32 TrackIndex = 0; TrackIndex < Tracks.Num(); ++TrackIndex )
1099   Вызывает OutSections.Append( Tracks[TrackIndex]->GetAllSections() )
1103 Если (CameraCutTrack != nullptr)
1105   Вызывает OutSections.Append(CameraCutTrack->GetAllSections())
1109 Перебор — for (const auto& Binding : ObjectBindings)
1111   Перебор — for (const auto& Track : Binding.GetTracks())
1113     Вызывает OutSections.Append(Track->GetAllSections())
1117 Возвращает OutSections
```

<a id="sym-1469297"></a>

## UMovieScene::FindTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1121 · function

```
UMovieSceneTrack * UMovieScene::FindTrack(TSubclassOf<UMovieSceneTrack> TrackClass,const FGuid & ObjectGuid,const FName & TrackName) const
```

AST · строки 1121–1145

```
1123 Вызывает check( ObjectGuid.IsValid() )
1125 Если (const FMovieSceneBinding* Binding = FindBinding(ObjectGuid))
1127   Перебор — for (const auto& Track : Binding->GetTracks())
1129     Если (!IsValid(Track))
1131       Переходит к следующей итерации — continue;
1134     Если (TrackClass.GetDefaultObject() == nullptr || Track->GetClass()->IsChildOf(TrackClass))
1136       Если (TrackName == NAME_None || Track->GetTrackName() == TrackName)
1138         Возвращает Track
1144 Возвращает nullptr
```

<a id="sym-1469298"></a>

## UMovieScene::FindTracks

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1147 · function

```
TArray<UMovieSceneTrack * > UMovieScene::FindTracks(TSubclassOf<UMovieSceneTrack> TrackClass,const FGuid & ObjectGuid,const FName & TrackName) const
```

AST · строки 1147–1171

```
1149 Вызывает check(ObjectGuid.IsValid())
1150 Объявляет — TArray<UMovieSceneTrack*> MovieSceneTracks;
1151 Если (const FMovieSceneBinding* Binding = FindBinding(ObjectGuid))
1153   Перебор — for (const auto& Track : Binding->GetTracks())
1155     Если (!IsValid(Track))
1157       Переходит к следующей итерации — continue;
1160     Если (TrackClass.GetDefaultObject() == nullptr || Track->GetClass()->IsChildOf(TrackClass))
1162       Если (TrackName == NAME_None || Track->GetTrackName() == TrackName)
1164         Вызывает MovieSceneTracks.Add(Track)
1170 Возвращает MovieSceneTracks
```

<a id="sym-1469299"></a>

## UMovieScene::AddTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1173 · function

```
UMovieSceneTrack * UMovieScene::AddTrack(TSubclassOf<UMovieSceneTrack> TrackClass,const FGuid & ObjectGuid)
```

AST · строки 1173–1196

```
1175 Ветка препроцессора — #if WITH_EDITOR
1176   Если (!IsTrackClassAllowed(TrackClass))
1178     Возвращает nullptr
1182 Объявляет — UMovieSceneTrack* CreatedType = nullptr;
1184 Вызывает check(ObjectGuid.IsValid())
1186 Если (FMovieSceneBinding* Binding = FindBinding(ObjectGuid))
1188   Вызывает Modify()
1190   Записывает в CreatedType значение NewObject<UMovieSceneTrack>(this, TrackClass, NAME_None, RF_Transactional)
1191   Вызывает check(CreatedType)
1192   Вызывает Binding->AddTrack(*CreatedType, this)
1195 Возвращает CreatedType
```

<a id="sym-1469300"></a>

## UMovieScene::AddGivenTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1198 · function

```
bool UMovieScene::AddGivenTrack(UMovieSceneTrack * InTrack,const FGuid & ObjectGuid)
```

AST · строки 1198–1219

```
1200 Ветка препроцессора — #if WITH_EDITOR
1201   Если (!IsTrackClassAllowed(InTrack->GetClass()))
1203     Возвращает false
1207 Вызывает check(ObjectGuid.IsValid())
1208 Вызывает check(InTrack)
1210 Вызывает Modify()
1211 Если (FMovieSceneBinding* Binding = FindBinding(ObjectGuid))
1213   Вызывает InTrack->Rename(nullptr, this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1214   Вызывает Binding->AddTrack(*InTrack, this)
1215   Возвращает true
1218 Возвращает false
```

<a id="sym-1469301"></a>

## UMovieScene::RemoveTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1221 · function

```
bool UMovieScene::RemoveTrack(UMovieSceneTrack & Track)
```

AST · строки 1221–1257

```
1224 Если (Tracks.Contains(&Track))
1226   Вызывает Modify()
1228   Вызывает Track.OnRemovedFromMovieScene()
1230   Объявляет — const bool bRemoved = Tracks.RemoveSingle(&Track) != 0;
1231   Если (bRemoved)
1233     Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackRemoved, &Track)
1235   Возвращает bRemoved
1237 Иначе
1239   Вызывает Modify()
1241   Объявляет — bool bAnythingRemoved = false;
1243   Перебор — for (auto& Binding : ObjectBindings)
1245     Если (Binding.RemoveTrack(Track, this))
1247       Записывает в bAnythingRemoved значение true
1251       Выходит из ближайшего цикла или switch — break;
1255   Возвращает bAnythingRemoved
```

<a id="sym-1469302"></a>

## UMovieScene::FindTrackBinding

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1259 · function

```
bool UMovieScene::FindTrackBinding(const UMovieSceneTrack & InTrack,FGuid & OutGuid) const
```

AST · строки 1259–1274

```
1261 Перебор — for (auto& Binding : ObjectBindings)
1263   Перебор — for(auto& Track : Binding.GetTracks())
1265     Если (Track == &InTrack)
1267       Записывает в OutGuid значение Binding.GetObjectGuid()
1268       Возвращает true
1273 Возвращает false
```

<a id="sym-1469303"></a>

## UMovieScene::FindTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1276 · function

```
UMovieSceneTrack * UMovieScene::FindTrack(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

AST · строки 1276–1295

```
1278 Объявляет — UMovieSceneTrack* FoundTrack = nullptr;
1280 Перебор — for (const TObjectPtr<UMovieSceneTrack>& Track : Tracks)
1282   Если (!IsValid(Track))
1284     Переходит к следующей итерации — continue;
1287   Если (Track->GetClass()->IsChildOf(TrackClass))
1289     Записывает в FoundTrack значение Track
1290     Выходит из ближайшего цикла или switch — break;
1294 Возвращает FoundTrack
```

<a id="sym-1469304"></a>

## UMovieScene::AddTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1298 · function

```
UMovieSceneTrack * UMovieScene::AddTrack(TSubclassOf<UMovieSceneTrack> TrackClass)
```

AST · строки 1298–1316

```
1300 Ветка препроцессора — #if WITH_EDITOR
1301   Если (!IsTrackClassAllowed(TrackClass))
1303     Возвращает nullptr
1307 Вызывает Modify()
1309 Объявляет — UMovieSceneTrack* CreatedType = NewObject<UMovieSceneTrack>(this, TrackClass, NAME_None, RF_Transactional);
1310 Вызывает Tracks.Add( CreatedType )
1312 Вызывает CreatedType->OnAddedToMovieScene(this)
1313 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackAdded, CreatedType)
1315 Возвращает CreatedType
```

<a id="sym-1469305"></a>

## UMovieScene::AddGivenTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1319 · function

```
bool UMovieScene::AddGivenTrack(UMovieSceneTrack * InTrack)
```

AST · строки 1319–1340

```
1321 Ветка препроцессора — #if WITH_EDITOR
1322   Если (!IsTrackClassAllowed(InTrack->GetClass()))
1324     Возвращает false
1328 Если (!Tracks.Contains(InTrack))
1330   Вызывает Modify()
1331   Вызывает Tracks.Add(InTrack)
1332   Вызывает InTrack->Rename(nullptr, this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1334   Вызывает InTrack->OnAddedToMovieScene(this)
1335   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackAdded, InTrack)
1337   Возвращает true
1339 Возвращает false
```

<a id="sym-1469306"></a>

## UMovieScene::ContainsTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1343 · function

```
bool UMovieScene::ContainsTrack(const UMovieSceneTrack & InTrack) const
```

AST · строки 1343–1354

```
1345 Перебор — for ( const UMovieSceneTrack* Track : Tracks)
1347   Если (&InTrack == Track)
1349     Возвращает true
1353 Возвращает false
```

<a id="sym-1469307"></a>

## UMovieScene::AddCameraCutTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1357 · function

```
UMovieSceneTrack * UMovieScene::AddCameraCutTrack(TSubclassOf<UMovieSceneTrack> TrackClass)
```

AST · строки 1357–1376

```
1359 Ветка препроцессора — #if WITH_EDITOR
1360   Если (!IsTrackClassAllowed(TrackClass))
1362     Возвращает nullptr
1366 Если ( !CameraCutTrack )
1368   Вызывает Modify()
1369   Записывает в CameraCutTrack значение NewObject<UMovieSceneTrack>(this, TrackClass, NAME_None, RF_Transactional)
1371   Вызывает CameraCutTrack->OnAddedToMovieScene(this)
1372   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackAdded, CameraCutTrack)
1375 Возвращает CameraCutTrack
```

<a id="sym-1469308"></a>

## UMovieScene::GetCameraCutTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1379 · function

```
UMovieSceneTrack * UMovieScene::GetCameraCutTrack() const
```

AST · строки 1379–1382

```
1381 Возвращает CameraCutTrack
```

<a id="sym-1469309"></a>

## UMovieScene::RemoveCameraCutTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1385 · function

```
void UMovieScene::RemoveCameraCutTrack()
```

AST · строки 1385–1395

```
1387 Если ( CameraCutTrack )
1389   Вызывает Modify()
1390   Объявляет — UMovieSceneTrack* TmpCameraCut = CameraCutTrack;
1391   Записывает в CameraCutTrack значение nullptr
1393   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackRemoved, TmpCameraCut)
```

<a id="sym-1469310"></a>

## UMovieScene::SetCameraCutTrack

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1397 · function

```
void UMovieScene::SetCameraCutTrack(UMovieSceneTrack * InTrack)
```

AST · строки 1397–1416

```
1399 Если (!InTrack)
1401   Завершает вызов без значения
1404 Вызывает Modify()
1405 Вызывает InTrack->Rename(nullptr, this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1406 Объявляет — UMovieSceneTrack* OldCameraCutTrack = CameraCutTrack;
1407 Записывает в CameraCutTrack значение InTrack
1409 Если (OldCameraCutTrack)
1411   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackRemoved, OldCameraCutTrack)
1414 Вызывает CameraCutTrack->OnAddedToMovieScene(this)
1415 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackAdded, CameraCutTrack)
```

<a id="sym-1469311"></a>

## UMovieScene::UpgradeTimeRanges

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1419 · function

```
void UMovieScene::UpgradeTimeRanges()
```

AST · строки 1419–1532

```
1428 Объявляет — bool bFiniteRangeDefined = false;
1430 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1431   Если (InTime_DEPRECATED != FLT_MAX && OutTime_DEPRECATED != -FLT_MAX)
1434     Записывает в PlaybackRange.Value значение TRange<FFrameNumber>( TickResolution.AsFrameNumber(InTime_DEPRECATED), // Prefer exclusive upper bounds for playback ranges so we stop at the next frame ++TickResolution.AsFrameNumber(OutTime_DEPRECATED) )
1439     Записывает в bFiniteRangeDefined значение true
1442 Если (!bFiniteRangeDefined && PlaybackRange.Value.IsEmpty())
1446   Объявляет — TRangeBound<FFrameNumber> MaxFrame = TRangeBound<FFrameNumber>::Exclusive(0);
1448   Перебор — for (const UMovieSceneTrack* Track : Tracks)
1450     Объявляет — TOptional<TRangeBound<FFrameNumber>> MaxUpper = GetMaxUpperBound(Track);
1451     Если (MaxUpper.IsSet())
1453       Записывает в MaxFrame значение TRangeBound<FFrameNumber>::MaxUpper(MaxFrame, MaxUpper.GetValue())
1457   Перебор — for (const FMovieSceneBinding& Binding : ObjectBindings)
1459     Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
1461       Объявляет — TOptional<TRangeBound<FFrameNumber>> MaxUpper = GetMaxUpperBound(Track);
1462       Если (MaxUpper.IsSet())
1464         Записывает в MaxFrame значение TRangeBound<FFrameNumber>::MaxUpper(MaxFrame, MaxUpper.GetValue())
1470   Если (MaxFrame.IsInclusive())
1472     Записывает в MaxFrame значение TRangeBound<FFrameNumber>::Exclusive(MaxFrame.GetValue() + 1)
1475   Записывает в PlaybackRange.Value значение TRange<FFrameNumber>(TRangeBound<FFrameNumber>::Inclusive(0), MaxFrame)
1477 Иначе
1477   Если (PlaybackRange.Value.GetUpperBound().IsInclusive())
1480     Записывает в PlaybackRange.Value значение TRange<FFrameNumber>(PlaybackRange.Value.GetLowerBound(), TRangeBound<FFrameNumber>::Exclusive(PlaybackRange.Value.GetUpperBoundValue() + 1))
1484 Если (!PlaybackRange.Value.HasLowerBound() || !PlaybackRange.Value.HasUpperBound() || PlaybackRange.Value.IsDegenerate())
1486   Записывает в PlaybackRange.Value значение TRange<FFrameNumber>(FFrameNumber(0), FFrameNumber(0))
1489 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1490   Если (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::FloatToIntConversion)
1492     Записывает в EditorData.ViewStart значение EditorData.ViewRange_DEPRECATED.GetLowerBoundValue()
1493     Записывает в EditorData.ViewEnd значение EditorData.ViewRange_DEPRECATED.GetUpperBoundValue()
1495     Записывает в EditorData.WorkStart значение EditorData.WorkingRange_DEPRECATED.GetLowerBoundValue()
1496     Записывает в EditorData.WorkEnd значение EditorData.WorkingRange_DEPRECATED.GetUpperBoundValue()
1500   Если (StartTime_DEPRECATED != FLT_MAX && EndTime_DEPRECATED != -FLT_MAX)
1502     Записывает в EditorData.WorkStart значение StartTime_DEPRECATED
1503     Записывает в EditorData.WorkEnd значение EndTime_DEPRECATED
1505   Иначе
1505     Если (EditorData.WorkStart >= EditorData.WorkEnd)
1507       Записывает в EditorData.WorkStart значение PlaybackRange.Value.GetLowerBoundValue() / TickResolution
1508       Записывает в EditorData.WorkEnd значение PlaybackRange.Value.GetUpperBoundValue() / TickResolution
1511   Если (EditorData.ViewStart >= EditorData.ViewEnd)
1514     Объявляет — const double RangeStartSeconds = PlaybackRange.Value.GetLowerBoundValue() / TickResolution;
1515     Объявляет — const double RangeEndSeconds = PlaybackRange.Value.GetUpperBoundValue() / TickResolution;
1518     Объявляет — const double OutputChange = (RangeEndSeconds - RangeStartSeconds) * 0.1;
1520     Объявляет — double ExpandedStart = RangeStartSeconds - OutputChange;
1521     Объявляет — double ExpandedEnd = RangeEndSeconds + OutputChange;
1523     Записывает в EditorData.ViewStart значение ExpandedStart
1524     Записывает в EditorData.ViewEnd значение ExpandedEnd
1527   Если (SelectionRange.Value.GetLowerBound().IsOpen() || SelectionRange.Value.GetUpperBound().IsOpen())
1529     Записывает в SelectionRange.Value значение TRange<FFrameNumber>::Empty()
```

<a id="sym-1469312"></a>

## UMovieScene::RemoveNullTracks

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1534 · function

```
bool UMovieScene::RemoveNullTracks()
```

AST · строки 1534–1585

```
1537 Объявляет — bool bNullTracksFound = false;
1538 Цикл — for( int32 TrackIndex = 0; TrackIndex < Tracks.Num(); )
1540   Если (Tracks[TrackIndex] == nullptr)
1542     Записывает в bNullTracksFound значение true
1543     Вызывает Tracks.RemoveAt(TrackIndex)
1545   Иначе
1547     Операция — ++TrackIndex
1551 Перебор — for (FMovieSceneBinding& Binding : ObjectBindings)
1553   Обновляет bNullTracksFound операцией |= с Binding.RemoveNullTracks()
1554   Обновляет bNullTracksFound операцией |= с Binding.RemoveNulls()
1557 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1558   Цикл — for (int32 RootFolderIndex = 0; RootFolderIndex < RootFolders.Num();)
1560     Если (RootFolders[RootFolderIndex] == nullptr)
1562       Обновляет bNullTracksFound операцией |= с true
1563       Вызывает RootFolders.RemoveAt(RootFolderIndex)
1565     Иначе
1567       Операция — ++RootFolderIndex
1572 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1573   Перебор — for (FFrameNumber MarkedFrame : EditorData.MarkedFrames_DEPRECATED)
1575     Вызывает MarkedFrames.Add(FMovieSceneMarkedFrame(MarkedFrame))
1577   Вызывает EditorData.MarkedFrames_DEPRECATED.Empty()
1581   Вызывает CleanSectionGroups()
1584 Возвращает bNullTracksFound
```

<a id="sym-1469313"></a>

## UMovieScene::PreSave

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1591 · function

```
void UMovieScene::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1591–1620

```
1593 Вызывает Super::PreSave(ObjectSaveContext)
1595 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1597   Цикл — for (auto It = ObjectsToDisplayNames.CreateIterator(); It; ++It)
1599     Объявляет — FGuid ObjectId;
1601     Если (!FGuid::Parse(It.Key(), ObjectId) || ((FindPossessable(ObjectId) == nullptr) && (FindSpawnable(ObjectId) == nullptr)))
1603       Вызывает It.RemoveCurrent()
1607   Цикл — for (auto It = ObjectsToLabels.CreateIterator(); It; ++It)
1609     Объявляет — FGuid ObjectId;
1611     Если (!FGuid::Parse(It.Key(), ObjectId) || ((FindPossessable(ObjectId) == nullptr) && (FindSpawnable(ObjectId) == nullptr)))
1613       Вызывает It.RemoveCurrent()
1618   Вызывает CleanSectionGroups()
```

<a id="sym-1469314"></a>

## UMovieScene::OnDecorationAdded

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1622 · function

```
void UMovieScene::OnDecorationAdded(UObject * NewDecoration)
```

AST · строки 1622–1630

```
1624 Если (IMovieSceneDecoration* DecorationInterface = Cast<IMovieSceneDecoration>(NewDecoration))
1626   Вызывает DecorationInterface->OnDecorationAdded(this)
1629 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnDecorationAdded, NewDecoration)
```

<a id="sym-1469315"></a>

## UMovieScene::OnDecorationRemoved

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1632 · function

```
void UMovieScene::OnDecorationRemoved(UObject * Decoration)
```

AST · строки 1632–1639

```
1634 Если (IMovieSceneDecoration* DecorationInterface = Cast<IMovieSceneDecoration>(Decoration))
1636   Вызывает DecorationInterface->OnDecorationRemoved()
1638 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnDecorationRemoved, Decoration)
```

<a id="sym-1469316"></a>

## UMovieScene::RemoveBinding

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1644 · function

```
void UMovieScene::RemoveBinding(const FGuid & Guid)
```

AST · строки 1644–1663

```
1649 Объявляет — int32 Index = IndexOfBinding(Guid);
1650 Если (Index != INDEX_NONE)
1653   Объявляет — TArray<UMovieSceneTrack*> TracksToRemove(ObjectBindings[Index].GetTracks());
1654   Перебор — for (UMovieSceneTrack* Track : TracksToRemove)
1656     Если (Track && ObjectBindings[Index].GetTracks().Contains(Track))
1658       Вызывает Track->OnRemovedFromMovieScene()
1661   Вызывает ObjectBindings.RemoveAt(Index)
```

<a id="sym-1469317"></a>

## UMovieScene::IndexOfBinding

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1665 · function

```
int32 UMovieScene::IndexOfBinding(const FGuid & ForGuid) const
```

Возвращает результат Algo::BinarySearch с аргументами ObjectBindings, ForGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1665–1668

```
1667 Возвращает Algo::BinarySearch(ObjectBindings, ForGuid)
```

<a id="sym-1469318"></a>

## UMovieScene::IndexOfSpawnable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1670 · function

```
int32 UMovieScene::IndexOfSpawnable(const FGuid & ForGuid) const
```

Возвращает результат Algo::BinarySearch с аргументами Spawnables, ForGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1670–1673

```
1672 Возвращает Algo::BinarySearch(Spawnables, ForGuid)
```

<a id="sym-1469319"></a>

## UMovieScene::IndexOfPossessable

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1675 · function

```
int32 UMovieScene::IndexOfPossessable(const FGuid & ForGuid) const
```

Возвращает результат Algo::BinarySearch с аргументами Possessables, ForGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1675–1678

```
1677 Возвращает Algo::BinarySearch(Possessables, ForGuid)
```

<a id="sym-1469320"></a>

## UMovieScene::ReplaceBinding

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1680 · function

```
void UMovieScene::ReplaceBinding(const FGuid & OldGuid,const FGuid & NewGuid,const FString & Name)
```

AST · строки 1680–1702

```
1682 Если (FMovieSceneBinding* Binding = FindBinding(OldGuid))
1684   Вызывает Binding->SetObjectGuid_Private(NewGuid)
1687   Вызывает ObjectBindings.Sort()
1690   Записывает в Binding значение FindBinding(NewGuid)
1694   Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
1696     Вызывает Track->Modify()
1699   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingRemoved, OldGuid)
1700   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingAdded, *Binding)
```

<a id="sym-1469321"></a>

## UMovieScene::ReplaceBinding

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1704 · function

```
void UMovieScene::ReplaceBinding(const FGuid & BindingToReplaceGuid,const FMovieSceneBinding & NewBinding)
```

AST · строки 1704–1724

```
1706 Вызывает Modify()
1708 Если (FMovieSceneBinding* Binding = FindBinding(BindingToReplaceGuid))
1710   Записывает в *Binding значение NewBinding
1712   Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
1714     Если (!Track->IsIn(this))
1716       Объявляет — FName NewName = MakeUniqueObjectName(this, Track->GetClass(), *Track->GetName());
1717       Вызывает Track->Rename(*NewName.ToString(), this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1721   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingRemoved, BindingToReplaceGuid)
1722   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingAdded, *Binding)
```

<a id="sym-1469322"></a>

## UMovieScene::MoveBindingContents

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1726 · function

```
void UMovieScene::MoveBindingContents(const FGuid & SourceBindingId,const FGuid & DestinationBindingId)
```

AST · строки 1726–1810

```
1728 Объявляет — FMovieSceneBinding* SourceBinding = FindBinding(SourceBindingId);
1729 Объявляет — FMovieSceneBinding* DestinationBinding = FindBinding(DestinationBindingId);
1731 Если (SourceBinding && DestinationBinding)
1734   Вызывает DestinationBinding->SetTracks(SourceBinding->StealTracks(this), this)
1738   Перебор — for (UMovieSceneTrack* Track : DestinationBinding->GetTracks())
1740     Вызывает Track->Modify()
1744 Объявляет — FMovieSceneSpawnable* DestinationSpawnable = FindSpawnable(DestinationBindingId);
1746 Объявляет — TArray<FGuid> BindingsToRemove;
1747 Цикл — for( auto SourcePossessableIter( Possessables.CreateIterator() ); SourcePossessableIter; ++SourcePossessableIter)
1749   Объявляет — FMovieScenePossessable& SourcePossessable = *SourcePossessableIter;
1753   Если (SourcePossessable.GetParent() == SourceBindingId)
1756     Объявляет — bool bUseSourcePossessable = true;
1757     Цикл — for (auto DestinationPossessableIter(Possessables.CreateIterator()); DestinationPossessableIter; ++DestinationPossessableIter)
1759       Объявляет — FMovieScenePossessable& DestinationPossessable = *DestinationPossessableIter;
1761       Если (DestinationPossessable.GetName() == SourcePossessable.GetName() && DestinationPossessable.GetParent() == DestinationBindingId)
1765         Ветка препроцессора — #if WITH_EDITORONLY_DATA
1766           Если (SourcePossessable.GetPossessedObjectClass() != DestinationPossessable.GetPossessedObjectClass())
1768             Записывает в bUseSourcePossessable значение false
1771         Если (bUseSourcePossessable)
1773           Вызывает BindingsToRemove.Add(DestinationPossessable.GetGuid())
1776         Иначе
1778           Вызывает BindingsToRemove.Add(SourcePossessable.GetGuid())
1780         Выходит из ближайшего цикла или switch — break;
1784     Если (bUseSourcePossessable)
1786       Вызывает SourcePossessable.SetParent(DestinationBindingId, this)
1787       Если (DestinationSpawnable)
1789         Вызывает DestinationSpawnable->AddChildPossessable(SourcePossessable.GetGuid())
1795 Перебор — for (FGuid BindingToRemove : BindingsToRemove)
1797   Цикл — for (auto PossessableIter(Possessables.CreateIterator()); PossessableIter; ++PossessableIter)
1799     Объявляет — FMovieScenePossessable& Possessable = *PossessableIter;
1800     Если (Possessable.GetGuid() == BindingToRemove)
1802       Вызывает Possessables.RemoveAt(PossessableIter.GetIndex())
1803       Выходит из ближайшего цикла или switch — break;
1807   Вызывает RemoveBinding(BindingToRemove)
1808   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingRemoved, BindingToRemove)
```

<a id="sym-1469323"></a>

## UMovieScene::FindBinding

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1812 · function

```
FMovieSceneBinding * UMovieScene::FindBinding(const FGuid & ForGuid)
```

AST · строки 1812–1820

```
1814 Объявляет — int32 Index = IndexOfBinding(ForGuid);
1815 Если (Index != INDEX_NONE)
1817   Возвращает &ObjectBindings[Index]
1819 Возвращает nullptr
```

<a id="sym-1469324"></a>

## UMovieScene::FindBinding

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1822 · function

```
const FMovieSceneBinding * UMovieScene::FindBinding(const FGuid & ForGuid) const
```

AST · строки 1822–1830

```
1824 Объявляет — int32 Index = IndexOfBinding(ForGuid);
1825 Если (Index != INDEX_NONE)
1827   Возвращает &ObjectBindings[Index]
1829 Возвращает nullptr
```

<a id="sym-1469325"></a>

## UMovieScene::SetClockSource

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1832 · function

```
void UMovieScene::SetClockSource(EUpdateClockSource InNewClockSource)
```

AST · строки 1832–1839

```
1834 Если (ClockSource != InNewClockSource)
1836   Записывает в ClockSource значение InNewClockSource
1837   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnClockChanged, InNewClockSource, CustomClock)
```

<a id="sym-1469326"></a>

## UMovieScene::SetClockSource

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1841 · function

```
void UMovieScene::SetClockSource(UObject * InNewClockSource)
```

AST · строки 1841–1848

```
1843 Объявляет — UMovieSceneExternalClock* Clock = NewObject<UMovieSceneExternalClock>(this);
1844 Записывает в Clock->CustomClockSourcePath значение InNewClockSource
1846 Записывает в ClockSource значение EUpdateClockSource::Custom
1847 Записывает в CustomClock значение Clock
```

<a id="sym-1469327"></a>

## UMovieScene::SetCustomClock

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1850 · function

```
void UMovieScene::SetCustomClock(UMovieSceneClock * InNewClockSource)
```

AST · строки 1850–1864

```
1852 Если (ClockSource == EUpdateClockSource::Custom && CustomClock == InNewClockSource)
1854   Завершает вызов без значения
1857 Записывает в ClockSource значение EUpdateClockSource::Custom
1858 Если (!InNewClockSource->IsIn(this))
1860   Записывает в InNewClockSource значение DuplicateObject<UMovieSceneClock>(InNewClockSource, this)
1862 Записывает в CustomClock значение InNewClockSource
1863 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnClockChanged, EUpdateClockSource::Custom, CustomClock)
```

<a id="sym-1469328"></a>

## UMovieScene::MakeCustomTimeController

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1866 · function

```
TSharedPtr<FMovieSceneTimeController> UMovieScene::MakeCustomTimeController(UObject * PlaybackContext)
```

AST · строки 1866–1873

```
1868 Если (CustomClock != nullptr && ClockSource == EUpdateClockSource::Custom)
1870   Возвращает CustomClock->MakeTimeController(PlaybackContext)
1872 Возвращает nullptr
```

<a id="sym-1469329"></a>

## UMovieScene::GetEarliestTimecodeSource

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1875 · function

```
FMovieSceneTimecodeSource UMovieScene::GetEarliestTimecodeSource() const
```

AST · строки 1875–1916

```
1877 Объявляет — FMovieSceneTimecodeSource EarliestTimecodeSource;
1879 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1881   Объявляет — const TArray<UMovieSceneSection*> MovieSceneSections = GetAllSections();
1884   Объявляет — const FMovieSceneTimecodeSource DefaultTimecodeSource;
1885   Объявляет — int32 Index = 0;
1886   Цикл с условием — while (Index < MovieSceneSections.Num() && EarliestTimecodeSource == DefaultTimecodeSource)
1888     Если (MovieSceneSections[Index])
1890       Записывает в EarliestTimecodeSource значение MovieSceneSections[Index]->TimecodeSource
1893     Операция — ++Index
1898   Цикл — for (; Index < MovieSceneSections.Num(); ++Index)
1900     Если (!MovieSceneSections[Index])
1902       Переходит к следующей итерации — continue;
1905     Объявляет — const FMovieSceneTimecodeSource SectionTimecodeSource = MovieSceneSections[Index]->TimecodeSource;
1906     Объявляет — const FFrameRate ComparisonFrameRate;
1907     Если (SectionTimecodeSource.Timecode.ToFrameNumber(ComparisonFrameRate) < EarliestTimecodeSource.Timecode.ToFrameNumber(ComparisonFrameRate))
1909       Записывает в EarliestTimecodeSource значение SectionTimecodeSource
1915 Возвращает EarliestTimecodeSource
```

<a id="sym-1469330"></a>

## UMovieScene::SetMarkedFrame

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1918 · function

```
void UMovieScene::SetMarkedFrame(int32 InMarkIndex,FFrameNumber InFrameNumber)
```

AST · строки 1918–1926

```
1920 Если (InMarkIndex < 0 && InMarkIndex > MarkedFrames.Num()-1)
1922   Завершает вызов без значения
1925 Записывает в MarkedFrames[InMarkIndex].FrameNumber значение InFrameNumber
```

<a id="sym-1469331"></a>

## UMovieScene::AddMarkedFrame

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1928 · function

```
int32 UMovieScene::AddMarkedFrame(const FMovieSceneMarkedFrame & InMarkedFrame)
```

AST · строки 1928–1972

```
1930 Объявляет — FString NewLabel;
1932 Если (InMarkedFrame.Label.IsEmpty())
1934   Объявляет — FText Characters = LOCTEXT("MarkedFrameCharacters", "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
1936   Объявляет — int32 NumCharacters = 1;
1937   Объявляет — bool bFound = false;
1938   Цикл с условием — while (!bFound)
1940     Объявляет — int32 CharacterIndex = 0;
1941     Цикл — for (; CharacterIndex < Characters.ToString().Len() && !bFound; ++CharacterIndex)
1943       Записывает в NewLabel значение FString::ChrN(NumCharacters, Characters.ToString()[CharacterIndex])
1944       Объявляет — bool bExists = false;
1945       Перебор — for (const FMovieSceneMarkedFrame& MarkedFrame : MarkedFrames)
1947         Если (MarkedFrame.Label == NewLabel)
1949           Записывает в bExists значение true
1950           Выходит из ближайшего цикла или switch — break;
1954       Если (!bExists)
1956         Записывает в bFound значение true
1959     Операция — ++NumCharacters
1963 Объявляет — int32 MarkedIndex = MarkedFrames.Add(InMarkedFrame);
1965 Если (!NewLabel.IsEmpty())
1967   Записывает в MarkedFrames[MarkedIndex].Label значение NewLabel
1970 Вызывает SortMarkedFrames()
1971 Возвращает FindMarkedFrameByFrameNumber(InMarkedFrame.FrameNumber)
```

<a id="sym-1469332"></a>

## UMovieScene::DeleteMarkedFrame

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1974 · function

```
void UMovieScene::DeleteMarkedFrame(int32 DeleteIndex)
```

AST · строки 1974–1978

```
1976 Вызывает MarkedFrames.RemoveAt(DeleteIndex)
1977 Вызывает SortMarkedFrames()
```

<a id="sym-1469333"></a>

## UMovieScene::DeleteMarkedFrames

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1980 · function

```
void UMovieScene::DeleteMarkedFrames()
```

Передаёт управление MarkedFrames.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1980–1983

```
1982 Вызывает MarkedFrames.Empty()
```

<a id="sym-1469334"></a>

## UMovieScene::SortMarkedFrames

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1985 · function

```
void UMovieScene::SortMarkedFrames()
```

AST · строки 1985–1988

```
1987 Вызывает MarkedFrames.Sort([&](const FMovieSceneMarkedFrame& A, const FMovieSceneMarkedFrame& B) { return A.FrameNumber < B.FrameNumber; })
```

<a id="sym-1469335"></a>

## UMovieScene::SortMarkedFrames::__anonb04db43e0302

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1987 · function

```
UMovieScene::SortMarkedFrames::__anonb04db43e0302(const FMovieSceneMarkedFrame& A, const FMovieSceneMarkedFrame& B)
```

Лямбда AST · строки 1987–1987

```
1987 Захват лямбды — [&]
1987 Возвращает A.FrameNumber < B.FrameNumber
```

<a id="sym-1469336"></a>

## UMovieScene::FindMarkedFrameByLabel

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 1990 · function

```
int32 UMovieScene::FindMarkedFrameByLabel(const FString & InLabel) const
```

AST · строки 1990–2000

```
1992 Цикл — for (int32 Index = 0; Index < MarkedFrames.Num(); ++Index)
1994   Если (MarkedFrames[Index].Label == InLabel)
1996     Возвращает Index
1999 Возвращает INDEX_NONE
```

<a id="sym-1469337"></a>

## UMovieScene::FindMarkedFrameByFrameNumber

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 2002 · function

```
int32 UMovieScene::FindMarkedFrameByFrameNumber(FFrameNumber InFrameNumber) const
```

AST · строки 2002–2012

```
2004 Цикл — for (int32 Index = 0; Index < MarkedFrames.Num(); ++Index)
2006   Если (MarkedFrames[Index].FrameNumber == InFrameNumber)
2008     Возвращает Index
2011 Возвращает INDEX_NONE
```

<a id="sym-1469338"></a>

## UMovieScene::FindNextMarkedFrame

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 2014 · function

```
int32 UMovieScene::FindNextMarkedFrame(FFrameNumber InFrameNumber,bool bForwards)
```

AST · строки 2014–2045

```
2016 Если (MarkedFrames.Num() == 0)
2018   Возвращает INDEX_NONE
2021 Вызывает MarkedFrames.Sort([&](const FMovieSceneMarkedFrame& A, const FMovieSceneMarkedFrame& B) { return A.FrameNumber < B.FrameNumber; })
2023 Если (bForwards)
2025   Цикл — for (int32 Index = MarkedFrames.Num() - 2; Index >= 0; --Index)
2027     Если (InFrameNumber >= MarkedFrames[Index].FrameNumber)
2029       Возвращает Index + 1
2032   Возвращает 0
2034 Иначе
2036   Цикл — for (int32 Index = 1; Index < MarkedFrames.Num(); ++Index)
2038     Если (InFrameNumber <= MarkedFrames[Index].FrameNumber)
2040       Возвращает Index - 1
2043   Возвращает MarkedFrames.Num() - 1
```

<a id="sym-1469339"></a>

## UMovieScene::FindNextMarkedFrame::__anonb04db43e0402

Source/Runtime/MovieScene/Private/MovieScene.cpp, строка 2021 · function

```
UMovieScene::FindNextMarkedFrame::__anonb04db43e0402(const FMovieSceneMarkedFrame& A, const FMovieSceneMarkedFrame& B)
```

Лямбда AST · строки 2021–2021

```
2021 Захват лямбды — [&]
2021 Возвращает A.FrameNumber < B.FrameNumber
```

<a id="sym-1469340"></a>

## FMovieSceneBinding::AddTrack

Source/Runtime/MovieScene/Private/MovieSceneBinding.cpp, строка 14 · function

```
void FMovieSceneBinding::AddTrack(UMovieSceneTrack & NewTrack,UMovieScene * Owner)
```

AST · строки 14–26

```
16 Ветка препроцессора — #if WITH_EDITOR
17   Если (!UMovieScene::IsTrackClassAllowed(NewTrack.GetClass()))
19     Завершает вызов без значения
23 Вызывает Tracks.Add(&NewTrack)
25 Вызывает Owner->EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackAddedToBinding, &NewTrack, ObjectGuid)
```

<a id="sym-1469341"></a>

## FMovieSceneBinding::RemoveTrack

Source/Runtime/MovieScene/Private/MovieSceneBinding.cpp, строка 28 · function

```
bool FMovieSceneBinding::RemoveTrack(UMovieSceneTrack & Track,UMovieScene * Owner)
```

AST · строки 28–37

```
30 Если (Tracks.RemoveSingle(&Track) != 0)
32   Вызывает Track.OnRemovedFromMovieScene()
33   Вызывает Owner->EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackRemovedFromBinding, &Track, ObjectGuid)
34   Возвращает true
36 Возвращает false
```

<a id="sym-1469342"></a>

## FMovieSceneBinding::RemoveNullTracks

Source/Runtime/MovieScene/Private/MovieSceneBinding.cpp, строка 39 · function

```
bool FMovieSceneBinding::RemoveNullTracks()
```

AST · строки 39–52

```
41 Объявляет — bool bNullTracksFound = false;
42 Цикл — for (int32 TrackIndex = Tracks.Num()-1; TrackIndex >= 0; --TrackIndex)
44   Если (Tracks[TrackIndex] == nullptr)
46     Записывает в bNullTracksFound значение true
47     Вызывает Tracks.RemoveAt(TrackIndex)
51 Возвращает bNullTracksFound
```

<a id="sym-1469343"></a>

## FMovieSceneBinding::StealTracks

Source/Runtime/MovieScene/Private/MovieSceneBinding.cpp, строка 54 · function

```
TArray<UMovieSceneTrack * > FMovieSceneBinding::StealTracks(UMovieScene * Owner)
```

AST · строки 54–68

```
56 Если (Owner)
58   Перебор — for (UMovieSceneTrack* Track : Tracks)
60     Вызывает Track->OnRemovedFromMovieScene()
61     Вызывает Owner->EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackRemovedFromBinding, Track, ObjectGuid)
65 Объявляет — decltype(Tracks) Empty;
66 Вызывает Swap(Empty, Tracks)
67 Возвращает Empty
```

<a id="sym-1469344"></a>

## FMovieSceneBinding::SetTracks

Source/Runtime/MovieScene/Private/MovieSceneBinding.cpp, строка 70 · function

```
void FMovieSceneBinding::SetTracks(TArray<UMovieSceneTrack * > && InTracks,UMovieScene * Owner)
```

AST · строки 70–109

```
74 Объявляет — TSet<UMovieSceneTrack*> NewTracks;
75 Перебор — for (UMovieSceneTrack* Track : InTracks)
77   Вызывает NewTracks.Add(Track)
80 Цикл — for (int32 Index = Tracks.Num()-1; Index >= 0; --Index)
82   Объявляет — UMovieSceneTrack* Track = Tracks[Index];
83   Если (!NewTracks.Contains(Track))
85     Вызывает Track->OnRemovedFromMovieScene()
86     Вызывает Tracks.RemoveAt(Index, EAllowShrinking::No)
87     Если (Owner)
89       Вызывает Owner->EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackRemovedFromBinding, Track, ObjectGuid)
92   Иначе
94     Вызывает NewTracks.Remove(Track)
98 Перебор — for (UMovieSceneTrack* Track : NewTracks)
100   Вызывает Tracks.Add(Track)
101   Если (Owner)
103     Вызывает Track->OnAddedToMovieScene(Owner)
104     Вызывает Owner->EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnTrackAddedToBinding, Track, ObjectGuid)
108 Вызывает Tracks.Shrink()
```

<a id="sym-1469345"></a>

## UMovieSceneBindingOverrides::UMovieSceneBindingOverrides

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 7 · function

```
UMovieSceneBindingOverrides::UMovieSceneBindingOverrides(const FObjectInitializer & Init)
```

AST · строки 7–11

```
8 Инициализирует — : Super(Init) , bLookupDirty(true)
10 Пустое тело функции.
```

<a id="sym-1469346"></a>

## UMovieSceneBindingOverrides::LocateBoundObjects

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 13 · function

```
bool UMovieSceneBindingOverrides::LocateBoundObjects(const FGuid & InBindingId,FMovieSceneSequenceID InSequenceID,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 13–46

```
15 Если (bLookupDirty)
17   Вызывает RebuildLookupMap()
20 Объявляет — bool bAllowDefault = true;
22 Цикл — for (auto It = LookupMap.CreateConstKeyIterator(InBindingId);It;++It)
24   Объявляет — const FMovieSceneBindingOverrideData& Data = BindingData[It.Value()];
27   Если (Data.ObjectBindingId.ReinterpretAsFixed().SequenceID != InSequenceID)
29     Переходит к следующей итерации — continue;
32   Объявляет — UObject* Object = Data.Object.Get();
34   Если (Data.bOverridesDefault)
36     Записывает в bAllowDefault значение false
39   Если (Object)
41     Вызывает OutObjects.Add(Object)
45 Возвращает bAllowDefault
```

<a id="sym-1469347"></a>

## UMovieSceneBindingOverrides::SetBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 48 · function

```
void UMovieSceneBindingOverrides::SetBinding(FMovieSceneObjectBindingID Binding,const TArray<UObject * > & Objects,bool bAllowBindingsFromAsset)
```

AST · строки 48–67

```
50 Вызывает ResetBinding(Binding)
52 Перебор — for (UObject* Object : Objects)
54   Если (!Object)
56     Переходит к следующей итерации — continue;
59   Вызывает LookupMap.Add(Binding.GetGuid(), BindingData.Num())
61   Объявляет — FMovieSceneBindingOverrideData NewBinding;
62   Записывает в NewBinding.ObjectBindingId значение Binding
63   Записывает в NewBinding.Object значение Object
64   Записывает в NewBinding.bOverridesDefault значение !bAllowBindingsFromAsset
65   Вызывает BindingData.Add(NewBinding)
```

<a id="sym-1469348"></a>

## UMovieSceneBindingOverrides::AddBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 69 · function

```
void UMovieSceneBindingOverrides::AddBinding(FMovieSceneObjectBindingID Binding,UObject * Object,bool bAllowBindingsFromAsset)
```

AST · строки 69–81

```
71 Если (Object)
73   Вызывает LookupMap.Add(Binding.GetGuid(), BindingData.Num())
75   Объявляет — FMovieSceneBindingOverrideData NewBinding;
76   Записывает в NewBinding.ObjectBindingId значение Binding
77   Записывает в NewBinding.Object значение Object
78   Записывает в NewBinding.bOverridesDefault значение !bAllowBindingsFromAsset
79   Вызывает BindingData.Add(NewBinding)
```

<a id="sym-1469349"></a>

## UMovieSceneBindingOverrides::RemoveBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 83 · function

```
void UMovieSceneBindingOverrides::RemoveBinding(FMovieSceneObjectBindingID Binding,UObject * Object)
```

AST · строки 83–93

```
85 Объявляет — int32 NumRemoved = BindingData.RemoveAll([=](const FMovieSceneBindingOverrideData& InBindingData){ return InBindingData.Object == Object && Binding == InBindingData.ObjectBindingId; });
89 Если (NumRemoved)
91   Записывает в bLookupDirty значение true
```

<a id="sym-1469350"></a>

## UMovieSceneBindingOverrides::RemoveBinding::__anon0de2ecec0102

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 85 · function

```
UMovieSceneBindingOverrides::RemoveBinding::__anon0de2ecec0102(const FMovieSceneBindingOverrideData& InBindingData)
```

Лямбда AST · строки 85–87

```
85 Захват лямбды — [=]
86 Возвращает InBindingData.Object == Object && Binding == InBindingData.ObjectBindingId
```

<a id="sym-1469351"></a>

## UMovieSceneBindingOverrides::ResetBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 95 · function

```
void UMovieSceneBindingOverrides::ResetBinding(FMovieSceneObjectBindingID Binding)
```

AST · строки 95–105

```
97 Объявляет — int32 NumRemoved = BindingData.RemoveAll([=](const FMovieSceneBindingOverrideData& InBindingData){ return Binding == InBindingData.ObjectBindingId; });
101 Если (NumRemoved)
103   Записывает в bLookupDirty значение true
```

<a id="sym-1469352"></a>

## UMovieSceneBindingOverrides::ResetBinding::__anon0de2ecec0202

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 97 · function

```
UMovieSceneBindingOverrides::ResetBinding::__anon0de2ecec0202(const FMovieSceneBindingOverrideData& InBindingData)
```

Лямбда AST · строки 97–99

```
97 Захват лямбды — [=]
98 Возвращает Binding == InBindingData.ObjectBindingId
```

<a id="sym-1469353"></a>

## UMovieSceneBindingOverrides::ResetBindings

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 107 · function

```
void UMovieSceneBindingOverrides::ResetBindings()
```

AST · строки 107–115

```
109 Если (BindingData.Num())
111   Вызывает BindingData.Reset()
112   Вызывает LookupMap.Reset()
113   Записывает в bLookupDirty значение false
```

<a id="sym-1469354"></a>

## UMovieSceneBindingOverrides::RebuildLookupMap

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 117 · function

```
void UMovieSceneBindingOverrides::RebuildLookupMap() const
```

AST · строки 117–127

```
119 Вызывает LookupMap.Reset()
121 Цикл — for (int32 Index = 0; Index < BindingData.Num(); ++Index)
123   Вызывает LookupMap.Add(BindingData[Index].ObjectBindingId.GetGuid(), Index)
126 Записывает в bLookupDirty значение false
```

<a id="sym-1469355"></a>

## UMovieSceneBindingOverrides::PostEditChangeProperty

Source/Runtime/MovieScene/Private/MovieSceneBindingOverrides.cpp, строка 131 · function

```
void UMovieSceneBindingOverrides::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 131–135

```
133 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
134 Вызывает RebuildLookupMap()
```

<a id="sym-1469356"></a>

## FMovieSceneBindingProxy::GetMovieScene

Source/Runtime/MovieScene/Private/MovieSceneBindingProxy.cpp, строка 8 · function

```
UMovieScene * FMovieSceneBindingProxy::GetMovieScene() const
```

AST · строки 8–11

```
10 Возвращает Sequence ? Sequence->GetMovieScene() : nullptr
```

<a id="sym-1469357"></a>

## UE::MovieScene::FindBoundObjectProxy

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 17 · function

```
UObject * UE::MovieScene::FindBoundObjectProxy(UObject * BoundObject)
```

AST · строки 17–34

```
19 Если (!BoundObject)
21   Возвращает nullptr
24 Объявляет — IMovieSceneBoundObjectProxy* RawInterface = Cast<IMovieSceneBoundObjectProxy>(BoundObject);
25 Если (RawInterface)
27   Возвращает RawInterface->NativeGetBoundObjectForSequencer(BoundObject)
29 Иначе
29   Если (BoundObject->GetClass()->ImplementsInterface(UMovieSceneBoundObjectProxy::StaticClass()))
31     Возвращает IMovieSceneBoundObjectProxy::Execute_BP_GetBoundObjectForSequencer(BoundObject, BoundObject)
33 Возвращает BoundObject
```

<a id="sym-1469358"></a>

## FMovieSceneBindingReferences::GetAllReferences

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 38 · function

```
TArrayView<const FMovieSceneBindingReference> FMovieSceneBindingReferences::GetAllReferences() const
```

AST · строки 38–41

```
40 Возвращает SortedReferences
```

<a id="sym-1469359"></a>

## FMovieSceneBindingReferences::GetAllReferences

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 43 · function

```
TArrayView<FMovieSceneBindingReference> FMovieSceneBindingReferences::GetAllReferences()
```

AST · строки 43–46

```
45 Возвращает SortedReferences
```

<a id="sym-1469360"></a>

## FMovieSceneBindingReferences::GetReferences

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 48 · function

```
TArrayView<const FMovieSceneBindingReference> FMovieSceneBindingReferences::GetReferences(const FGuid & ObjectId) const
```

AST · строки 48–61

```
50 Объявляет — const int32 Num = SortedReferences.Num();
51 Объявляет — const int32 Index = Algo::LowerBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
54 Объявляет — int32 MatchNum = 0;
55 Цикл с условием — while (Index + MatchNum < Num && SortedReferences[Index + MatchNum].ID == ObjectId)
57   Операция — ++MatchNum
60 Возвращает TArrayView<const FMovieSceneBindingReference>(SortedReferences.GetData() + Index, MatchNum)
```

<a id="sym-1469361"></a>

## FMovieSceneBindingReferences::GetReference

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 63 · function

```
const FMovieSceneBindingReference * FMovieSceneBindingReferences::GetReference(const FGuid & ObjectId,int32 BindingIndex) const
```

AST · строки 63–71

```
65 Объявляет — const int32 Index = Algo::LowerBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID) + BindingIndex;
66 Если (SortedReferences.IsValidIndex(Index) && SortedReferences[Index].ID == ObjectId)
68   Возвращает &SortedReferences[Index]
70 Возвращает nullptr
```

<a id="sym-1469362"></a>

## FMovieSceneBindingReferences::HasBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 73 · function

```
bool FMovieSceneBindingReferences::HasBinding(const FGuid & ObjectId) const
```

AST · строки 73–77

```
75 Объявляет — const int32 Index = Algo::LowerBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
76 Возвращает SortedReferences.IsValidIndex(Index) && SortedReferences[Index].ID == ObjectId
```

<a id="sym-1469363"></a>

## FMovieSceneBindingReferences::GetCustomBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 79 · function

```
UMovieSceneCustomBinding * FMovieSceneBindingReferences::GetCustomBinding(const FGuid & ObjectId,int32 BindingIndex)
```

AST · строки 79–82

```
81 Возвращает const_cast<UMovieSceneCustomBinding*>(const_cast<const FMovieSceneBindingReferences*>(this)->GetCustomBinding(ObjectId, BindingIndex))
```

<a id="sym-1469364"></a>

## FMovieSceneBindingReferences::GetCustomBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 84 · function

```
const UMovieSceneCustomBinding * FMovieSceneBindingReferences::GetCustomBinding(const FGuid & ObjectId,int32 BindingIndex) const
```

AST · строки 84–92

```
86 Объявляет — const int32 Index = Algo::LowerBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID) + BindingIndex;
87 Если (SortedReferences.IsValidIndex(Index) && SortedReferences[Index].ID == ObjectId)
89   Возвращает SortedReferences[Index].CustomBinding
91 Возвращает nullptr
```

<a id="sym-1469365"></a>

## FMovieSceneBindingReferences::AddBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 94 · function

```
const FMovieSceneBindingReference * FMovieSceneBindingReferences::AddBinding(const FGuid & ObjectId,FUniversalObjectLocator && NewLocator)
```

AST · строки 94–101

```
96 Объявляет — const int32 Index = Algo::UpperBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
98 Объявляет — FMovieSceneBindingReference& NewBinding = SortedReferences.Insert_GetRef(FMovieSceneBindingReference{ ObjectId, MoveTemp(NewLocator) }, Index);
99 Вызывает NewBinding.InitializeLocatorResolveFlags()
100 Возвращает &NewBinding
```

<a id="sym-1469366"></a>

## FMovieSceneBindingReferences::AddBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 103 · function

```
const FMovieSceneBindingReference * FMovieSceneBindingReferences::AddBinding(const FGuid & ObjectId,FUniversalObjectLocator && NewLocator,ELocatorResolveFlags InResolveFlags,UMovieSceneCustomBinding * CustomBinding)
```

AST · строки 103–110

```
105 Объявляет — const int32 Index = Algo::UpperBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
107 Объявляет — FMovieSceneBindingReference& NewBinding = SortedReferences.Insert_GetRef(FMovieSceneBindingReference{ ObjectId, MoveTemp(NewLocator), InResolveFlags, CustomBinding }, Index);
109 Возвращает &NewBinding
```

<a id="sym-1469367"></a>

## FMovieSceneBindingReferences::AddOrReplaceBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 112 · function

```
const FMovieSceneBindingReference * FMovieSceneBindingReferences::AddOrReplaceBinding(const FGuid & ObjectId,UMovieSceneCustomBinding * NewCustomBinding,int32 BindingIndex)
```

AST · строки 112–129

```
114 Объявляет — const int32 Num = SortedReferences.Num();
115 Объявляет — const int32 Index = Algo::LowerBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
118 Если (BindingIndex >= 0 && Index + BindingIndex < Num && SortedReferences[Index + BindingIndex].ID == ObjectId)
121   Записывает в SortedReferences[Index + BindingIndex] значение FMovieSceneBindingReference{ ObjectId, FUniversalObjectLocator(), ELocatorResolveFlags::None, NewCustomBinding}
122   Возвращает &SortedReferences[Index + BindingIndex]
124 Иначе
127   Возвращает AddBinding(ObjectId, NewCustomBinding)
```

<a id="sym-1469368"></a>

## FMovieSceneBindingReferences::AddOrReplaceBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 131 · function

```
const FMovieSceneBindingReference * FMovieSceneBindingReferences::AddOrReplaceBinding(const FGuid & ObjectId,FUniversalObjectLocator && NewLocator,int32 BindingIndex)
```

AST · строки 131–148

```
133 Объявляет — const int32 Num = SortedReferences.Num();
134 Объявляет — const int32 Index = Algo::LowerBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
137 Если (BindingIndex >= 0 && Index + BindingIndex < Num && SortedReferences[Index + BindingIndex].ID == ObjectId)
140   Записывает в SortedReferences[Index + BindingIndex] значение FMovieSceneBindingReference{ ObjectId, MoveTemp(NewLocator), ELocatorResolveFlags::None, nullptr }
141   Возвращает &SortedReferences[Index + BindingIndex]
143 Иначе
146   Возвращает AddBinding(ObjectId, MoveTemp(NewLocator))
```

<a id="sym-1469369"></a>

## FMovieSceneBindingReferences::RemoveBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 150 · function

```
void FMovieSceneBindingReferences::RemoveBinding(const FGuid & ObjectId)
```

AST · строки 150–159

```
152 Объявляет — const int32 StartIndex = Algo::LowerBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
154 Если (SortedReferences.IsValidIndex(StartIndex) && SortedReferences[StartIndex].ID == ObjectId)
156   Объявляет — const int32 EndIndex = Algo::UpperBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
157   Вызывает SortedReferences.RemoveAt(StartIndex, EndIndex-StartIndex)
```

<a id="sym-1469370"></a>

## FMovieSceneBindingReferences::ResolveBindingFromLocator

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 162 · function

```
UObject * FMovieSceneBindingReferences::ResolveBindingFromLocator(int32 Index,const UE::UniversalObjectLocator::FResolveParams & ResolveParams) const
```

AST · строки 162–175

```
165 Если (ResolveParams.Context)
167   Если (UWorld* World = ResolveParams.Context->GetWorld())
169     Вызывает EnumAddFlags(const_cast<UE::UniversalObjectLocator::FResolveParams&>(ResolveParams).Flags, SortedReferences[Index].ResolveFlags)
173 Объявляет — UObject* ResolvedObject = SortedReferences[Index].Locator.Resolve(ResolveParams).SyncGet().Object;
174 Возвращает UE::MovieScene::FindBoundObjectProxy(ResolvedObject)
```

<a id="sym-1469371"></a>

## FMovieSceneBindingReferences::ResolveBindingInternal

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 177 · function

```
void FMovieSceneBindingReferences::ResolveBindingInternal(const FMovieSceneBindingResolveParams & BindingResolveParams,const UE::UniversalObjectLocator::FResolveParams & LocatorResolveParams,int32 BindingIndex,int32 InternalIndex,TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 177–201

```
180 Если (SortedReferences[InternalIndex].CustomBinding && SharedPlaybackState.IsValid())
182   Объявляет — TArray<UObject*> ResolvedObjects;
184   Объявляет — FMovieSceneBindingResolveResult Result = SortedReferences[InternalIndex].CustomBinding->ResolveBinding(BindingResolveParams, BindingIndex, SharedPlaybackState.ToSharedRef());
185   Перебор — for (TObjectPtr<UObject> ResolvedObject : Result.Objects)
187     Если (ResolvedObject.Get())
189       Вызывает OutObjects.Add(UE::MovieScene::FindBoundObjectProxy(ResolvedObject.Get()))
193 Иначе
196   Если (UObject* ResolvedObject = ResolveBindingFromLocator(InternalIndex, LocatorResolveParams))
198     Вызывает OutObjects.Add(ResolvedObject)
```

<a id="sym-1469372"></a>

## FMovieSceneBindingReferences::ResolveBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 203 · function

```
void FMovieSceneBindingReferences::ResolveBinding(const FGuid & ObjectId,const UE::UniversalObjectLocator::FResolveParams & ResolveParams,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 203–225

```
205 Ветка препроцессора — #if WITH_EDITORONLY_DATA
210   Объявляет — const int32 ContextPlayInEditorID = ResolveParams.Context ? ResolveParams.Context->GetOutermost()->GetPIEInstanceID() : INDEX_NONE;
211   Объявляет — FTemporaryPlayInEditorIDOverride PIEGuard(ContextPlayInEditorID);
214 Объявляет — const int32 StartIndex = Algo::LowerBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
215 Объявляет — const int32 Num = SortedReferences.Num();
217 Цикл — for (int32 Index = StartIndex; Index < Num && SortedReferences[Index].ID == ObjectId; ++Index)
219   Объявляет — UObject* ResolvedObject = ResolveBindingFromLocator(Index, ResolveParams);
220   Если (ResolvedObject)
222     Вызывает OutObjects.Add(ResolvedObject)
```

<a id="sym-1469373"></a>

## FMovieSceneBindingReferences::ResolveBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 227 · function

```
void FMovieSceneBindingReferences::ResolveBinding(const FMovieSceneBindingResolveParams & BindingResolveParams,const UE::UniversalObjectLocator::FResolveParams & LocatorResolveParams,TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 227–236

```
229 Объявляет — const int32 StartIndex = Algo::LowerBoundBy(SortedReferences, BindingResolveParams.ObjectBindingID, &FMovieSceneBindingReference::ID);
230 Объявляет — const int32 Num = SortedReferences.Num();
232 Цикл — for (int32 Index = StartIndex; Index < Num && SortedReferences[Index].ID == BindingResolveParams.ObjectBindingID; ++Index)
234   Вызывает ResolveBindingInternal(BindingResolveParams, LocatorResolveParams, Index - StartIndex, Index, SharedPlaybackState, OutObjects)
```

<a id="sym-1469374"></a>

## FMovieSceneBindingReferences::ResolveSingleBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 238 · function

```
void FMovieSceneBindingReferences::ResolveSingleBinding(const FMovieSceneBindingResolveParams & BindingResolveParams,int32 BindingIndex,const UE::UniversalObjectLocator::FResolveParams & LocatorResolveParams,TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 238–245

```
240 Объявляет — const int32 Index = Algo::LowerBoundBy(SortedReferences, BindingResolveParams.ObjectBindingID, &FMovieSceneBindingReference::ID) + BindingIndex;
241 Если (SortedReferences.IsValidIndex(Index) && SortedReferences[Index].ID == BindingResolveParams.ObjectBindingID)
243   Вызывает ResolveBindingInternal(BindingResolveParams, LocatorResolveParams, BindingIndex, Index, SharedPlaybackState, OutObjects)
```

<a id="sym-1469375"></a>

## FMovieSceneBindingReferences::ResolveSingleBinding

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 247 · function

```
UObject * FMovieSceneBindingReferences::ResolveSingleBinding(const FMovieSceneBindingResolveParams & BindingResolveParams,int32 BindingIndex,const UE::UniversalObjectLocator::FResolveParams & LocatorResolveParams,TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 247–256

```
249 Объявляет — TArray<UObject*, TInlineAllocator<1>> ResolvedObjects;
250 Вызывает ResolveSingleBinding(BindingResolveParams, BindingIndex, LocatorResolveParams, SharedPlaybackState, ResolvedObjects)
251 Если (ResolvedObjects.Num() > 0)
253   Возвращает ResolvedObjects[0]
255 Возвращает nullptr
```

<a id="sym-1469376"></a>

## FMovieSceneBindingReferences::RemoveObjects

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 258 · function

```
void FMovieSceneBindingReferences::RemoveObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * InContext)
```

AST · строки 258–276

```
260 Объявляет — const int32 StartIndex = Algo::LowerBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
262 Цикл — for (int32 Index = StartIndex; Index < SortedReferences.Num() && SortedReferences[Index].ID == ObjectId; ++Index)
264   Объявляет — UObject* ResolvedObject = SortedReferences[Index].Locator.SyncFind(InContext);
265   Записывает в ResolvedObject значение UE::MovieScene::FindBoundObjectProxy(ResolvedObject)
267   Если (InObjects.Contains(ResolvedObject))
269     Вызывает SortedReferences.RemoveAt(Index)
271   Иначе
273     Операция — ++Index
```

<a id="sym-1469377"></a>

## FMovieSceneBindingReferences::RemoveInvalidObjects

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 278 · function

```
void FMovieSceneBindingReferences::RemoveInvalidObjects(const FGuid & ObjectId,UObject * InContext)
```

AST · строки 278–296

```
280 Объявляет — const int32 StartIndex = Algo::LowerBoundBy(SortedReferences, ObjectId, &FMovieSceneBindingReference::ID);
282 Цикл — for (int32 Index = StartIndex; Index < SortedReferences.Num() && SortedReferences[Index].ID == ObjectId; ++Index)
284   Объявляет — UObject* ResolvedObject = SortedReferences[Index].Locator.SyncFind(InContext);
285   Записывает в ResolvedObject значение UE::MovieScene::FindBoundObjectProxy(ResolvedObject)
287   Если (!IsValid(ResolvedObject))
289     Вызывает SortedReferences.RemoveAt(Index)
291   Иначе
293     Операция — ++Index
```

<a id="sym-1469378"></a>

## FMovieSceneBindingReferences::FindBindingFromObject

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 298 · function

```
FGuid FMovieSceneBindingReferences::FindBindingFromObject(UObject * InObject,UObject * InContext) const
```

AST · строки 298–311

```
300 Объявляет — FUniversalObjectLocator Locator(InObject, InContext);
302 Перебор — for (const FMovieSceneBindingReference& Ref : SortedReferences)
304   Если (Ref.Locator == Locator)
306     Возвращает Ref.ID
310 Возвращает FGuid()
```

<a id="sym-1469379"></a>

## FMovieSceneBindingReferences::RemoveInvalidBindings

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 313 · function

```
void FMovieSceneBindingReferences::RemoveInvalidBindings(const TSet<FGuid> & ValidBindingIDs)
```

AST · строки 313–328

```
315 Объявляет — const int32 StartNum = SortedReferences.Num();
316 Цикл — for (int32 Index = StartNum-1; Index >= 0; --Index)
318   Если (!ValidBindingIDs.Contains(SortedReferences[Index].ID))
320     Вызывает SortedReferences.RemoveAtSwap(Index, EAllowShrinking::No)
324 Если (SortedReferences.Num() != StartNum)
326   Вызывает Algo::SortBy(SortedReferences, &FMovieSceneBindingReference::ID)
```

<a id="sym-1469380"></a>

## FMovieSceneBindingReference::InitializeLocatorResolveFlags

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 330 · function

```
void FMovieSceneBindingReference::InitializeLocatorResolveFlags()
```

AST · строки 330–342

```
332 Объявляет — using namespace UE::UniversalObjectLocator;
333 Объявляет — auto InitializeFlags = [](const EFragmentTypeFlags& FragmentTypeFlags, ELocatorResolveFlags& OutResolveFlags) { if (EnumHasAllFlags(FragmentTypeFlags, EFragmentTypeFlags::CanBeLoaded | EFragmentTypeFlags::LoadedByDefault)) { EnumAddFlags(OutResolveFlags, ELocatorResolveFlags::Load); } };
341 Вызывает InitializeFlags(Locator.GetDefaultFlags(), ResolveFlags)
```

<a id="sym-1469381"></a>

## FMovieSceneBindingReference::InitializeLocatorResolveFlags::__anon54b6ed1b0102

Source/Runtime/MovieScene/Private/MovieSceneBindingReferences.cpp, строка 334 · function

```
FMovieSceneBindingReference::InitializeLocatorResolveFlags::__anon54b6ed1b0102(const EFragmentTypeFlags& FragmentTypeFlags, ELocatorResolveFlags& OutResolveFlags)
```

Лямбда AST · строки 334–339

```
333 Захват лямбды — []
335 Если (EnumHasAllFlags(FragmentTypeFlags, EFragmentTypeFlags::CanBeLoaded | EFragmentTypeFlags::LoadedByDefault))
337   Вызывает EnumAddFlags(OutResolveFlags, ELocatorResolveFlags::Load)
```

<a id="sym-1469382"></a>

## FMovieSceneClipboardKey::FMovieSceneClipboardKey

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 11 · function

```
FMovieSceneClipboardKey::FMovieSceneClipboardKey(const FMovieSceneClipboardKey & In)
```

AST · строки 11–18

```
12 Инициализирует — : Time(In.Time)
14 Если (In.Data.IsValid())
16   Вызывает In.Data->CopyTo(Data)
```

<a id="sym-1469383"></a>

## FMovieSceneClipboardKey::operator =

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 20 · function

```
FMovieSceneClipboardKey & FMovieSceneClipboardKey::operator =(const FMovieSceneClipboardKey & In)
```

Границы Ctags · строки 20–33

```
22 Записывает в Time значение In.Time
23 Если (In.Data.IsValid())
25   Вызывает In.Data->CopyTo(Data)
27 Иначе
29   Вызывает Data.Reset()
32 Возвращает *this
```

<a id="sym-1469384"></a>

## FMovieSceneClipboardKey::GetTime

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 35 · function

```
FFrameNumber FMovieSceneClipboardKey::GetTime() const
```

AST · строки 35–38

```
37 Возвращает Time
```

<a id="sym-1469385"></a>

## FMovieSceneClipboardKey::SetTime

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 40 · function

```
void FMovieSceneClipboardKey::SetTime(FFrameNumber InTime)
```

Выполняет присваивание Time из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в Time значение InTime
```

<a id="sym-1469386"></a>

## FMovieSceneClipboardKeyTrack::FMovieSceneClipboardKeyTrack

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 45 · function

```
FMovieSceneClipboardKeyTrack::FMovieSceneClipboardKeyTrack(FMovieSceneClipboardKeyTrack && In)
```

AST · строки 45–49

```
46 Инициализирует — : Keys(MoveTemp(In.Keys)) , TypeName(MoveTemp(In.TypeName)) , Name(MoveTemp(In.Name))
49 Пустое тело функции.
```

<a id="sym-1469387"></a>

## FMovieSceneClipboardKeyTrack::operator =

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 51 · function

```
FMovieSceneClipboardKeyTrack & FMovieSceneClipboardKeyTrack::operator =(FMovieSceneClipboardKeyTrack && In)
```

Границы Ctags · строки 51–57

```
53 Записывает в Keys значение MoveTemp(In.Keys)
54 Записывает в TypeName значение MoveTemp(In.TypeName)
55 Записывает в Name значение MoveTemp(In.Name)
56 Возвращает *this
```

<a id="sym-1469388"></a>

## FMovieSceneClipboardKeyTrack::FMovieSceneClipboardKeyTrack

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 60 · function

```
FMovieSceneClipboardKeyTrack::FMovieSceneClipboardKeyTrack(const FMovieSceneClipboardKeyTrack & In)
```

AST · строки 60–64

```
61 Инициализирует — : Keys(In.Keys) , TypeName(In.TypeName) , Name(In.Name)
64 Пустое тело функции.
```

<a id="sym-1469389"></a>

## FMovieSceneClipboardKeyTrack::operator =

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 66 · function

```
FMovieSceneClipboardKeyTrack & FMovieSceneClipboardKeyTrack::operator =(const FMovieSceneClipboardKeyTrack & In)
```

Границы Ctags · строки 66–72

```
68 Записывает в Keys значение In.Keys
69 Записывает в TypeName значение In.TypeName
70 Записывает в Name значение In.Name
71 Возвращает *this
```

<a id="sym-1469390"></a>

## FMovieSceneClipboardKeyTrack::GetName

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 74 · function

```
const FName & FMovieSceneClipboardKeyTrack::GetName() const
```

Границы Ctags · строки 74–77

```
76 Возвращает Name
```

<a id="sym-1469391"></a>

## FMovieSceneClipboard::FMovieSceneClipboard

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 79 · function

```
FMovieSceneClipboard::FMovieSceneClipboard()
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-1469392"></a>

## FMovieSceneClipboard::FMovieSceneClipboard

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 83 · function

```
FMovieSceneClipboard::FMovieSceneClipboard(FMovieSceneClipboard && In)
```

AST · строки 83–87

```
84 Инициализирует — : Environment(In.Environment) , KeyTrackGroups(MoveTemp(In.KeyTrackGroups))
86 Пустое тело функции.
```

<a id="sym-1469393"></a>

## FMovieSceneClipboard::operator =

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 89 · function

```
FMovieSceneClipboard & FMovieSceneClipboard::operator =(FMovieSceneClipboard && In)
```

Границы Ctags · строки 89–94

```
91 Записывает в Environment значение In.Environment
92 Записывает в KeyTrackGroups значение MoveTemp(In.KeyTrackGroups)
93 Возвращает *this
```

<a id="sym-1469394"></a>

## FMovieSceneClipboard::FMovieSceneClipboard

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 96 · function

```
FMovieSceneClipboard::FMovieSceneClipboard(const FMovieSceneClipboard & In)
```

AST · строки 96–100

```
97 Инициализирует — : Environment(In.Environment) , KeyTrackGroups(In.KeyTrackGroups)
99 Пустое тело функции.
```

<a id="sym-1469395"></a>

## FMovieSceneClipboard::operator =

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 102 · function

```
FMovieSceneClipboard & FMovieSceneClipboard::operator =(const FMovieSceneClipboard & In)
```

Границы Ctags · строки 102–107

```
104 Записывает в Environment значение In.Environment
105 Записывает в KeyTrackGroups значение In.KeyTrackGroups
106 Возвращает *this
```

<a id="sym-1469396"></a>

## FMovieSceneClipboard::GetKeyTrackGroups

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 109 · function

```
const TArray<TArray<FMovieSceneClipboardKeyTrack>> & FMovieSceneClipboard::GetKeyTrackGroups() const
```

Границы Ctags · строки 109–112

```
111 Возвращает KeyTrackGroups
```

<a id="sym-1469397"></a>

## FMovieSceneClipboard::GetDisplayText

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 114 · function

```
FText FMovieSceneClipboard::GetDisplayText() const
```

AST · строки 114–140

```
116 Если (KeyTrackGroups.Num())
118   Объявляет — uint32 NumKeys = 0;
119   Перебор — for (const TArray<FMovieSceneClipboardKeyTrack>& Group : KeyTrackGroups)
121     Перебор — for (const FMovieSceneClipboardKeyTrack& Track : Group)
123       Вызывает Track.IterateKeys([&](const FMovieSceneClipboardKey&){ ++NumKeys; return true; })
130   Если (NumKeys == 1)
132     Возвращает FText::Format(LOCTEXT("KeyDisplayFormat_Single", "Clipboard from {0} (1 key)"), FText::AsTime(Environment.DateTime))
134   Иначе
136     Возвращает FText::Format(LOCTEXT("KeyDisplayFormat_Multiple", "Clipboard from {0} ({1} keys)"), FText::AsTime(Environment.DateTime), FText::AsNumber(NumKeys))
139 Возвращает FText::Format(LOCTEXT("GenericClipboardFormat", "Clipboard from {0}"), FText::AsTime(Environment.DateTime))
```

<a id="sym-1469398"></a>

## FMovieSceneClipboard::GetDisplayText::__anon9970a1ce0102

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 123 · function

```
FMovieSceneClipboard::GetDisplayText::__anon9970a1ce0102(const FMovieSceneClipboardKey&)
```

Лямбда AST · строки 123–126

```
123 Захват лямбды — [&]
124 Операция — ++NumKeys
125 Возвращает true
```

<a id="sym-1469399"></a>

## FMovieSceneClipboard::GetEnvironment

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 142 · function

```
const FMovieSceneClipboardEnvironment & FMovieSceneClipboard::GetEnvironment() const
```

Границы Ctags · строки 142–145

```
144 Возвращает Environment
```

<a id="sym-1469400"></a>

## FMovieSceneClipboard::GetEnvironment

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 147 · function

```
FMovieSceneClipboardEnvironment & FMovieSceneClipboard::GetEnvironment()
```

Границы Ctags · строки 147–150

```
149 Возвращает Environment
```

<a id="sym-1469401"></a>

## FMovieSceneClipboardBuilder::Commit

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 152 · function

```
FMovieSceneClipboard FMovieSceneClipboardBuilder::Commit(TOptional<FFrameNumber> CopyRelativeTo)
```

AST · строки 152–198

```
154 Объявляет — FMovieSceneClipboard Clipboard;
157 Если (!CopyRelativeTo.IsSet())
159   Перебор — for (auto& Pair : TrackIndex)
161     Перебор — for (FMovieSceneClipboardKeyTrack& Track : Pair.Value)
163       Вызывает Track.IterateKeys([&](const FMovieSceneClipboardKey& Key){ if (!CopyRelativeTo.IsSet()) { CopyRelativeTo = Key.GetTime(); } else { CopyRelativeTo = FMath::Min(Key.GetTime(), CopyRelativeTo.GetValue()); } return true; })
178 Если (CopyRelativeTo.IsSet())
180   Перебор — for (auto& Pair : TrackIndex)
182     Перебор — for (FMovieSceneClipboardKeyTrack& Track : Pair.Value)
184       Вызывает Track.IterateKeys([&](FMovieSceneClipboardKey& Key){ Key.SetTime(Key.GetTime() - CopyRelativeTo.GetValue()); return true; })
190     Вызывает Clipboard.KeyTrackGroups.Add(MoveTemp(Pair.Value))
193   Записывает в Clipboard.GetEnvironment().CardinalTime значение CopyRelativeTo.GetValue()
196 Вызывает TrackIndex.Reset()
197 Возвращает Clipboard
```

<a id="sym-1469402"></a>

## FMovieSceneClipboardBuilder::Commit::__anon9970a1ce0202

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 163 · function

```
FMovieSceneClipboardBuilder::Commit::__anon9970a1ce0202(const FMovieSceneClipboardKey& Key)
```

Лямбда AST · строки 163–173

```
163 Захват лямбды — [&]
164 Если (!CopyRelativeTo.IsSet())
166   Записывает в CopyRelativeTo значение Key.GetTime()
168 Иначе
170   Записывает в CopyRelativeTo значение FMath::Min(Key.GetTime(), CopyRelativeTo.GetValue())
172 Возвращает true
```

<a id="sym-1469403"></a>

## FMovieSceneClipboardBuilder::Commit::__anon9970a1ce0302

Source/Runtime/MovieScene/Private/MovieSceneClipboard.cpp, строка 184 · function

```
FMovieSceneClipboardBuilder::Commit::__anon9970a1ce0302(FMovieSceneClipboardKey& Key)
```

Лямбда AST · строки 184–187

```
184 Захват лямбды — [&]
185 Вызывает Key.SetTime(Key.GetTime() - CopyRelativeTo.GetValue())
186 Возвращает true
```

<a id="sym-1469404"></a>

## UMovieSceneClock::MakeTimeController

Source/Runtime/MovieScene/Private/MovieSceneClock.cpp, строка 12 · function

```
TSharedPtr<FMovieSceneTimeController> UMovieSceneClock::MakeTimeController(UObject * PlaybackContext) const
```

AST · строки 12–15

```
14 Возвращает MakeShared<FMovieSceneTimeController_Tick>()
```

<a id="sym-1469405"></a>

## UMovieSceneExternalClock::MakeTimeController

Source/Runtime/MovieScene/Private/MovieSceneClock.cpp, строка 17 · function

```
TSharedPtr<FMovieSceneTimeController> UMovieSceneExternalClock::MakeTimeController(UObject * PlaybackContext) const
```

AST · строки 17–20

```
19 Возвращает MakeShared<FMovieSceneTimeController_Custom>(CustomClockSourcePath, PlaybackContext)
```

<a id="sym-1469406"></a>

## MovieSceneHelpers::GetDisplayPathName

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 32 · function

```
FText MovieSceneHelpers::GetDisplayPathName(const UMovieSceneTrack * Track)
```

AST · строки 32–50

```
34 Объявляет — FText DisplayPathName;
36 Объявляет — FGuid ObjectGuid = Track->FindObjectBindingGuid();
37 Если (ObjectGuid.IsValid())
39   Если (UMovieScene* MovieScene = Cast<UMovieScene>(Track->GetOuter()))
41     Записывает в DisplayPathName значение MovieScene->GetObjectDisplayName(ObjectGuid)
45 Ветка препроцессора — #if WITH_EDITOR
46   Записывает в DisplayPathName значение DisplayPathName.IsEmpty() ? Track->GetDisplayName() : FText::Join(FText::FromString("."), DisplayPathName, Track->GetDisplayName())
49 Возвращает DisplayPathName
```

<a id="sym-1469407"></a>

## MovieSceneHelpers::GetDisplayPathName

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 52 · function

```
FText MovieSceneHelpers::GetDisplayPathName(const UMovieSceneSection * Section)
```

AST · строки 52–75

```
54 Объявляет — FText DisplayPathName;
56 Объявляет — UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>();
57 Если (Track)
59   Записывает в DisplayPathName значение GetDisplayPathName(Track)
62 Объявляет — FString SectionName;
63 Если (const UObject* SourceObject = Section->GetSourceObject())
65   Записывает в SectionName значение SourceObject->GetName()
67 Иначе
69   Вызывает Section->GetName(SectionName)
72 Записывает в DisplayPathName значение DisplayPathName.IsEmpty() ? FText::FromString(SectionName) : FText::Join(FText::FromString("."), DisplayPathName, FText::FromString(SectionName))
74 Возвращает DisplayPathName
```

<a id="sym-1469408"></a>

## MovieSceneHelpers::GetDisplayPathName

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 77 · function

```
FText MovieSceneHelpers::GetDisplayPathName(const UMovieSceneSection * Section,const FMovieSceneChannel * Channel,const FMovieSceneChannelMetaData & ChannelMetaData)
```

AST · строки 77–91

```
79 Объявляет — FText DisplayPathName;
81 Записывает в DisplayPathName значение GetDisplayPathName(Section)
83 Ветка препроцессора — #if WITH_EDITOR
84   Если (Channel)
86     Записывает в DisplayPathName значение DisplayPathName.IsEmpty() ? FText::Join(FText::FromString("."), ChannelMetaData.Group, ChannelMetaData.DisplayText) : FText::Join(FText::FromString("."), DisplayPathName, ChannelMetaData.Group, ChannelMetaData.DisplayText)
90 Возвращает DisplayPathName
```

<a id="sym-1469409"></a>

## MovieSceneHelpers::IsSectionKeyable

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 93 · function

```
bool MovieSceneHelpers::IsSectionKeyable(const UMovieSceneSection * Section)
```

AST · строки 93–141

```
95 Если (!Section || !Section->IsActive())
97   Возвращает false
100 Объявляет — UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>();
101 Если (!Track)
103   Возвращает false
106 Если (Track->IsEvalDisabled() || Track->IsRowEvalDisabled(Section->GetRowIndex()))
108   Возвращает false
111 Ветка препроцессора — #if WITH_EDITOR
112   Объявляет — bool bHasAnyChannels = false;
113   Объявляет — bool bHasAnyKeyableChannels = false;
114   Объявляет — const FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
115   Перебор — for (const FMovieSceneChannelEntry& ChannelEntry : ChannelProxy.GetAllEntries())
117     Записывает в bHasAnyChannels значение true
118     Перебор — for (const FMovieSceneChannelMetaData& MetaData : ChannelEntry.GetMetaData())
120       Если (MetaData.bEnabled && MetaData.bCanBeKeyed)
122         Записывает в bHasAnyKeyableChannels значение true
123         Переходит к метке — goto DoneCheckingChannels;
127   Операция — DoneCheckingChannels: if (!bHasAnyChannels) { return true; }
134   Если (!bHasAnyKeyableChannels)
136     Возвращает false
140 Возвращает true
```

<a id="sym-1469410"></a>

## MovieSceneHelpers::FindSectionAtTime

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 143 · function

```
UMovieSceneSection * MovieSceneHelpers::FindSectionAtTime(TArrayView<UMovieSceneSection * const> Sections,FFrameNumber Time,int32 RowIndex)
```

AST · строки 143–158

```
145 Цикл — for( int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex )
147   Объявляет — UMovieSceneSection* Section = Sections[SectionIndex];
150   Если ( (RowIndex == INDEX_NONE || Section->GetRowIndex() == RowIndex) && Section->IsTimeWithinSection( Time ) && IsSectionKeyable(Section) )
153     Возвращает Section
157 Возвращает nullptr
```

<a id="sym-1469411"></a>

## MovieSceneHelpers::FindNearestSectionAtTime

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 160 · function

```
UMovieSceneSection * MovieSceneHelpers::FindNearestSectionAtTime(TArrayView<UMovieSceneSection * const> Sections,FFrameNumber Time,int32 RowIndex)
```

AST · строки 160–202

```
162 Объявляет — TArray<UMovieSceneSection*> OverlappingSections, NonOverlappingSections;
163 Перебор — for (UMovieSceneSection* Section : Sections)
165   Если ((RowIndex == INDEX_NONE || Section->GetRowIndex() == RowIndex) && IsSectionKeyable(Section))
168     Если (Section->GetRange().Contains(Time))
170       Вызывает OverlappingSections.Add(Section)
172     Иначе
174       Вызывает NonOverlappingSections.Add(Section)
179 Если (OverlappingSections.Num())
181   Вызывает Algo::Sort(OverlappingSections, SortOverlappingSections)
182   Возвращает OverlappingSections[0]
185 Если (NonOverlappingSections.Num())
187   Вызывает Algo::SortBy(NonOverlappingSections, Projection(&UMovieSceneSection::GetRange, &TRange<FFrameNumber>::GetUpperBound), SortUpperBounds)
189   Объявляет — const int32 PreviousIndex = Algo::UpperBoundBy(NonOverlappingSections, TRangeBound<FFrameNumber>(Time), Projection(&UMovieSceneSection::GetRange, &TRange<FFrameNumber>::GetUpperBound), SortUpperBounds)-1;
190   Если (NonOverlappingSections.IsValidIndex(PreviousIndex))
192     Возвращает NonOverlappingSections[PreviousIndex]
194   Иначе
196     Вызывает Algo::SortBy(NonOverlappingSections, [](const UMovieSceneSection* A) { return A ? A->GetRange().GetLowerBound() : FFrameNumber(0); }, SortLowerBounds)
197     Возвращает NonOverlappingSections[0]
201 Возвращает nullptr
```

<a id="sym-1469412"></a>

## MovieSceneHelpers::FindNearestSectionAtTime::__anon097acc7a0102

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 196 · function

```
MovieSceneHelpers::FindNearestSectionAtTime::__anon097acc7a0102(const UMovieSceneSection* A)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — []
196 Возвращает A ? A->GetRange().GetLowerBound() : FFrameNumber(0)
```

<a id="sym-1469413"></a>

## MovieSceneHelpers::FindNextSection

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 204 · function

```
UMovieSceneSection * MovieSceneHelpers::FindNextSection(TArrayView<UMovieSceneSection * const> Sections,FFrameNumber Time)
```

AST · строки 204–242

```
206 Объявляет — FFrameNumber MinTime = TNumericLimits<FFrameNumber>::Max();
208 Объявляет — TMap<FFrameNumber, int32> StartTimeMap;
209 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
211   Объявляет — UMovieSceneSection* ShotSection = Sections[SectionIndex];
213   Если (ShotSection && ShotSection->HasStartFrame() && !ShotSection->GetRange().Contains(Time))
215     Вызывает StartTimeMap.Add(ShotSection->GetInclusiveStartFrame(), SectionIndex)
219 Вызывает StartTimeMap.KeySort(TLess<FFrameNumber>())
221 Объявляет — int32 NextSectionIndex = -1;
222 Цикл — for (auto StartTimeIt = StartTimeMap.CreateIterator(); StartTimeIt; ++StartTimeIt)
224   Объявляет — FFrameNumber StartTime = StartTimeIt->Key;
225   Если (StartTime > Time)
227     Объявляет — FFrameNumber DiffTime = FMath::Abs(StartTime - Time);
228     Если (DiffTime < MinTime)
230       Записывает в MinTime значение DiffTime
231       Записывает в NextSectionIndex значение StartTimeIt->Value
236 Если (NextSectionIndex == -1)
238   Возвращает nullptr
241 Возвращает Sections[NextSectionIndex]
```

<a id="sym-1469414"></a>

## MovieSceneHelpers::FindPreviousSection

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 244 · function

```
UMovieSceneSection * MovieSceneHelpers::FindPreviousSection(TArrayView<UMovieSceneSection * const> Sections,FFrameNumber Time)
```

AST · строки 244–282

```
246 Объявляет — FFrameNumber MinTime = TNumericLimits<FFrameNumber>::Max();
248 Объявляет — TMap<FFrameNumber, int32> StartTimeMap;
249 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
251   Объявляет — UMovieSceneSection* ShotSection = Sections[SectionIndex];
253   Если (ShotSection && ShotSection->HasStartFrame() && !ShotSection->GetRange().Contains(Time))
255     Вызывает StartTimeMap.Add(ShotSection->GetInclusiveStartFrame(), SectionIndex)
259 Вызывает StartTimeMap.KeySort(TLess<FFrameNumber>())
261 Объявляет — int32 PreviousSectionIndex = -1;
262 Цикл — for (auto StartTimeIt = StartTimeMap.CreateIterator(); StartTimeIt; ++StartTimeIt)
264   Объявляет — FFrameNumber StartTime = StartTimeIt->Key;
265   Если (Time >= StartTime)
267     Объявляет — FFrameNumber DiffTime = FMath::Abs(StartTime - Time);
268     Если (DiffTime < MinTime)
270       Записывает в MinTime значение DiffTime
271       Записывает в PreviousSectionIndex значение StartTimeIt->Value
276 Если (PreviousSectionIndex == -1)
278   Возвращает nullptr
281 Возвращает Sections[PreviousSectionIndex]
```

<a id="sym-1469415"></a>

## MovieSceneHelpers::SortOverlappingSections

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 284 · function

```
bool MovieSceneHelpers::SortOverlappingSections(const UMovieSceneSection * A,const UMovieSceneSection * B)
```

AST · строки 284–289

```
286 Возвращает A->GetRowIndex() == B->GetRowIndex() ? A->GetOverlapPriority() < B->GetOverlapPriority() : A->GetRowIndex() < B->GetRowIndex()
```

<a id="sym-1469416"></a>

## MovieSceneHelpers::SortConsecutiveSections

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 291 · function

```
void MovieSceneHelpers::SortConsecutiveSections(TArray<UMovieSceneSection * > & Sections)
```

AST · строки 291–294

```
293 Вызывает Algo::SortBy(Sections, [](const UMovieSceneSection* A) { return A ? A->GetRange().GetLowerBound() : FFrameNumber(0); }, SortLowerBounds)
```

<a id="sym-1469417"></a>

## MovieSceneHelpers::SortConsecutiveSections::__anon097acc7a0202

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 293 · function

```
MovieSceneHelpers::SortConsecutiveSections::__anon097acc7a0202(const UMovieSceneSection* A)
```

Лямбда AST · строки 293–293

```
293 Захват лямбды — []
293 Возвращает A ? A->GetRange().GetLowerBound() : FFrameNumber(0)
```

<a id="sym-1469418"></a>

## MovieSceneHelpers::FixupConsecutiveSections

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 296 · function

```
bool MovieSceneHelpers::FixupConsecutiveSections(TArray<UMovieSceneSection * > & Sections,UMovieSceneSection & Section,bool bDelete,bool bCleanUp)
```

AST · строки 296–380

```
299 Объявляет — int32 SectionIndex = INDEX_NONE;
301 Объявляет — const TRange<FFrameNumber> SectionRange = Section.GetRange();
303 Если (SectionRange.HasLowerBound() && SectionRange.HasUpperBound() && SectionRange.GetLowerBoundValue() >= SectionRange.GetUpperBoundValue())
305   Возвращает false
308 Если (Sections.Find(&Section, SectionIndex))
310   Объявляет — int32 PrevSectionIndex = SectionIndex - 1;
311   Если ( Sections.IsValidIndex( PrevSectionIndex ) )
314     Объявляет — UMovieSceneSection* PrevSection = Sections[PrevSectionIndex];
316     Вызывает PrevSection->Modify()
318     Если (bDelete)
320       Объявляет — TRangeBound<FFrameNumber> NewEndFrame = SectionRange.GetUpperBound();
322       Если (!PrevSection->HasStartFrame() || NewEndFrame.GetValue() > PrevSection->GetInclusiveStartFrame())
324         Вызывает PrevSection->SetEndFrame(NewEndFrame)
327     Иначе
329       Объявляет — TRangeBound<FFrameNumber> NewEndFrame = TRangeBound<FFrameNumber>::FlipInclusion(SectionRange.GetLowerBound());
331       Если (!PrevSection->HasStartFrame() || NewEndFrame.GetValue() > PrevSection->GetInclusiveStartFrame())
333         Вызывает PrevSection->SetEndFrame(NewEndFrame)
338   Если ( !bDelete )
340     Объявляет — int32 NextSectionIndex = SectionIndex + 1;
341     Если (Sections.IsValidIndex(NextSectionIndex))
344       Объявляет — UMovieSceneSection* NextSection = Sections[NextSectionIndex];
346       Вызывает NextSection->Modify()
348       Объявляет — TRangeBound<FFrameNumber> NewStartFrame = TRangeBound<FFrameNumber>::FlipInclusion(SectionRange.GetUpperBound());
350       Если (!NextSection->HasEndFrame() || NewStartFrame.GetValue() < NextSection->GetExclusiveEndFrame())
352         Вызывает NextSection->SetStartFrame(NewStartFrame)
358 Объявляет — bool bCleanUpDone = false;
359 Если (bCleanUp)
361   Объявляет — const TArray<UMovieSceneSection*> OverlappedSections = Sections.FilterByPredicate([&Section, SectionRange](const UMovieSceneSection* Cur) { if (Cur != &Section) { const TRange<FFrameNumber> CurRange = Cur->GetRange(); return SectionRange.Contains(CurRange); } return false; });
370   Перебор — for (UMovieSceneSection* OverlappedSection : OverlappedSections)
372     Вызывает Sections.Remove(OverlappedSection)
374   Записывает в bCleanUpDone значение (OverlappedSections.Num() > 0)
377 Вызывает SortConsecutiveSections(Sections)
379 Возвращает bCleanUpDone
```

<a id="sym-1469419"></a>

## MovieSceneHelpers::FixupConsecutiveSections::__anon097acc7a0302

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 362 · function

```
MovieSceneHelpers::FixupConsecutiveSections::__anon097acc7a0302(const UMovieSceneSection* Cur)
```

Лямбда AST · строки 362–369

```
361 Захват лямбды — [&Section, SectionRange]
363 Если (Cur != &Section)
365   Объявляет — const TRange<FFrameNumber> CurRange = Cur->GetRange();
366   Возвращает SectionRange.Contains(CurRange)
368 Возвращает false
```

<a id="sym-1469420"></a>

## MovieSceneHelpers::FixupConsecutiveBlendingSections

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 382 · function

```
bool MovieSceneHelpers::FixupConsecutiveBlendingSections(TArray<UMovieSceneSection * > & Sections,UMovieSceneSection & Section,bool bDelete,bool bCleanUp)
```

AST · строки 382–527

```
384 Объявляет — int32 SectionIndex = INDEX_NONE;
386 Объявляет — TRange<FFrameNumber> SectionRange = Section.GetRange();
388 Если (SectionRange.HasLowerBound() && SectionRange.HasUpperBound() && SectionRange.GetLowerBoundValue() >= SectionRange.GetUpperBoundValue())
390   Возвращает false
393 Если (Sections.Find(&Section, SectionIndex))
396   Объявляет — int32 PrevSectionIndex = SectionIndex - 1;
397   Если (Sections.IsValidIndex(PrevSectionIndex))
399     Объявляет — UMovieSceneSection* PrevSection = Sections[PrevSectionIndex];
401     Вызывает PrevSection->Modify()
403     Если (bDelete)
405       Объявляет — TRangeBound<FFrameNumber> NewEndFrame = SectionRange.GetUpperBound();
407       Если (!PrevSection->HasStartFrame() || NewEndFrame.GetValue() > PrevSection->GetInclusiveStartFrame())
410         Вызывает PrevSection->SetEndFrame(NewEndFrame)
413     Иначе
415       Объявляет — const FFrameNumber GapOrOverlap = SectionRange.GetLowerBoundValue() - PrevSection->GetRange().GetUpperBoundValue();
416       Если (GapOrOverlap > 0)
419         Объявляет — TRangeBound<FFrameNumber> NewEndFrame = TRangeBound<FFrameNumber>::Exclusive(SectionRange.GetLowerBoundValue() + Section.Easing.GetEaseInDuration());
421         Если (!PrevSection->HasStartFrame() || NewEndFrame.GetValue() > PrevSection->GetInclusiveStartFrame())
424           Вызывает PrevSection->SetEndFrame(NewEndFrame)
427       Иначе
432         Если (Section.HasEndFrame() && PrevSection->HasEndFrame())
434           Объявляет — const FFrameNumber MaxEaseOutDuration = Section.GetExclusiveEndFrame() - PrevSection->GetExclusiveEndFrame();
435           Записывает в Section.Easing.AutoEaseOutDuration значение FMath::Min(FMath::Max(0, MaxEaseOutDuration.Value), Section.Easing.AutoEaseOutDuration)
436           Записывает в Section.Easing.ManualEaseOutDuration значение FMath::Min(FMath::Max(0, MaxEaseOutDuration.Value), Section.Easing.ManualEaseOutDuration)
438         Если (Section.HasStartFrame() && PrevSection->HasStartFrame())
440           Объявляет — const FFrameNumber MaxPrevSectionEaseInDuration = Section.GetInclusiveStartFrame() - PrevSection->GetInclusiveStartFrame();
441           Записывает в PrevSection->Easing.AutoEaseInDuration значение FMath::Min(FMath::Max(0, MaxPrevSectionEaseInDuration.Value), PrevSection->Easing.AutoEaseInDuration)
442           Записывает в PrevSection->Easing.ManualEaseInDuration значение FMath::Min(FMath::Max(0, MaxPrevSectionEaseInDuration.Value), PrevSection->Easing.ManualEaseInDuration)
447   Иначе
449     Если (!bDelete)
452       Записывает в Section.Easing.AutoEaseInDuration значение 0
457   Если (!bDelete)
459     Объявляет — int32 NextSectionIndex = SectionIndex + 1;
460     Если (Sections.IsValidIndex(NextSectionIndex))
462       Объявляет — UMovieSceneSection* NextSection = Sections[NextSectionIndex];
464       Вызывает NextSection->Modify()
466       Объявляет — const FFrameNumber GapOrOverlap = NextSection->GetRange().GetLowerBoundValue() - SectionRange.GetUpperBoundValue();
467       Если (GapOrOverlap > 0)
470         Объявляет — TRangeBound<FFrameNumber> NewStartFrame = TRangeBound<FFrameNumber>::Inclusive(SectionRange.GetUpperBoundValue() - NextSection->Easing.GetEaseInDuration());
472         Если (!NextSection->HasEndFrame() || NewStartFrame.GetValue() < NextSection->GetExclusiveEndFrame())
475           Вызывает NextSection->SetStartFrame(NewStartFrame)
478       Иначе
483         Если (Section.HasStartFrame() && NextSection->HasStartFrame())
485           Объявляет — const FFrameNumber MaxEaseInDuration = NextSection->GetInclusiveStartFrame() - Section.GetInclusiveStartFrame();
486           Записывает в Section.Easing.AutoEaseInDuration значение FMath::Min(FMath::Max(0, MaxEaseInDuration.Value), Section.Easing.AutoEaseInDuration)
487           Записывает в Section.Easing.ManualEaseInDuration значение FMath::Min(FMath::Max(0, MaxEaseInDuration.Value), Section.Easing.ManualEaseInDuration)
489         Если (Section.HasEndFrame() && NextSection->HasEndFrame())
491           Объявляет — const FFrameNumber MaxNextSectionEaseOutDuration = NextSection->GetExclusiveEndFrame() - Section.GetExclusiveEndFrame();
492           Записывает в NextSection->Easing.AutoEaseOutDuration значение FMath::Min(FMath::Max(0, MaxNextSectionEaseOutDuration.Value), NextSection->Easing.AutoEaseOutDuration)
493           Записывает в NextSection->Easing.ManualEaseOutDuration значение FMath::Min(FMath::Max(0, MaxNextSectionEaseOutDuration.Value), NextSection->Easing.ManualEaseOutDuration)
497     Иначе
500       Записывает в Section.Easing.AutoEaseOutDuration значение 0
505 Объявляет — bool bCleanUpDone = false;
506 Если (bCleanUp)
508   Объявляет — const TArray<UMovieSceneSection*> OverlappedSections = Sections.FilterByPredicate([&Section, SectionRange](const UMovieSceneSection* Cur) { if (Cur != &Section) { const TRange<FFrameNumber> CurRange = Cur->GetRange(); return SectionRange.Contains(CurRange); } return false; });
517   Перебор — for (UMovieSceneSection* OverlappedSection : OverlappedSections)
519     Вызывает Sections.Remove(OverlappedSection)
521   Записывает в bCleanUpDone значение (OverlappedSections.Num() > 0)
524 Вызывает SortConsecutiveSections(Sections)
526 Возвращает bCleanUpDone
```

<a id="sym-1469421"></a>

## MovieSceneHelpers::FixupConsecutiveBlendingSections::__anon097acc7a0402

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 509 · function

```
MovieSceneHelpers::FixupConsecutiveBlendingSections::__anon097acc7a0402(const UMovieSceneSection* Cur)
```

Лямбда AST · строки 509–516

```
508 Захват лямбды — [&Section, SectionRange]
510 Если (Cur != &Section)
512   Объявляет — const TRange<FFrameNumber> CurRange = Cur->GetRange();
513   Возвращает SectionRange.Contains(CurRange)
515 Возвращает false
```

<a id="sym-1469422"></a>

## MovieSceneHelpers::GetDescendantMovieScenes

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 530 · function

```
void MovieSceneHelpers::GetDescendantMovieScenes(UMovieSceneSequence * InSequence,TArray<UMovieScene * > & InMovieScenes)
```

AST · строки 530–552

```
532 Объявляет — UMovieScene* InMovieScene = InSequence->GetMovieScene();
533 Если (InMovieScene == nullptr || InMovieScenes.Contains(InMovieScene))
535   Завершает вызов без значения
538 Вызывает InMovieScenes.Add(InMovieScene)
540 Перебор — for (auto Section : InMovieScene->GetAllSections())
542   Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
543   Если (SubSection != nullptr)
545     Объявляет — UMovieSceneSequence* SubSequence = SubSection->GetSequence();
546     Если (SubSequence != nullptr)
548       Вызывает GetDescendantMovieScenes(SubSequence, InMovieScenes)
```

<a id="sym-1469423"></a>

## MovieSceneHelpers::DisableTrack

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 554 · function

```
void MovieSceneHelpers::DisableTrack(UMovieSceneTrack * Track)
```

AST · строки 554–570

```
556 Вызывает Track->Modify()
559 Если (Track->GetMaxRowIndex() == 0)
561   Вызывает Track->SetEvalDisabled(true)
563 Иначе
565   Цикл — for (int32 RowIndex = 0; RowIndex <= Track->GetMaxRowIndex(); ++RowIndex)
567     Вызывает Track->SetRowEvalDisabled(true, RowIndex)
```

<a id="sym-1469424"></a>

## MovieSceneHelpers::GetDescendantSubSections

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 572 · function

```
void MovieSceneHelpers::GetDescendantSubSections(const UMovieScene * InMovieScene,TArray<UMovieSceneSubSection * > & InSubSections)
```

AST · строки 572–591

```
574 Если (!IsValid(InMovieScene))
576   Завершает вызов без значения
579 Перебор — for (UMovieSceneSection* Section : InMovieScene->GetAllSections())
581   Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
583     Вызывает InSubSections.Add(SubSection)
585     Если (const UMovieSceneSequence* SubSequence = SubSection->GetSequence())
587       Вызывает GetDescendantSubSections(SubSequence->GetMovieScene(), InSubSections)
```

<a id="sym-1469425"></a>

## MovieSceneHelpers::ResolveSceneComponentBoundObject

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 593 · function

```
UObject * MovieSceneHelpers::ResolveSceneComponentBoundObject(UObject * Object)
```

Возвращает результат SceneComponentFromRuntimeObject с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает SceneComponentFromRuntimeObject(Object)
```

<a id="sym-1469426"></a>

## MovieSceneHelpers::SceneComponentFromRuntimeObject

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 598 · function

```
USceneComponent * MovieSceneHelpers::SceneComponentFromRuntimeObject(UObject * Object)
```

AST · строки 598–614

```
600 Объявляет — AActor* Actor = Cast<AActor>(Object);
602 Объявляет — USceneComponent* SceneComponent = nullptr;
603 Если (Actor && Actor->GetRootComponent())
606   Записывает в SceneComponent значение Actor->GetRootComponent()
608 Иначе
611   Записывает в SceneComponent значение Cast<USceneComponent>(Object)
613 Возвращает SceneComponent
```

<a id="sym-1469427"></a>

## MovieSceneHelpers::CameraComponentFromActor

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 616 · function

```
UCameraComponent * MovieSceneHelpers::CameraComponentFromActor(const AActor * InActor)
```

AST · строки 616–637

```
618 Объявляет — TArray<UCameraComponent*> CameraComponents;
619 Вызывает InActor->GetComponents(CameraComponents)
622 Перебор — for (UCameraComponent* CameraComponent : CameraComponents)
624   Если (CameraComponent->IsActive())
626     Возвращает CameraComponent
631 Если (CameraComponents.Num() > 0)
633   Возвращает CameraComponents[0]
636 Возвращает nullptr
```

<a id="sym-1469428"></a>

## MovieSceneHelpers::CameraComponentFromRuntimeObject

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 639 · function

```
UCameraComponent * MovieSceneHelpers::CameraComponentFromRuntimeObject(UObject * RuntimeObject)
```

AST · строки 639–659

```
641 Если (RuntimeObject)
644   Объявляет — UCameraComponent* const CameraComponent = Cast<UCameraComponent>(RuntimeObject);
645   Если (CameraComponent)
647     Возвращает CameraComponent
651   Объявляет — AActor* const Actor = Cast<AActor>(RuntimeObject);
652   Если (Actor)
654     Возвращает CameraComponentFromActor(Actor)
658 Возвращает nullptr
```

<a id="sym-1469429"></a>

## MovieSceneHelpers::GetSoundDuration

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 661 · function

```
float MovieSceneHelpers::GetSoundDuration(USoundBase * Sound)
```

AST · строки 661–675

```
663 Если (Sound)
665   Если (Sound->IsProcedurallyGenerated() || !Sound->IsOneShot())
667     Возвращает INDEFINITELY_LOOPING_DURATION
669   Иначе
671     Возвращает FMath::Max(0.0f, Sound->GetDuration())
674 Возвращает 0.0f
```

<a id="sym-1469430"></a>

## MovieSceneHelpers::CalculateWeightForBlending

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 677 · function

```
float MovieSceneHelpers::CalculateWeightForBlending(UMovieSceneSection * SectionToKey,FFrameNumber Time)
```

AST · строки 677–720

```
679 Объявляет — float Weight = 1.0f;
680 Объявляет — UMovieSceneTrack* Track = SectionToKey->GetTypedOuter<UMovieSceneTrack>();
681 Объявляет — FOptionalMovieSceneBlendType BlendType = SectionToKey->GetBlendType();
682 Если (Track && BlendType.IsValid() && (( BlendType.Get() == EMovieSceneBlendType::Additive) || ( BlendType.Get() == EMovieSceneBlendType::Absolute) || (BlendType.Get() == EMovieSceneBlendType::Override) ))
687   Если ((BlendType.Get() == EMovieSceneBlendType::Additive) || (BlendType.Get() == EMovieSceneBlendType::Override))
689     Объявляет — float TotalWeightValue = SectionToKey->GetTotalWeightValue(Time);
690     Записывает в Weight значение !FMath::IsNearlyZero(TotalWeightValue) ? 1.0f / TotalWeightValue : 0.0f
692   Иначе
695     Объявляет — const TArray<UMovieSceneSection*>& Sections = Track->GetAllSections();
696     Объявляет — TArray<UMovieSceneSection*, TInlineAllocator<4>> OverlappingSections;
697     Перебор — for (UMovieSceneSection* Section : Sections)
699       Если (MovieSceneHelpers::IsSectionKeyable(Section) && Section->GetRange().Contains(Time))
701         Вызывает OverlappingSections.Add(Section)
705     Объявляет — int TotalNumOfAbsoluteSections = 1;
706     Перебор — for (UMovieSceneSection* Section : OverlappingSections)
708       Объявляет — FOptionalMovieSceneBlendType NewBlendType = Section->GetBlendType();
710       Если (Section != SectionToKey && NewBlendType.IsValid() && NewBlendType.Get() == EMovieSceneBlendType::Absolute)
712         Операция — ++TotalNumOfAbsoluteSections
715     Объявляет — float TotalWeightValue = SectionToKey->GetTotalWeightValue(Time);
716     Записывает в Weight значение !FMath::IsNearlyZero(TotalWeightValue) ? float(TotalNumOfAbsoluteSections) / TotalWeightValue : 0.0f
719 Возвращает Weight
```

<a id="sym-1469431"></a>

## SplitBindingLabel

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 722 · function

```
bool SplitBindingLabel(FString & InOutLabel,int32 & OutIdx)
```

AST · строки 722–741

```
725 Объявляет — const TArray<TCHAR, FString::AllocatorType>& LabelCharArray = InOutLabel.GetCharArray();
726 Цикл — for (int32 CharIdx = LabelCharArray.Num() - 1; CharIdx >= 0; CharIdx--)
728   Если (CharIdx == 0 || !FChar::IsDigit(LabelCharArray[CharIdx - 1]))
730     Объявляет — FString Idx = InOutLabel.RightChop(CharIdx);
731     Если (Idx.Len() > 0)
733       Вызывает InOutLabel.LeftInline(CharIdx)
734       Записывает в OutIdx значение FCString::Atoi(*Idx)
735       Возвращает true
737     Выходит из ближайшего цикла или switch — break;
740 Возвращает false
```

<a id="sym-1469432"></a>

## MovieSceneHelpers::MakeUniqueBindingName

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 743 · function

```
FString MovieSceneHelpers::MakeUniqueBindingName(UMovieScene * MovieScene,const FString & InName)
```

AST · строки 743–777

```
745 Объявляет — FString Prefix = InName;
746 Объявляет — FString ModifiedActorLabel = InName;
747 Объявляет — int32 LabelIdx = 0;
749 Объявляет — TArray<FString> Names;
750 Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
752   Вызывает Names.Add(MovieScene->GetSpawnable(Index).GetName())
754 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
756   Вызывает Names.Add(MovieScene->GetPossessable(Index).GetName())
759 Если (Names.Contains(ModifiedActorLabel))
762   Если (!SplitBindingLabel(Prefix, LabelIdx))
765     Записывает в LabelIdx значение 1
769   Цикл с условием — while (Names.Contains(ModifiedActorLabel))
771     Операция — ++LabelIdx
772     Записывает в ModifiedActorLabel значение FString::Printf(TEXT("%s%d"), *Prefix, LabelIdx)
776 Возвращает ModifiedActorLabel
```

<a id="sym-1469433"></a>

## MovieSceneHelpers::MakeUniqueSpawnableName

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 779 · function

```
FString MovieSceneHelpers::MakeUniqueSpawnableName(UMovieScene * MovieScene,const FString & InName)
```

AST · строки 779–809

```
781 Объявляет — FString Prefix = InName;
782 Объявляет — FString ModifiedActorLabel = InName;
783 Объявляет — int32 LabelIdx = 0;
785 Объявляет — TArray<FString> Names;
786 Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
788   Вызывает Names.Add(MovieScene->GetSpawnable(Index).GetName())
791 Если (Names.Contains(ModifiedActorLabel))
794   Если (!SplitBindingLabel(Prefix, LabelIdx))
797     Записывает в LabelIdx значение 1
801   Цикл с условием — while (Names.Contains(ModifiedActorLabel))
803     Операция — ++LabelIdx
804     Записывает в ModifiedActorLabel значение FString::Printf(TEXT("%s%d"), *Prefix, LabelIdx)
808 Возвращает ModifiedActorLabel
```

<a id="sym-1469434"></a>

## MovieSceneHelpers::MakeSpawnableTemplateFromInstance

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 811 · function

```
UObject * MovieSceneHelpers::MakeSpawnableTemplateFromInstance(UObject & InSourceObject,UMovieScene * InMovieScene,FName InName)
```

AST · строки 811–858

```
814 Если (UObject* ExistingObject = StaticFindObjectFast(UObject::StaticClass(), InMovieScene, InName))
816   Если (ExistingObject->GetClass() != InSourceObject.GetClass())
818     Объявляет — const FName ExpiredName = MakeUniqueObjectName(InMovieScene, ExistingObject->GetClass(), "ExpiredSpawnable");
819     Вызывает ExistingObject->Rename(*ExpiredName.ToString(), nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
820     Вызывает ExistingObject->MarkAsGarbage()
824 Объявляет — UObject* NewInstance = NewObject<UObject>(InMovieScene, InSourceObject.GetClass(), InName);
826 Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
827 Записывает в CopyParams.bNotifyObjectReplacement значение false
828 Записывает в CopyParams.bPreserveRootComponent значение false
829 Записывает в CopyParams.bPerformDuplication значение true
830 Вызывает UEngine::CopyPropertiesForUnrelatedObjects(&InSourceObject, NewInstance, CopyParams)
832 Объявляет — AActor* Actor = CastChecked<AActor>(NewInstance);
835 Объявляет — static const FName SequencerActorTag("SequencerActor");
836 Объявляет — static const FName SequencerPreviewActorTag("SequencerPreviewActor");
837 Вызывает Actor->Tags.Remove(SequencerActorTag)
838 Вызывает Actor->Tags.Remove(SequencerPreviewActorTag)
840 Если (Actor->GetAttachParentActor() != nullptr)
844   Вызывает Actor->DetachFromActor(FDetachmentTransformRules(FAttachmentTransformRules(EAttachmentRule::KeepRelative, false), false))
849 Перебор — for (UActorComponent* Component : Actor->GetComponents())
851   Если (Component)
853     Вызывает Component->ClearFlags(RF_Transient)
857 Возвращает NewInstance
```

<a id="sym-1469435"></a>

## MovieSceneHelpers::IsBoundToAnySpawnable

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 861 · function

```
bool MovieSceneHelpers::IsBoundToAnySpawnable(UMovieSceneSequence * Sequence,const FGuid & ObjectId,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 861–882

```
863 Если (Sequence)
865   Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
867     Если (MovieScene->FindSpawnable(ObjectId))
869       Возвращает true
873   Объявляет — const FMovieSceneBindingReferences* Refs = Sequence->GetBindingReferences();
874   Если (Refs)
876     Возвращает Algo::AnyOf(Refs->GetReferences(ObjectId), [&SharedPlaybackState](const FMovieSceneBindingReference& BindingReference) { return BindingReference.CustomBinding && BindingReference.CustomBinding->WillSpawnObject(SharedPlaybackState); })
881 Возвращает false
```

<a id="sym-1469436"></a>

## MovieSceneHelpers::IsBoundToAnySpawnable::__anon097acc7a0502

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 876 · function

```
MovieSceneHelpers::IsBoundToAnySpawnable::__anon097acc7a0502(const FMovieSceneBindingReference& BindingReference)
```

Лямбда AST · строки 876–878

```
876 Захват лямбды — [&SharedPlaybackState]
877 Возвращает BindingReference.CustomBinding && BindingReference.CustomBinding->WillSpawnObject(SharedPlaybackState)
```

<a id="sym-1469437"></a>

## MovieSceneHelpers::IsBoundToSpawnable

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 884 · function

```
bool MovieSceneHelpers::IsBoundToSpawnable(UMovieSceneSequence * Sequence,const FGuid & ObjectId,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

AST · строки 884–906

```
886 Если (Sequence)
888   Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
890     Если (MovieScene->FindSpawnable(ObjectId))
892       Возвращает true
896   Объявляет — const FMovieSceneBindingReferences* Refs = Sequence->GetBindingReferences();
897   Если (Refs)
899     Если (const FMovieSceneBindingReference* Ref = Refs->GetReference(ObjectId, BindingIndex))
901       Возвращает Ref->CustomBinding && Ref->CustomBinding->WillSpawnObject(SharedPlaybackState)
905 Возвращает false
```

<a id="sym-1469438"></a>

## MovieSceneHelpers::TryCreateCustomSpawnableBinding

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 909 · function

```
FGuid MovieSceneHelpers::TryCreateCustomSpawnableBinding(UMovieSceneSequence * Sequence,UObject * CustomBindingObject)
```

AST · строки 909–964

```
911 Объявляет — FGuid NewID;
912 Если (!Sequence)
914   Возвращает NewID
916 Объявляет — FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
917 Если (!BindingReferences)
919   Возвращает NewID
921 Объявляет — static TArray<const TSubclassOf<UMovieSceneCustomBinding>> CachedCustomBindingTypes;
922 Объявляет — static bool CustomBindingTypesCached = false;
923 Если (!CustomBindingTypesCached)
925   Записывает в CustomBindingTypesCached значение true
926   Вызывает MovieSceneHelpers::GetPrioritySortedCustomBindingTypes(CachedCustomBindingTypes)
929 Объявляет — UMovieSceneCustomBinding* NewCustomBinding = nullptr;
931 Перебор — for (const TSubclassOf<UMovieSceneCustomBinding>& CustomBindingType : CachedCustomBindingTypes)
934   Если ((CustomBindingType->IsChildOf<UMovieSceneSpawnableBindingBase>()))
936     Если (UMovieSceneCustomBinding* CustomBindingCDO = CustomBindingType ? CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>() : nullptr)
938       Если (CustomBindingObject && CustomBindingCDO->SupportsBindingCreationFromObject(CustomBindingObject))
941         Записывает в NewCustomBinding значение CustomBindingCDO->CreateNewCustomBinding(CustomBindingObject, *Sequence->GetMovieScene())
942         Если (NewCustomBinding)
944           Выходит из ближайшего цикла или switch — break;
951 Если (NewCustomBinding)
953   Объявляет — FString DesiredBindingName = NewCustomBinding->GetDesiredBindingName();
954   Объявляет — FString CurrentName = DesiredBindingName.IsEmpty() ? FName::NameToDisplayString(CustomBindingObject->GetName(), false) : DesiredBindingName;
955   Записывает в CurrentName значение MovieSceneHelpers::MakeUniqueBindingName(Sequence->GetMovieScene(), CurrentName)
957   Записывает в NewID значение Sequence->GetMovieScene()->AddPossessable(CurrentName, NewCustomBinding->GetBoundObjectClass())
960   Вызывает Sequence->GetBindingReferences()->AddOrReplaceBinding(NewID, NewCustomBinding, 0)
963 Возвращает NewID
```

<a id="sym-1469439"></a>

## MovieSceneHelpers::GetSingleBoundObject

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 966 · function

```
UObject * MovieSceneHelpers::GetSingleBoundObject(UMovieSceneSequence * Sequence,const FGuid & ObjectId,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

AST · строки 966–980

```
968 Если (FMovieSceneEvaluationState* EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
970   Объявляет — FMovieSceneSequenceIDRef SequenceID = EvaluationState->FindSequenceId(Sequence);
971   Перебор — for (UObject* BoundObject : GetBoundObjects(SequenceID, ObjectId, SharedPlaybackState, BindingIndex))
973     Если (BoundObject)
975       Возвращает BoundObject
979 Возвращает nullptr
```

<a id="sym-1469440"></a>

## MovieSceneHelpers::GetBoundObjects

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 982 · function

```
TArray<UObject * > MovieSceneHelpers::GetBoundObjects(const FMovieSceneSequenceID & SequenceID,const FGuid & ObjectId,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

AST · строки 982–1036

```
984 Объявляет — TArray<UObject*> BoundObjects;
985 Если (FMovieSceneEvaluationState* EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
987   Объявляет — UMovieSceneSequence* Sequence = EvaluationState->FindSequence(SequenceID);
988   Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
990   Если (MovieScene)
992     Если (MovieScene->FindSpawnable(ObjectId))
994       Перебор — for (TWeakObjectPtr<> BoundObject : EvaluationState->FindBoundObjects(FMovieSceneEvaluationOperand(SequenceID, ObjectId), SharedPlaybackState))
996         Если (BoundObject.Get())
998           Вызывает BoundObjects.Add(BoundObject.Get())
1002     Иначе
1002       Если (const FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectId))
1004         Объявляет — const FMovieSceneBindingReferences* Refs = Sequence->GetBindingReferences();
1005         Если (Refs)
1007           Объявляет — UObject* ResolutionContext = MovieSceneHelpers::GetResolutionContext(Sequence, ObjectId, SequenceID, SharedPlaybackState);
1009           Если (Possessable->GetParent().IsValid() && Sequence->AreParentContextsSignificant())
1011             Объявляет — TArrayView<TWeakObjectPtr<>> ParentBoundObjects = EvaluationState->FindBoundObjects(FMovieSceneEvaluationOperand(SequenceID, Possessable->GetParent()), SharedPlaybackState);
1012             Перебор — for (TWeakObjectPtr<> Parent : ParentBoundObjects)
1014               Записывает в ResolutionContext значение Parent.Get()
1015               Если (!ResolutionContext)
1017                 Переходит к следующей итерации — continue;
1022           Объявляет — TArray<UObject*, TInlineAllocator<1>> SingleBoundObjects;
1023           Объявляет — UE::UniversalObjectLocator::FResolveParams LocatorResolveParams(ResolutionContext);
1024           Объявляет — FMovieSceneBindingResolveParams BindingResolveParams{ Sequence, ObjectId, SequenceID, ResolutionContext };
1025           Вызывает Refs->ResolveSingleBinding(BindingResolveParams, BindingIndex, LocatorResolveParams, SharedPlaybackState, SingleBoundObjects)
1027           Перебор — for (UObject* BoundObject : SingleBoundObjects)
1029             Вызывает BoundObjects.Add(BoundObject)
1035 Возвращает BoundObjects
```

<a id="sym-1469441"></a>

## MovieSceneHelpers::GetObjectTemplate

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1038 · function

```
UObject * MovieSceneHelpers::GetObjectTemplate(UMovieSceneSequence * Sequence,const FGuid & ObjectId,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

AST · строки 1038–1063

```
1040 Если (Sequence)
1042   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1043   Если (!MovieScene)
1045     Возвращает nullptr
1047   Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(ObjectId))
1049     Возвращает Spawnable->GetObjectTemplate()
1051   Иначе
1051     Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
1053       Если (UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(ObjectId, BindingIndex))
1055         Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(SharedPlaybackState))
1057           Возвращает SpawnableBinding->GetObjectTemplate()
1062 Возвращает nullptr
```

<a id="sym-1469442"></a>

## MovieSceneHelpers::SetObjectTemplate

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1065 · function

```
bool MovieSceneHelpers::SetObjectTemplate(UMovieSceneSequence * Sequence,const FGuid & ObjectId,UObject * InSourceObject,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

AST · строки 1065–1092

```
1067 Если (Sequence)
1069   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1070   Если (!MovieScene)
1072     Возвращает false
1074   Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(ObjectId))
1076     Вызывает Spawnable->SetObjectTemplate(InSourceObject)
1077     Возвращает true
1079   Иначе
1079     Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
1081       Если (UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(ObjectId, BindingIndex))
1083         Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(SharedPlaybackState))
1085           Вызывает SpawnableBinding->SetObjectTemplate(InSourceObject)
1086           Возвращает true
1091 Возвращает false
```

<a id="sym-1469443"></a>

## MovieSceneHelpers::SupportsObjectTemplate

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1094 · function

```
bool MovieSceneHelpers::SupportsObjectTemplate(UMovieSceneSequence * Sequence,const FGuid & ObjectId,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

AST · строки 1094–1122

```
1096 Если (Sequence)
1098   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1099   Если (!MovieScene)
1101     Возвращает false
1103   Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(ObjectId))
1105     Возвращает true
1107   Иначе
1107     Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
1109       Если (const UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(ObjectId, BindingIndex))
1111         Если (const UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(SharedPlaybackState))
1113           Если (SpawnableBinding && SpawnableBinding->SupportsObjectTemplates())
1115             Возвращает true
1121 Возвращает false
```

<a id="sym-1469444"></a>

## MovieSceneHelpers::CopyObjectTemplate

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1124 · function

```
bool MovieSceneHelpers::CopyObjectTemplate(UMovieSceneSequence * Sequence,const FGuid & ObjectId,UObject * InSourceObject,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

AST · строки 1124–1151

```
1126 Если (Sequence && InSourceObject)
1128   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1129   Если (!MovieScene)
1131     Возвращает false
1133   Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(ObjectId))
1135     Вызывает Spawnable->CopyObjectTemplate(*InSourceObject, *Sequence)
1136     Возвращает true
1138   Иначе
1138     Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
1140       Если (UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(ObjectId, BindingIndex))
1142         Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(SharedPlaybackState))
1144           Вызывает SpawnableBinding->CopyObjectTemplate(InSourceObject, *Sequence)
1145           Возвращает true
1150 Возвращает false
```

<a id="sym-1469445"></a>

## MovieSceneHelpers::GetBoundObjectClass

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1155 · function

```
const UClass * MovieSceneHelpers::GetBoundObjectClass(UMovieSceneSequence * Sequence,const FGuid & ObjectId,int32 BindingIndex)
```

AST · строки 1155–1185

```
1157 Если (Sequence)
1159   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1160   Если (!MovieScene)
1162     Возвращает nullptr
1164   Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(ObjectId))
1166     Если (UObject* ObjectTemplate = Spawnable->GetObjectTemplate())
1168       Возвращает ObjectTemplate->GetClass()
1171   Иначе
1171     Если (FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
1173       Если (UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(ObjectId, BindingIndex))
1175         Возвращает CustomBinding->GetBoundObjectClass()
1179   Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectId))
1181     Возвращает Possessable->GetPossessedObjectClass()
1184 Возвращает nullptr
```

<a id="sym-1469446"></a>

## MovieSceneHelpers::ResetSectionOrder

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1189 · function

```
bool MovieSceneHelpers::ResetSectionOrder(UMovieSceneTrack * Track,const TArray<UMovieSceneSection * > & NewSections)
```

AST · строки 1189–1228

```
1191 Если (Track)
1193   Объявляет — const TArray<UMovieSceneSection*>& OldSections = Track->GetAllSections();
1195   Если (NewSections.Num() != OldSections.Num())
1197     Возвращает false
1200   Перебор — for (UMovieSceneSection* NewSection : NewSections)
1202     Если (NewSection == nullptr || NewSection->GetTypedOuter<UMovieSceneTrack>() != Track)
1204       Возвращает false
1208   Объявляет — TSet<UMovieSceneSection*> NewSet(NewSections);
1209   Объявляет — TSet<UMovieSceneSection*> OldSet(OldSections);
1211   Если (NewSet.Num() == OldSet.Num() && NewSet.Includes(OldSet))
1214     Объявляет — int32 NumSections = OldSections.Num();
1215     Цикл — for (int32 Index = NumSections - 1; Index >= 0; --Index)
1217       Вызывает Track->RemoveSectionAt(UMovieSceneTrack::FSectionIndexParameter(Index))
1220     Перебор — for (UMovieSceneSection* Section : NewSections)
1222       Вызывает Track->AddSection(UMovieSceneTrack::FSectionParameter(*Section))
1224     Возвращает true
1227 Возвращает false
```

<a id="sym-1469447"></a>

## MovieSceneHelpers::GetPrioritySortedCustomBindingTypes

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1230 · function

```
void MovieSceneHelpers::GetPrioritySortedCustomBindingTypes(TArray<const TSubclassOf<UMovieSceneCustomBinding>> & OutCustomBindingTypes)
```

AST · строки 1230–1253

```
1232 Вызывает OutCustomBindingTypes.Empty()
1233 Цикл — for (TObjectIterator<UClass> It; It; ++It)
1235   Если (It->IsChildOf(UMovieSceneCustomBinding::StaticClass()) && !It->HasAnyClassFlags(CLASS_Abstract))
1237     Ветка препроцессора — #if WITH_EDITOR
1238       Если (!UMovieScene::IsCustomBindingClassAllowed(*It))
1240         Переходит к следующей итерации — continue;
1244     Если (It->GetName().StartsWith(TEXT("SKEL_")) || It->GetName().StartsWith(TEXT("REINST_")))
1246       Переходит к следующей итерации — continue;
1248     Вызывает OutCustomBindingTypes.Add(*It)
1251 Вызывает OutCustomBindingTypes.Sort([](const TSubclassOf<UMovieSceneCustomBinding>& A, const TSubclassOf<UMovieSceneCustomBinding>& B) { return A && B && A->GetDefaultObject<UMovieSceneCustomBinding>()->GetCustomBindingPriority() > B->GetDefaultObject<UMovieSceneCustomBinding>()->GetCustomBindingPriority(); })
```

<a id="sym-1469448"></a>

## MovieSceneHelpers::GetPrioritySortedCustomBindingTypes::__anon097acc7a0602

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1251 · function

```
MovieSceneHelpers::GetPrioritySortedCustomBindingTypes::__anon097acc7a0602(const TSubclassOf<UMovieSceneCustomBinding>& A, const TSubclassOf<UMovieSceneCustomBinding>& B)
```

Лямбда AST · строки 1251–1252

```
1251 Захват лямбды — []
1252 Возвращает A && B && A->GetDefaultObject<UMovieSceneCustomBinding>()->GetCustomBindingPriority() > B->GetDefaultObject<UMovieSceneCustomBinding>()->GetCustomBindingPriority()
```

<a id="sym-1469449"></a>

## MovieSceneHelpers::CreateTransientSharedPlaybackState

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1256 · function

```
TSharedRef<UE::MovieScene::FSharedPlaybackState> MovieSceneHelpers::CreateTransientSharedPlaybackState(UObject * WorldContext,UMovieSceneSequence * Sequence)
```

AST · строки 1256–1270

```
1258 Вызывает verify(WorldContext && Sequence)
1260 Объявляет — using namespace UE::MovieScene;
1261 Объявляет — FSharedPlaybackStateCreateParams CreateParams;
1262 Записывает в CreateParams.PlaybackContext значение WorldContext
1263 Объявляет — TSharedRef<FSharedPlaybackState> TransientPlaybackState = MakeShared<FSharedPlaybackState>(*Sequence, CreateParams);
1265 Объявляет — TSharedRef<FMovieSceneEvaluationState> State = MakeShared<FMovieSceneEvaluationState>();
1266 Вызывает TransientPlaybackState->AddCapabilityShared(State)
1267 Вызывает State->AssignSequence(MovieSceneSequenceID::Root, *Sequence, TransientPlaybackState)
1269 Возвращает TransientPlaybackState
```

<a id="sym-1469450"></a>

## MovieSceneHelpers::GetResolutionContext

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1272 · function

```
UObject * MovieSceneHelpers::GetResolutionContext(UMovieSceneSequence * Sequence,const FGuid & ObjectId,const FMovieSceneSequenceID & SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 1272–1298

```
1274 Если (!Sequence)
1276   Возвращает nullptr
1278 Объявляет — UObject* ResolutionContext = SharedPlaybackState->GetPlaybackContext();
1279 Если (FMovieScenePossessable* Possessable = Sequence->GetMovieScene()->FindPossessable(ObjectId))
1281   Если (Possessable->GetParent().IsValid() && Sequence->AreParentContextsSignificant())
1283     Если (FMovieSceneEvaluationState* EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
1285       Объявляет — TArrayView<TWeakObjectPtr<>> ParentBoundObjects = EvaluationState->FindBoundObjects(Possessable->GetParent(), SequenceID, SharedPlaybackState);
1286       Перебор — for (TWeakObjectPtr<> Parent : ParentBoundObjects)
1288         Записывает в ResolutionContext значение Parent.Get()
1289         Если (!ResolutionContext)
1291           Переходит к следующей итерации — continue;
1297 Возвращает ResolutionContext
```

<a id="sym-1469451"></a>

## MovieSceneHelpers::GetSequenceCondition

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1300 · function

```
const UMovieSceneCondition * MovieSceneHelpers::GetSequenceCondition(const UMovieSceneTrack * Track,const UMovieSceneSection * Section,bool bFromCompilation)
```

AST · строки 1300–1357

```
1302 Объявляет — TArray<UMovieSceneCondition*, TInlineAllocator<1>> Conditions;
1304 Если (Track)
1307   Если (Track->ConditionContainer.Condition)
1309     Вызывает Conditions.Add(Track->ConditionContainer.Condition)
1313   Если (Section)
1315     Если (const FMovieSceneTrackRowMetadata* TrackRowMetadata = Track->FindTrackRowMetadata(Section->GetRowIndex()))
1317       Если (TrackRowMetadata->ConditionContainer.Condition)
1319         Вызывает Conditions.Add(TrackRowMetadata->ConditionContainer.Condition)
1326 Если (Section && Section->ConditionContainer.Condition)
1328   Вызывает Conditions.Add(Section->ConditionContainer.Condition)
1331 Если (Conditions.IsEmpty())
1333   Возвращает nullptr
1335 Иначе
1335   Если (Conditions.Num() == 1)
1337     Возвращает Conditions[0]
1339   Иначе
1343     Объявляет — UMovieScene* MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : Track ? Track->GetTypedOuter<UMovieScene>() : nullptr;
1344     Вызывает check(MovieScene)
1345     Объявляет — UMovieSceneGroupCondition* GroupCondition = NewObject<UMovieSceneGroupCondition>(MovieScene);
1346     Перебор — for (UMovieSceneCondition* Condition : Conditions)
1348       Объявляет — FMovieSceneConditionContainer& ConditionContainer = GroupCondition->SubConditions.AddDefaulted_GetRef();
1349       Записывает в ConditionContainer.Condition значение Condition
1351     Если (bFromCompilation)
1353       Вызывает MovieScene->AddGeneratedCondition(GroupCondition)
1355     Возвращает GroupCondition
```

<a id="sym-1469452"></a>

## MovieSceneHelpers::EvaluateSequenceCondition

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1360 · function

```
bool MovieSceneHelpers::EvaluateSequenceCondition(const FGuid & BindingID,const FMovieSceneSequenceID & SequenceID,const UMovieSceneCondition * Condition,UObject * ConditionOwnerObject,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 1360–1370

```
1362 Объявляет — using namespace UE::MovieScene;
1363 Если (!Condition)
1365   Возвращает true
1368 Объявляет — const FSequenceInstance& SequenceInstance = SharedPlaybackState->GetLinker()->GetInstanceRegistry()->GetInstance(SharedPlaybackState->GetRootInstanceHandle());
1369 Возвращает SequenceInstance.EvaluateCondition(BindingID, SequenceID, Condition, ConditionOwnerObject)
```

<a id="sym-1469453"></a>

## MovieSceneHelpers::FMovieSceneScopedPackageDirtyGuard::FMovieSceneScopedPackageDirtyGuard

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1372 · function

```
MovieSceneHelpers::FMovieSceneScopedPackageDirtyGuard::FMovieSceneScopedPackageDirtyGuard(USceneComponent * InComponent)
```

Границы Ctags · строки 1372–1379

```
1374 Записывает в Component значение InComponent
1375 Если (Component && Component->GetPackage())
1377   Записывает в bPackageWasDirty значение Component->GetPackage()->IsDirty()
```

<a id="sym-1469454"></a>

## MovieSceneHelpers::FMovieSceneScopedPackageDirtyGuard::~FMovieSceneScopedPackageDirtyGuard

Source/Runtime/MovieScene/Private/MovieSceneCommonHelpers.cpp, строка 1381 · function

```
MovieSceneHelpers::FMovieSceneScopedPackageDirtyGuard::~FMovieSceneScopedPackageDirtyGuard()
```

Границы Ctags · строки 1381–1387

```
1383 Если (Component && Component->GetPackage())
1385   Вызывает Component->GetPackage()->SetDirtyFlag(bPackageWasDirty)
```

<a id="sym-1469455"></a>

## UBuiltInDynamicBindingResolverLibrary::ResolveToPlayerPawn

Source/Runtime/MovieScene/Private/MovieSceneDynamicBinding.cpp, строка 18 · function

```
FMovieSceneDynamicBindingResolveResult UBuiltInDynamicBindingResolverLibrary::ResolveToPlayerPawn(UObject * WorldContextObject,int32 PlayerControllerIndex)
```

AST · строки 18–43

```
20 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
22   Объявляет — const int32 NumPlayerControllers = World->GetNumPlayerControllers();
23   Если (ensure(PlayerControllerIndex < NumPlayerControllers))
25     Объявляет — FConstPlayerControllerIterator It = World->GetPlayerControllerIterator();
26     Цикл — for (int32 Index = 0; Index < PlayerControllerIndex; ++Index)
28       Операция — ++It
30     Если (APlayerController* PlayerController = It->Get())
32       Объявляет — APawn* Pawn = PlayerController->GetPawn();
33       Объявляет — FMovieSceneDynamicBindingResolveResult Result;
34       Вызывает Result.Objects.Add(Pawn)
35       Записывает в Result.Object значение Pawn
36       Записывает в Result.bIsPossessedObject значение true
37       Возвращает Result
42 Возвращает FMovieSceneDynamicBindingResolveResult()
```

<a id="sym-1469456"></a>

## FMovieSceneDynamicBindingInvoker::ResolveDynamicBinding

Source/Runtime/MovieScene/Private/MovieSceneDynamicBindingInvoker.cpp, строка 17 · function

```
FMovieSceneDynamicBindingResolveResult FMovieSceneDynamicBindingInvoker::ResolveDynamicBinding(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,UMovieSceneSequence * Sequence,const FMovieSceneSequenceID & SequenceID,const FGuid & InGuid,const FMovieSceneDynamicBinding & DynamicBinding)
```

AST · строки 17–89

```
19 Объявляет — using namespace UE::MovieScene;
21 Если (!ensure(Sequence))
24   Возвращает FMovieSceneDynamicBindingResolveResult()
27 Объявляет — UFunction* DynamicBindingFunc = DynamicBinding.Function.Get();
28 Если (!DynamicBindingFunc)
31   Возвращает FMovieSceneDynamicBindingResolveResult()
36 Объявляет — FSequenceDirectorPlaybackCapability* DirectorCapability = SharedPlaybackState->FindCapability<FSequenceDirectorPlaybackCapability>();
37 Если (!DirectorCapability)
39   Объявляет — TSharedRef<FSharedPlaybackState> MutableState = ConstCastSharedRef<FSharedPlaybackState>(SharedPlaybackState);
40   Записывает в DirectorCapability значение &MutableState->AddCapability<FSequenceDirectorPlaybackCapability>()
43 Объявляет — UObject* DirectorInstance = DirectorCapability->GetOrCreateDirectorInstance(SharedPlaybackState, SequenceID);
44 Если (!DirectorInstance)
46   Ветка препроцессора — #if !NO_LOGGING
47     Вызывает UE_LOGF(LogMovieScene, Warning, "%ls: Failed to resolve dynamic binding '%ls' because no director instance was available.", *Sequence->GetName(), *DynamicBindingFunc->GetName())
52   Возвращает FMovieSceneDynamicBindingResolveResult()
55 Если (!DynamicBindingFunc->IsIn(DirectorInstance->GetClass()))
57   Вызывает UE_LOGF(LogMovieScene, Warning, "%ls: Failed to resolve dynamic binding '%ls' because the function is not contained within the director instance.", *Sequence->GetName(), *DynamicBindingFunc->GetName())
61   Возвращает FMovieSceneDynamicBindingResolveResult()
64 Ветка препроцессора — #if WITH_EDITOR
65   Объявляет — const static FName NAME_CallInEditor("CallInEditor");
67   Объявляет — UWorld* World = DirectorInstance->GetWorld();
68   Объявляет — const bool bIsGameWorld = World && World->IsGameWorld();
70   Если (!bIsGameWorld && !DynamicBindingFunc->HasMetaData(NAME_CallInEditor))
72     Вызывает UE_LOGF(LogMovieScene, Verbose, "%ls: Refusing to resolve dynamic binding '%ls' in editor world because function '%ls' has 'Call in Editor' set to false.", *Sequence->GetName(), *LexToString(InGuid), *DynamicBindingFunc->GetName())
76     Возвращает FMovieSceneDynamicBindingResolveResult()
80 Вызывает UE_LOGF(LogMovieScene, VeryVerbose, "%ls: Resolving dynamic binding '%ls' with function '%ls'.", *Sequence->GetName(), *LexToString(InGuid), *DynamicBindingFunc->GetName())
84 Объявляет — FMovieSceneDynamicBindingResolveParams ResolveParams;
85 Записывает в ResolveParams.ObjectBindingID значение InGuid
86 Записывает в ResolveParams.Sequence значение Sequence
87 Записывает в ResolveParams.RootSequence значение SharedPlaybackState->GetRootSequence()
88 Возвращает InvokeDynamicBinding(DirectorInstance, DynamicBinding, ResolveParams)
```

<a id="sym-1469457"></a>

## FMovieSceneDynamicBindingInvoker::InvokeDynamicBinding

Source/Runtime/MovieScene/Private/MovieSceneDynamicBindingInvoker.cpp, строка 91 · function

```
FMovieSceneDynamicBindingResolveResult FMovieSceneDynamicBindingInvoker::InvokeDynamicBinding(UObject * DirectorInstance,const FMovieSceneDynamicBinding & DynamicBinding,const FMovieSceneDynamicBindingResolveParams & ResolveParams)
```

AST с фрагментами · строки 91–162

```
93 Объявляет — FMovieSceneDynamicBindingResolveResult Result;
96 Объявляет — UFunction* DynamicBindingFunc = DynamicBinding.Function.Get();
97 Если (!ensure(DynamicBindingFunc))
99   Возвращает Result
103 Объявляет — uint8* Parameters = (uint8*)FMemory_Alloca(DynamicBindingFunc->ParmsSize + DynamicBindingFunc->MinAlignment);
104 Записывает в Parameters значение Align(Parameters, DynamicBindingFunc->MinAlignment)
107 Вызывает FMemory::Memzero(Parameters, DynamicBindingFunc->ParmsSize)
109 Объявляет — FStructProperty* ReturnProp = nullptr;
110 Цикл — for (TFieldIterator<FProperty> It(DynamicBindingFunc); It; ++It)
112   Объявляет — FProperty* LocalProp = *It;
113   Вызывает checkSlow(LocalProp)
114   Если (!LocalProp->HasAnyPropertyFlags(CPF_ZeroConstructor) && LocalProp->HasAllPropertyFlags(CPF_Parm))
116     Вызывает LocalProp->InitializeValue_InContainer(Parameters)
119   Если (LocalProp->HasAnyPropertyFlags(CPF_ReturnParm))
121     Вызывает ensureMsgf(ReturnProp == nullptr, TEXT("Found more than one return parameter in dynamic binding resolver function!"))
123     Записывает в ReturnProp значение CastFieldChecked<FStructProperty>(LocalProp)
128 Если (FProperty* ResolveParamsProp = DynamicBinding.ResolveParamsProperty.Get())
130   Вызывает ResolveParamsProp->SetValue_InContainer(Parameters, &ResolveParams)
133 Ветка препроцессора — #if WITH_EDITOR
136   Если (ReturnProp != nullptr && ReturnProp->Struct == FMovieSceneDynamicBindingResolveResult::StaticStruct())
138     Если (ensureMsgf(ReturnProp != nullptr && ReturnProp->Struct == FMovieSceneDynamicBindingResolveResult::StaticStruct(), TEXT("The dynamic binding resolver function has no return value of type FMovieSceneDynamicBindingResolveResult")))
139       Операция — 
143 Вызывает DirectorInstance->ProcessEvent(DynamicBindingFunc, Parameters)
146 Вызывает ReturnProp->GetValue_InContainer(Parameters, static_cast<void*>(&Result))
150 Цикл — for (TFieldIterator<FProperty> It(DynamicBindingFunc); It; ++It)
152   Объявляет — FProperty* LocalProp = *It;
153   Вызывает checkSlow(LocalProp)
155   Если (LocalProp->HasAllPropertyFlags(CPF_Parm))
157     Вызывает It->DestroyValue_InContainer(Parameters)
161 Возвращает Result
```

<a id="sym-1469458"></a>

## GetMovieSceneFoldersRecursive

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 10 · function

```
void GetMovieSceneFoldersRecursive(TArrayView<UMovieSceneFolder * const> InFoldersToRecurse,TArray<UMovieSceneFolder * > & OutFolders)
```

AST · строки 10–20

```
12 Перебор — for (UMovieSceneFolder* Folder : InFoldersToRecurse)
14   Если (Folder)
16     Вызывает OutFolders.Add(Folder)
17     Вызывает GetMovieSceneFoldersRecursive(Folder->GetChildFolders(), OutFolders)
```

<a id="sym-1469459"></a>

## UMovieSceneFolder::UMovieSceneFolder

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 22 · function

```
UMovieSceneFolder::UMovieSceneFolder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–29

```
23 Инициализирует — : Super( ObjectInitializer ) #if WITH_EDITORONLY_DATA , FolderColor(FColor::White) , SortingOrder(-1)
28 Пустое тело функции.
```

<a id="sym-1469460"></a>

## UMovieSceneFolder::GetFolderName

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 31 · function

```
FName UMovieSceneFolder::GetFolderName() const
```

AST · строки 31–34

```
33 Возвращает FolderName
```

<a id="sym-1469461"></a>

## UMovieSceneFolder::SetFolderName

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 37 · function

```
void UMovieSceneFolder::SetFolderName(FName InFolderName)
```

AST · строки 37–42

```
39 Вызывает Modify()
41 Записывает в FolderName значение InFolderName
```

<a id="sym-1469462"></a>

## UMovieSceneFolder::GetChildFolders

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 45 · function

```
TArrayView<UMovieSceneFolder * const> UMovieSceneFolder::GetChildFolders() const
```

AST · строки 45–48

```
47 Возвращает ChildFolders
```

<a id="sym-1469463"></a>

## UMovieSceneFolder::AddChildFolder

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 51 · function

```
void UMovieSceneFolder::AddChildFolder(UMovieSceneFolder * InChildFolder)
```

AST · строки 51–80

```
53 Вызывает Modify()
55 Ветка препроцессора — #if WITH_EDITORONLY_DATA
57   Объявляет — UMovieScene* OwningScene = GetTypedOuter<UMovieScene>();
58   Если (OwningScene)
60     Объявляет — TArray<UMovieSceneFolder*> AllFolders;
61     Вызывает GetMovieSceneFoldersRecursive(OwningScene->GetRootFolders(), AllFolders)
63     Перебор — for (UMovieSceneFolder* MovieSceneFolder : AllFolders)
65       Вызывает MovieSceneFolder->RemoveChildFolder(InChildFolder)
68     Если (OwningScene->GetRootFolders().Contains(InChildFolder))
70       Вызывает OwningScene->Modify()
71       Вызывает OwningScene->RemoveRootFolder(InChildFolder)
77 Вызывает ChildFolders.Add( InChildFolder )
79 Вызывает EventHandlers.Trigger(&UE::MovieScene::IFolderEventHandler::OnChildFolderAdded, InChildFolder)
```

<a id="sym-1469464"></a>

## UMovieSceneFolder::RemoveChildFolder

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 83 · function

```
void UMovieSceneFolder::RemoveChildFolder(UMovieSceneFolder * InChildFolder)
```

AST · строки 83–90

```
85 Вызывает Modify()
87 Вызывает ChildFolders.Remove(InChildFolder)
89 Вызывает EventHandlers.Trigger(&UE::MovieScene::IFolderEventHandler::OnChildFolderRemoved, InChildFolder)
```

<a id="sym-1469465"></a>

## UMovieSceneFolder::GetChildTracks

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 93 · function

```
const TArray<UMovieSceneTrack * > & UMovieSceneFolder::GetChildTracks() const
```

Границы Ctags · строки 93–96

```
95 Возвращает ChildTracks
```

<a id="sym-1469466"></a>

## UMovieSceneFolder::AddChildTrack

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 99 · function

```
void UMovieSceneFolder::AddChildTrack(UMovieSceneTrack * InTrack)
```

AST · строки 99–121

```
101 Вызывает Modify()
103 Ветка препроцессора — #if WITH_EDITORONLY_DATA
105   Объявляет — UMovieScene* OwningScene = GetTypedOuter<UMovieScene>();
106   Если (OwningScene)
108     Объявляет — TArray<UMovieSceneFolder*> AllFolders;
109     Вызывает GetMovieSceneFoldersRecursive(OwningScene->GetRootFolders(), AllFolders)
111     Перебор — for (UMovieSceneFolder* MovieSceneFolder : AllFolders)
113       Вызывает MovieSceneFolder->RemoveChildTrack(InTrack)
118 Вызывает ChildTracks.Add( InTrack )
120 Вызывает EventHandlers.Trigger(&UE::MovieScene::IFolderEventHandler::OnTrackAdded, InTrack)
```

<a id="sym-1469467"></a>

## UMovieSceneFolder::RemoveChildTrack

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 124 · function

```
void UMovieSceneFolder::RemoveChildTrack(UMovieSceneTrack * InTrack)
```

AST · строки 124–132

```
126 Вызывает Modify()
128 Если (ChildTracks.Remove( InTrack ) > 0)
130   Вызывает EventHandlers.Trigger(&UE::MovieScene::IFolderEventHandler::OnTrackRemoved, InTrack)
```

<a id="sym-1469468"></a>

## UMovieSceneFolder::ClearChildTracks

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 135 · function

```
void UMovieSceneFolder::ClearChildTracks()
```

AST · строки 135–140

```
137 Вызывает Modify()
139 Вызывает ChildTracks.Empty()
```

<a id="sym-1469469"></a>

## UMovieSceneFolder::GetChildObjectBindings

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 143 · function

```
const TArray<FGuid> & UMovieSceneFolder::GetChildObjectBindings() const
```

Границы Ctags · строки 143–146

```
145 Возвращает ChildObjectBindings
```

<a id="sym-1469470"></a>

## UMovieSceneFolder::AddChildObjectBinding

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 149 · function

```
void UMovieSceneFolder::AddChildObjectBinding(const FGuid & InObjectBinding)
```

AST · строки 149–171

```
151 Вызывает Modify()
153 Ветка препроцессора — #if WITH_EDITORONLY_DATA
155   Объявляет — UMovieScene* OwningScene = GetTypedOuter<UMovieScene>();
156   Если (OwningScene)
158     Объявляет — TArray<UMovieSceneFolder*> AllFolders;
159     Вызывает GetMovieSceneFoldersRecursive(OwningScene->GetRootFolders(), AllFolders)
161     Перебор — for (UMovieSceneFolder* MovieSceneFolder : AllFolders)
163       Вызывает MovieSceneFolder->RemoveChildObjectBinding(InObjectBinding)
168 Вызывает ChildObjectBindings.Add( InObjectBinding )
170 Вызывает EventHandlers.Trigger(&UE::MovieScene::IFolderEventHandler::OnObjectBindingAdded, InObjectBinding)
```

<a id="sym-1469471"></a>

## UMovieSceneFolder::RemoveChildObjectBinding

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 174 · function

```
void UMovieSceneFolder::RemoveChildObjectBinding(const FGuid & InObjectBinding)
```

AST · строки 174–182

```
176 Вызывает Modify()
178 Если (ChildObjectBindings.Remove( InObjectBinding ) > 0)
180   Вызывает EventHandlers.Trigger(&UE::MovieScene::IFolderEventHandler::OnObjectBindingRemoved, InObjectBinding)
```

<a id="sym-1469472"></a>

## UMovieSceneFolder::ClearChildObjectBindings

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 184 · function

```
void UMovieSceneFolder::ClearChildObjectBindings()
```

AST · строки 184–189

```
186 Вызывает Modify()
188 Вызывает ChildObjectBindings.Empty()
```

<a id="sym-1469473"></a>

## UMovieSceneFolder::PostLoad

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 191 · function

```
void UMovieSceneFolder::PostLoad()
```

AST · строки 191–264

```
194 Цикл — for (int32 ChildFolderIndex = 0; ChildFolderIndex < ChildFolders.Num(); )
196   Если (ChildFolders[ChildFolderIndex] == nullptr)
198     Вызывает ChildFolders.RemoveAt(ChildFolderIndex)
200   Иначе
202     Операция — ++ChildFolderIndex
206 Ветка препроцессора — #if WITH_EDITORONLY_DATA
214   Объявляет — UMovieScene* OwningScene = GetTypedOuter<UMovieScene>();
215   Если (OwningScene)
218     Цикл — for(int32 ChildTrackIndex = 0; ChildTrackIndex < ChildTracks.Num(); ChildTrackIndex++)
220       Объявляет — const UMovieSceneTrack* ChildTrack = ChildTracks[ChildTrackIndex];
221       Если (!OwningScene->GetTracks().Contains(ChildTrack))
223         Вызывает ChildTracks.RemoveAt(ChildTrackIndex)
224         Операция — ChildTrackIndex--
226         Вызывает UE_LOGF(LogMovieScene, Warning, "Folder (%ls) in Sequence (%ls) contained a reference to a Track (%ls) that no longer exists in the sequence, removing.", *GetFolderName().ToString(), *OwningScene->GetPathName(), *GetNameSafe(ChildTrack))
231     Цикл — for (int32 ChildObjectBindingIndex = 0; ChildObjectBindingIndex < ChildObjectBindings.Num(); ChildObjectBindingIndex++)
233       Объявляет — const FGuid& ChildBinding = ChildObjectBindings[ChildObjectBindingIndex];
234       Если (!OwningScene->FindBinding(ChildBinding))
236         Вызывает UE_LOGF(LogMovieScene, Warning, "Folder (%ls) in Sequence (%ls) contained a reference to an Object Binding (%ls) that no longer exists in the sequence, removing.", *GetFolderName().ToString(), *OwningScene->GetPathName(), *ChildBinding.ToString())
238         Вызывает ChildObjectBindings.RemoveAt(ChildObjectBindingIndex)
239         Операция — ChildObjectBindingIndex--
247     Объявляет — TArray<UMovieSceneFolder*> AllFolders;
248     Вызывает GetMovieSceneFoldersRecursive(OwningScene->GetRootFolders(), AllFolders)
249     Цикл — for (int32 ChildFolderIndex = 0; ChildFolderIndex < ChildFolders.Num(); ChildFolderIndex++)
251       Объявляет — int32 NumFolderInstances = Algo::Count(AllFolders, ChildFolders[ChildFolderIndex]);
252       Если (NumFolderInstances > 1)
254         Вызывает UE_LOGF(LogMovieScene, Warning, "Folder (%ls) in Sequence (%ls) contained a reference to an Folder (%ls) that exists in multiple places in the sequence, removing.", *GetFolderName().ToString(), *OwningScene->GetPathName(), *ChildFolders[ChildFolderIndex]->GetFolderName().ToString())
256         Вызывает ChildFolders.RemoveAt(ChildFolderIndex)
257         Операция — ChildFolderIndex--
263 Вызывает Super::PostLoad()
```

<a id="sym-1469474"></a>

## UMovieSceneFolder::FindFolderContaining

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 266 · function

```
UMovieSceneFolder * UMovieSceneFolder::FindFolderContaining(const FGuid & InObjectBinding)
```

AST · строки 266–286

```
268 Перебор — for (FGuid ChildGuid : GetChildObjectBindings())
270   Если (ChildGuid == InObjectBinding)
272     Возвращает this
276 Перебор — for (UMovieSceneFolder* ChildFolder : GetChildFolders())
278   Объявляет — UMovieSceneFolder* Folder = ChildFolder->FindFolderContaining(InObjectBinding);
279   Если (Folder != nullptr)
281     Возвращает Folder
285 Возвращает nullptr
```

<a id="sym-1469475"></a>

## UMovieSceneFolder::FindFolderContaining

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 288 · function

```
UMovieSceneFolder * UMovieSceneFolder::FindFolderContaining(const UMovieSceneTrack * InTrack)
```

AST · строки 288–305

```
290 Если (ChildTracks.Contains(InTrack))
292   Возвращает this
295 Перебор — for (UMovieSceneFolder* ChildFolder : GetChildFolders())
297   Объявляет — UMovieSceneFolder* Folder = ChildFolder->FindFolderContaining(InTrack);
298   Если (Folder != nullptr)
300     Возвращает Folder
304 Возвращает nullptr
```

<a id="sym-1469476"></a>

## TraverseFolder

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 308 · function

```
void TraverseFolder(UMovieSceneFolder * Folder,TMap<UMovieSceneFolder *,UMovieSceneFolder * > & ChildToParentMap)
```

AST · строки 308–316

```
310 Перебор — for (UMovieSceneFolder* Child : Folder->GetChildFolders())
312   Вызывает ChildToParentMap.Add(Child, Folder)
314   Вызывает TraverseFolder(Child, ChildToParentMap)
```

<a id="sym-1469477"></a>

## UMovieSceneFolder::CalculateFolderPath

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 318 · function

```
void UMovieSceneFolder::CalculateFolderPath(UMovieSceneFolder * Folder,TArrayView<UMovieSceneFolder * const> RootFolders,TArray<FName> & FolderPath)
```

AST · строки 318–335

```
320 Объявляет — TMap<UMovieSceneFolder*, UMovieSceneFolder*> ChildToParentMap;
321 Перебор — for (UMovieSceneFolder* RootFolder : RootFolders)
323   Вызывает TraverseFolder(RootFolder, ChildToParentMap)
326 Вызывает FolderPath.Add(Folder->GetFolderName())
328 Объявляет — UMovieSceneFolder* Parent = ChildToParentMap.Contains(Folder) ? ChildToParentMap[Folder] : nullptr;
329 Цикл с условием — while (Parent)
331   Вызывает FolderPath.Insert(Parent->GetFolderName(), 0)
333   Записывает в Parent значение ChildToParentMap.Contains(Parent) ? ChildToParentMap[Parent] : nullptr
```

<a id="sym-1469478"></a>

## UMovieSceneFolder::GetFolderWithPath

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 337 · function

```
UMovieSceneFolder * UMovieSceneFolder::GetFolderWithPath(const TArray<FName> & InFolderPath,const TArray<UMovieSceneFolder * > & InFolders,TArrayView<UMovieSceneFolder * const> RootFolders)
```

AST · строки 337–350

```
339 Перебор — for (UMovieSceneFolder* Folder : InFolders)
341   Объявляет — TArray<FName> FolderPath;
342   Вызывает UMovieSceneFolder::CalculateFolderPath(Folder, RootFolders, FolderPath)
343   Если (FolderPath == InFolderPath)
345     Возвращает Folder
349 Возвращает nullptr
```

<a id="sym-1469479"></a>

## UMovieSceneFolder::Serialize

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 352 · function

```
void UMovieSceneFolder::Serialize(FArchive & Archive)
```

AST · строки 352–383

```
354 Если ( Archive.IsLoading() )
356   Вызывает Super::Serialize( Archive )
358   Ветка препроцессора — #if WITH_EDITOR
359     Если (ChildMasterTracks_DEPRECATED.Num())
361       Записывает в ChildTracks значение ChildMasterTracks_DEPRECATED
362       Вызывает ChildMasterTracks_DEPRECATED.Empty()
366   Вызывает ChildObjectBindings.Empty()
367   Перебор — for ( const FString& ChildObjectBindingString : ChildObjectBindingStrings )
369     Объявляет — FGuid ChildObjectBinding;
370     Вызывает FGuid::Parse( ChildObjectBindingString, ChildObjectBinding )
371     Вызывает ChildObjectBindings.Add( ChildObjectBinding )
374 Иначе
376   Вызывает ChildObjectBindingStrings.Empty()
377   Перебор — for ( const FGuid& ChildObjectBinding : ChildObjectBindings )
379     Вызывает ChildObjectBindingStrings.Add( ChildObjectBinding.ToString() )
381   Вызывает Super::Serialize( Archive )
```

<a id="sym-1469480"></a>

## UMovieSceneFolder::MakeUniqueChildFolderName

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 385 · function

```
FName UMovieSceneFolder::MakeUniqueChildFolderName(FName InName) const
```

AST · строки 385–388

```
387 Возвращает MakeUniqueChildFolderName(InName, GetChildFolders())
```

<a id="sym-1469481"></a>

## UMovieSceneFolder::MakeUniqueChildFolderName

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 390 · function

```
FName UMovieSceneFolder::MakeUniqueChildFolderName(FName InName,TArrayView<UMovieSceneFolder * const> InFolders)
```

AST · строки 390–417

```
392 Объявляет — bool bFoundExactDuplicate = false;
394 Объявляет — int32 NextNameIndex = InName.GetNumber();
397 Перебор — for (UMovieSceneFolder* Child : InFolders)
399   Объявляет — constexpr bool bCompareNumber = false;
400   Если (InName.IsEqual(Child->GetFolderName(), ENameCase::IgnoreCase, bCompareNumber))
402     Записывает в NextNameIndex значение FMath::Max(NextNameIndex, Child->GetFolderName().GetNumber()) + 1
405   Если (InName == Child->GetFolderName())
407     Записывает в bFoundExactDuplicate значение true
411 Если (bFoundExactDuplicate)
413   Вызывает InName.SetNumber(NextNameIndex)
416 Возвращает InName
```

<a id="sym-1469482"></a>

## UMovieSceneFolder::PostEditUndo

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 421 · function

```
void UMovieSceneFolder::PostEditUndo()
```

AST · строки 421–426

```
423 Вызывает Super::PostEditUndo()
425 Вызывает EventHandlers.Trigger(&UE::MovieScene::IFolderEventHandler::OnPostUndo)
```

<a id="sym-1469483"></a>

## UMovieSceneFolder::PostEditUndo

Source/Runtime/MovieScene/Private/MovieSceneFolder.cpp, строка 428 · function

```
void UMovieSceneFolder::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

AST · строки 428–433

```
430 Вызывает Super::PostEditUndo(TransactionAnnotation)
432 Вызывает EventHandlers.Trigger(&UE::MovieScene::IFolderEventHandler::OnPostUndo)
```

<a id="sym-1469484"></a>

## FMovieSceneFrameRange::Serialize

Source/Runtime/MovieScene/Private/MovieSceneFrameMigration.cpp, строка 10 · function

```
bool FMovieSceneFrameRange::Serialize(FArchive & Ar)
```

AST · строки 10–14

```
12 Операция — Ar << Value
13 Возвращает true
```

<a id="sym-1469485"></a>

## FMovieSceneFrameRange::FromFloatRange

Source/Runtime/MovieScene/Private/MovieSceneFrameMigration.cpp, строка 16 · function

```
TRange<FFrameNumber> FMovieSceneFrameRange::FromFloatRange(const TRange<float> & InFloatRange)
```

AST · строки 16–35

```
18 Объявляет — FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
21 Объявляет — TRange<FFrameNumber> NewRange;
22 Если (InFloatRange.GetLowerBound().IsClosed())
24   Объявляет — FFrameNumber ClampedTime = UpgradeLegacyMovieSceneTime(nullptr, LegacyFrameRate, InFloatRange.GetLowerBoundValue());
25   Вызывает NewRange.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(ClampedTime))
28 Если (InFloatRange.GetUpperBound().IsClosed())
30   Объявляет — FFrameNumber ClampedTime = UpgradeLegacyMovieSceneTime(nullptr, LegacyFrameRate, InFloatRange.GetUpperBoundValue());
31   Вызывает NewRange.SetUpperBound(TRangeBound<FFrameNumber>::Inclusive(ClampedTime))
34 Возвращает NewRange
```

<a id="sym-1469486"></a>

## FMovieSceneFrameRange::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/MovieSceneFrameMigration.cpp, строка 37 · function

```
bool FMovieSceneFrameRange::SerializeFromMismatchedTag(FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST с фрагментами · строки 37–57

```
39 Объявляет — static const FName NAME_FloatRange("FloatRange");
40 Если (Tag.GetType().IsStruct(NAME_FloatRange))
42   Объявляет — UScriptStruct* FloatStruct = TBaseStructure<FFloatRange>::Get();
44   Объявляет — FFloatRange FloatRange #if WITH_EDITORONLY_DATA = MigrationDefault #endif ;
50   Вызывает FloatStruct->SerializeItem(Slot, &FloatRange, nullptr)
52   Записывает в Value значение FromFloatRange(FloatRange)
53   Возвращает true
56 Возвращает false
```

<a id="sym-1469487"></a>

## FMovieSceneFrameRange::ExportTextItem

Source/Runtime/MovieScene/Private/MovieSceneFrameMigration.cpp, строка 59 · function

```
bool FMovieSceneFrameRange::ExportTextItem(FString & ValueStr,FMovieSceneFrameRange const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 59–103

```
61 Объявляет — FString String;
62 Если (Value.GetLowerBound().IsOpen())
64   Вызывает String.Append("Open")
65   Вызывает String.AppendChar(':')
66   Вызывает String.AppendChar('0')
68 Иначе
68   Если (Value.GetLowerBound().IsInclusive())
70     Вызывает String.Append("Inclusive")
71     Вызывает String.AppendChar(':')
72     Вызывает String.Append(FString::FromInt(Value.GetLowerBoundValue().Value))
74   Иначе
74     Если (Value.GetLowerBound().IsExclusive())
76       Вызывает String.Append("Exclusive")
77       Вызывает String.AppendChar(':')
78       Вызывает String.Append(FString::FromInt(Value.GetLowerBoundValue().Value))
81 Вызывает String.AppendChar(':')
82 Если (Value.GetUpperBound().IsOpen())
84   Вызывает String.Append("Open")
85   Вызывает String.AppendChar(':')
86   Вызывает String.AppendChar('0')
88 Иначе
88   Если (Value.GetUpperBound().IsInclusive())
90     Вызывает String.Append("Inclusive")
91     Вызывает String.AppendChar(':')
92     Вызывает String.Append(FString::FromInt(Value.GetUpperBoundValue().Value))
94   Иначе
94     Если (Value.GetUpperBound().IsExclusive())
96       Вызывает String.Append("Exclusive")
97       Вызывает String.AppendChar(':')
98       Вызывает String.Append(FString::FromInt(Value.GetUpperBoundValue().Value))
101 Обновляет ValueStr операцией += с String
102 Возвращает true
```

<a id="sym-1469488"></a>

## FMovieSceneFrameRange::ImportTextItem

Source/Runtime/MovieScene/Private/MovieSceneFrameMigration.cpp, строка 105 · function

```
bool FMovieSceneFrameRange::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 105–146

```
107 Объявляет — FString Text;
108 Объявляет — const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(Buffer, Text, 1);
109 Если (NewBuffer)
111   Объявляет — TArray<FString> Array;
112   Вызывает Text.ParseIntoArray(Array, TEXT(":"), false)
113   Если (Array.Num() == 4)
114     Если (Array[0] == FString("Open"))
116       Вызывает Value.SetLowerBound(TRangeBound<FFrameNumber>::Open())
118     Иначе
118       Если (Array[0] == FString("Inclusive"))
120         Объявляет — int32 IValue = FCString::Atoi(*(Array[1]));
121         Вызывает Value.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(IValue))
123       Иначе
123         Если (Array[0] == FString("Exclusive"))
125           Объявляет — int32 IValue = FCString::Atoi(*(Array[1]));
126           Вызывает Value.SetLowerBound(TRangeBound<FFrameNumber>::Exclusive(IValue))
128     Если (Array[2] == FString("Open"))
130       Вызывает Value.SetUpperBound(TRangeBound<FFrameNumber>::Open())
132     Иначе
132       Если (Array[2] == FString("Inclusive"))
134         Объявляет — int32 IValue = FCString::Atoi(*(Array[3]));
135         Вызывает Value.SetUpperBound(TRangeBound<FFrameNumber>::Inclusive(IValue))
137       Иначе
137         Если (Array[2] == FString("Exclusive"))
139           Объявляет — int32 IValue = FCString::Atoi(*(Array[3]));
140           Вызывает Value.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(IValue))
142     Возвращает true
145 Возвращает false
```

<a id="sym-1469489"></a>

## FMovieSceneKeyStructHelper::Add

Source/Runtime/MovieScene/Private/MovieSceneKeyStructHelper.cpp, строка 6 · function

```
void FMovieSceneKeyStructHelper::Add(FMovieSceneChannelValueHelper && InHelper)
```

AST · строки 6–14

```
8 Если (!UnifiedKeyTime.IsSet() && InHelper->KeyHandleAndTime.IsSet())
10   Записывает в UnifiedKeyTime значение InHelper->KeyHandleAndTime.GetValue().Get<1>()
13 Вызывает Helpers.Add(MoveTemp(InHelper))
```

<a id="sym-1469490"></a>

## FMovieSceneKeyStructHelper::SetStartingValues

Source/Runtime/MovieScene/Private/MovieSceneKeyStructHelper.cpp, строка 16 · function

```
void FMovieSceneKeyStructHelper::SetStartingValues()
```

AST · строки 16–25

```
18 Если (UnifiedKeyTime.IsSet())
20   Перебор — for (FMovieSceneChannelValueHelper& Helper : Helpers)
22     Вызывает Helper->SetUserValueFromTime(UnifiedKeyTime.GetValue())
```

<a id="sym-1469491"></a>

## FMovieSceneKeyStructHelper::GetUnifiedKeyTime

Source/Runtime/MovieScene/Private/MovieSceneKeyStructHelper.cpp, строка 27 · function

```
TOptional<FFrameNumber> FMovieSceneKeyStructHelper::GetUnifiedKeyTime() const
```

AST · строки 27–30

```
29 Возвращает UnifiedKeyTime
```

<a id="sym-1469492"></a>

## FMovieSceneKeyStructHelper::Apply

Source/Runtime/MovieScene/Private/MovieSceneKeyStructHelper.cpp, строка 32 · function

```
void FMovieSceneKeyStructHelper::Apply(FFrameNumber InUnifiedTime)
```

AST · строки 32–38

```
34 Перебор — for (FMovieSceneChannelValueHelper& Helper : Helpers)
36   Вызывает Helper->SetKeyFromUserValue(InUnifiedTime)
```

<a id="sym-1469493"></a>

## FMovieSceneLegacyPlayer::FMovieSceneLegacyPlayer

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 19 · function

```
FMovieSceneLegacyPlayer::FMovieSceneLegacyPlayer()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1469494"></a>

## FMovieSceneLegacyPlayer::FMovieSceneLegacyPlayer

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 23 · function

```
FMovieSceneLegacyPlayer::FMovieSceneLegacyPlayer(TSharedRef<UE::MovieScene::FSharedPlaybackState> InSharedPlaybackState)
```

Передаёт управление EvaluationTemplateInstance.Initialize с аргументами InSharedPlaybackState. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает EvaluationTemplateInstance.Initialize(InSharedPlaybackState)
```

<a id="sym-1469495"></a>

## FMovieSceneLegacyPlayer::GetEvaluationTemplate

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 28 · function

```
FMovieSceneRootEvaluationTemplateInstance & FMovieSceneLegacyPlayer::GetEvaluationTemplate()
```

Границы Ctags · строки 28–31

```
30 Возвращает EvaluationTemplateInstance
```

<a id="sym-1469496"></a>

## FMovieSceneLegacyPlayer::ConstructEntitySystemLinker

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 33 · function

```
UMovieSceneEntitySystemLinker * FMovieSceneLegacyPlayer::ConstructEntitySystemLinker()
```

AST · строки 33–37

```
35 Вызывает ensureMsgf(false, TEXT("This legacy player should never have to construct a linker."))
36 Возвращает nullptr
```

<a id="sym-1469497"></a>

## FMovieSceneLegacyPlayer::AsUObject

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 39 · function

```
UObject * FMovieSceneLegacyPlayer::AsUObject()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–42

```
41 Возвращает nullptr
```

<a id="sym-1469498"></a>

## FMovieSceneLegacyPlayer::GetPlaybackStatus

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 44 · function

```
EMovieScenePlayerStatus::Type FMovieSceneLegacyPlayer::GetPlaybackStatus() const
```

AST · строки 44–58

```
46 Объявляет — using namespace UE::MovieScene;
48 Если (SharedPlaybackState)
50   Объявляет — FRootInstanceHandle RootInstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
51   Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
52   Объявляет — FInstanceRegistry* InstanceRegisty = Linker->GetInstanceRegistry();
53   Объявляет — const FSequenceInstance& RootInstance = InstanceRegisty->GetInstance(RootInstanceHandle);
54   Объявляет — const FMovieSceneContext& Context = RootInstance.GetContext();
55   Возвращает Context.GetStatus()
57 Возвращает EMovieScenePlayerStatus::Stopped
```

<a id="sym-1469499"></a>

## FMovieSceneLegacyPlayer::SetPlaybackStatus

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 60 · function

```
void FMovieSceneLegacyPlayer::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

AST · строки 60–64

```
63 Вызывает ensureMsgf(false, TEXT("Please don't set playback status from evaluation templates."))
```

<a id="sym-1469500"></a>

## FMovieSceneLegacyPlayer::GetPlaybackClient

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 66 · function

```
IMovieScenePlaybackClient * FMovieSceneLegacyPlayer::GetPlaybackClient()
```

AST · строки 66–73

```
68 Если (SharedPlaybackState)
70   Возвращает SharedPlaybackState->FindCapability<IMovieScenePlaybackClient>()
72 Возвращает nullptr
```

<a id="sym-1469501"></a>

## FMovieSceneLegacyPlayer::GetSpawnRegister

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 75 · function

```
FMovieSceneSpawnRegister & FMovieSceneLegacyPlayer::GetSpawnRegister()
```

Границы Ctags · строки 75–86

```
77 Если (SharedPlaybackState)
79   Объявляет — FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>();
80   Если (SpawnRegister)
82     Возвращает *SpawnRegister
85 Возвращает IMovieScenePlayer::GetSpawnRegister()
```

<a id="sym-1469502"></a>

## FMovieSceneLegacyPlayer::GetPlaybackContext

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 88 · function

```
UObject * FMovieSceneLegacyPlayer::GetPlaybackContext() const
```

AST · строки 88–95

```
90 Если (SharedPlaybackState)
92   Возвращает SharedPlaybackState->GetPlaybackContext()
94 Возвращает nullptr
```

<a id="sym-1469503"></a>

## FMovieSceneLegacyPlayer::InitializeRootInstance

Source/Runtime/MovieScene/Private/MovieSceneLegacyPlayer.cpp, строка 97 · function

```
void FMovieSceneLegacyPlayer::InitializeRootInstance(TSharedRef<UE::MovieScene::FSharedPlaybackState> NewSharedPlaybackState)
```

AST · строки 97–100

```
99 Вызывает ensureMsgf(false, TEXT("The legacy player should never initialize sequences: it only wraps already initialized ones."))
```

<a id="sym-1469504"></a>

## UMovieSceneMetaData::UMovieSceneMetaData

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 14 · function

```
UMovieSceneMetaData::UMovieSceneMetaData(const FObjectInitializer & ObjInit)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjInit) , Created(0)
17 Пустое тело функции.
```

<a id="sym-1469505"></a>

## UMovieSceneMetaData::GetConfigInstance

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 20 · function

```
UMovieSceneMetaData * UMovieSceneMetaData::GetConfigInstance()
```

AST · строки 20–24

```
22 Объявляет — static UMovieSceneMetaData* ConfigInstance = NewObject<UMovieSceneMetaData>(GetTransientPackage(), "DefaultMovieSceneMetaData", RF_MarkAsRootSet);
23 Возвращает ConfigInstance
```

<a id="sym-1469506"></a>

## UMovieSceneMetaData::CreateFromDefaults

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 26 · function

```
UMovieSceneMetaData * UMovieSceneMetaData::CreateFromDefaults(UObject * Outer,FName Name)
```

AST · строки 26–34

```
28 Если (Name != NAME_None)
30   Вызывает check(!FindObject<UObject>(Outer, *Name.ToString()))
33 Возвращает CastChecked<UMovieSceneMetaData>(StaticDuplicateObject(GetConfigInstance(), Outer, Name, RF_NoFlags))
```

<a id="sym-1469507"></a>

## UMovieSceneMetaData::IsEmpty

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 36 · function

```
bool UMovieSceneMetaData::IsEmpty() const
```

AST · строки 36–39

```
38 Возвращает Author.IsEmpty() && Created == FDateTime(0) && Notes.IsEmpty()
```

<a id="sym-1469508"></a>

## UMovieSceneMetaData::GetAuthor

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 41 · function

```
FString UMovieSceneMetaData::GetAuthor() const
```

AST · строки 41–44

```
43 Возвращает Author
```

<a id="sym-1469509"></a>

## UMovieSceneMetaData::GetCreated

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 46 · function

```
FDateTime UMovieSceneMetaData::GetCreated() const
```

AST · строки 46–49

```
48 Возвращает Created
```

<a id="sym-1469510"></a>

## UMovieSceneMetaData::GetNotes

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 51 · function

```
FString UMovieSceneMetaData::GetNotes() const
```

AST · строки 51–54

```
53 Возвращает Notes
```

<a id="sym-1469511"></a>

## UMovieSceneMetaData::SetAuthor

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 56 · function

```
void UMovieSceneMetaData::SetAuthor(FString InAuthor)
```

Выполняет присваивание Author из InAuthor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в Author значение InAuthor
```

<a id="sym-1469512"></a>

## UMovieSceneMetaData::SetCreated

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 61 · function

```
void UMovieSceneMetaData::SetCreated(FDateTime InCreated)
```

Выполняет присваивание Created из InCreated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в Created значение InCreated
```

<a id="sym-1469513"></a>

## UMovieSceneMetaData::SetNotes

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 66 · function

```
void UMovieSceneMetaData::SetNotes(FString InNotes)
```

Выполняет присваивание Notes из InNotes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в Notes значение InNotes
```

<a id="sym-1469514"></a>

## UMovieSceneMetaData::ExtendAssetRegistryTags

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 71 · function

```
void UMovieSceneMetaData::ExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 71–78

```
73 Вызывает IMovieSceneMetaDataInterface::ExtendAssetRegistryTags(Context)
75 Вызывает Context.AddTag(FAssetRegistryTag(AssetRegistryTag_Author, Author, FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None))
76 Вызывает Context.AddTag(FAssetRegistryTag(AssetRegistryTag_Created, Created.ToString(), FAssetRegistryTag::ETagType::TT_Chronological, FAssetRegistryTag::TD_Date | FAssetRegistryTag::TD_Time))
77 Вызывает Context.AddTag(FAssetRegistryTag(AssetRegistryTag_Notes, Notes, FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None))
```

<a id="sym-1469515"></a>

## UMovieSceneMetaData::ExtendAssetRegistryTagMetaData

Source/Runtime/MovieScene/Private/MovieSceneMetaData.cpp, строка 82 · function

```
void UMovieSceneMetaData::ExtendAssetRegistryTagMetaData(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 82–98

```
84 Вызывает OutMetadata.Add(AssetRegistryTag_Author, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("MovieSceneMetaData", "Author_Label", "Author")) .SetTooltip(NSLOCTEXT("MovieSceneMetaData", "Author_Tip", "Author of this metadata")) )
89 Вызывает OutMetadata.Add(AssetRegistryTag_Created, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("MovieSceneMetaData", "Created_Label", "Created")) .SetTooltip(NSLOCTEXT("MovieSceneMetaData", "Created_Tip", "The date that this metadata was created")) )
94 Вызывает OutMetadata.Add(AssetRegistryTag_Notes, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("MovieSceneMetaData", "Notes_Label", "Notes")) .SetTooltip(NSLOCTEXT("MovieSceneMetaData", "Notes_Tip", "Notes for this metadata")) )
```

<a id="sym-1469516"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogMovieScene)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1469517"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogMovieSceneECS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1469518"></a>

## UE::MovieScene::FPlaybackClientTracker::FPlaybackClientTracker

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 49 · function

```
UE::MovieScene::FPlaybackClientTracker::FPlaybackClientTracker()
```

AST · строки 49–52

```
51 Записывает в PostReachabilityAnalysisHandle значение FCoreUObjectDelegates::PostReachabilityAnalysis.AddRaw(this, &FPlaybackClientTracker::ClearCapabilitiesForDestroyedClients)
```

<a id="sym-1469519"></a>

## UE::MovieScene::FPlaybackClientTracker::~FPlaybackClientTracker

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 54 · function

```
UE::MovieScene::FPlaybackClientTracker::~FPlaybackClientTracker()
```

Передаёт управление FCoreUObjectDelegates::PostReachabilityAnalysis.Remove с аргументами PostReachabilityAnalysisHandle. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Remove(PostReachabilityAnalysisHandle)
```

<a id="sym-1469520"></a>

## UE::MovieScene::FPlaybackClientTracker::FPlaybackClientTracker

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 59 · prototype

```
UE::MovieScene::FPlaybackClientTracker::FPlaybackClientTracker(const FPlaybackClientTracker &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1469521"></a>

## UE::MovieScene::FPlaybackClientTracker::operator =

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 60 · prototype

```
FPlaybackClientTracker & UE::MovieScene::FPlaybackClientTracker::operator =(const FPlaybackClientTracker &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1469522"></a>

## UE::MovieScene::FPlaybackClientTracker::Track

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 63 · function

```
void UE::MovieScene::FPlaybackClientTracker::Track(const TSharedRef<FSharedPlaybackState> & InSharedPlaybackState,IMovieScenePlaybackClient * InClient)
```

AST · строки 63–89

```
65 Объявляет — UObject* ClientObject = Cast<UObject>(InClient);
66 Если (!ClientObject)
69   Завершает вызов без значения
75 Объявляет — const FSharedPlaybackState* PlaybackStateToTrack = &InSharedPlaybackState.Get();
76 Цикл — for (int32 Index = TrackedClients.Num() - 1; Index >= 0; --Index)
78   Объявляет — TSharedPtr<FSharedPlaybackState> ExistingPlaybackState = TrackedClients[Index].WeakPlaybackState.Pin();
79   Если (!ExistingPlaybackState.IsValid() || ExistingPlaybackState.Get() == PlaybackStateToTrack)
81     Вызывает TrackedClients.RemoveAtSwap(Index)
85 Объявляет — FTrackedClient& Tracked = TrackedClients.AddDefaulted_GetRef();
86 Записывает в Tracked.WeakPlaybackState значение InSharedPlaybackState
87 Записывает в Tracked.WeakClientObject значение ClientObject
88 Записывает в Tracked.ExpectedClient значение InClient
```

<a id="sym-1469523"></a>

## UE::MovieScene::FPlaybackClientTracker::ClearCapabilitiesForDestroyedClients

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 93 · function

```
void UE::MovieScene::FPlaybackClientTracker::ClearCapabilitiesForDestroyedClients()
```

AST · строки 93–113

```
95 Цикл — for (int32 Index = TrackedClients.Num() - 1; Index >= 0; --Index)
97   Объявляет — const FTrackedClient& Tracked = TrackedClients[Index];
99   Объявляет — TSharedPtr<FSharedPlaybackState> SharedPlaybackState = Tracked.WeakPlaybackState.Pin();
100   Если (!SharedPlaybackState.IsValid() || SharedPlaybackState->FindCapability<IMovieScenePlaybackClient>() != Tracked.ExpectedClient)
103     Вызывает TrackedClients.RemoveAtSwap(Index)
104     Переходит к следующей итерации — continue;
107   Если (!Tracked.WeakClientObject.IsValid())
109     Вызывает SharedPlaybackState->GetCapabilities().OverwriteCapabilityRaw<IMovieScenePlaybackClient>(nullptr)
110     Вызывает TrackedClients.RemoveAtSwap(Index)
```

<a id="sym-1469524"></a>

## FCachedLegacyConversionFrameRate::FCachedLegacyConversionFrameRate

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 138 · function

```
FCachedLegacyConversionFrameRate::FCachedLegacyConversionFrameRate()
```

AST · строки 138–143

```
139 Инициализирует — : FrameRate(60000, 1)
141 Вызывает IConsoleManager::Get().RegisterConsoleVariableSink_Handle(FConsoleCommandDelegate::CreateRaw(this, &FCachedLegacyConversionFrameRate::OnChanged))
142 Вызывает OnChanged()
```

<a id="sym-1469525"></a>

## FCachedLegacyConversionFrameRate::OnChanged

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 145 · function

```
void FCachedLegacyConversionFrameRate::OnChanged()
```

AST · строки 145–148

```
147 Вызывает TryParseString(FrameRate, *CVarLegacyConversionFrameRate.GetValueOnAnyThread())
```

<a id="sym-1469526"></a>

## GetLegacyConversionFrameRate

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 153 · function

```
FFrameRate GetLegacyConversionFrameRate()
```

AST · строки 153–157

```
155 Объявляет — static FCachedLegacyConversionFrameRate CachedRate;
156 Возвращает CachedRate.FrameRate
```

<a id="sym-1469527"></a>

## EmitLegacyOutOfBoundsError

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 159 · function

```
void EmitLegacyOutOfBoundsError(UObject * Object,FFrameRate InFrameRate,double InTime)
```

AST · строки 159–176

```
161 Ветка препроцессора — #if WITH_EDITOR
162   Объявляет — static const FName NAME_AssetCheck("AssetCheck");
164   Объявляет — FMessageLog AssetCheckLog(NAME_AssetCheck);
166   Объявляет — const FText Message = FText::Format( NSLOCTEXT("MovieScene", "LegacyOutOfBoundsError", "Encountered time ({0} seconds) that is out of the supported range with a resolution of {1}fps. Saving this asset will cause loss of data. Please reduce MovieScene.LegacyConversionFrameRate and re-load this asset."), InTime, InFrameRate.AsDecimal() );
170   Вызывает AssetCheckLog.Error() ->AddToken(FUObjectToken::Create(Object)) ->AddToken(FTextToken::Create(Message))
174   Вызывает AssetCheckLog.Open(EMessageSeverity::Warning)
```

<a id="sym-1469528"></a>

## UpgradeLegacyMovieSceneTime

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 178 · function

```
FFrameNumber UpgradeLegacyMovieSceneTime(UObject * ErrorContext,FFrameRate InFrameRate,double InTime)
```

AST · строки 178–186

```
180 Объявляет — double ClampedKeyTime = FMath::Clamp(InTime, -InFrameRate.MaxSeconds(), InFrameRate.MaxSeconds());
181 Если (InTime != ClampedKeyTime)
183   Вызывает EmitLegacyOutOfBoundsError(ErrorContext, InFrameRate, InTime)
185 Возвращает InFrameRate.AsFrameNumber(ClampedKeyTime)
```

<a id="sym-1469529"></a>

## FMovieSceneModule::~FMovieSceneModule

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 198 · function

```
FMovieSceneModule::~FMovieSceneModule()
```

AST · строки 198–201

```
200 Вызывает ensure(ModuleHandle.IsUnique())
```

<a id="sym-1469530"></a>

## FMovieSceneModule::StartupModule

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 203 · function

```
void FMovieSceneModule::StartupModule()
```

AST · строки 203–229

```
205 Объявляет — using namespace UE::Core;
206 Объявляет — using namespace UE::MovieScene;
208 Вызывает FModuleManager::Get().LoadModuleChecked("UniversalObjectLocator")
211 Объявляет — FGuid GEntityManagerForDebuggingGuid(0xaf15add3, 0xd76b4d2c, 0xa79d574b, 0xb4cd9706);
212 Объявляет — EVisualizerDebuggingStateResult Result1 = FVisualizerDebuggingState::Assign(GEntityManagerForDebuggingGuid, &GEntityManagerForDebuggingVisualizers);
214 Объявляет — FGuid GPlaybackCapabilityIDRegistryForDebuggingGuid(0xf9062bb9, 0xd77c4bc7, 0x861e5d87, 0xd5afb22d);
215 Объявляет — EVisualizerDebuggingStateResult Result2 = FVisualizerDebuggingState::Assign(GPlaybackCapabilityIDRegistryForDebuggingGuid, &GPlaybackCapabilityIDRegistryForDebuggingVisualizers);
216 Записывает в GPlaybackCapabilityIDRegistryForDebuggingVisualizers значение FPlaybackCapabilityIDRegistry::Get()
218 Операция — struct FNoopDefaultDeleter { void operator()(FMovieSceneModule* Object) const {} }
222 Записывает в ModuleHandle значение MakeShareable(this, FNoopDefaultDeleter())
224 Вызывает FBuiltInComponentTypes::Get()
226 Записывает в PlaybackClientTracker значение MakeUnique<FPlaybackClientTracker>()
228 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddStatic(&UMovieSceneEntitySystem::StaticInitialize)
```

<a id="sym-1469531"></a>

## FMovieSceneModule::StartupModule::FNoopDefaultDeleter::operator ()

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 220 · function

```
void FMovieSceneModule::StartupModule::FNoopDefaultDeleter::operator ()(FMovieSceneModule * Object) const
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1469532"></a>

## FMovieSceneModule::ShutdownModule

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 231 · function

```
void FMovieSceneModule::ShutdownModule()
```

AST · строки 231–236

```
233 Вызывает PlaybackClientTracker.Reset()
235 Вызывает UE::MovieScene::FBuiltInComponentTypes::Destroy()
```

<a id="sym-1469533"></a>

## FMovieSceneModule::TrackPlaybackClient

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 238 · function

```
void FMovieSceneModule::TrackPlaybackClient(const TSharedRef<UE::MovieScene::FSharedPlaybackState> & InSharedPlaybackState,IMovieScenePlaybackClient * InClient)
```

AST · строки 238–244

```
240 Если (PlaybackClientTracker)
242   Вызывает PlaybackClientTracker->Track(InSharedPlaybackState, InClient)
```

<a id="sym-1469534"></a>

## FMovieSceneModule::RegisterEvaluationGroupParameters

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 246 · function

```
void FMovieSceneModule::RegisterEvaluationGroupParameters(FName GroupName,const FMovieSceneEvaluationGroupParameters & GroupParameters)
```

AST · строки 246–257

```
248 Вызывает check(!GroupName.IsNone() && GroupParameters.EvaluationPriority != 0)
250 Перебор — for (auto& Pair : EvaluationGroupParameters)
252   Вызывает checkf(Pair.Key != GroupName, TEXT("Cannot add 2 groups of the same name"))
253   Вызывает checkf(Pair.Value.EvaluationPriority != GroupParameters.EvaluationPriority, TEXT("Cannot add 2 groups of the same priority"))
256 Вызывает EvaluationGroupParameters.Add(GroupName, GroupParameters)
```

<a id="sym-1469535"></a>

## FMovieSceneModule::GetEvaluationGroupParameters

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 259 · function

```
FMovieSceneEvaluationGroupParameters FMovieSceneModule::GetEvaluationGroupParameters(FName GroupName) const
```

Возвращает результат EvaluationGroupParameters.FindRef с аргументами GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает EvaluationGroupParameters.FindRef(GroupName)
```

<a id="sym-1469536"></a>

## FMovieSceneModule::GetWeakPtr

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 264 · function

```
TWeakPtr<IMovieSceneModule> FMovieSceneModule::GetWeakPtr()
```

AST · строки 264–267

```
266 Возвращает ModuleHandle
```

<a id="sym-1469537"></a>

## FMovieSceneModule::RegisterCompatibleDecoration

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 269 · function

```
void FMovieSceneModule::RegisterCompatibleDecoration(TSubclassOf<UMovieSceneDecorationContainerObject> ContainerClass,TSubclassOf<UObject> DecorationClass)
```

AST · строки 269–278

```
271 Если (!ContainerClass || !DecorationClass)
273   Завершает вызов без значения
276 Объявляет — TSet<TSubclassOf<UObject>>& Decorations = CompatibleDecorations.FindOrAdd(ContainerClass);
277 Вызывает Decorations.Add(DecorationClass)
```

<a id="sym-1469538"></a>

## FMovieSceneModule::UnregisterCompatibleDecoration

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 280 · function

```
void FMovieSceneModule::UnregisterCompatibleDecoration(TSubclassOf<UMovieSceneDecorationContainerObject> ContainerClass,TSubclassOf<UObject> DecorationClass)
```

AST · строки 280–301

```
283 Если (IsEngineExitRequested())
285   Завершает вызов без значения
288 Если (!ContainerClass || !DecorationClass)
290   Завершает вызов без значения
293 Если (TSet<TSubclassOf<UObject>>* Decorations = CompatibleDecorations.Find(ContainerClass))
295   Вызывает Decorations->Remove(DecorationClass)
296   Если (Decorations->IsEmpty())
298     Вызывает CompatibleDecorations.Remove(ContainerClass)
```

<a id="sym-1469539"></a>

## FMovieSceneModule::GetCompatibleDecorationsForContainer

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 303 · function

```
void FMovieSceneModule::GetCompatibleDecorationsForContainer(const UMovieSceneDecorationContainerObject * Container,TSet<UClass * > & OutClasses) const
```

AST · строки 303–329

```
305 Если (!Container)
307   Завершает вызов без значения
311 Вызывает Container->GetCompatibleUserDecorations(OutClasses)
314 Объявляет — UClass* ContainerClass = Container->GetClass();
315 Цикл с условием — while (ContainerClass && ContainerClass->IsChildOf(UMovieSceneDecorationContainerObject::StaticClass()))
317   Если (const TSet<TSubclassOf<UObject>>* RegisteredDecorations = CompatibleDecorations.Find(ContainerClass))
319     Перебор — for (const TSubclassOf<UObject>& DecorationClass : *RegisteredDecorations)
321       Если (DecorationClass)
323         Вызывает OutClasses.Add(DecorationClass)
327   Записывает в ContainerClass значение ContainerClass->GetSuperClass()
```

<a id="sym-1469540"></a>

## FMovieSceneModule::GetAllRegisteredDecorationClasses

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 331 · function

```
void FMovieSceneModule::GetAllRegisteredDecorationClasses(TSet<UClass * > & OutClasses) const
```

AST · строки 331–343

```
333 Перебор — for (const TPair<TSubclassOf<UMovieSceneDecorationContainerObject>, TSet<TSubclassOf<UObject>>>& Pair : CompatibleDecorations)
335   Перебор — for (const TSubclassOf<UObject>& DecorationClass : Pair.Value)
337     Если (DecorationClass)
339       Вызывает OutClasses.Add(DecorationClass)
```

<a id="sym-1469541"></a>

## UE::MovieScene::TrackPlaybackClient

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 358 · function

```
void UE::MovieScene::TrackPlaybackClient(const TSharedRef<FSharedPlaybackState> & InSharedPlaybackState,IMovieScenePlaybackClient * InClient)
```

AST · строки 358–364

```
360 Если (FMovieSceneModule* Module = FModuleManager::GetModulePtr<FMovieSceneModule>("MovieScene"))
362   Вызывает Module->TrackPlaybackClient(InSharedPlaybackState, InClient)
```

<a id="sym-1469542"></a>

## IMPLEMENT_MODULE

Source/Runtime/MovieScene/Private/MovieSceneModule.cpp, строка 369 · prototype

```
IMPLEMENT_MODULE(FMovieSceneModule,MovieScene)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1469543"></a>

## UE::MovieScene::FMutualComponentInitializers::Add

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 14 · function

```
void UE::MovieScene::FMutualComponentInitializers::Add(IMutualComponentInitializer * InitializerToAdd)
```

Передаёт управление Initializers.Add с аргументами InitializerToAdd. Сам вызов записан как отдельная инструкция.

AST · строки 14–19

```
18 Вызывает Initializers.Add(InitializerToAdd)
```

<a id="sym-1469544"></a>

## UE::MovieScene::FMutualComponentInitializers::Reset

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 21 · function

```
void UE::MovieScene::FMutualComponentInitializers::Reset()
```

Передаёт управление Initializers.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Initializers.Reset()
```

<a id="sym-1469545"></a>

## UE::MovieScene::FMutualComponentInitializers::Execute

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 26 · function

```
void UE::MovieScene::FMutualComponentInitializers::Execute(const FEntityRange & Range,const FEntityAllocationWriteContext & WriteContext) const
```

AST · строки 26–32

```
28 Перебор — for (IMutualComponentInitializer* Initializer : Initializers)
30   Вызывает Initializer->Run(Range, WriteContext)
```

<a id="sym-1469546"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::ComputeMutuallyInclusiveComponents

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 34 · function

```
int32 UE::MovieScene::FMutualInclusivityGraphCommandBuffer::ComputeMutuallyInclusiveComponents(EMutuallyInclusiveComponentType TypesToCompute,const FComponentMask & InMask,FComponentMask & OutMask,FMutualComponentInitializers & OutInitializers) const
```

AST · строки 34–121

```
36 Объявляет — int32 NumNewComponents = 0;
38 Объявляет — FComponentMask WorkingMask = InMask;
58 Цикл — for (int32 Index = 0; Index < Commands.Num(); ++Index)
60   Объявляет — FCommand Command = Commands[Index];
62   Выбор ветви — switch (Command.CommandType)
64     Ветка ECommandType::ShortCircuit
66       Записывает в Index значение static_cast<int32>(Command.ShortCircuit.ShortCircuitIndex) - 1
67       Выходит из ближайшего цикла или switch — break;
69     Ветка ECommandType::Type
71       Если (!EnumHasAnyFlags(Command.Type.Type, TypesToCompute))
74         Записывает в Index значение static_cast<int32>(Command.Type.ShortCircuitIndex) - 1
76       Выходит из ближайшего цикла или switch — break;
78     Ветка ECommandType::MatchAll
79       Если (!WorkingMask.Contains(Command.Match.ComponentTypeID))
83         Записывает в Index значение static_cast<int32>(Command.Match.ShortCircuitIndex) - 1
85       Выходит из ближайшего цикла или switch — break;
87     Ветка ECommandType::MatchAny
88       Если (WorkingMask.Contains(Command.Match.ComponentTypeID))
92         Записывает в Index значение static_cast<int32>(Command.Match.ShortCircuitIndex) - 1
94       Выходит из ближайшего цикла или switch — break;
96     Ветка ECommandType::Simple
97       Если (WorkingMask.Contains(Command.Simple.MatchID) && !WorkingMask.Contains(Command.Simple.IncludeID))
99         Операция — ++NumNewComponents
100         Вызывает OutMask.Set(Command.Simple.IncludeID)
101         Вызывает WorkingMask.Set(Command.Simple.IncludeID)
103       Выходит из ближайшего цикла или switch — break;
105     Ветка ECommandType::Include
106       Если (!WorkingMask.Contains(Command.Include.ComponentTypeID))
108         Операция — ++NumNewComponents
109         Вызывает OutMask.Set(Command.Include.ComponentTypeID)
110         Вызывает WorkingMask.Set(Command.Include.ComponentTypeID)
112       Выходит из ближайшего цикла или switch — break;
114     Ветка ECommandType::Initialize
115       Вызывает OutInitializers.Add(Command.Initialize.Initializer)
116       Выходит из ближайшего цикла или switch — break;
120 Возвращает NumNewComponents
```

<a id="sym-1469547"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::CheckInvariants

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 124 · function

```
void UE::MovieScene::FMutualInclusivityGraphCommandBuffer::CheckInvariants() const
```

AST · строки 124–162

```
127 Ветка препроцессора — #if DO_CHECK
128   Объявляет — auto TestShortCircuitIndex = [this](int32 Index) { checkf(Index != 0 && Index <= this->Commands.Num(), TEXT("Invalid short circuit index %d for command buffer length (%d)"), Index, this->Commands.Num()); };
134   Цикл — for (int32 Index = 0; Index < Commands.Num(); ++Index)
136     Объявляет — FCommand Command = Commands[Index];
137     Выбор ветви — switch (Command.CommandType)
139       Ветка ECommandType::ShortCircuit
140         Вызывает TestShortCircuitIndex(Command.ShortCircuit.ShortCircuitIndex)
141         Выходит из ближайшего цикла или switch — break;
143       Ветка ECommandType::Type
144         Вызывает TestShortCircuitIndex(Command.Type.ShortCircuitIndex)
145         Выходит из ближайшего цикла или switch — break;
147       Ветка ECommandType::MatchAll
148         Вызывает TestShortCircuitIndex(Command.Match.ShortCircuitIndex)
149         Выходит из ближайшего цикла или switch — break;
151       Ветка ECommandType::MatchAny
152         Вызывает TestShortCircuitIndex(Command.Match.ShortCircuitIndex)
153         Вызывает checkf(Commands[Command.Match.ShortCircuitIndex-1].CommandType == ECommandType::ShortCircuit, TEXT("Expected short circuit command to proceed match any commands"))
155         Выходит из ближайшего цикла или switch — break;
157       Ветка default
158         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1469548"></a>

## UE::MovieScene::FMutualInclusivityGraphCommandBuffer::CheckInvariants::__anondf66e72c0102

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 129 · function

```
UE::MovieScene::FMutualInclusivityGraphCommandBuffer::CheckInvariants::__anondf66e72c0102(int32 Index)
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [this]
130 Вызывает checkf(Index != 0 && Index <= this->Commands.Num(), TEXT("Invalid short circuit index %d for command buffer length (%d)"), Index, this->Commands.Num())
```

<a id="sym-1469549"></a>

## UE::MovieScene::FMutualInclusivityGraph::DefineMutualInclusionRule

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 164 · function

```
void UE::MovieScene::FMutualInclusivityGraph::DefineMutualInclusionRule(FComponentTypeID Predicate,std::initializer_list<FComponentTypeID> Dependents)
```

AST · строки 164–167

```
166 Вызывает DefineMutualInclusionRule(Predicate, Dependents, FMutuallyInclusiveComponentParams())
```

<a id="sym-1469550"></a>

## UE::MovieScene::FMutualInclusivityGraph::DefineMutualInclusionRule

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 169 · function

```
void UE::MovieScene::FMutualInclusivityGraph::DefineMutualInclusionRule(FComponentTypeID Predicate,std::initializer_list<FComponentTypeID> Dependents,FMutuallyInclusiveComponentParams && Parameters)
```

AST · строки 169–188

```
171 Записывает в bCommandBufferInvalidated значение true
173 Объявляет — FIncludePair& IncludePair = SimpleIncludes.FindOrAdd(Predicate);
175 Объявляет — FIncludes& Includes = Parameters.Type == EMutuallyInclusiveComponentType::Mandatory ? IncludePair.MandatoryIncludes : IncludePair.OptionalIncludes;
179 Перебор — for (FComponentTypeID Dependent : Dependents)
181   Вызывает Includes.Add(Dependent)
184 Если (Parameters.CustomInitializer)
186   Вызывает Includes.Initializers.Emplace(MoveTemp(Parameters.CustomInitializer))
```

<a id="sym-1469551"></a>

## UE::MovieScene::FMutualInclusivityGraph::DefineComplexInclusionRule

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 190 · function

```
void UE::MovieScene::FMutualInclusivityGraph::DefineComplexInclusionRule(const FComplexInclusivityFilter & InFilter,std::initializer_list<FComponentTypeID> Dependents)
```

AST · строки 190–193

```
192 Вызывает DefineComplexInclusionRule(InFilter, Dependents, FMutuallyInclusiveComponentParams())
```

<a id="sym-1469552"></a>

## UE::MovieScene::FMutualInclusivityGraph::DefineComplexInclusionRule

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 195 · function

```
void UE::MovieScene::FMutualInclusivityGraph::DefineComplexInclusionRule(const FComplexInclusivityFilter & InFilter,std::initializer_list<FComponentTypeID> Dependents,FMutuallyInclusiveComponentParams && Parameters)
```

AST · строки 195–214

```
197 Записывает в bCommandBufferInvalidated значение true
199 Объявляет — FIncludePair& IncludePair = ComplexIncludes.FindOrAdd(InFilter);
201 Объявляет — FIncludes& Includes = Parameters.Type == EMutuallyInclusiveComponentType::Mandatory ? IncludePair.MandatoryIncludes : IncludePair.OptionalIncludes;
205 Перебор — for (FComponentTypeID Dependent : Dependents)
207   Вызывает Includes.Add(Dependent)
210 Если (Parameters.CustomInitializer)
212   Вызывает Includes.Initializers.Emplace(MoveTemp(Parameters.CustomInitializer))
```

<a id="sym-1469553"></a>

## UE::MovieScene::FMutualInclusivityGraph::ComputeMutuallyInclusiveComponents

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 216 · function

```
int32 UE::MovieScene::FMutualInclusivityGraph::ComputeMutuallyInclusiveComponents(EMutuallyInclusiveComponentType TypesToCompute,const FComponentMask & InMask,FComponentMask & OutMask,FMutualComponentInitializers & OutInitializers) const
```

AST · строки 216–224

```
218 Если (bCommandBufferInvalidated)
220   Вызывает ReconstructCommandBuffer()
223 Возвращает CommandBuffer.ComputeMutuallyInclusiveComponents(TypesToCompute, InMask, OutMask, OutInitializers)
```

<a id="sym-1469554"></a>

## UE::MovieScene::FMutualInclusivityGraph::FindPrerequisiteChainLength

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 226 · function

```
int32 UE::MovieScene::FMutualInclusivityGraph::FindPrerequisiteChainLength(const FDirectedGraph & Graph,FComponentTypeID Component,TMap<FComponentTypeID,int32> & InOutCache)
```

AST · строки 226–246

```
228 Если (const int32* Depth = InOutCache.Find(Component))
230   Возвращает *Depth
233 Объявляет — TArrayView<const FDirectedGraph::FDirectionalEdge> Edges = Graph.GetEdgesFrom(Component.BitIndex());
235 Объявляет — int32 MaxDepth = 0;
236 Если (Edges.Num() != 0)
238   Перебор — for (FDirectedGraph::FDirectionalEdge Edge : Edges)
240     Записывает в MaxDepth значение FMath::Max(MaxDepth, FindPrerequisiteChainLength(Graph, FComponentTypeID::FromBitIndex(Edge.ToNode), InOutCache))
244 Вызывает InOutCache.Add(Component, MaxDepth + 1)
245 Возвращает MaxDepth + 1
```

<a id="sym-1469555"></a>

## UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 248 · function

```
void UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer() const
```

AST · строки 248–591

```
250 Операция — using FCommand = FMutualInclusivityGraphCommandBuffer::FCommand;
251 Операция — using ECommandType = FMutualInclusivityGraphCommandBuffer::ECommandType;
253 Объявляет — FDirectedGraph Graph;
256 Перебор — for (const TTuple<FComponentTypeID, FIncludePair>& Pair : SimpleIncludes)
258   Перебор — for (FComponentTypeID Dependent : Pair.Value.MandatoryIncludes.Includes)
260     Вызывает Graph.AllocateNode(Dependent.BitIndex())
262   Перебор — for (FComponentTypeID Dependent : Pair.Value.OptionalIncludes.Includes)
264     Вызывает Graph.AllocateNode(Dependent.BitIndex())
267 Перебор — for (const TTuple<FComplexInclusivityFilter, FIncludePair>& Pair : ComplexIncludes)
269   Перебор — for (FComponentTypeID Dependent : Pair.Value.MandatoryIncludes.Includes)
271     Вызывает Graph.AllocateNode(Dependent.BitIndex())
273   Перебор — for (FComponentTypeID Dependent : Pair.Value.OptionalIncludes.Includes)
275     Вызывает Graph.AllocateNode(Dependent.BitIndex())
280 Перебор — for (const TTuple<FComponentTypeID, FIncludePair>& Pair : SimpleIncludes)
282   Если (Graph.IsNodeAllocated(Pair.Key.BitIndex()))
284     Перебор — for (FComponentTypeID Dependent : Pair.Value.MandatoryIncludes.Includes)
286       Вызывает Graph.MakeEdge(Dependent.BitIndex(), Pair.Key.BitIndex())
288     Перебор — for (FComponentTypeID Dependent : Pair.Value.OptionalIncludes.Includes)
290       Вызывает Graph.MakeEdge(Dependent.BitIndex(), Pair.Key.BitIndex())
294 Перебор — for (const TTuple<FComplexInclusivityFilter, FIncludePair>& Pair : ComplexIncludes)
296   Цикл — for (FComponentMaskIterator It(Pair.Key.Mask.Iterate()); It; ++It)
298     Объявляет — FComponentTypeID Predicate = FComponentTypeID::FromBitIndex(It.GetIndex());
299     Если (Graph.IsNodeAllocated(Predicate.BitIndex()))
301       Перебор — for (FComponentTypeID Dependent : Pair.Value.MandatoryIncludes.Includes)
303         Вызывает Graph.MakeEdge(Dependent.BitIndex(), Predicate.BitIndex())
305       Перебор — for (FComponentTypeID Dependent : Pair.Value.OptionalIncludes.Includes)
307         Вызывает Graph.MakeEdge(Dependent.BitIndex(), Predicate.BitIndex())
313 Если (!ensureMsgf(!Graph.IsCyclic(), TEXT("Mutual component inclusion graph is cyclic! See log for graph output.")))
315   Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
317   Объявляет — auto EmitLabel = [=](uint16 NodeID, FStringBuilderBase& OutStringBuilder) { FComponentTypeID ComponentTypeID = FComponentTypeID::FromBitIndex(NodeID); const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(ComponentTypeID); #if UE_MOVIESCENE_ENTITY_DEBUG OutStringBuilder.Appendf(TEXT("\t\tnode%d[label=\"%s\"];\n"), ComponentTypeID.BitIndex(), *ComponentTypeInfo.DebugInfo->DebugName); #else OutStringBuilder.Appendf(TEXT("\t\tnode%d[label=\"%d\"];\n"), ComponentTypeID.BitIndex(), ComponentTypeID.BitIndex()); #endif };
329   Объявляет — FDirectedGraphStringParameters Parameters{ TEXT("Mutual Includes") };
330   Вызывает UE_LOGF(LogMovieScene, Warning, "Printing Graph: \n %ls", *Graph.ToString(Parameters, EmitLabel))
334 Объявляет — TMap<FComponentTypeID, int32> DependencyDepths;
335 Цикл — for (TConstSetBitIterator<> SetBitIter(Graph.GetNodeMask()); SetBitIter; ++SetBitIter)
337   Вызывает FindPrerequisiteChainLength(Graph, FComponentTypeID::FromBitIndex(SetBitIter.GetIndex()), DependencyDepths)
342 Объявляет — TArray<TTuple<FComponentTypeID, int32>> OrderedSimpleInclusion;
343 Перебор — for (const TTuple<FComponentTypeID, FIncludePair>& Pair : SimpleIncludes)
345   Объявляет — const int32* GraphDepth = DependencyDepths.Find(Pair.Key);
347   Вызывает OrderedSimpleInclusion.Add(MakeTuple(Pair.Key, GraphDepth ? *GraphDepth : 0))
349 Вызывает Algo::SortBy(OrderedSimpleInclusion, [](const TTuple<FComponentTypeID, int32>& In){return In.Get<1>();})
353 Объявляет — TArray<TTuple<FComplexInclusivityFilter, int32>> OrderedComplexInclusion;
354 Перебор — for (const TTuple<FComplexInclusivityFilter, FIncludePair>& Pair : ComplexIncludes)
356   Объявляет — int32 Depth = 0;
357   Цикл — for (FComponentMaskIterator It(Pair.Key.Mask.Iterate()); It; ++It)
359     Объявляет — FComponentTypeID Predicate = FComponentTypeID::FromBitIndex(It.GetIndex());
360     Если (const int32* GraphDepth = DependencyDepths.Find(Predicate))
362       Записывает в Depth значение FMath::Max(Depth, *GraphDepth)
366   Вызывает OrderedComplexInclusion.Add(MakeTuple(Pair.Key, Depth))
368 Вызывает Algo::SortBy(OrderedComplexInclusion, [](const TTuple<FComplexInclusivityFilter, int32>& In){return In.Get<1>();})
371 Вызывает CommandBuffer.Commands.Empty()
373 Объявляет — int32 SimpleIndex = 0;
374 Объявляет — int32 ComplexIndex = 0;
376 Объявляет — int32 LastTypeIndex = INDEX_NONE;
377 Объявляет — EMutuallyInclusiveComponentType CurrentType = EMutuallyInclusiveComponentType::All;
379 Объявляет — auto EmitTypeCommand = [this, &LastTypeIndex, &CurrentType](EMutuallyInclusiveComponentType Type) { // Emit a type command if this is a different type from the last one added if (Type != CurrentType) { if (LastTypeIndex != INDEX_NONE) { this->CommandBuffer.Commands[LastTypeIndex].Type.ShortCircuitIndex = this->CommandBuffer.Commands.Num(); } LastTypeIndex = this->CommandBuffer.Commands.Num(); // Add the type command - we will populate the ShortCircuitIndex later this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FTypeCommand{ 0, Type }); CurrentType = Type; } };
399 Объявляет — auto AddSimpleCommand = [this, &EmitTypeCommand](FComponentTypeID PredicateComponent, const FIncludes& Dependencies, EMutuallyInclusiveComponentType Type) { // Emit a type command if this is a different type from the last one added EmitTypeCommand(Type); // If the match fails, skip the match command and the includes const int32 NumPredicateComponents = 1; const int32 NumIncludeComponents = Dependencies.Includes.Num(); const int32 NumInitializers = Dependencies.Initializers.Num(); const uint16 ShortCircuitIndex = static_cast<uint16>(this->CommandBuffer.Commands.Num() + NumPredicateComponents + NumIncludeComponents + NumInitializers); // Use a simple command if possible to reduce the size of the array if (NumIncludeComponents == 1 && NumInitializers == 0) { this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FSimpleCommand{ PredicateComponent, Dependencies.Includes[0] }); } else { this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FMatchCommand{ PredicateComponent, ShortCircuitIndex }, EComplexInclusivityFilterMode::AllOf); for (FComponentTypeID Dependency : Dependencies.Includes) { this->CommandBuffer.Commands.Add(FMutualInclusivityGraphCommandBuffer::FIncludeCommand{ Dependency }); } for (const TUniquePtr<IMutualComponentInitializer>& Initializer : Dependencies.Initializers) { this->CommandBuffer.Commands.Add(FMutualInclusivityGraphCommandBuffer::FInitializeCommand{ Initializer.Get() }); } } };
437 Объявляет — auto AddSimpleCommands = [this, &AddSimpleCommand](FComponentTypeID Predicate) { const FIncludePair* Includes = this->SimpleIncludes.Find(Predicate); if (Includes) { // Handle mandatory includes first if (Includes->MandatoryIncludes.Includes.Num() != 0) { AddSimpleCommand(Predicate, Includes->MandatoryIncludes, EMutuallyInclusiveComponentType::Mandatory); } if (Includes->OptionalIncludes.Includes.Num() != 0) { AddSimpleCommand(Predicate, Includes->OptionalIncludes, EMutuallyInclusiveComponentType::Optional); } } };
453 Объявляет — auto AddComplexCommand = [this, &EmitTypeCommand](const FComplexInclusivityFilter& Predicate, const FIncludes& Dependencies, EMutuallyInclusiveComponentType Type) { // Emit a type command if this is a different type from the last one added EmitTypeCommand(Type); // If the match fails, skip the match command and the includes const int32 NumPredicateComponents = Predicate.Mask.NumComponents(); const int32 NumInitializers = Dependencies.Initializers.Num(); if (Predicate.Mode == EComplexInclusivityFilterMode::AnyOf) { // The AllOf command is a stream of matches that jump to the start of the includes on success, // followed by a shortcircuit that skips the includes if it is reached const uint16 IncludeStartIndex = static_cast<uint16>(this->CommandBuffer.Commands.Num() + NumPredicateComponents + 1); const uint16 ShortCircuitIndex = static_cast<uint16>(IncludeStartIndex + Dependencies.Includes.Num() + NumInitializers); for (FComponentMaskIterator It(Predicate.Mask.Iterate()); It; ++It) { FComponentTypeID PredicateComponent = FComponentTypeID::FromBitIndex(It.GetIndex()); this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FMatchCommand{ PredicateComponent, IncludeStartIndex }, Predicate.Mode); } this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FShortCircuitCommand{ ShortCircuitIndex }); } else { // The Any command is a stream of matches that skip to the end of the command on failure const uint16 ShortCircuitIndex = static_cast<uint16>(this->CommandBuffer.Commands.Num() + NumPredicateComponents + Dependencies.Includes.Num() + NumInitializers); for (FComponentMaskIterator It(Predicate.Mask.Iterate()); It; ++It) { FComponentTypeID PredicateComponent = FComponentTypeID::FromBitIndex(It.GetIndex()); this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FMatchCommand{ PredicateComponent, ShortCircuitIndex }, Predicate.Mode); } } // Add includes for (FComponentTypeID Dependency : Dependencies.Includes) { this->CommandBuffer.Commands.Add(FMutualInclusivityGraphCommandBuffer::FIncludeCommand{ Dependency }); } // Add custom initializers for (const TUniquePtr<IMutualComponentInitializer>& Initializer : Dependencies.Initializers) { this->CommandBuffer.Commands.Add(FMutualInclusivityGraphCommandBuffer::FInitializeCommand{ Initializer.Get() }); } };
511 Объявляет — auto AddComplexCommands = [this, &AddComplexCommand](const FComplexInclusivityFilter& Predicate) { const FIncludePair* Includes = this->ComplexIncludes.Find(Predicate); if (Includes) { // Handle mandatory includes first if (Includes->MandatoryIncludes.Includes.Num() != 0) { AddComplexCommand(Predicate, Includes->MandatoryIncludes, EMutuallyInclusiveComponentType::Mandatory); } if (Includes->OptionalIncludes.Includes.Num() != 0) { AddComplexCommand(Predicate, Includes->OptionalIncludes, EMutuallyInclusiveComponentType::Optional); } } };
529 Цикл с условием — while (SimpleIndex < OrderedSimpleInclusion.Num() || ComplexIndex < OrderedComplexInclusion.Num())
531   Объявляет — const bool bHasSimple = SimpleIndex < OrderedSimpleInclusion.Num();
532   Объявляет — const bool bHasComplex = ComplexIndex < OrderedComplexInclusion.Num();
534   Если (bHasSimple && bHasComplex)
537     Объявляет — const int32 SimpleOrder = OrderedSimpleInclusion[SimpleIndex].Get<1>();
538     Объявляет — const int32 ComplexOrder = OrderedComplexInclusion[ComplexIndex].Get<1>();
540     Если (SimpleOrder <= ComplexOrder)
542       Цикл с условием — while (SimpleIndex < OrderedSimpleInclusion.Num() && OrderedSimpleInclusion[SimpleIndex].Get<1>() == SimpleOrder)
544         Объявляет — FComponentTypeID Predicate = OrderedSimpleInclusion[SimpleIndex].Get<0>();
545         Вызывает AddSimpleCommands(Predicate)
547         Операция — ++SimpleIndex
550     Иначе
552       Цикл с условием — while (ComplexIndex < OrderedComplexInclusion.Num() && OrderedComplexInclusion[ComplexIndex].Get<1>() == ComplexOrder)
554         Объявляет — const FComplexInclusivityFilter& Predicate = OrderedComplexInclusion[ComplexIndex].Get<0>();
555         Вызывает AddComplexCommands(Predicate)
557         Операция — ++ComplexIndex
561   Иначе
561     Если (bHasSimple)
563       Цикл с условием — while (SimpleIndex < OrderedSimpleInclusion.Num())
565         Объявляет — FComponentTypeID Predicate = OrderedSimpleInclusion[SimpleIndex].Get<0>();
566         Вызывает AddSimpleCommands(Predicate)
568         Операция — ++SimpleIndex
571     Иначе
573       Цикл с условием — while (ComplexIndex < OrderedComplexInclusion.Num())
575         Объявляет — const FComplexInclusivityFilter& Predicate = OrderedComplexInclusion[ComplexIndex].Get<0>();
576         Вызывает AddComplexCommands(Predicate)
578         Операция — ++ComplexIndex
584 Если (LastTypeIndex != INDEX_NONE)
586   Записывает в CommandBuffer.Commands[LastTypeIndex].Type.ShortCircuitIndex значение CommandBuffer.Commands.Num()
589 Записывает в bCommandBufferInvalidated значение false
590 Вызывает CommandBuffer.CheckInvariants()
```

<a id="sym-1469556"></a>

## UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0202

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 318 · function

```
UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0202(uint16 NodeID, FStringBuilderBase& OutStringBuilder)
```

Лямбда AST · строки 318–327

```
317 Захват лямбды — [=]
319 Объявляет — FComponentTypeID ComponentTypeID = FComponentTypeID::FromBitIndex(NodeID);
321 Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(ComponentTypeID);
322 Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
323   Вызывает OutStringBuilder.Appendf(TEXT("\t\tnode%d[label=\"%s\"];\n"), ComponentTypeID.BitIndex(), *ComponentTypeInfo.DebugInfo->DebugName)
324   Ветка препроцессора — #else
325     Вызывает OutStringBuilder.Appendf(TEXT("\t\tnode%d[label=\"%d\"];\n"), ComponentTypeID.BitIndex(), ComponentTypeID.BitIndex())
```

<a id="sym-1469557"></a>

## UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0302

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 349 · function

```
UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0302(const TTuple<FComponentTypeID, int32>& In)
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — []
349 Возвращает In.Get<1>()
```

<a id="sym-1469558"></a>

## UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0402

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 368 · function

```
UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0402(const TTuple<FComplexInclusivityFilter, int32>& In)
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — []
368 Возвращает In.Get<1>()
```

<a id="sym-1469559"></a>

## UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0502

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 380 · function

```
UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0502(EMutuallyInclusiveComponentType Type)
```

Лямбда AST · строки 380–397

```
379 Захват лямбды — [this, &LastTypeIndex, &CurrentType]
382 Если (Type != CurrentType)
384   Если (LastTypeIndex != INDEX_NONE)
386     Записывает в this->CommandBuffer.Commands[LastTypeIndex].Type.ShortCircuitIndex значение this->CommandBuffer.Commands.Num()
389   Записывает в LastTypeIndex значение this->CommandBuffer.Commands.Num()
391   Вызывает this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FTypeCommand{ 0, Type })
395   Записывает в CurrentType значение Type
```

<a id="sym-1469560"></a>

## UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0602

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 400 · function

```
UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0602(FComponentTypeID PredicateComponent, const FIncludes& Dependencies, EMutuallyInclusiveComponentType Type)
```

Лямбда AST · строки 400–435

```
399 Захват лямбды — [this, &EmitTypeCommand]
402 Вызывает EmitTypeCommand(Type)
405 Объявляет — const int32 NumPredicateComponents = 1;
406 Объявляет — const int32 NumIncludeComponents = Dependencies.Includes.Num();
407 Объявляет — const int32 NumInitializers = Dependencies.Initializers.Num();
408 Объявляет — const uint16 ShortCircuitIndex = static_cast<uint16>(this->CommandBuffer.Commands.Num() + NumPredicateComponents + NumIncludeComponents + NumInitializers);
411 Если (NumIncludeComponents == 1 && NumInitializers == 0)
413   Вызывает this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FSimpleCommand{ PredicateComponent, Dependencies.Includes[0] })
418 Иначе
420   Вызывает this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FMatchCommand{ PredicateComponent, ShortCircuitIndex }, EComplexInclusivityFilterMode::AllOf)
425   Перебор — for (FComponentTypeID Dependency : Dependencies.Includes)
427     Вызывает this->CommandBuffer.Commands.Add(FMutualInclusivityGraphCommandBuffer::FIncludeCommand{ Dependency })
430   Перебор — for (const TUniquePtr<IMutualComponentInitializer>& Initializer : Dependencies.Initializers)
432     Вызывает this->CommandBuffer.Commands.Add(FMutualInclusivityGraphCommandBuffer::FInitializeCommand{ Initializer.Get() })
```

<a id="sym-1469561"></a>

## UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0702

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 438 · function

```
UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0702(FComponentTypeID Predicate)
```

Лямбда AST · строки 438–452

```
437 Захват лямбды — [this, &AddSimpleCommand]
439 Объявляет — const FIncludePair* Includes = this->SimpleIncludes.Find(Predicate);
440 Если (Includes)
443   Если (Includes->MandatoryIncludes.Includes.Num() != 0)
445     Вызывает AddSimpleCommand(Predicate, Includes->MandatoryIncludes, EMutuallyInclusiveComponentType::Mandatory)
447   Если (Includes->OptionalIncludes.Includes.Num() != 0)
449     Вызывает AddSimpleCommand(Predicate, Includes->OptionalIncludes, EMutuallyInclusiveComponentType::Optional)
```

<a id="sym-1469562"></a>

## UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0802

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 454 · function

```
UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0802(const FComplexInclusivityFilter& Predicate, const FIncludes& Dependencies, EMutuallyInclusiveComponentType Type)
```

Лямбда AST · строки 454–510

```
453 Захват лямбды — [this, &EmitTypeCommand]
456 Вызывает EmitTypeCommand(Type)
459 Объявляет — const int32 NumPredicateComponents = Predicate.Mask.NumComponents();
460 Объявляет — const int32 NumInitializers = Dependencies.Initializers.Num();
462 Если (Predicate.Mode == EComplexInclusivityFilterMode::AnyOf)
466   Объявляет — const uint16 IncludeStartIndex = static_cast<uint16>(this->CommandBuffer.Commands.Num() + NumPredicateComponents + 1);
467   Объявляет — const uint16 ShortCircuitIndex = static_cast<uint16>(IncludeStartIndex + Dependencies.Includes.Num() + NumInitializers);
469   Цикл — for (FComponentMaskIterator It(Predicate.Mask.Iterate()); It; ++It)
471     Объявляет — FComponentTypeID PredicateComponent = FComponentTypeID::FromBitIndex(It.GetIndex());
473     Вызывает this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FMatchCommand{ PredicateComponent, IncludeStartIndex }, Predicate.Mode)
479   Вызывает this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FShortCircuitCommand{ ShortCircuitIndex })
483 Иначе
486   Объявляет — const uint16 ShortCircuitIndex = static_cast<uint16>(this->CommandBuffer.Commands.Num() + NumPredicateComponents + Dependencies.Includes.Num() + NumInitializers);
488   Цикл — for (FComponentMaskIterator It(Predicate.Mask.Iterate()); It; ++It)
490     Объявляет — FComponentTypeID PredicateComponent = FComponentTypeID::FromBitIndex(It.GetIndex());
492     Вызывает this->CommandBuffer.Commands.Emplace(FMutualInclusivityGraphCommandBuffer::FMatchCommand{ PredicateComponent, ShortCircuitIndex }, Predicate.Mode)
500 Перебор — for (FComponentTypeID Dependency : Dependencies.Includes)
502   Вызывает this->CommandBuffer.Commands.Add(FMutualInclusivityGraphCommandBuffer::FIncludeCommand{ Dependency })
506 Перебор — for (const TUniquePtr<IMutualComponentInitializer>& Initializer : Dependencies.Initializers)
508   Вызывает this->CommandBuffer.Commands.Add(FMutualInclusivityGraphCommandBuffer::FInitializeCommand{ Initializer.Get() })
```

<a id="sym-1469563"></a>

## UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0902

Source/Runtime/MovieScene/Private/MovieSceneMutualComponentInclusivity.cpp, строка 512 · function

```
UE::MovieScene::FMutualInclusivityGraph::ReconstructCommandBuffer::__anondf66e72c0902(const FComplexInclusivityFilter& Predicate)
```

Лямбда AST · строки 512–526

```
511 Захват лямбды — [this, &AddComplexCommand]
513 Объявляет — const FIncludePair* Includes = this->ComplexIncludes.Find(Predicate);
514 Если (Includes)
517   Если (Includes->MandatoryIncludes.Includes.Num() != 0)
519     Вызывает AddComplexCommand(Predicate, Includes->MandatoryIncludes, EMutuallyInclusiveComponentType::Mandatory)
521   Если (Includes->OptionalIncludes.Includes.Num() != 0)
523     Вызывает AddComplexCommand(Predicate, Includes->OptionalIncludes, EMutuallyInclusiveComponentType::Optional)
```

<a id="sym-1469564"></a>

## UMovieSceneNameableTrack::SetDisplayName

Source/Runtime/MovieScene/Private/MovieSceneNameableTrack.cpp, строка 16 · function

```
void UMovieSceneNameableTrack::SetDisplayName(const FText & NewDisplayName)
```

AST · строки 16–27

```
18 Если (NewDisplayName.EqualTo(DisplayName))
20   Завершает вызов без значения
23 Вызывает SetFlags(RF_Transactional)
24 Вызывает Modify()
26 Записывает в DisplayName значение NewDisplayName
```

<a id="sym-1469565"></a>

## UMovieSceneNameableTrack::SetTrackRowDisplayName

Source/Runtime/MovieScene/Private/MovieSceneNameableTrack.cpp, строка 29 · function

```
void UMovieSceneNameableTrack::SetTrackRowDisplayName(const FText & NewDisplayName,int32 TrackRowIndex)
```

AST · строки 29–45

```
31 Если (TrackRowIndex >= TrackRowDisplayNames.Num())
33   Вызывает TrackRowDisplayNames.AddDefaulted(TrackRowIndex+1)
36 Если (NewDisplayName.EqualTo(TrackRowDisplayNames[TrackRowIndex]))
38   Завершает вызов без значения
41 Вызывает SetFlags(RF_Transactional)
42 Вызывает Modify()
44 Записывает в TrackRowDisplayNames[TrackRowIndex] значение NewDisplayName
```

<a id="sym-1469566"></a>

## UMovieSceneNameableTrack::ValidateDisplayName

Source/Runtime/MovieScene/Private/MovieSceneNameableTrack.cpp, строка 47 · function

```
bool UMovieSceneNameableTrack::ValidateDisplayName(const FText & NewDisplayName,FText & OutErrorMessage) const
```

AST · строки 47–60

```
49 Если (NewDisplayName.IsEmpty())
51   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_LeftBlank", "Labels cannot be left blank")
52   Возвращает false
54 Иначе
54   Если (NewDisplayName.ToString().Len() >= NAME_SIZE)
56     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameFailed_TooLong", "Names must be less than {0} characters long"), NAME_SIZE)
57     Возвращает false
59 Возвращает true
```

<a id="sym-1469567"></a>

## UMovieSceneNameableTrack::GetDisplayName

Source/Runtime/MovieScene/Private/MovieSceneNameableTrack.cpp, строка 70 · function

```
FText UMovieSceneNameableTrack::GetDisplayName() const
```

AST · строки 70–78

```
72 Если (DisplayName.IsEmpty())
74   Возвращает GetDefaultDisplayName()
77 Возвращает DisplayName
```

<a id="sym-1469568"></a>

## UMovieSceneNameableTrack::GetTrackRowDisplayName

Source/Runtime/MovieScene/Private/MovieSceneNameableTrack.cpp, строка 80 · function

```
FText UMovieSceneNameableTrack::GetTrackRowDisplayName(int32 TrackRowIndex) const
```

AST · строки 80–88

```
82 Если (TrackRowIndex < TrackRowDisplayNames.Num() && !TrackRowDisplayNames[TrackRowIndex].IsEmpty())
84   Возвращает TrackRowDisplayNames[TrackRowIndex]
87 Возвращает GetDisplayName()
```

<a id="sym-1469569"></a>

## UMovieSceneNameableTrack::GetDefaultDisplayName

Source/Runtime/MovieScene/Private/MovieSceneNameableTrack.cpp, строка 90 · function

```
FText UMovieSceneNameableTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UnnamedTrackName", "Unnamed Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает LOCTEXT("UnnamedTrackName", "Unnamed Track")
```

<a id="sym-1469570"></a>

## UMovieSceneNameableTrack::OnRowIndicesChanged

Source/Runtime/MovieScene/Private/MovieSceneNameableTrack.cpp, строка 95 · function

```
void UMovieSceneNameableTrack::OnRowIndicesChanged(const TMap<int32,int32> & NewToOldRowIndices)
```

AST · строки 95–112

```
97 Вызывает Super::OnRowIndicesChanged(NewToOldRowIndices)
99 Объявляет — TArray<FText> OriginalTrackRowDisplayNames = TrackRowDisplayNames;
101 Вызывает Modify()
102 Вызывает TrackRowDisplayNames.Empty()
103 Цикл — for (int32 RowIndex = 0, RowMax = GetMaxRowIndex(); RowIndex <= RowMax; ++RowIndex)
105   Объявляет — const int32* OldIndex = NewToOldRowIndices.Find(RowIndex);
106   Объявляет — int32 RemappedIndex = OldIndex ? *OldIndex : RowIndex;
107   Если (RemappedIndex < OriginalTrackRowDisplayNames.Num())
109     Вызывает TrackRowDisplayNames.Add(OriginalTrackRowDisplayNames[RemappedIndex])
```

<a id="sym-1469571"></a>

## UE::MovieScene::ResolveExternalSequenceID

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 21 · function

```
FMovieSceneSequenceID UE::MovieScene::ResolveExternalSequenceID(FMovieSceneSequenceID SourceSequenceID,int32 RemapSourceParentIndex,FMovieSceneSequenceID TargetSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 21–41

```
23 Вызывает ensureMsgf(RemapSourceParentIndex >= 0, TEXT("Invalid parent index specified"))
25 Если (SourceSequenceID == MovieSceneSequenceID::Root)
27   Возвращает TargetSequenceID
30 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy();
31 Если (!ensureMsgf(Hierarchy, TEXT("Sequence being evaluated as a sub sequence without any hierarchy. This indicates a bug with either the player or the compiled data.")))
33   Возвращает TargetSequenceID
36 Объявляет — using namespace UE::MovieScene;
38 Объявляет — FSubSequencePath PathFromSource(SourceSequenceID, Hierarchy);
39 Вызывает PathFromSource.PopGenerations(RemapSourceParentIndex)
40 Возвращает PathFromSource.ResolveChildSequenceID(TargetSequenceID)
```

<a id="sym-1469572"></a>

## UE::MovieScene::ResolveExternalSequenceID

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 44 · function

```
FMovieSceneSequenceID UE::MovieScene::ResolveExternalSequenceID(FMovieSceneSequenceID SourceSequenceID,int32 RemapSourceParentIndex,FMovieSceneSequenceID TargetSequenceID,const FMovieSceneSequenceHierarchy * Hierarchy)
```

AST · строки 44–63

```
46 Вызывает ensureMsgf(RemapSourceParentIndex >= 0, TEXT("Invalid parent index specified"))
48 Если (SourceSequenceID == MovieSceneSequenceID::Root)
50   Возвращает TargetSequenceID
53 Если (!ensureMsgf(Hierarchy, TEXT("Sequence being evaluated as a sub sequence without any hierarchy. This indicates a bug with either the player or the compiled data.")))
55   Возвращает TargetSequenceID
58 Объявляет — using namespace UE::MovieScene;
60 Объявляет — FSubSequencePath PathFromSource(SourceSequenceID, Hierarchy);
61 Вызывает PathFromSource.PopGenerations(RemapSourceParentIndex)
62 Возвращает PathFromSource.ResolveChildSequenceID(TargetSequenceID)
```

<a id="sym-1469573"></a>

## UE::MovieScene::FRelativeObjectBindingID::FRelativeObjectBindingID

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 66 · function

```
UE::MovieScene::FRelativeObjectBindingID::FRelativeObjectBindingID(FMovieSceneSequenceID SourceSequenceID,FMovieSceneSequenceID TargetSequenceID,const FGuid & TargetGuid,UMovieSceneSequence * RootSequence)
```

AST · строки 66–74

```
68 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = UMovieSceneCompiledDataManager::GetPrecompiledData();
70 Объявляет — FMovieSceneSequenceHierarchy TempHierarchy;
71 Вызывает UMovieSceneCompiledDataManager::CompileHierarchy(RootSequence, &TempHierarchy, EMovieSceneServerClientMask::All)
73 Вызывает ConstructInternal(SourceSequenceID, TargetSequenceID, TargetGuid, &TempHierarchy)
```

<a id="sym-1469574"></a>

## UE::MovieScene::FRelativeObjectBindingID::FRelativeObjectBindingID

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 77 · function

```
UE::MovieScene::FRelativeObjectBindingID::FRelativeObjectBindingID(FMovieSceneSequenceID SourceSequenceID,FMovieSceneSequenceID TargetSequenceID,const FGuid & TargetGuid,IMovieScenePlayer & Player)
```

AST · строки 77–80

```
79 Вызывает ConstructInternal(SourceSequenceID, TargetSequenceID, TargetGuid, Player.GetSharedPlaybackState()->GetHierarchy())
```

<a id="sym-1469575"></a>

## UE::MovieScene::FRelativeObjectBindingID::FRelativeObjectBindingID

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 82 · function

```
UE::MovieScene::FRelativeObjectBindingID::FRelativeObjectBindingID(FMovieSceneSequenceID SourceSequenceID,FMovieSceneSequenceID TargetSequenceID,const FGuid & TargetGuid,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 82–85

```
84 Вызывает ConstructInternal(SourceSequenceID, TargetSequenceID, TargetGuid, SharedPlaybackState->GetHierarchy())
```

<a id="sym-1469576"></a>

## UE::MovieScene::FRelativeObjectBindingID::FRelativeObjectBindingID

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 88 · function

```
UE::MovieScene::FRelativeObjectBindingID::FRelativeObjectBindingID(FMovieSceneSequenceID SourceSequenceID,FMovieSceneSequenceID TargetSequenceID,const FGuid & TargetGuid,const FMovieSceneSequenceHierarchy * Hierarchy)
```

Передаёт управление ConstructInternal с аргументами SourceSequenceID, TargetSequenceID, TargetGuid, Hierarchy. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает ConstructInternal(SourceSequenceID, TargetSequenceID, TargetGuid, Hierarchy)
```

<a id="sym-1469577"></a>

## UE::MovieScene::FRelativeObjectBindingID::ConstructInternal

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 93 · function

```
void UE::MovieScene::FRelativeObjectBindingID::ConstructInternal(FMovieSceneSequenceID SourceSequenceID,FMovieSceneSequenceID TargetSequenceID,const FGuid & TargetGuid,const FMovieSceneSequenceHierarchy * Hierarchy)
```

AST · строки 93–103

```
95 Объявляет — FSubSequencePath PathFromOwner(SourceSequenceID, Hierarchy);
96 Объявляет — FSubSequencePath PathFromTarget(TargetSequenceID, Hierarchy);
98 Объявляет — FMovieSceneSequenceID CommonParent = FSubSequencePath::FindCommonParent(PathFromOwner, PathFromTarget);
100 Записывает в Guid значение TargetGuid
101 Записывает в SequenceID значение PathFromTarget.MakeLocalSequenceID(CommonParent)
102 Записывает в ResolveParentIndex значение PathFromOwner.NumGenerationsFromLeaf(CommonParent)
```

<a id="sym-1469578"></a>

## UE::MovieScene::FFixedObjectBindingID::ConvertToRelative

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 105 · function

```
FRelativeObjectBindingID UE::MovieScene::FFixedObjectBindingID::ConvertToRelative(FMovieSceneSequenceID SourceSequenceID,IMovieScenePlayer & InPlayer) const
```

AST · строки 105–108

```
107 Возвращает ConvertToRelative(SourceSequenceID, InPlayer.GetSharedPlaybackState())
```

<a id="sym-1469579"></a>

## UE::MovieScene::FFixedObjectBindingID::ConvertToRelative

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 110 · function

```
FRelativeObjectBindingID UE::MovieScene::FFixedObjectBindingID::ConvertToRelative(FMovieSceneSequenceID SourceSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

Возвращает результат FRelativeObjectBindingID с аргументами SourceSequenceID, SequenceID, Guid, SharedPlaybackState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает FRelativeObjectBindingID(SourceSequenceID, SequenceID, Guid, SharedPlaybackState)
```

<a id="sym-1469580"></a>

## UE::MovieScene::FFixedObjectBindingID::ConvertToRelative

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 115 · function

```
FRelativeObjectBindingID UE::MovieScene::FFixedObjectBindingID::ConvertToRelative(FMovieSceneSequenceID SourceSequenceID,const FMovieSceneSequenceHierarchy * Hierarchy) const
```

Возвращает результат FRelativeObjectBindingID с аргументами SourceSequenceID, SequenceID, Guid, Hierarchy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FRelativeObjectBindingID(SourceSequenceID, SequenceID, Guid, Hierarchy)
```

<a id="sym-1469581"></a>

## FMovieSceneObjectBindingID::PostSerialize

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 129 · function

```
void FMovieSceneObjectBindingID::PostSerialize(const FArchive & Ar)
```

AST · строки 129–136

```
131 Если (Space_DEPRECATED != EMovieSceneObjectBindingSpace::Unused)
133   Записывает в ResolveParentIndex значение (Space_DEPRECATED == EMovieSceneObjectBindingSpace::Local) ? 0 : FixedRootSequenceParentIndex
134   Записывает в Space_DEPRECATED значение EMovieSceneObjectBindingSpace::Unused
```

<a id="sym-1469582"></a>

## FMovieSceneObjectBindingID::ResolveSequenceID

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 140 · function

```
FMovieSceneSequenceID FMovieSceneObjectBindingID::ResolveSequenceID(FMovieSceneSequenceID LocalSequenceID,IMovieScenePlayer & Player) const
```

AST · строки 140–143

```
142 Возвращает ResolveSequenceID(LocalSequenceID, Player.GetSharedPlaybackState())
```

<a id="sym-1469583"></a>

## FMovieSceneObjectBindingID::ResolveSequenceID

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 145 · function

```
FMovieSceneSequenceID FMovieSceneObjectBindingID::ResolveSequenceID(FMovieSceneSequenceID LocalSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 145–155

```
147 Объявляет — FMovieSceneSequenceID TargetSequenceID = FMovieSceneSequenceID(SequenceID);
149 Если (ResolveParentIndex == FixedRootSequenceParentIndex)
151   Возвращает TargetSequenceID
154 Возвращает UE::MovieScene::ResolveExternalSequenceID(LocalSequenceID, ResolveParentIndex, TargetSequenceID, SharedPlaybackState)
```

<a id="sym-1469584"></a>

## FMovieSceneObjectBindingID::ResolveSequenceID

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 157 · function

```
FMovieSceneSequenceID FMovieSceneObjectBindingID::ResolveSequenceID(FMovieSceneSequenceID LocalSequenceID,const FMovieSceneSequenceHierarchy * Hierarchy) const
```

AST · строки 157–168

```
159 Объявляет — FMovieSceneSequenceID TargetSequenceID = FMovieSceneSequenceID(SequenceID);
161 Если (ResolveParentIndex == FixedRootSequenceParentIndex)
163   Возвращает TargetSequenceID
166 Возвращает UE::MovieScene::ResolveExternalSequenceID(LocalSequenceID, ResolveParentIndex, TargetSequenceID, Hierarchy)
```

<a id="sym-1469585"></a>

## FMovieSceneObjectBindingID::ResolveToFixed

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 169 · function

```
UE::MovieScene::FFixedObjectBindingID FMovieSceneObjectBindingID::ResolveToFixed(FMovieSceneSequenceID RuntimeSequenceID,IMovieScenePlayer & Player) const
```

AST · строки 169–172

```
171 Возвращает ResolveToFixed(RuntimeSequenceID, Player.GetSharedPlaybackState())
```

<a id="sym-1469586"></a>

## FMovieSceneObjectBindingID::ResolveToFixed

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 174 · function

```
UE::MovieScene::FFixedObjectBindingID FMovieSceneObjectBindingID::ResolveToFixed(FMovieSceneSequenceID RuntimeSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 174–190

```
176 Объявляет — FMovieSceneSequenceID ThisSequenceID = FMovieSceneSequenceID(SequenceID);
178 Если (ResolveParentIndex == FixedRootSequenceParentIndex)
180   Возвращает UE::MovieScene::FFixedObjectBindingID(Guid, ThisSequenceID)
182 Иначе
182   Если (ensure(RuntimeSequenceID != MovieSceneSequenceID::Invalid))
184     Записывает в ThisSequenceID значение UE::MovieScene::ResolveExternalSequenceID(RuntimeSequenceID, ResolveParentIndex, ThisSequenceID, SharedPlaybackState)
186     Возвращает UE::MovieScene::FFixedObjectBindingID(Guid, ThisSequenceID)
189 Возвращает UE::MovieScene::FFixedObjectBindingID(Guid, MovieSceneSequenceID::Invalid)
```

<a id="sym-1469587"></a>

## FMovieSceneObjectBindingID::ResolveBoundObjects

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 192 · function

```
TArrayView<TWeakObjectPtr<>> FMovieSceneObjectBindingID::ResolveBoundObjects(FMovieSceneSequenceID LocalSequenceID,IMovieScenePlayer & Player) const
```

AST · строки 192–195

```
194 Возвращает ResolveBoundObjects(LocalSequenceID, Player.GetSharedPlaybackState())
```

<a id="sym-1469588"></a>

## FMovieSceneObjectBindingID::ResolveBoundObjects

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 197 · function

```
TArrayView<TWeakObjectPtr<>> FMovieSceneObjectBindingID::ResolveBoundObjects(FMovieSceneSequenceID LocalSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 197–209

```
199 Если (IsValid())
201   Если (FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
203     Объявляет — FMovieSceneSequenceID ResolvedSequenceID = ResolveSequenceID(LocalSequenceID, SharedPlaybackState);
204     Возвращает State->FindBoundObjects(Guid, ResolvedSequenceID, SharedPlaybackState)
208 Возвращает TArrayView<TWeakObjectPtr<>>()
```

<a id="sym-1469589"></a>

## FMovieSceneObjectBindingID::ResolveBoundObjects

Source/Runtime/MovieScene/Private/MovieSceneObjectBindingID.cpp, строка 211 · function

```
TArrayView<TWeakObjectPtr<>> FMovieSceneObjectBindingID::ResolveBoundObjects(const UE::MovieScene::FSequenceInstance & SequenceInstance) const
```

AST · строки 211–219

```
213 Если (IsValid())
215   Возвращает ResolveBoundObjects(SequenceInstance.GetSequenceID(), SequenceInstance.GetSharedPlaybackState())
218 Возвращает TArrayView<TWeakObjectPtr<>>()
```

<a id="sym-1469590"></a>

## UE::MovieScene::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 31 · function

```
UE::MovieScene::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY(FPlayerIndexPlaybackCapability)
```

Границы Ctags · строки 31–40

```
35 Если (FPlayerIndexPlaybackCapability* Cap = Owner->FindCapability<FPlayerIndexPlaybackCapability>())
37   Возвращает IMovieScenePlayer::Get(Cap->PlayerIndex)
39 Возвращает nullptr
```

<a id="sym-1469591"></a>

## UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayerIndex

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 42 · function

```
uint16 UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayerIndex(TSharedRef<const FSharedPlaybackState> Owner)
```

AST · строки 42–49

```
44 Если (FPlayerIndexPlaybackCapability* Cap = Owner->FindCapability<FPlayerIndexPlaybackCapability>())
46   Возвращает Cap->PlayerIndex
48 Возвращает (uint16)-1
```

<a id="sym-1469592"></a>

## UE::MovieScene::TrackPlaybackClient

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 52 · prototype

```
void UE::MovieScene::TrackPlaybackClient(const TSharedRef<FSharedPlaybackState> & InSharedPlaybackState,IMovieScenePlaybackClient * InClient)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469541)

Комментарий исходника

```
Defined in MovieSceneModule.cpp, which owns the tracker.
```

<a id="sym-1469593"></a>

## UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 57 · function

```
UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY(IMovieScenePlaybackClient)
```

Границы Ctags · строки 57–70

```
63 Объявляет — UE::TWriteScopeLock ScopeLock(UE::MovieScene::GGlobalPlayerRegistryLock);
65 Вызывает UE::MovieScene::GGlobalPlayerRegistry.Shrink()
66 Записывает в UniqueIndex значение UE::MovieScene::GGlobalPlayerRegistry.Add(this)
68 Вызывает UE::MovieScene::GGlobalPlayerUpdateFlags.PadToNum(UniqueIndex + 1, false)
69 Записывает в UE::MovieScene::GGlobalPlayerUpdateFlags[UniqueIndex] значение 0
```

<a id="sym-1469594"></a>

## IMovieScenePlayer::~IMovieScenePlayer

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 74 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS IMovieScenePlayer::~IMovieScenePlayer()
```

AST · строки 74–80

```
76 Объявляет — UE::TWriteScopeLock ScopeLock(UE::MovieScene::GGlobalPlayerRegistryLock);
78 Записывает в UE::MovieScene::GGlobalPlayerUpdateFlags[UniqueIndex] значение 0
79 Вызывает UE::MovieScene::GGlobalPlayerRegistry.RemoveAt(UniqueIndex, 1)
```

<a id="sym-1469595"></a>

## IMovieScenePlayer::Get

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 83 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS IMovieScenePlayer * IMovieScenePlayer::Get(uint16 InUniqueIndex)
```

AST · строки 83–88

```
85 Объявляет — UE::TReadScopeLock ScopeLock(UE::MovieScene::GGlobalPlayerRegistryLock);
86 Вызывает check(UE::MovieScene::GGlobalPlayerRegistry.IsValidIndex(InUniqueIndex))
87 Возвращает UE::MovieScene::GGlobalPlayerRegistry[InUniqueIndex]
```

<a id="sym-1469596"></a>

## IMovieScenePlayer::Get

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 90 · function

```
void IMovieScenePlayer::Get(TArray<IMovieScenePlayer * > & OutPlayers,bool bOnlyUnstoppedPlayers)
```

AST · строки 90–103

```
92 Объявляет — UE::TReadScopeLock ScopeLock(UE::MovieScene::GGlobalPlayerRegistryLock);
93 Цикл — for (auto It = UE::MovieScene::GGlobalPlayerRegistry.CreateIterator(); It; ++It)
95   Если (IMovieScenePlayer* Player = *It)
97     Если (!bOnlyUnstoppedPlayers || Player->GetPlaybackStatus() != EMovieScenePlayerStatus::Stopped)
99       Вызывает OutPlayers.Add(*It)
```

<a id="sym-1469597"></a>

## IMovieScenePlayer::SetIsEvaluatingFlag

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 105 · function

```
void IMovieScenePlayer::SetIsEvaluatingFlag(uint16 InUniqueIndex,bool bIsUpdating)
```

AST · строки 105–109

```
107 Вызывает check(UE::MovieScene::GGlobalPlayerUpdateFlags.IsValidIndex(InUniqueIndex))
108 Записывает в UE::MovieScene::GGlobalPlayerUpdateFlags[InUniqueIndex] значение bIsUpdating
```

<a id="sym-1469598"></a>

## IMovieScenePlayer::IsEvaluating

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 111 · function

```
bool IMovieScenePlayer::IsEvaluating() const
```

Возвращает результат индексирования UE::MovieScene::GGlobalPlayerUpdateFlags значением UniqueIndex. Проверка допустимости индекса внутри оператора [] зависит от типа UE::MovieScene::GGlobalPlayerUpdateFlags.

AST · строки 111–114

```
113 Возвращает UE::MovieScene::GGlobalPlayerUpdateFlags[UniqueIndex]
```

<a id="sym-1469599"></a>

## IMovieScenePlayer::PopulateUpdateFlags

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 116 · function

```
void IMovieScenePlayer::PopulateUpdateFlags(UE::MovieScene::ESequenceInstanceUpdateFlags & OutFlags)
```

AST · строки 116–121

```
118 Объявляет — using namespace UE::MovieScene;
120 Обновляет OutFlags операцией |= с ESequenceInstanceUpdateFlags::NeedsPreEvaluation | ESequenceInstanceUpdateFlags::NeedsPostEvaluation
```

<a id="sym-1469600"></a>

## IMovieScenePlayer::ResolveBoundObjects

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 123 · function

```
void IMovieScenePlayer::ResolveBoundObjects(const FGuid & InBindingId,FMovieSceneSequenceID SequenceID,UMovieSceneSequence & Sequence,UObject * ResolutionContext,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 123–137

```
129 Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = const_cast<IMovieScenePlayer*>(this)->FindBoundObjects(InBindingId, SequenceID);
130 Перебор — for (TWeakObjectPtr<> BoundObject : BoundObjects)
132   Если (UObject* Obj = BoundObject.Get())
134     Вызывает OutObjects.Add(Obj)
```

<a id="sym-1469601"></a>

## IMovieScenePlayer::ResolveBoundObjects

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 139 · function

```
void IMovieScenePlayer::ResolveBoundObjects(UE::UniversalObjectLocator::FResolveParams & LocatorResolveParams,const FGuid & InBindingId,FMovieSceneSequenceID SequenceID,UMovieSceneSequence & InSequence,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 139–160

```
141 Объявляет — using namespace UE::UniversalObjectLocator;
142 Объявляет — using namespace UE::MovieScene;
144 Объявляет — const IMovieScenePlaybackClient* PlaybackClient = GetPlaybackClient();
146 Объявляет — bool bAllowDefault = PlaybackClient ? PlaybackClient->RetrieveBindingOverrides(InBindingId, SequenceID, OutObjects) : true;
148 Если (bAllowDefault)
150   Если (const FMovieSceneBindingReferences* BindingReferences = InSequence.GetBindingReferences())
152     Объявляет — FMovieSceneBindingResolveParams BindingResolveParams{ &InSequence, InBindingId, SequenceID, LocatorResolveParams.Context };
153     Вызывает BindingReferences->ResolveBinding(BindingResolveParams, LocatorResolveParams, FindSharedPlaybackState(), OutObjects)
155   Иначе
157     Вызывает InSequence.LocateBoundObjects(InBindingId, LocatorResolveParams, FindSharedPlaybackState(), OutObjects)
```

<a id="sym-1469602"></a>

## IMovieScenePlayer::FindBoundObjects

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 162 · function

```
TArrayView<TWeakObjectPtr<>> IMovieScenePlayer::FindBoundObjects(const FGuid & ObjectBindingID,FMovieSceneSequenceIDRef SequenceID)
```

AST · строки 162–173

```
164 Объявляет — using namespace UE::MovieScene;
166 Если (TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = FindSharedPlaybackState())
168   Объявляет — FMovieSceneEvaluationState* ActualState = GetEvaluationState();
169   Возвращает ActualState->FindBoundObjects(ObjectBindingID, SequenceID, SharedPlaybackState.ToSharedRef())
172 Возвращает TArrayView<TWeakObjectPtr<>>()
```

<a id="sym-1469603"></a>

## IMovieScenePlayer::InvalidateCachedData

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 175 · function

```
void IMovieScenePlayer::InvalidateCachedData()
```

AST · строки 175–184

```
177 Объявляет — FMovieSceneRootEvaluationTemplateInstance& Template = GetEvaluationTemplate();
179 Объявляет — UE::MovieScene::FSequenceInstance* RootInstance = Template.FindInstance(MovieSceneSequenceID::Root);
180 Если (RootInstance)
182   Вызывает RootInstance->InvalidateCachedData()
```

<a id="sym-1469604"></a>

## IMovieScenePlayer::FindSharedPlaybackState

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 186 · function

```
TSharedPtr<UE::MovieScene::FSharedPlaybackState> IMovieScenePlayer::FindSharedPlaybackState()
```

AST · строки 186–189

```
188 Возвращает GetEvaluationTemplate().GetSharedPlaybackState()
```

<a id="sym-1469605"></a>

## IMovieScenePlayer::FindSharedPlaybackState

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 191 · function

```
TSharedPtr<const UE::MovieScene::FSharedPlaybackState> IMovieScenePlayer::FindSharedPlaybackState() const
```

AST · строки 191–194

```
193 Возвращает ConstCastSharedPtr<const UE::MovieScene::FSharedPlaybackState>(const_cast<IMovieScenePlayer*>(this)->GetEvaluationTemplate().GetSharedPlaybackState())
```

<a id="sym-1469606"></a>

## IMovieScenePlayer::GetSharedPlaybackState

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 196 · function

```
TSharedRef<UE::MovieScene::FSharedPlaybackState> IMovieScenePlayer::GetSharedPlaybackState()
```

AST · строки 196–200

```
199 Возвращает GetEvaluationTemplate().GetSharedPlaybackState().ToSharedRef()
```

<a id="sym-1469607"></a>

## IMovieScenePlayer::GetSharedPlaybackState

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 202 · function

```
TSharedRef<const UE::MovieScene::FSharedPlaybackState> IMovieScenePlayer::GetSharedPlaybackState() const
```

AST · строки 202–206

```
205 Возвращает ConstCastSharedRef<const UE::MovieScene::FSharedPlaybackState>(const_cast<IMovieScenePlayer*>(this)->GetEvaluationTemplate().GetSharedPlaybackState().ToSharedRef())
```

<a id="sym-1469608"></a>

## IMovieScenePlayer::GetBindingOverride

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 208 · function

```
FMovieSceneEvaluationOperand * IMovieScenePlayer::GetBindingOverride(const FMovieSceneEvaluationOperand & InOperand)
```

AST · строки 208–215

```
210 Если (UE::MovieScene::IStaticBindingOverridesPlaybackCapability* ActualOverrides = GetStaticBindingOverrides())
212   Возвращает ActualOverrides->GetBindingOverride(InOperand)
214 Возвращает nullptr
```

<a id="sym-1469609"></a>

## IMovieScenePlayer::AddBindingOverride

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 217 · function

```
void IMovieScenePlayer::AddBindingOverride(const FMovieSceneEvaluationOperand & InOperand,const FMovieSceneEvaluationOperand & InOverrideOperand)
```

AST · строки 217–223

```
219 Если (UE::MovieScene::IStaticBindingOverridesPlaybackCapability* ActualOverrides = GetStaticBindingOverrides())
221   Вызывает ActualOverrides->AddBindingOverride(InOperand, InOverrideOperand)
```

<a id="sym-1469610"></a>

## IMovieScenePlayer::RemoveBindingOverride

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 225 · function

```
void IMovieScenePlayer::RemoveBindingOverride(const FMovieSceneEvaluationOperand & InOperand)
```

AST · строки 225–231

```
227 Если (UE::MovieScene::IStaticBindingOverridesPlaybackCapability* ActualOverrides = GetStaticBindingOverrides())
229   Вызывает ActualOverrides->RemoveBindingOverride(InOperand)
```

<a id="sym-1469611"></a>

## IMovieScenePlayer::ResetDirectorInstances

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 233 · function

```
void IMovieScenePlayer::ResetDirectorInstances()
```

AST · строки 233–248

```
235 Объявляет — using namespace UE::MovieScene;
237 Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = FindSharedPlaybackState();
238 Если (!SharedPlaybackState)
240   Завершает вызов без значения
243 Объявляет — FSequenceDirectorPlaybackCapability* Cap = SharedPlaybackState->FindCapability<FSequenceDirectorPlaybackCapability>();
244 Если (Cap)
246   Вызывает Cap->ResetDirectorInstances()
```

<a id="sym-1469612"></a>

## IMovieScenePlayer::GetOrCreateDirectorInstance

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 250 · function

```
UObject * IMovieScenePlayer::GetOrCreateDirectorInstance(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceIDRef SequenceID)
```

AST · строки 250–260

```
252 Объявляет — using namespace UE::MovieScene;
254 Объявляет — FSequenceDirectorPlaybackCapability* Cap = SharedPlaybackState->FindCapability<FSequenceDirectorPlaybackCapability>();
255 Если (Cap)
257   Возвращает Cap->GetOrCreateDirectorInstance(SharedPlaybackState, SequenceID)
259 Возвращает nullptr
```

<a id="sym-1469613"></a>

## IMovieScenePlayer::GetEventContexts

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 262 · function

```
TArray<UObject * > IMovieScenePlayer::GetEventContexts() const
```

AST · строки 262–276

```
264 Объявляет — using namespace UE::MovieScene;
267 Объявляет — IMovieScenePlayer* This = const_cast<IMovieScenePlayer*>(this);
268 Если (TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = This->FindSharedPlaybackState())
270   Если (IEventContextsPlaybackCapability* EventContextsCapability = SharedPlaybackState->FindCapability<IEventContextsPlaybackCapability>())
272     Возвращает EventContextsCapability->GetEventContexts()
275 Возвращает TArray<UObject*>()
```

<a id="sym-1469614"></a>

## IMovieScenePlayer::IsDisablingEventTriggers

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 278 · function

```
bool IMovieScenePlayer::IsDisablingEventTriggers(FFrameTime & DisabledUntilTime) const
```

AST · строки 278–292

```
280 Объявляет — using namespace UE::MovieScene;
283 Объявляет — IMovieScenePlayer* This = const_cast<IMovieScenePlayer*>(this);
284 Если (TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = This->FindSharedPlaybackState())
286   Если (FEventTriggerControlPlaybackCapability* TriggerControlCapability = SharedPlaybackState->FindCapability<FEventTriggerControlPlaybackCapability>())
288     Возвращает TriggerControlCapability->IsDisablingEventTriggers(DisabledUntilTime)
291 Возвращает false
```

<a id="sym-1469615"></a>

## IMovieScenePlayer::CreateBinding

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 295 · function

```
FGuid IMovieScenePlayer::CreateBinding(UMovieSceneSequence * InSequence,UObject * InObject)
```

AST · строки 295–302

```
297 Если (InSequence && InObject)
299   Возвращает InSequence->CreatePossessable(InObject)
301 Возвращает FGuid()
```

<a id="sym-1469616"></a>

## IMovieScenePlayer::GetEvaluationState

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 304 · function

```
FMovieSceneEvaluationState * IMovieScenePlayer::GetEvaluationState()
```

AST · строки 304–318

```
306 Объявляет — using namespace UE::MovieScene;
312 Если (TSharedPtr<FSharedPlaybackState> SharedPlaybackState = FindSharedPlaybackState())
314   Возвращает SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>()
317 Возвращает nullptr
```

<a id="sym-1469617"></a>

## IMovieScenePlayer::GetStaticBindingOverrides

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 320 · function

```
UE::MovieScene::IStaticBindingOverridesPlaybackCapability * IMovieScenePlayer::GetStaticBindingOverrides()
```

AST · строки 320–334

```
322 Объявляет — using namespace UE::MovieScene;
328 Если (TSharedPtr<FSharedPlaybackState> SharedPlaybackState = FindSharedPlaybackState())
330   Возвращает SharedPlaybackState->FindCapability<IStaticBindingOverridesPlaybackCapability>()
333 Возвращает nullptr
```

<a id="sym-1469618"></a>

## IMovieScenePlayer::InitializeRootInstance

Source/Runtime/MovieScene/Private/MovieScenePlayer.cpp, строка 336 · function

```
void IMovieScenePlayer::InitializeRootInstance(TSharedRef<UE::MovieScene::FSharedPlaybackState> NewSharedPlaybackState)
```

AST с фрагментами · строки 336–373

```
338 Объявляет — using namespace UE::MovieScene;
340 Вызывает NewSharedPlaybackState->AddCapability<FPlayerIndexPlaybackCapability>(UniqueIndex)
342 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NewSharedPlaybackState->AddCapabilityRaw(&State);
344 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Only add the spawnregister if it is different from the default 'null' register (which does nothing) FMovieSceneSpawnRegister* SpawnRegister = &GetSpawnRegister();
348 Если (SpawnRegister != &IMovieScenePlayer::GetSpawnRegister())
350   Вызывает NewSharedPlaybackState->AddCapabilityRaw(SpawnRegister)
352 Вызывает NewSharedPlaybackState->AddCapabilityRaw((IObjectBindingNotifyPlaybackCapability*)this)
353 Вызывает NewSharedPlaybackState->AddCapabilityRaw(&StaticBindingOverrides)
355 Если (IMovieScenePlaybackClient* PlaybackClient = GetPlaybackClient())
357   Вызывает NewSharedPlaybackState->AddCapabilityRaw(PlaybackClient)
358   Вызывает TrackPlaybackClient(NewSharedPlaybackState, PlaybackClient)
361 Объявляет — UMovieSceneEntitySystemLinker* Linker = NewSharedPlaybackState->GetLinker();
363 Если (ensure(Linker))
365   Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
367   Если (ensure(InstanceRegistry))
369     Объявляет — FSequenceInstance& RootInstance = InstanceRegistry->MutateInstance(NewSharedPlaybackState->GetRootInstanceHandle());
370     Вызывает RootInstance.Initialize()
```

<a id="sym-1469619"></a>

## FMovieScenePossessable::BindSpawnableObject

Source/Runtime/MovieScene/Private/MovieScenePossessable.cpp, строка 13 · function

```
bool FMovieScenePossessable::BindSpawnableObject(FMovieSceneSequenceID SequenceID,UObject * Object,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 13–24

```
15 Объявляет — TOptional<FMovieSceneSpawnableAnnotation> Spawnable = FMovieSceneSpawnableAnnotation::Find(Object);
16 Если (Spawnable.IsSet())
19   Вызывает SetSpawnableObjectBindingID(UE::MovieScene::FRelativeObjectBindingID(SequenceID, Spawnable->SequenceID, Spawnable->ObjectBindingID, SharedPlaybackState))
20   Возвращает true
23 Возвращает false
```

<a id="sym-1469620"></a>

## FMovieScenePossessable::BindSpawnableObject

Source/Runtime/MovieScene/Private/MovieScenePossessable.cpp, строка 26 · function

```
bool FMovieScenePossessable::BindSpawnableObject(FMovieSceneSequenceID SequenceID,UObject * Object,IMovieScenePlayer * Player)
```

AST · строки 26–29

```
28 Возвращает BindSpawnableObject(SequenceID, Object, Player->GetSharedPlaybackState())
```

<a id="sym-1469621"></a>

## FMovieScenePossessable::SetParent

Source/Runtime/MovieScene/Private/MovieScenePossessable.cpp, строка 31 · function

```
void FMovieScenePossessable::SetParent(const FGuid & InParentGuid)
```

Выполняет присваивание ParentGuid из InParentGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в ParentGuid значение InParentGuid
```

<a id="sym-1469622"></a>

## FMovieScenePossessable::SetParent

Source/Runtime/MovieScene/Private/MovieScenePossessable.cpp, строка 36 · function

```
void FMovieScenePossessable::SetParent(const FGuid & InParentGuid,UMovieScene * Owner)
```

AST · строки 36–43

```
38 Если (ParentGuid != InParentGuid)
40   Записывает в ParentGuid значение InParentGuid
41   Вызывает Owner->EventHandlers.Trigger(&UE::MovieScene::ISequenceDataEventHandler::OnBindingParentChanged, Guid, InParentGuid)
```

<a id="sym-1469623"></a>

## FMovieScenePossessable::FixupPossessedObjectClass

Source/Runtime/MovieScene/Private/MovieScenePossessable.cpp, строка 47 · function

```
void FMovieScenePossessable::FixupPossessedObjectClass(UMovieSceneSequence * InSequence,UObject * Context)
```

AST · строки 47–69

```
49 Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObjects;
50 Вызывает InSequence->LocateBoundObjects(Guid, UE::UniversalObjectLocator::FResolveParams(Context), nullptr, BoundObjects)
52 Объявляет — TArray<UClass*> Classes;
53 Перебор — for (UObject* BoundObject : BoundObjects)
55   Если (BoundObject)
57     Вызывает Classes.Add(BoundObject->GetClass())
61 Если (Classes.Num() > 0)
63   Объявляет — const UClass* ObjectClass = UClass::FindCommonBase(Classes);
64   Если (ObjectClass)
66     Записывает в PossessedObjectClass значение ObjectClass
```

<a id="sym-1469624"></a>

## FMovieScenePropertyBinding::FMovieScenePropertyBinding

Source/Runtime/MovieScene/Private/MovieScenePropertyBinding.cpp, строка 10 · function

```
FMovieScenePropertyBinding::FMovieScenePropertyBinding(FName InPropertyName,const FString & InPropertyPath)
```

AST · строки 10–14

```
11 Инициализирует — : PropertyName(InPropertyName), PropertyPath(*InPropertyPath)
13 Записывает в bCanUseClassLookup значение !(InPropertyPath.Contains(TEXT("/")) || InPropertyPath.Contains(TEXT("\\")) || InPropertyPath.Contains(TEXT("[")))
```

<a id="sym-1469625"></a>

## FMovieScenePropertyBinding::FromPath

Source/Runtime/MovieScene/Private/MovieScenePropertyBinding.cpp, строка 16 · function

```
FMovieScenePropertyBinding FMovieScenePropertyBinding::FromPath(const FString & InPropertyPath)
```

AST · строки 16–30

```
18 Объявляет — FName PropertyName;
20 Объявляет — int32 NamePos = INDEX_NONE;
21 Если (InPropertyPath.FindLastChar('.', NamePos) || InPropertyPath.FindLastChar('/', NamePos) || InPropertyPath.FindLastChar('\\', NamePos))
23   Записывает в PropertyName значение FName(FStringView(*InPropertyPath + NamePos, InPropertyPath.Len() - NamePos))
25 Иначе
27   Записывает в PropertyName значение *InPropertyPath
29 Возвращает FMovieScenePropertyBinding(PropertyName, InPropertyPath)
```

<a id="sym-1469626"></a>

## FMovieScenePropertyBinding::PostSerialize

Source/Runtime/MovieScene/Private/MovieScenePropertyBinding.cpp, строка 33 · function

```
void FMovieScenePropertyBinding::PostSerialize(const FArchive & Ar)
```

AST · строки 33–60

```
35 Если (Ar.IsLoading())
37   Объявляет — const FNameEntry* NameEntry = PropertyPath.GetComparisonNameEntry();
38   Если (NameEntry)
40     Если (NameEntry->IsWide())
42       Объявляет — TWideStringBuilder<128> Path;
43       Вызывает NameEntry->AppendNameToString(Path)
44       Объявляет — TStringView<WIDECHAR> PathView = Path.ToView();
46       Объявляет — int Unused = 0;
47       Записывает в bCanUseClassLookup значение !(PathView.FindChar('/', Unused) || PathView.FindChar('\\', Unused) || PathView.FindChar('[', Unused))
49     Иначе
51       Объявляет — TAnsiStringBuilder<128> Path;
52       Вызывает NameEntry->AppendAnsiNameToString(Path)
53       Объявляет — TStringView<ANSICHAR> PathView = Path.ToView();
55       Объявляет — int Unused = 0;
56       Записывает в bCanUseClassLookup значение !(PathView.FindChar('/', Unused) || PathView.FindChar('\\', Unused) || PathView.FindChar('[', Unused))
```

<a id="sym-1469627"></a>

## UMovieSceneSection::UMovieSceneSection

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 33 · function

```
UMovieSceneSection::UMovieSceneSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–65

```
34 Инициализирует — : Super( ObjectInitializer ) , PreRollFrames(0) , PostRollFrames(0) , RowIndex(0) , OverlapPriority(0) , bIsActive(true) , bIsLocked(false) , StartTime_DEPRECATED(0.f) , EndTime_DEPRECATED(0.f) , PreRollTime_DEPRECATED(0.f) , PostRollTime_DEPRECATED(0.f) , bIsInfinite_DEPRECATED(0) , bSupportsInfiniteRange(false)
48 Записывает в SectionRange.Value значение TRange<FFrameNumber>(0)
50 Объявляет — UMovieSceneBuiltInEasingFunction* DefaultEaseIn = ObjectInitializer.CreateDefaultSubobject<UMovieSceneBuiltInEasingFunction>(this, "EaseInFunction");
51 Вызывает DefaultEaseIn->SetFlags(RF_Public)
52 Записывает в DefaultEaseIn->Type значение EMovieSceneBuiltInEasing::CubicInOut
53 Записывает в Easing.EaseIn значение DefaultEaseIn
55 Объявляет — UMovieSceneBuiltInEasingFunction* DefaultEaseOut = ObjectInitializer.CreateDefaultSubobject<UMovieSceneBuiltInEasingFunction>(this, "EaseOutFunction");
56 Вызывает DefaultEaseOut->SetFlags(RF_Public)
57 Записывает в DefaultEaseOut->Type значение EMovieSceneBuiltInEasing::CubicInOut
58 Записывает в Easing.EaseOut значение DefaultEaseOut
60 Записывает в ChannelProxyType значение EMovieSceneChannelProxyType::Static
62 Ветка препроцессора — #if WITH_EDITORONLY_DATA
63   Записывает в ColorTint значение FColor(0, 0, 0, 0)
```

<a id="sym-1469628"></a>

## UMovieSceneSection::PostInitProperties

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 67 · function

```
void UMovieSceneSection::PostInitProperties()
```

AST · строки 67–78

```
69 Вызывает SetFlags(RF_Transactional)
72 Если (GetOuter()->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
74   Вызывает SetFlags(GetOuter()->GetMaskedFlags(RF_PropagateToSubObjects))
77 Вызывает Super::PostInitProperties()
```

<a id="sym-1469629"></a>

## UMovieSceneSection::IsPostLoadThreadSafe

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 80 · function

```
bool UMovieSceneSection::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–83

```
82 Возвращает true
```

<a id="sym-1469630"></a>

## UMovieSceneSection::PostEditImport

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 85 · function

```
void UMovieSceneSection::PostEditImport()
```

AST · строки 85–92

```
87 Если (ChannelProxyType == EMovieSceneChannelProxyType::Dynamic)
89   Записывает в ChannelProxy значение nullptr
91 Вызывает Super::PostEditImport()
```

<a id="sym-1469631"></a>

## UMovieSceneSection::Serialize

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 94 · function

```
void UMovieSceneSection::Serialize(FArchive & Ar)
```

AST · строки 94–134

```
96 Объявляет — using namespace UE::MovieScene;
98 Если (Ar.IsLoading() && ChannelProxyType == EMovieSceneChannelProxyType::Dynamic)
100   Записывает в ChannelProxy значение nullptr
103 Вызывает Super::Serialize(Ar)
105 Вызывает Ar.UsingCustomVersion(FSequencerObjectVersion::GUID)
107 Если (Ar.CustomVer(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::FloatToIntConversion)
109   Объявляет — const FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
111   Если (bIsInfinite_DEPRECATED && bSupportsInfiniteRange)
113     Записывает в SectionRange значение TRange<FFrameNumber>::All()
115   Иначе
117     Объявляет — FFrameNumber StartFrame = UpgradeLegacyMovieSceneTime(this, LegacyFrameRate, StartTime_DEPRECATED);
118     Объявляет — FFrameNumber LastFrame = UpgradeLegacyMovieSceneTime(this, LegacyFrameRate, EndTime_DEPRECATED);
121     Записывает в SectionRange значение TRange<FFrameNumber>(StartFrame, LastFrame + 1)
125   Записывает в PreRollFrames значение LegacyFrameRate.AsFrameNumber(PreRollTime_DEPRECATED).Value
126   Записывает в PostRollFrames значение LegacyFrameRate.AsFrameNumber(PostRollTime_DEPRECATED).Value
127   Ветка препроцессора — #if WITH_EDITORONLY_DATA
128     Записывает в Easing.AutoEaseInDuration значение (Easing.AutoEaseInTime_DEPRECATED * LegacyFrameRate).RoundToFrame().Value
129     Записывает в Easing.AutoEaseOutDuration значение (Easing.AutoEaseOutTime_DEPRECATED * LegacyFrameRate).RoundToFrame().Value
130     Записывает в Easing.ManualEaseInDuration значение (Easing.ManualEaseInTime_DEPRECATED * LegacyFrameRate).RoundToFrame().Value
131     Записывает в Easing.ManualEaseOutDuration значение (Easing.ManualEaseOutTime_DEPRECATED * LegacyFrameRate).RoundToFrame().Value
```

<a id="sym-1469632"></a>

## UMovieSceneSection::GetOnSectionAddedToTrack

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 138 · function

```
FOnMovieSceneSectionAddedToTrack & UMovieSceneSection::GetOnSectionAddedToTrack()
```

Границы Ctags · строки 138–141

```
140 Возвращает OnAddedToTrackEvent
```

<a id="sym-1469633"></a>

## UMovieSceneSection::GetOnSectionRemovedFromTrack

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 143 · function

```
FOnMovieSceneSectionChanged & UMovieSceneSection::GetOnSectionRemovedFromTrack()
```

Границы Ctags · строки 143–146

```
145 Возвращает OnRemovedFromTrackEvent
```

<a id="sym-1469634"></a>

## UMovieSceneSection::OnAddedToTrack

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 150 · function

```
void UMovieSceneSection::OnAddedToTrack(UMovieSceneTrack * Track)
```

AST · строки 150–168

```
152 Вызывает OnAddedToTrackImpl(Track)
154 Если (UMovieScene* MovieScene = Track->GetTypedOuter<UMovieScene>())
156   Перебор — for (UObject* Decoration : GetDecorations())
158     Если (IMovieSceneLifetimeDecoration* Lifetime = Cast<IMovieSceneLifetimeDecoration>(Decoration))
160       Вызывает Lifetime->OnReconstruct(MovieScene)
165 Ветка препроцессора — #if WITH_EDITORONLY_DATA
166   Вызывает OnAddedToTrackEvent.Broadcast(Track, this)
```

<a id="sym-1469635"></a>

## UMovieSceneSection::OnRemovedFromTrack

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 170 · function

```
void UMovieSceneSection::OnRemovedFromTrack()
```

AST · строки 170–188

```
172 Вызывает OnRemovedFromTrackImpl()
174 Если (UMovieScene* MovieScene = GetTypedOuter<UMovieScene>())
176   Перебор — for (UObject* Decoration : GetDecorations())
178     Если (IMovieSceneLifetimeDecoration* Lifetime = Cast<IMovieSceneLifetimeDecoration>(Decoration))
180       Вызывает Lifetime->OnDestroy(MovieScene)
185 Ветка препроцессора — #if WITH_EDITORONLY_DATA
186   Вызывает OnRemovedFromTrackEvent.Broadcast(this)
```

<a id="sym-1469636"></a>

## UMovieSceneSection::OnDecorationAdded

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 190 · function

```
void UMovieSceneSection::OnDecorationAdded(UObject * NewDecoration)
```

AST · строки 190–205

```
192 Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
193 Объявляет — IMovieSceneLifetimeDecoration* Lifetime = Cast<IMovieSceneLifetimeDecoration>(NewDecoration);
195 Если (MovieScene && Lifetime)
197   Вызывает Lifetime->OnReconstruct(MovieScene)
199 Если (IMovieSceneSectionDecoration* DecorationInterface = Cast<IMovieSceneSectionDecoration>(NewDecoration))
201   Вызывает DecorationInterface->OnDecorationAdded(this)
204 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISectionEventHandler::OnDecorationAdded, NewDecoration)
```

<a id="sym-1469637"></a>

## UMovieSceneSection::OnDecorationRemoved

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 207 · function

```
void UMovieSceneSection::OnDecorationRemoved(UObject * Decoration)
```

AST · строки 207–222

```
209 Если (IMovieSceneSectionDecoration* DecorationInterface = Cast<IMovieSceneSectionDecoration>(Decoration))
211   Вызывает DecorationInterface->OnDecorationRemoved()
214 Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
215 Объявляет — IMovieSceneLifetimeDecoration* Lifetime = Cast<IMovieSceneLifetimeDecoration>(Decoration);
217 Если (MovieScene && Lifetime)
219   Вызывает Lifetime->OnDestroy(MovieScene)
221 Вызывает EventHandlers.Trigger(&UE::MovieScene::ISectionEventHandler::OnDecorationRemoved, Decoration)
```

<a id="sym-1469638"></a>

## UMovieSceneSection::DeclareConstructClasses

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 225 · function

```
void UMovieSceneSection::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 225–229

```
227 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
228 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UMovieSceneBuiltInEasingFunction::StaticClass()))
```

<a id="sym-1469639"></a>

## UMovieSceneSection::PostDuplicate

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 233 · function

```
void UMovieSceneSection::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 233–241

```
235 Если (ChannelProxyType == EMovieSceneChannelProxyType::Dynamic)
237   Записывает в ChannelProxy значение nullptr
240 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1469640"></a>

## UMovieSceneSection::PostRename

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 243 · function

```
void UMovieSceneSection::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 243–264

```
245 Если (ChannelProxyType == EMovieSceneChannelProxyType::Dynamic)
247   Записывает в ChannelProxy значение nullptr
250 Объявляет — UMovieScene* NewMovieScene = GetTypedOuter<UMovieScene>();
251 Если (NewMovieScene && NewMovieScene != OldOuter->GetTypedOuter<UMovieScene>())
253   Перебор — for (UObject* Decoration : GetDecorations())
256     Если (IMovieSceneLifetimeDecoration* DecorationInterface = Cast<IMovieSceneLifetimeDecoration>(Decoration))
258       Вызывает DecorationInterface->OnReconstruct(NewMovieScene)
263 Вызывает Super::PostRename(OldOuter, OldName)
```

<a id="sym-1469641"></a>

## UMovieSceneSection::SetStartFrame

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 266 · function

```
void UMovieSceneSection::SetStartFrame(TRangeBound<FFrameNumber> NewStartFrame)
```

AST · строки 266–282

```
268 Если (TryModify())
270   Объявляет — bool bIsValidStartFrame = ensureMsgf(SectionRange.Value.GetUpperBound().IsOpen() || NewStartFrame.IsOpen() || SectionRange.Value.GetUpperBound().GetValue() >= NewStartFrame.GetValue(), TEXT("Invalid start frame specified; will be clamped to current end frame."));
273   Если (bIsValidStartFrame)
275     Вызывает SectionRange.Value.SetLowerBound(NewStartFrame)
277   Иначе
279     Вызывает SectionRange.Value.SetLowerBound(TRangeBound<FFrameNumber>::FlipInclusion(SectionRange.Value.GetUpperBound()))
```

<a id="sym-1469642"></a>

## UMovieSceneSection::SetEndFrame

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 284 · function

```
void UMovieSceneSection::SetEndFrame(TRangeBound<FFrameNumber> NewEndFrame)
```

AST · строки 284–300

```
286 Если (TryModify())
288   Объявляет — bool bIsValidEndFrame = ensureMsgf(SectionRange.Value.GetLowerBound().IsOpen() || NewEndFrame.IsOpen() || SectionRange.Value.GetLowerBound().GetValue() <= NewEndFrame.GetValue(), TEXT("Invalid end frame specified; will be clamped to current start frame."));
291   Если (bIsValidEndFrame)
293     Вызывает SectionRange.Value.SetUpperBound(NewEndFrame)
295   Иначе
297     Вызывает SectionRange.Value.SetUpperBound(TRangeBound<FFrameNumber>::FlipInclusion(SectionRange.Value.GetLowerBound()))
```

<a id="sym-1469643"></a>

## UMovieSceneSection::InvalidateChannelProxy

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 302 · function

```
void UMovieSceneSection::InvalidateChannelProxy()
```

AST · строки 302–306

```
304 Записывает в ChannelProxyType значение EMovieSceneChannelProxyType::Dynamic
305 Записывает в ChannelProxy значение nullptr
```

<a id="sym-1469644"></a>

## UMovieSceneSection::GetChannelProxy

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 308 · function

```
FMovieSceneChannelProxy & UMovieSceneSection::GetChannelProxy() const
```

Границы Ctags · строки 308–318

```
310 Если (!ChannelProxy.IsValid())
312   Записывает в ChannelProxyType значение const_cast<UMovieSceneSection*>(this)->CacheChannelProxy()
315 Объявляет — FMovieSceneChannelProxy* Proxy = ChannelProxy.Get();
316 Вызывает check(Proxy)
317 Возвращает *Proxy
```

<a id="sym-1469645"></a>

## UMovieSceneSection::CacheChannelProxy

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 320 · function

```
EMovieSceneChannelProxyType UMovieSceneSection::CacheChannelProxy()
```

AST · строки 320–324

```
322 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>()
323 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-1469646"></a>

## UMovieSceneSection::GetKeyStruct

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 326 · function

```
TSharedPtr<FStructOnScope> UMovieSceneSection::GetKeyStruct(TArrayView<const FKeyHandle> KeyHandles)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 326–329

```
328 Возвращает nullptr
```

<a id="sym-1469647"></a>

## UMovieSceneSection::MoveSectionImpl

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 331 · function

```
void UMovieSceneSection::MoveSectionImpl(FFrameNumber DeltaFrame)
```

AST · строки 331–369

```
333 Если (TryModify())
335   Объявляет — TRange<FFrameNumber> NewRange = SectionRange.Value;
336   Если (SectionRange.Value.GetLowerBound().IsClosed())
338     Вызывает SectionRange.Value.SetLowerBoundValue(SectionRange.Value.GetLowerBoundValue() + DeltaFrame)
340   Если (SectionRange.Value.GetUpperBound().IsClosed())
342     Вызывает SectionRange.Value.SetUpperBoundValue(SectionRange.Value.GetUpperBoundValue() + DeltaFrame)
344   Ветка препроцессора — #if WITH_EDITOR
345     Объявляет — const bool bHasStartFrame = HasStartFrame();
347     Перебор — for (const FMovieSceneChannelEntry& Entry : GetChannelProxy().GetAllEntries())
349       Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
350       Объявляет — TArrayView<const FMovieSceneChannelMetaData> MetaData = Entry.GetMetaData();
351       Цикл — for (int32 Index = 0; Index < Channels.Num(); ++Index)
353         Если (!MetaData[Index].bRelativeToSection || !bHasStartFrame)
355           Вызывает Channels[Index]->Offset(DeltaFrame)
359     Ветка препроцессора — #else
360       Перебор — for (const FMovieSceneChannelEntry& Entry : GetChannelProxy().GetAllEntries())
362         Перебор — for (FMovieSceneChannel* Channel : Entry.GetChannels())
364           Вызывает Channel->Offset(DeltaFrame)
```

<a id="sym-1469648"></a>

## UMovieSceneSection::FixupRelativeKeyframes

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 371 · function

```
void UMovieSceneSection::FixupRelativeKeyframes(FFrameNumber Offset)
```

AST · строки 371–398

```
373 Ветка препроцессора — #if WITH_EDITOR
374   Если (!TryModify() || !HasStartFrame())
376     Завершает вызов без значения
379   Перебор — for (const FMovieSceneChannelEntry& Entry : GetChannelProxy().GetAllEntries())
381     Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
382     Объявляет — TArrayView<const FMovieSceneChannelMetaData> MetaData = Entry.GetMetaData();
383     Цикл — for (int32 Index = 0; Index < Channels.Num(); ++Index)
385       Если (MetaData[Index].bRelativeToSection)
387         Объявляет — UObject* OwningObject = MetaData[Index].WeakOwningObject.Get();
388         Если (OwningObject && OwningObject != this)
390           Вызывает OwningObject->Modify()
393         Вызывает Channels[Index]->Offset(-Offset)
```

<a id="sym-1469649"></a>

## UMovieSceneSection::MoveSection

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 400 · function

```
void UMovieSceneSection::MoveSection(FFrameNumber DeltaFrame)
```

Передаёт управление MoveSectionImpl с аргументами DeltaFrame. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает MoveSectionImpl(DeltaFrame)
```

<a id="sym-1469650"></a>

## UMovieSceneSection::ComputeEffectiveRange

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 405 · function

```
TRange<FFrameNumber> UMovieSceneSection::ComputeEffectiveRange() const
```

AST · строки 405–423

```
407 Если (!SectionRange.Value.GetLowerBound().IsOpen() && !SectionRange.Value.GetUpperBound().IsOpen())
409   Возвращает GetRange()
412 Объявляет — TRange<FFrameNumber> EffectiveRange = TRange<FFrameNumber>::Empty();
414 Перебор — for (const FMovieSceneChannelEntry& Entry : GetChannelProxy().GetAllEntries())
416   Перебор — for (const FMovieSceneChannel* Channel : Entry.GetChannels())
418     Записывает в EffectiveRange значение TRange<FFrameNumber>::Hull(EffectiveRange, Channel->ComputeEffectiveRange())
422 Возвращает TRange<FFrameNumber>::Intersection(EffectiveRange, SectionRange.Value)
```

<a id="sym-1469651"></a>

## UMovieSceneSection::GetAutoSizeRange

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 426 · function

```
TOptional<TRange<FFrameNumber>> UMovieSceneSection::GetAutoSizeRange() const
```

AST · строки 426–444

```
428 Объявляет — TRange<FFrameNumber> EffectiveRange = TRange<FFrameNumber>::Empty();
430 Перебор — for (const FMovieSceneChannelEntry& Entry : GetChannelProxy().GetAllEntries())
432   Перебор — for (const FMovieSceneChannel* Channel : Entry.GetChannels())
434     Записывает в EffectiveRange значение TRange<FFrameNumber>::Hull(EffectiveRange, Channel->ComputeEffectiveRange())
438 Если (!EffectiveRange.IsEmpty())
440   Возвращает EffectiveRange
443 Возвращает TOptional<TRange<FFrameNumber> >()
```

<a id="sym-1469652"></a>

## UMovieSceneSection::GetSupportedBlendTypes

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 446 · function

```
FMovieSceneBlendTypeField UMovieSceneSection::GetSupportedBlendTypes() const
```

AST · строки 446–450

```
448 Объявляет — UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>();
449 Возвращает Track ? Track->GetSupportedBlendTypes() : FMovieSceneBlendTypeField::None()
```

<a id="sym-1469653"></a>

## UMovieSceneSection::GetBlendingOrder

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 452 · function

```
int32 UMovieSceneSection::GetBlendingOrder() const
```

AST · строки 452–485

```
455 Объявляет — int32 BlendingOrder = INDEX_NONE;
456 Объявляет — bool bHasOverride = false;
457 Если (GetBlendType().IsValid() && GetBlendType().BlendType == EMovieSceneBlendType::Absolute)
459   Возвращает BlendingOrder
462 Если (UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>())
464   Если (Track->GetSupportedBlendTypes().Contains(EMovieSceneBlendType::Override))
466     Объявляет — const TArray<UMovieSceneSection*>& Sections = Track->GetAllSections();
467     Цикл — for (int32 Index = 0; Index < Sections.Num(); ++Index)
469       Если (bHasOverride == false && Sections[Index]->GetBlendType().IsValid() && Sections[Index]->GetBlendType() == EMovieSceneBlendType::Override)
471         Записывает в bHasOverride значение true
473       Если (Sections[Index] == this)
475         Записывает в BlendingOrder значение Index
477       Если (bHasOverride && BlendingOrder != INDEX_NONE)
479         Выходит из ближайшего цикла или switch — break;
484 Возвращает bHasOverride ? BlendingOrder : INDEX_NONE
```

<a id="sym-1469654"></a>

## UMovieSceneSection::BuildDefaultComponents

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 487 · function

```
void UMovieSceneSection::BuildDefaultComponents(UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST с фрагментами · строки 487–586

```
489 Объявляет — using namespace UE::MovieScene;
491 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
493 Объявляет — FComponentTypeID BlendTag;
494 Если (BlendType.IsValid())
496   Если (BlendType.Get() == EMovieSceneBlendType::Absolute)
498     Записывает в BlendTag значение Components->Tags.AbsoluteBlend
500   Иначе
500     Если (BlendType.Get() == EMovieSceneBlendType::Relative)
502       Записывает в BlendTag значение Components->Tags.RelativeBlend
504     Иначе
504       Если (BlendType.Get() == EMovieSceneBlendType::Additive)
506         Записывает в BlendTag значение Components->Tags.AdditiveBlend
508       Иначе
508         Если (BlendType.Get() == EMovieSceneBlendType::AdditiveFromBase)
510           Записывает в BlendTag значение Components->Tags.AdditiveFromBaseBlend
512         Иначе
512           Если (BlendType.Get() == EMovieSceneBlendType::Override)
514             Записывает в BlendTag значение Components->Tags.OverrideBlend
518 Объявляет — int32 BlendingOrder = GetBlendingOrder();
520 Объявляет — const bool bHasEasing = (Easing.GetEaseInDuration() > 0 || Easing.GetEaseOutDuration() > 0);
526 Объявляет — const bool bForceKeepState = EnumHasAnyFlags(Params.Sequence.SubSectionFlags, EMovieSceneSubSectionFlags::OverrideKeepState);
527 Объявляет — const bool bShouldRestoreState = bForceKeepState == false && ( EnumHasAnyFlags(Params.Sequence.SubSectionFlags, EMovieSceneSubSectionFlags::OverrideRestoreState) || (EvalOptions.CompletionMode == EMovieSceneCompletionMode::RestoreState) || (EvalOptions.CompletionMode == EMovieSceneCompletionMode::ProjectDefault && Params.Sequence.DefaultCompletionMode == EMovieSceneCompletionMode::RestoreState) );
534 Объявляет — TComponentTypeID<FEasingComponentData> EasingComponentID = Components->Easing;
535 Объявляет — FComponentTypeID RestoreStateTag = Components->Tags.RestoreState;
537 Объявляет — const bool bHasForcedTime = Params.EntityMetaData && Params.EntityMetaData->ForcedTime != TNumericLimits<int32>::Lowest();
538 Объявляет — const bool bHasSectionPreRoll = Params.EntityMetaData && EnumHasAnyFlags(Params.EntityMetaData->Flags, ESectionEvaluationFlags::PreRoll | ESectionEvaluationFlags::PostRoll);
539 Объявляет — const bool bHasSequencePreRoll = Params.Sequence.bPreRoll || Params.Sequence.bPostRoll;
541 Объявляет — TSubclassOf<UMovieSceneBlenderSystem> BlenderSystemClass = nullptr;
545 Объявляет — IMovieSceneBlenderSystemSupport* BlenderSystemSupport = Cast<IMovieSceneBlenderSystemSupport>(this);
546 Если (!BlenderSystemSupport)
548   Записывает в BlenderSystemSupport значение GetImplementingOuter<IMovieSceneBlenderSystemSupport>()
550 Если (BlenderSystemSupport)
552   Записывает в BlenderSystemClass значение BlenderSystemSupport->GetBlenderSystem()
556 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(Components->BlenderType, BlenderSystemClass, BlenderSystemClass.Get() != nullptr) .AddConditional(Components->BlendingOrder, BlendingOrder, BlendingOrder != INDEX_NONE) .AddConditional(Components->Easing, FEasingComponentData{ decltype(FEasingComponentData::Section)(this) }, bHasEasing) .AddConditional(Components->HierarchicalBias, Params.Sequence.HierarchicalBias, Params.Sequence.HierarchicalBias != 0) .AddConditional(Components->Interrogation.InputKey, Params.InterrogationKey, Params.InterrogationKey.IsValid()) .AddConditional(Components->Interrogation.Instance, Params.InterrogationInstance, Params.InterrogationInstance.IsValid()) .AddConditional(Components->EvalTime, Params.EntityMetaData ? Params.EntityMetaData->ForcedTime : 0, bHasForcedTime) .AddTagConditional(Components->Tags.RestoreState, bShouldRestoreState) .AddTagConditional(Components->Tags.IgnoreHierarchicalBias, EnumHasAnyFlags(Params.Sequence.SubSectionFlags, EMovieSceneSubSectionFlags::IgnoreHierarchicalBias)) .AddTagConditional(Components->Tags.BlendHierarchicalBias, EnumHasAnyFlags(Params.Sequence.SubSectionFlags, EMovieSceneSubSectionFlags::BlendHierarchicalBias)) .AddTagConditional(Components->Tags.FixedTime, bHasForcedTime) .AddTagConditional(Components->Tags.SectionPreRoll, bHasSectionPreRoll) .AddTagConditional(Components->Tags.PreRoll, bHasSequencePreRoll || bHasSectionPreRoll) .AddTagConditional(BlendTag, BlendTag != FComponentTypeID::Invalid()) )
574 Если (BlendTag == Components->Tags.AdditiveFromBaseBlend)
576   Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
577   Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
578   Объявляет — const TRange<FFrameNumber> TrueRange = GetTrueRange();
579   Объявляет — const FFrameNumber BaseValueEvalTime = TrueRange.HasLowerBound() ? TrueRange.GetLowerBoundValue() : (PlaybackRange.HasLowerBound() ? PlaybackRange.GetLowerBoundValue() : FFrameNumber(0));
582   Вызывает OutImportedEntity->AddBuilder( FEntityBuilder().Add(Components->BaseValueEvalTime, BaseValueEvalTime) )
```

<a id="sym-1469655"></a>

## UMovieSceneSection::TryModify

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 588 · function

```
bool UMovieSceneSection::TryModify(bool bAlwaysMarkDirty)
```

AST · строки 588–598

```
590 Если (IsReadOnly())
592   Возвращает false
595 Вызывает Modify(bAlwaysMarkDirty)
597 Возвращает true
```

<a id="sym-1469656"></a>

## UMovieSceneSection::IsReadOnly

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 600 · function

```
bool UMovieSceneSection::IsReadOnly() const
```

AST · строки 600–618

```
602 Если (IsLocked())
604   Возвращает true
607 Ветка препроцессора — #if WITH_EDITORONLY_DATA
608   Если (UMovieScene* OuterScene = GetTypedOuter<UMovieScene>())
610     Если (OuterScene->IsReadOnly())
612       Возвращает true
617 Возвращает false
```

<a id="sym-1469657"></a>

## UMovieSceneSection::SetRowIndex

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 620 · function

```
void UMovieSceneSection::SetRowIndex(int32 NewRowIndex)
```

AST · строки 620–629

```
622 Объявляет — const int32 OldRowIndex = RowIndex;
623 Записывает в RowIndex значение NewRowIndex
625 Если (OldRowIndex != RowIndex)
627   Вызывает EventHandlers.Trigger(&UE::MovieScene::ISectionEventHandler::OnRowChanged, this)
```

<a id="sym-1469658"></a>

## UMovieSceneSection::GetOverlappingSections

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 631 · function

```
void UMovieSceneSection::GetOverlappingSections(TArray<UMovieSceneSection * > & OutSections,bool bSameRow,bool bIncludeThis)
```

AST · строки 631–657

```
633 Объявляет — UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>();
634 Если (!Track)
636   Завершает вызов без значения
639 Объявляет — TRange<FFrameNumber> ThisRange = GetRange();
640 Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
642   Если (!Section || (!bIncludeThis && Section == this))
644     Переходит к следующей итерации — continue;
647   Если (bSameRow && Section->GetRowIndex() != GetRowIndex())
649     Переходит к следующей итерации — continue;
652   Если (Section->GetRange().Overlaps(ThisRange))
654     Вызывает OutSections.Add(Section)
```

<a id="sym-1469659"></a>

## UMovieSceneSection::CanHaveOpenLowerBound

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 660 · function

```
bool UMovieSceneSection::CanHaveOpenLowerBound() const
```

AST · строки 660–696

```
662 Если (!GetBlendType().IsValid())
664   Объявляет — UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>();
665   Если (!Track)
667     Возвращает true
670   Объявляет — TRange<FFrameNumber> ThisRange = GetRange();
672   Если (!ThisRange.HasLowerBound())
674     Возвращает true
677   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
679     Если (!Section || (Section == this))
681       Переходит к следующей итерации — continue;
684     Если (Section->GetRowIndex() != GetRowIndex())
686       Переходит к следующей итерации — continue;
689     Если (Section->GetRange().Overlaps(ThisRange) || (Section->GetRange().HasUpperBound() && Section->GetRange().GetUpperBoundValue() <= ThisRange.GetLowerBoundValue()))
691       Возвращает false
695 Возвращает true
```

<a id="sym-1469660"></a>

## UMovieSceneSection::CanHaveOpenUpperBound

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 699 · function

```
bool UMovieSceneSection::CanHaveOpenUpperBound() const
```

AST · строки 699–735

```
701 Если (!GetBlendType().IsValid())
703   Объявляет — UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>();
704   Если (!Track)
706     Возвращает true
709   Объявляет — TRange<FFrameNumber> ThisRange = GetRange();
711   Если (!ThisRange.HasUpperBound())
713     Возвращает true
716   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
718     Если (!Section || (Section == this))
720       Переходит к следующей итерации — continue;
723     Если (Section->GetRowIndex() != GetRowIndex())
725       Переходит к следующей итерации — continue;
728     Если (Section->GetRange().Overlaps(ThisRange) || (Section->GetRange().HasLowerBound() && Section->GetRange().GetLowerBoundValue() >= ThisRange.GetUpperBoundValue()))
730       Возвращает false
734 Возвращает true
```

<a id="sym-1469661"></a>

## UMovieSceneSection::OverlapsWithSections

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 738 · function

```
const UMovieSceneSection * UMovieSceneSection::OverlapsWithSections(const TArray<UMovieSceneSection * > & Sections,int32 TrackDelta,int32 TimeDelta) const
```

AST · строки 738–777

```
741 Объявляет — int32 NewTrackIndex = RowIndex + TrackDelta;
761 Объявляет — TRange<FFrameNumber> ThisRange = SectionRange.Value;
763 Перебор — for (const auto Section : Sections)
765   Вызывает check(Section)
766   Если ((this != Section) && (Section->GetRowIndex() == NewTrackIndex))
769     Если (ThisRange.Overlaps(Section->GetRange()))
771       Возвращает Section
776 Возвращает nullptr
```

<a id="sym-1469662"></a>

## UMovieSceneSection::InitialPlacement

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 780 · function

```
void UMovieSceneSection::InitialPlacement(const TArray<UMovieSceneSection * > & Sections,FFrameNumber InStartTime,int32 Duration,bool bAllowMultipleRows)
```

AST · строки 780–828

```
782 Вызывает check(Duration >= 0)
785 Записывает в SectionRange значение TRange<FFrameNumber>(InStartTime, InStartTime + Duration)
786 Записывает в RowIndex значение 0
788 Перебор — for (UMovieSceneSection* OtherSection : Sections)
790   Записывает в OverlapPriority значение FMath::Max(OtherSection->GetOverlapPriority()+1, OverlapPriority)
793 Если (bAllowMultipleRows)
795   Цикл с условием — while (OverlapsWithSections(Sections) != nullptr)
797     Операция — ++RowIndex
800 Иначе
802   Цикл — for (;;)
804     Объявляет — const UMovieSceneSection* OverlappedSection = OverlapsWithSections(Sections);
805     Если (OverlappedSection == nullptr)
807       Выходит из ближайшего цикла или switch — break;
810     Объявляет — TRange<FFrameNumber> OtherRange = OverlappedSection->GetRange();
811     Если (OtherRange.GetUpperBound().IsClosed())
813       Вызывает MoveSectionImpl(OtherRange.GetUpperBoundValue() - InStartTime)
815     Иначе
817       Операция — ++OverlapPriority
818       Выходит из ближайшего цикла или switch — break;
823 Объявляет — UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>();
824 Если (Track)
826   Вызывает Track->UpdateEasing()
```

<a id="sym-1469663"></a>

## UMovieSceneSection::InitialPlacementOnRow

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 830 · function

```
void UMovieSceneSection::InitialPlacementOnRow(const TArray<UMovieSceneSection * > & Sections,FFrameNumber InStartTime,int32 Duration,int32 InRowIndex)
```

AST · строки 830–870

```
832 Вызывает check(Duration >= 0)
835 Записывает в SectionRange значение TRange<FFrameNumber>(InStartTime, InStartTime + Duration)
836 Записывает в RowIndex значение InRowIndex
839 Если (RowIndex == INDEX_NONE)
841   Записывает в RowIndex значение 0
842   Цикл с условием — while (OverlapsWithSections(Sections) != nullptr)
844     Операция — ++RowIndex
848 Перебор — for (UMovieSceneSection* OtherSection : Sections)
850   Записывает в OverlapPriority значение FMath::Max(OtherSection->GetOverlapPriority()+1, OverlapPriority)
854 Если (OverlapsWithSections(Sections))
856   Перебор — for (UMovieSceneSection* OtherSection : Sections)
858     Если (OtherSection != nullptr && OtherSection != this && OtherSection->GetRowIndex() >= RowIndex)
860       Вызывает OtherSection->SetRowIndex(OtherSection->GetRowIndex()+1)
865 Объявляет — UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>();
866 Если (Track)
868   Вызывает Track->UpdateEasing()
```

<a id="sym-1469664"></a>

## UMovieSceneSection::SetColorTint

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 872 · function

```
void UMovieSceneSection::SetColorTint(const FColor & InColorTint)
```

AST · строки 872–880

```
874 Ветка препроцессора — #if WITH_EDITORONLY_DATA
875   Если (TryModify())
877     Записывает в ColorTint значение InColorTint
```

<a id="sym-1469665"></a>

## UMovieSceneSection::GetColorTint

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 882 · function

```
FColor UMovieSceneSection::GetColorTint() const
```

AST · строки 882–889

```
884 Ветка препроцессора — #if WITH_EDITORONLY_DATA
885   Возвращает ColorTint
886   Ветка препроцессора — #else
887     Возвращает FColor(0, 0, 0, 0)
```

<a id="sym-1469666"></a>

## UMovieSceneSection::SplitSection

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 891 · function

```
UMovieSceneSection * UMovieSceneSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

AST · строки 891–948

```
893 Если (!SectionRange.Value.Contains(SplitTime.Time.GetFrame()))
895   Возвращает nullptr
898 Вызывает SetFlags(RF_Transactional)
900 Если (TryModify())
905   Объявляет — UObject* Owner = GetOuter();
906   Объявляет — UMovieSceneTrack* OwningTrack = Cast<UMovieSceneTrack>(Owner);
907   Объявляет — IMovieSceneSectionProviderDecoration* SectionProvider = OwningTrack ? nullptr : Cast<IMovieSceneSectionProviderDecoration>(Owner);
909   Если (!OwningTrack && !SectionProvider)
911     Возвращает nullptr
914   Вызывает Owner->Modify()
917   Объявляет — UMovieSceneSection* NewSection = DuplicateObject<UMovieSceneSection>(this, Owner);
918   Вызывает check(NewSection)
924   Если (OwningTrack)
926     Вызывает OwningTrack->AddSection(*NewSection)
929   Вызывает TrimSection(SplitTime, false, bDeleteKeys)
930   Записывает в Easing.AutoEaseOutDuration значение 0
931   Записывает в Easing.bManualEaseOut значение false
932   Записывает в Easing.ManualEaseOutDuration значение 0
934   Вызывает NewSection->TrimSection(SplitTime, true, bDeleteKeys)
935   Записывает в NewSection->Easing.AutoEaseInDuration значение 0
936   Записывает в NewSection->Easing.bManualEaseIn значение false
937   Записывает в NewSection->Easing.ManualEaseInDuration значение 0
939   Если (SectionProvider)
941     Вызывает SectionProvider->AddSection(NewSection)
944   Возвращает NewSection
947 Возвращает nullptr
```

<a id="sym-1469667"></a>

## UMovieSceneSection::GetImplicitObjectOwner

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 950 · function

```
UObject * UMovieSceneSection::GetImplicitObjectOwner()
```

AST · строки 950–976

```
952 Если (UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>())
954   Если (UMovieScene* MovieScene = Track->GetTypedOuter<UMovieScene>())
956     Объявляет — FGuid Guid;
957     Если (MovieScene->FindTrackBinding(*Track, Guid))
959       Если (FMovieSceneSpawnable* MovieSceneSpanwable = MovieScene->FindSpawnable(Guid))
961         Возвращает MovieSceneSpanwable->GetObjectTemplate()
963       Иначе
963         Если (FMovieScenePossessable* MovieScenePossessable = MovieScene->FindPossessable(Guid))
965           Ветка препроцессора — #if WITH_EDITORONLY_DATA
966             Если (MovieScenePossessable->GetPossessedObjectClass() && MovieScenePossessable->GetPossessedObjectClass()->GetDefaultObject())
968               Возвращает MovieScenePossessable->GetPossessedObjectClass()->GetDefaultObject()
975 Возвращает nullptr
```

<a id="sym-1469668"></a>

## UMovieSceneSection::TrimSection

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 979 · function

```
void UMovieSceneSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

AST · строки 979–1007

```
981 Если (SectionRange.Value.Contains(TrimTime.Time.GetFrame()))
983   Вызывает SetFlags(RF_Transactional)
984   Если (TryModify())
986     Если (bTrimLeft)
988       Вызывает SectionRange.Value.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(TrimTime.Time.GetFrame()))
990     Иначе
992       Вызывает SectionRange.Value.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(TrimTime.Time.GetFrame()))
995     Если (bDeleteKeys)
997       Перебор — for (const FMovieSceneChannelEntry& Entry : GetChannelProxy().GetAllEntries())
999         Перебор — for (FMovieSceneChannel* Channel : Entry.GetChannels())
1001           Вызывает Channel->DeleteKeysFrom(TrimTime.Time.GetFrame(), bTrimLeft)
```

<a id="sym-1469669"></a>

## UMovieSceneSection::EvaluateEasing

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 1010 · function

```
float UMovieSceneSection::EvaluateEasing(FFrameTime InTime) const
```

AST · строки 1010–1055

```
1012 Объявляет — float EaseInValue = 1.f;
1013 Объявляет — float EaseOutValue = 1.f;
1015 Если (HasStartFrame() && Easing.GetEaseInDuration() > 0 && Easing.EaseIn.GetObject())
1017   Объявляет — const int32 EaseFrame = (InTime.FrameNumber - GetInclusiveStartFrame()).Value;
1018   Объявляет — const double EaseInInterp = (double(EaseFrame) + InTime.GetSubFrame()) / Easing.GetEaseInDuration();
1020   Если (EaseInInterp < 0.0)
1022     Записывает в EaseInValue значение 0.0
1024   Иначе
1024     Если (EaseInInterp > 1.0)
1026       Записывает в EaseInValue значение 1.0
1028     Иначе
1030       Записывает в EaseInValue значение IMovieSceneEasingFunction::EvaluateWith(Easing.EaseIn, EaseInInterp)
1035 Если (HasEndFrame() && Easing.GetEaseOutDuration() > 0 && Easing.EaseOut.GetObject())
1037   Объявляет — const int32 EaseFrame = (InTime.FrameNumber - GetExclusiveEndFrame() + Easing.GetEaseOutDuration()).Value;
1038   Объявляет — const double EaseOutInterp = (double(EaseFrame) + InTime.GetSubFrame()) / Easing.GetEaseOutDuration();
1040   Если (EaseOutInterp < 0.0)
1042     Записывает в EaseOutValue значение 1.0
1044   Иначе
1044     Если (EaseOutInterp > 1.0)
1046       Записывает в EaseOutValue значение 0.0
1048     Иначе
1050       Записывает в EaseOutValue значение 1.f - IMovieSceneEasingFunction::EvaluateWith(Easing.EaseOut, EaseOutInterp)
1054 Возвращает EaseInValue * EaseOutValue
```

<a id="sym-1469670"></a>

## UMovieSceneSection::EvaluateEasing

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 1058 · function

```
void UMovieSceneSection::EvaluateEasing(FFrameTime InTime,TOptional<float> & OutEaseInValue,TOptional<float> & OutEaseOutValue,float * OutEaseInInterp,float * OutEaseOutInterp) const
```

AST · строки 1058–1085

```
1060 Если (HasStartFrame() && Easing.EaseIn.GetObject() && GetEaseInRange().Contains(InTime.FrameNumber))
1062   Объявляет — const int32 EaseFrame = (InTime.FrameNumber - GetInclusiveStartFrame()).Value;
1063   Объявляет — const double EaseInInterp = (double(EaseFrame) + InTime.GetSubFrame()) / Easing.GetEaseInDuration();
1065   Записывает в OutEaseInValue значение IMovieSceneEasingFunction::EvaluateWith(Easing.EaseIn, EaseInInterp)
1067   Если (OutEaseInInterp)
1069     Записывает в *OutEaseInInterp значение EaseInInterp
1073 Если (HasEndFrame() && Easing.EaseOut.GetObject() && GetEaseOutRange().Contains(InTime.FrameNumber))
1075   Объявляет — const int32 EaseFrame = (InTime.FrameNumber - GetExclusiveEndFrame() + Easing.GetEaseOutDuration()).Value;
1076   Объявляет — const double EaseOutInterp = (double(EaseFrame) + InTime.GetSubFrame()) / Easing.GetEaseOutDuration();
1078   Записывает в OutEaseOutValue значение 1.f - IMovieSceneEasingFunction::EvaluateWith(Easing.EaseOut, EaseOutInterp)
1080   Если (OutEaseOutInterp)
1082     Записывает в *OutEaseOutInterp значение EaseOutInterp
```

<a id="sym-1469671"></a>

## UMovieSceneSection::GetEaseInRange

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 1088 · function

```
TRange<FFrameNumber> UMovieSceneSection::GetEaseInRange() const
```

AST · строки 1088–1100

```
1090 Если (HasStartFrame() && Easing.GetEaseInDuration() > 0)
1092   Объявляет — TRangeBound<FFrameNumber> LowerBound = TRangeBound<FFrameNumber>::Inclusive(GetInclusiveStartFrame());
1093   Объявляет — TRangeBound<FFrameNumber> UpperBound = TRangeBound<FFrameNumber>::Inclusive(GetInclusiveStartFrame() + Easing.GetEaseInDuration());
1095   Записывает в UpperBound значение TRangeBound<FFrameNumber>::MinUpper(UpperBound, SectionRange.Value.GetUpperBound())
1096   Возвращает TRange<FFrameNumber>(LowerBound, UpperBound)
1099 Возвращает TRange<FFrameNumber>::Empty()
```

<a id="sym-1469672"></a>

## UMovieSceneSection::GetEaseOutRange

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 1103 · function

```
TRange<FFrameNumber> UMovieSceneSection::GetEaseOutRange() const
```

AST · строки 1103–1115

```
1105 Если (HasEndFrame() && Easing.GetEaseOutDuration() > 0)
1107   Объявляет — TRangeBound<FFrameNumber> UpperBound = TRangeBound<FFrameNumber>::Inclusive(GetExclusiveEndFrame());
1108   Объявляет — TRangeBound<FFrameNumber> LowerBound = TRangeBound<FFrameNumber>::Inclusive(GetExclusiveEndFrame() - Easing.GetEaseOutDuration());
1110   Записывает в LowerBound значение TRangeBound<FFrameNumber>::MaxLower(LowerBound, SectionRange.Value.GetLowerBound())
1111   Возвращает TRange<FFrameNumber>(LowerBound, UpperBound)
1114 Возвращает TRange<FFrameNumber>::Empty()
```

<a id="sym-1469673"></a>

## UMovieSceneSection::ShouldUpgradeEntityData

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 1118 · function

```
bool UMovieSceneSection::ShouldUpgradeEntityData(FArchive & Ar,FMovieSceneEvaluationCustomVersion::Type UpgradeVersion) const
```

AST · строки 1118–1121

```
1120 Возвращает Ar.IsLoading() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE) && GetLinkerCustomVersion(FMovieSceneEvaluationCustomVersion::GUID) < UpgradeVersion
```

<a id="sym-1469674"></a>

## UMovieSceneSection::IsLocalEvalDisabled

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 1125 · function

```
bool UMovieSceneSection::IsLocalEvalDisabled() const
```

AST · строки 1125–1136

```
1127 Если (bIsLocalEvalDisabled)
1129   Возвращает true
1131 Если (UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>())
1133   Возвращает Track->IsRowEvalDisabled(GetRowIndex(), /*bInCheckLocal=*/true)
1135 Возвращает false
```

<a id="sym-1469675"></a>

## UMovieSceneSection::PostEditChangeProperty

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 1138 · function

```
void UMovieSceneSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1138–1151

```
1140 Объявляет — static const FName NAME_SectionRange = GET_MEMBER_NAME_CHECKED(UMovieSceneSection, SectionRange);
1142 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1144 Если (PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.Property->GetFName() == NAME_SectionRange)
1146   Если (UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>())
1148     Вызывает Track->UpdateEasing()
```

<a id="sym-1469676"></a>

## UMovieSceneSection::PostPaste

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 1154 · function

```
void UMovieSceneSection::PostPaste()
```

AST · строки 1154–1172

```
1156 Если (UObject* DefaultEaseIn = Easing.EaseIn.GetObject())
1158   Вызывает DefaultEaseIn->ClearFlags(RF_Transient)
1160 Если (UObject* DefaultEaseOut = Easing.EaseOut.GetObject())
1162   Вызывает DefaultEaseOut->ClearFlags(RF_Transient)
1165 Перебор — for (UObject* Decoration : GetDecorations())
1167   Если (!Decoration->GetClass() || !Decoration->GetClass()->HasAnyClassFlags(CLASS_Transient))
1169     Вызывает Decoration->ClearFlags(RF_Transient)
```

<a id="sym-1469677"></a>

## UMovieSceneSection::GetCookOptimizationFlags

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 1174 · function

```
ECookOptimizationFlags UMovieSceneSection::GetCookOptimizationFlags() const
```

AST · строки 1174–1183

```
1176 Объявляет — UMovieSceneTrack* Track = GetTypedOuter<UMovieSceneTrack>();
1178 Если (UMovieSceneTrack::RemoveMutedTracksOnCook() && Track && Track->IsRowEvalDisabled(GetRowIndex()))
1180   Возвращает ECookOptimizationFlags::RemoveSection
1182 Возвращает ECookOptimizationFlags::None
```

<a id="sym-1469678"></a>

## UMovieSceneSection::RemoveForCook

Source/Runtime/MovieScene/Private/MovieSceneSection.cpp, строка 1185 · function

```
void UMovieSceneSection::RemoveForCook()
```

AST · строки 1185–1197

```
1187 Перебор — for (const FMovieSceneChannelEntry& Entry : GetChannelProxy().GetAllEntries())
1189   Перебор — for (FMovieSceneChannel* Channel : Entry.GetChannels())
1191     Если (Channel)
1193       Вызывает Channel->Reset()
```

<a id="sym-1469679"></a>

## UMovieSceneSequence::UMovieSceneSequence

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 28 · function

```
UMovieSceneSequence::UMovieSceneSequence(const FObjectInitializer & Init)
```

AST · строки 28–46

```
29 Инициализирует — : Super(Init)
31 Записывает в bParentContextsAreSignificant значение false
32 Записывает в bPlayableDirectly значение true
33 Записывает в SequenceFlags значение EMovieSceneSequenceFlags::None
34 Записывает в CompiledData значение nullptr
37 Если (HasAnyFlags(RF_ClassDefaultObject))
39   Вызывает UMovieSceneCompiledDataManager::GetPrecompiledData()
41   Ветка препроцессора — #if WITH_EDITOR
42     Вызывает UMovieSceneCompiledDataManager::GetPrecompiledData(EMovieSceneServerClientMask::Client)
43     Вызывает UMovieSceneCompiledDataManager::GetPrecompiledData(EMovieSceneServerClientMask::Server)
```

<a id="sym-1469680"></a>

## UMovieSceneSequence::MakeLocatorForObject

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 48 · function

```
bool UMovieSceneSequence::MakeLocatorForObject(UObject * Object,UObject * Context,FUniversalObjectLocator & OutLocator) const
```

AST · строки 48–57

```
50 Если (CanPossessObject(*Object, Context))
52   Вызывает OutLocator.Reset(Object, Context)
53   Возвращает true
56 Возвращает false
```

<a id="sym-1469681"></a>

## UMovieSceneSequence::GetBindingReferences

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 59 · function

```
const FMovieSceneBindingReferences * UMovieSceneSequence::GetBindingReferences() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 59–62

```
61 Возвращает nullptr
```

<a id="sym-1469682"></a>

## UMovieSceneSequence::GetBindingReferences

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 64 · function

```
FMovieSceneBindingReferences * UMovieSceneSequence::GetBindingReferences()
```

AST · строки 64–68

```
66 Объявляет — const FMovieSceneBindingReferences* Result = const_cast<const UMovieSceneSequence*>(this)->GetBindingReferences();
67 Возвращает const_cast<FMovieSceneBindingReferences*>(Result)
```

<a id="sym-1469683"></a>

## UMovieSceneSequence::LocateBoundObjects

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 70 · function

```
void UMovieSceneSequence::LocateBoundObjects(const FGuid & ObjectId,const UE::UniversalObjectLocator::FResolveParams & ResolveParams,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

Передаёт управление LocateBoundObjects с аргументами ObjectId, ResolveParams, nullptr, OutObjects. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает LocateBoundObjects(ObjectId, ResolveParams, nullptr, OutObjects)
```

<a id="sym-1469684"></a>

## UMovieSceneSequence::LocateBoundObjects

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 75 · function

```
void UMovieSceneSequence::LocateBoundObjects(const FGuid & ObjectId,const UE::UniversalObjectLocator::FResolveParams & ResolveParams,TSharedPtr<const FSharedPlaybackState> SharedPlaybackState,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST с фрагментами · строки 75–88

```
77 Объявляет — const FMovieSceneBindingReferences* Refs = GetBindingReferences();
78 Если (Refs)
80   Вызывает Refs->ResolveBinding(ObjectId, ResolveParams, OutObjects)
82 Иначе
84   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LocateBoundObjects(ObjectId, const_cast<UObject*>(ResolveParams.Context), OutObjects);
86   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1469685"></a>

## UMovieSceneSequence::FindBindingFromObject

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 90 · function

```
FGuid UMovieSceneSequence::FindBindingFromObject(UObject * InObject,UObject * Context) const
```

AST · строки 90–100

```
92 Если (InObject && Context)
94   Объявляет — TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(Context, const_cast<UMovieSceneSequence*>(this));
96   Возвращает FindBindingFromObject(InObject, SharedPlaybackState)
99 Возвращает FGuid()
```

<a id="sym-1469686"></a>

## UMovieSceneSequence::PostLoad

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 102 · function

```
void UMovieSceneSequence::PostLoad()
```

AST · строки 102–135

```
104 Объявляет — UMovieSceneCompiledDataManager* PrecompiledData = UMovieSceneCompiledDataManager::GetPrecompiledData();
106 Ветка препроцессора — #if WITH_EDITORONLY_DATA
108   Вызывает PrecompiledData->Reset(this)
111 Если (!HasAnyFlags(RF_ClassDefaultObject))
113   Вызывает PrecompiledData->LoadCompiledData(this)
115   Ветка препроцессора — #if !WITH_EDITOR
117     Записывает в CompiledData значение nullptr
118     Ветка препроцессора — #else
120       Если (!GIsEditor)
122         Записывает в CompiledData значение nullptr
127 Ветка препроцессора — #if DO_CHECK
128   Если (FPlatformProperties::RequiresCookedData() && !EnumHasAnyFlags(SequenceFlags, EMovieSceneSequenceFlags::Volatile) && !HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
130     Вызывает ensureAlwaysMsgf(PrecompiledData->FindDataID(this).IsValid(), TEXT("No precompiled movie scene data is present for sequence '%s'. This should have been generated and saved during cook."), *GetName())
134 Вызывает Super::PostLoad()
```

<a id="sym-1469687"></a>

## UMovieSceneSequence::BeginDestroy

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 137 · function

```
void UMovieSceneSequence::BeginDestroy()
```

AST · строки 137–145

```
139 Вызывает Super::BeginDestroy()
141 Если (!GExitPurge && !HasAnyFlags(RF_ClassDefaultObject))
143   Вызывает UMovieSceneCompiledDataManager::ReportSequenceDestroyed(this)
```

<a id="sym-1469688"></a>

## UMovieSceneSequence::PostDuplicate

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 147 · function

```
void UMovieSceneSequence::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 147–155

```
149 Если (bDuplicateForPIE)
151   Вызывает UMovieSceneCompiledDataManager::GetPrecompiledData()->Compile(this)
154 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1469689"></a>

## UMovieSceneSequence::OverrideNetworkMask

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 157 · function

```
EMovieSceneServerClientMask UMovieSceneSequence::OverrideNetworkMask(EMovieSceneServerClientMask InDefaultMask) const
```

AST · строки 157–160

```
159 Возвращает InDefaultMask
```

<a id="sym-1469690"></a>

## UMovieSceneSequence::PreSave

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 162 · function

```
void UMovieSceneSequence::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 162–196

```
164 Ветка препроцессора — #if WITH_EDITOR
165   Если (!HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
167     Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
168     Если (TargetPlatform && TargetPlatform->RequiresCookedData())
170       Объявляет — EMovieSceneServerClientMask NetworkMask = EMovieSceneServerClientMask::All;
171       Если (TargetPlatform->IsClientOnly())
173         Записывает в NetworkMask значение EMovieSceneServerClientMask::Client
175       Иначе
175         Если (!TargetPlatform->AllowAudioVisualData())
177           Записывает в NetworkMask значение EMovieSceneServerClientMask::Server
179       Записывает в NetworkMask значение OverrideNetworkMask(NetworkMask)
181       Если (ObjectSaveContext.IsCooking())
183         Вызывает OptimizeForCook()
186       Вызывает UMovieSceneCompiledDataManager::GetPrecompiledData(NetworkMask)->CopyCompiledData(this)
188     Иначе
188       Если (CompiledData)
191         Вызывает CompiledData->Reset()
195 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-1469691"></a>

## UMovieSceneSequence::Serialize

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 198 · function

```
void UMovieSceneSequence::Serialize(FArchive & Ar)
```

AST · строки 198–205

```
200 Вызывает Ar.UsingCustomVersion(FMovieSceneEvaluationCustomVersion::GUID)
201 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
202 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
204 Вызывает Super::Serialize(Ar)
```

<a id="sym-1469692"></a>

## UMovieSceneSequence::OptimizeForCook

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 209 · function

```
void UMovieSceneSequence::OptimizeForCook()
```

AST · строки 209–338

```
212 Объявляет — UE::MovieScene::FScopedSignedObjectModifySuppress SignatureChangeSupression(true);
214 Объявляет — UMovieScene* MovieScene = GetMovieScene();
215 Если (!MovieScene)
217   Завершает вызов без значения
221 Цикл — for (int32 TrackIndex = 0; TrackIndex < MovieScene->GetTracks().Num(); )
223   Объявляет — UMovieSceneTrack* Track = MovieScene->GetTracks()[TrackIndex];
224   Если (Track && Track->GetCookOptimizationFlags() == ECookOptimizationFlags::RemoveTrack)
226     Вызывает Track->RemoveForCook()
227     Вызывает MovieScene->RemoveTrack(*Track)
228     Вызывает UE_LOGF(LogMovieScene, Display, "Removing muted track: %ls from: %ls", *Track->GetDisplayName().ToString(), *GetPathName())
229     Переходит к следующей итерации — continue;
231   Операция — ++TrackIndex
238 Цикл — for (int32 TrackIndex = 0; TrackIndex < MovieScene->GetTracks().Num(); ++TrackIndex)
240   Объявляет — UMovieSceneTrack* Track = MovieScene->GetTracks()[TrackIndex];
241   Если (Track)
243     Цикл — for (int32 SectionIndex = 0; SectionIndex < Track->GetAllSections().Num(); )
245       Объявляет — UMovieSceneSection* Section = Track->GetAllSections()[SectionIndex];
246       Если (Section && Section->GetCookOptimizationFlags() == ECookOptimizationFlags::RemoveSection)
248         Вызывает Section->RemoveForCook()
249         Вызывает Track->RemoveSection(*Section)
250         Вызывает UE_LOGF(LogMovieScene, Display, "Removing muted section: %ls from: %ls", *Section->GetPathName(), *Track->GetDisplayName().ToString())
251         Переходит к следующей итерации — continue;
253       Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
255         Если (UMovieSceneSequence* SubSequence = SubSection->GetSequence())
257           Вызывает SubSequence->OptimizeForCook()
260       Операция — ++SectionIndex
266 Объявляет — const TArray<FMovieSceneBinding>& Bindings = ((const UMovieScene*)MovieScene)->GetBindings();
267 Цикл — for (int32 ObjectBindingIndex = 0; ObjectBindingIndex < Bindings.Num(); )
269   Объявляет — bool bRemoveObject = false;
272   Цикл — for (int32 TrackIndex = 0; TrackIndex < Bindings[ObjectBindingIndex].GetTracks().Num(); ++TrackIndex)
274     Объявляет — UMovieSceneTrack* Track = Bindings[ObjectBindingIndex].GetTracks()[TrackIndex];
275     Если (Track && Track->GetCookOptimizationFlags() == ECookOptimizationFlags::RemoveObject)
277       Записывает в bRemoveObject значение true
278       Выходит из ближайшего цикла или switch — break;
283   Цикл — for (int32 TrackIndex = 0; TrackIndex < Bindings[ObjectBindingIndex].GetTracks().Num(); )
285     Объявляет — UMovieSceneTrack* Track = Bindings[ObjectBindingIndex].GetTracks()[TrackIndex];
286     Если (Track && (Track->GetCookOptimizationFlags() == ECookOptimizationFlags::RemoveTrack || bRemoveObject))
288       Вызывает Track->RemoveForCook()
289       Вызывает MovieScene->RemoveTrack(*Track)
290       Вызывает UE_LOGF(LogMovieScene, Display, "Removing muted track: %ls from: %ls", *Track->GetDisplayName().ToString(), *GetPathName())
291       Переходит к следующей итерации — continue;
293     Операция — ++TrackIndex
298   Цикл — for (int32 TrackIndex = 0; TrackIndex < Bindings[ObjectBindingIndex].GetTracks().Num(); ++TrackIndex)
300     Объявляет — UMovieSceneTrack* Track = Bindings[ObjectBindingIndex].GetTracks()[TrackIndex];
301     Если (Track)
303       Цикл — for (int32 SectionIndex = 0; SectionIndex < Track->GetAllSections().Num(); )
305         Объявляет — UMovieSceneSection* Section = Track->GetAllSections()[SectionIndex];
306         Если (Section && (Section->GetCookOptimizationFlags() == ECookOptimizationFlags::RemoveSection || bRemoveObject))
308           Вызывает Section->RemoveForCook()
309           Вызывает Track->RemoveSection(*Section)
310           Вызывает UE_LOGF(LogMovieScene, Display, "Removing muted section: %ls from: %ls", *Section->GetPathName(), *Track->GetDisplayName().ToString())
311           Переходит к следующей итерации — continue;
313         Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
315           Если (UMovieSceneSequence* SubSequence = SubSection->GetSequence())
317             Вызывает SubSequence->OptimizeForCook()
320         Операция — ++SectionIndex
325   Если (bRemoveObject)
327     Объявляет — FGuid GuidToRemove = Bindings[ObjectBindingIndex].GetObjectGuid();
328     Объявляет — FText ObjectDisplayName = MovieScene->GetObjectDisplayName(GuidToRemove);
329     Вызывает UE_LOGF(LogMovieScene, Display, "Removing muted object: %ls from: %ls", *ObjectDisplayName.ToString(), *GetPathName())
330     Вызывает MovieScene->RemoveSpawnable(GuidToRemove)
331     Вызывает MovieScene->RemovePossessable(GuidToRemove)
333   Иначе
335     Операция — ++ObjectBindingIndex
```

<a id="sym-1469693"></a>

## UMovieSceneSequence::GetCompiledData

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 342 · function

```
UMovieSceneCompiledData * UMovieSceneSequence::GetCompiledData() const
```

AST · строки 342–345

```
344 Возвращает CompiledData
```

<a id="sym-1469694"></a>

## UMovieSceneSequence::GetOrCreateCompiledData

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 347 · function

```
UMovieSceneCompiledData * UMovieSceneSequence::GetOrCreateCompiledData()
```

AST · строки 347–362

```
349 Если (!CompiledData)
351   Записывает в CompiledData значение FindObject<UMovieSceneCompiledData>(this, TEXT("CompiledData"))
352   Если (CompiledData)
354     Вызывает CompiledData->Reset()
356   Иначе
358     Записывает в CompiledData значение NewObject<UMovieSceneCompiledData>(this, "CompiledData")
361 Возвращает CompiledData
```

<a id="sym-1469695"></a>

## UMovieSceneSequence::FindPossessableObjectId

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 364 · function

```
FGuid UMovieSceneSequence::FindPossessableObjectId(UObject & Object,UObject * Context) const
```

AST · строки 364–375

```
366 Объявляет — using namespace UE::MovieScene;
367 Объявляет — UMovieSceneSequence* ThisSequence = const_cast<UMovieSceneSequence*>(this);
368 Объявляет — TSharedRef<UE::MovieScene::FSharedPlaybackState> TransientPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(Context, ThisSequence);
369 Если (FMovieSceneEvaluationState* EvaluationState = TransientPlaybackState->FindCapability<FMovieSceneEvaluationState>())
371   Объявляет — FGuid ExistingID = EvaluationState->FindObjectId(Object, MovieSceneSequenceID::Root, TransientPlaybackState);
372   Возвращает ExistingID
374 Возвращает FGuid()
```

<a id="sym-1469696"></a>

## UMovieSceneSequence::FindBindingByTag

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 377 · function

```
FMovieSceneObjectBindingID UMovieSceneSequence::FindBindingByTag(FName InBindingName) const
```

AST · строки 377–389

```
379 Если (const TArray<FMovieSceneObjectBindingID>& Bindings = FindBindingsByTag(InBindingName); Bindings.Num() > 0)
381   Возвращает Bindings[0]
384 Вызывает FMessageLog("PIE") .Warning(NSLOCTEXT("UMovieSceneSequence", "FindNamedBinding_Warning", "Attempted to find a named binding that did not exist")) ->AddToken(FUObjectToken::Create(this))
388 Возвращает FMovieSceneObjectBindingID()
```

<a id="sym-1469697"></a>

## UMovieSceneSequence::FindBindingsByTag

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 391 · function

```
const TArray<FMovieSceneObjectBindingID> & UMovieSceneSequence::FindBindingsByTag(FName InBindingName) const
```

Границы Ctags · строки 391–405

```
393 Объявляет — const UMovieScene* MovieScene = GetMovieScene();
394 Если (MovieScene)
396   Объявляет — const FMovieSceneObjectBindingIDs* BindingIDs = MovieScene->AllTaggedBindings().Find(InBindingName);
397   Если (BindingIDs)
399     Возвращает BindingIDs->IDs
403 Объявляет — static TArray<FMovieSceneObjectBindingID> EmptyBindings;
404 Возвращает EmptyBindings
```

<a id="sym-1469698"></a>

## UMovieSceneSequence::GetEarliestTimecodeSource

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 407 · function

```
FMovieSceneTimecodeSource UMovieSceneSequence::GetEarliestTimecodeSource() const
```

AST · строки 407–416

```
409 Объявляет — const UMovieScene* MovieScene = GetMovieScene();
410 Если (!MovieScene)
412   Возвращает FMovieSceneTimecodeSource()
415 Возвращает MovieScene->GetEarliestTimecodeSource()
```

<a id="sym-1469699"></a>

## UMovieSceneSequence::CreateDirectorInstance

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 418 · function

```
UObject * UMovieSceneSequence::CreateDirectorInstance(IMovieScenePlayer & Player,FMovieSceneSequenceID SequenceID)
```

AST · строки 418–421

```
420 Возвращает CreateDirectorInstance(Player.GetSharedPlaybackState(), SequenceID)
```

<a id="sym-1469700"></a>

## UMovieSceneSequence::IsTrackSupported

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 425 · function

```
ETrackSupport UMovieSceneSequence::IsTrackSupported(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

AST · строки 425–433

```
427 Если (!UMovieScene::IsTrackClassAllowed(InTrackClass))
429   Возвращает ETrackSupport::NotSupported
432 Возвращает IsTrackSupportedImpl(InTrackClass)
```

<a id="sym-1469701"></a>

## UMovieSceneSequence::IsFilterSupported

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 435 · function

```
bool UMovieSceneSequence::IsFilterSupported(const FString & InFilterName) const
```

Возвращает результат IsFilterSupportedImpl с аргументами InFilterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает IsFilterSupportedImpl(InFilterName)
```

<a id="sym-1469702"></a>

## UMovieSceneSequence::IsSubSequenceCompatible

Source/Runtime/MovieScene/Private/MovieSceneSequence.cpp, строка 442 · function

```
bool UMovieSceneSequence::IsSubSequenceCompatible(const UMovieSceneSequence & SubSequence) const
```

AST · строки 442–449

```
444 Если (IsCompatibleSubSequence(SubSequence))
446   Возвращает SubSequence.IsCompatibleAsSubSequence(*this)
448 Возвращает false
```

<a id="sym-1469703"></a>

## FMovieSceneSequenceInstanceDataPtr::FMovieSceneSequenceInstanceDataPtr

Source/Runtime/MovieScene/Private/MovieSceneSequenceInstanceData.cpp, строка 9 · function

```
FMovieSceneSequenceInstanceDataPtr::FMovieSceneSequenceInstanceDataPtr(const FMovieSceneSequenceInstanceDataPtr & RHS)
```

AST · строки 9–12

```
11 Записывает в *this значение RHS
```

<a id="sym-1469704"></a>

## FMovieSceneSequenceInstanceDataPtr::operator =

Source/Runtime/MovieScene/Private/MovieSceneSequenceInstanceData.cpp, строка 14 · function

```
FMovieSceneSequenceInstanceDataPtr & FMovieSceneSequenceInstanceDataPtr::operator =(const FMovieSceneSequenceInstanceDataPtr & RHS)
```

Границы Ctags · строки 14–26

```
16 Если (RHS.IsValid())
18   Объявляет — UScriptStruct::ICppStructOps& StructOps = *RHS->GetScriptStruct().GetCppStructOps();
20   Объявляет — void* Allocation = Reserve(StructOps.GetSize(), StructOps.GetAlignment());
21   Вызывает StructOps.Construct(Allocation)
22   Вызывает StructOps.Copy(Allocation, &RHS.GetValue(), 1)
25 Возвращает *this
```

<a id="sym-1469705"></a>

## FMovieSceneSequenceInstanceDataPtr::Serialize

Source/Runtime/MovieScene/Private/MovieSceneSequenceInstanceData.cpp, строка 28 · function

```
bool FMovieSceneSequenceInstanceDataPtr::Serialize(FArchive & Ar)
```

AST · строки 28–32

```
30 Объявляет — bool bShouldWarn = !WITH_EDITORONLY_DATA;
31 Возвращает SerializeInlineValue(*this, Ar, bShouldWarn)
```

<a id="sym-1469706"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMovieSceneRepl,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1469707"></a>

## FMovieSceneSequenceLoopCount::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 77 · function

```
bool FMovieSceneSequenceLoopCount::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 77–86

```
79 Если (Tag.Type == NAME_IntProperty)
81   Операция — Slot << Value
82   Возвращает true
85 Возвращает false
```

<a id="sym-1469708"></a>

## FMovieSceneSequencePlaybackSettings::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 88 · function

```
bool FMovieSceneSequencePlaybackSettings::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 88–97

```
90 Если (Tag.GetType().IsStruct("LevelSequencePlaybackSettings"))
92   Вызывает StaticStruct()->SerializeItem(Slot, this, nullptr)
93   Возвращает true
96 Возвращает false
```

<a id="sym-1469709"></a>

## FMovieSceneSequencePlaybackParams::GetPlaybackPosition

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 99 · function

```
FFrameTime FMovieSceneSequencePlaybackParams::GetPlaybackPosition(UMovieSceneSequencePlayer * Player) const
```

AST · строки 99–131

```
101 Объявляет — FFrameTime PlaybackPosition = Player->GetCurrentTime().Time;
103 Если (PositionType == EMovieScenePositionType::Frame)
105   Записывает в PlaybackPosition значение Frame
107 Иначе
107   Если (PositionType == EMovieScenePositionType::Time)
109     Записывает в PlaybackPosition значение Time * Player->GetFrameRate()
111   Иначе
111     Если (PositionType == EMovieScenePositionType::MarkedFrame)
113       Объявляет — UMovieScene* MovieScene = Player->GetSequence() ? Player->GetSequence()->GetMovieScene() : nullptr;
115       Если (MovieScene)
117         Объявляет — int32 MarkedIndex = MovieScene->FindMarkedFrameByLabel(MarkedFrame);
119         Если (MarkedIndex != INDEX_NONE)
121           Записывает в PlaybackPosition значение ConvertFrameTime(MovieScene->GetMarkedFrames()[MarkedIndex].FrameNumber, MovieScene->GetTickResolution(), MovieScene->GetDisplayRate())
125     Иначе
125       Если (PositionType == EMovieScenePositionType::Timecode)
127         Записывает в PlaybackPosition значение Timecode.ToFrameNumber(Player->GetFrameRate())
130 Возвращает PlaybackPosition
```

<a id="sym-1469710"></a>

## FMovieSceneSequencePlaybackParams::GetPlaybackPosition

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 133 · function

```
FFrameTime FMovieSceneSequencePlaybackParams::GetPlaybackPosition(UMovieSceneSequence * Sequence) const
```

AST · строки 133–169

```
135 Объявляет — FFrameTime PlaybackPosition;
137 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
138 Если (!MovieScene)
140   Возвращает PlaybackPosition
143 Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
144 Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
146 Если (PositionType == EMovieScenePositionType::Frame)
148   Записывает в PlaybackPosition значение Frame
150 Иначе
150   Если (PositionType == EMovieScenePositionType::Time)
152     Записывает в PlaybackPosition значение Time * DisplayRate
154   Иначе
154     Если (PositionType == EMovieScenePositionType::MarkedFrame)
156       Объявляет — int32 MarkedIndex = MovieScene->FindMarkedFrameByLabel(MarkedFrame);
158       Если (MarkedIndex != INDEX_NONE)
160         Записывает в PlaybackPosition значение ConvertFrameTime(MovieScene->GetMarkedFrames()[MarkedIndex].FrameNumber, TickResolution, DisplayRate)
163     Иначе
163       Если (PositionType == EMovieScenePositionType::Timecode)
165         Записывает в PlaybackPosition значение Timecode.ToFrameNumber(DisplayRate)
168 Возвращает PlaybackPosition
```

<a id="sym-1469711"></a>

## UMovieSceneSequencePlayer::UMovieSceneSequencePlayer

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 171 · function

```
UMovieSceneSequencePlayer::UMovieSceneSequencePlayer(const FObjectInitializer & Init)
```

AST · строки 171–193

```
172 Инициализирует — : Super(Init) , Status(EMovieScenePlayerStatus::Stopped) , bReversePlayback(false) , bPendingOnStartedPlaying(false) , TimeControllerState(ETimeControllerState::ReadyToPlay) , bIsAsyncUpdate(false) , bSkipNextUpdate(false) , bUpdateNetSync(false) , bWarnZeroDuration(true) , Sequence(nullptr) , StartTime(0) , DurationFrames(0) , DurationSubFrames(0.f) , CurrentNumLoops(0) , SerialNumber(0) , CurrentRunner(nullptr)
189 Вызывает PlayPosition.Reset(FFrameTime(0))
191 Записывает в NetSyncProps.LastKnownPosition значение FFrameTime(0)
192 Записывает в NetSyncProps.LastKnownStatus значение Status
```

<a id="sym-1469712"></a>

## UMovieSceneSequencePlayer::~UMovieSceneSequencePlayer

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 195 · function

```
UMovieSceneSequencePlayer::~UMovieSceneSequencePlayer()
```

AST · строки 195–209

```
197 Если (GEngine && OldMaxTickRate.IsSet())
199   Вызывает GEngine->SetMaxFPS(OldMaxTickRate.GetValue())
202 Если (bOverridingDynResFrameTimeBudget)
204   Объявляет — static IConsoleVariable* CVarDynResFrameTimeBudget = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DynamicRes.FrameTimeBudget"));
205   Вызывает CVarDynResFrameTimeBudget->Unset(ECVF_SetByCode)
207   Записывает в bOverridingDynResFrameTimeBudget значение false
```

<a id="sym-1469713"></a>

## UMovieSceneSequencePlayer::UpdateNetworkSyncProperties

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 211 · function

```
void UMovieSceneSequencePlayer::UpdateNetworkSyncProperties()
```

AST · строки 211–220

```
213 Если (HasAuthority())
215   Записывает в NetSyncProps.LastKnownPosition значение PlayPosition.GetCurrentPosition()
216   Записывает в NetSyncProps.LastKnownStatus значение Status
217   Записывает в NetSyncProps.LastKnownNumLoops значение CurrentNumLoops
218   Записывает в NetSyncProps.LastKnownSerialNumber значение SerialNumber
```

<a id="sym-1469714"></a>

## UMovieSceneSequencePlayer::GetLifetimeReplicatedProps

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 222 · function

```
void UMovieSceneSequencePlayer::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 222–233

```
224 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
226 Вызывает DOREPLIFETIME(UMovieSceneSequencePlayer, NetSyncProps)
227 Вызывает DOREPLIFETIME(UMovieSceneSequencePlayer, bReversePlayback)
228 Вызывает DOREPLIFETIME(UMovieSceneSequencePlayer, StartTime)
229 Вызывает DOREPLIFETIME(UMovieSceneSequencePlayer, DurationFrames)
230 Вызывает DOREPLIFETIME(UMovieSceneSequencePlayer, DurationSubFrames)
231 Вызывает DOREPLIFETIME(UMovieSceneSequencePlayer, PlaybackSettings)
232 Вызывает DOREPLIFETIME(UMovieSceneSequencePlayer, Observer)
```

<a id="sym-1469715"></a>

## UMovieSceneSequencePlayer::GetPlaybackStatus

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 235 · function

```
EMovieScenePlayerStatus::Type UMovieSceneSequencePlayer::GetPlaybackStatus() const
```

AST · строки 235–238

```
237 Возвращает Status
```

<a id="sym-1469716"></a>

## UMovieSceneSequencePlayer::GetSpawnRegister

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 240 · function

```
FMovieSceneSpawnRegister & UMovieSceneSequencePlayer::GetSpawnRegister()
```

Границы Ctags · строки 240–243

```
242 Возвращает SpawnRegister.IsValid() ? *SpawnRegister : IMovieScenePlayer::GetSpawnRegister()
```

<a id="sym-1469717"></a>

## UMovieSceneSequencePlayer::ResolveBoundObjects

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 245 · function

```
void UMovieSceneSequencePlayer::ResolveBoundObjects(UE::UniversalObjectLocator::FResolveParams & ResolveParams,const FGuid & InBindingId,FMovieSceneSequenceID SequenceID,UMovieSceneSequence & InSequence,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 245–254

```
247 Объявляет — using namespace UE::MovieScene;
248 Объявляет — bool bAllowDefault = PlaybackClient ? PlaybackClient->RetrieveBindingOverrides(InBindingId, SequenceID, OutObjects) : true;
250 Если (bAllowDefault)
252   Вызывает InSequence.LocateBoundObjects(InBindingId, ResolveParams, FindSharedPlaybackState(), OutObjects)
```

<a id="sym-1469718"></a>

## UMovieSceneSequencePlayer::Play

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 256 · function

```
void UMovieSceneSequencePlayer::Play()
```

AST · строки 256–266

```
258 Если (NeedsQueueLatentAction())
260   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UMovieSceneSequencePlayer::Play))
261   Завершает вызов без значения
264 Записывает в bReversePlayback значение false
265 Вызывает PlayInternal()
```

<a id="sym-1469719"></a>

## UMovieSceneSequencePlayer::PlayReverse

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 268 · function

```
void UMovieSceneSequencePlayer::PlayReverse()
```

AST · строки 268–278

```
270 Если (NeedsQueueLatentAction())
272   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UMovieSceneSequencePlayer::PlayReverse))
273   Завершает вызов без значения
276 Записывает в bReversePlayback значение true
277 Вызывает PlayInternal()
```

<a id="sym-1469720"></a>

## UMovieSceneSequencePlayer::ChangePlaybackDirection

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 280 · function

```
void UMovieSceneSequencePlayer::ChangePlaybackDirection()
```

AST · строки 280–290

```
282 Если (NeedsQueueLatentAction())
284   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UMovieSceneSequencePlayer::ChangePlaybackDirection))
285   Завершает вызов без значения
288 Записывает в bReversePlayback значение !bReversePlayback
289 Вызывает PlayInternal()
```

<a id="sym-1469721"></a>

## UMovieSceneSequencePlayer::PlayLooping

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 292 · function

```
void UMovieSceneSequencePlayer::PlayLooping(int32 NumLoops)
```

AST · строки 292–308

```
294 Если (NeedsQueueLatentAction())
296   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UMovieSceneSequencePlayer::PlayLooping, NumLoops))
297   Завершает вызов без значения
301 Если (!CachedPlaybackSettings.IsSet())
303   Записывает в CachedPlaybackSettings значение PlaybackSettings
306 Записывает в PlaybackSettings.LoopCount.Value значение NumLoops
307 Вызывает PlayInternal()
```

<a id="sym-1469722"></a>

## UMovieSceneSequencePlayer::PlayInternal

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 310 · function

```
void UMovieSceneSequencePlayer::PlayInternal()
```

AST · строки 310–366

```
312 Если (Observer && !Observer->CanObserveSequence())
314   Завершает вызов без значения
317 Если (NeedsQueueLatentAction())
319   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UMovieSceneSequencePlayer::PlayInternal))
320   Завершает вызов без значения
323 Если (!IsPlaying() && Sequence && CanPlay() && TimeControllerState == ETimeControllerState::ReadyToPlay)
325   Объявляет — const FString SequenceName = GetSequenceName(true);
326   Вызывает UE_LOGF(LogMovieScene, Verbose, "PlayInternal - %ls (current status: %ls)", *SequenceName, *UEnum::GetValueAsString(Status))
329   Записывает в Status значение EMovieScenePlayerStatus::Playing
331   Объявляет — float PlayRate = bReversePlayback ? -PlaybackSettings.PlayRate : PlaybackSettings.PlayRate;
334   Если (GetCurrentTime().Time == GetLastValidTime())
336     Если (PlayRate > 0.f)
338       Вызывает SetPlaybackPosition(FMovieSceneSequencePlaybackParams(FFrameTime(StartTime), EUpdatePositionMethod::Jump))
341   Иначе
341     Если (GetCurrentTime().Time == FFrameTime(StartTime))
343       Если (PlayRate < 0.f)
345         Вызывает SetPlaybackPosition(FMovieSceneSequencePlaybackParams(GetLastValidTime(), EUpdatePositionMethod::Jump))
350   Если (PlaybackSettings.FinishCompletionStateOverride == EMovieSceneCompletionModeOverride::ForceRestoreState)
352     Вызывает RootTemplateInstance.EnableGlobalPreAnimatedStateCapture()
355   Вызывает TimeController->PrepareToPlay(GetCurrentTime())
356   Если (TimeController->IsReadyToPlay())
358     Вызывает StartTimeControllerAndBroadcastPlayState()
359     Записывает в TimeControllerState значение ETimeControllerState::ReadyToPlay
361   Иначе
363     Записывает в TimeControllerState значение ETimeControllerState::PreparingToPlay
```

<a id="sym-1469723"></a>

## UMovieSceneSequencePlayer::Pause

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 368 · function

```
void UMovieSceneSequencePlayer::Pause()
```

AST · строки 368–425

```
370 Если (Observer && !Observer->CanObserveSequence())
372   Завершает вызов без значения
375 Если (NeedsQueueLatentAction())
377   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UMovieSceneSequencePlayer::Pause))
378   Завершает вызов без значения
381 Объявляет — const FString SequenceName = GetSequenceName(true);
382 Вызывает UE_LOGF(LogMovieScene, Verbose, "Pause - %ls (current status: %ls)", *SequenceName, *UEnum::GetValueAsString(Status))
384 Если (IsPlaying())
386   Записывает в Status значение EMovieScenePlayerStatus::Paused
387   Вызывает TimeController->StopPlaying(GetCurrentTime())
389   Вызывает PauseOnFrame.Reset()
390   Вызывает LastTickGameTimeSeconds.Reset()
392   Объявляет — auto FinishPause = [this] { this->RunLatentActions(); this->UpdateNetworkSyncProperties(); const FString SequenceName = this->GetSequenceName(true); UE_LOGF(LogMovieScene, Verbose, "Paused - %ls", *SequenceName); if (this->OnPause.IsBound()) { this->OnPause.Broadcast(); } };
407   Если (TSharedPtr<FMovieSceneEntitySystemRunner> Runner = RootTemplateInstance.GetRunner())
409     Объявляет — FMovieSceneEvaluationRange CurrentTimeRange = PlayPosition.GetCurrentPositionAsRange();
411     Если (PlaybackClient)
413       Вызывает PlaybackClient->WarpEvaluationRange(CurrentTimeRange)
416     Объявляет — const FMovieSceneContext Context(CurrentTimeRange, EMovieScenePlayerStatus::Stopped);
418     Вызывает Runner->QueueUpdate(Context, RootTemplateInstance.GetRootInstanceHandle(), FSimpleDelegate::CreateWeakLambda(this, FinishPause))
420   Иначе
422     Вызывает FinishPause()
```

<a id="sym-1469724"></a>

## UMovieSceneSequencePlayer::Pause::__anon8cabfce40102

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 393 · function

```
UMovieSceneSequencePlayer::Pause::__anon8cabfce40102
```

Лямбда AST · строки 393–404

```
392 Захват лямбды — [this]
394 Вызывает this->RunLatentActions()
395 Вызывает this->UpdateNetworkSyncProperties()
397 Объявляет — const FString SequenceName = this->GetSequenceName(true);
398 Вызывает UE_LOGF(LogMovieScene, Verbose, "Paused - %ls", *SequenceName)
400 Если (this->OnPause.IsBound())
402   Вызывает this->OnPause.Broadcast()
```

<a id="sym-1469725"></a>

## UMovieSceneSequencePlayer::Scrub

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 427 · function

```
void UMovieSceneSequencePlayer::Scrub()
```

AST · строки 427–433

```
429 Записывает в Status значение EMovieScenePlayerStatus::Scrubbing
430 Вызывает TimeController->StopPlaying(GetCurrentTime())
432 Вызывает UpdateNetworkSyncProperties()
```

<a id="sym-1469726"></a>

## UMovieSceneSequencePlayer::Stop

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 435 · function

```
void UMovieSceneSequencePlayer::Stop()
```

AST · строки 435–438

```
437 Вызывает StopInternal(bReversePlayback ? GetLastValidTime() : FFrameTime(StartTime))
```

<a id="sym-1469727"></a>

## UMovieSceneSequencePlayer::StopAtCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 440 · function

```
void UMovieSceneSequencePlayer::StopAtCurrentTime()
```

AST · строки 440–443

```
442 Вызывает StopInternal(PlayPosition.GetCurrentPosition())
```

<a id="sym-1469728"></a>

## UMovieSceneSequencePlayer::StopInternal

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 445 · function

```
void UMovieSceneSequencePlayer::StopInternal(FFrameTime TimeToResetTo)
```

AST · строки 445–567

```
447 Если (Observer && !Observer->CanObserveSequence())
449   Завершает вызов без значения
452 Если (NeedsQueueLatentAction())
454   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UMovieSceneSequencePlayer::StopInternal, TimeToResetTo))
455   Завершает вызов без значения
458 Объявляет — const FString SequenceName = GetSequenceName(true);
459 Вызывает UE_LOGF(LogMovieScene, Verbose, "StopInternal - %ls (at: %ls, current status: %ls)", *SequenceName, *LexToString(TimeToResetTo), *UEnum::GetValueAsString(Status))
464 Записывает в TimeControllerState значение ETimeControllerState::ReadyToPlay
466 Если (IsPlaying() || IsPaused())
468   Записывает в Status значение EMovieScenePlayerStatus::Stopped
471   Вызывает PlayPosition.Reset(TimeToResetTo)
472   Если (TimeController.IsValid())
474     Вызывает TimeController->StopPlaying(GetCurrentTime())
477   Записывает в CurrentNumLoops значение 0
478   Вызывает PauseOnFrame.Reset()
479   Вызывает LastTickGameTimeSeconds.Reset()
482   Если (CachedPlaybackSettings.IsSet())
484     Записывает в PlaybackSettings значение CachedPlaybackSettings.GetValue()
485     Вызывает CachedPlaybackSettings.Reset()
488   Если (PlaybackSettings.FinishCompletionStateOverride == EMovieSceneCompletionModeOverride::ForceRestoreState)
490     Вызывает RestorePreAnimatedState()
492   Иначе
492     Если (PlaybackSettings.FinishCompletionStateOverride == EMovieSceneCompletionModeOverride::ForceKeepState)
494       Вызывает DiscardPreAnimatedState()
498   Объявляет — auto OnFlushed = [this, TimeToResetTo] { if (this->OldMaxTickRate.IsSet()) { GEngine->SetMaxFPS(OldMaxTickRate.GetValue()); this->OldMaxTickRate.Reset(); } if (bOverridingDynResFrameTimeBudget) { static IConsoleVariable* CVarDynResFrameTimeBudget = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DynamicRes.FrameTimeBudget")); CVarDynResFrameTimeBudget->Unset(ECVF_SetByCode); bOverridingDynResFrameTimeBudget = false; } this->UpdateNetworkSyncProperties(); const FString SequenceName = this->GetSequenceName(true); UE_LOGF(LogMovieScene, Verbose, "Stopped - %ls", *SequenceName); if (this->HasAuthority()) { // Explicitly handle Stop() events through an RPC call this->RPC_OnStopEvent(TimeToResetTo, SerialNumber + 1); } this->OnStopped(); if (this->OnStop.IsBound()) { this->OnStop.Broadcast(); } this->RunLatentActions(); };
535   Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> Runner = RootTemplateInstance.GetRunner();
537   Если (Runner)
540     Если (Runner->QueueFinalUpdate(RootTemplateInstance.GetRootInstanceHandle(), FSimpleDelegate::CreateWeakLambda(this, OnFlushed)))
542       Вызывает Runner->Flush()
546 Иначе
546   Если (RootTemplateInstance.IsValid() && RootTemplateInstance.HasEverUpdated())
548     Если (PlaybackSettings.FinishCompletionStateOverride == EMovieSceneCompletionModeOverride::ForceRestoreState)
550       Вызывает RestorePreAnimatedState()
552     Иначе
552       Если (PlaybackSettings.FinishCompletionStateOverride == EMovieSceneCompletionModeOverride::ForceKeepState)
554         Вызывает DiscardPreAnimatedState()
557     Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> Runner = RootTemplateInstance.GetRunner();
558     Если (Runner)
561       Если (Runner->QueueFinalUpdate(RootTemplateInstance.GetRootInstanceHandle()))
563         Вызывает Runner->Flush()
```

<a id="sym-1469729"></a>

## UMovieSceneSequencePlayer::StopInternal::__anon8cabfce40202

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 499 · function

```
UMovieSceneSequencePlayer::StopInternal::__anon8cabfce40202
```

Лямбда AST · строки 499–533

```
498 Захват лямбды — [this, TimeToResetTo]
500 Если (this->OldMaxTickRate.IsSet())
502   Вызывает GEngine->SetMaxFPS(OldMaxTickRate.GetValue())
503   Вызывает this->OldMaxTickRate.Reset()
506 Если (bOverridingDynResFrameTimeBudget)
508   Объявляет — static IConsoleVariable* CVarDynResFrameTimeBudget = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DynamicRes.FrameTimeBudget"));
509   Вызывает CVarDynResFrameTimeBudget->Unset(ECVF_SetByCode)
511   Записывает в bOverridingDynResFrameTimeBudget значение false
514 Вызывает this->UpdateNetworkSyncProperties()
516 Объявляет — const FString SequenceName = this->GetSequenceName(true);
517 Вызывает UE_LOGF(LogMovieScene, Verbose, "Stopped - %ls", *SequenceName)
519 Если (this->HasAuthority())
522   Вызывает this->RPC_OnStopEvent(TimeToResetTo, SerialNumber + 1)
525 Вызывает this->OnStopped()
527 Если (this->OnStop.IsBound())
529   Вызывает this->OnStop.Broadcast()
532 Вызывает this->RunLatentActions()
```

<a id="sym-1469730"></a>

## UMovieSceneSequencePlayer::FinishPlaybackInternal

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 569 · function

```
void UMovieSceneSequencePlayer::FinishPlaybackInternal(FFrameTime TimeToFinishAt)
```

AST · строки 569–588

```
571 Если (PlaybackSettings.bPauseAtEnd)
573   Вызывает Pause()
575 Иначе
577   Вызывает StopInternal(TimeToFinishAt)
580 Вызывает TimeController->StopPlaying(GetCurrentTime())
582 Если (OnFinished.IsBound())
584   Вызывает OnFinished.Broadcast()
587 Вызывает OnNativeFinished.ExecuteIfBound()
```

<a id="sym-1469731"></a>

## UMovieSceneSequencePlayer::GoToEndAndStop

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 590 · function

```
void UMovieSceneSequencePlayer::GoToEndAndStop()
```

AST · строки 590–602

```
592 Объявляет — FFrameTime LastValidTime = GetLastValidTime();
594 Если (PlayPosition.GetCurrentPosition() == LastValidTime && Status == EMovieScenePlayerStatus::Stopped)
596   Завершает вызов без значения
599 Записывает в Status значение EMovieScenePlayerStatus::Playing
600 Вызывает SetPlaybackPosition(FMovieSceneSequencePlaybackParams(LastValidTime, EUpdatePositionMethod::Jump))
601 Вызывает StopInternal(LastValidTime)
```

<a id="sym-1469732"></a>

## UMovieSceneSequencePlayer::GetCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 604 · function

```
FQualifiedFrameTime UMovieSceneSequencePlayer::GetCurrentTime() const
```

AST · строки 604–608

```
606 Объявляет — FFrameTime Time = PlayPosition.GetCurrentPosition();
607 Возвращает FQualifiedFrameTime(Time, PlayPosition.GetInputRate())
```

<a id="sym-1469733"></a>

## UMovieSceneSequencePlayer::GetDuration

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 610 · function

```
FQualifiedFrameTime UMovieSceneSequencePlayer::GetDuration() const
```

AST · строки 610–613

```
612 Возвращает FQualifiedFrameTime(FFrameTime(DurationFrames, DurationSubFrames), PlayPosition.GetInputRate())
```

<a id="sym-1469734"></a>

## UMovieSceneSequencePlayer::GetFrameDuration

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 615 · function

```
int32 UMovieSceneSequencePlayer::GetFrameDuration() const
```

AST · строки 615–618

```
617 Возвращает DurationFrames
```

<a id="sym-1469735"></a>

## UMovieSceneSequencePlayer::SetFrameRate

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 620 · function

```
void UMovieSceneSequencePlayer::SetFrameRate(FFrameRate FrameRate)
```

AST · строки 620–644

```
622 Если (!FrameRate.IsValid() || FrameRate.Numerator <= 0)
624   Объявляет — const FString SequenceName = GetSequenceName(true);
625   Вызывает UE_LOGF(LogMovieScene, Error, "Attempting to set sequence %ls with an invalid frame rate: %ls", *SequenceName, *FrameRate.ToPrettyText().ToString())
626   Завершает вызов без значения
629 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
630 Если (MovieScene)
632   Если (MovieScene->GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked && !FrameRate.IsMultipleOf(MovieScene->GetTickResolution()))
634     Вызывает UE_LOGF(LogMovieScene, Warning, "Attempting to play back a sequence with tick resolution of %f ticks per second frame locked to %f fps, which is not a multiple of the resolution.", MovieScene->GetTickResolution().AsDecimal(), FrameRate.AsDecimal())
638 Объявляет — FFrameRate CurrentInputRate = PlayPosition.GetInputRate();
640 Записывает в StartTime значение ConvertFrameTime(StartTime, CurrentInputRate, FrameRate).FloorToFrame()
641 Записывает в DurationFrames значение ConvertFrameTime(FFrameNumber(DurationFrames), CurrentInputRate, FrameRate).RoundToFrame().Value
643 Вызывает PlayPosition.SetTimeBase(FrameRate, PlayPosition.GetOutputRate(), PlayPosition.GetEvaluationType())
```

<a id="sym-1469736"></a>

## UMovieSceneSequencePlayer::SetFrameRange

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 646 · function

```
void UMovieSceneSequencePlayer::SetFrameRange(int32 NewStartTime,int32 Duration,float SubFrames)
```

AST · строки 646–675

```
648 Записывает в Duration значение FMath::Max(Duration, 0)
650 Записывает в StartTime значение NewStartTime
651 Записывает в DurationFrames значение Duration
652 Записывает в DurationSubFrames значение SubFrames
654 Объявляет — TOptional<FFrameTime> CurrentTime = PlayPosition.GetCurrentPosition();
655 Если (CurrentTime.IsSet())
657   Объявляет — FFrameTime LastValidTime = GetLastValidTime();
659   Если (CurrentTime.GetValue() < StartTime)
661     Вызывает PlayPosition.Reset(StartTime)
663   Иначе
663     Если (CurrentTime.GetValue() > LastValidTime)
665       Вызывает PlayPosition.Reset(LastValidTime)
669 Если (TimeController.IsValid())
671   Вызывает TimeController->Reset(GetCurrentTime())
674 Вызывает UpdateNetworkSyncProperties()
```

<a id="sym-1469737"></a>

## UMovieSceneSequencePlayer::SetTimeRange

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 677 · function

```
void UMovieSceneSequencePlayer::SetTimeRange(float StartTimeSeconds,float DurationSeconds)
```

AST · строки 677–685

```
679 Объявляет — const FFrameRate Rate = PlayPosition.GetInputRate();
681 Объявляет — const FFrameNumber StartFrame = ( StartTimeSeconds * Rate ).FloorToFrame();
682 Объявляет — const FFrameNumber Duration = ( DurationSeconds * Rate ).RoundToFrame();
684 Вызывает SetFrameRange(StartFrame.Value, Duration.Value)
```

<a id="sym-1469738"></a>

## UMovieSceneSequencePlayer::PlayTo

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 687 · function

```
void UMovieSceneSequencePlayer::PlayTo(FMovieSceneSequencePlaybackParams InPlaybackParams,FMovieSceneSequencePlayToParams PlayToParams)
```

AST · строки 687–702

```
689 Объявляет — FPauseOnArgs Args;
690 Записывает в Args.Time значение InPlaybackParams.GetPlaybackPosition(this)
691 Записывает в Args.bExclusive значение PlayToParams.bExclusive
692 Записывает в PauseOnFrame значение Args
694 Если (GetCurrentTime().Time < Args.Time)
696   Вызывает Play()
698 Иначе
700   Вызывает PlayReverse()
```

<a id="sym-1469739"></a>

## UMovieSceneSequencePlayer::SetPlaybackPosition

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 704 · function

```
void UMovieSceneSequencePlayer::SetPlaybackPosition(FMovieSceneSequencePlaybackParams InPlaybackParams)
```

AST · строки 704–732

```
706 Если (Observer && !Observer->CanObserveSequence())
708   Завершает вызов без значения
711 Если (!Sequence)
713   Завершает вызов без значения
716 Если (NeedsQueueLatentAction())
718   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UMovieSceneSequencePlayer::SetPlaybackPosition, InPlaybackParams))
719   Завершает вызов без значения
722 Объявляет — FFrameTime NewPosition = InPlaybackParams.GetPlaybackPosition(this);
724 Вызывает UpdateTimeCursorPosition(NewPosition, InPlaybackParams.UpdateMethod, InPlaybackParams.bHasJumped)
726 Вызывает TimeController->Reset(GetCurrentTime())
728 Если (HasAuthority())
730   Вызывает RPC_ExplicitServerUpdateEvent(InPlaybackParams.UpdateMethod, NewPosition, SerialNumber + 1)
```

<a id="sym-1469740"></a>

## UMovieSceneSequencePlayer::RestoreState

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 734 · function

```
void UMovieSceneSequencePlayer::RestoreState()
```

AST · строки 734–742

```
736 Если (PlaybackSettings.FinishCompletionStateOverride != EMovieSceneCompletionModeOverride::ForceRestoreState)
738   Вызывает UE_LOGF(LogMovieScene, Warning, "Attempting to restore pre-animated state for a player that was not set to capture pre-animated state. Please set PlaybackSettings.FinishCompletionStateOverride to ForceRestoreState")
741 Вызывает RestorePreAnimatedState()
```

<a id="sym-1469741"></a>

## UMovieSceneSequencePlayer::SetCompletionModeOverride

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 744 · function

```
void UMovieSceneSequencePlayer::SetCompletionModeOverride(EMovieSceneCompletionModeOverride CompletionModeOverride)
```

AST · строки 744–752

```
746 Если (IsPlaying() && PlaybackSettings.FinishCompletionStateOverride != EMovieSceneCompletionModeOverride::ForceRestoreState && CompletionModeOverride == EMovieSceneCompletionModeOverride::ForceRestoreState)
748   Вызывает UE_LOGF(LogMovieScene, Warning, "Attempting to set completion mode override to force restore state while the sequence is already playing. Force restore state must be set before starting playback.")
751 Записывает в PlaybackSettings.FinishCompletionStateOverride значение CompletionModeOverride
```

<a id="sym-1469742"></a>

## UMovieSceneSequencePlayer::GetCompletionModeOverride

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 754 · function

```
EMovieSceneCompletionModeOverride UMovieSceneSequencePlayer::GetCompletionModeOverride() const
```

AST · строки 754–757

```
756 Возвращает PlaybackSettings.FinishCompletionStateOverride
```

<a id="sym-1469743"></a>

## UMovieSceneSequencePlayer::IsPlaying

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 759 · function

```
bool UMovieSceneSequencePlayer::IsPlaying() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EMovieScenePlayerStatus::Playing.

AST · строки 759–762

```
761 Возвращает Status == EMovieScenePlayerStatus::Playing
```

<a id="sym-1469744"></a>

## UMovieSceneSequencePlayer::IsPaused

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 764 · function

```
bool UMovieSceneSequencePlayer::IsPaused() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EMovieScenePlayerStatus::Paused.

AST · строки 764–767

```
766 Возвращает Status == EMovieScenePlayerStatus::Paused
```

<a id="sym-1469745"></a>

## UMovieSceneSequencePlayer::IsReversed

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 769 · function

```
bool UMovieSceneSequencePlayer::IsReversed() const
```

AST · строки 769–772

```
771 Возвращает bReversePlayback
```

<a id="sym-1469746"></a>

## UMovieSceneSequencePlayer::GetPlayRate

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 774 · function

```
float UMovieSceneSequencePlayer::GetPlayRate() const
```

AST · строки 774–777

```
776 Возвращает PlaybackSettings.PlayRate
```

<a id="sym-1469747"></a>

## UMovieSceneSequencePlayer::SetPlayRate

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 779 · function

```
void UMovieSceneSequencePlayer::SetPlayRate(float PlayRate)
```

Выполняет присваивание PlaybackSettings.PlayRate из PlayRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 779–782

```
781 Записывает в PlaybackSettings.PlayRate значение PlayRate
```

<a id="sym-1469748"></a>

## UMovieSceneSequencePlayer::GetHideHud

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 784 · function

```
bool UMovieSceneSequencePlayer::GetHideHud() const
```

AST · строки 784–787

```
786 Возвращает PlaybackSettings.bHideHud
```

<a id="sym-1469749"></a>

## UMovieSceneSequencePlayer::SetHideHud

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 789 · function

```
void UMovieSceneSequencePlayer::SetHideHud(bool HideHud)
```

Выполняет присваивание PlaybackSettings.bHideHud из HideHud. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 789–792

```
791 Записывает в PlaybackSettings.bHideHud значение HideHud
```

<a id="sym-1469750"></a>

## UMovieSceneSequencePlayer::GetLastValidTime

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 794 · function

```
FFrameTime UMovieSceneSequencePlayer::GetLastValidTime() const
```

AST · строки 794–811

```
796 Если (DurationFrames > 0)
798   Если (DurationSubFrames > 0.f)
800     Возвращает FFrameTime(StartTime + DurationFrames, DurationSubFrames)
802   Иначе
804     Возвращает FFrameTime(StartTime + DurationFrames - 1, 0.99999994f)
807 Иначе
809   Возвращает FFrameTime(StartTime)
```

<a id="sym-1469751"></a>

## UMovieSceneSequencePlayer::GetDisplayRate

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 813 · function

```
FFrameRate UMovieSceneSequencePlayer::GetDisplayRate() const
```

AST · строки 813–816

```
815 Возвращает Sequence && Sequence->GetMovieScene() ? Sequence->GetMovieScene()->GetDisplayRate() : FFrameRate()
```

<a id="sym-1469752"></a>

## UMovieSceneSequencePlayer::ShouldStopOrLoop

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 818 · function

```
bool UMovieSceneSequencePlayer::ShouldStopOrLoop(FFrameTime NewPosition) const
```

AST · строки 818–833

```
820 Объявляет — bool bShouldStopOrLoop = false;
821 Если (IsPlaying())
823   Если (!bReversePlayback)
825     Записывает в bShouldStopOrLoop значение NewPosition >= FFrameTime(StartTime + GetFrameDuration(), DurationSubFrames)
827   Иначе
829     Записывает в bShouldStopOrLoop значение NewPosition.FrameNumber < StartTime
832 Возвращает bShouldStopOrLoop
```

<a id="sym-1469753"></a>

## UMovieSceneSequencePlayer::GetPauseRange

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 835 · function

```
TOptional<TRange<FFrameTime>> UMovieSceneSequencePlayer::GetPauseRange(const FFrameTime & NewPosition) const
```

AST · строки 835–876

```
837 Если (IsPlaying() && PauseOnFrame.IsSet())
839   Объявляет — TRange<FFrameTime> OutRange;
842   Объявляет — FFrameTime PauseTime = FFrameRate::TransformTime(PauseOnFrame->Time, PlayPosition.GetInputRate(), PlayPosition.GetOutputRate());
843   Объявляет — FFrameTime CurrentTime = FFrameRate::TransformTime(PlayPosition.GetCurrentPosition(), PlayPosition.GetInputRate(), PlayPosition.GetOutputRate());
844   Объявляет — FFrameTime NewTime = FFrameRate::TransformTime(NewPosition, PlayPosition.GetInputRate(), PlayPosition.GetOutputRate());
848   Если (bReversePlayback)
852     Записывает в OutRange значение TRange<FFrameTime>(PauseOnFrame->bExclusive ? TRangeBound<FFrameTime>::Inclusive(PauseTime + FFrameTime(FFrameNumber(1))) : TRangeBound<FFrameTime>::Inclusive(PauseTime), TRangeBound<FFrameTime>::Inclusive(CurrentTime))
858   Иначе
861     Записывает в OutRange значение TRange<FFrameTime>(TRangeBound<FFrameTime>::Inclusive(CurrentTime), PauseOnFrame->bExclusive ? TRangeBound<FFrameTime>::Exclusive(PauseTime) : TRangeBound<FFrameTime>::Exclusive(PauseTime + FFrameTime(FFrameNumber(1))))
869   Если (!OutRange.Contains(NewTime))
871     Возвращает OutRange
875 Возвращает TOptional<TRange<FFrameTime>>()
```

<a id="sym-1469754"></a>

## UMovieSceneSequencePlayer::GetPauseTimeForNewPosition

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 878 · function

```
TOptional<FFrameTime> UMovieSceneSequencePlayer::GetPauseTimeForNewPosition(const FFrameTime & NewPosition) const
```

AST · строки 878–895

```
880 Объявляет — TOptional<TRange<FFrameTime>> PauseRange = GetPauseRange(NewPosition);
882 Если (PauseRange.IsSet())
884   Если (bReversePlayback)
886     Возвращает PauseRange.GetValue().GetLowerBoundValue()
888   Иначе
890     Возвращает PauseRange.GetValue().GetUpperBoundValue()
894 Возвращает TOptional<FFrameTime>()
```

<a id="sym-1469755"></a>

## UMovieSceneSequencePlayer::ConstructEntitySystemLinker

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 897 · function

```
UMovieSceneEntitySystemLinker * UMovieSceneSequencePlayer::ConstructEntitySystemLinker()
```

AST · строки 897–905

```
899 Если (ensure(TickManager && RegisteredTickInterval.IsSet()) && !EnumHasAnyFlags(Sequence->GetFlags(), EMovieSceneSequenceFlags::BlockingEvaluation))
901   Возвращает TickManager->GetLinker(RegisteredTickInterval.GetValue())
904 Возвращает UMovieSceneEntitySystemLinker::CreateLinker(GetPlaybackContext(), UE::MovieScene::EEntitySystemLinkerRole::Standalone)
```

<a id="sym-1469756"></a>

## UMovieSceneSequencePlayer::InitializeForTick

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 907 · function

```
void UMovieSceneSequencePlayer::InitializeForTick(UObject * Context)
```

AST · строки 907–914

```
910 Если (ensure(Context))
912   Записывает в TickManager значение UMovieSceneSequenceTickManager::Get(Context)
```

<a id="sym-1469757"></a>

## UMovieSceneSequencePlayer::SetPlaybackSettings

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 917 · function

```
void UMovieSceneSequencePlayer::SetPlaybackSettings(const FMovieSceneSequencePlaybackSettings & InSettings)
```

Выполняет присваивание PlaybackSettings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 917–920

```
919 Записывает в PlaybackSettings значение InSettings
```

<a id="sym-1469758"></a>

## UMovieSceneSequencePlayer::Initialize

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 922 · function

```
void UMovieSceneSequencePlayer::Initialize(UMovieSceneSequence * InSequence,const FMovieSceneSequencePlaybackSettings & InSettings)
```

AST · строки 922–926

```
924 Записывает в PlaybackSettings значение InSettings
925 Вызывает Initialize(InSequence)
```

<a id="sym-1469759"></a>

## UMovieSceneSequencePlayer::Initialize

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 928 · function

```
void UMovieSceneSequencePlayer::Initialize(UMovieSceneSequence * InSequence)
```

AST · строки 928–1082

```
930 Вызывает check(InSequence)
931 Вызывает check(!IsEvaluating())
938 Если (Sequence)
940   Вызывает StopAtCurrentTime()
943 Записывает в Sequence значение InSequence
945 Объявляет — FFrameTime StartTimeWithOffset = StartTime;
947 Объявляет — EUpdateClockSource ClockToUse = EUpdateClockSource::Tick;
949 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
950 Если (MovieScene)
952   Объявляет — EMovieSceneEvaluationType EvaluationType = MovieScene->GetEvaluationType();
953   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
954   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
956   Вызывает UE_LOGF(LogMovieScene, Verbose, "Initialize - MovieSceneSequence: %ls, TickResolution: %ls, DisplayRate: %ls", *InSequence->GetName(), *TickResolution.ToPrettyText().ToString(), *DisplayRate.ToPrettyText().ToString())
958   Если (!TickResolution.IsValid() || TickResolution.Numerator <= 0)
960     Объявляет — const FString SequenceName = GetSequenceName(true);
961     Объявляет — const FFrameRate DefaultTickResolution(60000, 1);
962     Вызывает UE_LOGF(LogMovieScene, Error, "Attempting to set sequence %ls with an invalid tick resolution: %ls, defaulting to: %ls", *SequenceName, *TickResolution.ToPrettyText().ToString(), *DefaultTickResolution.ToPrettyText().ToString())
963     Записывает в TickResolution значение DefaultTickResolution
966   Если (!DisplayRate.IsValid() || DisplayRate.Numerator <= 0)
968     Объявляет — const FString SequenceName = GetSequenceName(true);
969     Объявляет — const FFrameRate DefaultDisplayRate(30, 1);
970     Вызывает UE_LOGF(LogMovieScene, Error, "Attempting to set sequence %ls with an invalid display rate: %ls, defaulting to: %ls", *SequenceName, *DisplayRate.ToPrettyText().ToString(), *DefaultDisplayRate.ToPrettyText().ToString())
971     Записывает в DisplayRate значение DefaultDisplayRate
976   Вызывает PlayPosition.SetTimeBase(DisplayRate, TickResolution, EvaluationType)
980   Объявляет — TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
982   Объявляет — const FFrameNumber SrcStartFrame = UE::MovieScene::DiscreteInclusiveLower(PlaybackRange);
983   Объявляет — const FFrameNumber SrcEndFrame = UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange);
985   Объявляет — const FFrameTime EndingTime = ConvertFrameTime(SrcEndFrame, TickResolution, DisplayRate);
987   Объявляет — const FFrameNumber StartingFrame = ConvertFrameTime(SrcStartFrame, TickResolution, DisplayRate).FloorToFrame();
988   Объявляет — const FFrameNumber EndingFrame = EndingTime.FloorToFrame();
990   Вызывает SetFrameRange(StartingFrame.Value, (EndingFrame - StartingFrame).Value, EndingTime.GetSubFrame())
994   Объявляет — FFrameTime SpecifiedStartOffset = PlaybackSettings.StartTime * DisplayRate;
997   Объявляет — FFrameTime StartingTimeOffset = PlaybackSettings.bRandomStartTime ? FFrameTime(FMath::Rand() % GetFrameDuration()) : FMath::Clamp<FFrameTime>(SpecifiedStartOffset, 0, GetFrameDuration()-1);
1001   Записывает в StartTimeWithOffset значение StartTime + StartingTimeOffset
1003   Записывает в ClockToUse значение MovieScene->GetClockSource()
1005   Если (ClockToUse == EUpdateClockSource::Custom)
1007     Записывает в TimeController значение MovieScene->MakeCustomTimeController(GetPlaybackContext())
1011 Если (!TimeController.IsValid())
1013   Выбор ветви — switch (ClockToUse)
1015     Ветка EUpdateClockSource::Audio
1015       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_AudioClock>()
1015       Выходит из ближайшего цикла или switch — break;
1016     Ветка EUpdateClockSource::Platform
1016       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_PlatformClock>()
1016       Выходит из ближайшего цикла или switch — break;
1017     Ветка EUpdateClockSource::RelativeTimecode
1017       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_RelativeTimecodeClock>()
1017       Выходит из ближайшего цикла или switch — break;
1018     Ветка EUpdateClockSource::Timecode
1018       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_TimecodeClock>()
1018       Выходит из ближайшего цикла или switch — break;
1019     Ветка EUpdateClockSource::PlayEveryFrame
1019       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_PlayEveryFrame>()
1019       Выходит из ближайшего цикла или switch — break;
1020     Ветка default
1020       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_Tick>()
1020       Выходит из ближайшего цикла или switch — break;
1023   Если (!ensureMsgf(TimeController.IsValid(), TEXT("No time controller specified for sequence playback. Falling back to Engine Tick clock source.")))
1025     Записывает в TimeController значение MakeShared<FMovieSceneTimeController_Tick>()
1029 Если (!TickManager)
1031   Вызывает InitializeForTick(GetPlaybackContext())
1034 Объявляет — FMovieSceneSequenceTickInterval TickInterval = PlaybackSettings.bInheritTickIntervalFromOwner ? FMovieSceneSequenceTickInterval::GetInheritedInterval(this) : PlaybackSettings.TickInterval;
1039 Если (!RegisteredTickInterval.IsSet())
1041   Вызывает TickManager->RegisterTickClient(TickInterval, this)
1044 Иначе
1044   Если (RegisteredTickInterval.GetValue() != TickInterval)
1046     Вызывает RootTemplateInstance.TearDown()
1047     Вызывает TickManager->UnregisterTickClient(this)
1049     Вызывает TickManager->RegisterTickClient(RegisteredTickInterval.GetValue(), this)
1052 Записывает в RegisteredTickInterval значение TickInterval
1054 Вызывает RootTemplateInstance.Initialize(*Sequence, *this, nullptr)
1056 Если (!PlaybackSettings.bDynamicWeighting)
1058   Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = RootTemplateInstance.GetCompiledDataManager();
1059   Объявляет — FMovieSceneCompiledDataID CompiledDataID = RootTemplateInstance.GetCompiledDataID();
1060   Если (CompiledDataManager && CompiledDataID.IsValid())
1062     Записывает в PlaybackSettings.bDynamicWeighting значение EnumHasAnyFlags(CompiledDataManager->GetEntryRef(CompiledDataID).AccumulatedFlags, EMovieSceneSequenceFlags::DynamicWeighting)
1066 Вызывает LatentActionManager.ClearLatentActions()
1069 Вызывает PlayPosition.Reset(StartTimeWithOffset)
1070 Вызывает TimeController->Reset(GetCurrentTime())
1073 Вызывает UpdateNetworkSyncProperties()
1081 Записывает в NetSyncProps.LastKnownPosition значение PlayPosition.GetCurrentPosition()
```

<a id="sym-1469760"></a>

## UMovieSceneSequencePlayer::Update

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1084 · function

```
void UMovieSceneSequencePlayer::Update(const float DeltaSeconds)
```

AST · строки 1084–1133

```
1086 Объявляет — UWorld* World = GetPlaybackWorld();
1087 Объявляет — float CurrentWorldTime = 0.f;
1088 Если (World)
1090   Записывает в CurrentWorldTime значение World->GetTimeSeconds()
1093 Вызывает UpdateNetworkSync()
1095 Если (TimeControllerState == ETimeControllerState::PreparingToPlay && TimeController->IsReadyToPlay())
1097   Вызывает StartTimeControllerAndBroadcastPlayState()
1098   Записывает в TimeControllerState значение ETimeControllerState::ReadyToPlay
1101 Если (TimeControllerState == ETimeControllerState::ReadyToPlay && IsPlaying())
1104   Объявляет — float PlayRate = bReversePlayback ? -PlaybackSettings.PlayRate : PlaybackSettings.PlayRate;
1106   Объявляет — float DeltaTimeForFunction = DeltaSeconds;
1108   Вызывает TimeController->Tick(DeltaTimeForFunction, PlayRate)
1110   Если (World)
1112     Обновляет PlayRate операцией *= с World->GetWorldSettings()->GetEffectiveTimeDilation()
1115   Если (!bSkipNextUpdate)
1117     Вызывает check(!IsEvaluating())
1119     Объявляет — FFrameTime NewTime = TimeController->RequestCurrentTime(GetCurrentTime(), PlayRate, GetDisplayRate());
1120     Вызывает UpdateTimeCursorPosition(NewTime, EUpdatePositionMethod::Play)
1123   Записывает в bSkipNextUpdate значение false
1129 Если (World)
1131   Записывает в LastTickGameTimeSeconds значение CurrentWorldTime
```

<a id="sym-1469761"></a>

## UMovieSceneSequencePlayer::TickFromSequenceTickManager

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1135 · function

```
void UMovieSceneSequencePlayer::TickFromSequenceTickManager(float DeltaSeconds,FMovieSceneEntitySystemRunner * InRunner)
```

AST · строки 1135–1139

```
1137 Объявляет — TGuardValue<FMovieSceneEntitySystemRunner*> RunnerGuard(CurrentRunner, InRunner);
1138 Вызывает UpdateAsync(DeltaSeconds)
```

<a id="sym-1469762"></a>

## UMovieSceneSequencePlayer::UpdateAsync

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1141 · function

```
void UMovieSceneSequencePlayer::UpdateAsync(const float DeltaSeconds)
```

AST · строки 1141–1149

```
1143 Вызывает check(!bIsAsyncUpdate)
1144 Записывает в bIsAsyncUpdate значение true
1146 Вызывает Update(DeltaSeconds)
1148 Записывает в bIsAsyncUpdate значение false
```

<a id="sym-1469763"></a>

## UMovieSceneSequencePlayer::UpdateTimeCursorPosition

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1151 · function

```
void UMovieSceneSequencePlayer::UpdateTimeCursorPosition(FFrameTime NewPosition,EUpdatePositionMethod Method,bool bHasJumpedOverride)
```

AST · строки 1151–1157

```
1153 Если (ensure(!IsEvaluating()))
1155   Вызывает UpdateTimeCursorPosition_Internal(NewPosition, Method, bHasJumpedOverride)
```

<a id="sym-1469764"></a>

## UpdateMethodToStatus

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1159 · function

```
EMovieScenePlayerStatus::Type UpdateMethodToStatus(EUpdatePositionMethod Method,EMovieScenePlayerStatus::Type SequenceStatus)
```

AST · строки 1159–1168

```
1161 Выбор ветви — switch(Method)
1163   Ветка EUpdatePositionMethod::Scrub
1163     Возвращает EMovieScenePlayerStatus::Scrubbing
1164   Ветка EUpdatePositionMethod::Jump
1164     Возвращает SequenceStatus
1165   Ветка EUpdatePositionMethod::Play
1165     Возвращает EMovieScenePlayerStatus::Playing
1166   Ветка default
1166     Возвращает EMovieScenePlayerStatus::Stopped
```

<a id="sym-1469765"></a>

## UpdatePlayPosition

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1170 · function

```
FMovieSceneEvaluationRange UpdatePlayPosition(FMovieScenePlaybackPosition & InOutPlayPosition,FFrameTime NewTime,EUpdatePositionMethod Method,bool bPreferReversePlayback)
```

AST · строки 1170–1179

```
1172 Объявляет — EPlayDirection PreferredDirection = bPreferReversePlayback ? EPlayDirection::Backwards : EPlayDirection::Forwards;
1173 Если (Method == EUpdatePositionMethod::Play)
1175   Возвращает InOutPlayPosition.PlayTo(NewTime, PreferredDirection)
1178 Возвращает InOutPlayPosition.JumpTo(NewTime, PreferredDirection)
```

<a id="sym-1469766"></a>

## UMovieSceneSequencePlayer::StartTimeControllerAndBroadcastPlayState

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1181 · function

```
void UMovieSceneSequencePlayer::StartTimeControllerAndBroadcastPlayState()
```

AST · строки 1181–1230

```
1183 Записывает в bPendingOnStartedPlaying значение true
1184 Записывает в Status значение EMovieScenePlayerStatus::Playing
1185 Вызывает TimeController->StartPlaying(GetCurrentTime())
1187 Если (PlayPosition.GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked)
1189   Если (!OldMaxTickRate.IsSet())
1191     Записывает в OldMaxTickRate значение GEngine->GetMaxFPS()
1194   Вызывает GEngine->SetMaxFPS(1.f / PlayPosition.GetInputRate().AsInterval())
1196   Если (GSequencerApplyDisplayRateToDynResFrameTimeBudget)
1198     Объявляет — const float DyResFrameTimeBudget = PlayPosition.GetInputRate().AsInterval() * 1000.0f;
1200     Объявляет — static IConsoleVariable* CVarDynResFrameTimeBudget = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DynamicRes.FrameTimeBudget"));
1201     Вызывает CVarDynResFrameTimeBudget->Set(DyResFrameTimeBudget, ECVF_SetByCode)
1203     Записывает в bOverridingDynResFrameTimeBudget значение true
1207 Если (!PlayPosition.GetLastPlayEvalPostition().IsSet() || PlayPosition.GetLastPlayEvalPostition() != PlayPosition.GetCurrentPosition())
1209   Объявляет — EPlayDirection PreferredDirection = bReversePlayback ? EPlayDirection::Backwards : EPlayDirection::Forwards;
1210   Вызывает UpdateMovieSceneInstance(PlayPosition.PlayTo(PlayPosition.GetCurrentPosition(), PreferredDirection), EMovieScenePlayerStatus::Playing)
1213 Вызывает RunLatentActions()
1214 Вызывает UpdateNetworkSyncProperties()
1216 Если (bReversePlayback)
1218   Если (OnPlayReverse.IsBound())
1220     Вызывает OnPlayReverse.Broadcast()
1223 Иначе
1225   Если (OnPlay.IsBound())
1227     Вызывает OnPlay.Broadcast()
```

<a id="sym-1469767"></a>

## UMovieSceneSequencePlayer::UpdateTimeCursorPosition_Internal

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1232 · function

```
void UMovieSceneSequencePlayer::UpdateTimeCursorPosition_Internal(FFrameTime NewPosition,EUpdatePositionMethod Method,bool bHasJumpedOverride)
```

AST · строки 1232–1435

```
1234 Записывает в bHasJumpedOverride значение bHasJumpedOverride || (Method == EUpdatePositionMethod::Jump)
1235 Объявляет — EMovieScenePlayerStatus::Type StatusOverride = UpdateMethodToStatus(Method, Status);
1237 Объявляет — const int32 Duration = DurationFrames;
1238 Если (Duration == 0 && DurationSubFrames == 0.f)
1240   Если (bWarnZeroDuration)
1242     Записывает в bWarnZeroDuration значение false
1243     Объявляет — const FString SequenceName = GetSequenceName(true);
1244     Вызывает UE_LOGF(LogMovieScene, Warning, "Attempting to play back sequence %ls with zero duration", *SequenceName)
1246   Завершает вызов без значения
1248 Записывает в bWarnZeroDuration значение true
1250 Если (bPendingOnStartedPlaying)
1252   Вызывает OnStartedPlaying()
1253   Записывает в bPendingOnStartedPlaying значение false
1256 Если (Method == EUpdatePositionMethod::Play)
1258   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = RootTemplateInstance.GetHierarchy();
1260   Если (Hierarchy && Hierarchy->GetRootTransform().FindFirstWarpDomain() == UE::MovieScene::ETimeWarpChannelDomain::PlayRate)
1262     Записывает в NewPosition значение ConvertFrameTime(NewPosition, PlayPosition.GetInputRate(), PlayPosition.GetOutputRate())
1263     Записывает в NewPosition значение Hierarchy->GetRootTransform().TransformTime(NewPosition)
1264     Записывает в NewPosition значение ConvertFrameTime(NewPosition, PlayPosition.GetOutputRate(), PlayPosition.GetInputRate())
1269 Объявляет — const TOptional<FFrameTime> PauseAtTime = GetPauseTimeForNewPosition(NewPosition);
1270 Если (!PauseAtTime.IsSet() && Method == EUpdatePositionMethod::Play && ShouldStopOrLoop(NewPosition))
1273   Объявляет — FFrameTime StartTimeWithReversed = bReversePlayback ? GetLastValidTime() : StartTime;
1276   Объявляет — FFrameTime EndTimeWithReversed = bReversePlayback ? StartTime : GetLastValidTime();
1279   Объявляет — const double DurationWithSubFrames = FMath::Max<double>(UE_SMALL_NUMBER, GetDuration().Time.AsDecimal());
1280   Объявляет — const double PositionRelativeToStart = (NewPosition - StartTimeWithReversed).AsDecimal();
1282   Объявляет — const int32 NumTimesLooped = FMath::Abs(FMath::TruncToInt32(PositionRelativeToStart / DurationWithSubFrames));
1283   Объявляет — const bool bLoopIndefinitely = PlaybackSettings.LoopCount.Value < 0;
1286   Если (bLoopIndefinitely || CurrentNumLoops + NumTimesLooped <= PlaybackSettings.LoopCount.Value)
1288     Обновляет CurrentNumLoops операцией += с NumTimesLooped
1289     Если (NumTimesLooped > 0)
1294       Вызывает ServerTimeSamples.Reset()
1298     Объявляет — FFrameTime CurrentPosition = PlayPosition.GetCurrentPosition();
1299     Если ((bReversePlayback && CurrentPosition > EndTimeWithReversed) || (!bReversePlayback && CurrentPosition < EndTimeWithReversed))
1302       Объявляет — FMovieSceneEvaluationRange Range = PlayPosition.PlayTo(EndTimeWithReversed);
1303       Вызывает UpdateMovieSceneInstance(Range, StatusOverride, bHasJumpedOverride)
1306     Объявляет — const FFrameTime Overplay = FFrameTime::FromDecimal(FMath::Fmod(PositionRelativeToStart, DurationWithSubFrames));
1307     Объявляет — FFrameTime NewFrameOffset;
1309     Если (bReversePlayback)
1311       Записывает в NewFrameOffset значение (Overplay > 0) ? FFrameTime(Duration) + Overplay : Overplay
1313     Иначе
1315       Записывает в NewFrameOffset значение (Overplay < 0) ? FFrameTime(Duration) + Overplay : Overplay
1318     Если (SpawnRegister.IsValid())
1320       Вызывает SpawnRegister->ForgetExternallyOwnedSpawnedObjects(GetSharedPlaybackState())
1324     Если (bReversePlayback)
1326       Вызывает PlayPosition.Reset(Overplay > 0 ? GetLastValidTime() : StartTimeWithReversed)
1328     Иначе
1330       Вызывает PlayPosition.Reset(Overplay < 0 ? GetLastValidTime() : StartTimeWithReversed)
1333     Объявляет — FMovieSceneEvaluationRange Range = PlayPosition.PlayTo(StartTimeWithReversed + NewFrameOffset);
1335     Объявляет — const bool bHasJumped = true;
1336     Объявляет — const bool bHasLooped = true;
1337     Вызывает UpdateMovieSceneInstance(Range, StatusOverride, bHasJumped, bHasLooped)
1340     Объявляет — FQualifiedFrameTime ExactCurrentTime(StartTimeWithReversed + NewFrameOffset, PlayPosition.GetInputRate());
1341     Вызывает TimeController->Reset(ExactCurrentTime)
1343     Вызывает UpdateNetworkSyncProperties()
1345     Вызывает OnLooped()
1349   Иначе
1352     Записывает в NewPosition значение FMath::Clamp(NewPosition, FFrameTime(StartTime), GetLastValidTime())
1354     Объявляет — FMovieSceneEvaluationRange Range = UpdatePlayPosition(PlayPosition, NewPosition, Method, bReversePlayback);
1355     Вызывает UpdateMovieSceneInstance(Range, StatusOverride, bHasJumpedOverride)
1362     Объявляет — const bool bHasAuthorityToFinish = ( (!PlaybackClient || !PlaybackClient->GetIsReplicatedPlayback()) || HasAuthority() || NetSyncProps.LastKnownStatus == EMovieScenePlayerStatus::Stopped);
1366     Объявляет — const FString SequenceName = GetSequenceName(true);
1367     Если (bHasAuthorityToFinish)
1369       Вызывает UE_LOGF(LogMovieScene, Verbose, "Finishing sequence %ls at frame %ls since we have authority.", *SequenceName, *LexToString(NewPosition))
1372       Вызывает FinishPlaybackInternal(NewPosition)
1377       Вызывает RPC_OnFinishPlaybackEvent(NewPosition, SerialNumber + 1)
1379     Иначе
1381       Вызывает UE_LOGF(LogMovieScene, Verbose, "Keeping sequence %ls at frame %ls while waiting for playback finish from server.", *SequenceName, *LexToString(NewPosition))
1386     Вызывает UpdateNetworkSyncProperties()
1389 Иначе
1392   Объявляет — FFrameTime ActualNewPosition = PauseAtTime.IsSet() ? FFrameRate::TransformTime(PauseAtTime.GetValue(), PlayPosition.GetOutputRate(), PlayPosition.GetInputRate()) : NewPosition;
1395   Объявляет — FMovieSceneEvaluationRange Range = UpdatePlayPosition( PlayPosition, ActualNewPosition, Method, bReversePlayback);
1401   Объявляет — UMovieSceneSequence* MovieSceneSequence = RootTemplateInstance.GetSequence(MovieSceneSequenceID::Root);
1402   Объявляет — const bool bIsSequenceBlocking = MovieSceneSequence ? EnumHasAnyFlags(MovieSceneSequence->GetFlags(), EMovieSceneSequenceFlags::BlockingEvaluation) : false;
1407   Объявляет — FMovieSceneUpdateArgs Args;
1408   Записывает в Args.bIsAsync значение (bIsAsyncUpdate && !bIsSequenceBlocking)
1409   Записывает в Args.bHasJumped значение bHasJumpedOverride
1411   Вызывает PostEvaluationCallbacks.Add(FOnEvaluationCallback::CreateUObject(this, &UMovieSceneSequencePlayer::UpdateNetworkSyncProperties))
1413   Вызывает UpdateMovieSceneInstance(Range, StatusOverride, Args)
1418   Если (PauseAtTime.IsSet())
1420     Если (Args.bIsAsync)
1422       Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UMovieSceneSequencePlayer::Pause))
1424     Иначе
1426       Вызывает Pause()
```

<a id="sym-1469768"></a>

## UMovieSceneSequencePlayer::UpdateMovieSceneInstance

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1437 · function

```
void UMovieSceneSequencePlayer::UpdateMovieSceneInstance(FMovieSceneEvaluationRange InRange,EMovieScenePlayerStatus::Type PlayerStatus,bool bHasJumped,bool bHasLooped)
```

AST · строки 1437–1443

```
1439 Объявляет — FMovieSceneUpdateArgs Args;
1440 Записывает в Args.bHasJumped значение bHasJumped
1441 Записывает в Args.bHasLooped значение bHasLooped
1442 Вызывает UpdateMovieSceneInstance(InRange, PlayerStatus, Args)
```

<a id="sym-1469769"></a>

## UMovieSceneSequencePlayer::UpdateMovieSceneInstance

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1445 · function

```
void UMovieSceneSequencePlayer::UpdateMovieSceneInstance(FMovieSceneEvaluationRange InRange,EMovieScenePlayerStatus::Type PlayerStatus,const FMovieSceneUpdateArgs & Args)
```

AST · строки 1445–1494

```
1447 Если (Observer && !Observer->CanObserveSequence())
1449   Вызывает UE_LOGF(LogMovieScene, Error, "Refusing to update an unobservable sequence! Did it become unobservable during playback?")
1450   Завершает вызов без значения
1453 Объявляет — UMovieSceneSequence* MovieSceneSequence = RootTemplateInstance.GetSequence(MovieSceneSequenceID::Root);
1454 Если (!MovieSceneSequence)
1456   Завершает вызов без значения
1459 Ветка препроцессора — #if !NO_LOGGING
1460   Если (UE_LOG_ACTIVE(LogMovieScene, VeryVerbose))
1462     Объявляет — const FQualifiedFrameTime CurrentTime = GetCurrentTime();
1463     Объявляет — const FString SequenceName = GetSequenceName(true);
1464     Вызывает UE_LOGF(LogMovieScene, VeryVerbose, "Evaluating sequence %ls at frame %d, subframe %f (%f fps).", *SequenceName, CurrentTime.Time.FrameNumber.Value, CurrentTime.Time.GetSubFrame(), CurrentTime.Rate.AsDecimal())
1468 Если (PlaybackClient)
1470   Вызывает PlaybackClient->WarpEvaluationRange(InRange)
1474 Записывает в bSkipNextUpdate значение false
1477 Вызывает check(!Args.bIsAsync || !EnumHasAnyFlags(MovieSceneSequence->GetFlags(), EMovieSceneSequenceFlags::BlockingEvaluation))
1479 Вызывает check(!Args.bIsAsync || TickManager != nullptr)
1481 Объявляет — FMovieSceneContext Context(InRange, PlayerStatus);
1482 Вызывает Context.SetHasJumped(Args.bHasJumped)
1483 Вызывает Context.SetHasLooped(Args.bHasLooped)
1485 Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> Runner = RootTemplateInstance.GetRunner();
1486 Если (Runner)
1488   Вызывает Runner->QueueUpdate(Context, RootTemplateInstance.GetRootInstanceHandle())
1489   Если (Runner == SynchronousRunner || !Args.bIsAsync)
1491     Вызывает Runner->Flush()
```

<a id="sym-1469770"></a>

## UMovieSceneSequencePlayer::TearDown

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1496 · function

```
void UMovieSceneSequencePlayer::TearDown()
```

AST · строки 1496–1508

```
1498 Вызывает RootTemplateInstance.TearDown()
1500 Если (TickManager)
1502   Вызывает RegisteredTickInterval.Reset()
1503   Вызывает TickManager->UnregisterTickClient(this)
1504   Записывает в TickManager значение nullptr
1507 Записывает в Status значение EMovieScenePlayerStatus::Stopped
```

<a id="sym-1469771"></a>

## UMovieSceneSequencePlayer::IsValid

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1510 · function

```
bool UMovieSceneSequencePlayer::IsValid() const
```

Возвращает результат RootTemplateInstance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1510–1513

```
1512 Возвращает RootTemplateInstance.IsValid()
```

<a id="sym-1469772"></a>

## UMovieSceneSequencePlayer::HasDynamicWeighting

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1515 · function

```
bool UMovieSceneSequencePlayer::HasDynamicWeighting() const
```

AST · строки 1515–1518

```
1517 Возвращает PlaybackSettings.bDynamicWeighting
```

<a id="sym-1469773"></a>

## UMovieSceneSequencePlayer::PreEvaluation

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1520 · function

```
void UMovieSceneSequencePlayer::PreEvaluation(const FMovieSceneContext & Context)
```

Передаёт управление RunPreEvaluationCallbacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1520–1523

```
1522 Вызывает RunPreEvaluationCallbacks()
```

<a id="sym-1469774"></a>

## UMovieSceneSequencePlayer::PostEvaluation

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1525 · function

```
void UMovieSceneSequencePlayer::PostEvaluation(const FMovieSceneContext & Context)
```

AST · строки 1525–1532

```
1527 Объявляет — FFrameTime CurrentTime = ConvertFrameTime(Context.GetTime(), Context.GetFrameRate(), PlayPosition.GetInputRate());
1528 Объявляет — FFrameTime PreviousTime = ConvertFrameTime(Context.GetPreviousTime(), Context.GetFrameRate(), PlayPosition.GetInputRate());
1529 Вызывает OnMovieSceneSequencePlayerUpdate.Broadcast(*this, CurrentTime, PreviousTime)
1531 Вызывает RunPostEvaluationCallbacks()
```

<a id="sym-1469775"></a>

## UMovieSceneSequencePlayer::RunPreEvaluationCallbacks

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1534 · function

```
void UMovieSceneSequencePlayer::RunPreEvaluationCallbacks()
```

AST · строки 1534–1541

```
1536 Перебор — for (const FOnEvaluationCallback& Callback : PreEvaluationCallbacks)
1538   Вызывает Callback.ExecuteIfBound()
1540 Вызывает PreEvaluationCallbacks.Reset()
```

<a id="sym-1469776"></a>

## UMovieSceneSequencePlayer::RunPostEvaluationCallbacks

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1543 · function

```
void UMovieSceneSequencePlayer::RunPostEvaluationCallbacks()
```

AST · строки 1543–1550

```
1545 Перебор — for (const FOnEvaluationCallback& Callback : PostEvaluationCallbacks)
1547   Вызывает Callback.ExecuteIfBound()
1549 Вызывает PostEvaluationCallbacks.Reset()
```

<a id="sym-1469777"></a>

## UMovieSceneSequencePlayer::GetSequenceName

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1552 · function

```
FString UMovieSceneSequencePlayer::GetSequenceName(bool bAddClientInfo) const
```

AST · строки 1552–1571

```
1554 Если (Sequence)
1556   Объявляет — FString SequenceName = GetNameSafe(Sequence);
1557   Если (bAddClientInfo)
1559     Объявляет — AActor* Actor = GetTypedOuter<AActor>();
1560     Если (Actor && Actor->GetWorld() && Actor->GetWorld()->GetNetMode() == NM_Client)
1562       Обновляет SequenceName операцией += с FString::Printf(TEXT(" (client %d)"), UE::GetPlayInEditorID() - 1)
1565   Возвращает SequenceName
1567 Иначе
1569   Возвращает LexToString(NAME_None)
```

<a id="sym-1469778"></a>

## UMovieSceneSequencePlayer::SetPlaybackClient

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1573 · function

```
void UMovieSceneSequencePlayer::SetPlaybackClient(TScriptInterface<IMovieScenePlaybackClient> InPlaybackClient)
```

Выполняет присваивание PlaybackClient из InPlaybackClient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1573–1576

```
1575 Записывает в PlaybackClient значение InPlaybackClient
```

<a id="sym-1469779"></a>

## UMovieSceneSequencePlayer::GetTimeController

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1578 · function

```
TSharedPtr<FMovieSceneTimeController> UMovieSceneSequencePlayer::GetTimeController() const
```

AST · строки 1578–1581

```
1580 Возвращает TimeController
```

<a id="sym-1469780"></a>

## UMovieSceneSequencePlayer::SetTimeController

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1583 · function

```
void UMovieSceneSequencePlayer::SetTimeController(TSharedPtr<FMovieSceneTimeController> InTimeController)
```

AST · строки 1583–1590

```
1585 Вызывает SetTimeControllerDirectly(InTimeController)
1586 Если (TimeController.IsValid())
1588   Вызывает TimeController->Reset(GetCurrentTime())
```

<a id="sym-1469781"></a>

## UMovieSceneSequencePlayer::SetTimeControllerDirectly

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1592 · function

```
void UMovieSceneSequencePlayer::SetTimeControllerDirectly(TSharedPtr<FMovieSceneTimeController> InTimeController)
```

Выполняет присваивание TimeController из InTimeController. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1592–1595

```
1594 Записывает в TimeController значение InTimeController
```

<a id="sym-1469782"></a>

## UMovieSceneSequencePlayer::SetIgnorePlaybackReplication

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1597 · function

```
void UMovieSceneSequencePlayer::SetIgnorePlaybackReplication(bool bState)
```

Выполняет присваивание bIgnorePlaybackReplication из bState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1597–1600

```
1599 Записывает в bIgnorePlaybackReplication значение bState
```

<a id="sym-1469783"></a>

## UMovieSceneSequencePlayer::GetBoundObjects

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1602 · function

```
TArray<UObject * > UMovieSceneSequencePlayer::GetBoundObjects(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 1602–1615

```
1604 Объявляет — TArray<UObject*> Objects;
1605 Объявляет — TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = GetSharedPlaybackState();
1607 Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(MovieSceneSequenceID::Root, SharedPlaybackState))
1609   Если (UObject* Object = WeakObject.Get())
1611     Вызывает Objects.Add(Object)
1614 Возвращает Objects
```

<a id="sym-1469784"></a>

## UMovieSceneSequencePlayer::GetObjectBindings

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1617 · function

```
TArray<FMovieSceneObjectBindingID> UMovieSceneSequencePlayer::GetObjectBindings(UObject * InObject)
```

AST с фрагментами · строки 1617–1624

```
1619 Объявляет — TArray<FMovieSceneObjectBindingID> Bindings;
1620 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS State.FilterObjectBindings(InObject, GetSharedPlaybackState(), &Bindings);
1622 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Bindings;
```

<a id="sym-1469785"></a>

## UMovieSceneSequencePlayer::RequestInvalidateBinding

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1626 · function

```
void UMovieSceneSequencePlayer::RequestInvalidateBinding(FMovieSceneObjectBindingID ObjectBinding)
```

AST с фрагментами · строки 1626–1631

```
1628 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS State.Invalidate(ObjectBinding.GetGuid(), ObjectBinding.GetRelativeSequenceID());
1630 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1469786"></a>

## UMovieSceneSequencePlayer::GetPlaybackWorld

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1633 · function

```
UWorld * UMovieSceneSequencePlayer::GetPlaybackWorld() const
```

AST · строки 1633–1637

```
1635 Объявляет — UObject* PlaybackContext = GetPlaybackContext();
1636 Возвращает PlaybackContext ? PlaybackContext->GetWorld() : nullptr
```

<a id="sym-1469787"></a>

## UMovieSceneSequencePlayer::HasAuthority

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1639 · function

```
bool UMovieSceneSequencePlayer::HasAuthority() const
```

AST · строки 1639–1643

```
1641 Объявляет — AActor* Actor = GetTypedOuter<AActor>();
1642 Возвращает Actor && Actor->HasAuthority() && IsValidChecked(this) && !IsUnreachable()
```

<a id="sym-1469788"></a>

## UMovieSceneSequencePlayer::UpdateServerTimeSamples

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1645 · function

```
FFrameTime UMovieSceneSequencePlayer::UpdateServerTimeSamples()
```

AST · строки 1645–1769

```
1649 Объявляет — const double CurrentWallClock = FPlatformTime::Seconds();
1650 Объявляет — const double Lifetime = CurrentWallClock - float(GSequencerMaxSmoothedNetSyncSampleAge) / 1000.f;
1651 Объявляет — const float PlaybackMultiplier = bReversePlayback ? -PlaybackSettings.PlayRate : PlaybackSettings.PlayRate;
1653 Объявляет — float TimeDilation = 1.0f;
1654 Если (const UWorld* World = GetPlaybackWorld())
1656   Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
1658     Записывает в TimeDilation значение WorldSettings->GetEffectiveTimeDilation()
1664 Объявляет — const int32 FirstValidSample = Algo::LowerBoundBy(ServerTimeSamples, Lifetime, &FServerTimeSample::ReceivedTime);
1665 Если (FirstValidSample >= ServerTimeSamples.Num())
1668   Вызывает ServerTimeSamples.Reset()
1670 Иначе
1670   Если (FirstValidSample > 0)
1673     Вызывает ServerTimeSamples.RemoveAt(0, FirstValidSample)
1678 Объявляет — const int32 MaxNumSamples = GSequencerMaxSmoothedNetSyncSampleCount;
1679 Если (ServerTimeSamples.Num() > MaxNumSamples)
1681   Объявляет — float Step = FMath::Max(ServerTimeSamples.Num() / float(MaxNumSamples), 1.f);
1683   Цикл — for (int Index = 1; Index < MaxNumSamples-1; ++Index)
1685     Объявляет — const int32 RemappedIndex = ServerTimeSamples.Num() - int(Step*Index) - 1;
1686     Записывает в ServerTimeSamples[Index] значение ServerTimeSamples[RemappedIndex]
1688   Записывает в ServerTimeSamples[MaxNumSamples-1] значение ServerTimeSamples.Last()
1689   Вызывает ServerTimeSamples.RemoveAt(MaxNumSamples, ServerTimeSamples.Num() - MaxNumSamples, EAllowShrinking::Yes)
1692 Объявляет — auto UpdateSamplesForChangedTimeDilation = [&]() { // Project all server time samples back based on the new play-rate and time dilation so future updates will be accurate if (LastEffectiveTimeDilation != TimeDilation) { for (FServerTimeSample& Sample : ServerTimeSamples) { const double ThisSample = Sample.ServerTime + (CurrentWallClock - Sample.ReceivedTime) * PlaybackMultiplier * LastEffectiveTimeDilation; Sample.ReceivedTime = CurrentWallClock - (ThisSample - Sample.ServerTime) / (PlaybackMultiplier * TimeDilation); } LastEffectiveTimeDilation = TimeDilation; } };
1706 Если (ServerTimeSamples.Num() < 10)
1709   Вызывает UpdateSamplesForChangedTimeDilation()
1710   Возвращает PlayPosition.GetCurrentPosition()
1714 Объявляет — double MeanTime = 0;
1715 Перебор — for (const FServerTimeSample& Sample : ServerTimeSamples)
1717   Объявляет — const double ThisSample = Sample.ServerTime + (CurrentWallClock - Sample.ReceivedTime) * PlaybackMultiplier * LastEffectiveTimeDilation;
1718   Обновляет MeanTime операцией += с ThisSample
1720 Записывает в MeanTime значение MeanTime / ServerTimeSamples.Num()
1723 Объявляет — double StandardDeviation = 0;
1724 Перебор — for (const FServerTimeSample& Sample : ServerTimeSamples)
1726   Объявляет — const double ThisSample = Sample.ServerTime + (CurrentWallClock - Sample.ReceivedTime) * PlaybackMultiplier * LastEffectiveTimeDilation;
1727   Обновляет StandardDeviation операцией += с FMath::Square(ThisSample - MeanTime)
1729 Записывает в StandardDeviation значение StandardDeviation / ServerTimeSamples.Num()
1730 Записывает в StandardDeviation значение FMath::Sqrt(StandardDeviation)
1732 Объявляет — const int32 OriginalNum = ServerTimeSamples.Num();
1735 Объявляет — double NewMeanTime = MeanTime;
1738 Объявляет — const double DeviationThreshold = ((GSequencerSmoothedNetSyncDeviationThreshold * 0.001f) * PlayPosition.GetInputRate()).AsDecimal();
1739 Если (StandardDeviation > DeviationThreshold)
1742   Цикл — for (int32 SampleIndex = ServerTimeSamples.Num()-1; SampleIndex >= 0; --SampleIndex)
1744     Объявляет — const double ThisSample = ServerTimeSamples[SampleIndex].ServerTime + (CurrentWallClock - ServerTimeSamples[SampleIndex].ReceivedTime) * PlaybackMultiplier * LastEffectiveTimeDilation;
1745     Если (FMath::Abs(ThisSample - MeanTime) > StandardDeviation)
1747       Вызывает ServerTimeSamples.RemoveAt(SampleIndex, EAllowShrinking::No)
1749     Иначе
1751       Обновляет NewMeanTime операцией += с ThisSample
1754   Записывает в NewMeanTime значение NewMeanTime / ServerTimeSamples.Num()
1757 Вызывает UpdateSamplesForChangedTimeDilation()
1760 Если (ServerTimeSamples.Num() >= OriginalNum/2)
1762   Возвращает NewMeanTime * PlayPosition.GetInputRate()
1764 Иначе
1767   Возвращает PlayPosition.GetCurrentPosition()
```

<a id="sym-1469789"></a>

## UMovieSceneSequencePlayer::UpdateServerTimeSamples::__anon8cabfce40302

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1693 · function

```
UMovieSceneSequencePlayer::UpdateServerTimeSamples::__anon8cabfce40302()
```

Лямбда AST · строки 1693–1704

```
1692 Захват лямбды — [&]
1695 Если (LastEffectiveTimeDilation != TimeDilation)
1697   Перебор — for (FServerTimeSample& Sample : ServerTimeSamples)
1699     Объявляет — const double ThisSample = Sample.ServerTime + (CurrentWallClock - Sample.ReceivedTime) * PlaybackMultiplier * LastEffectiveTimeDilation;
1700     Записывает в Sample.ReceivedTime значение CurrentWallClock - (ThisSample - Sample.ServerTime) / (PlaybackMultiplier * TimeDilation)
1702   Записывает в LastEffectiveTimeDilation значение TimeDilation
```

<a id="sym-1469790"></a>

## UMovieSceneSequencePlayer::AdvanceClientSerialNumberTo

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1771 · function

```
void UMovieSceneSequencePlayer::AdvanceClientSerialNumberTo(int32 NewSerialNumber)
```

AST · строки 1771–1780

```
1773 Если (ensureAlwaysMsgf(!HasAuthority(), TEXT("Trying to advance the serial number on a server player!")))
1775   Если (ensureAlwaysMsgf(NewSerialNumber >= SerialNumber, TEXT("Advancing to an older serial number!")))
1777     Записывает в SerialNumber значение NewSerialNumber
```

<a id="sym-1469791"></a>

## UMovieSceneSequencePlayer::RPC_ExplicitServerUpdateEvent_Implementation

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1782 · function

```
void UMovieSceneSequencePlayer::RPC_ExplicitServerUpdateEvent_Implementation(EUpdatePositionMethod EventMethod,FFrameTime MarkerTime,int32 NewSerialNumber)
```

AST · строки 1782–1826

```
1787 Если (HasAuthority())
1790   Вызывает ensure(NewSerialNumber > SerialNumber)
1791   Записывает в SerialNumber значение NewSerialNumber
1792   Завершает вызов без значения
1795 Если (!Sequence || bIgnorePlaybackReplication)
1798   Завершает вызов без значения
1802 Вызывает ServerTimeSamples.Reset()
1804 Ветка препроцессора — #if !NO_LOGGING
1806   Если (UE_LOG_ACTIVE(LogMovieScene, Verbose))
1808     Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
1809     Объявляет — const FString SequenceName = GetSequenceName(true);
1810     Вызывает UE_LOGF(LogMovieScene, Verbose, "Explicit update event for sequence %ls %ls @ %ls. Server has moved to %ls @ %ls.", *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), *LexToString(CurrentTime), *UEnum::GetValueAsString(NetSyncProps.LastKnownStatus.GetValue()), *LexToString(MarkerTime))
1818 Вызывает AdvanceClientSerialNumberTo(NewSerialNumber)
1825 Вызывает SetPlaybackPosition(FMovieSceneSequencePlaybackParams(MarkerTime, EventMethod))
```

<a id="sym-1469792"></a>

## UMovieSceneSequencePlayer::RPC_OnStopEvent_Implementation

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1828 · function

```
void UMovieSceneSequencePlayer::RPC_OnStopEvent_Implementation(FFrameTime StoppedTime,int32 NewSerialNumber)
```

AST · строки 1828–1897

```
1833 Если (HasAuthority())
1836   Вызывает ensure(NewSerialNumber > SerialNumber)
1837   Записывает в SerialNumber значение NewSerialNumber
1838   Завершает вызов без значения
1841 Если (!Sequence || bIgnorePlaybackReplication)
1844   Завершает вызов без значения
1848 Вызывает ServerTimeSamples.Reset()
1850 Ветка препроцессора — #if !NO_LOGGING
1851   Если (UE_LOG_ACTIVE(LogMovieSceneRepl, Verbose))
1853     Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
1854     Объявляет — const FString SequenceName = GetSequenceName(true);
1855     Вызывает UE_LOGF(LogMovieSceneRepl, Verbose, "Explicit Stop() event for sequence %ls %ls @ frame %d, subframe %f. Server has stopped at frame %d, subframe %f.", *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), CurrentTime.FrameNumber.Value, CurrentTime.GetSubFrame(), StoppedTime.FrameNumber.Value, StoppedTime.GetSubFrame())
1863 Вызывает AdvanceClientSerialNumberTo(NewSerialNumber)
1865 Объявляет — EUpdatePositionMethod UpdatePositionMethod;
1866 Выбор ветви — switch (Status.GetValue())
1868   Ветка EMovieScenePlayerStatus::Playing
1869     Записывает в UpdatePositionMethod значение EUpdatePositionMethod::Play
1870     Выходит из ближайшего цикла или switch — break;
1871   Ветка EMovieScenePlayerStatus::Scrubbing
1872     Записывает в UpdatePositionMethod значение EUpdatePositionMethod::Scrub
1873     Выходит из ближайшего цикла или switch — break;
1874   Ветка default
1875     Записывает в UpdatePositionMethod значение EUpdatePositionMethod::Jump
1876     Выходит из ближайшего цикла или switch — break;
1882 Объявляет — const int32 LoopOffset = (NetSyncProps.LastKnownNumLoops - CurrentNumLoops);
1883 Объявляет — const FFrameTime LoopEndTime = (bReversePlayback ? StartTime : GetLastValidTime());
1884 Цикл — for (int32 LoopIndex = 0; LoopIndex < LoopOffset; ++LoopIndex)
1886   Вызывает SetPlaybackPosition(FMovieSceneSequencePlaybackParams(LoopEndTime, UpdatePositionMethod))
1890 Если (PlayPosition.GetCurrentPosition() < StoppedTime)
1892   Вызывает UE_LOGF(LogMovieSceneRepl, Verbose, "Catching up to explicit stop time %ls", *LexToString(StoppedTime))
1893   Вызывает SetPlaybackPosition(FMovieSceneSequencePlaybackParams(StoppedTime, UpdatePositionMethod))
1896 Вызывает StopInternal(StoppedTime)
```

<a id="sym-1469793"></a>

## UMovieSceneSequencePlayer::RPC_OnFinishPlaybackEvent_Implementation

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1899 · function

```
void UMovieSceneSequencePlayer::RPC_OnFinishPlaybackEvent_Implementation(FFrameTime StoppedTime,int32 NewSerialNumber)
```

AST · строки 1899–1922

```
1901 Если (HasAuthority())
1904   Вызывает ensure(NewSerialNumber > SerialNumber)
1905   Записывает в SerialNumber значение NewSerialNumber
1906   Завершает вызов без значения
1909 Если (!Sequence || bIgnorePlaybackReplication)
1912   Завершает вызов без значения
1915 Объявляет — const FString SequenceName = GetSequenceName(true);
1916 Вызывает UE_LOGF(LogMovieScene, Verbose, "Received RPC event to finish sequence %ls at frame %ls.", *SequenceName, *LexToString(StoppedTime))
1919 Вызывает AdvanceClientSerialNumberTo(NewSerialNumber)
1921 Вызывает FinishPlaybackInternal(StoppedTime)
```

<a id="sym-1469794"></a>

## UMovieSceneSequencePlayer::PostNetReceive

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 1924 · function

```
void UMovieSceneSequencePlayer::PostNetReceive()
```

AST · строки 1924–2081

```
1929 Вызывает Super::PostNetReceive()
1931 Если (!ensure(!HasAuthority()) || !Sequence || bIgnorePlaybackReplication)
1934   Завершает вызов без значения
1941 Если (NetSyncProps.LastKnownSerialNumber < SerialNumber)
1943   Ветка препроцессора — #if !NO_LOGGING
1944     Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
1945     Объявляет — const FString SequenceName = GetSequenceName(true);
1946     Вызывает UE_LOGF(LogMovieSceneRepl, Verbose, "Ignoring network update with old serial (%d < %d) for sequence %ls %ls @ %ls. Server was %ls @ %ls.", NetSyncProps.LastKnownSerialNumber, SerialNumber, *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), *LexToString(CurrentTime), *UEnum::GetValueAsString(NetSyncProps.LastKnownStatus.GetValue()), *LexToString(NetSyncProps.LastKnownPosition))
1952   Завершает вызов без значения
1955 Объявляет — const bool bHasStartedPlaying = NetSyncProps.LastKnownStatus == EMovieScenePlayerStatus::Playing && Status != EMovieScenePlayerStatus::Playing;
1956 Объявляет — const bool bHasChangedStatus = NetSyncProps.LastKnownStatus != Status;
1957 Объявляет — const bool bHasChangedTime = NetSyncProps.LastKnownPosition != PlayPosition.GetCurrentPosition();
1962 Объявляет — const float PlayRate = PlaybackSettings.PlayRate;
1964 Объявляет — float TimeDilation = 1.0f;
1965 Если (const UWorld* World = GetPlaybackWorld())
1967   Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
1969     Записывает в TimeDilation значение WorldSettings->GetEffectiveTimeDilation()
1973 Объявляет — const float PingMs = GetPing();
1974 Объявляет — const FFrameTime PingLag = (PingMs/1000.f) * PlayPosition.GetInputRate() * PlayRate * TimeDilation;
1978 Объявляет — const FFrameTime LagThreshold = (GSequencerNetSyncThresholdMS * 0.001f) * PlayPosition.GetInputRate() * PlayRate * TimeDilation;
1980 Если (!bHasChangedStatus && !bHasChangedTime)
1983   Завершает вызов без значения
1986 Если (Observer && !Observer->CanObserveSequence())
1989   Ветка препроцессора — #if !NO_LOGGING
1990     Если (UE_LOG_ACTIVE(LogMovieSceneRepl, Verbose))
1992       Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
1993       Объявляет — const FString SequenceName = GetSequenceName(true);
1994       Вызывает UE_LOGF(LogMovieSceneRepl, Verbose, "Ignoring network update for unobservable sequence %ls %ls @ %ls. Server is %ls @ %ls.", *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), *LexToString(CurrentTime), *UEnum::GetValueAsString(NetSyncProps.LastKnownStatus.GetValue()), *LexToString(NetSyncProps.LastKnownPosition))
2000   Завершает вызов без значения
2003 Ветка препроцессора — #if !NO_LOGGING
2004   Если (UE_LOG_ACTIVE(LogMovieSceneRepl, VeryVerbose))
2006     Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
2007     Объявляет — const FString SequenceName = GetSequenceName(true);
2008     Вызывает UE_LOGF(LogMovieSceneRepl, VeryVerbose, "Network sync for sequence %ls %ls @ %ls. Server is %ls @ %ls.", *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), *LexToString(CurrentTime), *UEnum::GetValueAsString(NetSyncProps.LastKnownStatus.GetValue()), *LexToString(NetSyncProps.LastKnownPosition))
2016 Если (bHasStartedPlaying)
2019   Вызывает ServerTimeSamples.Reset()
2022   Вызывает PlayInternal()
2024   Объявляет — const FFrameTime LagDisparity = FMath::Abs(PlayPosition.GetCurrentPosition() - (NetSyncProps.LastKnownPosition + PingLag));
2025   Если (LagDisparity > LagThreshold)
2028     Вызывает SetPlaybackPosition(FMovieSceneSequencePlaybackParams(NetSyncProps.LastKnownPosition + PingLag, EUpdatePositionMethod::Play))
2031 Иначе
2033   Если (bHasChangedTime)
2037     Записывает в bIsAsyncUpdate значение true
2040     Если (Status == EMovieScenePlayerStatus::Playing)
2042       Если (bHasChangedStatus)
2045         Вызывает SetPlaybackPosition(FMovieSceneSequencePlaybackParams(NetSyncProps.LastKnownPosition + PingLag, EUpdatePositionMethod::Play))
2047       Иначе
2051         Записывает в bUpdateNetSync значение true
2054     Иначе
2054       Если (Status == EMovieScenePlayerStatus::Scrubbing)
2057         Вызывает SetPlaybackPosition(FMovieSceneSequencePlaybackParams(NetSyncProps.LastKnownPosition, EUpdatePositionMethod::Scrub))
2059       Иначе
2059         Если (Status == EMovieScenePlayerStatus::Stopped)
2062           Вызывает UpdatePlayPosition(PlayPosition, NetSyncProps.LastKnownPosition, EUpdatePositionMethod::Jump, bReversePlayback)
2063           Вызывает TimeController->Reset(GetCurrentTime())
2066     Записывает в bIsAsyncUpdate значение false
2069   Если (bHasChangedStatus)
2071     Вызывает ServerTimeSamples.Reset()
2073     Выбор ветви — switch (NetSyncProps.LastKnownStatus)
2075       Ветка EMovieScenePlayerStatus::Paused
2075         Вызывает Pause()
2075         Выходит из ближайшего цикла или switch — break;
2076       Ветка EMovieScenePlayerStatus::Playing
2076         Вызывает Play()
2076         Выходит из ближайшего цикла или switch — break;
2077       Ветка EMovieScenePlayerStatus::Scrubbing
2077         Вызывает Scrub()
2077         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1469795"></a>

## UMovieSceneSequencePlayer::UpdateNetworkSync

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2083 · function

```
void UMovieSceneSequencePlayer::UpdateNetworkSync()
```

AST · строки 2083–2190

```
2085 Объявляет — using namespace UE::MovieScene;
2087 Если (!bUpdateNetSync)
2089   Завершает вызов без значения
2091 Записывает в bUpdateNetSync значение false
2094 Если (Status == EMovieScenePlayerStatus::Playing)
2096   Объявляет — const float PingMs = GetPing();
2101   Объявляет — const float PlayRate = PlaybackSettings.PlayRate;
2103   Объявляет — float TimeDilation = 1.0f;
2104   Если (const UWorld* World = GetPlaybackWorld())
2106     Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
2108       Записывает в TimeDilation значение WorldSettings->GetEffectiveTimeDilation()
2112   Объявляет — const FFrameTime PingLag = (PingMs/1000.f) * PlayPosition.GetInputRate() * PlayRate * TimeDilation;
2113   Объявляет — const FFrameTime LagThreshold = (GSequencerNetSyncThresholdMS * 0.001f) * PlayPosition.GetInputRate() * PlayRate * TimeDilation;
2125   Объявляет — const int32 LoopOffset = (NetSyncProps.LastKnownNumLoops - CurrentNumLoops) * (bReversePlayback ? -1 : 1);
2126   Объявляет — const FFrameTime OffsetServerTime = (NetSyncProps.LastKnownPosition + PingLag) + GetFrameDuration() * LoopOffset;
2128   Если (LoopOffset != 0)
2131     Вызывает ServerTimeSamples.Reset()
2134   Объявляет — const bool bUseSmoothing = GSequencerMaxSmoothedNetSyncSampleAge != 0;
2135   Если (bUseSmoothing)
2137     Вызывает ServerTimeSamples.Add(FServerTimeSample{ OffsetServerTime / PlayPosition.GetInputRate(), FPlatformTime::Seconds() })
2140   Объявляет — const FFrameTime SmoothedServerTime = bUseSmoothing ? UpdateServerTimeSamples() : OffsetServerTime;
2141   Объявляет — const FFrameTime Difference = FMath::Abs(PlayPosition.GetCurrentPosition() - SmoothedServerTime);
2143   Вызывает SET_DWORD_STAT(MovieSceneRepl_NumServerSamples, ServerTimeSamples.Num())
2144   Вызывает SET_FLOAT_STAT(MovieSceneRepl_SmoothedServerTime, SmoothedServerTime.AsDecimal())
2146   Если (Difference > LagThreshold + PingLag)
2148     Ветка препроцессора — #if !NO_LOGGING
2149       Если (UE_LOG_ACTIVE(LogMovieSceneRepl, Log))
2151         Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
2152         Объявляет — const FString SequenceName = GetSequenceName(true);
2153         Вызывает UE_LOGF(LogMovieSceneRepl, Log, "Correcting de-synced play position for sequence %ls %ls @ %ls. Server is %ls @ %ls, (smoothed: %ls). Client ping is %.2fms.", *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), *LexToString(CurrentTime), *UEnum::GetValueAsString(NetSyncProps.LastKnownStatus.GetValue()), *LexToString(NetSyncProps.LastKnownPosition), *LexToString(SmoothedServerTime), PingMs)
2161     Объявляет — const FFrameTime LastPosition = FFrameRate::TransformTime( PlayPosition.GetCurrentPosition(), PlayPosition.GetInputRate(), PlayPosition.GetOutputRate());
2166     Объявляет — const bool bPlayToFrame = bReversePlayback ? SmoothedServerTime < PlayPosition.GetCurrentPosition() : SmoothedServerTime > PlayPosition.GetCurrentPosition();
2167     Если (bPlayToFrame)
2169       Объявляет — FMovieSceneSequencePlaybackParams Params(SmoothedServerTime, EUpdatePositionMethod::Play);
2172       Записывает в Params.bHasJumped значение true
2173       Вызывает SetPlaybackPosition(Params)
2175     Иначе
2177       Вызывает SetPlaybackPosition(FMovieSceneSequencePlaybackParams(SmoothedServerTime, EUpdatePositionMethod::Jump))
2181     Записывает в bSkipNextUpdate значение true
2185     Объявляет — TSharedRef<FSharedPlaybackState> SharedPlaybackState = GetSharedPlaybackState();
2186     Объявляет — FEventTriggerControlPlaybackCapability& TriggerControlCapability = SharedPlaybackState->SetOrAddCapability<FEventTriggerControlPlaybackCapability>();
2187     Записывает в TriggerControlCapability.DisableEventTriggersUntilTime значение LastPosition
```

<a id="sym-1469796"></a>

## UMovieSceneSequencePlayer::GetPing

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2192 · function

```
float UMovieSceneSequencePlayer::GetPing() const
```

AST · строки 2192–2204

```
2194 Объявляет — float PingMs = 0.0f;
2195 Если (const UWorld* PlayWorld = GetPlaybackWorld())
2197   Объявляет — const UNetDriver* NetDriver = PlayWorld->GetNetDriver();
2198   Если (NetDriver && NetDriver->ServerConnection && NetDriver->ServerConnection->PlayerController && NetDriver->ServerConnection->PlayerController->PlayerState)
2200     Записывает в PingMs значение NetDriver->ServerConnection->PlayerController->PlayerState->ExactPing * (bReversePlayback ? -1.f : 1.f)
2203 Возвращает PingMs
```

<a id="sym-1469797"></a>

## UMovieSceneSequencePlayer::BeginDestroy

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2206 · function

```
void UMovieSceneSequencePlayer::BeginDestroy()
```

AST · строки 2206–2213

```
2208 Вызывает RootTemplateInstance.TearDown()
2210 Вызывает TearDown()
2212 Вызывает Super::BeginDestroy()
```

<a id="sym-1469798"></a>

## UMovieSceneSequencePlayer::GetFunctionCallspace

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2215 · function

```
int32 UMovieSceneSequencePlayer::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

AST · строки 2215–2225

```
2217 Если (HasAnyFlags(RF_ClassDefaultObject))
2220   Возвращает GEngine->GetGlobalFunctionCallspace(Function, this, Stack)
2223 Вызывает check(GetOuter())
2224 Возвращает GetOuter()->GetFunctionCallspace(Function, Stack)
```

<a id="sym-1469799"></a>

## UMovieSceneSequencePlayer::CallRemoteFunction

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2227 · function

```
bool UMovieSceneSequencePlayer::CallRemoteFunction(UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack)
```

AST · строки 2227–2240

```
2229 Вызывает check(!HasAnyFlags(RF_ClassDefaultObject))
2231 Объявляет — AActor* Actor = GetTypedOuter<AActor>();
2232 Объявляет — UNetDriver* NetDriver = Actor ? Actor->GetNetDriver() : nullptr;
2233 Если (NetDriver)
2235   Вызывает NetDriver->ProcessRemoteFunction(Actor, Function, Parameters, OutParms, Stack, this)
2236   Возвращает true
2239 Возвращает false
```

<a id="sym-1469800"></a>

## UMovieSceneSequencePlayer::RegisterReplicationFragments

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2242 · function

```
void UMovieSceneSequencePlayer::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 2242–2245

```
2244 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-1469801"></a>

## UMovieSceneSequencePlayer::NeedsQueueLatentAction

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2247 · function

```
bool UMovieSceneSequencePlayer::NeedsQueueLatentAction() const
```

Возвращает результат IsEvaluating без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2247–2250

```
2249 Возвращает IsEvaluating()
```

<a id="sym-1469802"></a>

## UMovieSceneSequencePlayer::QueueLatentAction

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2252 · function

```
void UMovieSceneSequencePlayer::QueueLatentAction(FMovieSceneSequenceLatentActionDelegate Delegate)
```

AST · строки 2252–2264

```
2254 Если (ensure(TickManager) && !EnumHasAnyFlags(Sequence->GetFlags(), EMovieSceneSequenceFlags::BlockingEvaluation))
2257   Вызывает TickManager->AddLatentAction(Delegate)
2259 Иначе
2262   Вызывает LatentActionManager.AddLatentAction(Delegate)
```

<a id="sym-1469803"></a>

## UMovieSceneSequencePlayer::RunLatentActions

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2266 · function

```
void UMovieSceneSequencePlayer::RunLatentActions()
```

AST · строки 2266–2284

```
2268 Если (!Sequence)
2270   Завершает вызов без значения
2273 Если (SynchronousRunner)
2275   Вызывает LatentActionManager.RunLatentActions([this] { this->SynchronousRunner->Flush(); })
2280 Иначе
2280   Если (ensure(TickManager) && !EnumHasAnyFlags(Sequence->GetFlags(), EMovieSceneSequenceFlags::BlockingEvaluation))
2282     Вызывает TickManager->RunLatentActions()
```

<a id="sym-1469804"></a>

## UMovieSceneSequencePlayer::RunLatentActions::__anon8cabfce40402

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2276 · function

```
UMovieSceneSequencePlayer::RunLatentActions::__anon8cabfce40402
```

Лямбда AST · строки 2276–2278

```
2275 Захват лямбды — [this]
2277 Вызывает this->SynchronousRunner->Flush()
```

<a id="sym-1469805"></a>

## UMovieSceneSequencePlayer::SetWeight

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2286 · function

```
void UMovieSceneSequencePlayer::SetWeight(double InWeight)
```

Передаёт управление SetWeight с аргументами InWeight, MovieSceneSequenceID::Root. Сам вызов записан как отдельная инструкция.

AST · строки 2286–2289

```
2288 Вызывает SetWeight(InWeight, MovieSceneSequenceID::Root)
```

<a id="sym-1469806"></a>

## UMovieSceneSequencePlayer::SetWeight

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2291 · function

```
void UMovieSceneSequencePlayer::SetWeight(double InWeight,FMovieSceneSequenceID SequenceID)
```

AST · строки 2291–2309

```
2293 Объявляет — UMovieSceneEntitySystemLinker* Linker = RootTemplateInstance.GetEntitySystemLinker();
2294 Если (Linker)
2296   Если (!SequenceWeights)
2298     Записывает в SequenceWeights значение MakeUnique<UE::MovieScene::FSequenceWeights>(Linker, RootTemplateInstance.GetRootInstanceHandle())
2300     Если (!PlaybackSettings.bDynamicWeighting && Sequence)
2302       Объявляет — FText Text = NSLOCTEXT("UMovieSceneSequencePlayer", "SetWeightWarning", "Attempting to set a weight on sequence {0} with PlaybackSettings.bDynamicWeighting disabled. This may lead to undesireable blending artifacts or broken in/out blends.");
2303       Вызывает FFrame::KismetExecutionMessage(*FText::Format(Text, FText::FromString(Sequence->GetName())).ToString(), ELogVerbosity::Warning)
2307   Вызывает SequenceWeights->SetWeight(SequenceID, InWeight)
```

<a id="sym-1469807"></a>

## UMovieSceneSequencePlayer::RemoveWeight

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2311 · function

```
void UMovieSceneSequencePlayer::RemoveWeight()
```

Передаёт управление RemoveWeight с аргументами MovieSceneSequenceID::Root. Сам вызов записан как отдельная инструкция.

AST · строки 2311–2314

```
2313 Вызывает RemoveWeight(MovieSceneSequenceID::Root)
```

<a id="sym-1469808"></a>

## UMovieSceneSequencePlayer::RemoveWeight

Source/Runtime/MovieScene/Private/MovieSceneSequencePlayer.cpp, строка 2316 · function

```
void UMovieSceneSequencePlayer::RemoveWeight(FMovieSceneSequenceID SequenceID)
```

AST · строки 2316–2323

```
2318 Объявляет — UMovieSceneEntitySystemLinker* Linker = RootTemplateInstance.GetEntitySystemLinker();
2319 Если (Linker && SequenceWeights)
2321   Вызывает SequenceWeights->RemoveWeight(SequenceID)
```

<a id="sym-1469809"></a>

## FMovieSceneSequenceTickInterval::FMovieSceneSequenceTickInterval

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickInterval.cpp, строка 24 · function

```
FMovieSceneSequenceTickInterval::FMovieSceneSequenceTickInterval(const AActor * InActor)
```

AST · строки 24–31

```
26 Вызывает check(InActor)
28 Записывает в TickIntervalSeconds значение InActor->PrimaryActorTick.TickInterval
29 Записывает в bTickWhenPaused значение InActor->PrimaryActorTick.bTickEvenWhenPaused
30 Записывает в bAllowRounding значение true
```

<a id="sym-1469810"></a>

## FMovieSceneSequenceTickInterval::FMovieSceneSequenceTickInterval

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickInterval.cpp, строка 33 · function

```
FMovieSceneSequenceTickInterval::FMovieSceneSequenceTickInterval(const UActorComponent * InActorComponent)
```

AST · строки 33–40

```
35 Вызывает check(InActorComponent)
37 Записывает в TickIntervalSeconds значение InActorComponent->PrimaryComponentTick.TickInterval
38 Записывает в bTickWhenPaused значение InActorComponent->PrimaryComponentTick.bTickEvenWhenPaused
39 Записывает в bAllowRounding значение true
```

<a id="sym-1469811"></a>

## FMovieSceneSequenceTickInterval::RoundTickIntervalMs

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickInterval.cpp, строка 42 · function

```
int32 FMovieSceneSequenceTickInterval::RoundTickIntervalMs() const
```

AST · строки 42–54

```
44 Объявляет — using namespace UE::MovieScene;
48 Если (bAllowRounding)
50   Возвращает FMath::CeilToInt(TickIntervalSeconds * (1000.f/GMovieSceneTickIntervalResolutionMs)) * GMovieSceneTickIntervalResolutionMs
53 Возвращает FMath::CeilToInt(TickIntervalSeconds * 1000.f)
```

<a id="sym-1469812"></a>

## FMovieSceneSequenceTickInterval::GetInheritedInterval

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickInterval.cpp, строка 56 · function

```
FMovieSceneSequenceTickInterval FMovieSceneSequenceTickInterval::GetInheritedInterval(UObject * ContextObject)
```

AST · строки 56–74

```
58 Объявляет — UObject* Current = ContextObject;
59 Цикл с условием — while (Current && !Current->IsA<ULevel>())
61   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Current))
63     Возвращает FMovieSceneSequenceTickInterval(SceneComponent)
65   Если (AActor* Actor = Cast<AActor>(Current))
67     Возвращает FMovieSceneSequenceTickInterval(Actor)
70   Записывает в Current значение Current->GetOuter()
73 Возвращает FMovieSceneSequenceTickInterval()
```

<a id="sym-1469813"></a>

## UMovieSceneSequenceTickManager::Get

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 37 · function

```
UMovieSceneSequenceTickManager * UMovieSceneSequenceTickManager::Get(UObject * PlaybackContext)
```

AST · строки 37–54

```
39 Вызывает check(PlaybackContext != nullptr && PlaybackContext->GetWorld() != nullptr)
40 Объявляет — UWorld* World = PlaybackContext->GetWorld();
43 Объявляет — UMovieSceneSequenceTickManager* TickManager = FindObject<UMovieSceneSequenceTickManager>(World, TEXT("GlobalMovieSceneSequenceTickManager"));
44 Если (!TickManager)
46   Записывает в TickManager значение NewObject<UMovieSceneSequenceTickManager>(World, TEXT("GlobalMovieSceneSequenceTickManager"))
48   Объявляет — FDelegateHandle Handle = World->AddMovieSceneSequenceTickHandler( FOnMovieSceneSequenceTick::FDelegate::CreateUObject(TickManager, &UMovieSceneSequenceTickManager::TickSequenceActors));
50   Вызывает check(Handle.IsValid())
51   Записывает в TickManager->WorldTickDelegateHandle значение Handle
53 Возвращает TickManager
```

<a id="sym-1469814"></a>

## UMovieSceneSequenceTickManager::UMovieSceneSequenceTickManager

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 57 · function

```
UMovieSceneSequenceTickManager::UMovieSceneSequenceTickManager(const FObjectInitializer & Init)
```

AST · строки 57–61

```
58 Инициализирует — : Super(Init)
60 Записывает в PendingActorOperations значение nullptr
```

<a id="sym-1469815"></a>

## UMovieSceneSequenceTickManager::AddReferencedObjects

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 63 · function

```
void UMovieSceneSequenceTickManager::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 63–72

```
65 Вызывает Super::AddReferencedObjects(InThis, Collector)
67 Объявляет — UMovieSceneSequenceTickManager* This = CastChecked<UMovieSceneSequenceTickManager>(InThis);
68 Перебор — for (FLinkerGroup& Group : This->LinkerGroups)
70   Вызывает Collector.AddReferencedObject(Group.Linker)
```

<a id="sym-1469816"></a>

## UMovieSceneSequenceTickManager::GetLinker

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 74 · function

```
UMovieSceneEntitySystemLinker * UMovieSceneSequenceTickManager::GetLinker(const FMovieSceneSequenceTickInterval & TickInterval)
```

AST · строки 74–85

```
76 Объявляет — const int32 RoundedTickIntervalMs = TickInterval.RoundTickIntervalMs();
77 Перебор — for (const FLinkerGroup& Group : LinkerGroups)
79   Если (Group.RoundedTickIntervalMs == RoundedTickIntervalMs)
81     Возвращает Group.Linker
84 Возвращает nullptr
```

<a id="sym-1469817"></a>

## UMovieSceneSequenceTickManager::GetRunner

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 87 · function

```
TSharedPtr<FMovieSceneEntitySystemRunner> UMovieSceneSequenceTickManager::GetRunner(const FMovieSceneSequenceTickInterval & TickInterval)
```

AST · строки 87–98

```
89 Объявляет — const int32 RoundedTickIntervalMs = TickInterval.RoundTickIntervalMs();
90 Перебор — for (FLinkerGroup& Group : LinkerGroups)
92   Если (Group.RoundedTickIntervalMs == RoundedTickIntervalMs)
94     Возвращает Group.Runner
97 Возвращает nullptr
```

<a id="sym-1469818"></a>

## UMovieSceneSequenceTickManager::BeginDestroy

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 100 · function

```
void UMovieSceneSequenceTickManager::BeginDestroy()
```

AST · строки 100–113

```
102 Если (WorldTickDelegateHandle.IsValid())
104   Объявляет — UWorld* World = GetTypedOuter<UWorld>();
105   Если (ensure(World != nullptr))
107     Вызывает World->RemoveMovieSceneSequenceTickHandler(WorldTickDelegateHandle)
108     Вызывает WorldTickDelegateHandle.Reset()
112 Вызывает Super::BeginDestroy()
```

<a id="sym-1469819"></a>

## UMovieSceneSequenceTickManager::RegisterTickClient

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 115 · function

```
void UMovieSceneSequenceTickManager::RegisterTickClient(const FMovieSceneSequenceTickInterval & ResolvedTickInterval,TScriptInterface<IMovieSceneSequenceTickManagerClient> InTickInterface)
```

AST · строки 115–233

```
117 Объявляет — using namespace UE::MovieScene;
119 Объявляет — UObject* InterfaceObject = InTickInterface.GetObject();
120 Объявляет — IMovieSceneSequenceTickManagerClient* ClientInterface = InTickInterface.GetInterface();
121 Если (!ensure(InterfaceObject && ClientInterface))
123   Завершает вызов без значения
127 Если (PendingActorOperations)
129   Вызывает PendingActorOperations->Add(FPendingOperation{ InTickInterface, InterfaceObject, ResolvedTickInterval, FPendingOperation::EType::Register })
130   Завершает вызов без значения
133 Ветка препроцессора — #if DO_GUARD_SLOW
134   Объявляет — UWorld* ThisWorld = GetWorld();
135   Объявляет — UWorld* ObjectWorld = InterfaceObject->GetWorld();
136   Вызывает checkfSlow(ObjectWorld == ThisWorld, TEXT("Attempting to register object %s that is a part of world %s to a sequence tick manager contained within world %s."), *InterfaceObject->GetName(), ObjectWorld ? *ObjectWorld->GetName() : TEXT("nullptr"), ThisWorld ? *ThisWorld->GetName() : TEXT("nullptr"))
141 Вызывает UnregisterTickClientImpl(InTickInterface.GetInterface())
143 Объявляет — const int32 DesiredTickIntervalMs = ResolvedTickInterval.RoundTickIntervalMs();
147 Объявляет — int32 LinkerIndex = 0;
148 Цикл — for (; LinkerIndex < LinkerGroups.GetMaxIndex(); ++LinkerIndex)
150   Если (LinkerGroups.IsAllocated(LinkerIndex) && LinkerGroups[LinkerIndex].RoundedTickIntervalMs == DesiredTickIntervalMs)
152     Выходит из ближайшего цикла или switch — break;
156 Объявляет — const float DesiredBudgetMs = ResolvedTickInterval.EvaluationBudgetMicroseconds / 1000.f;
157 Если (!LinkerGroups.IsValidIndex(LinkerIndex))
159   Записывает в LinkerIndex значение LinkerGroups.Emplace()
161   Объявляет — TStringBuilder<64> LinkerName;
162   Вызывает LinkerName.Append(TEXT("MovieSceneSequencePlayerEntityLinker"))
163   Если (DesiredTickIntervalMs != 0)
165     Вызывает LinkerName.Appendf(TEXT("_%i_ms"), DesiredTickIntervalMs)
171   Объявляет — const FName UniqueLinkerName = MakeUniqueObjectName(GetWorld(), UMovieSceneEntitySystemLinker::StaticClass(), LinkerName.ToString());
172   Объявляет — UMovieSceneEntitySystemLinker* Linker = UMovieSceneEntitySystemLinker::FindOrCreateLinker(GetWorld(), EEntitySystemLinkerRole::LevelSequences, *UniqueLinkerName.ToString());
173   Вызывает check(Linker)
175   Объявляет — FLinkerGroup& NewGroup = LinkerGroups[LinkerIndex];
176   Записывает в NewGroup.Linker значение Linker
177   Записывает в NewGroup.Runner значение Linker->GetRunner()
178   Записывает в NewGroup.RoundedTickIntervalMs значение DesiredTickIntervalMs
179   Записывает в NewGroup.FrameBudgetMs значение DesiredBudgetMs
180   Записывает в NewGroup.NumClients значение 1
182 Иначе
184   Объявляет — FLinkerGroup& ExistingGroup = LinkerGroups[LinkerIndex];
185   Операция — ++ExistingGroup.NumClients
191   Если (ExistingGroup.FrameBudgetMs != DesiredBudgetMs)
193     Если (ExistingGroup.FrameBudgetMs == 0.f)
195       Записывает в ExistingGroup.FrameBudgetMs значение DesiredBudgetMs
197       Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
198         Объявляет — TSharedRef<FTokenizedMessage> Message = FMessageLog("PIE") .Warning(LOCTEXT("BudgetMismatch", "Attempting to play multiple sequences with the same tick interval but different budgets. Lowest budget will be used, but may result in undesired multi-frame effects.")) ->AddToken(FTextToken::Create(LOCTEXT("ClientList", "Initiating tick client "))) ->AddToken(FUObjectToken::Create(InterfaceObject)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("ExistingClients", " with budget of {0}μs into group with an interval of {1}ms and budget of {2}μs. Existing clients: "), FMath::RoundToInt(DesiredBudgetMs/1000.f), ExistingGroup.RoundedTickIntervalMs, FMath::RoundToInt(ExistingGroup.FrameBudgetMs/1000.f))));
204         Перебор — for (const FTickableClientData& Client : TickableClients)
206           Если (Client.LinkerIndex == LinkerIndex)
208             Объявляет — UObject* Object = Client.WeakObject.Get();
209             Цикл с условием — while (Object && !(Object->IsA<AActor>() || Object->IsA<USceneComponent>()))
211               Записывает в Object значение Object->GetOuter()
213             Вызывает Message->AddToken(FUObjectToken::Create(Object))
218     Иначе
218       Если (DesiredBudgetMs != 0.f)
220         Записывает в ExistingGroup.FrameBudgetMs значение FMath::Min(ExistingGroup.FrameBudgetMs, DesiredBudgetMs)
225 Вызывает checkSlow(LinkerIndex >= 0 && LinkerIndex < uint16(-1))
227 Вызывает TickableClients.Add(FTickableClientData{ ClientInterface, InterfaceObject, static_cast<uint16>(LinkerIndex), ResolvedTickInterval.bTickWhenPaused })
```

<a id="sym-1469820"></a>

## UMovieSceneSequenceTickManager::UnregisterTickClient

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 235 · function

```
void UMovieSceneSequenceTickManager::UnregisterTickClient(TScriptInterface<IMovieSceneSequenceTickManagerClient> InTickInterface)
```

AST · строки 235–260

```
237 Объявляет — using namespace UE::MovieScene;
239 Объявляет — IMovieSceneSequenceTickManagerClient* ClientInterface = InTickInterface.GetInterface();
240 Если (!ensure(ClientInterface))
242   Завершает вызов без значения
246 Если (PendingActorOperations)
248   Вызывает PendingActorOperations->Add(FPendingOperation{ InTickInterface, InTickInterface.GetObject(), FMovieSceneSequenceTickInterval(), FPendingOperation::EType::Unregister })
249   Завершает вызов без значения
253 Объявляет — UObject* Object = InTickInterface.GetObject();
254 Если (Object)
256   Вызывает ClearLatentActions(Object)
259 Вызывает UnregisterTickClientImpl(ClientInterface)
```

<a id="sym-1469821"></a>

## UMovieSceneSequenceTickManager::UnregisterTickClientImpl

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 262 · function

```
void UMovieSceneSequenceTickManager::UnregisterTickClientImpl(IMovieSceneSequenceTickManagerClient * InClientInterface)
```

AST · строки 262–279

```
264 Объявляет — const int32 ClientIndex = Algo::IndexOfBy(TickableClients, InClientInterface, &FTickableClientData::Interface);
265 Если (!TickableClients.IsValidIndex(ClientIndex))
267   Завершает вызов без значения
270 Объявляет — const int32 LinkerIndex = TickableClients[ClientIndex].LinkerIndex;
271 Вызывает checkSlow(LinkerGroups.IsValidIndex(LinkerIndex))
273 Вызывает TickableClients.RemoveAtSwap(ClientIndex)
275 Если (--LinkerGroups[LinkerIndex].NumClients == 0)
277   Вызывает LinkerGroups.RemoveAt(LinkerIndex)
```

<a id="sym-1469822"></a>

## UMovieSceneSequenceTickManager::TickSequenceActors

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 281 · function

```
void UMovieSceneSequenceTickManager::TickSequenceActors(float DeltaSeconds)
```

AST · строки 281–436

```
283 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(MovieSceneEval)
284 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_SequenceTickManager)
286 Если (IsUnreachable() || HasAnyFlags(RF_BeginDestroyed))
288   Завершает вызов без значения
295 Объявляет — UWorld* World = GetTypedOuter<UWorld>();
296 Вызывает checkSlow(World != nullptr)
297 Ветка препроцессора — #if DO_GUARD_SLOW
298   Вызывает ensure(LatentActionManager.IsEmpty())
301 Объявляет — const bool bIsPaused = World->IsPaused();
302 Объявляет — const float CurrentUnpausedTimeSeconds = World->GetUnpausedTimeSeconds();
303 Объявляет — const float CurrentTimeSeconds = World->GetTimeSeconds();
305 Операция — struct FUpdatedDeltaTimes { float UnpausedDeltaTime; float DeltaTime; }
311 Операция — using InlineSparseAllocator = TSparseArrayAllocator<TInlineAllocator<16>, TInlineAllocator<4>>;
314 Объявляет — TSparseArray<FUpdatedDeltaTimes, InlineSparseAllocator> UpdatedDeltaTimes;
316 Объявляет — TBitArray<> OutstandingLinkers;
321 Цикл — for (int32 Index = 0; Index < LinkerGroups.GetMaxIndex(); ++Index)
323   Если (LinkerGroups.IsAllocated(Index))
326     Объявляет — FLinkerGroup& Group = LinkerGroups[Index];
328     Объявляет — float UnpausedDeltaTime = DeltaSeconds;
329     Объявляет — float DeltaTime = DeltaSeconds;
333     Если (Group.Runner->IsCurrentlyEvaluating())
335       Вызывает OutstandingLinkers.PadToNum(Index + 1, false)
336       Записывает в OutstandingLinkers[Index] значение true
337       Переходит к следующей итерации — continue;
340     Если (Group.LastUnpausedTimeSeconds >= 0.f)
342       Записывает в UnpausedDeltaTime значение CurrentUnpausedTimeSeconds - Group.LastUnpausedTimeSeconds
343       Записывает в DeltaTime значение CurrentTimeSeconds - Group.LastTimeSeconds
345       Если (UnpausedDeltaTime < Group.RoundedTickIntervalMs * 0.001f)
349         Переходит к следующей итерации — continue;
355     Записывает в Group.LastUnpausedTimeSeconds значение CurrentUnpausedTimeSeconds
356     Записывает в Group.LastTimeSeconds значение CurrentTimeSeconds
358     Вызывает UpdatedDeltaTimes.Insert(Index, FUpdatedDeltaTimes{ UnpausedDeltaTime, DeltaTime })
363 Если (UpdatedDeltaTimes.Num() == 0 && OutstandingLinkers.Num() == 0)
365   Завершает вызов без значения
368 Объявляет — TArray<FPendingOperation> CurrentPendingActorOperations;
371 Объявляет — TGuardValue<TArray<FPendingOperation>*> Guard(PendingActorOperations, &CurrentPendingActorOperations);
375 Если (UpdatedDeltaTimes.Num() != 0)
377   Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_TickClients)
378   Перебор — for (const FTickableClientData& Client : TickableClients)
380     Объявляет — const bool bCanTick = (Client.bTickWhenPaused || !bIsPaused) && Client.WeakObject.Get() != nullptr;
381     Если (bCanTick && UpdatedDeltaTimes.IsValidIndex(Client.LinkerIndex))
383       Объявляет — const FUpdatedDeltaTimes Delta = UpdatedDeltaTimes[Client.LinkerIndex];
384       Объявляет — const float DeltaTime = Client.bTickWhenPaused ? Delta.UnpausedDeltaTime : Delta.DeltaTime;
386       Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> Runner = LinkerGroups[Client.LinkerIndex].Runner;
387       Вызывает Client.Interface->TickFromSequenceTickManager(DeltaTime, Runner.Get())
394 Цикл — for (TConstSetBitIterator<> LinkerIndex(OutstandingLinkers); LinkerIndex; ++LinkerIndex)
396   Объявляет — FLinkerGroup& Group = LinkerGroups[LinkerIndex.GetIndex()];
398   Если (Group.Linker == nullptr || Group.Linker->IsUnreachable() || Group.Linker->HasAnyFlags(RF_BeginDestroyed))
400     Переходит к следующей итерации — continue;
403   Вызывает check(!UpdatedDeltaTimes.IsValidIndex(LinkerIndex.GetIndex()))
405   Вызывает Group.Runner->Flush(Group.FrameBudgetMs)
410 Цикл — for (int32 Index = 0; Index < UpdatedDeltaTimes.GetMaxIndex(); ++Index)
412   Если (UpdatedDeltaTimes.IsAllocated(Index))
414     Объявляет — FLinkerGroup& Group = LinkerGroups[Index];
416     Если (Group.Linker == nullptr || Group.Linker->IsUnreachable() || Group.Linker->HasAnyFlags(RF_BeginDestroyed))
418       Переходит к следующей итерации — continue;
422     Вызывает ensureMsgf(!Group.Runner->IsCurrentlyEvaluating(), TEXT("Linker is part-way thorugh a flush when a new flush is being instigated. This is undefined behavior."))
424     Если (Group.Runner->HasQueuedUpdates())
426       Вызывает Group.Runner->Flush(Group.FrameBudgetMs)
433 Вызывает ProcessPendingOperations(CurrentPendingActorOperations)
435 Вызывает RunLatentActions()
```

<a id="sym-1469823"></a>

## UMovieSceneSequenceTickManager::ProcessPendingOperations

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 438 · function

```
void UMovieSceneSequenceTickManager::ProcessPendingOperations(TArrayView<const FPendingOperation> InOperations)
```

AST · строки 438–456

```
441 Перебор — for (const FPendingOperation& PendingOperation : InOperations)
444   Если (PendingOperation.WeakObject.Get() != nullptr)
446     Если (PendingOperation.Type == FPendingOperation::EType::Register)
448       Вызывает RegisterTickClient(PendingOperation.TickInterval, PendingOperation.Interface)
450     Иначе
452       Вызывает UnregisterTickClient(PendingOperation.Interface)
```

<a id="sym-1469824"></a>

## UMovieSceneSequenceTickManager::ClearLatentActions

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 458 · function

```
void UMovieSceneSequenceTickManager::ClearLatentActions(UObject * Object)
```

Передаёт управление LatentActionManager.ClearLatentActions с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает LatentActionManager.ClearLatentActions(Object)
```

<a id="sym-1469825"></a>

## UMovieSceneSequenceTickManager::AddLatentAction

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 463 · function

```
void UMovieSceneSequenceTickManager::AddLatentAction(FMovieSceneSequenceLatentActionDelegate Delegate)
```

Передаёт управление LatentActionManager.AddLatentAction с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает LatentActionManager.AddLatentAction(Delegate)
```

<a id="sym-1469826"></a>

## UMovieSceneSequenceTickManager::RunLatentActions

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 468 · function

```
void UMovieSceneSequenceTickManager::RunLatentActions()
```

AST · строки 468–474

```
470 Вызывает LatentActionManager.RunLatentActions([this] { this->FlushRunners(); })
```

<a id="sym-1469827"></a>

## UMovieSceneSequenceTickManager::RunLatentActions::__anon9f16979d0102

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 471 · function

```
UMovieSceneSequenceTickManager::RunLatentActions::__anon9f16979d0102
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [this]
472 Вызывает this->FlushRunners()
```

<a id="sym-1469828"></a>

## UMovieSceneSequenceTickManager::FlushRunners

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 476 · function

```
void UMovieSceneSequenceTickManager::FlushRunners()
```

AST · строки 476–495

```
478 Объявляет — TArray<FPendingOperation> CurrentPendingActorOperations;
481 Объявляет — TGuardValue<TArray<FPendingOperation>*> Guard(PendingActorOperations, &CurrentPendingActorOperations);
482 Перебор — for (FLinkerGroup& LinkerGroup : LinkerGroups)
484   Если (LinkerGroup.Linker == nullptr || LinkerGroup.Linker->IsUnreachable() || LinkerGroup.Linker->HasAnyFlags(RF_BeginDestroyed))
486     Переходит к следующей итерации — continue;
489   Вызывает LinkerGroup.Runner->Flush()
494 Вызывает ProcessPendingOperations(CurrentPendingActorOperations)
```

<a id="sym-1469829"></a>

## FMovieSceneLatentActionManager::AddLatentAction

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 497 · function

```
void FMovieSceneLatentActionManager::AddLatentAction(FMovieSceneSequenceLatentActionDelegate Delegate)
```

AST · строки 497–501

```
499 Вызывает check(Delegate.GetUObject() != nullptr)
500 Вызывает LatentActions.Add(Delegate)
```

<a id="sym-1469830"></a>

## FMovieSceneLatentActionManager::ClearLatentActions

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 503 · function

```
void FMovieSceneLatentActionManager::ClearLatentActions(UObject * Object)
```

AST · строки 503–516

```
505 Вызывает check(Object)
507 Перебор — for (FMovieSceneSequenceLatentActionDelegate& Action : LatentActions)
511   Если (Action.IsBound() && Action.GetUObject() == Object)
513     Вызывает Action.Unbind()
```

<a id="sym-1469831"></a>

## FMovieSceneLatentActionManager::ClearLatentActions

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 518 · function

```
void FMovieSceneLatentActionManager::ClearLatentActions()
```

AST · строки 518–524

```
520 Если (ensureMsgf(!bIsRunningLatentActions, TEXT("Can't clear latent actions while they are running!")))
522   Вызывает LatentActions.Reset()
```

<a id="sym-1469832"></a>

## FMovieSceneLatentActionManager::RunLatentActions

Source/Runtime/MovieScene/Private/MovieSceneSequenceTickManager.cpp, строка 526 · function

```
void FMovieSceneLatentActionManager::RunLatentActions(TFunctionRef<void ()> FlushCallback)
```

AST · строки 526–587

```
528 Если (bIsRunningLatentActions)
533   Завершает вызов без значения
536 Объявляет — TGuardValue<bool> IsRunningLatentActionsGuard(bIsRunningLatentActions, true);
538 Объявляет — int32 NumLoopsLeft = UE::MovieScene::GMovieSceneMaxLatentActionLoops;
539 Цикл с условием — while (LatentActions.Num() > 0)
544   Объявляет — int32 Index = 0;
545   Объявляет — TSet<UObject*> ExecutedDelegateOwners;
546   Цикл с условием — while (Index < LatentActions.Num())
548     Объявляет — const FMovieSceneSequenceLatentActionDelegate& Delegate = LatentActions[Index];
549     Если (!Delegate.IsBound())
551       Вызывает LatentActions.RemoveAt(Index)
552       Переходит к следующей итерации — continue;
555     Объявляет — UObject* BoundObject = Delegate.GetUObject();
556     Если (ensure(BoundObject) && !ExecutedDelegateOwners.Contains(BoundObject))
558       Объявляет — UMovieSceneSequencePlayer* Player = Cast<UMovieSceneSequencePlayer>(BoundObject);
559       Если (Player && Player->IsEvaluating())
563         Операция — ++Index
565       Иначе
567         Вызывает Delegate.ExecuteIfBound()
568         Вызывает LatentActions.RemoveAt(Index)
570       Вызывает ExecutedDelegateOwners.Add(BoundObject)
572     Иначе
574       Операция — ++Index
578   Вызывает FlushCallback()
580   Операция — --NumLoopsLeft
581   Если (!ensureMsgf(NumLoopsLeft > 0, TEXT("Detected possible infinite loop! Are you requeuing the same latent action over and over?")))
584     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1469833"></a>

## UE::MovieScene::FSubSequenceSpace::FSubSequenceSpace

Source/Runtime/MovieScene/Private/MovieSceneSequenceVisitor.cpp, строка 18 · function

```
UE::MovieScene::FSubSequenceSpace::FSubSequenceSpace()
```

AST · строки 18–24

```
19 Инициализирует — : RootToSequenceTransform() , SequenceID(MovieSceneSequenceID::Root) , RootClampRange(TRange<FFrameNumber>::All()) , LocalClampRange(TRange<FFrameNumber>::All()) , HierarchicalBias(0)
24 Пустое тело функции.
```

<a id="sym-1469834"></a>

## UE::MovieScene::VisitTrackImpl

Source/Runtime/MovieScene/Private/MovieSceneSequenceVisitor.cpp, строка 26 · prototype

```
void UE::MovieScene::VisitTrackImpl(const FSequenceVisitParams & InParams,UMovieSceneTrack * InTrack,ISequenceVisitor & InVisitor,const FGuid & ObjectBinding,FSubSequencePath * InOutRootPath,FSubSequenceSpace * SubSequenceSpace)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469838)

<a id="sym-1469835"></a>

## UE::MovieScene::VisitSequenceImpl

Source/Runtime/MovieScene/Private/MovieSceneSequenceVisitor.cpp, строка 27 · prototype

```
void UE::MovieScene::VisitSequenceImpl(UMovieSceneSequence * Sequence,const FSequenceVisitParams & InParams,ISequenceVisitor & InVisitor,FSubSequencePath * InOutRootPath,FSubSequenceSpace * SubSequenceSpace)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469839)

<a id="sym-1469836"></a>

## UE::MovieScene::VisitSubTrackImpl

Source/Runtime/MovieScene/Private/MovieSceneSequenceVisitor.cpp, строка 29 · function

```
void UE::MovieScene::VisitSubTrackImpl(const FSequenceVisitParams & InParams,UMovieSceneSubTrack * SubTrack,ISequenceVisitor & InVisitor,const FGuid & ObjectBinding,FSubSequencePath * InOutRootPath,FSubSequenceSpace * SubSequenceSpace)
```

AST · строки 29–98

```
31 Если (SubTrack->IsEvalDisabled() && !InParams.bVisitDisabledSubSequences)
33   Завершает вызов без значения
36 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : SubTrack->GetEvaluationField().Entries)
38   Если (EnumHasAnyFlags(Entry.Flags, ESectionEvaluationFlags::PreRoll) || EnumHasAnyFlags(Entry.Flags, ESectionEvaluationFlags::PostRoll))
40     Переходит к следующей итерации — continue;
43   Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Entry.Section);
45   Если (SubSection && SubTrack->IsRowEvalDisabled(SubSection->GetRowIndex()) && !InParams.bVisitDisabledSubSequences)
47     Переходит к следующей итерации — continue;
50   Объявляет — UMovieSceneSequence* SubSequence = SubSection ? SubSection->GetSequence() : nullptr;
51   Если (SubSequence == nullptr)
53     Переходит к следующей итерации — continue;
56   Вызывает InVisitor.VisitStartSubSequence(SubSection, ObjectBinding, *SubSequenceSpace)
58   Объявляет — auto VisitRange = [&InOutRootPath, &InVisitor, &InParams, SubSection, &ObjectBinding, SubSequence, SubSequenceSpace](TRange<FFrameTime> Range) { TRange<FFrameNumber> EffectiveRange = ConvertToDiscreteRange(TRange<FFrameTime>::Intersection(Range, ConvertToFrameTimeRange(SubSequenceSpace->RootClampRange))); if (!EffectiveRange.IsEmpty()) { FMovieSceneSequenceTransform OuterToInnerTransform = SubSection->OuterToInnerTransform(); FMovieSceneSequenceID LocalSequenceID = SubSection->GetSequenceID(); const FMovieSceneSequenceID SubSequenceID = InOutRootPath->ResolveChildSequenceID(LocalSequenceID); FSubSequenceSpace LocalSpace; LocalSpace.RootToSequenceTransform = OuterToInnerTransform * SubSequenceSpace->RootToSequenceTransform; LocalSpace.StartBreadcrumbs = SubSequenceSpace->StartBreadcrumbs; LocalSpace.EndBreadcrumbs = SubSequenceSpace->EndBreadcrumbs; LocalSpace.SequenceID = InOutRootPath->ResolveChildSequenceID(LocalSequenceID); LocalSpace.RootClampRange = EffectiveRange; LocalSpace.LocalClampRange = ConvertToDiscreteRange(LocalSpace.RootToSequenceTransform.ComputeTraversedHull(EffectiveRange)); LocalSpace.HierarchicalBias = SubSequenceSpace->HierarchicalBias + SubSection->Parameters.HierarchicalBias; if (OuterToInnerTransform.NeedsBreadcrumbs()) { OuterToInnerTransform.TransformTime(DiscreteInclusiveLower(EffectiveRange.GetLowerBoundValue()), FTransformTimeParams().AppendBreadcrumbs(LocalSpace.StartBreadcrumbs)); OuterToInnerTransform.TransformTime(DiscreteExclusiveUpper(EffectiveRange.GetUpperBoundValue()), FTransformTimeParams().AppendBreadcrumbs(LocalSpace.EndBreadcrumbs)); } // Recurse into the sub sequence InOutRootPath->PushGeneration(SubSequenceID, LocalSequenceID); { InVisitor.VisitSubSequence(SubSequence, ObjectBinding, LocalSpace); VisitSequenceImpl(SubSequence, InParams, InVisitor, InOutRootPath, &LocalSpace); } InOutRootPath->PopGenerations(1); } return true; };
93   Объявляет — FMovieSceneInverseSequenceTransform SequenceToRootTransform = SubSequenceSpace->RootToSequenceTransform.Inverse();
94   Вызывает SequenceToRootTransform.TransformFiniteRangeWithinRange(ConvertToFrameTimeRange(Entry.Range), VisitRange, SubSequenceSpace->StartBreadcrumbs, SubSequenceSpace->EndBreadcrumbs)
96   Вызывает InVisitor.VisitEndSubSequence(SubSection, ObjectBinding, *SubSequenceSpace)
```

<a id="sym-1469837"></a>

## UE::MovieScene::VisitSubTrackImpl::__anon23361a470102

Source/Runtime/MovieScene/Private/MovieSceneSequenceVisitor.cpp, строка 59 · function

```
UE::MovieScene::VisitSubTrackImpl::__anon23361a470102(TRange<FFrameTime> Range)
```

Лямбда AST · строки 59–91

```
58 Захват лямбды — [&InOutRootPath, &InVisitor, &InParams, SubSection, &ObjectBinding, SubSequence, SubSequenceSpace]
60 Объявляет — TRange<FFrameNumber> EffectiveRange = ConvertToDiscreteRange(TRange<FFrameTime>::Intersection(Range, ConvertToFrameTimeRange(SubSequenceSpace->RootClampRange)));
61 Если (!EffectiveRange.IsEmpty())
63   Объявляет — FMovieSceneSequenceTransform OuterToInnerTransform = SubSection->OuterToInnerTransform();
64   Объявляет — FMovieSceneSequenceID LocalSequenceID = SubSection->GetSequenceID();
65   Объявляет — const FMovieSceneSequenceID SubSequenceID = InOutRootPath->ResolveChildSequenceID(LocalSequenceID);
67   Объявляет — FSubSequenceSpace LocalSpace;
68   Записывает в LocalSpace.RootToSequenceTransform значение OuterToInnerTransform * SubSequenceSpace->RootToSequenceTransform
69   Записывает в LocalSpace.StartBreadcrumbs значение SubSequenceSpace->StartBreadcrumbs
70   Записывает в LocalSpace.EndBreadcrumbs значение SubSequenceSpace->EndBreadcrumbs
71   Записывает в LocalSpace.SequenceID значение InOutRootPath->ResolveChildSequenceID(LocalSequenceID)
72   Записывает в LocalSpace.RootClampRange значение EffectiveRange
73   Записывает в LocalSpace.LocalClampRange значение ConvertToDiscreteRange(LocalSpace.RootToSequenceTransform.ComputeTraversedHull(EffectiveRange))
74   Записывает в LocalSpace.HierarchicalBias значение SubSequenceSpace->HierarchicalBias + SubSection->Parameters.HierarchicalBias
76   Если (OuterToInnerTransform.NeedsBreadcrumbs())
78     Вызывает OuterToInnerTransform.TransformTime(DiscreteInclusiveLower(EffectiveRange.GetLowerBoundValue()), FTransformTimeParams().AppendBreadcrumbs(LocalSpace.StartBreadcrumbs))
79     Вызывает OuterToInnerTransform.TransformTime(DiscreteExclusiveUpper(EffectiveRange.GetUpperBoundValue()), FTransformTimeParams().AppendBreadcrumbs(LocalSpace.EndBreadcrumbs))
83   Вызывает InOutRootPath->PushGeneration(SubSequenceID, LocalSequenceID)
85   Вызывает InVisitor.VisitSubSequence(SubSequence, ObjectBinding, LocalSpace)
86   Вызывает VisitSequenceImpl(SubSequence, InParams, InVisitor, InOutRootPath, &LocalSpace)
88   Вызывает InOutRootPath->PopGenerations(1)
90 Возвращает true
```

<a id="sym-1469838"></a>

## UE::MovieScene::VisitTrackImpl

Source/Runtime/MovieScene/Private/MovieSceneSequenceVisitor.cpp, строка 100 · function

```
void UE::MovieScene::VisitTrackImpl(const FSequenceVisitParams & InParams,UMovieSceneTrack * InTrack,ISequenceVisitor & InVisitor,const FGuid & ObjectBinding,FSubSequencePath * InOutRootPath,FSubSequenceSpace * SubSequenceSpace)
```

AST · строки 100–125

```
102 Если (InParams.bVisitSubSequences)
104   Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(InTrack))
106     Вызывает VisitSubTrackImpl(InParams, SubTrack, InVisitor, ObjectBinding, InOutRootPath, SubSequenceSpace)
110 Если (InParams.bVisitTracks || InParams.bVisitRootTracks)
112   Вызывает InVisitor.VisitTrack(InTrack, ObjectBinding, *SubSequenceSpace)
115 Если (InParams.bVisitSections)
117   Перебор — for (UMovieSceneSection* Section : InTrack->GetAllSections())
119     Если (Section->IsActive() || InParams.bVisitDisabledSections)
121       Вызывает InVisitor.VisitSection(InTrack, Section, ObjectBinding, *SubSequenceSpace)
```

<a id="sym-1469839"></a>

## UE::MovieScene::VisitSequenceImpl

Source/Runtime/MovieScene/Private/MovieSceneSequenceVisitor.cpp, строка 127 · function

```
void UE::MovieScene::VisitSequenceImpl(UMovieSceneSequence * Sequence,const FSequenceVisitParams & InParams,ISequenceVisitor & InVisitor,FSubSequencePath * InOutRootPath,FSubSequenceSpace * SubSequenceSpace)
```

AST · строки 127–167

```
129 Вызывает check(Sequence)
131 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
132 Если (!MovieScene)
134   Завершает вызов без значения
137 Если (InParams.bVisitRootTracks)
139   Если (UMovieSceneTrack* Track = MovieScene->GetCameraCutTrack())
141     Вызывает VisitTrackImpl(InParams, Track, InVisitor, FGuid(), InOutRootPath, SubSequenceSpace)
144   Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
146     Вызывает VisitTrackImpl(InParams, Track, InVisitor, FGuid(), InOutRootPath, SubSequenceSpace)
150 Если (InParams.bVisitObjectBindings)
152   Перебор — for (const FMovieSceneBinding& ObjectBinding : ((const UMovieScene*)MovieScene)->GetBindings())
154     Вызывает InVisitor.VisitObjectBinding(ObjectBinding, *SubSequenceSpace)
156     Если (!InParams.CanVisitTracksOrSections())
158       Переходит к следующей итерации — continue;
161     Перебор — for (UMovieSceneTrack* Track : ObjectBinding.GetTracks())
163       Вызывает VisitTrackImpl(InParams, Track, InVisitor, ObjectBinding.GetObjectGuid(), InOutRootPath, SubSequenceSpace)
```

<a id="sym-1469840"></a>

## UE::MovieScene::VisitSequence

Source/Runtime/MovieScene/Private/MovieSceneSequenceVisitor.cpp, строка 169 · function

```
void UE::MovieScene::VisitSequence(UMovieSceneSequence * Sequence,const FSequenceVisitParams & InParams,ISequenceVisitor & Visitor)
```

AST · строки 169–175

```
171 Объявляет — FSubSequenceSpace RootSpace;
172 Объявляет — FSubSequencePath RootPath;
174 Вызывает VisitSequenceImpl(Sequence, InParams, Visitor, &RootPath, &RootSpace)
```

<a id="sym-1469841"></a>

## UE::MovieScene::SignalScopedSignedObjectModifyFlush

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 31 · function

```
void UE::MovieScene::SignalScopedSignedObjectModifyFlush()
```

AST · строки 31–44

```
34 Объявляет — TSet<TWeakPtr<IDeferredSignedObjectFlushSignal>> Temp;
35 Вызывает Swap(Temp, GDeferredSignedObjectFlushSignals)
37 Перебор — for (TWeakPtr<UE::MovieScene::IDeferredSignedObjectFlushSignal> WeakSignal : Temp)
39   Если (TSharedPtr<UE::MovieScene::IDeferredSignedObjectFlushSignal> Signal = WeakSignal.Pin())
41     Вызывает Signal->OnDeferredModifyFlush()
```

<a id="sym-1469842"></a>

## UE::MovieScene::FScopedSignedObjectModifyDefer::FScopedSignedObjectModifyDefer

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 46 · function

```
UE::MovieScene::FScopedSignedObjectModifyDefer::FScopedSignedObjectModifyDefer(bool bInForceFlush)
```

AST · строки 46–50

```
48 Операция — ++GScopedSignedObjectDeferCount
49 Записывает в bForceFlush значение bInForceFlush
```

<a id="sym-1469843"></a>

## UE::MovieScene::FScopedSignedObjectModifyDefer::~FScopedSignedObjectModifyDefer

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 52 · function

```
UE::MovieScene::FScopedSignedObjectModifyDefer::~FScopedSignedObjectModifyDefer()
```

AST · строки 52–64

```
54 Операция — --GScopedSignedObjectDeferCount
56 Если (GScopedSignedObjectDeferCount == 0 || bForceFlush)
58   Если (GDeferredSignedObjectChangeHandler.IsValid())
60     Вызывает GDeferredSignedObjectChangeHandler.Pin()->Flush()
62   Вызывает SignalScopedSignedObjectModifyFlush()
```

<a id="sym-1469844"></a>

## UE::MovieScene::FScopedSignedObjectModifySuppress::FScopedSignedObjectModifySuppress

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 66 · function

```
UE::MovieScene::FScopedSignedObjectModifySuppress::FScopedSignedObjectModifySuppress(bool bInWarnModifyCompiledData)
```

AST · строки 66–75

```
67 Инициализирует — : bWarnModifyCompiledData(bInWarnModifyCompiledData)
69 Операция — ++GScopedSignedObjectSuppressCount
71 Если (bWarnModifyCompiledData)
73   Операция — ++GScopedSignedObjectWarnModifyCompiledData
```

<a id="sym-1469845"></a>

## UE::MovieScene::FScopedSignedObjectModifySuppress::~FScopedSignedObjectModifySuppress

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 77 · function

```
UE::MovieScene::FScopedSignedObjectModifySuppress::~FScopedSignedObjectModifySuppress()
```

AST · строки 77–87

```
79 Операция — --GScopedSignedObjectSuppressCount
80 Вызывает check(GScopedSignedObjectSuppressCount >= 0)
82 Если (bWarnModifyCompiledData)
84   Операция — --GScopedSignedObjectWarnModifyCompiledData
85   Вызывает check(GScopedSignedObjectWarnModifyCompiledData >= 0)
```

<a id="sym-1469846"></a>

## UMovieSceneSignedObject::UMovieSceneSignedObject

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 93 · function

```
UMovieSceneSignedObject::UMovieSceneSignedObject(const FObjectInitializer & Init)
```

AST с фрагментами · строки 93–106

```
94 Инициализирует — : Super(Init)
96 Объявляет — using namespace UE::MovieScene;
98 Если (HasAnyFlags(RF_Transactional) && GDeferredSignedObjectChangeHandler.IsValid() #if WITH_EDITOR && GIsTransacting #endif )
104   Вызывает GDeferredSignedObjectChangeHandler.Pin()->DeferMarkAsChanged(this)
```

<a id="sym-1469847"></a>

## UMovieSceneSignedObject::GetDeferredHandler

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 108 · function

```
TWeakPtr<UE::MovieScene::IDeferredSignedObjectChangeHandler> UMovieSceneSignedObject::GetDeferredHandler()
```

AST · строки 108–111

```
110 Возвращает UE::MovieScene::GDeferredSignedObjectChangeHandler
```

<a id="sym-1469848"></a>

## UMovieSceneSignedObject::SetDeferredHandler

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 113 · function

```
void UMovieSceneSignedObject::SetDeferredHandler(TWeakPtr<UE::MovieScene::IDeferredSignedObjectChangeHandler> && InHandler)
```

AST · строки 113–116

```
115 Записывает в UE::MovieScene::GDeferredSignedObjectChangeHandler значение MoveTemp(InHandler)
```

<a id="sym-1469849"></a>

## UMovieSceneSignedObject::AddFlushSignal

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 118 · function

```
void UMovieSceneSignedObject::AddFlushSignal(TWeakPtr<UE::MovieScene::IDeferredSignedObjectFlushSignal> Signal)
```

Передаёт управление UE::MovieScene::GDeferredSignedObjectFlushSignals.Add с аргументами Signal. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает UE::MovieScene::GDeferredSignedObjectFlushSignals.Add(Signal)
```

<a id="sym-1469850"></a>

## UMovieSceneSignedObject::ResetImplicitScopedModifyDefer

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 123 · function

```
void UMovieSceneSignedObject::ResetImplicitScopedModifyDefer()
```

AST · строки 123–130

```
125 Объявляет — using namespace UE::MovieScene;
126 Если (GDeferredSignedObjectChangeHandler.IsValid())
128   Вызывает GDeferredSignedObjectChangeHandler.Pin()->ResetImplicitScopedModifyDefer()
```

<a id="sym-1469851"></a>

## UMovieSceneSignedObject::PostInitProperties

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 132 · function

```
void UMovieSceneSignedObject::PostInitProperties()
```

AST · строки 132–142

```
134 Вызывает Super::PostInitProperties()
138 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject | RF_NeedLoad | RF_LoadCompleted) && Signature == GetDefault<UMovieSceneSignedObject>()->Signature)
140   Записывает в Signature значение FGuid::NewGuid()
```

<a id="sym-1469852"></a>

## UMovieSceneSignedObject::PostLoad

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 144 · function

```
void UMovieSceneSignedObject::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Super::PostLoad()
```

<a id="sym-1469853"></a>

## UMovieSceneSignedObject::MarkAsChanged

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 149 · function

```
void UMovieSceneSignedObject::MarkAsChanged()
```

AST · строки 149–218

```
151 Объявляет — using namespace UE::MovieScene;
153 Объявляет — const bool bGlobalCookSuppression = (GMovieSceneSuppressSignatureChangeInCook && IsRunningCookCommandlet());
155 Если (GScopedSignedObjectWarnModifyCompiledData > 0 || bGlobalCookSuppression)
165   Объявляет — UMovieSceneSequence* OuterSequence = GetTypedOuter<UMovieSceneSequence>();
166   Если (OuterSequence)
168     Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = UMovieSceneCompiledDataManager::GetPrecompiledData();
169     Вызывает check(CompiledDataManager)
170     Объявляет — const bool bCanMarkAsChanged = CompiledDataManager->CanMarkSignedObjectAsChangedDuringCook(OuterSequence);
171     Вызывает ensureAlwaysMsgf(bCanMarkAsChanged, TEXT("This object's signature was locked after its sequence was compiled, " "but someone attempted to mark it, or one of its inner objects, as changed! " "Current object: %s ; Current sequence: %s"), *GetPathName(), *OuterSequence->GetPathName())
180 Если (GScopedSignedObjectSuppressCount > 0 || bGlobalCookSuppression)
182   Завершает вызов без значения
188 Записывает в Signature значение FGuid::NewGuid()
191 Объявляет — UObject* Outer = GetOuter();
192 Цикл с условием — while (Outer)
194   Объявляет — UMovieSceneSignedObject* TypedOuter = Cast<UMovieSceneSignedObject>(Outer);
195   Если (TypedOuter)
197     Записывает в TypedOuter->Signature значение FGuid::NewGuid()
199   Записывает в Outer значение Outer->GetOuter()
204 Если (GScopedSignedObjectDeferCount == 0 && GDeferredSignedObjectChangeHandler.IsValid())
206   Вызывает GDeferredSignedObjectChangeHandler.Pin()->CreateImplicitScopedModifyDefer()
209 Если (GScopedSignedObjectDeferCount == 0 || !GDeferredSignedObjectChangeHandler.IsValid())
211   Вызывает BroadcastChanged()
212   Вызывает SignalScopedSignedObjectModifyFlush()
214 Иначе
216   Вызывает GDeferredSignedObjectChangeHandler.Pin()->DeferMarkAsChanged(this)
```

<a id="sym-1469854"></a>

## UMovieSceneSignedObject::BroadcastChanged

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 220 · function

```
void UMovieSceneSignedObject::BroadcastChanged()
```

AST · строки 220–238

```
222 Объявляет — using namespace UE::MovieScene;
224 Вызывает EventHandlers.Trigger(&ISignedObjectEventHandler::OnModifiedDirectly, this)
225 Вызывает OnSignatureChangedEvent.Broadcast()
227 Объявляет — UObject* Outer = GetOuter();
228 Цикл с условием — while (Outer)
230   Объявляет — UMovieSceneSignedObject* TypedOuter = Cast<UMovieSceneSignedObject>(Outer);
231   Если (TypedOuter)
233     Вызывает TypedOuter->EventHandlers.Trigger(&ISignedObjectEventHandler::OnModifiedIndirectly, this)
234     Вызывает TypedOuter->OnSignatureChangedEvent.Broadcast()
236   Записывает в Outer значение Outer->GetOuter()
```

<a id="sym-1469855"></a>

## UMovieSceneSignedObject::Modify

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 241 · function

```
bool UMovieSceneSignedObject::Modify(bool bAlwaysMarkDirty)
```

AST · строки 241–251

```
243 Объявляет — using namespace UE::MovieScene;
245 Объявляет — bool bModified = Super::Modify(bAlwaysMarkDirty);
246 Если ( bAlwaysMarkDirty )
248   Вызывает MarkAsChanged()
250 Возвращает bModified
```

<a id="sym-1469856"></a>

## UMovieSceneSignedObject::PostEditChangeProperty

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 253 · function

```
void UMovieSceneSignedObject::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 253–257

```
255 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
256 Вызывает MarkAsChanged()
```

<a id="sym-1469857"></a>

## UMovieSceneSignedObject::PostEditUndo

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 259 · function

```
void UMovieSceneSignedObject::PostEditUndo()
```

AST · строки 259–267

```
261 Объявляет — using namespace UE::MovieScene;
263 Вызывает Super::PostEditUndo()
264 Вызывает MarkAsChanged()
266 Вызывает EventHandlers.Trigger(&ISignedObjectEventHandler::OnPostUndo)
```

<a id="sym-1469858"></a>

## UMovieSceneSignedObject::PostEditUndo

Source/Runtime/MovieScene/Private/MovieSceneSignedObject.cpp, строка 269 · function

```
void UMovieSceneSignedObject::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

AST · строки 269–277

```
271 Объявляет — using namespace UE::MovieScene;
273 Вызывает Super::PostEditUndo(TransactionAnnotation)
274 Вызывает MarkAsChanged()
276 Вызывает EventHandlers.Trigger(&ISignedObjectEventHandler::OnPostUndo)
```

<a id="sym-1469859"></a>

## UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 11 · prototype

```
UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY(FMovieSceneSpawnRegister)
```

[Одноимённые определения макроса](macros.md#macro-1933)

<a id="sym-1469860"></a>

## FMovieSceneSpawnRegister::FMovieSceneSpawnRegister

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 14 · prototype

```
FMovieSceneSpawnRegister::FMovieSceneSpawnRegister(const FMovieSceneSpawnRegister &)
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1469861"></a>

## FMovieSceneSpawnRegister::~FMovieSceneSpawnRegister

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 15 · prototype

```
FMovieSceneSpawnRegister::~FMovieSceneSpawnRegister()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1469862"></a>

## FMovieSceneSpawnRegister::FindSpawnedObject

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 17 · function

```
TWeakObjectPtr<> FMovieSceneSpawnRegister::FindSpawnedObject(const FGuid & BindingId,FMovieSceneSequenceIDRef TemplateID,int BindingIndex) const
```

AST · строки 17–23

```
19 Объявляет — FMovieSceneSpawnRegisterKey Key(TemplateID, BindingId, BindingIndex);
21 Объявляет — const FSpawnedObject* Existing = Register.Find(Key);
22 Возвращает Existing ? Existing->Object : TWeakObjectPtr<>()
```

<a id="sym-1469863"></a>

## FMovieSceneSpawnRegister::SpawnObject

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 25 · function

```
UObject * FMovieSceneSpawnRegister::SpawnObject(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int BindingIndex)
```

AST · строки 25–96

```
27 Объявляет — TWeakObjectPtr<> WeakObjectInstance = FindSpawnedObject(BindingId, TemplateID, BindingIndex);
28 Объявляет — UObject* ObjectInstance = WeakObjectInstance.Get();
30 Если (ObjectInstance)
32   Возвращает ObjectInstance
37 Объявляет — UObject* SpawnedActor = nullptr;
38 Объявляет — ESpawnOwnership SpawnOwnership = ESpawnOwnership::InnerSequence;
40 Объявляет — UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(TemplateID);
41 Если (!ensure(Sequence))
43   Возвращает nullptr
47 Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene.FindSpawnable(BindingId);
48 Если (Spawnable)
50   Если (WeakObjectInstance.IsStale() && !Spawnable->bContinuouslyRespawn)
52     Возвращает nullptr
55   Записывает в SpawnOwnership значение Spawnable->GetSpawnOwnership()
58   Записывает в SpawnedActor значение SpawnObject(*Spawnable, TemplateID, SharedPlaybackState)
60 Иначе
60   Если (UMovieSceneSequence* MovieSceneSequence = MovieScene.GetTypedOuter<UMovieSceneSequence>())
62     Если (FMovieSceneBindingReferences* BindingReferences = MovieSceneSequence->GetBindingReferences())
64       Если (UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(BindingId, BindingIndex))
66         Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(SharedPlaybackState))
68           Если (WeakObjectInstance.IsStale() && !SpawnableBinding->bContinuouslyRespawn)
70             Возвращает nullptr
73           Записывает в SpawnOwnership значение SpawnableBinding->SpawnOwnership
76           Записывает в SpawnedActor значение SpawnableBinding->SpawnObject(BindingId, BindingIndex, MovieScene, TemplateID, SharedPlaybackState)
82 Если (SpawnedActor)
84   Вызывает FMovieSceneSpawnableAnnotation::Add(SpawnedActor, BindingId, TemplateID, Sequence)
86   Объявляет — FMovieSceneSpawnRegisterKey Key(TemplateID, BindingId, BindingIndex);
87   Вызывает Register.Add(Key, FSpawnedObject(BindingId, *SpawnedActor, SpawnOwnership))
89   Если (FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
91     Вызывает State->Invalidate(BindingId, TemplateID)
95 Возвращает SpawnedActor
```

<a id="sym-1469864"></a>

## FMovieSceneSpawnRegister::PreDestroyObject

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 98 · function

```
void FMovieSceneSpawnRegister::PreDestroyObject(UObject & Object,const FGuid & BindingId,FMovieSceneSequenceIDRef TemplateID)
```

Передаёт управление PreDestroyObject с аргументами Object, BindingId, 0, TemplateID. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает PreDestroyObject(Object, BindingId, 0, TemplateID)
```

<a id="sym-1469865"></a>

## FMovieSceneSpawnRegister::DestroySpawnedObject

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 103 · function

```
bool FMovieSceneSpawnRegister::DestroySpawnedObject(const FGuid & BindingId,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int BindingIndex)
```

AST · строки 103–150

```
105 Объявляет — TGuardValue<bool> CleaningUp(bCleaningUp, true);
107 Объявляет — FMovieSceneSpawnRegisterKey Key(TemplateID, BindingId, BindingIndex);
109 Объявляет — FSpawnedObject* Existing = Register.Find(Key);
110 Объявляет — UObject* SpawnedObject = Existing ? Existing->Object.Get() : nullptr;
111 Если (SpawnedObject)
113   Вызывает PreDestroyObject(*SpawnedObject, BindingId, BindingIndex, TemplateID)
115   Объявляет — bool bCustomBinding = false;
117   Если (FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
119     Если (UMovieSceneSequence* MovieSceneSequence = State->FindSequence(TemplateID))
121       Если (FMovieSceneBindingReferences* BindingReferences = MovieSceneSequence->GetBindingReferences())
123         Если (UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(BindingId, BindingIndex))
125           Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(SharedPlaybackState))
127             Записывает в bCustomBinding значение true
128             Вызывает SpawnableBinding->PreDestroyObject(SpawnedObject, BindingId, BindingIndex, TemplateID)
129             Вызывает DestroySpawnedObject(*SpawnedObject, SpawnableBinding)
136   Если (!bCustomBinding)
138     Вызывает DestroySpawnedObject(*SpawnedObject, nullptr)
142 Вызывает Register.Remove(Key)
144 Если (FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
146   Вызывает State->Invalidate(BindingId, TemplateID)
149 Возвращает SpawnedObject != nullptr
```

<a id="sym-1469866"></a>

## FMovieSceneSpawnRegister::DestroyObjectsByPredicate

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 152 · function

```
void FMovieSceneSpawnRegister::DestroyObjectsByPredicate(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const TFunctionRef<bool (const FGuid &,ESpawnOwnership,FMovieSceneSequenceIDRef)> & Predicate)
```

AST · строки 152–157

```
154 Вызывает DestroyObjectsByPredicate(SharedPlaybackState, [&Predicate](const FGuid& Guid, ESpawnOwnership SpawnOwnership, FMovieSceneSequenceIDRef SequenceID, int32 BindingIndex) { return Predicate(Guid, SpawnOwnership, SequenceID); })
```

<a id="sym-1469867"></a>

## FMovieSceneSpawnRegister::DestroyObjectsByPredicate::__anon31a42a6c0102

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 154 · function

```
FMovieSceneSpawnRegister::DestroyObjectsByPredicate::__anon31a42a6c0102(const FGuid& Guid, ESpawnOwnership SpawnOwnership, FMovieSceneSequenceIDRef SequenceID, int32 BindingIndex)
```

Лямбда AST · строки 154–156

```
154 Захват лямбды — [&Predicate]
155 Возвращает Predicate(Guid, SpawnOwnership, SequenceID)
```

<a id="sym-1469868"></a>

## FMovieSceneSpawnRegister::DestroyObjectsByPredicate

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 159 · function

```
void FMovieSceneSpawnRegister::DestroyObjectsByPredicate(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const TFunctionRef<bool (const FGuid &,ESpawnOwnership,FMovieSceneSequenceIDRef,int32)> & Predicate)
```

AST · строки 159–200

```
161 Цикл — for (auto It = Register.CreateIterator(); It; ++It)
163   Если (Predicate(It.Value().Guid, It.Value().Ownership, It.Key().TemplateID, It.Key().BindingIndex))
165     Объявляет — UObject* SpawnedObject = It.Value().Object.Get();
166     Если (SpawnedObject)
168       Объявляет — bool bCustomBinding = false;
170       Если (FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
172         Если (UMovieSceneSequence* MovieSceneSequence = State->FindSequence(It.Key().TemplateID))
174           Если (FMovieSceneBindingReferences* BindingReferences = MovieSceneSequence->GetBindingReferences())
176             Если (UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(It.Key().BindingId, It.Key().BindingIndex))
178               Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(SharedPlaybackState))
180                 Записывает в bCustomBinding значение true
181                 Вызывает SpawnableBinding->PreDestroyObject(SpawnedObject, It.Key().BindingId, It.Key().BindingIndex, It.Key().TemplateID)
182                 Вызывает PreDestroyObject(*SpawnedObject, It.Key().BindingId, 0, It.Key().TemplateID)
183                 Вызывает DestroySpawnedObject(*SpawnedObject, SpawnableBinding)
190       Если (!bCustomBinding)
192         Вызывает PreDestroyObject(*SpawnedObject, It.Key().BindingId, 0, It.Key().TemplateID)
193         Вызывает DestroySpawnedObject(*SpawnedObject, nullptr)
197     Вызывает It.RemoveCurrent()
```

<a id="sym-1469869"></a>

## FMovieSceneSpawnRegister::ForgetExternallyOwnedSpawnedObjects

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 202 · function

```
void FMovieSceneSpawnRegister::ForgetExternallyOwnedSpawnedObjects(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 202–216

```
204 Объявляет — FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>();
205 Цикл — for (auto It = Register.CreateIterator(); It; ++It)
207   Если (It.Value().Ownership == ESpawnOwnership::External)
209     Если (State)
211       Вызывает State->Invalidate(It.Key().BindingId, It.Key().TemplateID)
213     Вызывает It.RemoveCurrent()
```

<a id="sym-1469870"></a>

## FMovieSceneSpawnRegister::CleanUp

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 218 · function

```
void FMovieSceneSpawnRegister::CleanUp(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 218–225

```
220 Объявляет — TGuardValue<bool> CleaningUp(bCleaningUp, true);
222 Вызывает DestroyObjectsByPredicate(SharedPlaybackState, [&](const FGuid&, ESpawnOwnership, FMovieSceneSequenceIDRef){ return true; })
```

<a id="sym-1469871"></a>

## FMovieSceneSpawnRegister::CleanUp::__anon31a42a6c0202

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 222 · function

```
FMovieSceneSpawnRegister::CleanUp::__anon31a42a6c0202(const FGuid&, ESpawnOwnership, FMovieSceneSequenceIDRef)
```

Лямбда AST · строки 222–224

```
222 Захват лямбды — [&]
223 Возвращает true
```

<a id="sym-1469872"></a>

## FMovieSceneSpawnRegister::CleanUpSequence

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 227 · function

```
void FMovieSceneSpawnRegister::CleanUpSequence(FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 227–232

```
229 Вызывает DestroyObjectsByPredicate(SharedPlaybackState, [&](const FGuid&, ESpawnOwnership, FMovieSceneSequenceIDRef ThisTemplateID){ return ThisTemplateID == TemplateID; })
```

<a id="sym-1469873"></a>

## FMovieSceneSpawnRegister::CleanUpSequence::__anon31a42a6c0302

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 229 · function

```
FMovieSceneSpawnRegister::CleanUpSequence::__anon31a42a6c0302(const FGuid&, ESpawnOwnership, FMovieSceneSequenceIDRef ThisTemplateID)
```

Лямбда AST · строки 229–231

```
229 Захват лямбды — [&]
230 Возвращает ThisTemplateID == TemplateID
```

<a id="sym-1469874"></a>

## FMovieSceneSpawnRegister::OnSequenceExpired

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 234 · function

```
void FMovieSceneSpawnRegister::OnSequenceExpired(FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 234–239

```
236 Вызывает DestroyObjectsByPredicate(SharedPlaybackState, [&](const FGuid& ObjectId, ESpawnOwnership Ownership, FMovieSceneSequenceIDRef ThisTemplateID){ return (Ownership == ESpawnOwnership::InnerSequence) && (TemplateID == ThisTemplateID); })
```

<a id="sym-1469875"></a>

## FMovieSceneSpawnRegister::OnSequenceExpired::__anon31a42a6c0402

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 236 · function

```
FMovieSceneSpawnRegister::OnSequenceExpired::__anon31a42a6c0402(const FGuid& ObjectId, ESpawnOwnership Ownership, FMovieSceneSequenceIDRef ThisTemplateID)
```

Лямбда AST · строки 236–238

```
236 Захват лямбды — [&]
237 Возвращает (Ownership == ESpawnOwnership::InnerSequence) && (TemplateID == ThisTemplateID)
```

<a id="sym-1469876"></a>

## FMovieSceneSpawnRegister::SpawnObject

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 243 · function

```
UObject * FMovieSceneSpawnRegister::SpawnObject(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef Template,IMovieScenePlayer & Player)
```

AST · строки 243–246

```
245 Возвращает SpawnObject(BindingId, MovieScene, Template, Player.GetSharedPlaybackState())
```

<a id="sym-1469877"></a>

## FMovieSceneSpawnRegister::DestroySpawnedObject

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 248 · function

```
bool FMovieSceneSpawnRegister::DestroySpawnedObject(const FGuid & BindingId,FMovieSceneSequenceIDRef TemplateID,IMovieScenePlayer & Player)
```

AST · строки 248–251

```
250 Возвращает DestroySpawnedObject(BindingId, TemplateID, Player.GetSharedPlaybackState())
```

<a id="sym-1469878"></a>

## FMovieSceneSpawnRegister::DestroyObjectsByPredicate

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 253 · function

```
void FMovieSceneSpawnRegister::DestroyObjectsByPredicate(IMovieScenePlayer & Player,const TFunctionRef<bool (const FGuid &,ESpawnOwnership,FMovieSceneSequenceIDRef)> & Predicate)
```

AST · строки 253–256

```
255 Вызывает DestroyObjectsByPredicate(Player.GetSharedPlaybackState(), Predicate)
```

<a id="sym-1469879"></a>

## FMovieSceneSpawnRegister::ForgetExternallyOwnedSpawnedObjects

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 258 · function

```
void FMovieSceneSpawnRegister::ForgetExternallyOwnedSpawnedObjects(FMovieSceneEvaluationState & State,IMovieScenePlayer & Player)
```

AST · строки 258–261

```
260 Вызывает ForgetExternallyOwnedSpawnedObjects(Player.GetSharedPlaybackState())
```

<a id="sym-1469880"></a>

## FMovieSceneSpawnRegister::CleanUp

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 263 · function

```
void FMovieSceneSpawnRegister::CleanUp(IMovieScenePlayer & Player)
```

AST · строки 263–266

```
265 Вызывает CleanUp(Player.GetSharedPlaybackState())
```

<a id="sym-1469881"></a>

## FMovieSceneSpawnRegister::CleanUpSequence

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 268 · function

```
void FMovieSceneSpawnRegister::CleanUpSequence(FMovieSceneSequenceIDRef TemplateID,IMovieScenePlayer & Player)
```

AST · строки 268–271

```
270 Вызывает CleanUpSequence(TemplateID, Player.GetSharedPlaybackState())
```

<a id="sym-1469882"></a>

## FMovieSceneSpawnRegister::OnSequenceExpired

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 273 · function

```
void FMovieSceneSpawnRegister::OnSequenceExpired(FMovieSceneSequenceIDRef TemplateID,IMovieScenePlayer & Player)
```

AST · строки 273–276

```
275 Вызывает OnSequenceExpired(TemplateID, Player.GetSharedPlaybackState())
```

<a id="sym-1469883"></a>

## FMovieSceneSpawnRegister::SaveDefaultSpawnableState

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 280 · function

```
void FMovieSceneSpawnRegister::SaveDefaultSpawnableState(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,IMovieScenePlayer & Player)
```

AST · строки 280–283

```
282 Вызывает SaveDefaultSpawnableState(Spawnable.GetGuid(), TemplateID, Player.GetSharedPlaybackState())
```

<a id="sym-1469884"></a>

## FMovieSceneSpawnRegister::SaveDefaultSpawnableState

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 285 · function

```
void FMovieSceneSpawnRegister::SaveDefaultSpawnableState(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 285–288

```
287 Вызывает SaveDefaultSpawnableState(Spawnable.GetGuid(), TemplateID, SharedPlaybackState)
```

<a id="sym-1469885"></a>

## FMovieSceneSpawnRegister::HandleConvertPossessableToSpawnable

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 290 · function

```
void FMovieSceneSpawnRegister::HandleConvertPossessableToSpawnable(UObject * OldObject,IMovieScenePlayer & Player,TOptional<FTransformData> & OutTransformData)
```

AST · строки 290–293

```
292 Вызывает HandleConvertPossessableToSpawnable(OldObject, Player.GetSharedPlaybackState(), OutTransformData)
```

<a id="sym-1469886"></a>

## FMovieSceneSpawnRegister::SpawnObject

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 295 · function

```
UObject * FMovieSceneSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 295–298

```
297 Возвращает SpawnObject(Spawnable.GetGuid(), *SharedPlaybackState->GetSequence(TemplateID)->GetMovieScene(), TemplateID, SharedPlaybackState)
```

<a id="sym-1469887"></a>

## FMovieSceneSpawnRegister::SpawnObject

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 300 · function

```
UObject * FMovieSceneSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,IMovieScenePlayer & Player)
```

AST · строки 300–303

```
302 Возвращает SpawnObject(Spawnable, TemplateID, Player.GetSharedPlaybackState())
```

<a id="sym-1469888"></a>

## FMovieSceneSpawnRegister::CanConvertToPossessable

Source/Runtime/MovieScene/Private/MovieSceneSpawnRegister.cpp, строка 305 · function

```
bool FMovieSceneSpawnRegister::CanConvertToPossessable(const FGuid & Guid,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex) const
```

AST · строки 305–325

```
307 Если (UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(TemplateID))
309   Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
311     Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(Guid))
313       Возвращает true
315     Иначе
315       Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
317         Если (const UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(Guid, BindingIndex))
319           Возвращает CustomBinding->CanConvertToPossessable(Guid, TemplateID, SharedPlaybackState)
324 Возвращает false
```

<a id="sym-1469889"></a>

## FIsSpawnable::FIsSpawnable

Source/Runtime/MovieScene/Private/MovieSceneSpawnable.cpp, строка 17 · function

```
FIsSpawnable::FIsSpawnable()
```

AST · строки 17–17

```
17 Инициализирует — : bIsSpawnable(false)
17 Пустое тело функции.
```

<a id="sym-1469890"></a>

## FIsSpawnable::FIsSpawnable

Source/Runtime/MovieScene/Private/MovieSceneSpawnable.cpp, строка 18 · function

```
FIsSpawnable::FIsSpawnable(bool bInIsSpawnable)
```

AST · строки 18–18

```
18 Инициализирует — : bIsSpawnable(bInIsSpawnable)
18 Пустое тело функции.
```

<a id="sym-1469891"></a>

## FIsSpawnable::IsDefault

Source/Runtime/MovieScene/Private/MovieSceneSpawnable.cpp, строка 20 · function

```
bool FIsSpawnable::IsDefault() const
```

Возвращает результат применения оператора ! к bIsSpawnable.

AST · строки 20–20

```
20 Возвращает !bIsSpawnable
```

<a id="sym-1469892"></a>

## FMovieSceneSpawnable::IsSpawnableTemplate

Source/Runtime/MovieScene/Private/MovieSceneSpawnable.cpp, строка 27 · function

```
bool FMovieSceneSpawnable::IsSpawnableTemplate(const UObject & InObject)
```

AST · строки 27–30

```
29 Возвращает !SpawnablesAnnotation.GetAnnotation(&InObject).IsDefault()
```

<a id="sym-1469893"></a>

## FMovieSceneSpawnable::MarkSpawnableTemplate

Source/Runtime/MovieScene/Private/MovieSceneSpawnable.cpp, строка 32 · function

```
void FMovieSceneSpawnable::MarkSpawnableTemplate(const UObject & InObject)
```

AST · строки 32–35

```
34 Вызывает SpawnablesAnnotation.AddAnnotation(&InObject, FIsSpawnable(true))
```

<a id="sym-1469894"></a>

## FMovieSceneSpawnable::CopyObjectTemplate

Source/Runtime/MovieScene/Private/MovieSceneSpawnable.cpp, строка 37 · function

```
void FMovieSceneSpawnable::CopyObjectTemplate(UObject & InSourceObject,UMovieSceneSequence & MovieSceneSequence)
```

AST · строки 37–54

```
39 Объявляет — const FName ObjectName = ObjectTemplate ? ObjectTemplate->GetFName() : InSourceObject.GetFName();
41 Если (ObjectTemplate)
43   Вызывает ObjectTemplate->Rename(*MakeUniqueObjectName(MovieSceneSequence.GetMovieScene(), ObjectTemplate->GetClass(), "ExpiredSpawnable").ToString())
44   Вызывает ObjectTemplate->MarkAsGarbage()
45   Записывает в ObjectTemplate значение nullptr
48 Записывает в ObjectTemplate значение MovieSceneSequence.MakeSpawnableTemplateFromInstance(InSourceObject, ObjectName)
50 Вызывает check(ObjectTemplate)
52 Вызывает MarkSpawnableTemplate(*ObjectTemplate)
53 Вызывает MovieSceneSequence.MarkPackageDirty()
```

<a id="sym-1469895"></a>

## FMovieSceneSpawnable::GetNetAddressableName

Source/Runtime/MovieScene/Private/MovieSceneSpawnable.cpp, строка 56 · function

```
FName FMovieSceneSpawnable::GetNetAddressableName(IMovieScenePlayer & Player,FMovieSceneSequenceID SequenceID) const
```

AST · строки 56–59

```
58 Возвращает GetNetAddressableName(Player.GetSharedPlaybackState(), SequenceID)
```

<a id="sym-1469896"></a>

## FMovieSceneSpawnable::GetNetAddressableName

Source/Runtime/MovieScene/Private/MovieSceneSpawnable.cpp, строка 61 · function

```
FName FMovieSceneSpawnable::GetNetAddressableName(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID) const
```

AST · строки 61–106

```
63 Объявляет — UObject* AddressingContext = nullptr;
65 Если (IMovieScenePlayer* Player = UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState))
67   Записывает в AddressingContext значение Player->AsUObject()
69 Если (!AddressingContext)
71   Если (UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext())
73     Записывает в AddressingContext значение PlaybackContext
77 Если (!AddressingContext)
79   Возвращает NAME_None
82 Объявляет — TStringBuilder<128> AddressableName;
85 Вызывает AddressableName.Append(*Name, Name.Len())
88 Вызывает AddressableName.Appendf(TEXT("_0x%08X"), SequenceID.GetInternalValue())
91 Вызывает AddressableName.Appendf(TEXT("_%08X%08X%08X%08X"), Guid.A, Guid.B, Guid.C, Guid.D)
94 Если (AActor* OuterActor = AddressingContext->GetTypedOuter<AActor>())
96   Вызывает AddressableName.AppendChar(TEXT('_'))
97   Вызывает OuterActor->GetFName().AppendString(AddressableName)
99 Иначе
101   Вызывает AddressableName.AppendChar(TEXT('_'))
102   Вызывает AddressingContext->GetFName().AppendString(AddressableName)
105 Возвращает FName(AddressableName.Len(), AddressableName.GetData())
```

<a id="sym-1469897"></a>

## FMovieSceneSpawnable::AutoSetNetAddressableName

Source/Runtime/MovieScene/Private/MovieSceneSpawnable.cpp, строка 108 · function

```
void FMovieSceneSpawnable::AutoSetNetAddressableName()
```

AST · строки 108–117

```
110 Записывает в bNetAddressableName значение false
112 Объявляет — AActor* Actor = Cast<AActor>(ObjectTemplate);
113 Если (Actor && Actor->FindComponentByClass<UStaticMeshComponent>() != nullptr)
115   Записывает в bNetAddressableName значение true
```

<a id="sym-1469898"></a>

## FMovieSceneSpawnableAnnotation::Add

Source/Runtime/MovieScene/Private/MovieSceneSpawnableAnnotation.cpp, строка 8 · function

```
void FMovieSceneSpawnableAnnotation::Add(UObject * SpawnedObject,const FGuid & ObjectBindingID,FMovieSceneSequenceID SequenceID,UMovieSceneSequence * InOriginatingSequence)
```

AST · строки 8–19

```
10 Если (SpawnedObject)
12   Объявляет — FMovieSceneSpawnableAnnotation Annotation;
13   Записывает в Annotation.ObjectBindingID значение ObjectBindingID
14   Записывает в Annotation.SequenceID значение SequenceID
15   Записывает в Annotation.OriginatingSequence значение InOriginatingSequence
17   Вызывает SpawnedObjectAnnotation.AddAnnotation(SpawnedObject, MoveTemp(Annotation))
```

<a id="sym-1469899"></a>

## FMovieSceneSpawnableAnnotation::Find

Source/Runtime/MovieScene/Private/MovieSceneSpawnableAnnotation.cpp, строка 21 · function

```
TOptional<FMovieSceneSpawnableAnnotation> FMovieSceneSpawnableAnnotation::Find(UObject * SpawnedObject)
```

AST · строки 21–32

```
23 Объявляет — const FMovieSceneSpawnableAnnotation& Annotation = SpawnedObjectAnnotation.GetAnnotation(SpawnedObject);
25 Объявляет — TOptional<FMovieSceneSpawnableAnnotation> ReturnValue;
26 Если (!Annotation.IsDefault())
28   Записывает в ReturnValue значение Annotation
31 Возвращает ReturnValue
```

<a id="sym-1469900"></a>

## FMovieSceneInterrogationData::Finalize

Source/Runtime/MovieScene/Private/MovieSceneTemplateInterrogation.cpp, строка 6 · function

```
void FMovieSceneInterrogationData::Finalize(const FMovieSceneContext & Context,UObject * BindingOverride)
```

AST · строки 6–12

```
8 Если (Accumulator.IsValid())
10   Вызывает Accumulator->Interrogate(Context, *this, BindingOverride)
```

<a id="sym-1469901"></a>

## FMovieSceneInterrogationData::GetAccumulator

Source/Runtime/MovieScene/Private/MovieSceneTemplateInterrogation.cpp, строка 14 · function

```
FMovieSceneBlendingAccumulator & FMovieSceneInterrogationData::GetAccumulator()
```

Границы Ctags · строки 14–22

```
16 Если (!Accumulator.IsValid())
18   Записывает в Accumulator значение MakeShared<FMovieSceneBlendingAccumulator>()
21 Возвращает *Accumulator
```

<a id="sym-1469902"></a>

## FMovieSceneInterrogationKey::GetTransformInterrogationKey

Source/Runtime/MovieScene/Private/MovieSceneTemplateInterrogation.cpp, строка 24 · function

```
FMovieSceneInterrogationKey FMovieSceneInterrogationKey::GetTransformInterrogationKey()
```

AST · строки 24–28

```
26 Объявляет — static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
27 Возвращает TypeID
```

<a id="sym-1469903"></a>

## FMovieSceneTimeController::Tick

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 28 · function

```
void FMovieSceneTimeController::Tick(float DeltaSeconds,float InPlayRate)
```

Передаёт управление OnTick с аргументами DeltaSeconds, InPlayRate. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает OnTick(DeltaSeconds, InPlayRate)
```

<a id="sym-1469904"></a>

## FMovieSceneTimeController::Reset

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 33 · function

```
void FMovieSceneTimeController::Reset(const FQualifiedFrameTime & InStartTime)
```

AST · строки 33–40

```
35 Если (PlaybackStartTime.IsSet())
37   Вызывает StopPlaying(InStartTime)
38   Вызывает StartPlaying(InStartTime)
```

<a id="sym-1469905"></a>

## FMovieSceneTimeController::PlayerStatusChanged

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 42 · function

```
void FMovieSceneTimeController::PlayerStatusChanged(EMovieScenePlayerStatus::Type InStatus,const FQualifiedFrameTime & InCurrentTime)
```

AST · строки 42–53

```
44 Если (PlaybackStartTime.IsSet() && InStatus != EMovieScenePlayerStatus::Playing)
46   Вызывает StopPlaying(InCurrentTime)
49 Если (!PlaybackStartTime.IsSet() && InStatus == EMovieScenePlayerStatus::Playing)
51   Вызывает StartPlaying(InCurrentTime)
```

<a id="sym-1469906"></a>

## FMovieSceneTimeController::PrepareToPlay

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 55 · function

```
void FMovieSceneTimeController::PrepareToPlay(const FQualifiedFrameTime & InStartTime)
```

AST · строки 55–60

```
57 Вызывает UE_LOGF(LogMovieScene, VeryVerbose, "TimeController PrepareToPlay: Sequence started preparing: frame %d, subframe %f. Frame rate: %f fps.", InStartTime.Time.FrameNumber.Value, InStartTime.Time.GetSubFrame(), InStartTime.Rate.AsDecimal())
59 Вызывает OnPrepareToPlay(InStartTime)
```

<a id="sym-1469907"></a>

## FMovieSceneTimeController::IsReadyToPlay

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 62 · function

```
bool FMovieSceneTimeController::IsReadyToPlay()
```

Возвращает результат OnIsReadyToPlay без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает OnIsReadyToPlay()
```

<a id="sym-1469908"></a>

## FMovieSceneTimeController::StartPlaying

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 67 · function

```
void FMovieSceneTimeController::StartPlaying(const FQualifiedFrameTime & InStartTime)
```

AST · строки 67–73

```
69 Вызывает UE_LOGF(LogMovieScene, VeryVerbose, "TimeController Start: Sequence started: frame %d, subframe %f. Frame rate: %f fps.", InStartTime.Time.FrameNumber.Value, InStartTime.Time.GetSubFrame(), InStartTime.Rate.AsDecimal())
71 Записывает в PlaybackStartTime значение InStartTime
72 Вызывает OnStartPlaying(InStartTime)
```

<a id="sym-1469909"></a>

## FMovieSceneTimeController::StopPlaying

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 75 · function

```
void FMovieSceneTimeController::StopPlaying(const FQualifiedFrameTime & InStopTime)
```

AST · строки 75–81

```
77 Вызывает UE_LOGF(LogMovieScene, VeryVerbose, "TimeController Start: Sequence stopped.")
79 Вызывает OnStopPlaying(InStopTime)
80 Вызывает PlaybackStartTime.Reset()
```

<a id="sym-1469910"></a>

## FMovieSceneTimeController::RequestCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 83 · function

```
FFrameTime FMovieSceneTimeController::RequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate,FFrameRate InDisplayRate)
```

AST · строки 83–87

```
85 Записывает в DisplayRate значение InDisplayRate
86 Возвращает OnRequestCurrentTime(InCurrentTime, InPlayRate)
```

<a id="sym-1469911"></a>

## FMovieSceneTimeController_ExternalClock::OnStartPlaying

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 89 · function

```
void FMovieSceneTimeController_ExternalClock::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

AST · строки 89–92

```
91 Записывает в ClockStartTime значение ClockLastUpdateTime = GetCurrentTime()
```

<a id="sym-1469912"></a>

## FMovieSceneTimeController_ExternalClock::OnStopPlaying

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 94 · function

```
void FMovieSceneTimeController_ExternalClock::OnStopPlaying(const FQualifiedFrameTime & InStopTime)
```

AST · строки 94–99

```
96 Вызывает ClockLastUpdateTime.Reset()
97 Вызывает ClockStartTime.Reset()
98 Записывает в AccumulatedDilation значение 0.0
```

<a id="sym-1469913"></a>

## FMovieSceneTimeController_ExternalClock::OnRequestCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 101 · function

```
FFrameTime FMovieSceneTimeController_ExternalClock::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

AST · строки 101–143

```
103 Объявляет — TOptional<FQualifiedFrameTime> StartTimeIfPlaying = GetPlaybackStartTime();
104 Если (!StartTimeIfPlaying.IsSet())
106   Возвращает InCurrentTime.Time
109 Объявляет — double StartedTime = ClockStartTime.GetValue();
110 Объявляет — double CurrentTime = GetCurrentTime();
112 Объявляет — double UndilatedDeltaTime = (CurrentTime - StartedTime);
114 Обновляет AccumulatedDilation операцией += с (InPlayRate - 1.0) * (CurrentTime - ClockLastUpdateTime.GetValue())
116 Записывает в ClockLastUpdateTime значение CurrentTime
118 Объявляет — double PausedTime = 0;
119 Если (CVarSequencerAllowPausedClock->GetBool())
121   Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
122   Перебор — for (const FWorldContext& Context : WorldContexts)
124     Если (((Context.WorldType == EWorldType::PIE) || (Context.WorldType == EWorldType::Game)) && (Context.World() != NULL))
126       Записывает в PausedTime значение Context.World()->RealTimeSeconds - Context.World()->AudioTimeSeconds
127       Выходит из ближайшего цикла или switch — break;
132 Объявляет — double CurrentSequenceTimeSeconds = UndilatedDeltaTime + AccumulatedDilation - PausedTime;
134 Объявляет — FFrameTime StartTime = StartTimeIfPlaying->ConvertTo(InCurrentTime.Rate);
135 Объявляет — FFrameTime NewTime = StartTime + CurrentSequenceTimeSeconds * InCurrentTime.Rate;
137 Ветка препроцессора — #if !NO_LOGGING
138   Вызывает UE_LOGF(LogMovieScene, VeryVerbose, "TimeController Clock Start Time: %f, Clock Now: %f, Dilation Offset: %f, Sequence Start Time: frame %d, subframe %f, Sequence Offset Seconds: %f, Sequence Now: frame %d, subframe %f", StartedTime, CurrentTime, AccumulatedDilation, StartTime.FrameNumber.Value, StartTime.GetSubFrame(), CurrentSequenceTimeSeconds, NewTime.FrameNumber.Value, NewTime.GetSubFrame())
142 Возвращает NewTime
```

<a id="sym-1469914"></a>

## FMovieSceneTimeController_PlatformClock::GetCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 145 · function

```
double FMovieSceneTimeController_PlatformClock::GetCurrentTime() const
```

Возвращает результат FPlatformTime::Seconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FPlatformTime::Seconds()
```

<a id="sym-1469915"></a>

## FMovieSceneTimeController_AudioClock::GetCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 150 · function

```
double FMovieSceneTimeController_AudioClock::GetCurrentTime() const
```

AST · строки 150–154

```
152 Объявляет — FAudioDevice* AudioDevice = GEngine ? GEngine->GetMainAudioDevice().GetAudioDevice() : nullptr;
153 Возвращает AudioDevice ? AudioDevice->GetInterpolatedAudioClock() : FPlatformTime::Seconds()
```

<a id="sym-1469916"></a>

## FMovieSceneTimeController_RelativeTimecodeClock::OnStopPlaying

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 156 · function

```
void FMovieSceneTimeController_RelativeTimecodeClock::OnStopPlaying(const FQualifiedFrameTime & InStopTime)
```

AST · строки 156–163

```
158 Вызывает FMovieSceneTimeController_ExternalClock::OnStopPlaying(InStopTime)
160 Записывает в AccumulatedFrameTime значение 0
161 Вызывает LastCurrentFrameTime.Reset()
162 Вызывает TimeSinceCurrentFrameTime.Reset()
```

<a id="sym-1469917"></a>

## FMovieSceneTimeController_RelativeTimecodeClock::GetCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 165 · function

```
double FMovieSceneTimeController_RelativeTimecodeClock::GetCurrentTime() const
```

AST · строки 165–176

```
167 Объявляет — const TOptional<FQualifiedFrameTime> CurrentFrameTime = FApp::GetCurrentFrameTime();
168 Если (CurrentFrameTime.IsSet())
170   Возвращает CurrentFrameTime.GetValue().AsSeconds() + AccumulatedFrameTime
172 Иначе
174   Возвращает FPlatformTime::Seconds()
```

<a id="sym-1469918"></a>

## FMovieSceneTimeController_RelativeTimecodeClock::OnRequestCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 178 · function

```
FFrameTime FMovieSceneTimeController_RelativeTimecodeClock::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

AST · строки 178–207

```
180 Объявляет — TOptional<FQualifiedFrameTime> CurrentFrameTime = FApp::GetCurrentFrameTime();
184 Записывает в AccumulatedFrameTime значение 0
185 Если (CVarSequencerRelativeTimecodeSmoothing->GetInt() && CurrentFrameTime.IsSet())
187   Если (LastCurrentFrameTime.IsSet() && LastCurrentFrameTime.GetValue() == CurrentFrameTime.GetValue().Time)
189     Если (TimeSinceCurrentFrameTime.IsSet())
191       Записывает в AccumulatedFrameTime значение FPlatformTime::Seconds() - TimeSinceCurrentFrameTime.GetValue()
193     Иначе
195       Записывает в TimeSinceCurrentFrameTime значение FPlatformTime::Seconds()
198   Иначе
200     Записывает в TimeSinceCurrentFrameTime значение FPlatformTime::Seconds()
203   Записывает в LastCurrentFrameTime значение CurrentFrameTime.GetValue().Time
206 Возвращает FMovieSceneTimeController_ExternalClock::OnRequestCurrentTime(InCurrentTime, InPlayRate)
```

<a id="sym-1469919"></a>

## FMovieSceneTimeController_TimecodeClock::OnRequestCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 209 · function

```
FFrameTime FMovieSceneTimeController_TimecodeClock::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

AST · строки 209–222

```
211 Если (GEngine && GEngine->GetTimecodeProvider() && GEngine->GetTimecodeProvider()->GetSynchronizationState() == ETimecodeProviderSynchronizationState::Synchronized)
213   Объявляет — FTimecode Timecode = FApp::GetTimecode();
214   Объявляет — FFrameRate FrameRate = FApp::GetTimecodeFrameRate();
217   Объявляет — FFrameNumber FrameNumber = Timecode.ToFrameNumber(FrameRate);
218   Возвращает FFrameRate::TransformTime(FFrameTime(FrameNumber), FrameRate, InCurrentTime.Rate)
221 Возвращает FFrameTime(0)
```

<a id="sym-1469920"></a>

## FMovieSceneTimeController_Tick::OnStartPlaying

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 224 · function

```
void FMovieSceneTimeController_Tick::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

Выполняет присваивание CurrentOffsetSeconds из 0.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–227

```
226 Записывает в CurrentOffsetSeconds значение 0.0
```

<a id="sym-1469921"></a>

## FMovieSceneTimeController_Tick::OnTick

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 229 · function

```
void FMovieSceneTimeController_Tick::OnTick(float DeltaSeconds,float InPlayRate)
```

AST · строки 229–232

```
231 Обновляет CurrentOffsetSeconds операцией += с DeltaSeconds * InPlayRate
```

<a id="sym-1469922"></a>

## FMovieSceneTimeController_Tick::OnRequestCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 234 · function

```
FFrameTime FMovieSceneTimeController_Tick::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

AST · строки 234–246

```
236 Объявляет — TOptional<FQualifiedFrameTime> StartTimeIfPlaying = GetPlaybackStartTime();
237 Если (!StartTimeIfPlaying.IsSet())
239   Возвращает InCurrentTime.Time
241 Иначе
243   Объявляет — FFrameTime StartTime = StartTimeIfPlaying->ConvertTo(InCurrentTime.Rate);
244   Возвращает StartTime + CurrentOffsetSeconds * InCurrentTime.Rate
```

<a id="sym-1469923"></a>

## FMovieSceneTimeController_PlayEveryFrame::OnStartPlaying

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 248 · function

```
void FMovieSceneTimeController_PlayEveryFrame::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

AST · строки 248–252

```
250 Записывает в PreviousPlatformTime значение FPlatformTime::Seconds()
251 Записывает в CurrentTime значение InStartTime.Time
```

<a id="sym-1469924"></a>

## FMovieSceneTimeController_PlayEveryFrame::OnRequestCurrentTime

Source/Runtime/MovieScene/Private/MovieSceneTimeController.cpp, строка 254 · function

```
FFrameTime FMovieSceneTimeController_PlayEveryFrame::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

AST · строки 254–266

```
256 Объявляет — double TimeDiff = FPlatformTime::Seconds() - PreviousPlatformTime;
257 Если (TimeDiff > CVarSequencerSecondsPerFrame->GetFloat())
260   Объявляет — FFrameRate CurrentDisplayRate = GetDisplayRate();
261   Объявляет — FFrameTime OneDisplayFrame = CurrentDisplayRate.AsFrameTime(CurrentDisplayRate.AsInterval());
262   Записывает в CurrentTime значение CurrentTime + ConvertFrameTime(OneDisplayFrame, CurrentDisplayRate, InCurrentTime.Rate)
263   Записывает в PreviousPlatformTime значение FPlatformTime::Seconds()
265 Возвращает CurrentTime
```

<a id="sym-1469925"></a>

## UE::MovieScene::MigrateFrameRange

Source/Runtime/MovieScene/Private/MovieSceneTimeHelpers.cpp, строка 25 · function

```
TRange<FFrameNumber> UE::MovieScene::MigrateFrameRange(const TRange<FFrameNumber> & SourceRange,const IRetimingInterface & RetimingInterface)
```

AST · строки 25–52

```
27 Объявляет — TRange<FFrameNumber> NewRange = TRange<FFrameNumber>::All();
29 Если (!SourceRange.GetLowerBound().IsOpen())
31   Объявляет — const FFrameNumber FrameNumber = RetimingInterface.RemapTime(SourceRange.GetLowerBoundValue());
33   Вызывает NewRange.SetLowerBound( SourceRange.GetLowerBound().IsExclusive() ? TRangeBound<FFrameNumber>::Exclusive(FrameNumber) : TRangeBound<FFrameNumber>::Inclusive(FrameNumber) )
40 Если (!SourceRange.GetUpperBound().IsOpen())
42   Объявляет — const FFrameNumber FrameNumber = RetimingInterface.RemapTime(SourceRange.GetUpperBoundValue());
44   Вызывает NewRange.SetUpperBound( SourceRange.GetUpperBound().IsExclusive() ? TRangeBound<FFrameNumber>::Exclusive(FrameNumber) : TRangeBound<FFrameNumber>::Inclusive(FrameNumber) )
51 Возвращает NewRange
```

<a id="sym-1469926"></a>

## UE::MovieScene::MigrateFrameTimes

Source/Runtime/MovieScene/Private/MovieSceneTimeHelpers.cpp, строка 54 · function

```
void UE::MovieScene::MigrateFrameTimes(const IRetimingInterface & Retimer,UMovieSceneSection * Section)
```

AST · строки 54–104

```
56 Вызывает Section->Modify()
57 Объявляет — const bool bSectionWasLocked = Section->IsLocked();
58 Вызывает Section->SetIsLocked(false)
60 Объявляет — TRangeBound<FFrameNumber> NewLowerBound, NewUpperBound;
62 Если (Section->HasStartFrame())
64   Объявляет — FFrameNumber NewLowerBoundFrame = Retimer.RemapTime(Section->GetInclusiveStartFrame());
65   Записывает в NewLowerBound значение TRangeBound<FFrameNumber>::Inclusive(NewLowerBoundFrame)
68 Если (Section->HasEndFrame())
70   Объявляет — FFrameNumber NewUpperBoundValue = Retimer.RemapTime(Section->GetExclusiveEndFrame());
71   Записывает в NewUpperBound значение TRangeBound<FFrameNumber>::Exclusive(NewUpperBoundValue)
74 Вызывает Section->SetRange(TRange<FFrameNumber>(NewLowerBound, NewUpperBound))
76 Если (Section->GetPreRollFrames() > 0)
78   Объявляет — FFrameNumber NewPreRollFrameCount = Retimer.RemapTime(FFrameNumber(Section->GetPreRollFrames()));
79   Вызывает Section->SetPreRollFrames(NewPreRollFrameCount.Value)
82 Если (Section->GetPostRollFrames() > 0)
84   Объявляет — FFrameNumber NewPostRollFrameCount = Retimer.RemapTime(FFrameNumber(Section->GetPostRollFrames()));
85   Вызывает Section->SetPostRollFrames(NewPostRollFrameCount.Value)
88 Вызывает Section->MigrateFrameTimes(Retimer)
90 Записывает в Section->Easing.AutoEaseInDuration значение Retimer.RemapTime(FFrameNumber(Section->Easing.AutoEaseInDuration)).Value
91 Записывает в Section->Easing.AutoEaseOutDuration значение Retimer.RemapTime(FFrameNumber(Section->Easing.AutoEaseOutDuration)).Value
92 Записывает в Section->Easing.ManualEaseInDuration значение Retimer.RemapTime(FFrameNumber(Section->Easing.ManualEaseInDuration)).Value
93 Записывает в Section->Easing.ManualEaseOutDuration значение Retimer.RemapTime(FFrameNumber(Section->Easing.ManualEaseOutDuration)).Value
95 Перебор — for (const FMovieSceneChannelEntry& Entry : Section->GetChannelProxy().GetAllEntries())
97   Перебор — for (FMovieSceneChannel* Channel : Entry.GetChannels())
99     Вызывает Channel->RemapTimes(Retimer)
103 Вызывает Section->SetIsLocked(bSectionWasLocked)
```

<a id="sym-1469927"></a>

## UE::MovieScene::MigrateFrameTimes

Source/Runtime/MovieScene/Private/MovieSceneTimeHelpers.cpp, строка 106 · function

```
void UE::MovieScene::MigrateFrameTimes(const IRetimingInterface & Retimer,UMovieSceneTrack * Track)
```

AST · строки 106–115

```
108 Объявляет — FScopedSlowTask SlowTask(Track->GetAllSections().Num());
110 Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
112   Вызывает SlowTask.EnterProgressFrame()
113   Вызывает MigrateFrameTimes(Retimer, Section)
```

<a id="sym-1469928"></a>

## UE::MovieScene::TimeHelpers::MigrateFrameTimes

Source/Runtime/MovieScene/Private/MovieSceneTimeHelpers.cpp, строка 117 · function

```
void UE::MovieScene::TimeHelpers::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate,UMovieScene * MovieScene,bool bApplyRecursively)
```

AST · строки 117–121

```
119 Объявляет — FFrameRateRetiming Retimer(SourceRate, DestinationRate);
120 Вызывает MigrateFrameTimes(Retimer, MovieScene, bApplyRecursively)
```

<a id="sym-1469929"></a>

## UE::MovieScene::TimeHelpers::MigrateFrameTimes

Source/Runtime/MovieScene/Private/MovieSceneTimeHelpers.cpp, строка 123 · function

```
void UE::MovieScene::TimeHelpers::MigrateFrameTimes(const IRetimingInterface & Retimer,UMovieScene * MovieScene,bool bApplyRecursively)
```

AST · строки 123–216

```
125 Вызывает MovieScene->Modify()
126 Ветка препроцессора — #if WITH_EDITOR
127   Объявляет — const bool bMovieSceneReadOnly = MovieScene->IsReadOnly();
128   Вызывает MovieScene->SetReadOnly(false)
131 Вызывает Retimer.Begin(MovieScene)
133 Объявляет — int32 TotalNumTracks = MovieScene->GetTracks().Num() + (MovieScene->GetCameraCutTrack() ? 1 : 0);
134 Перебор — for (const FMovieSceneBinding& Binding : ((const UMovieScene*)MovieScene)->GetBindings())
136   Обновляет TotalNumTracks операцией += с Binding.GetTracks().Num()
139 Объявляет — FScopedSlowTask SlowTask(TotalNumTracks, NSLOCTEXT("MovieScene", "ChangingTickResolution", "Migrating sequence frame timing"));
140 Вызывает SlowTask.MakeDialogDelayed(0.25f, true)
142 Вызывает MovieScene->SetPlaybackRange(MigrateFrameRange(MovieScene->GetPlaybackRange(), Retimer))
143 Ветка препроцессора — #if WITH_EDITORONLY_DATA
144   Вызывает MovieScene->SetSelectionRange(MigrateFrameRange(MovieScene->GetSelectionRange(), Retimer))
147 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
149   Вызывает SlowTask.EnterProgressFrame()
150   Вызывает UE::MovieScene::MigrateFrameTimes(Retimer, Track)
154   Если (bApplyRecursively && Track->IsA<UMovieSceneSubTrack>())
156     Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
158       Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
159       Если (SubSection)
161         Если (UMovieSceneSequence* SubSequence = SubSection->GetSequence())
163           Объявляет — UMovieScene* ChildMovieScene = SubSequence->GetMovieScene();
164           Если (ChildMovieScene)
166             Объявляет — TUniquePtr<IRetimingInterface> ChildRetimer = Retimer.RecurseInto(ChildMovieScene);
167             Если (ChildRetimer)
169               Вызывает TimeHelpers::MigrateFrameTimes(*ChildRetimer, ChildMovieScene, bApplyRecursively)
178 Если (UMovieSceneTrack* Track = MovieScene->GetCameraCutTrack())
180   Вызывает SlowTask.EnterProgressFrame()
181   Вызывает UE::MovieScene::MigrateFrameTimes(Retimer, Track)
184 Перебор — for (const FMovieSceneBinding& Binding : ((const UMovieScene*)MovieScene)->GetBindings())
186   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
188     Вызывает SlowTask.EnterProgressFrame()
189     Вызывает UE::MovieScene::MigrateFrameTimes(Retimer, Track)
194 Объявляет — TArray<FMovieSceneMarkedFrame> MarkedFrames = MovieScene->GetMarkedFrames();
197 Вызывает MovieScene->DeleteMarkedFrames()
199 Перебор — for (FMovieSceneMarkedFrame& MarkedFrame : MarkedFrames)
201   Записывает в MarkedFrame.FrameNumber значение Retimer.RemapTime(MarkedFrame.FrameNumber)
204   Вызывает MovieScene->AddMarkedFrame(MarkedFrame)
208 Вызывает MovieScene->SortMarkedFrames()
211 Вызывает Retimer.End(MovieScene)
213 Ветка препроцессора — #if WITH_EDITOR
214   Вызывает MovieScene->SetReadOnly(bMovieSceneReadOnly)
```

<a id="sym-1469930"></a>

## UMovieSceneTrack::UMovieSceneTrack

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 38 · function

```
UMovieSceneTrack::UMovieSceneTrack(const FObjectInitializer & InInitializer)
```

AST · строки 38–49

```
39 Инициализирует — : Super(InInitializer)
41 Ветка препроцессора — #if WITH_EDITORONLY_DATA
42   Записывает в TrackTint значение FColor(127, 127, 127, 0)
43   Записывает в SortingOrder значение -1
44   Записывает в bSupportsDefaultSections значение true
45   Записывает в bSupportsConditions значение true
48 Записывает в BuiltInTreePopulationMode значение ETreePopulationMode::HighPassPerRow
```

<a id="sym-1469931"></a>

## UMovieSceneTrack::PostInitProperties

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 51 · function

```
void UMovieSceneTrack::PostInitProperties()
```

AST · строки 51–62

```
53 Вызывает SetFlags(RF_Transactional)
56 Если (GetOuter()->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
58   Вызывает SetFlags(GetOuter()->GetMaskedFlags(RF_PropagateToSubObjects))
61 Вызывает Super::PostInitProperties()
```

<a id="sym-1469932"></a>

## UMovieSceneTrack::PostLoad

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 64 · function

```
void UMovieSceneTrack::PostLoad()
```

AST · строки 64–97

```
66 Вызывает Super::PostLoad()
68 Если (GetLinkerCustomVersion(FMovieSceneEvaluationCustomVersion::GUID) < FMovieSceneEvaluationCustomVersion::ChangeEvaluateNearestSectionDefault)
70   Записывает в EvalOptions.bEvalNearestSection значение EvalOptions.bEvaluateNearestSection_DEPRECATED
74 Цикл — for (int32 SectionIndex = 0; SectionIndex < GetAllSections().Num(); )
76   Объявляет — UMovieSceneSection* Section = GetAllSections()[SectionIndex];
78   Если (Section == nullptr)
80     Ветка препроцессора — #if WITH_EDITOR
81       Вызывает UE_LOGF(LogMovieScene, Warning, "Removing null section from %ls:%ls", *GetPathName(), *GetDisplayName().ToString())
83     Вызывает RemoveSectionAt(SectionIndex)
85   Иначе
85     Если (Section->GetRange().IsEmpty())
87       Ветка препроцессора — #if WITH_EDITOR
90       Вызывает RemoveSectionAt(SectionIndex)
92     Иначе
94       Операция — ++SectionIndex
```

<a id="sym-1469933"></a>

## UMovieSceneTrack::AddSection

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 99 · function

```
void UMovieSceneTrack::AddSection(FSectionParameter Section)
```

AST · строки 99–104

```
101 Вызывает CallAddSection(*Section.Section)
102 Вызывает Section.Section->OnAddedToTrack(this)
103 Вызывает OnSectionAddedImpl(Section.Section)
```

<a id="sym-1469934"></a>

## UMovieSceneTrack::RemoveSection

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 106 · function

```
void UMovieSceneTrack::RemoveSection(FSectionParameter Section)
```

AST · строки 106–111

```
108 Вызывает CallRemoveSection(*Section.Section)
109 Вызывает Section.Section->OnRemovedFromTrack()
110 Вызывает OnSectionRemovedImpl(Section.Section)
```

<a id="sym-1469935"></a>

## UMovieSceneTrack::RemoveSectionAt

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 113 · function

```
void UMovieSceneTrack::RemoveSectionAt(FSectionIndexParameter SectionIndex)
```

AST · строки 113–125

```
115 Объявляет — const TArray<UMovieSceneSection*>& Sections = GetAllSections();
116 Если (Sections.IsValidIndex(SectionIndex.SectionIndex))
118   Объявляет — UMovieSceneSection* Section = Sections[SectionIndex.SectionIndex];
119   Вызывает CallRemoveSectionAt(SectionIndex.SectionIndex)
120   Если (Section)
122     Вызывает Section->OnRemovedFromTrack()
```

<a id="sym-1469936"></a>

## UMovieSceneTrack::OnAddedToMovieScene

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 127 · function

```
void UMovieSceneTrack::OnAddedToMovieScene(UMovieScene * MovieScene)
```

AST · строки 127–151

```
129 Вызывает OnAddedToMovieSceneImpl(MovieScene)
133 Перебор — for (UObject* Decoration : GetDecorations())
135   Если (IMovieSceneLifetimeDecoration* Lifetime = Cast<IMovieSceneLifetimeDecoration>(Decoration))
137     Вызывает Lifetime->OnReconstruct(MovieScene)
141 Перебор — for (UMovieSceneSection* Section : GetAllSections())
143   Перебор — for (UObject* Decoration : Section->GetDecorations())
145     Если (IMovieSceneLifetimeDecoration* Lifetime = Cast<IMovieSceneLifetimeDecoration>(Decoration))
147       Вызывает Lifetime->OnReconstruct(MovieScene)
```

<a id="sym-1469937"></a>

## UMovieSceneTrack::OnRemovedFromMovieScene

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 153 · function

```
void UMovieSceneTrack::OnRemovedFromMovieScene()
```

AST · строки 153–178

```
155 Вызывает OnRemovedFromMovieSceneImpl()
157 Если (UMovieScene* MovieScene = GetTypedOuter<UMovieScene>())
159   Перебор — for (UObject* Decoration : GetDecorations())
161     Если (IMovieSceneLifetimeDecoration* Lifetime = Cast<IMovieSceneLifetimeDecoration>(Decoration))
163       Вызывает Lifetime->OnDestroy(MovieScene)
167   Перебор — for (UMovieSceneSection* Section : GetAllSections())
169     Перебор — for (UObject* Decoration : Section->GetDecorations())
171       Если (IMovieSceneLifetimeDecoration* Lifetime = Cast<IMovieSceneLifetimeDecoration>(Decoration))
173         Вызывает Lifetime->OnDestroy(MovieScene)
```

<a id="sym-1469938"></a>

## UMovieSceneTrack::OnDecorationAdded

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 180 · function

```
void UMovieSceneTrack::OnDecorationAdded(UObject * NewDecoration)
```

AST · строки 180–186

```
182 Если (IMovieSceneTrackDecoration* DecorationInterface = Cast<IMovieSceneTrackDecoration>(NewDecoration))
184   Вызывает DecorationInterface->OnDecorationAdded(this)
```

<a id="sym-1469939"></a>

## UMovieSceneTrack::OnDecorationRemoved

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 188 · function

```
void UMovieSceneTrack::OnDecorationRemoved(UObject * Decoration)
```

AST · строки 188–194

```
190 Если (IMovieSceneTrackDecoration* DecorationInterface = Cast<IMovieSceneTrackDecoration>(Decoration))
192   Вызывает DecorationInterface->OnDecorationRemoved()
```

<a id="sym-1469940"></a>

## UMovieSceneTrack::IsPostLoadThreadSafe

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 196 · function

```
bool UMovieSceneTrack::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 196–199

```
198 Возвращает true
```

<a id="sym-1469941"></a>

## UMovieSceneTrack::UpdateEasing

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 201 · function

```
void UMovieSceneTrack::UpdateEasing()
```

AST · строки 201–311

```
203 Объявляет — int32 MaxRows = GetMaxRowIndex();
204 Объявляет — TArray<UMovieSceneSection*> RowSections;
206 Цикл — for (int32 RowIndex = 0; RowIndex <= MaxRows; ++RowIndex)
208   Вызывает RowSections.Reset()
210   Перебор — for (UMovieSceneSection* Section : GetAllSections())
212     Если (Section && Section->GetRowIndex() == RowIndex)
214       Вызывает RowSections.Add(Section)
218   Цикл — for (int32 Index = 0; Index < RowSections.Num(); ++Index)
220     Объявляет — UMovieSceneSection* CurrentSection = RowSections[Index];
222     Объявляет — FMovieSceneSupportsEasingParams SupportsEasingParams(CurrentSection);
223     Объявляет — EMovieSceneTrackEasingSupportFlags EasingFlags = SupportsEasing(SupportsEasingParams);
226     Если (!EnumHasAllFlags(EasingFlags, EMovieSceneTrackEasingSupportFlags::ManualEaseIn))
228       Записывает в CurrentSection->Easing.bManualEaseIn значение false
230     Если (!EnumHasAllFlags(EasingFlags, EMovieSceneTrackEasingSupportFlags::ManualEaseOut))
232       Записывает в CurrentSection->Easing.bManualEaseOut значение false
235     Если (!EnumHasAllFlags(EasingFlags, EMovieSceneTrackEasingSupportFlags::AutomaticEasing))
237       Если (CurrentSection->Easing.AutoEaseInDuration != 0 || CurrentSection->Easing.AutoEaseOutDuration != 0)
239         Вызывает CurrentSection->Modify()
241         Записывает в CurrentSection->Easing.AutoEaseInDuration значение 0
242         Записывает в CurrentSection->Easing.AutoEaseOutDuration значение 0
244       Переходит к следующей итерации — continue;
248     Объявляет — UMovieSceneTrack* OuterTrack = CurrentSection->GetTypedOuter<UMovieSceneTrack>();
249     Объявляет — int32 MaxEaseIn = 0;
250     Объявляет — int32 MaxEaseOut = 0;
251     Объявляет — bool bIsEntirelyUnderlapped = false;
253     Объявляет — TRange<FFrameNumber> CurrentSectionRange = CurrentSection->GetRange();
254     Цикл — for (int32 OtherIndex = 0; OtherIndex < RowSections.Num(); ++OtherIndex)
256       Если (OtherIndex == Index)
258         Переходит к следующей итерации — continue;
261       Объявляет — UMovieSceneSection* Other = RowSections[OtherIndex];
262       Объявляет — TRange<FFrameNumber> OtherSectionRange = Other->GetRange();
264       Если (!OtherSectionRange.HasLowerBound() && !OtherSectionRange.HasUpperBound())
268         Объявляет — UMovieScene* OuterScene = OuterTrack->GetTypedOuter<UMovieScene>();
269         Записывает в OtherSectionRange значение OuterScene->GetPlaybackRange()
272       Записывает в bIsEntirelyUnderlapped значение bIsEntirelyUnderlapped || OtherSectionRange.Contains(CurrentSectionRange)
275       Объявляет — const bool bSectionRangeContainsOtherUpperBound = !OtherSectionRange.GetUpperBound().IsOpen() && !CurrentSectionRange.GetLowerBound().IsOpen() && CurrentSectionRange.Contains(OtherSectionRange.GetUpperBoundValue());
276       Объявляет — const bool bSectionRangeContainsOtherLowerBound = !OtherSectionRange.GetLowerBound().IsOpen() && !CurrentSectionRange.GetUpperBound().IsOpen() && CurrentSectionRange.Contains(OtherSectionRange.GetLowerBoundValue());
277       Если (bSectionRangeContainsOtherUpperBound && !bSectionRangeContainsOtherLowerBound)
279         Объявляет — const int32 Difference = UE::MovieScene::DiscreteSize(TRange<FFrameNumber>(CurrentSectionRange.GetLowerBound(), OtherSectionRange.GetUpperBound()));
280         Записывает в MaxEaseIn значение FMath::Max(MaxEaseIn, Difference)
283       Если (bSectionRangeContainsOtherLowerBound &&!bSectionRangeContainsOtherUpperBound)
285         Объявляет — const int32 Difference = UE::MovieScene::DiscreteSize(TRange<FFrameNumber>(OtherSectionRange.GetLowerBound(), CurrentSectionRange.GetUpperBound()));
286         Записывает в MaxEaseOut значение FMath::Max(MaxEaseOut, Difference)
290     Объявляет — const bool bIsFinite = CurrentSectionRange.HasLowerBound() && CurrentSectionRange.HasUpperBound();
291     Объявляет — const int32 MaxSize = bIsFinite ? UE::MovieScene::DiscreteSize(CurrentSectionRange) : TNumericLimits<int32>::Max();
293     Если (MaxEaseOut == 0 && MaxEaseIn == 0 && bIsEntirelyUnderlapped)
295       Записывает в MaxEaseOut значение MaxEaseIn = MaxSize / 4
299     Записывает в MaxEaseIn значение FMath::Clamp(MaxEaseIn, 0, MaxSize)
300     Записывает в MaxEaseOut значение FMath::Clamp(MaxEaseOut, 0, MaxSize)
302     Если (CurrentSection->Easing.AutoEaseInDuration != MaxEaseIn || CurrentSection->Easing.AutoEaseOutDuration != MaxEaseOut)
304       Вызывает CurrentSection->Modify()
306       Записывает в CurrentSection->Easing.AutoEaseInDuration значение MaxEaseIn
307       Записывает в CurrentSection->Easing.AutoEaseOutDuration значение MaxEaseOut
```

<a id="sym-1469942"></a>

## UMovieSceneTrack::GetRowSegmentBlender

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 313 · function

```
FMovieSceneTrackRowSegmentBlenderPtr UMovieSceneTrack::GetRowSegmentBlender() const
```

Возвращает результат FDefaultTrackRowSegmentBlender без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает FDefaultTrackRowSegmentBlender()
```

<a id="sym-1469943"></a>

## UMovieSceneTrack::GetTrackSegmentBlender

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 318 · function

```
FMovieSceneTrackSegmentBlenderPtr UMovieSceneTrack::GetTrackSegmentBlender() const
```

AST · строки 318–328

```
320 Если (EvalOptions.bCanEvaluateNearestSection && EvalOptions.bEvalNearestSection)
322   Возвращает FEvaluateNearestSegmentBlender()
324 Иначе
326   Возвращает FMovieSceneTrackSegmentBlenderPtr()
```

<a id="sym-1469944"></a>

## UMovieSceneTrack::GetMaxRowIndex

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 331 · function

```
int32 UMovieSceneTrack::GetMaxRowIndex() const
```

AST · строки 331–340

```
333 Объявляет — int32 MaxRowIndex = 0;
334 Перебор — for (UMovieSceneSection* Section : GetAllSections())
336   Записывает в MaxRowIndex значение FMath::Max(MaxRowIndex, Section->GetRowIndex())
339 Возвращает MaxRowIndex
```

<a id="sym-1469945"></a>

## UMovieSceneTrack::FixRowIndices

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 342 · function

```
bool UMovieSceneTrack::FixRowIndices()
```

AST · строки 342–404

```
344 Объявляет — TMap<int32, int32> NewToOldRowIndices;
346 Объявляет — bool bFixesMade = false;
347 Объявляет — TArray<UMovieSceneSection*> Sections = GetAllSections();
348 Если (SupportsMultipleRows())
351   Объявляет — TArray<TArray<UMovieSceneSection*>> RowIndexToSectionsMap;
352   Вызывает RowIndexToSectionsMap.AddZeroed(GetMaxRowIndex() + 1)
354   Перебор — for (UMovieSceneSection* Section : Sections)
356     Вызывает RowIndexToSectionsMap[Section->GetRowIndex()].Add(Section)
359   Объявляет — int32 NewIndex = 0;
360   Перебор — for (const TArray<UMovieSceneSection*>& SectionsForIndex : RowIndexToSectionsMap)
362     Если (SectionsForIndex.Num() > 0)
364       Перебор — for (UMovieSceneSection* SectionForIndex : SectionsForIndex)
366         Если (SectionForIndex->GetRowIndex() != NewIndex)
368           Объявляет — int32 OldIndex = SectionForIndex->GetRowIndex();
369           Вызывает SectionForIndex->Modify()
370           Вызывает SectionForIndex->SetRowIndex(NewIndex)
371           Вызывает NewToOldRowIndices.FindOrAdd(NewIndex, OldIndex)
372           Записывает в bFixesMade значение true
375       Операция — ++NewIndex
380   Если (GetMaxRowIndex() == 0 && !RowsDisabled.IsEmpty())
382     Вызывает Modify()
383     Вызывает RowsDisabled.Empty()
386 Иначе
388   Цикл — for (int32 i = 0; i < Sections.Num(); ++i)
390     Если (Sections[i]->GetRowIndex() != 0)
392       Вызывает Sections[i]->Modify()
393       Вызывает Sections[i]->SetRowIndex(0)
394       Записывает в bFixesMade значение true
399 Если (NewToOldRowIndices.Num())
401   Вызывает OnRowIndicesChanged(NewToOldRowIndices)
403 Возвращает bFixesMade
```

<a id="sym-1469946"></a>

## UMovieSceneTrack::OnRowIndicesChanged

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 406 · function

```
void UMovieSceneTrack::OnRowIndicesChanged(const TMap<int32,int32> & NewToOldRowIndices)
```

AST · строки 406–457

```
410 Объявляет — TMap<int32, FMovieSceneTrackRowMetadata> NewTrackRowMetadata;
412 Цикл — for (int32 NewRowIndex = 0; NewRowIndex <= GetMaxRowIndex(); ++NewRowIndex)
414   Объявляет — int32 IndexToCopy = NewRowIndex;
415   Если (const int32* OldRowIndex = NewToOldRowIndices.Find(NewRowIndex))
417     Записывает в IndexToCopy значение *OldRowIndex
420   Если (const FMovieSceneTrackRowMetadata* Metadata = TrackRowMetadata.Find(IndexToCopy))
422     Вызывает NewTrackRowMetadata.Add(NewRowIndex, *Metadata)
425 Записывает в TrackRowMetadata значение NewTrackRowMetadata
429 Объявляет — TArray<int32> OldRowsDisabled = MoveTemp(RowsDisabled);
430 Перебор — for (const TPair<int32, int32>& Pair : NewToOldRowIndices)
432   Если (OldRowsDisabled.Contains(Pair.Value))
434     Вызывает RowsDisabled.AddUnique(Pair.Key)
439 Ветка препроцессора — #if WITH_EDITORONLY_DATA
442   Объявляет — TArray<int32> OldLocalRowsDisabled = MoveTemp(LocalRowsDisabled);
443   Перебор — for (const TPair<int32, int32>& Pair : NewToOldRowIndices)
445     Если (OldLocalRowsDisabled.Contains(Pair.Value))
447       Вызывает LocalRowsDisabled.AddUnique(Pair.Key)
453 Если (UMovieSceneTrackRowDecoration* TrackRowDecoration = FindDecoration<UMovieSceneTrackRowDecoration>())
455   Вызывает TrackRowDecoration->OnRowIndicesChanged(NewToOldRowIndices)
```

<a id="sym-1469947"></a>

## UMovieSceneTrack::GetCookOptimizationFlags

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 461 · function

```
ECookOptimizationFlags UMovieSceneTrack::GetCookOptimizationFlags() const
```

AST · строки 461–468

```
463 Если (RemoveMutedTracksOnCook() && IsEvalDisabled())
465   Возвращает ECookOptimizationFlags::RemoveTrack
467 Возвращает ECookOptimizationFlags::None
```

<a id="sym-1469948"></a>

## UMovieSceneTrack::RemoveForCook

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 470 · function

```
void UMovieSceneTrack::RemoveForCook()
```

AST · строки 470–480

```
472 Перебор — for (UMovieSceneSection* Section : GetAllSections())
474   Если (Section)
476     Вызывает Section->RemoveForCook()
479 Вызывает RemoveAllAnimationData()
```

<a id="sym-1469949"></a>

## UMovieSceneTrack::RemoveMutedTracksOnCook

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 482 · function

```
bool UMovieSceneTrack::RemoveMutedTracksOnCook()
```

AST · строки 482–485

```
484 Возвращает CVarMovieSceneRemoveMutedTracksOnCook->GetInt() != 0
```

<a id="sym-1469950"></a>

## UMovieSceneTrack::GetAllConditions

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 487 · function

```
TArray<UMovieSceneCondition * > UMovieSceneTrack::GetAllConditions()
```

AST · строки 487–511

```
489 Объявляет — TArray<UMovieSceneCondition*> Conditions;
490 Если (ConditionContainer.Condition)
492   Вызывает Conditions.Add(ConditionContainer.Condition)
495 Перебор — for (TPair<int32, FMovieSceneTrackRowMetadata>& TrackRowMetadataPair : TrackRowMetadata)
497   Если (TrackRowMetadataPair.Value.ConditionContainer.Condition)
499     Вызывает Conditions.Add(TrackRowMetadataPair.Value.ConditionContainer.Condition)
503 Перебор — for (UMovieSceneSection* Section : GetAllSections())
505   Если (Section->ConditionContainer.Condition)
507     Вызывает Conditions.Add(Section->ConditionContainer.Condition)
510 Возвращает Conditions
```

<a id="sym-1469951"></a>

## UMovieSceneTrack::IsEvalDisabled

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 515 · function

```
bool UMovieSceneTrack::IsEvalDisabled(const bool bInCheckLocal) const
```

AST с фрагментами · строки 515–522

```
517 Возвращает bIsEvalDisabled #if WITH_EDITORONLY_DATA || (bInCheckLocal && bIsLocalEvalDisabled) #endif
```

<a id="sym-1469952"></a>

## UMovieSceneTrack::IsRowEvalDisabled

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 524 · function

```
bool UMovieSceneTrack::IsRowEvalDisabled(const int32 InRowIndex,const bool bInCheckLocal) const
```

AST с фрагментами · строки 524–531

```
526 Возвращает RowsDisabled.Contains(InRowIndex) #if WITH_EDITORONLY_DATA || (bInCheckLocal && LocalRowsDisabled.Contains(InRowIndex)) #endif
```

<a id="sym-1469953"></a>

## UMovieSceneTrack::SetRowEvalDisabled

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 533 · function

```
void UMovieSceneTrack::SetRowEvalDisabled(const bool bInEvalDisabled,const int32 InRowIndex)
```

AST · строки 533–543

```
535 Если (bInEvalDisabled)
537   Вызывает RowsDisabled.AddUnique(InRowIndex)
539 Иначе
541   Вызывает RowsDisabled.Remove(InRowIndex)
```

<a id="sym-1469954"></a>

## UMovieSceneTrack::IsLocalRowEvalDisabled

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 547 · function

```
bool UMovieSceneTrack::IsLocalRowEvalDisabled(const int32 InRowIndex) const
```

Возвращает результат LocalRowsDisabled.Contains с аргументами InRowIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает LocalRowsDisabled.Contains(InRowIndex)
```

<a id="sym-1469955"></a>

## UMovieSceneTrack::SetLocalRowEvalDisabled

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 552 · function

```
void UMovieSceneTrack::SetLocalRowEvalDisabled(const bool bInEvalDisabled,const int32 InRowIndex)
```

AST · строки 552–562

```
554 Если (bInEvalDisabled)
556   Вызывает LocalRowsDisabled.AddUnique(InRowIndex)
558 Иначе
560   Вызывает LocalRowsDisabled.Remove(InRowIndex)
```

<a id="sym-1469956"></a>

## UMovieSceneTrack::FindTrackRowMetadata

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 566 · function

```
const FMovieSceneTrackRowMetadata * UMovieSceneTrack::FindTrackRowMetadata(int32 RowIndex) const
```

Возвращает результат TrackRowMetadata.Find с аргументами RowIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–569

```
568 Возвращает TrackRowMetadata.Find(RowIndex)
```

<a id="sym-1469957"></a>

## UMovieSceneTrack::FindTrackRowMetadata

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 571 · function

```
FMovieSceneTrackRowMetadata * UMovieSceneTrack::FindTrackRowMetadata(int32 RowIndex)
```

Возвращает результат TrackRowMetadata.Find с аргументами RowIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает TrackRowMetadata.Find(RowIndex)
```

<a id="sym-1469958"></a>

## UMovieSceneTrack::FindOrAddTrackRowMetadata

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 576 · function

```
FMovieSceneTrackRowMetadata & UMovieSceneTrack::FindOrAddTrackRowMetadata(int32 RowIndex)
```

Возвращает результат TrackRowMetadata.FindOrAdd с аргументами RowIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 576–579

```
578 Возвращает TrackRowMetadata.FindOrAdd(RowIndex)
```

<a id="sym-1469959"></a>

## UMovieSceneTrack::FindObjectBindingGuid

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 581 · function

```
FGuid UMovieSceneTrack::FindObjectBindingGuid() const
```

AST · строки 581–597

```
583 Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
585 Если (MovieScene)
587   Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
589     Если (Binding.GetTracks().Contains(this))
591       Возвращает Binding.GetObjectGuid()
596 Возвращает FGuid()
```

<a id="sym-1469960"></a>

## UMovieSceneTrack::AddSectionRangesToTree

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 599 · function

```
void UMovieSceneTrack::AddSectionRangesToTree(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree)
```

AST · строки 599–626

```
601 Если (PopulateEvaluationTree(OutTree))
603   Завершает вызов без значения
606 Объявляет — ETreePopulationMode ModeToUse = BuiltInTreePopulationMode;
607 Если (!ensureMsgf(ModeToUse != ETreePopulationMode::None, TEXT("No default tree population mode specified, and no PopulateEvaluationTree implemented - falling back to high-pass-per-row population.")))
609   Записывает в ModeToUse значение ETreePopulationMode::HighPassPerRow
612 Выбор ветви — switch (ModeToUse)
614   Ветка ETreePopulationMode::Blended
615     Вызывает UE::MovieScene::FEvaluationTreePopulationRules::Blended(Sections, OutTree)
616     Выходит из ближайшего цикла или switch — break;
618   Ветка ETreePopulationMode::HighPass
619     Вызывает UE::MovieScene::FEvaluationTreePopulationRules::HighPass(Sections, OutTree)
620     Выходит из ближайшего цикла или switch — break;
622   Ветка ETreePopulationMode::HighPassPerRow
623     Вызывает UE::MovieScene::FEvaluationTreePopulationRules::HighPassPerRow(Sections, OutTree)
624     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1469961"></a>

## UMovieSceneTrack::AddSectionPrePostRollRangesToTree

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 628 · function

```
void UMovieSceneTrack::AddSectionPrePostRollRangesToTree(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree)
```

AST · строки 628–652

```
631 Перебор — for (UMovieSceneSection* Section : Sections)
633   Если (Section && Section->IsActive())
635     Объявляет — const TRange<FFrameNumber> SectionRange = Section->GetRange();
636     Если (!SectionRange.IsEmpty())
638       Если (!SectionRange.GetLowerBound().IsOpen() && Section->GetPreRollFrames() > 0)
640         Объявляет — TRange<FFrameNumber> PreRollRange = UE::MovieScene::MakeDiscreteRangeFromUpper(TRangeBound<FFrameNumber>::FlipInclusion(SectionRange.GetLowerBoundValue()), Section->GetPreRollFrames());
641         Вызывает OutTree.Add(PreRollRange, FMovieSceneTrackEvaluationData::FromSection(Section).SetFlags(ESectionEvaluationFlags::PreRoll))
644       Если (!SectionRange.GetUpperBound().IsOpen() && Section->GetPostRollFrames() > 0)
646         Объявляет — TRange<FFrameNumber> PostRollRange = UE::MovieScene::MakeDiscreteRangeFromLower(TRangeBound<FFrameNumber>(SectionRange.GetUpperBoundValue()), Section->GetPostRollFrames());
647         Вызывает OutTree.Add(PostRollRange, FMovieSceneTrackEvaluationData::FromSection(Section).SetFlags(ESectionEvaluationFlags::PostRoll))
```

<a id="sym-1469962"></a>

## UMovieSceneTrack::PreCompile

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 654 · function

```
void UMovieSceneTrack::PreCompile(FMovieSceneTrackPreCompileResult & OutPreCompileResult)
```

Передаёт управление PreCompileImpl с аргументами OutPreCompileResult. Сам вызов записан как отдельная инструкция.

AST · строки 654–657

```
656 Вызывает PreCompileImpl(OutPreCompileResult)
```

<a id="sym-1469963"></a>

## UMovieSceneTrack::GetEvaluationField

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 659 · function

```
const FMovieSceneTrackEvaluationField & UMovieSceneTrack::GetEvaluationField()
```

Границы Ctags с фрагментами · строки 659–671

```
661 Если (EvaluationFieldGuid != GetSignature() #if WITH_EDITORONLY_DATA || EvaluationFieldVersion != GetEvaluationFieldVersion() #endif )
667   Вызывает UpdateEvaluationTree()
670 Возвращает EvaluationField
```

<a id="sym-1469964"></a>

## UMovieSceneTrack::ForceUpdateEvaluationTree

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 673 · function

```
void UMovieSceneTrack::ForceUpdateEvaluationTree()
```

Передаёт управление UpdateEvaluationTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 673–676

```
675 Вызывает UpdateEvaluationTree()
```

<a id="sym-1469965"></a>

## UMovieSceneTrack::UpdateEvaluationTree

Source/Runtime/MovieScene/Private/MovieSceneTrack.cpp, строка 678 · function

```
void UMovieSceneTrack::UpdateEvaluationTree()
```

AST с фрагментами · строки 678–758

```
680 Объявляет — TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> EvaluationTree;
682 Объявляет — TArray<UMovieSceneSection*> Sections = GetAllSections();
684 Вызывает AddSectionRangesToTree(Sections, EvaluationTree)
686 Если (EvalOptions.bCanEvaluateNearestSection && EvalOptions.bEvalNearestSection)
688   Вызывает UE::MovieScene::FEvaluationTreePopulationRules::PopulateNearestSection(Sections, EvaluationTree)
691 Вызывает AddSectionPrePostRollRangesToTree(Sections, EvaluationTree)
694 Вызывает EvaluationField.Reset()
696 Объявляет — TMap<UMovieSceneSection*, TArray<FMovieSceneTrackEvaluationFieldEntry>> SectionToEntry;
697 Цикл — for (FMovieSceneEvaluationTreeRangeIterator It(EvaluationTree); It; ++It)
699   Объявляет — TRange<FFrameNumber> Range = It.Range();
701   Объявляет — TMovieSceneEvaluationTreeDataIterator<FMovieSceneTrackEvaluationData> TrackDataIt = EvaluationTree.GetAllData(It.Node());
702   Если (TrackDataIt)
704     Перебор — for (const FMovieSceneTrackEvaluationData& TrackData : TrackDataIt)
706       Объявляет — UMovieSceneSection* Section = TrackData.Section.Get();
707       Вызывает SectionToEntry.FindOrAdd(Section).Add(FMovieSceneTrackEvaluationFieldEntry{decltype(FMovieSceneTrackEvaluationFieldEntry::Section)(Section), Range, TrackData.ForcedTime, TrackData.Flags, TrackData.SortOrder })
710   Иначе
717 Перебор — for (TTuple<UMovieSceneSection*, TArray<FMovieSceneTrackEvaluationFieldEntry>>& Pair : SectionToEntry)
719   Объявляет — int32 NumEntries = Pair.Value.Num();
720   Цикл — for (int32 Index = 0; Index < NumEntries; ++Index)
722     Объявляет — FMovieSceneTrackEvaluationFieldEntry* PredicateEntry = &Pair.Value[Index];
724     Объявляет — int32 StartIndex = Index;
726     Цикл с условием — while (Index < NumEntries-1)
728       Объявляет — const FMovieSceneTrackEvaluationFieldEntry& SubsequentEntry = Pair.Value[Index+1];
729       Если (SubsequentEntry.Range.Adjoins(PredicateEntry->Range) && SubsequentEntry.Flags == PredicateEntry->Flags && SubsequentEntry.ForcedTime == PredicateEntry->ForcedTime)
731         Вызывает PredicateEntry->Range.SetUpperBound(SubsequentEntry.Range.GetUpperBound())
732         Операция — ++Index
733         Переходит к следующей итерации — continue;
736       Выходит из ближайшего цикла или switch — break;
739     Объявляет — int32 NumToConsolidate = Index - StartIndex;
740     Если (NumToConsolidate > 0)
742       Вызывает Pair.Value.RemoveAt(StartIndex + 1, NumToConsolidate, EAllowShrinking::No)
743       Обновляет NumEntries операцией -= с NumToConsolidate
748   Если (Pair.Value.Num() > 0)
750     Вызывает EvaluationField.Entries.Append(Pair.Value)
754 Записывает в EvaluationFieldGuid значение GetSignature()
755 Ветка препроцессора — #if WITH_EDITORONLY_DATA
756   Записывает в EvaluationFieldVersion значение GetEvaluationFieldVersion()
```

<a id="sym-1469966"></a>

## FMovieSceneTrackEvaluationData::FromSection

Source/Runtime/MovieScene/Private/MovieSceneTrackEvaluationField.cpp, строка 10 · function

```
FMovieSceneTrackEvaluationData FMovieSceneTrackEvaluationData::FromSection(UMovieSceneSection * InSection)
```

AST · строки 10–15

```
12 Объявляет — FMovieSceneTrackEvaluationData NewData;
13 Записывает в NewData.Section значение InSection
14 Возвращает NewData
```

<a id="sym-1469967"></a>

## FMovieSceneTrackEvaluationData::FromTrack

Source/Runtime/MovieScene/Private/MovieSceneTrackEvaluationField.cpp, строка 17 · function

```
FMovieSceneTrackEvaluationData FMovieSceneTrackEvaluationData::FromTrack(UMovieSceneTrack * InTrack)
```

AST · строки 17–22

```
19 Объявляет — FMovieSceneTrackEvaluationData NewData;
20 Записывает в NewData.Track значение InTrack
21 Возвращает NewData
```

<a id="sym-1469968"></a>

## UMovieSceneBindingLifetimeSection::UMovieSceneBindingLifetimeSection

Source/Runtime/MovieScene/Private/Sections/MovieSceneBindingLifetimeSection.cpp, строка 18 · function

```
UMovieSceneBindingLifetimeSection::UMovieSceneBindingLifetimeSection(const FObjectInitializer & ObjInit)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjInit)
21 Записывает в bSupportsInfiniteRange значение true
```

<a id="sym-1469969"></a>

## UMovieSceneBindingLifetimeSection::ImportEntityImpl

Source/Runtime/MovieScene/Private/Sections/MovieSceneBindingLifetimeSection.cpp, строка 24 · function

```
void UMovieSceneBindingLifetimeSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 24–49

```
26 Объявляет — using namespace UE::MovieScene;
28 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
33 Объявляет — UMovieSceneSequence* Sequence = GetTypedOuter<UMovieSceneSequence>();
34 Вызывает ensure(Sequence)
36 Объявляет — const FSequenceInstance& RootInstance = EntityLinker->GetInstanceRegistry()->GetInstance(Params.Sequence.RootInstanceHandle);
37 Объявляет — TSharedRef<const FSharedPlaybackState> SharedPlaybackState = RootInstance.GetSharedPlaybackState();
39 Объявляет — bool bSpawnable = MovieSceneHelpers::IsBoundToAnySpawnable(Sequence, Params.GetObjectBindingID(), SharedPlaybackState);
41 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponentTypes->GenericObjectBinding, Params.GetObjectBindingID()) .AddConditional(BuiltInComponentTypes->SpawnableBinding, Params.GetObjectBindingID(), Params.GetObjectBindingID().IsValid() && bSpawnable) .AddConditional(BuiltInComponentTypes->BindingLifetime, FMovieSceneBindingLifetimeComponentData{ EMovieSceneBindingLifetimeState::Active }, Params.GetObjectBindingID().IsValid()) )
```

<a id="sym-1469970"></a>

## UMovieSceneBindingLifetimeSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Private/Sections/MovieSceneBindingLifetimeSection.cpp, строка 51 · function

```
bool UMovieSceneBindingLifetimeSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–56

```
55 Возвращает true
```

<a id="sym-1469971"></a>

## UMovieSceneBindingLifetimeSection::ExternalPopulateEvaluationField

Source/Runtime/MovieScene/Private/Sections/MovieSceneBindingLifetimeSection.cpp, строка 58 · function

```
void UMovieSceneBindingLifetimeSection::ExternalPopulateEvaluationField(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 58–66

```
60 Объявляет — using namespace UE::MovieScene;
62 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
64 Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, 1);
65 Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
```

<a id="sym-1469972"></a>

## UMovieSceneBoolSection::UMovieSceneBoolSection

Source/Runtime/MovieScene/Private/Sections/MovieSceneBoolSection.cpp, строка 9 · function

```
UMovieSceneBoolSection::UMovieSceneBoolSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–29

```
10 Инициализирует — : Super( ObjectInitializer ) , DefaultValue_DEPRECATED(false)
13 Записывает в bSupportsInfiniteRange значение true
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в bIsInfinite_DEPRECATED значение true
16   Записывает в bIsExternallyInverted значение false
19 Вызывает SetRange(TRange<FFrameNumber>::All())
21 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToRestoreState ? EMovieSceneCompletionMode::KeepState : GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
28 Вызывает ReconstructChannelProxy()
```

<a id="sym-1469973"></a>

## UMovieSceneBoolSection::SetIsExternallyInverted

Source/Runtime/MovieScene/Private/Sections/MovieSceneBoolSection.cpp, строка 33 · function

```
void UMovieSceneBoolSection::SetIsExternallyInverted(bool bInIsExternallyInverted)
```

AST · строки 33–37

```
35 Записывает в bIsExternallyInverted значение bInIsExternallyInverted
36 Вызывает ReconstructChannelProxy()
```

<a id="sym-1469974"></a>

## UMovieSceneBoolSection::Serialize

Source/Runtime/MovieScene/Private/Sections/MovieSceneBoolSection.cpp, строка 39 · function

```
void UMovieSceneBoolSection::Serialize(FArchive & Ar)
```

AST · строки 39–47

```
41 Вызывает Super::Serialize(Ar)
43 Если (Ar.IsLoading())
45   Вызывает ReconstructChannelProxy()
```

<a id="sym-1469975"></a>

## UMovieSceneBoolSection::ReconstructChannelProxy

Source/Runtime/MovieScene/Private/Sections/MovieSceneBoolSection.cpp, строка 52 · function

```
void UMovieSceneBoolSection::ReconstructChannelProxy()
```

AST · строки 52–76

```
54 Ветка препроцессора — #if WITH_EDITOR
58   Операция — struct FGetInvertedBool { static TOptional<bool> GetValue(UObject& InObject, FTrackInstancePropertyBindings* Bindings) { return Bindings ? !Bindings->GetCurrentValue<bool>(InObject) : TOptional<bool>(); } }
66   Объявляет — TMovieSceneExternalValue<bool> ExternalValue;
67   Записывает в ExternalValue.OnGetExternalValue значение bIsExternallyInverted ? FGetInvertedBool::GetValue :TMovieSceneExternalValue<bool>::GetValue
69   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(BoolCurve, FMovieSceneChannelMetaData(), ExternalValue)
71   Ветка препроцессора — #else
73     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(BoolCurve)
```

<a id="sym-1469976"></a>

## UMovieSceneBoolSection::ReconstructChannelProxy::FGetInvertedBool::GetValue

Source/Runtime/MovieScene/Private/Sections/MovieSceneBoolSection.cpp, строка 60 · function

```
TOptional<bool> UMovieSceneBoolSection::ReconstructChannelProxy::FGetInvertedBool::GetValue(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 60–63

```
62 Возвращает Bindings ? !Bindings->GetCurrentValue<bool>(InObject) : TOptional<bool>()
```

<a id="sym-1469977"></a>

## UMovieSceneBoolSection::PostEditImport

Source/Runtime/MovieScene/Private/Sections/MovieSceneBoolSection.cpp, строка 78 · function

```
void UMovieSceneBoolSection::PostEditImport()
```

AST · строки 78–83

```
80 Вызывает Super::PostEditImport()
82 Вызывает ReconstructChannelProxy()
```

<a id="sym-1469978"></a>

## UMovieSceneBoolSection::PostLoad

Source/Runtime/MovieScene/Private/Sections/MovieSceneBoolSection.cpp, строка 85 · function

```
void UMovieSceneBoolSection::PostLoad()
```

AST · строки 85–92

```
87 Если (!BoolCurve.GetDefault().IsSet() && DefaultValue_DEPRECATED)
89   Вызывает BoolCurve.SetDefault(DefaultValue_DEPRECATED)
91 Вызывает Super::PostLoad()
```

<a id="sym-1469979"></a>

## UMovieSceneHookSection::UMovieSceneHookSection

Source/Runtime/MovieScene/Private/Sections/MovieSceneHookSection.cpp, строка 11 · function

```
UMovieSceneHookSection::UMovieSceneHookSection(const FObjectInitializer & ObjInit)
```

AST · строки 11–16

```
12 Инициализирует — : Super(ObjInit)
14 Записывает в bRequiresRangedHook значение false
15 Записывает в bRequiresTriggerHooks значение false
```

<a id="sym-1469980"></a>

## UMovieSceneHookSection::ImportRangedEntity

Source/Runtime/MovieScene/Private/Sections/MovieSceneHookSection.cpp, строка 18 · function

```
void UMovieSceneHookSection::ImportRangedEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 18–30

```
20 Объявляет — using namespace UE::MovieScene;
22 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
24 Объявляет — FMovieSceneEvaluationHookComponent Hook{ this, Params.GetObjectBindingID() };
25 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(Components->EvaluationHook, Hook) .AddMutualComponents() )
```

<a id="sym-1469981"></a>

## UMovieSceneHookSection::ImportTriggerEntity

Source/Runtime/MovieScene/Private/Sections/MovieSceneHookSection.cpp, строка 32 · function

```
void UMovieSceneHookSection::ImportTriggerEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 32–64

```
34 Объявляет — using namespace UE::MovieScene;
36 Объявляет — const int32 EventIndex = static_cast<int32>(Params.EntityID);
38 Объявляет — TArrayView<const FFrameNumber> Times = GetTriggerTimes();
39 Если (!ensureMsgf(Times.IsValidIndex(EventIndex), TEXT("Attempting to import an event entity for an invalid index (Index: %d, Num: %d)"), EventIndex, Times.Num()))
41   Завершает вызов без значения
44 Объявляет — const FSequenceInstance& ThisInstance = EntityLinker->GetInstanceRegistry()->GetInstance(Params.Sequence.InstanceHandle);
45 Объявляет — const FMovieSceneContext& Context = ThisInstance.GetContext();
47 Объявляет — TOptional<FFrameTime> RootTime = Context.GetSequenceToRootSequenceTransform().TryTransformTime(Times[EventIndex], Context.GetRootToSequenceWarpCounter());
48 Если (!RootTime)
50   Завершает вызов без значения
53 Объявляет — FMovieSceneEvaluationHookEvent NewEvent;
54 Записывает в NewEvent.Hook.Interface значение this
55 Записывает в NewEvent.Hook.ObjectBindingID значение Params.GetObjectBindingID()
57 Записывает в NewEvent.RootTime значение RootTime.GetValue()
58 Записывает в NewEvent.Type значение EEvaluationHookEvent::Trigger
59 Записывает в NewEvent.SequenceID значение ThisInstance.GetSequenceID()
60 Записывает в NewEvent.TriggerIndex значение EventIndex
62 Объявляет — UMovieSceneEvaluationHookSystem* System = EntityLinker->LinkSystem<UMovieSceneEvaluationHookSystem>();
63 Вызывает System->AddEvent(ThisInstance.GetRootInstanceHandle(), NewEvent)
```

<a id="sym-1469982"></a>

## UMovieSceneHookSection::ImportEntityImpl

Source/Runtime/MovieScene/Private/Sections/MovieSceneHookSection.cpp, строка 66 · function

```
void UMovieSceneHookSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 66–78

```
68 Объявляет — using namespace UE::MovieScene;
70 Если (Params.EntityID == FMovieSceneEntityComponentFieldBuilder::InvalidEntityID)
72   Вызывает ImportRangedEntity(EntityLinker, Params, OutImportedEntity)
74 Иначе
76   Вызывает ImportTriggerEntity(EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1469983"></a>

## UMovieSceneHookSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Private/Sections/MovieSceneHookSection.cpp, строка 80 · function

```
bool UMovieSceneHookSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 80–104

```
82 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
84 Если (bRequiresTriggerHooks)
86   Объявляет — TArrayView<const FFrameNumber> Times = GetTriggerTimes();
87   Цикл — for (int32 Index = 0; Index < Times.Num(); ++Index)
89     Если (EffectiveRange.Contains(Times[Index]))
91       Объявляет — TRange<FFrameNumber> Range(Times[Index]);
92       Вызывает OutFieldBuilder->AddOneShotEntity(Range, this, Index, MetaDataIndex)
97 Если (bRequiresRangedHook)
99   Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, FMovieSceneEntityComponentFieldBuilder::InvalidEntityID);
100   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
103 Возвращает true
```

<a id="sym-1469984"></a>

## FMovieSceneSectionTimingParametersSeconds::MakeTransform

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 12 · function

```
FMovieSceneSequenceTransform FMovieSceneSectionTimingParametersSeconds::MakeTransform(const FFrameRate & OuterFrameRate,const TRange<FFrameNumber> & OuterRange,double SourceDuration,double InnerPlayRate) const
```

AST · строки 12–60

```
14 Объявляет — FMovieSceneSequenceTransform Result;
16 Вызывает check(OuterRange.HasLowerBound())
18 Если (SourceDuration <= 0)
21   Вызывает Result.Add(0, FMovieSceneTimeWarpVariant(0.0))
22   Возвращает Result
27 Вызывает AddPositionInOuterAsOffset(Result, OuterRange)
31 Вызывает AddPlayRate(Result)
32 Вызывает Result.Add(0, FMovieSceneTimeWarpVariant(InnerPlayRate))
36 Объявляет — FMovieSceneTimeWarpVariant FrameRate;
37 Вызывает FrameRate.Set(FMovieSceneTimeWarpFrameRate{ OuterFrameRate })
38 Вызывает Result.Add(0, MoveTemp(FrameRate))
40 Объявляет — const double StartTime = InnerStartOffset;
41 Объявляет — const double EndTime = SourceDuration - InnerEndOffset;
42 Объявляет — const double Duration = EndTime - StartTime;
43 Объявляет — double StartOffset = InnerStartOffset + FirstLoopStartOffset;
46 Если (PlayRate.GetType() == EMovieSceneTimeWarpType::FixedPlayRate && (PlayRate.AsFixedPlayRate() * InnerPlayRate) < 0.0)
48   Обновляет StartOffset операцией += с Duration
52 Если (!FMath::IsNearlyZero(StartOffset))
54   Вызывает AddInnerStartOffset(Result, FFrameTime::FromDecimal(StartOffset))
57 Вызывает AddLoopingOrClampingAndReverse(Result, Duration, -StartTime)
59 Возвращает Result
```

<a id="sym-1469985"></a>

## FMovieSceneSectionTimingParametersSeconds::AddOffset

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 62 · function

```
void FMovieSceneSectionTimingParametersSeconds::AddOffset(FMovieSceneSequenceTransform & Transform,const FFrameTime & Offset) const
```

AST · строки 62–65

```
64 Вызывает Transform.Add(FMovieSceneTimeTransform(Offset))
```

<a id="sym-1469986"></a>

## FMovieSceneSectionTimingParametersSeconds::AddPositionInOuterAsOffset

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 67 · function

```
void FMovieSceneSectionTimingParametersSeconds::AddPositionInOuterAsOffset(FMovieSceneSequenceTransform & Transform,const TRange<FFrameNumber> & OuterRange) const
```

AST · строки 67–78

```
69 Объявляет — const FFrameNumber Offset = -OuterRange.GetLowerBoundValue();
70 Если (bClampToOuterRange)
72   Объявляет — FMovieSceneTimeWarpVariant Clamp;
73   Вызывает Clamp.Set(FMovieSceneTimeWarpClamp{ OuterRange.Size<FFrameNumber>() })
74   Вызывает Transform.Add(Offset, MoveTemp(Clamp))
77 Вызывает Transform.Add(FMovieSceneTimeTransform(Offset))
```

<a id="sym-1469987"></a>

## FMovieSceneSectionTimingParametersSeconds::AddPlayRate

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 80 · function

```
void FMovieSceneSectionTimingParametersSeconds::AddPlayRate(FMovieSceneSequenceTransform & Transform) const
```

AST · строки 80–83

```
82 Вызывает Transform.Add(0, PlayRate.ShallowCopy())
```

<a id="sym-1469988"></a>

## FMovieSceneSectionTimingParametersSeconds::AddFrameRateConversion

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 85 · function

```
void FMovieSceneSectionTimingParametersSeconds::AddFrameRateConversion(FMovieSceneSequenceTransform & Transform,const FFrameRate & OuterFrameRate,const FFrameRate & InnerFrameRate) const
```

AST · строки 85–90

```
87 Объявляет — FMovieSceneTimeWarpVariant FrameRate;
88 Вызывает FrameRate.Set(FMovieSceneTimeWarpFrameRate{ OuterFrameRate / InnerFrameRate })
89 Вызывает Transform.Add(0, MoveTemp(FrameRate))
```

<a id="sym-1469989"></a>

## FMovieSceneSectionTimingParametersSeconds::AddInnerStartOffset

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 92 · function

```
void FMovieSceneSectionTimingParametersSeconds::AddInnerStartOffset(FMovieSceneSequenceTransform & Transform,const FFrameTime & Offset) const
```

AST · строки 92–95

```
94 Вызывает Transform.Add(FMovieSceneTimeTransform(Offset))
```

<a id="sym-1469990"></a>

## FMovieSceneSectionTimingParametersSeconds::AddLoopingOrClampingAndReverse

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 97 · function

```
void FMovieSceneSectionTimingParametersSeconds::AddLoopingOrClampingAndReverse(FMovieSceneSequenceTransform & Result,const double Duration,const double Offset) const
```

AST · строки 97–122

```
101 Если (bLoop)
104   Объявляет — FMovieSceneTimeWarpVariant Loop;
105   Вызывает Loop.Set(FMovieSceneTimeWarpLoopFloat{ static_cast<float>(Duration) })
106   Вызывает Result.Add(FFrameTime::FromDecimal(Offset), MoveTemp(Loop))
108 Иначе
108   Если (bClampToInnerRange)
111     Объявляет — FMovieSceneTimeWarpVariant Clamp;
112     Вызывает Clamp.Set(FMovieSceneTimeWarpClampFloat{ static_cast<float>(Duration) })
113     Вызывает Result.Add(FFrameTime::FromDecimal(Offset), MoveTemp(Clamp))
118 Если (bReverse)
120   Вызывает Result.Add(FMovieSceneTimeTransform(FFrameTime::FromDecimal(Duration), -1.f))
```

<a id="sym-1469991"></a>

## FMovieSceneSectionTimingParametersFrames::MakeTransform

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 124 · function

```
FMovieSceneSequenceTransform FMovieSceneSectionTimingParametersFrames::MakeTransform(const FFrameRate & OuterFrameRate,const TRange<FFrameNumber> & OuterRange,const FFrameRate & InnerFrameRate,const TRange<FFrameNumber> & InnerRange) const
```

AST · строки 124–166

```
126 Объявляет — FMovieSceneSequenceTransform Result;
128 Вызывает check(OuterRange.HasLowerBound())
129 Вызывает check(InnerRange.HasLowerBound() && InnerRange.HasUpperBound())
133 Вызывает AddPositionInOuterAsOffset(Result, OuterRange)
137 Вызывает AddPlayRate(Result)
141 Если (InnerFrameRate != OuterFrameRate)
143   Вызывает AddFrameRateConversion(Result, OuterFrameRate, InnerFrameRate)
146 Объявляет — FFrameNumber StartTime = InnerRange.GetLowerBoundValue() + InnerStartOffset;
147 Объявляет — FFrameNumber EndTime = InnerRange.GetUpperBoundValue() - InnerEndOffset;
148 Объявляет — FFrameNumber Duration = EndTime - StartTime;
150 Объявляет — FFrameNumber LoopOffset(bLoop ? FirstLoopStartOffset.Value : 0);
152 Объявляет — FFrameNumber NegativeRateOffset = 0;
153 Если (PlayRate.GetType() == EMovieSceneTimeWarpType::FixedPlayRate && PlayRate.AsFixedPlayRate() < 0.0)
155   Записывает в NegativeRateOffset значение Duration
159 Вызывает AddInnerStartOffset(Result, StartTime + LoopOffset + NegativeRateOffset)
163 Вызывает AddLoopingOrClampingAndReverse(Result, Duration, -StartTime)
165 Возвращает Result
```

<a id="sym-1469992"></a>

## FMovieSceneSectionTimingParametersFrames::AddOffset

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 168 · function

```
void FMovieSceneSectionTimingParametersFrames::AddOffset(FMovieSceneSequenceTransform & Transform,const FFrameTime & Offset) const
```

AST · строки 168–171

```
170 Вызывает Transform.Add(FMovieSceneTimeTransform(Offset))
```

<a id="sym-1469993"></a>

## FMovieSceneSectionTimingParametersFrames::AddPositionInOuterAsOffset

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 173 · function

```
void FMovieSceneSectionTimingParametersFrames::AddPositionInOuterAsOffset(FMovieSceneSequenceTransform & Transform,const TRange<FFrameNumber> & OuterRange) const
```

AST · строки 173–184

```
175 Объявляет — const FFrameNumber Offset = -OuterRange.GetLowerBoundValue();
176 Если (bClampToOuterRange)
178   Объявляет — FMovieSceneTimeWarpVariant Clamp;
179   Вызывает Clamp.Set(FMovieSceneTimeWarpClamp{ OuterRange.Size<FFrameNumber>() })
180   Вызывает Transform.Add(Offset, MoveTemp(Clamp))
183 Вызывает Transform.Add(FMovieSceneTimeTransform(Offset))
```

<a id="sym-1469994"></a>

## FMovieSceneSectionTimingParametersFrames::AddPlayRate

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 186 · function

```
void FMovieSceneSectionTimingParametersFrames::AddPlayRate(FMovieSceneSequenceTransform & Transform) const
```

AST · строки 186–189

```
188 Вызывает Transform.Add(0, PlayRate.ShallowCopy())
```

<a id="sym-1469995"></a>

## FMovieSceneSectionTimingParametersFrames::AddFrameRateConversion

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 191 · function

```
void FMovieSceneSectionTimingParametersFrames::AddFrameRateConversion(FMovieSceneSequenceTransform & Transform,const FFrameRate & OuterFrameRate,const FFrameRate & InnerFrameRate) const
```

AST · строки 191–196

```
193 Объявляет — FMovieSceneTimeWarpVariant FrameRate;
194 Вызывает FrameRate.Set(FMovieSceneTimeWarpFrameRate{ OuterFrameRate / InnerFrameRate })
195 Вызывает Transform.Add(0, MoveTemp(FrameRate))
```

<a id="sym-1469996"></a>

## FMovieSceneSectionTimingParametersFrames::AddInnerStartOffset

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 198 · function

```
void FMovieSceneSectionTimingParametersFrames::AddInnerStartOffset(FMovieSceneSequenceTransform & Transform,const FFrameTime & Offset) const
```

AST · строки 198–201

```
200 Вызывает Transform.Add(FMovieSceneTimeTransform(Offset))
```

<a id="sym-1469997"></a>

## FMovieSceneSectionTimingParametersFrames::AddLoopingOrClampingAndReverse

Source/Runtime/MovieScene/Private/Sections/MovieSceneSectionTimingParameters.cpp, строка 203 · function

```
void FMovieSceneSectionTimingParametersFrames::AddLoopingOrClampingAndReverse(FMovieSceneSequenceTransform & Result,const FFrameNumber & Duration,const FFrameNumber & Offset) const
```

AST · строки 203–225

```
205 Если (bLoop)
208   Объявляет — FMovieSceneTimeWarpVariant Loop;
209   Вызывает Loop.Set(FMovieSceneTimeWarpLoop{ Duration })
210   Вызывает Result.Add(Offset, MoveTemp(Loop))
212 Иначе
212   Если (bClampToInnerRange)
215     Объявляет — FMovieSceneTimeWarpVariant Clamp;
216     Вызывает Clamp.Set(FMovieSceneTimeWarpClamp{ Duration })
217     Вызывает Result.Add(Offset, MoveTemp(Clamp))
220 Если (bReverse)
223   Вызывает Result.Add(FMovieSceneTimeTransform(Duration, -1.f))
```

<a id="sym-1469998"></a>

## UMovieSceneSpawnSection::UMovieSceneSpawnSection

Source/Runtime/MovieScene/Private/Sections/MovieSceneSpawnSection.cpp, строка 21 · function

```
UMovieSceneSpawnSection::UMovieSceneSpawnSection(const FObjectInitializer & Init)
```

AST · строки 21–30

```
22 Инициализирует — : Super(Init)
24 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
29 Вызывает BoolCurve.SetDefault(true)
```

<a id="sym-1469999"></a>

## UMovieSceneSpawnSection::ImportEntityImpl

Source/Runtime/MovieScene/Private/Sections/MovieSceneSpawnSection.cpp, строка 32 · function

```
void UMovieSceneSpawnSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 32–41

```
34 Объявляет — using namespace UE::MovieScene;
36 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(FBuiltInComponentTypes::Get()->SpawnableBinding, Params.GetObjectBindingID()) .AddTagConditional(FBuiltInComponentTypes::Get()->Tags.OldStyleSpawnable, GetTypedOuter<UMovieScene>()->FindSpawnable(Params.GetObjectBindingID()) != nullptr) )
```

<a id="sym-1470000"></a>

## UMovieSceneSpawnSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Private/Sections/MovieSceneSpawnSection.cpp, строка 43 · function

```
bool UMovieSceneSpawnSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 43–135

```
45 Объявляет — FGuid ObjectBindingID = OutFieldBuilder->GetSharedMetaData().ObjectBindingID;
47 Объявляет — UMovieSceneSequence* ParentSequence = GetTypedOuter<UMovieSceneSequence>();
48 Объявляет — UMovieScene* ParentMovieScene = GetTypedOuter<UMovieScene>();
50 Объявляет — bool bSpawnable = false;
52 Если (ParentMovieScene && ParentSequence)
54   Если (ParentMovieScene->FindSpawnable(ObjectBindingID))
56     Записывает в bSpawnable значение true
58   Иначе
58     Если (const FMovieSceneBindingReferences* BindingReferences = ParentSequence->GetBindingReferences())
60       Если (BindingReferences)
62         Если (Algo::AnyOf(BindingReferences->GetReferences(ObjectBindingID), [](const FMovieSceneBindingReference& BindingReference) { return BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneSpawnableBindingBase>(); }))
64           Записывает в bSpawnable значение true
71 Если (!bSpawnable)
73   Возвращает true
76 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
79 Объявляет — TArrayView<const FFrameNumber> Times = BoolCurve.GetTimes();
80 Объявляет — TArrayView<const bool> Values = BoolCurve.GetValues();
82 Если (Times.Num() == 0)
84   Если (BoolCurve.GetDefault().Get(false))
87     Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, this, 0, MetaDataIndex)
89   Возвращает true
92 Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, 0);
94 Объявляет — TRangeBound<FFrameNumber> StartBound = EffectiveRange.GetLowerBound();
97 Объявляет — int32 Index = FMath::Min(StartBound.IsOpen() ? 0 : Algo::UpperBound(Times, UE::MovieScene::DiscreteInclusiveLower(StartBound)), Times.Num()-1);
99 Объявляет — bool bIsSpawned = Values[StartBound.IsOpen() ? 0 : FMath::Max(0, Algo::UpperBound(Times, UE::MovieScene::DiscreteInclusiveLower(StartBound))-1)];
100 Цикл — for ( ; Index < Times.Num(); ++Index)
102   Если (!EffectiveRange.Contains(Times[Index]))
104     Выходит из ближайшего цикла или switch — break;
107   Если (bIsSpawned != Values[Index])
109     Если (bIsSpawned)
112       Объявляет — TRange<FFrameNumber> Range(StartBound, TRangeBound<FFrameNumber>::Exclusive(Times[Index]));
113       Если (!Range.IsEmpty())
115         Вызывает OutFieldBuilder->AddPersistentEntity(Range, EntityIndex, MetaDataIndex)
119     Записывает в bIsSpawned значение Values[Index]
121     Если (bIsSpawned)
123       Записывает в StartBound значение TRangeBound<FFrameNumber>::Inclusive(Times[Index])
128 Объявляет — TRange<FFrameNumber> TailRange(StartBound, EffectiveRange.GetUpperBound());
129 Если (!TailRange.IsEmpty() && bIsSpawned)
131   Вызывает OutFieldBuilder->AddPersistentEntity(TailRange, EntityIndex, MetaDataIndex)
134 Возвращает true
```


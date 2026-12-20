# Записи 1479001–1480000

[По модулям](README.md) · [Предыдущий том](symbols-1479.md) · [Следующий том](symbols-1481.md)

<a id="sym-1479001"></a>

## UMovieScene3DPathTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DPathTrack.cpp, строка 24 · function

```
UMovieSceneSection * UMovieScene3DPathTrack::CreateNewSection()
```

AST · строки 24–27

```
26 Возвращает NewObject<UMovieScene3DPathSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479002"></a>

## UMovieScene3DPathTrack::CreateTemplateForSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DPathTrack.cpp, строка 30 · function

```
FMovieSceneEvalTemplatePtr UMovieScene3DPathTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 30–33

```
32 Возвращает FMovieScene3DPathSectionTemplate(*CastChecked<UMovieScene3DPathSection>(&InSection))
```

<a id="sym-1479003"></a>

## UMovieScene3DPathTrack::AddConstraint

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DPathTrack.cpp, строка 36 · function

```
UMovieSceneSection * UMovieScene3DPathTrack::AddConstraint(FFrameNumber KeyTime,int32 Duration,const FName SocketName,const FName ComponentName,const FMovieSceneObjectBindingID & ConstraintBindingID)
```

AST · строки 36–47

```
38 Объявляет — UMovieScene3DPathSection* NewSection = NewObject<UMovieScene3DPathSection>(this, NAME_None, RF_Transactional);
40 Вызывает NewSection->SetPathBindingID( ConstraintBindingID )
41 Вызывает NewSection->InitialPlacement( ConstraintSections, KeyTime, Duration, SupportsMultipleRows() )
44 Вызывает ConstraintSections.Add(NewSection)
46 Возвращает NewSection
```

<a id="sym-1479004"></a>

## UMovieScene3DPathTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DPathTrack.cpp, строка 51 · function

```
FText UMovieScene3DPathTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Path". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает LOCTEXT("TrackName", "Path")
```

<a id="sym-1479005"></a>

## UMovieScene3DTransformTrack::UMovieScene3DTransformTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 16 · function

```
UMovieScene3DTransformTrack::UMovieScene3DTransformTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–29

```
17 Инициализирует — : Super( ObjectInitializer )
19 Объявляет — static FName Transform("Transform");
20 Вызывает SetPropertyNameAndPath(Transform, Transform.ToString())
22 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Записывает в TrackTint значение FColor(65, 173, 164, 65)
28 Записывает в EvalOptions.bEvaluateNearestSection_DEPRECATED значение EvalOptions.bCanEvaluateNearestSection = true
```

<a id="sym-1479006"></a>

## UMovieScene3DTransformTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 31 · function

```
bool UMovieScene3DTransformTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 31–34

```
33 Возвращает SectionClass == UMovieScene3DTransformSection::StaticClass()
```

<a id="sym-1479007"></a>

## UMovieScene3DTransformTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 36 · function

```
UMovieSceneSection * UMovieScene3DTransformTrack::CreateNewSection()
```

AST · строки 36–39

```
38 Возвращает NewObject<UMovieScene3DTransformSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479008"></a>

## UMovieScene3DTransformTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 42 · function

```
FText UMovieScene3DTransformTrack::GetDisplayName() const
```

AST · строки 42–52

```
44 Объявляет — FText CustomDisplayName = Super::GetDisplayName();
46 Объявляет — static FName Transform("Transform");
47 Если (CustomDisplayName.ToString() == Transform)
49   Возвращает NSLOCTEXT("MovieScene3DTransformTrack", "DefaultLabel", "Transform")
51 Возвращает CustomDisplayName
```

<a id="sym-1479009"></a>

## UMovieScene3DTransformTrack::GetBlenderSystem

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 55 · function

```
TSubclassOf<UMovieSceneBlenderSystem> UMovieScene3DTransformTrack::GetBlenderSystem() const
```

AST · строки 55–62

```
57 Если (BlenderSystemClass == nullptr)
59   Возвращает UMovieScenePiecewiseDoubleBlenderSystem::StaticClass()
61 Возвращает BlenderSystemClass
```

<a id="sym-1479010"></a>

## UMovieScene3DTransformTrack::SetBlenderSystem

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 64 · function

```
void UMovieScene3DTransformTrack::SetBlenderSystem(TSubclassOf<UMovieSceneBlenderSystem> InBlenderSystemClass)
```

AST · строки 64–72

```
66 Если (InBlenderSystemClass == UMovieScenePiecewiseDoubleBlenderSystem::StaticClass())
68   Записывает в InBlenderSystemClass значение nullptr
71 Записывает в BlenderSystemClass значение InBlenderSystemClass
```

<a id="sym-1479011"></a>

## UMovieScene3DTransformTrack::GetSupportedBlenderSystems

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 74 · function

```
void UMovieScene3DTransformTrack::GetSupportedBlenderSystems(TArray<TSubclassOf<UMovieSceneBlenderSystem>> & OutSystemClasses) const
```

AST · строки 74–78

```
76 Вызывает OutSystemClasses.Add(UMovieSceneQuaternionBlenderSystem::StaticClass())
77 Вызывает OutSystemClasses.Add(UMovieScenePiecewiseDoubleBlenderSystem::StaticClass())
```

<a id="sym-1479012"></a>

## GetDistanceFromTo

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 82 · function

```
uint32 GetDistanceFromTo(FFrameNumber TestValue,FFrameNumber TargetValue)
```

AST · строки 82–97

```
84 Объявляет — static const int32 MaxInt = TNumericLimits<int32>::Max();
85 Если (TestValue == TargetValue)
87   Возвращает 0
89 Иначе
89   Если (TestValue > TargetValue)
91     Возвращает (uint32(TestValue.Value + MaxInt) - uint32(TargetValue.Value + MaxInt))
93   Иначе
95     Возвращает (uint32(TargetValue.Value + MaxInt) - uint32(TestValue.Value + MaxInt))
```

<a id="sym-1479013"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 99 · function

```
TArray<FTrajectoryKey> UMovieScene3DTransformTrack::GetTrajectoryData(FFrameNumber Time,int32 MaxNumDataPoints,TRange<FFrameNumber> ViewRange) const
```

AST · строки 99–342

```
101 Операция — struct FCurveKeyIterator { FCurveKeyIterator(UMovieScene3DTransformSection* InSection, FMovieSceneDoubleChannel* InChannel, FName InChannelName, FFrameNumber StartTime, TRange<FFrameNumber> ViewRange) : Section(InSection), Channel(InChannel->GetData()), ChannelName(InChannelName), SectionRange(TRange<FFrameNumber>::Intersection(ViewRange, InSection->GetRange())), CurrentIndex(INDEX_NONE) { TArrayView<const FFrameNumber> Times = Channel.GetTimes(); CurrentIndex = Algo::LowerBound(Times, StartTime); bIsLowerBound = false; bIsUpperBound = CurrentIndex == Times.Num() && SectionRange.GetUpperBound().IsClosed(); } bool IsValid() const { return Channel.GetTimes().IsValidIndex(CurrentIndex); } FFrameNumber GetCurrentKeyTime() const { return Channel.GetTimes()[CurrentIndex]; } FCurveKeyIterator& operator--() { TArrayView<const FFrameNumber> Times = Channel.GetTimes(); if (bIsLowerBound) { bIsLowerBound = false; CurrentIndex = INDEX_NONE; } else { if (bIsUpperBound) { bIsUpperBound = false; CurrentIndex = Algo::LowerBound(Times, SectionRange.GetUpperBoundValue()) - 1; } else { --CurrentIndex; } bIsLowerBound = SectionRange.GetLowerBound().IsClosed() && (!Times.IsValidIndex(CurrentIndex) || !SectionRange.Contains(Channel.GetTimes()[CurrentIndex]) ); } return *this; } FCurveKeyIterator& operator++() { TArrayView<const FFrameNumber> Times = Channel.GetTimes(); if (bIsUpperBound) { bIsUpperBound = false; CurrentIndex = INDEX_NONE; } else { if (bIsLowerBound) { bIsLowerBound = false; CurrentIndex = Algo::UpperBound(Times, SectionRange.GetLowerBoundValue()); } else { ++CurrentIndex; } bIsUpperBound = SectionRange.GetUpperBound().IsClosed() && (!Times.IsValidIndex(CurrentIndex) || !SectionRange.Contains(Times[CurrentIndex]) ); } return *this; } explicit operator bool() const { TArrayView<const FFrameNumber> Times = Channel.GetTimes(); return ( bIsLowerBound || bIsUpperBound ) || ( Times.IsValidIndex(CurrentIndex) && SectionRange.Contains(Times[CurrentIndex]) ); } FFrameNumber GetTime() const { return bIsLowerBound ? SectionRange.GetLowerBoundValue() : bIsUpperBound ? SectionRange.GetUpperBoundValue() : Channel.GetTimes()[CurrentIndex]; } ERichCurveInterpMode GetInterpMode() const { return ( bIsLowerBound || bIsUpperBound ) ? RCIM_None : Channel.GetValues()[CurrentIndex].InterpMode.GetValue(); } UMovieScene3DTransformSection* GetSection() const { return Section; } FName GetChannelName() const { return ChannelName; } TOptional<FKeyHandle> GetKeyHandle() { return CurrentIndex == INDEX_NONE ? TOptional<FKeyHandle>() : Channel.GetHandle(CurrentIndex); } private: UMovieScene3DTransformSection* Section; TMovieSceneChannelData<FMovieSceneDoubleValue> Channel; FName ChannelName; TRange<FFrameNumber> SectionRange; int32 CurrentIndex; bool bIsUpperBound, bIsLowerBound; }
215 Объявляет — TArray<FCurveKeyIterator> ForwardIters;
216 Объявляет — TArray<FCurveKeyIterator> BackwardIters;
218 Перебор — for (UMovieSceneSection* Section : Sections)
220   Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(Section);
221   Если (TransformSection && MovieSceneHelpers::IsSectionKeyable(TransformSection))
223     Объявляет — FMovieSceneChannelProxy& SectionChannelProxy = TransformSection->GetChannelProxy();
224     Объявляет — TMovieSceneChannelHandle<FMovieSceneDoubleChannel> ChannelHandles[] = { SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Location.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Location.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Location.Z"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Rotation.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Rotation.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Rotation.Z"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Scale.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Scale.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Scale.Z") };
236     Если (ChannelHandles[0].Get())
238       Вызывает ForwardIters.Emplace(TransformSection, ChannelHandles[0].Get(), TEXT("Location.X"), Time, ViewRange)
239       Вызывает BackwardIters.Emplace(TransformSection, ChannelHandles[0].Get(), TEXT("Location.X"), Time, ViewRange)
241     Если (ChannelHandles[1].Get())
243       Вызывает ForwardIters.Emplace(TransformSection, ChannelHandles[1].Get(), TEXT("Location.Y"), Time, ViewRange)
244       Вызывает BackwardIters.Emplace(TransformSection, ChannelHandles[1].Get(), TEXT("Location.Y"), Time, ViewRange)
246     Если (ChannelHandles[2].Get())
248       Вызывает ForwardIters.Emplace(TransformSection, ChannelHandles[2].Get(), TEXT("Location.Z"), Time, ViewRange)
249       Вызывает BackwardIters.Emplace(TransformSection, ChannelHandles[2].Get(), TEXT("Location.Z"), Time, ViewRange)
251     Если (ChannelHandles[3].Get())
253       Вызывает ForwardIters.Emplace(TransformSection, ChannelHandles[3].Get(), TEXT("Rotation.X"), Time, ViewRange)
254       Вызывает BackwardIters.Emplace(TransformSection, ChannelHandles[3].Get(), TEXT("Rotation.X"), Time, ViewRange)
256     Если (ChannelHandles[4].Get())
258       Вызывает ForwardIters.Emplace(TransformSection, ChannelHandles[4].Get(), TEXT("Rotation.Y"), Time, ViewRange)
259       Вызывает BackwardIters.Emplace(TransformSection, ChannelHandles[4].Get(), TEXT("Rotation.Y"), Time, ViewRange)
261     Если (ChannelHandles[5].Get())
263       Вызывает ForwardIters.Emplace(TransformSection, ChannelHandles[5].Get(), TEXT("Rotation.Z"), Time, ViewRange)
264       Вызывает BackwardIters.Emplace(TransformSection, ChannelHandles[5].Get(), TEXT("Rotation.Z"), Time, ViewRange)
269 Объявляет — auto HasAnyValidIterators = [](const FCurveKeyIterator& It) { return bool(It); };
274 Объявляет — TArray<FTrajectoryKey> Result;
275 Цикл с условием — while (ForwardIters.ContainsByPredicate(HasAnyValidIterators) || BackwardIters.ContainsByPredicate(HasAnyValidIterators))
277   Если (MaxNumDataPoints != 0 && Result.Num() >= MaxNumDataPoints)
279     Выходит из ближайшего цикла или switch — break;
282   Объявляет — uint32 ClosestDistance = -1;
283   Объявляет — TOptional<FFrameNumber> ClosestTime;
286   Перебор — for (const FCurveKeyIterator& Fwd : ForwardIters)
288     Если (Fwd && ( !ClosestTime.IsSet() || GetDistanceFromTo(Fwd.GetTime(), Time) < ClosestDistance ) )
290       Записывает в ClosestTime значение Fwd.GetTime()
291       Записывает в ClosestDistance значение GetDistanceFromTo(Fwd.GetTime(), Time)
294   Перебор — for (const FCurveKeyIterator& Bck : BackwardIters)
296     Если (Bck && ( !ClosestTime.IsSet() || GetDistanceFromTo(Bck.GetTime(), Time) < ClosestDistance ) )
298       Записывает в ClosestTime значение Bck.GetTime()
299       Записывает в ClosestDistance значение GetDistanceFromTo(Bck.GetTime(), Time)
304   Объявляет — FTrajectoryKey& NewKey = Result[Result.Emplace(ClosestTime.GetValue())];
305   Перебор — for (FCurveKeyIterator& Fwd : ForwardIters)
307     Если (Fwd && Fwd.GetTime() == NewKey.Time)
309       Если (Fwd.IsValid())
312         Вызывает NewKey.KeyData.Emplace(Fwd.GetSection(), Fwd.GetKeyHandle(), Fwd.GetInterpMode(), Fwd.GetChannelName())
315       Операция — ++Fwd
319   Перебор — for (FCurveKeyIterator& Bck : BackwardIters)
321     Если (Bck && Bck.GetTime() == NewKey.Time)
323       Если (Bck.IsValid())
326         Вызывает NewKey.KeyData.Emplace(Bck.GetSection(), Bck.GetKeyHandle(), Bck.GetInterpMode(), Bck.GetChannelName())
329       Операция — --Bck
334 Вызывает Result.Sort( [](const FTrajectoryKey& A, const FTrajectoryKey& B) { return A.Time < B.Time; } )
341 Возвращает Result
```

<a id="sym-1479014"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::FCurveKeyIterator

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 103 · function

```
UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::FCurveKeyIterator(UMovieScene3DTransformSection * InSection,FMovieSceneDoubleChannel * InChannel,FName InChannelName,FFrameNumber StartTime,TRange<FFrameNumber> ViewRange)
```

AST · строки 103–111

```
104 Инициализирует — : Section(InSection), Channel(InChannel->GetData()), ChannelName(InChannelName), SectionRange(TRange<FFrameNumber>::Intersection(ViewRange, InSection->GetRange())), CurrentIndex(INDEX_NONE)
106 Объявляет — TArrayView<const FFrameNumber> Times = Channel.GetTimes();
107 Записывает в CurrentIndex значение Algo::LowerBound(Times, StartTime)
109 Записывает в bIsLowerBound значение false
110 Записывает в bIsUpperBound значение CurrentIndex == Times.Num() && SectionRange.GetUpperBound().IsClosed()
```

<a id="sym-1479015"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::IsValid

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 113 · function

```
bool UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::IsValid() const
```

AST · строки 113–116

```
115 Возвращает Channel.GetTimes().IsValidIndex(CurrentIndex)
```

<a id="sym-1479016"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetCurrentKeyTime

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 118 · function

```
FFrameNumber UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetCurrentKeyTime() const
```

AST · строки 118–121

```
120 Возвращает Channel.GetTimes()[CurrentIndex]
```

<a id="sym-1479017"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::operator --

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 123 · function

```
FCurveKeyIterator & UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::operator --()
```

Границы Ctags · строки 123–147

```
125 Объявляет — TArrayView<const FFrameNumber> Times = Channel.GetTimes();
127 Если (bIsLowerBound)
129   Записывает в bIsLowerBound значение false
130   Записывает в CurrentIndex значение INDEX_NONE
132 Иначе
134   Если (bIsUpperBound)
136     Записывает в bIsUpperBound значение false
137     Записывает в CurrentIndex значение Algo::LowerBound(Times, SectionRange.GetUpperBoundValue()) - 1
139   Иначе
141     Операция — --CurrentIndex
144   Записывает в bIsLowerBound значение SectionRange.GetLowerBound().IsClosed() && (!Times.IsValidIndex(CurrentIndex) || !SectionRange.Contains(Channel.GetTimes()[CurrentIndex]) )
146 Возвращает *this
```

<a id="sym-1479018"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::operator ++

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 149 · function

```
FCurveKeyIterator & UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::operator ++()
```

Границы Ctags · строки 149–173

```
151 Объявляет — TArrayView<const FFrameNumber> Times = Channel.GetTimes();
153 Если (bIsUpperBound)
155   Записывает в bIsUpperBound значение false
156   Записывает в CurrentIndex значение INDEX_NONE
158 Иначе
160   Если (bIsLowerBound)
162     Записывает в bIsLowerBound значение false
163     Записывает в CurrentIndex значение Algo::UpperBound(Times, SectionRange.GetLowerBoundValue())
165   Иначе
167     Операция — ++CurrentIndex
170   Записывает в bIsUpperBound значение SectionRange.GetUpperBound().IsClosed() && (!Times.IsValidIndex(CurrentIndex) || !SectionRange.Contains(Times[CurrentIndex]) )
172 Возвращает *this
```

<a id="sym-1479019"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::operator bool

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 175 · function

```
UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::operator bool() const
```

Границы Ctags · строки 175–179

```
177 Объявляет — TArrayView<const FFrameNumber> Times = Channel.GetTimes();
178 Возвращает ( bIsLowerBound || bIsUpperBound ) || ( Times.IsValidIndex(CurrentIndex) && SectionRange.Contains(Times[CurrentIndex]) )
```

<a id="sym-1479020"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetTime

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 181 · function

```
FFrameNumber UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetTime() const
```

AST · строки 181–184

```
183 Возвращает bIsLowerBound ? SectionRange.GetLowerBoundValue() : bIsUpperBound ? SectionRange.GetUpperBoundValue() : Channel.GetTimes()[CurrentIndex]
```

<a id="sym-1479021"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetInterpMode

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 186 · function

```
ERichCurveInterpMode UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetInterpMode() const
```

AST · строки 186–189

```
188 Возвращает ( bIsLowerBound || bIsUpperBound ) ? RCIM_None : Channel.GetValues()[CurrentIndex].InterpMode.GetValue()
```

<a id="sym-1479022"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 191 · function

```
UMovieScene3DTransformSection * UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetSection() const
```

AST · строки 191–194

```
193 Возвращает Section
```

<a id="sym-1479023"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetChannelName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 196 · function

```
FName UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetChannelName() const
```

AST · строки 196–199

```
198 Возвращает ChannelName
```

<a id="sym-1479024"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetKeyHandle

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 201 · function

```
TOptional<FKeyHandle> UMovieScene3DTransformTrack::GetTrajectoryData::FCurveKeyIterator::GetKeyHandle()
```

AST · строки 201–204

```
203 Возвращает CurrentIndex == INDEX_NONE ? TOptional<FKeyHandle>() : Channel.GetHandle(CurrentIndex)
```

<a id="sym-1479025"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::__anon5fd166c50102

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 270 · function

```
UMovieScene3DTransformTrack::GetTrajectoryData::__anon5fd166c50102(const FCurveKeyIterator& It)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — []
271 Возвращает bool(It)
```

<a id="sym-1479026"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData::__anon5fd166c50202

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 336 · function

```
UMovieScene3DTransformTrack::GetTrajectoryData::__anon5fd166c50202(const FTrajectoryKey& A, const FTrajectoryKey& B)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — []
337 Возвращает A.Time < B.Time
```

<a id="sym-1479027"></a>

## UMovieScene3DTransformTrack::GetLabelColor

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScene3DTransformTrack.cpp, строка 344 · function

```
FSlateColor UMovieScene3DTransformTrack::GetLabelColor(const FMovieSceneLabelParams & LabelParams) const
```

AST · строки 344–347

```
346 Возвращает LabelParams.bIsDimmed ? FSlateColor::UseSubduedForeground() : FSlateColor::UseForeground()
```

<a id="sym-1479028"></a>

## UMovieSceneActorReferenceTrack::UMovieSceneActorReferenceTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneActorReferenceTrack.cpp, строка 9 · function

```
UMovieSceneActorReferenceTrack::UMovieSceneActorReferenceTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–11

```
10 Инициализирует — : Super( ObjectInitializer )
11 Пустое тело функции.
```

<a id="sym-1479029"></a>

## UMovieSceneActorReferenceTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneActorReferenceTrack.cpp, строка 13 · function

```
bool UMovieSceneActorReferenceTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 13–16

```
15 Возвращает SectionClass == UMovieSceneActorReferenceSection::StaticClass()
```

<a id="sym-1479030"></a>

## UMovieSceneActorReferenceTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneActorReferenceTrack.cpp, строка 18 · function

```
UMovieSceneSection * UMovieSceneActorReferenceTrack::CreateNewSection()
```

AST · строки 18–21

```
20 Возвращает NewObject<UMovieSceneActorReferenceSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479031"></a>

## UMovieSceneAudioTrack::UMovieSceneAudioTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 20 · function

```
UMovieSceneAudioTrack::UMovieSceneAudioTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–30

```
21 Инициализирует — : Super( ObjectInitializer )
23 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Записывает в TrackTint значение FColor(93, 95, 136)
26   Записывает в RowHeight значение 50
29 Записывает в bAutoExpandToKeyframes значение false
```

<a id="sym-1479032"></a>

## UMovieSceneAudioTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 32 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneAudioTrack::GetAllSections() const
```

Границы Ctags · строки 32–35

```
34 Возвращает AudioSections
```

<a id="sym-1479033"></a>

## UMovieSceneAudioTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 38 · function

```
bool UMovieSceneAudioTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-1479034"></a>

## UMovieSceneAudioTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 43 · function

```
bool UMovieSceneAudioTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 43–46

```
45 Возвращает SectionClass == UMovieSceneAudioSection::StaticClass()
```

<a id="sym-1479035"></a>

## UMovieSceneAudioTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 48 · function

```
void UMovieSceneAudioTrack::RemoveAllAnimationData()
```

Передаёт управление AudioSections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает AudioSections.Empty()
```

<a id="sym-1479036"></a>

## UMovieSceneAudioTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 54 · function

```
bool UMovieSceneAudioTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат AudioSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает AudioSections.Contains(&Section)
```

<a id="sym-1479037"></a>

## UMovieSceneAudioTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 60 · function

```
void UMovieSceneAudioTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление AudioSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает AudioSections.Add(&Section)
```

<a id="sym-1479038"></a>

## UMovieSceneAudioTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 66 · function

```
void UMovieSceneAudioTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление AudioSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает AudioSections.Remove(&Section)
```

<a id="sym-1479039"></a>

## UMovieSceneAudioTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 72 · function

```
void UMovieSceneAudioTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление AudioSections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает AudioSections.RemoveAt(SectionIndex)
```

<a id="sym-1479040"></a>

## UMovieSceneAudioTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 78 · function

```
bool UMovieSceneAudioTrack::IsEmpty() const
```

AST · строки 78–81

```
80 Возвращает AudioSections.Num() == 0
```

<a id="sym-1479041"></a>

## UMovieSceneAudioTrack::GetCompatibleUserDecorationsImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 84 · function

```
void UMovieSceneAudioTrack::GetCompatibleUserDecorationsImpl(TSet<UClass * > & OutClasses) const
```

AST · строки 84–87

```
86 Вызывает OutClasses.Add(UMovieSceneSectionAnchorsDecoration::StaticClass())
```

<a id="sym-1479042"></a>

## UMovieSceneAudioTrack::AddNewSoundOnRow

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 90 · function

```
UMovieSceneSection * UMovieSceneAudioTrack::AddNewSoundOnRow(USoundBase * Sound,FFrameNumber Time,int32 RowIndex)
```

AST · строки 90–149

```
92 Вызывает check(Sound)
94 Объявляет — FFrameRate FrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
99 Объявляет — FFrameTime DurationToUse = 1.f * FrameRate;
101 Объявляет — const float SoundDuration = MovieSceneHelpers::GetSoundDuration(Sound);
102 Если (SoundDuration != INDEFINITELY_LOOPING_DURATION && SoundDuration > 0)
104   Записывает в DurationToUse значение SoundDuration * FrameRate
108 Объявляет — UMovieSceneAudioSection* NewSection = Cast<UMovieSceneAudioSection>(CreateNewSection());
109 Вызывает NewSection->InitialPlacementOnRow( AudioSections, Time, DurationToUse.FrameNumber.Value, RowIndex )
110 Вызывает NewSection->SetSound(Sound)
112 Ветка препроцессора — #if WITH_EDITORONLY_DATA
116   Объявляет — TOptional<FSoundWaveTimecodeInfo> TimecodeInfo;
117   Если (const USoundWave* SoundWave = Cast<USoundWave>(Sound))
119     Записывает в TimecodeInfo значение SoundWave->GetTimecodeInfo()
122   Если (TimecodeInfo.IsSet())
124     Объявляет — const double NumSecondsSinceMidnight = TimecodeInfo->GetNumSecondsSinceMidnight();
125     Объявляет — const FTimecode Timecode(NumSecondsSinceMidnight, TimecodeInfo->TimecodeRate, TimecodeInfo->bTimecodeIsDropFrame, /* InbRollover = */ true);
127     Записывает в NewSection->TimecodeSource значение FMovieSceneTimecodeSource(Timecode)
129   Иначе
131     Объявляет — const TOptional<FSoundTimecodeOffset> TimecodeOffset = Sound->GetTimecodeOffset();
132     Если (TimecodeOffset.IsSet())
134       Объявляет — const double NumSecondsSinceMidnight = TimecodeOffset->NumOfSecondsSinceMidnight;
138       Объявляет — const FFrameRate DisplayRate = GetTypedOuter<UMovieScene>()->GetDisplayRate();
139       Объявляет — const FTimecode Timecode(NumSecondsSinceMidnight, DisplayRate, /* InbRollover = */ true);
141       Записывает в NewSection->TimecodeSource значение FMovieSceneTimecodeSource(Timecode)
146 Вызывает AudioSections.Add(NewSection)
148 Возвращает NewSection
```

<a id="sym-1479043"></a>

## UMovieSceneAudioTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 151 · function

```
UMovieSceneSection * UMovieSceneAudioTrack::CreateNewSection()
```

AST · строки 151–154

```
153 Возвращает NewObject<UMovieSceneAudioSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479044"></a>

## UMovieSceneAudioTrack::PostRename

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneAudioTrack.cpp, строка 156 · function

```
void UMovieSceneAudioTrack::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 156–168

```
158 Вызывает Super::PostRename(OldOuter, OldName)
161 Перебор — for (TObjectPtr<UMovieSceneSection>& Section : AudioSections)
163   Если (UMovieSceneAudioSection* AudioSection = Cast<UMovieSceneAudioSection>(Section.Get()))
165     Вызывает AudioSection->CacheChannelProxy()
```

<a id="sym-1479045"></a>

## UMovieSceneBoolTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneBoolTrack.cpp, строка 27 · function

```
bool UMovieSceneBoolTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 27–30

```
29 Возвращает SectionClass == UMovieSceneBoolSection::StaticClass()
```

<a id="sym-1479046"></a>

## UMovieSceneBoolTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneBoolTrack.cpp, строка 32 · function

```
UMovieSceneSection * UMovieSceneBoolTrack::CreateNewSection()
```

AST · строки 32–35

```
34 Возвращает NewObject<UMovieSceneBoolSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479047"></a>

## UMovieSceneBoolTrack::CreateTemplateForSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneBoolTrack.cpp, строка 38 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneBoolTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 38–45

```
40 Если (UE::MovieScene::GCompileBooleanPropertyLegacyTemplate)
42   Возвращает FMovieSceneBoolPropertySectionTemplate(*CastChecked<const UMovieSceneBoolSection>(&InSection), *this)
44 Возвращает FMovieSceneEvalTemplatePtr()
```

<a id="sym-1479048"></a>

## UMovieSceneBoolTrack::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneBoolTrack.cpp, строка 47 · function

```
void UMovieSceneBoolTrack::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 47–79

```
49 Объявляет — using namespace UE::MovieScene;
51 Если (GBooleanPropertyLegacyTemplate)
53   Завершает вызов без значения
56 Объявляет — const int32 SectionIndex = static_cast<int32>(Params.EntityID);
58 Объявляет — UMovieSceneBoolSection* BoolSection = CastChecked<UMovieSceneBoolSection>(Sections[SectionIndex]);
60 Если (!BoolSection->GetChannel().HasAnyData())
62   Завершает вызов без значения
65 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
66 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
70 Объявляет — FEntityImportParams SectionParams = Params;
71 Записывает в SectionParams.EntityID значение 0
73 Вызывает FPropertyTrackEntityImportHelper(TracksComponents->Bool) .Add(Components->BoolChannel, &BoolSection->GetChannel()) .Add(Components->BlenderType, UMovieScenePiecewiseBoolBlenderSystem::StaticClass()) .Commit(BoolSection, SectionParams, OutImportedEntity)
78 Вызывает BoolSection->BuildDefaultComponents(EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1479049"></a>

## UMovieSceneBoolTrack::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneBoolTrack.cpp, строка 81 · function

```
bool UMovieSceneBoolTrack::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & InEffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 81–116

```
83 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : GetEvaluationField().Entries)
85   Если (Entry.Section && IsRowEvalDisabled(Entry.Section->GetRowIndex()))
87     Переходит к следующей итерации — continue;
91   Объявляет — TRange<FFrameNumber> EffectiveRange = TRange<FFrameNumber>::Intersection(InEffectiveRange, Entry.Range);
92   Если (!EffectiveRange.IsEmpty())
94     Объявляет — const int32 SectionIndex = Algo::IndexOf(Sections, Entry.Section);
95     Если (SectionIndex == INDEX_NONE)
97       Переходит к следующей итерации — continue;
100     Объявляет — FMovieSceneEvaluationFieldEntityMetaData MetaData = InMetaData;
102     Записывает в MetaData.ForcedTime значение Entry.ForcedTime
103     Записывает в MetaData.Flags значение Entry.Flags
104     Записывает в MetaData.bEvaluateInSequencePreRoll значение EvalOptions.bEvaluateInPreroll
105     Записывает в MetaData.bEvaluateInSequencePostRoll значение EvalOptions.bEvaluateInPostroll
106     Записывает в MetaData.Condition значение MovieSceneHelpers::GetSequenceCondition(this, Entry.Section, true)
108     Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, static_cast<uint32>(SectionIndex));
109     Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(MetaData);
111     Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
115 Возвращает true
```

<a id="sym-1479050"></a>

## UMovieSceneByteTrack::UMovieSceneByteTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneByteTrack.cpp, строка 8 · function

```
UMovieSceneByteTrack::UMovieSceneByteTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super( ObjectInitializer )
10 Пустое тело функции.
```

<a id="sym-1479051"></a>

## UMovieSceneByteTrack::PostLoad

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneByteTrack.cpp, строка 13 · function

```
void UMovieSceneByteTrack::PostLoad()
```

AST · строки 13–18

```
15 Вызывает Super::PostLoad()
17 Вызывает SetEnum(Enum)
```

<a id="sym-1479052"></a>

## UMovieSceneByteTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneByteTrack.cpp, строка 20 · function

```
bool UMovieSceneByteTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 20–23

```
22 Возвращает SectionClass == UMovieSceneByteSection::StaticClass()
```

<a id="sym-1479053"></a>

## UMovieSceneByteTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneByteTrack.cpp, строка 25 · function

```
UMovieSceneSection * UMovieSceneByteTrack::CreateNewSection()
```

AST · строки 25–30

```
27 Объявляет — UMovieSceneByteSection* NewByteSection = NewObject<UMovieSceneByteSection>(this, NAME_None, RF_Transactional);
28 Вызывает NewByteSection->ByteCurve.SetEnum(Enum)
29 Возвращает NewByteSection
```

<a id="sym-1479054"></a>

## UMovieSceneByteTrack::SetEnum

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneByteTrack.cpp, строка 32 · function

```
void UMovieSceneByteTrack::SetEnum(UEnum * InEnum)
```

AST · строки 32–42

```
34 Записывает в Enum значение InEnum
35 Перебор — for (UMovieSceneSection* Section : Sections)
37   Если (UMovieSceneByteSection* ByteSection = Cast<UMovieSceneByteSection>(Section))
39     Вызывает ByteSection->ByteCurve.SetEnum(Enum)
```

<a id="sym-1479055"></a>

## UMovieSceneByteTrack::GetEnum

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneByteTrack.cpp, строка 45 · function

```
UEnum * UMovieSceneByteTrack::GetEnum() const
```

AST · строки 45–48

```
47 Возвращает Enum
```

<a id="sym-1479056"></a>

## UMovieSceneCVarTrack::UMovieSceneCVarTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 13 · function

```
UMovieSceneCVarTrack::UMovieSceneCVarTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–24

```
14 Инициализирует — : Super( ObjectInitializer )
16 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17   Записывает в TrackTint значение FColor(23, 89, 145, 65)
22 Записывает в EvalOptions.bEvaluateInPreroll значение EvalOptions.bEvaluateInPostroll = false
```

<a id="sym-1479057"></a>

## UMovieSceneCVarTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 29 · function

```
void UMovieSceneCVarTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 29–37

```
31 Если (UMovieSceneCVarSection* CVarSection = Cast<UMovieSceneCVarSection>(&Section))
33   Вызывает Sections.Add(CVarSection)
```

<a id="sym-1479058"></a>

## UMovieSceneCVarTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 39 · function

```
bool UMovieSceneCVarTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 39–42

```
41 Возвращает SectionClass == UMovieSceneCVarSection::StaticClass()
```

<a id="sym-1479059"></a>

## UMovieSceneCVarTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 44 · function

```
UMovieSceneSection * UMovieSceneCVarTrack::CreateNewSection()
```

AST · строки 44–47

```
46 Возвращает NewObject<UMovieSceneCVarSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479060"></a>

## UMovieSceneCVarTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 49 · function

```
bool UMovieSceneCVarTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-1479061"></a>

## UMovieSceneCVarTrack::SupportsEasing

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 54 · function

```
EMovieSceneTrackEasingSupportFlags UMovieSceneCVarTrack::SupportsEasing(FMovieSceneSupportsEasingParams & Params) const
```

AST · строки 54–57

```
56 Возвращает EMovieSceneTrackEasingSupportFlags::None
```

<a id="sym-1479062"></a>

## UMovieSceneCVarTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 59 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneCVarTrack::GetAllSections() const
```

Границы Ctags · строки 59–62

```
61 Возвращает Sections
```

<a id="sym-1479063"></a>

## UMovieSceneCVarTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 64 · function

```
bool UMovieSceneCVarTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479064"></a>

## UMovieSceneCVarTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 70 · function

```
bool UMovieSceneCVarTrack::IsEmpty() const
```

AST · строки 70–73

```
72 Возвращает Sections.Num() == 0
```

<a id="sym-1479065"></a>

## UMovieSceneCVarTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 75 · function

```
void UMovieSceneCVarTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает Sections.Remove(&Section)
```

<a id="sym-1479066"></a>

## UMovieSceneCVarTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 80 · function

```
void UMovieSceneCVarTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 80–85

```
82 Объявляет — UMovieSceneSection* SectionToDelete = Sections[SectionIndex];
83 Вызывает Sections.RemoveAt(SectionIndex)
84 Вызывает MovieSceneHelpers::SortConsecutiveSections(MutableView(Sections))
```

<a id="sym-1479067"></a>

## UMovieSceneCVarTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 87 · function

```
void UMovieSceneCVarTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает Sections.Empty()
```

<a id="sym-1479068"></a>

## UMovieSceneCVarTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCVarTrack.cpp, строка 93 · function

```
FText UMovieSceneCVarTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Console Variable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает LOCTEXT("TrackName", "Console Variable")
```

<a id="sym-1479069"></a>

## UMovieSceneCameraCutTrack::UMovieSceneCameraCutTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 19 · function

```
UMovieSceneCameraCutTrack::UMovieSceneCameraCutTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–32

```
20 Инициализирует — : Super( ObjectInitializer ) , bCanBlend(false) , bAutoArrangeSections(true)
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Записывает в TrackTint значение FColor(120, 120, 120, 65)
29 Записывает в EvalOptions.bEvaluateInPreroll значение EvalOptions.bEvaluateInPostroll = false
31 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
```

<a id="sym-1479070"></a>

## UMovieSceneCameraCutTrack::AddNewCameraCut

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 34 · function

```
UMovieSceneCameraCutSection * UMovieSceneCameraCutTrack::AddNewCameraCut(const FMovieSceneObjectBindingID & CameraBindingID,FFrameNumber StartTime)
```

AST · строки 34–73

```
36 Вызывает Modify()
38 Объявляет — FFrameNumber NewSectionEndTime = FindEndTimeForCameraCut(StartTime);
41 Объявляет — UMovieSceneCameraCutSection* ExistingSection = nullptr;
42 Перебор — for (auto Section : Sections)
44   Если (Section->HasStartFrame() && Section->HasEndFrame() && Section->GetInclusiveStartFrame() == StartTime && Section->GetExclusiveEndFrame() == NewSectionEndTime)
46     Записывает в ExistingSection значение Cast<UMovieSceneCameraCutSection>(Section)
47     Выходит из ближайшего цикла или switch — break;
51 Объявляет — UMovieSceneCameraCutSection* NewSection = ExistingSection;
52 Если (ExistingSection != nullptr)
54   Вызывает ExistingSection->Modify()
55   Вызывает ExistingSection->SetCameraBindingID(CameraBindingID)
57 Иначе
59   Записывает в NewSection значение NewObject<UMovieSceneCameraCutSection>(this, NAME_None, RF_Transactional)
60   Вызывает NewSection->SetRange(TRange<FFrameNumber>(StartTime, NewSectionEndTime))
61   Вызывает NewSection->SetCameraBindingID(CameraBindingID)
63   Вызывает AddSection(*NewSection)
67 Вызывает MovieSceneHelpers::SortConsecutiveSections(MutableView(Sections))
70 Вызывает AutoArrangeSectionsIfNeeded(*NewSection, false)
72 Возвращает NewSection
```

<a id="sym-1479071"></a>

## UMovieSceneCameraCutTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 79 · function

```
void UMovieSceneCameraCutTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 79–85

```
81 Если (UMovieSceneCameraCutSection* CutSection = Cast<UMovieSceneCameraCutSection>(&Section))
83   Вызывает Sections.Add(CutSection)
```

<a id="sym-1479072"></a>

## UMovieSceneCameraCutTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 87 · function

```
bool UMovieSceneCameraCutTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 87–90

```
89 Возвращает SectionClass == UMovieSceneCameraCutSection::StaticClass()
```

<a id="sym-1479073"></a>

## UMovieSceneCameraCutTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 92 · function

```
UMovieSceneSection * UMovieSceneCameraCutTrack::CreateNewSection()
```

AST · строки 92–95

```
94 Возвращает NewObject<UMovieSceneCameraCutSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479074"></a>

## UMovieSceneCameraCutTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 97 · function

```
bool UMovieSceneCameraCutTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–100

```
99 Возвращает true
```

<a id="sym-1479075"></a>

## UMovieSceneCameraCutTrack::SupportsEasing

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 102 · function

```
EMovieSceneTrackEasingSupportFlags UMovieSceneCameraCutTrack::SupportsEasing(FMovieSceneSupportsEasingParams & Params) const
```

AST · строки 102–188

```
104 Если (!bCanBlend)
106   Возвращает EMovieSceneTrackEasingSupportFlags::None
108 Если (Params.ForSection != nullptr)
110   Объявляет — const int32 NumSections = Sections.Num();
111   Если (NumSections == 1)
113     Возвращает EMovieSceneTrackEasingSupportFlags::AutomaticEasing | EMovieSceneTrackEasingSupportFlags::ManualEasing
115   Иначе
115     Если (NumSections > 1 && IsAutoManagingSections())
118       Объявляет — int32 EdgeSections[2] = { 0, NumSections - 1 };
119       Объявляет — TRange<FFrameNumber> EdgeRanges[2] = { Sections[0]->GetTrueRange(), Sections[NumSections - 1]->GetTrueRange() };
120       Объявляет — const TRange<FFrameNumber> ForSectionRange = Params.ForSection->GetTrueRange();
121       Цикл — for (int32 Index = 0; Index < NumSections; ++Index)
123         Объявляет — const UMovieSceneSection* Section(Sections[Index]);
124         Объявляет — const TRange<FFrameNumber> SectionRange(Section->GetTrueRange());
125         Если (Section != Params.ForSection && SectionRange.Contains(ForSectionRange))
127           Возвращает EMovieSceneTrackEasingSupportFlags::None
130         Если (EdgeRanges[0].HasLowerBound())
132           Если (!SectionRange.HasLowerBound() || SectionRange.GetLowerBoundValue() < EdgeRanges[0].GetLowerBoundValue())
134             Записывает в EdgeSections[0] значение Index
135             Записывает в EdgeRanges[0] значение SectionRange
138         Если (EdgeRanges[1].HasUpperBound())
140           Если (!SectionRange.HasUpperBound() || SectionRange.GetUpperBoundValue() > EdgeRanges[1].GetUpperBoundValue())
142             Записывает в EdgeSections[1] значение Index
143             Записывает в EdgeRanges[1] значение SectionRange
149       Объявляет — EMovieSceneTrackEasingSupportFlags Flags = EMovieSceneTrackEasingSupportFlags::AutomaticEasing;
150       Если (Params.ForSection == Sections[EdgeSections[0]])
152         Обновляет Flags операцией |= с EMovieSceneTrackEasingSupportFlags::ManualEaseIn
154       Если (Params.ForSection == Sections[EdgeSections[1]])
156         Обновляет Flags операцией |= с EMovieSceneTrackEasingSupportFlags::ManualEaseOut
158       Возвращает Flags
160     Иначе
160       Если (NumSections > 1 && !IsAutoManagingSections())
164         Объявляет — const TRange<FFrameNumber> ForSectionRange = Params.ForSection->GetTrueRange();
165         Объявляет — EMovieSceneTrackEasingSupportFlags Flags = EMovieSceneTrackEasingSupportFlags::All;
166         Цикл — for (int32 Index = 0; Index < NumSections; ++Index)
168           Объявляет — const UMovieSceneSection* Section(Sections[Index]);
169           Объявляет — const TRange<FFrameNumber> SectionRange(UE::MovieScene::MakeHullRange(Section->GetRange()));
170           Если (Section != Params.ForSection)
172             Если (ForSectionRange.HasLowerBound() && SectionRange.Contains(ForSectionRange.GetLowerBoundValue()))
175               Обновляет Flags операцией &= с ~EMovieSceneTrackEasingSupportFlags::ManualEaseIn
177             Если (ForSectionRange.HasUpperBound() && SectionRange.Contains(ForSectionRange.GetUpperBoundValue()))
180               Обновляет Flags операцией &= с ~EMovieSceneTrackEasingSupportFlags::ManualEaseOut
184         Возвращает Flags
187 Возвращает EMovieSceneTrackEasingSupportFlags::AutomaticEasing
```

<a id="sym-1479076"></a>

## UMovieSceneCameraCutTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 190 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneCameraCutTrack::GetAllSections() const
```

Границы Ctags · строки 190–193

```
192 Возвращает Sections
```

<a id="sym-1479077"></a>

## UMovieSceneCameraCutTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 195 · function

```
bool UMovieSceneCameraCutTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479078"></a>

## UMovieSceneCameraCutTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 201 · function

```
bool UMovieSceneCameraCutTrack::IsEmpty() const
```

AST · строки 201–204

```
203 Возвращает Sections.Num() == 0
```

<a id="sym-1479079"></a>

## UMovieSceneCameraCutTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 206 · function

```
void UMovieSceneCameraCutTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 206–213

```
208 Вызывает Sections.Remove(&Section)
209 Вызывает AutoArrangeSectionsIfNeeded(Section, true)
210 Вызывает MovieSceneHelpers::SortConsecutiveSections(MutableView(Sections))
```

<a id="sym-1479080"></a>

## UMovieSceneCameraCutTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 215 · function

```
void UMovieSceneCameraCutTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 215–221

```
217 Объявляет — UMovieSceneSection* SectionToDelete = Sections[SectionIndex];
218 Вызывает Sections.RemoveAt(SectionIndex)
219 Вызывает AutoArrangeSectionsIfNeeded(*SectionToDelete, true)
220 Вызывает MovieSceneHelpers::SortConsecutiveSections(MutableView(Sections))
```

<a id="sym-1479081"></a>

## UMovieSceneCameraCutTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 223 · function

```
void UMovieSceneCameraCutTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Sections.Empty()
```

<a id="sym-1479082"></a>

## UMovieSceneCameraCutTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 229 · function

```
FText UMovieSceneCameraCutTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Camera Cuts". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает LOCTEXT("TrackName", "Camera Cuts")
```

<a id="sym-1479083"></a>

## UMovieSceneCameraCutTrack::OnSectionMoved

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 237 · function

```
EMovieSceneSectionMovedResult UMovieSceneCameraCutTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

AST · строки 237–242

```
239 Объявляет — const bool bCleanUp = (Params.MoveType == EPropertyChangeType::ValueSet);
240 Объявляет — const bool bCleanUpDone = AutoArrangeSectionsIfNeeded(Section, false, bCleanUp);
241 Возвращает bCleanUpDone ? EMovieSceneSectionMovedResult::SectionsChanged : EMovieSceneSectionMovedResult::None
```

<a id="sym-1479084"></a>

## UMovieSceneCameraCutTrack::FindEndTimeForCameraCut

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 245 · function

```
FFrameNumber UMovieSceneCameraCutTrack::FindEndTimeForCameraCut(FFrameNumber StartTime)
```

AST · строки 245–269

```
247 Объявляет — UMovieScene* OwnerScene = GetTypedOuter<UMovieScene>();
250 Объявляет — FFrameNumber ExclusivePlayEnd = UE::MovieScene::DiscreteExclusiveUpper(OwnerScene->GetPlaybackRange());
251 Объявляет — FFrameNumber ExclusiveEndTime = FMath::Max( ExclusivePlayEnd, StartTime );
253 Перебор — for( UMovieSceneSection* Section : Sections )
255   Если ( Section->HasStartFrame() && Section->GetInclusiveStartFrame() > StartTime )
257     Записывает в ExclusiveEndTime значение Section->GetInclusiveStartFrame()
258     Выходит из ближайшего цикла или switch — break;
262 Если ( StartTime == ExclusiveEndTime )
265   Записывает в ExclusiveEndTime значение (StartTime + .5f * OwnerScene->GetTickResolution()).FrameNumber
268 Возвращает ExclusiveEndTime
```

<a id="sym-1479085"></a>

## UMovieSceneCameraCutTrack::PreCompileImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 271 · function

```
void UMovieSceneCameraCutTrack::PreCompileImpl(FMovieSceneTrackPreCompileResult & OutPreCompileResult)
```

AST · строки 271–280

```
273 Перебор — for (UMovieSceneSection* Section : Sections)
275   Если (UMovieSceneCameraCutSection* CameraCutSection = CastChecked<UMovieSceneCameraCutSection>(Section))
277     Вызывает CameraCutSection->ComputeInitialCameraCutTransform()
```

<a id="sym-1479086"></a>

## UMovieSceneCameraCutTrack::IsAutoManagingSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 282 · function

```
bool UMovieSceneCameraCutTrack::IsAutoManagingSections() const
```

AST · строки 282–285

```
284 Возвращает bAutoArrangeSections && GetMaxRowIndex() == 0
```

<a id="sym-1479087"></a>

## UMovieSceneCameraCutTrack::SetIsAutoManagingSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 287 · function

```
void UMovieSceneCameraCutTrack::SetIsAutoManagingSections(bool bInAutoArrangeSections)
```

Выполняет присваивание bAutoArrangeSections из bInAutoArrangeSections. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–290

```
289 Записывает в bAutoArrangeSections значение bInAutoArrangeSections
```

<a id="sym-1479088"></a>

## UMovieSceneCameraCutTrack::AutoArrangeSectionsIfNeeded

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 292 · function

```
bool UMovieSceneCameraCutTrack::AutoArrangeSectionsIfNeeded(UMovieSceneSection & ChangedSection,bool bWasDeletion,bool bCleanUp)
```

AST · строки 292–306

```
294 Если (IsAutoManagingSections())
296   Если (bCanBlend)
298     Возвращает MovieSceneHelpers::FixupConsecutiveBlendingSections(MutableView(Sections), ChangedSection, bWasDeletion, bCleanUp)
300   Иначе
302     Возвращает MovieSceneHelpers::FixupConsecutiveSections(MutableView(Sections), ChangedSection, bWasDeletion, bCleanUp)
305 Возвращает false
```

<a id="sym-1479089"></a>

## UMovieSceneCameraCutTrack::RearrangeAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraCutTrack.cpp, строка 308 · function

```
void UMovieSceneCameraCutTrack::RearrangeAllSections()
```

AST · строки 308–405

```
310 Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
311 Если (!ensureMsgf(MovieScene, TEXT("Can't auto-arrange sections on a track that doesn't belong to a MovieScene")))
313   Завершает вызов без значения
317 Вызывает MovieSceneHelpers::SortConsecutiveSections(MutableView(Sections))
320 Объявляет — const bool bRemoveGaps = IsAutoManagingSections();
321 Объявляет — const bool bRemoveOverlaps = !bCanBlend;
322 Объявляет — const bool bRemoveEasings = !bCanBlend;
324 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
325 Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
327 Цикл — for (int32 Idx = 1; Idx < Sections.Num(); ++Idx)
329   Объявляет — UMovieSceneSection* CurSection = Sections[Idx];
330   Объявляет — UMovieSceneSection* PrevSection = Sections[Idx - 1];
332   Объявляет — TRange<FFrameNumber> CurSectionRange = CurSection->GetRange();
333   Объявляет — TRange<FFrameNumber> PrevSectionRange = PrevSection->GetRange();
336   Объявляет — FFrameNumber OverlapOrGap(0);
337   Если (PrevSectionRange.HasUpperBound() && CurSectionRange.HasLowerBound())
343     Объявляет — FFrameNumber UpperBound = PrevSectionRange.GetUpperBoundValue();
344     Если (CurSectionRange.HasUpperBound())
346       Записывает в UpperBound значение FMath::Min(UpperBound, CurSectionRange.GetUpperBoundValue())
348     Записывает в OverlapOrGap значение (UpperBound - CurSectionRange.GetLowerBoundValue())
354   Объявляет — TOptional<FFrameNumber> MeetupFrame;
355   Если ((bRemoveOverlaps && OverlapOrGap > 0) || (bRemoveGaps && OverlapOrGap < 0))
357     Объявляет — const FFrameTime TimeAtHalf = CurSectionRange.GetLowerBoundValue() + FMath::FloorToInt(OverlapOrGap.Value / 2.f);
358     Записывает в MeetupFrame значение FFrameRate::Snap(TimeAtHalf, TickResolution, DisplayRate).CeilToFrame()
361   Если (MeetupFrame.IsSet())
363     Вызывает PrevSectionRange.SetUpperBoundValue(MeetupFrame.GetValue())
364     Вызывает PrevSection->SetRange(PrevSectionRange)
366     Вызывает CurSectionRange.SetLowerBoundValue(MeetupFrame.GetValue())
367     Вызывает CurSection->SetRange(CurSectionRange)
371   Если (bRemoveEasings)
373     Записывает в CurSection->Easing.AutoEaseInDuration значение 0
374     Записывает в CurSection->Easing.ManualEaseInDuration значение 0
376     Записывает в PrevSection->Easing.AutoEaseOutDuration значение 0
377     Записывает в PrevSection->Easing.ManualEaseOutDuration значение 0
380   Если (MeetupFrame.IsSet() || bRemoveEasings)
382     Вызывает CurSection->Modify()
387 Если (bRemoveEasings && Sections.Num() > 0)
389   Объявляет — UMovieSceneSection* FirstSection = Sections[0];
391   Записывает в FirstSection->Easing.AutoEaseInDuration значение 0
392   Записывает в FirstSection->Easing.ManualEaseInDuration значение 0
394   Вызывает FirstSection->Modify()
396 Если (bRemoveEasings && Sections.Num() > 1)
398   Объявляет — UMovieSceneSection* LastSection = Sections.Last();
400   Записывает в LastSection->Easing.AutoEaseOutDuration значение 0
401   Записывает в LastSection->Easing.ManualEaseOutDuration значение 0
403   Вызывает LastSection->Modify()
```

<a id="sym-1479090"></a>

## UMovieSceneCameraShakeSourceShakeTrack::AddNewCameraShake

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 13 · function

```
UMovieSceneSection * UMovieSceneCameraShakeSourceShakeTrack::AddNewCameraShake(const FFrameNumber KeyTime,const UCameraShakeSourceComponent & ShakeSourceComponent)
```

Возвращает результат AddNewCameraShake с аргументами KeyTime, ShakeSourceComponent.CameraShake, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает AddNewCameraShake(KeyTime, ShakeSourceComponent.CameraShake, true)
```

<a id="sym-1479091"></a>

## UMovieSceneCameraShakeSourceShakeTrack::AddNewCameraShake

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 18 · function

```
UMovieSceneSection * UMovieSceneCameraShakeSourceShakeTrack::AddNewCameraShake(const FFrameNumber KeyTime,const TSubclassOf<UCameraShakeBase> ShakeClass,bool bIsAutomaticShake)
```

AST · строки 18–54

```
23 Вызывает check(ShakeClass || bIsAutomaticShake)
25 Вызывает Modify()
27 Объявляет — UMovieSceneCameraShakeSourceShakeSection* const NewSection = Cast<UMovieSceneCameraShakeSourceShakeSection>(CreateNewSection());
28 Если (NewSection)
30   Объявляет — FCameraShakeDuration ShakeDuration;
31   Если (ShakeClass)
33     Вызывает UCameraShakeBase::GetCameraShakeDuration(ShakeClass, ShakeDuration)
35   Если (!ShakeDuration.IsFixed())
38     Записывает в ShakeDuration значение FCameraShakeDuration(5.f)
41   Объявляет — const FFrameTime ShakeDurationTime = ShakeDuration.Get() * GetTypedOuter<UMovieScene>()->GetTickResolution();
42   Вызывает NewSection->InitialPlacement(CameraShakeSections, KeyTime, ShakeDurationTime.FrameNumber.Value, SupportsMultipleRows())
43   Если (!bIsAutomaticShake)
47     Записывает в NewSection->ShakeData.ShakeClass значение ShakeClass
50   Вызывает AddSection(*NewSection)
53 Возвращает NewSection
```

<a id="sym-1479092"></a>

## UMovieSceneCameraShakeSourceShakeTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 57 · function

```
FText UMovieSceneCameraShakeSourceShakeTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Camera Shake". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("TrackName", "Camera Shake")
```

<a id="sym-1479093"></a>

## UMovieSceneCameraShakeSourceShakeTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 63 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneCameraShakeSourceShakeTrack::GetAllSections() const
```

Границы Ctags · строки 63–66

```
65 Возвращает CameraShakeSections
```

<a id="sym-1479094"></a>

## UMovieSceneCameraShakeSourceShakeTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 68 · function

```
bool UMovieSceneCameraShakeSourceShakeTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 68–71

```
70 Возвращает SectionClass == UMovieSceneCameraShakeSourceShakeSection::StaticClass()
```

<a id="sym-1479095"></a>

## UMovieSceneCameraShakeSourceShakeTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 73 · function

```
UMovieSceneSection * UMovieSceneCameraShakeSourceShakeTrack::CreateNewSection()
```

AST · строки 73–76

```
75 Возвращает NewObject<UMovieSceneCameraShakeSourceShakeSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479096"></a>

## UMovieSceneCameraShakeSourceShakeTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 78 · function

```
void UMovieSceneCameraShakeSourceShakeTrack::RemoveAllAnimationData()
```

Передаёт управление CameraShakeSections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает CameraShakeSections.Empty()
```

<a id="sym-1479097"></a>

## UMovieSceneCameraShakeSourceShakeTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 83 · function

```
bool UMovieSceneCameraShakeSourceShakeTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат CameraShakeSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает CameraShakeSections.Contains(&Section)
```

<a id="sym-1479098"></a>

## UMovieSceneCameraShakeSourceShakeTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 88 · function

```
void UMovieSceneCameraShakeSourceShakeTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление CameraShakeSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает CameraShakeSections.Add(&Section)
```

<a id="sym-1479099"></a>

## UMovieSceneCameraShakeSourceShakeTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 93 · function

```
void UMovieSceneCameraShakeSourceShakeTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление CameraShakeSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает CameraShakeSections.Remove(&Section)
```

<a id="sym-1479100"></a>

## UMovieSceneCameraShakeSourceShakeTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 98 · function

```
void UMovieSceneCameraShakeSourceShakeTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление CameraShakeSections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает CameraShakeSections.RemoveAt(SectionIndex)
```

<a id="sym-1479101"></a>

## UMovieSceneCameraShakeSourceShakeTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceShakeTrack.cpp, строка 103 · function

```
bool UMovieSceneCameraShakeSourceShakeTrack::IsEmpty() const
```

AST · строки 103–106

```
105 Возвращает CameraShakeSections.Num() == 0
```

<a id="sym-1479102"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::UMovieSceneCameraShakeSourceTriggerTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 11 · function

```
UMovieSceneCameraShakeSourceTriggerTrack::UMovieSceneCameraShakeSourceTriggerTrack(const FObjectInitializer & Obj)
```

AST · строки 11–17

```
12 Инициализирует — : Super(Obj)
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в TrackTint значение FColor(43, 43, 155, 65)
```

<a id="sym-1479103"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 19 · function

```
bool UMovieSceneCameraShakeSourceTriggerTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 19–22

```
21 Возвращает SectionClass == UMovieSceneCameraShakeSourceTriggerSection::StaticClass()
```

<a id="sym-1479104"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 24 · function

```
UMovieSceneSection * UMovieSceneCameraShakeSourceTriggerTrack::CreateNewSection()
```

AST · строки 24–27

```
26 Возвращает NewObject<UMovieSceneCameraShakeSourceTriggerSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479105"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 30 · function

```
bool UMovieSceneCameraShakeSourceTriggerTrack::HasSection(const UMovieSceneSection & Section) const
```

AST · строки 30–33

```
32 Возвращает Sections.ContainsByPredicate([&](const UMovieSceneSection* In){ return In == &Section; })
```

<a id="sym-1479106"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::HasSection::__anon77ffaf8c0102

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 32 · function

```
UMovieSceneCameraShakeSourceTriggerTrack::HasSection::__anon77ffaf8c0102(const UMovieSceneSection* In)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [&]
32 Возвращает In == &Section
```

<a id="sym-1479107"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 36 · function

```
void UMovieSceneCameraShakeSourceTriggerTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Sections.Add(&Section)
```

<a id="sym-1479108"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 42 · function

```
void UMovieSceneCameraShakeSourceTriggerTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 42–45

```
44 Вызывает Sections.RemoveAll([&](const UMovieSceneSection* In) { return In == &Section; })
```

<a id="sym-1479109"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::RemoveSection::__anon77ffaf8c0202

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 44 · function

```
UMovieSceneCameraShakeSourceTriggerTrack::RemoveSection::__anon77ffaf8c0202(const UMovieSceneSection* In)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [&]
44 Возвращает In == &Section
```

<a id="sym-1479110"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 47 · function

```
void UMovieSceneCameraShakeSourceTriggerTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1479111"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 52 · function

```
void UMovieSceneCameraShakeSourceTriggerTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Sections.Empty()
```

<a id="sym-1479112"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 58 · function

```
bool UMovieSceneCameraShakeSourceTriggerTrack::IsEmpty() const
```

AST · строки 58–61

```
60 Возвращает Sections.Num() == 0
```

<a id="sym-1479113"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 64 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneCameraShakeSourceTriggerTrack::GetAllSections() const
```

Границы Ctags · строки 64–67

```
66 Возвращает Sections
```

<a id="sym-1479114"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeSourceTriggerTrack.cpp, строка 71 · function

```
FText UMovieSceneCameraShakeSourceTriggerTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Camera Shake Trigger". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает LOCTEXT("TrackName", "Camera Shake Trigger")
```

<a id="sym-1479115"></a>

## UMovieSceneCameraShakeTrack::AddNewCameraShake

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 13 · function

```
UMovieSceneSection * UMovieSceneCameraShakeTrack::AddNewCameraShake(FFrameNumber KeyTime,TSubclassOf<UCameraShakeBase> ShakeClass)
```

AST · строки 13–29

```
15 Вызывает Modify()
17 Объявляет — UMovieSceneCameraShakeSection* const NewSection = Cast<UMovieSceneCameraShakeSection>(CreateNewSection());
18 Если (NewSection)
21   Объявляет — FFrameTime Duration = 5.0 * GetTypedOuter<UMovieScene>()->GetTickResolution();
22   Вызывает NewSection->InitialPlacement(CameraShakeSections, KeyTime, Duration.FrameNumber.Value, SupportsMultipleRows())
23   Записывает в NewSection->ShakeData.ShakeClass значение ShakeClass
25   Вызывает AddSection(*NewSection)
28 Возвращает NewSection
```

<a id="sym-1479116"></a>

## UMovieSceneCameraShakeTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 32 · function

```
FText UMovieSceneCameraShakeTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Camera Shake". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("TrackName", "Camera Shake")
```

<a id="sym-1479117"></a>

## UMovieSceneCameraShakeTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 43 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneCameraShakeTrack::GetAllSections() const
```

Границы Ctags · строки 43–46

```
45 Возвращает CameraShakeSections
```

<a id="sym-1479118"></a>

## UMovieSceneCameraShakeTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 48 · function

```
bool UMovieSceneCameraShakeTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 48–51

```
50 Возвращает SectionClass == UMovieSceneCameraShakeSection::StaticClass()
```

<a id="sym-1479119"></a>

## UMovieSceneCameraShakeTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 54 · function

```
UMovieSceneSection * UMovieSceneCameraShakeTrack::CreateNewSection()
```

AST · строки 54–57

```
56 Возвращает NewObject<UMovieSceneCameraShakeSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479120"></a>

## UMovieSceneCameraShakeTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 60 · function

```
void UMovieSceneCameraShakeTrack::RemoveAllAnimationData()
```

Передаёт управление CameraShakeSections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает CameraShakeSections.Empty()
```

<a id="sym-1479121"></a>

## UMovieSceneCameraShakeTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 66 · function

```
bool UMovieSceneCameraShakeTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат CameraShakeSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает CameraShakeSections.Contains(&Section)
```

<a id="sym-1479122"></a>

## UMovieSceneCameraShakeTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 72 · function

```
void UMovieSceneCameraShakeTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление CameraShakeSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает CameraShakeSections.Add(&Section)
```

<a id="sym-1479123"></a>

## UMovieSceneCameraShakeTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 78 · function

```
void UMovieSceneCameraShakeTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление CameraShakeSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает CameraShakeSections.Remove(&Section)
```

<a id="sym-1479124"></a>

## UMovieSceneCameraShakeTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 84 · function

```
void UMovieSceneCameraShakeTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление CameraShakeSections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает CameraShakeSections.RemoveAt(SectionIndex)
```

<a id="sym-1479125"></a>

## UMovieSceneCameraShakeTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCameraShakeTrack.cpp, строка 90 · function

```
bool UMovieSceneCameraShakeTrack::IsEmpty() const
```

AST · строки 90–93

```
92 Возвращает CameraShakeSections.Num() == 0
```

<a id="sym-1479126"></a>

## UMovieSceneCinematicShotTrack::UMovieSceneCinematicShotTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 17 · function

```
UMovieSceneCinematicShotTrack::UMovieSceneCinematicShotTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–23

```
18 Инициализирует — : Super(ObjectInitializer)
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21   Записывает в TrackTint значение FColor(0, 0, 0, 127)
```

<a id="sym-1479127"></a>

## UMovieSceneCinematicShotTrack::AddSequenceOnRow

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 25 · function

```
UMovieSceneSubSection * UMovieSceneCinematicShotTrack::AddSequenceOnRow(UMovieSceneSequence * Sequence,FFrameNumber StartTime,int32 Duration,int32 RowIndex)
```

AST · строки 25–38

```
27 Объявляет — UMovieSceneSubSection* NewSection = UMovieSceneSubTrack::AddSequenceOnRow(Sequence, StartTime, Duration, RowIndex);
29 Объявляет — UMovieSceneCinematicShotSection* NewShotSection = Cast<UMovieSceneCinematicShotSection>(NewSection);
32 Вызывает MovieSceneHelpers::SortConsecutiveSections(MutableView(Sections))
37 Возвращает NewSection
```

<a id="sym-1479128"></a>

## UMovieSceneCinematicShotTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 43 · function

```
void UMovieSceneCinematicShotTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 43–49

```
45 Если (Section.IsA<UMovieSceneCinematicShotSection>())
47   Вызывает Sections.Add(&Section)
```

<a id="sym-1479129"></a>

## UMovieSceneCinematicShotTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 51 · function

```
bool UMovieSceneCinematicShotTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 51–54

```
53 Возвращает SectionClass == UMovieSceneCinematicShotSection::StaticClass()
```

<a id="sym-1479130"></a>

## UMovieSceneCinematicShotTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 57 · function

```
UMovieSceneSection * UMovieSceneCinematicShotTrack::CreateNewSection()
```

AST · строки 57–60

```
59 Возвращает NewObject<UMovieSceneCinematicShotSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479131"></a>

## UMovieSceneCinematicShotTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 62 · function

```
void UMovieSceneCinematicShotTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 62–69

```
64 Вызывает Sections.Remove(&Section)
66 Вызывает MovieSceneHelpers::SortConsecutiveSections(MutableView(Sections))
```

<a id="sym-1479132"></a>

## UMovieSceneCinematicShotTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 71 · function

```
void UMovieSceneCinematicShotTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 71–75

```
73 Вызывает Sections.RemoveAt(SectionIndex)
74 Вызывает MovieSceneHelpers::SortConsecutiveSections(MutableView(Sections))
```

<a id="sym-1479133"></a>

## UMovieSceneCinematicShotTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 77 · function

```
bool UMovieSceneCinematicShotTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–80

```
79 Возвращает true
```

<a id="sym-1479134"></a>

## UE::MovieScene::operator <

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 92 · function

```
bool UE::MovieScene::operator <(const FCinematicShotSectionSortData & A,const FCinematicShotSectionSortData & B)
```

AST · строки 92–100

```
94 Если (A.Row != B.Row)
96   Возвращает A.Row < B.Row
99 Возвращает A.OverlapPriority > B.OverlapPriority
```

<a id="sym-1479135"></a>

## UMovieSceneCinematicShotTrack::PopulateEvaluationTree

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 105 · function

```
bool UMovieSceneCinematicShotTrack::PopulateEvaluationTree(TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData) const
```

AST · строки 105–135

```
107 Объявляет — using namespace UE::MovieScene;
109 Объявляет — TArray<FCinematicShotSectionSortData, TInlineAllocator<16>> SortedSections;
111 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
113   Объявляет — UMovieSceneSection* Section = Sections[SectionIndex];
115   Если (Section && Section->IsActive() && !IsRowEvalDisabled(Section->GetRowIndex()))
117     Объявляет — const TRange<FFrameNumber> SectionRange = Section->GetRange();
118     Если (!SectionRange.IsEmpty())
120       Объявляет — FCinematicShotSectionSortData SectionData{ Section->GetRowIndex(), Section->GetOverlapPriority(), SectionIndex };
121       Вызывает SortedSections.Emplace(SectionData)
126 Вызывает SortedSections.Sort()
128 Перебор — for (const FCinematicShotSectionSortData& SectionData : SortedSections)
130   Объявляет — UMovieSceneSection* Section = Sections[SectionData.SectionIndex];
131   Вызывает OutData.AddIfEmpty(Section->GetRange(), FMovieSceneTrackEvaluationData::FromSection(Section))
134 Возвращает true
```

<a id="sym-1479136"></a>

## UMovieSceneCinematicShotTrack::GetEvaluationFieldVersion

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 137 · function

```
int8 UMovieSceneCinematicShotTrack::GetEvaluationFieldVersion() const
```

AST · строки 137–140

```
139 Возвращает 2
```

<a id="sym-1479137"></a>

## UMovieSceneCinematicShotTrack::OnSectionMoved

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 143 · function

```
EMovieSceneSectionMovedResult UMovieSceneCinematicShotTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

AST · строки 143–147

```
146 Возвращает EMovieSceneSectionMovedResult::None
```

<a id="sym-1479138"></a>

## UMovieSceneCinematicShotTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 151 · function

```
FText UMovieSceneCinematicShotTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Shots". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает LOCTEXT("TrackName", "Shots")
```

<a id="sym-1479139"></a>

## UMovieSceneCinematicShotTrack::SortSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCinematicShotTrack.cpp, строка 157 · function

```
void UMovieSceneCinematicShotTrack::SortSections()
```

AST · строки 157–160

```
159 Вызывает MovieSceneHelpers::SortConsecutiveSections(MutableView(Sections))
```

<a id="sym-1479140"></a>

## UMovieSceneColorTrack::UMovieSceneColorTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneColorTrack.cpp, строка 8 · function

```
UMovieSceneColorTrack::UMovieSceneColorTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super( ObjectInitializer )
11 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-1479141"></a>

## UMovieSceneColorTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneColorTrack.cpp, строка 14 · function

```
bool UMovieSceneColorTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 14–17

```
16 Возвращает SectionClass == UMovieSceneColorSection::StaticClass()
```

<a id="sym-1479142"></a>

## UMovieSceneColorTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneColorTrack.cpp, строка 19 · function

```
UMovieSceneSection * UMovieSceneColorTrack::CreateNewSection()
```

AST · строки 19–22

```
21 Возвращает NewObject<UMovieSceneColorSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479143"></a>

## UMovieSceneCommonAnimationTrack::UMovieSceneCommonAnimationTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 28 · function

```
UMovieSceneCommonAnimationTrack::UMovieSceneCommonAnimationTrack(const FObjectInitializer & ObjInit)
```

AST · строки 28–35

```
29 Инициализирует — : Super(ObjInit) , bBlendFirstChildOfRoot(false)
32 Ветка препроцессора — #if WITH_EDITORONLY_DATA
33   Записывает в bShowRootMotionTrail значение false
```

<a id="sym-1479144"></a>

## UMovieSceneCommonAnimationTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 37 · function

```
UMovieSceneSection * UMovieSceneCommonAnimationTrack::CreateNewSection()
```

AST · строки 37–40

```
39 Возвращает NewObject<UMovieSceneSkeletalAnimationSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479145"></a>

## UMovieSceneCommonAnimationTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 42 · function

```
bool UMovieSceneCommonAnimationTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 42–45

```
44 Возвращает SectionClass == UMovieSceneSkeletalAnimationSection::StaticClass()
```

<a id="sym-1479146"></a>

## UMovieSceneCommonAnimationTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 47 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneCommonAnimationTrack::GetAllSections() const
```

Границы Ctags · строки 47–50

```
49 Возвращает AnimationSections
```

<a id="sym-1479147"></a>

## UMovieSceneCommonAnimationTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 52 · function

```
bool UMovieSceneCommonAnimationTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–55

```
54 Возвращает true
```

<a id="sym-1479148"></a>

## UMovieSceneCommonAnimationTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 57 · function

```
void UMovieSceneCommonAnimationTrack::RemoveAllAnimationData()
```

Передаёт управление AnimationSections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–61

```
59 Вызывает AnimationSections.Empty()
```

<a id="sym-1479149"></a>

## UMovieSceneCommonAnimationTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 63 · function

```
bool UMovieSceneCommonAnimationTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат AnimationSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает AnimationSections.Contains(&Section)
```

<a id="sym-1479150"></a>

## UMovieSceneCommonAnimationTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 68 · function

```
void UMovieSceneCommonAnimationTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 68–73

```
70 Вызывает Modify()
71 Вызывает AnimationSections.Add(&Section)
72 Вызывает SetUpRootMotions(true)
```

<a id="sym-1479151"></a>

## UMovieSceneCommonAnimationTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 75 · function

```
void UMovieSceneCommonAnimationTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 75–80

```
77 Вызывает Modify()
78 Вызывает AnimationSections.Remove(&Section)
79 Вызывает SetUpRootMotions(true)
```

<a id="sym-1479152"></a>

## UMovieSceneCommonAnimationTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 82 · function

```
void UMovieSceneCommonAnimationTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 82–87

```
84 Вызывает Modify()
85 Вызывает AnimationSections.RemoveAt(SectionIndex)
86 Вызывает SetUpRootMotions(true)
```

<a id="sym-1479153"></a>

## UMovieSceneCommonAnimationTrack::UpdateEasing

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 89 · function

```
void UMovieSceneCommonAnimationTrack::UpdateEasing()
```

AST · строки 89–93

```
91 Вызывает Super::UpdateEasing()
92 Вызывает SetRootMotionsDirty()
```

<a id="sym-1479154"></a>

## UMovieSceneCommonAnimationTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 95 · function

```
bool UMovieSceneCommonAnimationTrack::IsEmpty() const
```

AST · строки 95–98

```
97 Возвращает AnimationSections.Num() == 0
```

<a id="sym-1479155"></a>

## UMovieSceneCommonAnimationTrack::AddNewAnimationOnRow

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 100 · function

```
UMovieSceneSection * UMovieSceneCommonAnimationTrack::AddNewAnimationOnRow(FFrameNumber KeyTime,UAnimSequenceBase * AnimSequence,int32 RowIndex)
```

AST · строки 100–127

```
103 Если (RowIndex == INDEX_NONE)
105   Записывает в RowIndex значение ComputeNextAvailableRowIndex()
108 Объявляет — UMovieSceneSkeletalAnimationSection* NewSection = Cast<UMovieSceneSkeletalAnimationSection>(CreateNewSection());
110 Объявляет — FFrameTime AnimationLength = AnimSequence->GetPlayLength() * GetTypedOuter<UMovieScene>()->GetTickResolution();
111 Объявляет — int32 IFrameNumber = AnimationLength.FrameNumber.Value + (int)(AnimationLength.GetSubFrame() + 0.5f) + 1;
112 Вызывает NewSection->InitialPlacementOnRow(AnimationSections, KeyTime, IFrameNumber, RowIndex)
113 Записывает в NewSection->Params.Animation значение AnimSequence
115 Ветка препроцессора — #if WITH_EDITORONLY_DATA
116   Объявляет — FQualifiedFrameTime SourceStartFrameTime;
117   Если (UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeAttributesAtTime(NewSection->Params.Animation, 0.0f, SourceStartFrameTime))
119     Записывает в NewSection->TimecodeSource.Timecode значение SourceStartFrameTime.ToTimecode()
124 Вызывает Super::AddSection(*NewSection)
126 Возвращает NewSection
```

<a id="sym-1479156"></a>

## UMovieSceneCommonAnimationTrack::AddSectionWithAutoRow

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 129 · function

```
void UMovieSceneCommonAnimationTrack::AddSectionWithAutoRow(UMovieSceneSection * Section)
```

AST · строки 129–139

```
131 Если (!Section)
133   Завершает вызов без значения
138 Вызывает AddSection(*Section)
```

<a id="sym-1479157"></a>

## UMovieSceneCommonAnimationTrack::ComputeNextAvailableRowIndex

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 141 · function

```
int32 UMovieSceneCommonAnimationTrack::ComputeNextAvailableRowIndex() const
```

AST · строки 141–150

```
144 Объявляет — int32 MaxRowIndex = -1;
145 Перебор — for (UMovieSceneSection* ExistingSection : AnimationSections)
147   Записывает в MaxRowIndex значение FMath::Max(MaxRowIndex, ExistingSection->GetRowIndex())
149 Возвращает MaxRowIndex + 1
```

<a id="sym-1479158"></a>

## UMovieSceneCommonAnimationTrack::PostEditImport

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 153 · function

```
void UMovieSceneCommonAnimationTrack::PostEditImport()
```

AST · строки 153–157

```
155 Вызывает Super::PostEditImport()
156 Записывает в RootMotionParams.bRootMotionsDirty значение true
```

<a id="sym-1479159"></a>

## UMovieSceneCommonAnimationTrack::PostEditUndo

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 159 · function

```
void UMovieSceneCommonAnimationTrack::PostEditUndo()
```

AST · строки 159–163

```
161 Вызывает Super::PostEditUndo()
162 Записывает в RootMotionParams.bRootMotionsDirty значение true
```

<a id="sym-1479160"></a>

## UMovieSceneCommonAnimationTrack::PostEditChangeProperty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 165 · function

```
void UMovieSceneCommonAnimationTrack::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 165–169

```
167 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
168 Записывает в RootMotionParams.bRootMotionsDirty значение true
```

<a id="sym-1479161"></a>

## UMovieSceneCommonAnimationTrack::OnSectionMoved

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 170 · function

```
EMovieSceneSectionMovedResult UMovieSceneCommonAnimationTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

AST · строки 170–178

```
172 Если (Params.MoveType == EPropertyChangeType::ValueSet)
174   Записывает в RootMotionParams.bRootMotionsDirty значение true
177 Возвращает EMovieSceneSectionMovedResult::None
```

<a id="sym-1479162"></a>

## UMovieSceneCommonAnimationTrack::SortSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 181 · function

```
void UMovieSceneCommonAnimationTrack::SortSections()
```

AST · строки 181–199

```
183 Вызывает AnimationSections.Sort( [](const UMovieSceneSection& A, const UMovieSceneSection& B) { TRange<FFrameNumber> RangeA = A.GetTrueRange(); TRange<FFrameNumber> RangeB = B.GetTrueRange(); if (RangeA.GetLowerBound().IsOpen()) { return true; } else if (RangeB.GetLowerBound().IsOpen()) { return false; } return (RangeA.GetLowerBoundValue() < RangeB.GetLowerBoundValue()); } )
```

<a id="sym-1479163"></a>

## UMovieSceneCommonAnimationTrack::SortSections::__anon8dc74ddb0102

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 185 · function

```
UMovieSceneCommonAnimationTrack::SortSections::__anon8dc74ddb0102(const UMovieSceneSection& A, const UMovieSceneSection& B)
```

Лямбда AST · строки 185–197

```
184 Захват лямбды — []
186 Объявляет — TRange<FFrameNumber> RangeA = A.GetTrueRange();
187 Объявляет — TRange<FFrameNumber> RangeB = B.GetTrueRange();
188 Если (RangeA.GetLowerBound().IsOpen())
190   Возвращает true
192 Иначе
192   Если (RangeB.GetLowerBound().IsOpen())
194     Возвращает false
196 Возвращает (RangeA.GetLowerBoundValue() < RangeB.GetLowerBoundValue())
```

<a id="sym-1479164"></a>

## BlendTheseTransformsByWeight

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 202 · function

```
void BlendTheseTransformsByWeight(FTransform & OutTransform,const TArray<FTransform> & Transforms,TArray<float> & Weights)
```

AST · строки 202–254

```
204 Если (Weights.Num() > 0)
206   Объявляет — float TotalWeight = 0.0f;
207   Цикл — for (int32 WeightIndex = 0; WeightIndex < Weights.Num(); ++WeightIndex)
209     Обновляет TotalWeight операцией += с Weights[WeightIndex]
211   Если (!FMath::IsNearlyEqual(TotalWeight, 1.0f))
213     Цикл — for (int32 DivideIndex = 0; DivideIndex < Weights.Num(); ++DivideIndex)
215       Обновляет Weights[DivideIndex] операцией /= с TotalWeight
219 Объявляет — int32 NumBlends = Transforms.Num();
220 Вызывает check(Transforms.Num() == Weights.Num())
221 Если (NumBlends == 0)
223   Записывает в OutTransform значение FTransform::Identity
225 Иначе
225   Если (NumBlends == 1)
227     Записывает в OutTransform значение Transforms[0]
229   Иначе
231     Объявляет — FVector OutTranslation(0.0f, 0.0f, 0.0f);
232     Объявляет — FVector OutScale(0.0f, 0.0f, 0.0f);
235     Объявляет — FQuat FirstRot = Transforms[0].GetRotation();
236     Объявляет — FQuat OutRotation(FirstRot.X * Weights[0], FirstRot.Y * Weights[0], FirstRot.Z * Weights[0], FirstRot.W * Weights[0]);
238     Цикл — for (int32 Index = 0; Index < NumBlends; ++Index)
240       Обновляет OutTranslation операцией += с Transforms[Index].GetTranslation() * Weights[Index]
241       Обновляет OutScale операцией += с Transforms[Index].GetScale3D() * Weights[Index]
242       Если (Index != 0)
244         Объявляет — FQuat Quat = Transforms[Index].GetRotation();
245         Вызывает Quat.EnforceShortestArcWith(FirstRot)
246         Обновляет Quat операцией *= с Weights[Index]
247         Обновляет OutRotation операцией += с Quat
251     Вызывает OutRotation.Normalize()
252     Записывает в OutTransform значение FTransform(OutRotation, OutTranslation, OutScale)
```

<a id="sym-1479165"></a>

## UMovieSceneCommonAnimationTrack::SetRootMotionsDirty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 256 · function

```
void UMovieSceneCommonAnimationTrack::SetRootMotionsDirty()
```

Выполняет присваивание RootMotionParams.bRootMotionsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–259

```
258 Записывает в RootMotionParams.bRootMotionsDirty значение true
```

<a id="sym-1479166"></a>

## FSkelBoneLength::FSkelBoneLength

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 263 · function

```
FSkelBoneLength::FSkelBoneLength(FCompactPoseBoneIndex InPoseIndex,float InBL)
```

AST · строки 263–263

```
263 Инициализирует — :PoseBoneIndex(InPoseIndex), BoneLength(InBL)
263 Пустое тело функции.
```

<a id="sym-1479167"></a>

## CalculateDistanceMap

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 268 · function

```
void CalculateDistanceMap(USkeletalMeshComponent * SkelMeshComp,UAnimSequenceBase * FirstAnimSeq,UAnimSequenceBase * SecondAnimSeq,float StartFirstAnimTime,float FrameRate,TArray<TArray<float>> & OutDistanceDifferences)
```

AST · строки 268–335

```
272 Объявляет — int32 FirstAnimNumFrames = (FirstAnimSeq->GetPlayLength() - StartFirstAnimTime) * FrameRate + 1;
273 Объявляет — int32 SecondAnimNumFrames = SecondAnimSeq->GetPlayLength() * FrameRate + 1;
274 Вызывает OutDistanceDifferences.SetNum(FirstAnimNumFrames)
275 Объявляет — float FirstAnimIndex = 0.0f;
276 Объявляет — float FrameRateDiff = 1.0f / FrameRate;
277 Объявляет — FCompactPose FirstAnimPose, SecondAnimPose;
278 Объявляет — FCSPose<FCompactPose> FirstMeshPoses, SecondMeshPoses;
279 Вызывает FirstAnimPose.ResetToRefPose(SkelMeshComp->GetAnimInstance()->GetRequiredBones())
280 Вызывает SecondAnimPose.ResetToRefPose(SkelMeshComp->GetAnimInstance()->GetRequiredBones())
282 Объявляет — FBlendedCurve FirstOutCurve, SecondOutCurve;
283 Объявляет — UE::Anim::FStackAttributeContainer FirstTempAttributes, SecondTempAttributes;
284 Объявляет — FAnimationPoseData FirstAnimPoseData(FirstAnimPose, FirstOutCurve, FirstTempAttributes);
285 Объявляет — FAnimationPoseData SecondAnimPoseData(SecondAnimPose, SecondOutCurve, SecondTempAttributes);
303 Объявляет — FBlendedCurve OutCurve;
304 Объявляет — const FBoneContainer& RequiredBones = FirstAnimPoseData.GetPose().GetBoneContainer();
305 Перебор — for (TArray<float>& FloatArray : OutDistanceDifferences)
307   Вызывает FloatArray.SetNum(SecondAnimNumFrames)
308   Объявляет — float FirstAnimTime = FirstAnimIndex * FrameRateDiff + StartFirstAnimTime;
309   Обновляет FirstAnimIndex операцией += с 1.0f
310   Объявляет — FAnimExtractContext FirstExtractionContext(static_cast<double>(FirstAnimTime), false);
311   Вызывает FirstAnimSeq->GetAnimationPose(FirstAnimPoseData, FirstExtractionContext)
312   Вызывает FirstMeshPoses.InitPose(FirstAnimPoseData.GetPose())
313   Объявляет — float SecondAnimIndex = 0.0f;
314   Перебор — for (float& DistVal : FloatArray)
316     Записывает в DistVal значение 0.0f
317     Объявляет — float SecondAnimTime = SecondAnimIndex * FrameRateDiff;
318     Обновляет SecondAnimIndex операцией += с 1.0f
319     Объявляет — FAnimExtractContext SecondExtractionContext(static_cast<double>(SecondAnimTime), false);
320     Вызывает SecondAnimSeq->GetAnimationPose(SecondAnimPoseData, SecondExtractionContext)
321     Вызывает SecondMeshPoses.InitPose(SecondAnimPoseData.GetPose())
323     Объявляет — float DiffVal = 0.0f;
324     Перебор — for (FCompactPoseBoneIndex PoseBoneIndex : FirstAnimPoseData.GetPose().ForEachBoneIndex())
326       Объявляет — FTransform FirstTransform = FirstMeshPoses.GetComponentSpaceTransform(PoseBoneIndex);
327       Объявляет — FTransform SecondTransform = SecondMeshPoses.GetComponentSpaceTransform(PoseBoneIndex);
328       Если (PoseBoneIndex != 0)
330         Обновляет DistVal операцией += с (FirstTransform.GetTranslation() - SecondTransform.GetTranslation()).SizeSquared()
```

<a id="sym-1479168"></a>

## GetBestBlendPointTimeAtStart

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 340 · function

```
float GetBestBlendPointTimeAtStart(UAnimSequenceBase * FirstAnimSeq,UAnimSequenceBase * SecondAnimSeq,float StartFirstAnimTime,float FrameRate,TArray<TArray<float>> & DistanceDifferences)
```

AST · строки 340–363

```
345 Объявляет — int32 SecondAnimNumFrames = SecondAnimSeq->GetPlayLength() * FrameRate + 1;
346 Если (SecondAnimNumFrames <= 0)
348   Возвращает 0.0f
350 Объявляет — TArray<float>& Distances = DistanceDifferences[0];
351 Объявляет — float MinVal = Distances[0];
352 Объявляет — int32 SmallIndex = 0;
353 Цикл — for (int32 Index = 1; Index < SecondAnimNumFrames; ++Index)
355   Объявляет — float NewMin = Distances[Index];
356   Если (NewMin < MinVal)
358     Записывает в MinVal значение NewMin
359     Записывает в SmallIndex значение Index
362 Возвращает SmallIndex * 1.0f / FrameRate
```

<a id="sym-1479169"></a>

## GetSkeletonForRootMotionPose

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 368 · function

```
USkeleton * GetSkeletonForRootMotionPose(const UAnimSequenceBase * InAnimSequence,TArray<FBoneIndexType> & OutRequiredBoneIndexArray)
```

AST · строки 368–383

```
370 Объявляет — USkeleton* Skeleton = InAnimSequence ? InAnimSequence->GetSkeleton() : nullptr;
371 Если (!Skeleton)
373   Возвращает nullptr
376 Вызывает OutRequiredBoneIndexArray.Reset()
377 Вызывает OutRequiredBoneIndexArray.AddUninitialized(Skeleton->GetReferenceSkeleton().GetNum())
378 Цикл — for (int32 BoneIndex = 0; BoneIndex < OutRequiredBoneIndexArray.Num(); ++BoneIndex)
380   Записывает в OutRequiredBoneIndexArray[BoneIndex] значение BoneIndex
382 Возвращает Skeleton
```

<a id="sym-1479170"></a>

## UMovieSceneCommonAnimationTrack::GetRootMotion

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 385 · function

```
TOptional<FTransform> UMovieSceneCommonAnimationTrack::GetRootMotion(FFrameTime CurrentTime)
```

AST · строки 385–465

```
387 Объявляет — TOptional<FTransform> Transform;
389 Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
390 Если (!MovieScene)
392   Возвращает Transform
394 Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
396 Если (RootMotionParams.bRootMotionsDirty)
398   Вызывает SetUpRootMotions(true)
400 Если (RootMotionParams.bHaveRootMotion == false)
402   Возвращает Transform
404 Вызывает SortSections()
405 Объявляет — TArray<FTransform> CurrentTransforms;
406 Объявляет — TArray<float> CurrentWeights;
407 Объявляет — TArray<FTransform> CurrentAdditiveTransforms;
408 Объявляет — TArray<float> CurrentAdditiveWeights;
409 Объявляет — FTransform CurrentTransform = FTransform::Identity;
412 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& FieldEntry : GetEvaluationField().Entries)
414   Если (FieldEntry.Range.Contains(CurrentTime.FrameNumber))
416     Если (UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(FieldEntry.Section))
418       Объявляет — FFrameNumber EvaluationFrame = FieldEntry.ForcedTime == TNumericLimits<int32>::Lowest() ? CurrentTime.FrameNumber : FieldEntry.ForcedTime;
419       Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
420       Если (USkeleton* Skeleton = GetSkeletonForRootMotionPose(AnimSection->Params.Animation, RequiredBoneIndexArray))
422         Объявляет — FMemMark Mark(FMemStack::Get());
423         Объявляет — FCompactPose OutPose;
424         Объявляет — FBoneContainer BoneContainer(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::None), *Skeleton);
425         Вызывает OutPose.ResetToRefPose(BoneContainer)
426         Объявляет — FBlendedCurve OutCurve;
427         Вызывает OutCurve.InitFrom(BoneContainer)
428         Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
429         Объявляет — FAnimationPoseData AnimationPoseData(OutPose, OutCurve, TempAttributes);
430         Объявляет — UMovieSceneSkeletalAnimationSection::FRootMotionTransformParam Param;
431         Записывает в Param.FrameRate значение TickResolution
432         Записывает в Param.CurrentTime значение EvaluationFrame
434         Если (AnimSection->GetRootMotionTransform(AnimationPoseData, Param))
436           Если (!Param.bOutIsAdditive)
438             Записывает в CurrentTransform значение Param.OutTransform * AnimSection->PreviousTransform
439             Вызывает CurrentTransforms.Add(CurrentTransform)
440             Вызывает CurrentWeights.Add(Param.OutWeight)
442           Иначе
444             Вызывает CurrentAdditiveTransforms.Add(Param.OutTransform)
445             Вызывает CurrentAdditiveWeights.Add(Param.OutWeight)
453 Вызывает BlendTheseTransformsByWeight(CurrentTransform, CurrentTransforms, CurrentWeights)
455 Если (CurrentAdditiveWeights.Num() > 0)
457   Объявляет — FTransform AdditiveTransform;
458   Вызывает BlendTheseTransformsByWeight(AdditiveTransform, CurrentAdditiveTransforms, CurrentAdditiveWeights)
459   Объявляет — const ScalarRegister VBlendWeight(1.0f);
460   Вызывает FTransform::BlendFromIdentityAndAccumulate(CurrentTransform, AdditiveTransform, VBlendWeight)
462 Записывает в Transform значение CurrentTransform
463 Возвращает Transform
```

<a id="sym-1479171"></a>

## UMovieSceneCommonAnimationTrack::SetUpRootMotions

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 467 · function

```
void UMovieSceneCommonAnimationTrack::SetUpRootMotions(bool bForce)
```

AST · строки 467–678

```
469 Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
470 Если (!MovieScene)
472   Завершает вызов без значения
475 Если (bForce || RootMotionParams.bRootMotionsDirty)
477   Записывает в RootMotionParams.bRootMotionsDirty значение false
478   Записывает в RootMotionParams.bHaveRootMotion значение false
479   Объявляет — const FFrameRate MinDisplayRate(60, 1);
481   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate().AsDecimal() < MinDisplayRate.AsDecimal() ? MinDisplayRate : MovieScene->GetDisplayRate();
482   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
483   Объявляет — FFrameTime FrameTick = FFrameTime(FMath::Max(1, TickResolution.AsFrameNumber(1.0).Value / DisplayRate.AsFrameNumber(1.0).Value));
484   Если (AnimationSections.Num() == 0 || FrameTick.FrameNumber.Value == 0)
486     Ветка препроцессора — #if WITH_EDITORONLY_DATA
487       Вызывает RootMotionParams.RootTransforms.SetNum(0)
489     Завершает вызов без значения
492   Вызывает SortSections()
494   Объявляет — FTransform InitialTransform = FTransform::Identity;
495   Объявляет — UMovieSceneSkeletalAnimationSection* PrevAnimSection = nullptr;
497   Объявляет — UAnimSequenceBase* ValidAnimSequence = nullptr;
499   Объявляет — bool bAnySectionsHaveOffset = false;
500   Объявляет — TArray<UMovieSceneSkeletalAnimationSection*> AnimSections;
501   Перебор — for (UMovieSceneSection* Section : AnimationSections)
503     Объявляет — UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Section);
504     Если (AnimSection)
506       Объявляет — const bool bCurrentSectionIsMatched = !AnimSection->MatchedBoneName.IsNone();
508       Вызывает AnimSections.Add(AnimSection)
509       Если (AnimSection->StartLocationOffset.IsNearlyZero() == false || AnimSection->StartRotationOffset.IsNearlyZero() == false || AnimSection->MatchedLocationOffset.IsNearlyZero() == false || AnimSection->MatchedRotationOffset.IsNearlyZero() == false)
512         Записывает в bAnySectionsHaveOffset значение true
514       Если (ValidAnimSequence == nullptr && AnimSection->Params.Animation && AnimSection->Params.Animation->GetSkeleton())
516         Записывает в ValidAnimSequence значение AnimSection->Params.Animation
519       Если (PrevAnimSection && bCurrentSectionIsMatched)
521         Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
522         Если (USkeleton* PrevSkeleton = GetSkeletonForRootMotionPose(PrevAnimSection->Params.Animation, RequiredBoneIndexArray))
524           Если (bAnySectionsHaveOffset)
526             Записывает в RootMotionParams.RootMotionStartOffset значение AnimSection->GetRootMotionStartOffset()
527             Объявляет — FMemMark Mark(FMemStack::Get());
528             Объявляет — FCompactPose OutPose;
529             Объявляет — FBoneContainer BoneContainer(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::None), *PrevSkeleton);
530             Вызывает OutPose.ResetToRefPose(BoneContainer)
531             Объявляет — FBlendedCurve OutCurve;
532             Вызывает OutCurve.InitFrom(BoneContainer)
534             Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
535             Объявляет — FAnimationPoseData AnimationPoseData(OutPose, OutCurve, TempAttributes);
537             Объявляет — UMovieSceneSkeletalAnimationSection::FRootMotionTransformParam Param;
538             Записывает в Param.FrameRate значение MovieScene->GetTickResolution()
539             Записывает в Param.CurrentTime значение AnimSection->GetRange().GetLowerBoundValue()
541             Если (PrevAnimSection->GetRootMotionTransform(AnimationPoseData, Param))
543               Записывает в AnimSection->PreviousTransform значение Param.OutPoseTransform.GetRelativeTransformReverse(Param.OutTransform)
544               Записывает в AnimSection->PreviousTransform значение AnimSection->PreviousTransform * InitialTransform
547             Иначе
549               Записывает в AnimSection->PreviousTransform значение FTransform::Identity
552           Иначе
554             Записывает в AnimSection->PreviousTransform значение FTransform::Identity
557         Иначе
559           Записывает в AnimSection->PreviousTransform значение FTransform::Identity
561         Записывает в InitialTransform значение AnimSection->PreviousTransform
564       Иначе
566         Записывает в AnimSection->PreviousTransform значение FTransform::Identity
568       Записывает в PrevAnimSection значение AnimSection
569       Вызывает AnimSection->SetBoneIndexForRootMotionCalculations(bBlendFirstChildOfRoot)
573   Если (AnimSections.Num() == 0)
575     Ветка препроцессора — #if WITH_EDITORONLY_DATA
576       Вызывает RootMotionParams.RootTransforms.SetNum(0)
578     Завершает вызов без значения
581   Если (bAnySectionsHaveOffset == false && !ShouldUseRootMotions())
583     Ветка препроцессора — #if WITH_EDITORONLY_DATA
584       Вызывает RootMotionParams.RootTransforms.SetNum(0)
586     Завершает вызов без значения
588   Записывает в RootMotionParams.bHaveRootMotion значение true
589   Записывает в RootMotionParams.StartFrame значение AnimSections[0]->GetInclusiveStartFrame()
590   Записывает в RootMotionParams.EndFrame значение AnimSections.Last()->GetExclusiveEndFrame() - 1
591   Записывает в RootMotionParams.FrameTick значение FrameTick
593   Ветка препроцессора — #if WITH_EDITORONLY_DATA
594     Если (RootMotionParams.bCacheRootTransforms == false)
596       Завершает вызов без значения
599     Объявляет — FMemMark Mark(FMemStack::Get());
600     Объявляет — FCompactPose OutPose;
602     Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
603     Если (USkeleton* Skeleton = GetSkeletonForRootMotionPose(ValidAnimSequence, RequiredBoneIndexArray))
605       Объявляет — const UE::Anim::FCurveFilterSettings CurveFilterSettings;
606       Объявляет — FBoneContainer BoneContainer(RequiredBoneIndexArray, CurveFilterSettings, *Skeleton);
607       Вызывает OutPose.ResetToRefPose(BoneContainer)
608       Объявляет — FBlendedCurve OutCurve;
609       Вызывает OutCurve.InitFrom(BoneContainer)
610       Объявляет — TArray< UMovieSceneSkeletalAnimationSection*> SectionsAtCurrentTime;
611       Объявляет — int32 NumTotal = (RootMotionParams.EndFrame.FrameNumber.Value - RootMotionParams.StartFrame.FrameNumber.Value) / (RootMotionParams.FrameTick.FrameNumber.Value) + 1;
612       Вызывает RootMotionParams.RootTransforms.SetNum(NumTotal)
614       Объявляет — TArray<FTransform> CurrentTransforms;
615       Объявляет — TArray<float> CurrentWeights;
616       Объявляет — TArray<FTransform> CurrentAdditiveTransforms;
617       Объявляет — TArray<float> CurrentAdditiveWeights;
618       Объявляет — FFrameTime PreviousFrame = RootMotionParams.StartFrame;
619       Объявляет — int32 Index = 0;
620       Цикл — for (FFrameTime FrameNumber = RootMotionParams.StartFrame; FrameNumber <= RootMotionParams.EndFrame; FrameNumber += RootMotionParams.FrameTick)
622         Вызывает CurrentTransforms.SetNum(0)
623         Вызывает CurrentWeights.SetNum(0)
624         Объявляет — FTransform CurrentTransform(FTransform::Identity), ParentTransform(FTransform::Identity);
626         Объявляет — UMovieSceneSkeletalAnimationSection* PrevSection = nullptr;
627         Перебор — for (UMovieSceneSection* Section : AnimationSections)
629           Объявляет — UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Section);
630           Если (AnimSection && AnimSection->GetRange().Contains(FrameNumber.FrameNumber))
632             Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
633             Объявляет — FAnimationPoseData AnimationPoseData(OutPose, OutCurve, TempAttributes);
634             Объявляет — UMovieSceneSkeletalAnimationSection::FRootMotionTransformParam Param;
635             Записывает в Param.FrameRate значение TickResolution
636             Записывает в Param.CurrentTime значение FrameNumber.FrameNumber
638             Если (AnimSection->GetRootMotionTransform(AnimationPoseData,Param))
640               Если (!Param.bOutIsAdditive)
642                 Записывает в CurrentTransform значение Param.OutTransform * AnimSection->PreviousTransform
643                 Вызывает CurrentTransforms.Add(CurrentTransform)
644                 Вызывает CurrentWeights.Add(Param.OutWeight)
646               Иначе
648                 Вызывает CurrentAdditiveTransforms.Add(Param.OutTransform)
649                 Вызывает CurrentAdditiveWeights.Add(Param.OutWeight)
652             Записывает в PrevSection значение AnimSection
656         Вызывает BlendTheseTransformsByWeight(CurrentTransform, CurrentTransforms, CurrentWeights)
658         Если (CurrentAdditiveWeights.Num() > 0)
660           Объявляет — FTransform AdditiveTransform;
661           Вызывает BlendTheseTransformsByWeight(AdditiveTransform, CurrentAdditiveTransforms, CurrentAdditiveWeights)
662           Объявляет — const ScalarRegister VBlendWeight(1.0f);
663           Вызывает FTransform::BlendFromIdentityAndAccumulate(CurrentTransform, AdditiveTransform, VBlendWeight)
665         Записывает в RootMotionParams.RootTransforms[Index] значение CurrentTransform
666         Операция — ++Index
667         Записывает в PreviousFrame значение FrameNumber
671     Иначе
673       Вызывает RootMotionParams.RootTransforms.SetNum(0)
```

<a id="sym-1479172"></a>

## GetTransformForBoneRelativeToIndex

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 680 · function

```
FTransform GetTransformForBoneRelativeToIndex(UAnimSequence * AnimSequence,USkeletalMeshComponent * MeshComponent,const FName & InBoneName,const FCompactPoseBoneIndex & ParentCPIndex,double Seconds)
```

AST · строки 680–730

```
683 Объявляет — FTransform WorldTransform = FTransform::Identity;
684 Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
685 Объявляет — USkeleton* Skeleton = GetSkeletonForRootMotionPose(AnimSequence, RequiredBoneIndexArray);
686 Если (!Skeleton)
688   Возвращает WorldTransform
691 Объявляет — FMemMark Mark(FMemStack::Get());
692 Объявляет — FCompactPose OutPose;
693 Объявляет — const UE::Anim::FCurveFilterSettings CurveFilterSettings;
695 Объявляет — FBoneContainer BoneContainer(RequiredBoneIndexArray, CurveFilterSettings, *Skeleton);
696 Вызывает OutPose.ResetToRefPose(BoneContainer)
697 Объявляет — FBlendedCurve OutCurve;
698 Вызывает OutCurve.InitFrom(BoneContainer)
699 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
700 Объявляет — FAnimationPoseData AnimationPoseData(OutPose, OutCurve, TempAttributes);
701 Объявляет — FAnimExtractContext ExtractionContext(Seconds, false);
702 Ветка препроцессора — #if WITH_EDITOR
703   Записывает в ExtractionContext.bIgnoreRootLock значение true
705 Вызывает AnimSequence->GetAnimationPose(AnimationPoseData, ExtractionContext)
706 Объявляет — int32 MeshIndex = AnimationPoseData.GetPose().GetBoneContainer().GetPoseBoneIndexForBoneName(InBoneName);
707 Если (MeshIndex != INDEX_NONE)
709   Объявляет — FCompactPoseBoneIndex CPIndex = AnimationPoseData.GetPose().GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshIndex));
710   Если (CPIndex != INDEX_NONE )
712     Объявляет — FTransform BoneTransform = FTransform::Identity;
713     Обновляет WorldTransform операцией *= с BoneTransform
714     Тело цикла — do
716       Записывает в BoneTransform значение AnimationPoseData.GetPose()[CPIndex]
717       Обновляет WorldTransform операцией *= с BoneTransform
718       Если (CPIndex == ParentCPIndex)
720         Записывает в CPIndex значение FCompactPoseBoneIndex(INDEX_NONE)
722       Иначе
724         Записывает в CPIndex значение AnimationPoseData.GetPose().GetBoneContainer().GetParentBoneIndex(CPIndex)
714     Условие продолжения — (CPIndex.IsValid())
729 Возвращает WorldTransform
```

<a id="sym-1479173"></a>

## UMovieSceneCommonAnimationTrack::MatchSectionByBoneTransform

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 737 · function

```
void UMovieSceneCommonAnimationTrack::MatchSectionByBoneTransform(bool bMatchWithPrevious,USkeletalMeshComponent * SkelMeshComp,UMovieSceneSkeletalAnimationSection * CurrentSection,FFrameTime CurrentFrame,FFrameRate InTickResolution,const FName & BoneName,FTransform & SecondSectionRootDiff,FVector & TranslationDiff,FQuat & RotationDiff)
```

AST · строки 737–894

```
740 Вызывает SortSections()
741 Объявляет — UMovieSceneSection* PrevSection = nullptr;
742 Объявляет — UMovieSceneSection* NextSection = nullptr;
743 Цикл — for (int32 Index = 0; Index < AnimationSections.Num(); ++Index)
745   Объявляет — UMovieSceneSection* Section = AnimationSections[Index];
746   Если (Section == CurrentSection)
748     Если (++Index < AnimationSections.Num())
750       Записывает в NextSection значение AnimationSections[Index]
752     Выходит из ближайшего цикла или switch — break;
754   Записывает в PrevSection значение Section
757 Записывает в TranslationDiff значение FVector(0.0f, 0.0f, 0.0f)
758 Записывает в RotationDiff значение FQuat::Identity
759 Записывает в SecondSectionRootDiff значение FTransform::Identity
761 Если (bMatchWithPrevious && PrevSection)
763   Объявляет — UMovieSceneSkeletalAnimationSection* FirstSection = Cast<UMovieSceneSkeletalAnimationSection>(PrevSection);
764   Объявляет — UAnimSequence* FirstAnimSequence = Cast<UAnimSequence>(FirstSection->Params.Animation);
765   Объявляет — UAnimSequence* SecondAnimSequence = Cast<UAnimSequence>(CurrentSection->Params.Animation);
767   Если (FirstAnimSequence && SecondAnimSequence)
769     Объявляет — double FirstSectionTime = FirstSection->MapTimeToAnimation(CurrentFrame, InTickResolution);
771     Объявляет — int32 Index = CurrentSection->SetBoneIndexForRootMotionCalculations(bBlendFirstChildOfRoot);
772     Объявляет — FCompactPoseBoneIndex ParentIndex(Index);
774     Объявляет — FTransform FirstTransform = GetTransformForBoneRelativeToIndex(FirstAnimSequence, SkelMeshComp, BoneName, ParentIndex, FirstSectionTime);
775     Объявляет — double SecondSectionTime = CurrentSection->MapTimeToAnimation(CurrentFrame, InTickResolution);
776     Объявляет — FTransform SecondTransform = GetTransformForBoneRelativeToIndex(SecondAnimSequence, SkelMeshComp, BoneName, ParentIndex,SecondSectionTime);
780     Объявляет — ERotationOrder RotationOrder = FindBestRotationOrder(CurrentSection->bMatchRotationRoll, CurrentSection->bMatchRotationPitch, CurrentSection->bMatchRotationYaw);
782     Объявляет — FVector FirstTransformTranslation = FirstTransform.GetTranslation();
783     Объявляет — FVector SecondTransformTranslation = SecondTransform.GetTranslation();
784     Объявляет — FQuat FirstTransformQuat = FirstTransform.GetRotation();
785     Объявляет — FQuat SecondTransformQuat = SecondTransform.GetRotation();
787     Вызывает FirstTransformQuat.EnforceShortestArcWith(SecondTransformQuat)
789     Объявляет — FRotator FirstTransformRotation(FRotator::MakeFromEuler(EulerFromQuat(FirstTransformQuat, RotationOrder)));
790     Объявляет — FRotator SecondTransformRotation(FRotator::MakeFromEuler(EulerFromQuat(SecondTransformQuat, RotationOrder)));
791     Вызывает SecondTransformRotation.SetClosestToMe(FirstTransformRotation)
793     Если (!CurrentSection->bMatchTranslation)
795       Записывает в FirstTransformTranslation.X значение SecondTransformTranslation.X
796       Записывает в FirstTransformTranslation.Y значение SecondTransformTranslation.Y
797       Записывает в FirstTransformTranslation.Z значение SecondTransformTranslation.Z
799     Если (!CurrentSection->bMatchIncludeZHeight)
801       Записывает в FirstTransformTranslation.Z значение SecondTransformTranslation.Z
803     Вызывает FirstTransform.SetTranslation(FirstTransformTranslation)
805     Если (!CurrentSection->bMatchRotationYaw)
807       Записывает в FirstTransformRotation.Yaw значение SecondTransformRotation.Yaw
809     Если (!CurrentSection->bMatchRotationPitch)
811       Записывает в FirstTransformRotation.Pitch значение SecondTransformRotation.Pitch
813     Если (!CurrentSection->bMatchRotationRoll)
815       Записывает в FirstTransformRotation.Roll значение SecondTransformRotation.Roll
817     Записывает в FirstTransformQuat значение QuatFromEuler(FirstTransformRotation.Euler(), RotationOrder)
818     Вызывает FirstTransform.SetRotation(FirstTransformQuat)
822     Записывает в SecondSectionRootDiff значение SecondTransform.GetRelativeTransformReverse(FirstTransform)
823     Записывает в TranslationDiff значение SecondSectionRootDiff.GetTranslation()
824     Записывает в RotationDiff значение SecondSectionRootDiff.GetRotation()
828 Иначе
828   Если (bMatchWithPrevious == false && NextSection)
830     Объявляет — UMovieSceneSkeletalAnimationSection* SecondSection = Cast<UMovieSceneSkeletalAnimationSection>(NextSection);
831     Объявляет — UAnimSequence* FirstAnimSequence = Cast<UAnimSequence>(CurrentSection->Params.Animation);
832     Объявляет — UAnimSequence* SecondAnimSequence = Cast<UAnimSequence>(SecondSection->Params.Animation);
834     Если (FirstAnimSequence && SecondAnimSequence)
837       Объявляет — int32 Index = CurrentSection->SetBoneIndexForRootMotionCalculations(bBlendFirstChildOfRoot);
838       Объявляет — FCompactPoseBoneIndex ParentIndex(Index);
839       Объявляет — float FirstSectionTime = static_cast<float>(CurrentSection->MapTimeToAnimation(CurrentFrame, InTickResolution));
840       Объявляет — FTransform FirstTransform = GetTransformForBoneRelativeToIndex(FirstAnimSequence, SkelMeshComp, BoneName,ParentIndex, FirstSectionTime);
841       Объявляет — float SecondSectionTime = static_cast<float>(SecondSection->MapTimeToAnimation(CurrentFrame, InTickResolution));
842       Объявляет — FTransform SecondTransform = GetTransformForBoneRelativeToIndex(SecondAnimSequence, SkelMeshComp, BoneName,ParentIndex, SecondSectionTime);
847       Объявляет — ERotationOrder RotationOrder = FindBestRotationOrder(CurrentSection->bMatchRotationRoll, CurrentSection->bMatchRotationPitch, CurrentSection->bMatchRotationYaw);
849       Объявляет — FVector FirstTransformTranslation = FirstTransform.GetTranslation();
850       Объявляет — FVector SecondTransformTranslation = SecondTransform.GetTranslation();
851       Объявляет — FQuat FirstTransformQuat = FirstTransform.GetRotation();
852       Объявляет — FQuat SecondTransformQuat = SecondTransform.GetRotation();
854       Вызывает SecondTransformQuat.EnforceShortestArcWith(FirstTransformQuat)
856       Объявляет — FRotator FirstTransformRotation(FRotator::MakeFromEuler(EulerFromQuat(FirstTransformQuat, RotationOrder)));
857       Объявляет — FRotator SecondTransformRotation(FRotator::MakeFromEuler(EulerFromQuat(SecondTransformQuat, RotationOrder)));
858       Вызывает FirstTransformRotation.SetClosestToMe(SecondTransformRotation)
860       Если (!CurrentSection->bMatchTranslation)
862         Записывает в SecondTransformTranslation.X значение FirstTransformTranslation.X
863         Записывает в SecondTransformTranslation.Y значение FirstTransformTranslation.Y
864         Записывает в SecondTransformTranslation.Z значение FirstTransformTranslation.Z
866       Если (!CurrentSection->bMatchIncludeZHeight)
868         Записывает в SecondTransformTranslation.Z значение FirstTransformTranslation.Z
870       Вызывает SecondTransform.SetTranslation(SecondTransformTranslation)
872       Если (!CurrentSection->bMatchRotationYaw)
874         Записывает в SecondTransformRotation.Yaw значение FirstTransformRotation.Yaw
876       Если (!CurrentSection->bMatchRotationPitch)
878         Записывает в SecondTransformRotation.Pitch значение FirstTransformRotation.Pitch
880       Если (!CurrentSection->bMatchRotationRoll)
882         Записывает в SecondTransformRotation.Roll значение FirstTransformRotation.Roll
884       Записывает в SecondTransformQuat значение QuatFromEuler(SecondTransformRotation.Euler(), RotationOrder)
885       Вызывает SecondTransform.SetRotation(SecondTransformQuat)
888       Записывает в SecondSectionRootDiff значение FirstTransform.GetRelativeTransformReverse(SecondTransform)
889       Записывает в TranslationDiff значение SecondSectionRootDiff.GetTranslation()
890       Записывает в RotationDiff значение SecondSectionRootDiff.GetRotation()
```

<a id="sym-1479174"></a>

## UMovieSceneCommonAnimationTrack::ToggleShowRootMotionTrail

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 898 · function

```
void UMovieSceneCommonAnimationTrack::ToggleShowRootMotionTrail()
```

AST · строки 898–901

```
900 Записывает в bShowRootMotionTrail значение bShowRootMotionTrail ? false : true
```

<a id="sym-1479175"></a>

## UMovieSceneCommonAnimationTrack::AutoMatchSectionRoot

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCommonAnimationTrack.cpp, строка 906 · function

```
void UMovieSceneCommonAnimationTrack::AutoMatchSectionRoot(UMovieSceneSkeletalAnimationSection * CurrentSection)
```

AST · строки 906–928

```
908 Завершает вызов без значения
909 Ветка препроцессора — #if 0
910   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
911   Если (AnimationSections.Num() > 0 && MovieScene && CurrentSection)
913     Вызывает SortSections()
915     Цикл — for (int32 Index = 0; Index < AnimationSections.Num(); ++Index)
917       Объявляет — UMovieSceneSection* Section = AnimationSections[Index];
918       Если (Section && Section == CurrentSection)
920         Записывает в CurrentSection->bMatchWithPrevious значение (Index == 0) ? false : true
921         Объявляет — FFrameTime FrameTime = (Index == 0) ? CurrentSection->GetRange().GetUpperBoundValue() : CurrentSection->GetRange().GetLowerBoundValue();
922         Объявляет — USkeletalMeshComponent* SkelMeshComp = nullptr;
923         Вызывает CurrentSection->MatchSectionByBoneTransform(SkelMeshComp, FrameTime, MovieScene->GetTickResolution(), CurrentSection->MatchedBoneName)
```

<a id="sym-1479176"></a>

## UMovieSceneCustomPrimitiveDataTrack::UMovieSceneCustomPrimitiveDataTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 23 · function

```
UMovieSceneCustomPrimitiveDataTrack::UMovieSceneCustomPrimitiveDataTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–35

```
24 Инициализирует — : Super(ObjectInitializer)
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Записывает в TrackTint значение FColor(64, 192, 64, 65)
30 Записывает в BuiltInTreePopulationMode значение ETreePopulationMode::Blended
32 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
33 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Additive)
34 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::AdditiveFromBase)
```

<a id="sym-1479177"></a>

## UMovieSceneCustomPrimitiveDataTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 38 · function

```
bool UMovieSceneCustomPrimitiveDataTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 38–41

```
40 Возвращает SectionClass == UMovieSceneCustomPrimitiveDataSection::StaticClass()
```

<a id="sym-1479178"></a>

## UMovieSceneCustomPrimitiveDataTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 44 · function

```
UMovieSceneSection * UMovieSceneCustomPrimitiveDataTrack::CreateNewSection()
```

AST · строки 44–49

```
46 Объявляет — UMovieSceneSection* NewSection = NewObject<UMovieSceneCustomPrimitiveDataSection>(this, NAME_None, RF_Transactional);
47 Вызывает NewSection->SetBlendType(EMovieSceneBlendType::Absolute)
48 Возвращает NewSection
```

<a id="sym-1479179"></a>

## UMovieSceneCustomPrimitiveDataTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 52 · function

```
void UMovieSceneCustomPrimitiveDataTrack::RemoveAllAnimationData()
```

AST · строки 52–56

```
54 Вызывает Sections.Empty()
55 Записывает в SectionToKey значение nullptr
```

<a id="sym-1479180"></a>

## UMovieSceneCustomPrimitiveDataTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 59 · function

```
bool UMovieSceneCustomPrimitiveDataTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479181"></a>

## UMovieSceneCustomPrimitiveDataTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 65 · function

```
void UMovieSceneCustomPrimitiveDataTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 65–73

```
67 Вызывает Sections.Add(&Section)
69 Если (Sections.Num() > 1)
71   Вызывает SetSectionToKey(&Section)
```

<a id="sym-1479182"></a>

## UMovieSceneCustomPrimitiveDataTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 76 · function

```
void UMovieSceneCustomPrimitiveDataTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 76–90

```
78 Вызывает Sections.Remove(&Section)
79 Если (SectionToKey == &Section)
81   Если (Sections.Num() > 0)
83     Записывает в SectionToKey значение Sections[0]
85   Иначе
87     Записывает в SectionToKey значение nullptr
```

<a id="sym-1479183"></a>

## UMovieSceneCustomPrimitiveDataTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 92 · function

```
void UMovieSceneCustomPrimitiveDataTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 92–102

```
94 Объявляет — bool bResetSectionToKey = (SectionToKey == Sections[SectionIndex]);
96 Вызывает Sections.RemoveAt(SectionIndex)
98 Если (bResetSectionToKey)
100   Записывает в SectionToKey значение Sections.Num() > 0 ? Sections[0] : nullptr
```

<a id="sym-1479184"></a>

## UMovieSceneCustomPrimitiveDataTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 105 · function

```
bool UMovieSceneCustomPrimitiveDataTrack::IsEmpty() const
```

AST · строки 105–108

```
107 Возвращает Sections.Num() == 0
```

<a id="sym-1479185"></a>

## UMovieSceneCustomPrimitiveDataTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 110 · function

```
bool UMovieSceneCustomPrimitiveDataTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–113

```
112 Возвращает true
```

<a id="sym-1479186"></a>

## UMovieSceneCustomPrimitiveDataTrack::SetSectionToKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 115 · function

```
void UMovieSceneCustomPrimitiveDataTrack::SetSectionToKey(UMovieSceneSection * InSection)
```

Выполняет присваивание SectionToKey из InSection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в SectionToKey значение InSection
```

<a id="sym-1479187"></a>

## UMovieSceneCustomPrimitiveDataTrack::GetSectionToKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 120 · function

```
UMovieSceneSection * UMovieSceneCustomPrimitiveDataTrack::GetSectionToKey() const
```

AST · строки 120–123

```
122 Возвращает SectionToKey
```

<a id="sym-1479188"></a>

## UMovieSceneCustomPrimitiveDataTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 125 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneCustomPrimitiveDataTrack::GetAllSections() const
```

Границы Ctags · строки 125–128

```
127 Возвращает Sections
```

<a id="sym-1479189"></a>

## UMovieSceneCustomPrimitiveDataTrack::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 131 · function

```
void UMovieSceneCustomPrimitiveDataTrack::AddScalarParameterKey(uint8 CustomPrimitiveDataStartIndex,FFrameNumber Time,float Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

Передаёт управление AddScalarParameterKey с аргументами CustomPrimitiveDataStartIndex, Time, INDEX_NONE, Value, DefaultInterpolation. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает AddScalarParameterKey(CustomPrimitiveDataStartIndex, Time, INDEX_NONE, Value, DefaultInterpolation)
```

<a id="sym-1479190"></a>

## UMovieSceneCustomPrimitiveDataTrack::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 136 · function

```
void UMovieSceneCustomPrimitiveDataTrack::AddScalarParameterKey(uint8 CustomPrimitiveDataStartIndex,FFrameNumber Time,int32 RowIndex,float Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 136–160

```
138 Объявляет — UMovieSceneSection* NearestSection = SectionToKey;
139 Если (NearestSection == nullptr || (RowIndex != INDEX_NONE && NearestSection->GetRowIndex() != RowIndex))
141   Записывает в NearestSection значение MovieSceneHelpers::FindNearestSectionAtTime(Sections, Time, RowIndex)
143 Если (NearestSection == nullptr)
145   Записывает в NearestSection значение Cast<UMovieSceneCustomPrimitiveDataSection>(CreateNewSection())
147   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
148   Вызывает check(MovieScene)
150   Вызывает NearestSection->SetRange(MovieScene->GetPlaybackRange())
151   Вызывает Sections.Add(NearestSection)
153 Если (NearestSection != nullptr && NearestSection->TryModify())
155   Если (UMovieSceneCustomPrimitiveDataSection* NearestCustomPrimitiveDataSection = Cast<UMovieSceneCustomPrimitiveDataSection>(NearestSection))
157     Вызывает NearestCustomPrimitiveDataSection->AddScalarParameterKey(*FString::FromInt(CustomPrimitiveDataStartIndex), Time, Value, DefaultInterpolation)
```

<a id="sym-1479191"></a>

## UMovieSceneCustomPrimitiveDataTrack::AddVector2DParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 162 · function

```
void UMovieSceneCustomPrimitiveDataTrack::AddVector2DParameterKey(uint8 CustomPrimitiveDataStartIndex,FFrameNumber Time,FVector2D Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

Передаёт управление AddVector2DParameterKey с аргументами CustomPrimitiveDataStartIndex, Time, INDEX_NONE, Value, DefaultInterpolation. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает AddVector2DParameterKey(CustomPrimitiveDataStartIndex, Time, INDEX_NONE, Value, DefaultInterpolation)
```

<a id="sym-1479192"></a>

## UMovieSceneCustomPrimitiveDataTrack::AddVector2DParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 167 · function

```
void UMovieSceneCustomPrimitiveDataTrack::AddVector2DParameterKey(uint8 CustomPrimitiveDataStartIndex,FFrameNumber Time,int32 RowIndex,FVector2D Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 167–191

```
169 Объявляет — UMovieSceneSection* NearestSection = SectionToKey;
170 Если (NearestSection == nullptr || (RowIndex != INDEX_NONE && NearestSection->GetRowIndex() != RowIndex))
172   Записывает в NearestSection значение MovieSceneHelpers::FindNearestSectionAtTime(Sections, Time, RowIndex)
174 Если (NearestSection == nullptr)
176   Записывает в NearestSection значение Cast<UMovieSceneCustomPrimitiveDataSection>(CreateNewSection())
178   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
179   Вызывает check(MovieScene)
181   Вызывает NearestSection->SetRange(MovieScene->GetPlaybackRange())
182   Вызывает Sections.Add(NearestSection)
184 Если (NearestSection != nullptr && NearestSection->TryModify())
186   Если (UMovieSceneCustomPrimitiveDataSection* NearestCustomPrimitiveDataSection = Cast<UMovieSceneCustomPrimitiveDataSection>(NearestSection))
188     Вызывает NearestCustomPrimitiveDataSection->AddVector2DParameterKey(*FString::FromInt(CustomPrimitiveDataStartIndex), Time, Value, DefaultInterpolation)
```

<a id="sym-1479193"></a>

## UMovieSceneCustomPrimitiveDataTrack::AddVectorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 193 · function

```
void UMovieSceneCustomPrimitiveDataTrack::AddVectorParameterKey(uint8 CustomPrimitiveDataStartIndex,FFrameNumber Time,FVector Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

Передаёт управление AddVectorParameterKey с аргументами CustomPrimitiveDataStartIndex, Time, INDEX_NONE, Value, DefaultInterpolation. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает AddVectorParameterKey(CustomPrimitiveDataStartIndex, Time, INDEX_NONE, Value, DefaultInterpolation)
```

<a id="sym-1479194"></a>

## UMovieSceneCustomPrimitiveDataTrack::AddVectorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 198 · function

```
void UMovieSceneCustomPrimitiveDataTrack::AddVectorParameterKey(uint8 CustomPrimitiveDataStartIndex,FFrameNumber Time,int32 RowIndex,FVector Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 198–222

```
200 Объявляет — UMovieSceneSection* NearestSection = SectionToKey;
201 Если (NearestSection == nullptr || (RowIndex != INDEX_NONE && NearestSection->GetRowIndex() != RowIndex))
203   Записывает в NearestSection значение MovieSceneHelpers::FindNearestSectionAtTime(Sections, Time, RowIndex)
205 Если (NearestSection == nullptr)
207   Записывает в NearestSection значение Cast<UMovieSceneCustomPrimitiveDataSection>(CreateNewSection())
209   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
210   Вызывает check(MovieScene)
212   Вызывает NearestSection->SetRange(MovieScene->GetPlaybackRange())
213   Вызывает Sections.Add(NearestSection)
215 Если (NearestSection != nullptr && NearestSection->TryModify())
217   Если (UMovieSceneCustomPrimitiveDataSection* NearestCustomPrimitiveDataSection = Cast<UMovieSceneCustomPrimitiveDataSection>(NearestSection))
219     Вызывает NearestCustomPrimitiveDataSection->AddVectorParameterKey(*FString::FromInt(CustomPrimitiveDataStartIndex), Time, Value, DefaultInterpolation)
```

<a id="sym-1479195"></a>

## UMovieSceneCustomPrimitiveDataTrack::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 224 · function

```
void UMovieSceneCustomPrimitiveDataTrack::AddColorParameterKey(uint8 CustomPrimitiveDataStartIndex,FFrameNumber Time,FLinearColor Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

Передаёт управление AddColorParameterKey с аргументами CustomPrimitiveDataStartIndex, Time, INDEX_NONE, Value, DefaultInterpolation. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает AddColorParameterKey(CustomPrimitiveDataStartIndex, Time, INDEX_NONE, Value, DefaultInterpolation)
```

<a id="sym-1479196"></a>

## UMovieSceneCustomPrimitiveDataTrack::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 229 · function

```
void UMovieSceneCustomPrimitiveDataTrack::AddColorParameterKey(uint8 CustomPrimitiveDataStartIndex,FFrameNumber Time,int32 RowIndex,FLinearColor Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 229–253

```
231 Объявляет — UMovieSceneSection* NearestSection = SectionToKey;
232 Если (NearestSection == nullptr || (RowIndex != INDEX_NONE && NearestSection->GetRowIndex() != RowIndex))
234   Записывает в NearestSection значение MovieSceneHelpers::FindNearestSectionAtTime(Sections, Time, RowIndex)
236 Если (NearestSection == nullptr)
238   Записывает в NearestSection значение Cast<UMovieSceneCustomPrimitiveDataSection>(CreateNewSection())
240   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
241   Вызывает check(MovieScene)
243   Вызывает NearestSection->SetRange(MovieScene->GetPlaybackRange())
244   Вызывает Sections.Add(NearestSection)
246 Если (NearestSection != nullptr && NearestSection->TryModify())
248   Если (UMovieSceneCustomPrimitiveDataSection* NearestCustomPrimitiveDataSection = Cast<UMovieSceneCustomPrimitiveDataSection>(NearestSection))
250     Вызывает NearestCustomPrimitiveDataSection->AddColorParameterKey(*FString::FromInt(CustomPrimitiveDataStartIndex), Time, Value, DefaultInterpolation)
```

<a id="sym-1479197"></a>

## UMovieSceneCustomPrimitiveDataTrack::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 256 · function

```
void UMovieSceneCustomPrimitiveDataTrack::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 256–260

```
259 Вызывает checkf(false, TEXT("This track should never have created entities for itself - this assertion indicates an error in the entity-component field"))
```

<a id="sym-1479198"></a>

## UMovieSceneCustomPrimitiveDataTrack::ExtendEntityImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 262 · function

```
void UMovieSceneCustomPrimitiveDataTrack::ExtendEntityImpl(UMovieSceneParameterSection * Section,UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 262–277

```
264 Объявляет — using namespace UE::MovieScene;
266 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
267 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
270 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddTag(TracksComponents->Tags.CustomPrimitiveData) // If the section has no valid blend type (legacy data), make it use absolute blending. // Otherwise, the base section class will add the appropriate blend type tag in BuildDefaultComponents. .AddTagConditional(BuiltInComponents->Tags.AbsoluteBlend, !Section->GetBlendType().IsValid()) )
```

<a id="sym-1479199"></a>

## UMovieSceneCustomPrimitiveDataTrack::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 279 · function

```
bool UMovieSceneCustomPrimitiveDataTrack::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 279–308

```
281 Объявляет — const FMovieSceneTrackEvaluationField& LocalEvaluationField = GetEvaluationField();
283 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : LocalEvaluationField.Entries)
285   Объявляет — UMovieSceneCustomPrimitiveDataSection* CPDSection = Cast<UMovieSceneCustomPrimitiveDataSection>(Entry.Section);
286   Если (CPDSection)
288     Если (IsRowEvalDisabled(Entry.Section->GetRowIndex()))
290       Переходит к следующей итерации — continue;
293     Объявляет — TRange<FFrameNumber> SectionEffectiveRange = TRange<FFrameNumber>::Intersection(EffectiveRange, Entry.Range);
294     Если (!SectionEffectiveRange.IsEmpty())
296       Объявляет — FMovieSceneEvaluationFieldEntityMetaData SectionMetaData = InMetaData;
297       Записывает в SectionMetaData.Flags значение Entry.Flags
298       Если (Entry.Section)
300         Записывает в SectionMetaData.Condition значение MovieSceneHelpers::GetSequenceCondition(this, Entry.Section, true)
302       Вызывает CPDSection->ExternalPopulateEvaluationField(SectionEffectiveRange, SectionMetaData, OutFieldBuilder)
307 Возвращает true
```

<a id="sym-1479200"></a>

## UMovieSceneCustomPrimitiveDataTrack::GetCPDMaterialData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 313 · function

```
void UMovieSceneCustomPrimitiveDataTrack::GetCPDMaterialData(IMovieScenePlayer & Player,FGuid BoundObjectId,FMovieSceneSequenceID SequenceID,TSortedMap<uint8,TArray<FCustomPrimitiveDataMaterialParametersData>> & OutCPDMaterialData)
```

AST · строки 313–378

```
316 Вызывает OutCPDMaterialData.Empty()
318 Объявляет — auto FindMaterialData = [this, &OutCPDMaterialData](EMaterialParameterType ParameterType, UMaterialInterface* MaterialInterface, const FComponentMaterialInfo& MaterialInfo) { TMap<FMaterialParameterInfo, FMaterialParameterMetadata> Parameters; MaterialInterface->GetAllParametersOfType(ParameterType, Parameters); for (const TPair<FMaterialParameterInfo, FMaterialParameterMetadata>& Parameter : Parameters) { const FMaterialParameterInfo& ParameterInfo = Parameter.Key; const FMaterialParameterMetadata& ParameterMetadata = Parameter.Value; if (ParameterMetadata.PrimitiveDataIndex > INDEX_NONE) { OutCPDMaterialData.FindOrAdd(ParameterMetadata.PrimitiveDataIndex).Add( { ParameterType, MaterialInfo, ParameterInfo, MaterialInterface }); } } };
343 Перебор — for (TWeakObjectPtr<> WeakObject : Player.FindBoundObjects(BoundObjectId, SequenceID))
345   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(WeakObject.Get()))
348     Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(SceneComponent))
350       Объявляет — int32 NumMaterials = PrimitiveComponent->GetNumMaterials();
351       Объявляет — TArray<FName> MaterialSlotNames = PrimitiveComponent->GetMaterialSlotNames();
352       Объявляет — UMeshComponent* MeshComponent = Cast<UMeshComponent>(SceneComponent);
353       Если (NumMaterials > 0 || MeshComponent)
355         Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; MaterialIndex++)
357           Если (UMaterialInterface* IndexedMaterial = PrimitiveComponent->GetMaterial(MaterialIndex))
359             Объявляет — FName MaterialSlotName = MaterialSlotNames.IsValidIndex(MaterialIndex) ? MaterialSlotNames[MaterialIndex] : FName();
360             Объявляет — FComponentMaterialInfo MaterialInfo{ MaterialSlotName, MaterialIndex, EComponentMaterialType::IndexedMaterial };
361             Вызывает FindMaterialData(EMaterialParameterType::Scalar, IndexedMaterial, MaterialInfo)
362             Вызывает FindMaterialData(EMaterialParameterType::Vector, IndexedMaterial, MaterialInfo)
365         Если (MeshComponent)
367           Если (UMaterialInterface* OverlayMaterial = MeshComponent->GetOverlayMaterial())
369             Объявляет — FComponentMaterialInfo MaterialInfo{ FName(), 0, EComponentMaterialType::OverlayMaterial };
370             Вызывает FindMaterialData(EMaterialParameterType::Scalar, OverlayMaterial, MaterialInfo)
371             Вызывает FindMaterialData(EMaterialParameterType::Vector, OverlayMaterial, MaterialInfo)
```

<a id="sym-1479201"></a>

## UMovieSceneCustomPrimitiveDataTrack::GetCPDMaterialData::__anon1e6550000102

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 319 · function

```
UMovieSceneCustomPrimitiveDataTrack::GetCPDMaterialData::__anon1e6550000102(EMaterialParameterType ParameterType, UMaterialInterface* MaterialInterface, const FComponentMaterialInfo& MaterialInfo)
```

Лямбда AST · строки 319–340

```
318 Захват лямбды — [this, &OutCPDMaterialData]
320 Объявляет — TMap<FMaterialParameterInfo, FMaterialParameterMetadata> Parameters;
322 Вызывает MaterialInterface->GetAllParametersOfType(ParameterType, Parameters)
324 Перебор — for (const TPair<FMaterialParameterInfo, FMaterialParameterMetadata>& Parameter : Parameters)
326   Объявляет — const FMaterialParameterInfo& ParameterInfo = Parameter.Key;
327   Объявляет — const FMaterialParameterMetadata& ParameterMetadata = Parameter.Value;
329   Если (ParameterMetadata.PrimitiveDataIndex > INDEX_NONE)
331     Вызывает OutCPDMaterialData.FindOrAdd(ParameterMetadata.PrimitiveDataIndex).Add( { ParameterType, MaterialInfo, ParameterInfo, MaterialInterface })
```

<a id="sym-1479202"></a>

## UMovieSceneCustomPrimitiveDataTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneCustomPrimitiveDataTrack.cpp, строка 381 · function

```
FText UMovieSceneCustomPrimitiveDataTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CustomPrimitiveDataTrackName", "Custom Primitive Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает LOCTEXT("CustomPrimitiveDataTrackName", "Custom Primitive Data")
```

<a id="sym-1479203"></a>

## UMovieSceneDataLayerTrack::UMovieSceneDataLayerTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDataLayerTrack.cpp, строка 10 · function

```
UMovieSceneDataLayerTrack::UMovieSceneDataLayerTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в EvalOptions.bEvaluateInPreroll значение EvalOptions.bEvaluateInPostroll = true
```

<a id="sym-1479204"></a>

## UMovieSceneDataLayerTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDataLayerTrack.cpp, строка 16 · function

```
bool UMovieSceneDataLayerTrack::IsEmpty() const
```

AST · строки 16–19

```
18 Возвращает Sections.Num() == 0
```

<a id="sym-1479205"></a>

## UMovieSceneDataLayerTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDataLayerTrack.cpp, строка 21 · function

```
void UMovieSceneDataLayerTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Sections.Add(&Section)
```

<a id="sym-1479206"></a>

## UMovieSceneDataLayerTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDataLayerTrack.cpp, строка 26 · function

```
void UMovieSceneDataLayerTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Sections.Remove(&Section)
```

<a id="sym-1479207"></a>

## UMovieSceneDataLayerTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDataLayerTrack.cpp, строка 31 · function

```
void UMovieSceneDataLayerTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1479208"></a>

## UMovieSceneDataLayerTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDataLayerTrack.cpp, строка 36 · function

```
bool UMovieSceneDataLayerTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 36–39

```
38 Возвращает SectionClass == UMovieSceneDataLayerSection::StaticClass()
```

<a id="sym-1479209"></a>

## UMovieSceneDataLayerTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDataLayerTrack.cpp, строка 41 · function

```
UMovieSceneSection * UMovieSceneDataLayerTrack::CreateNewSection()
```

AST · строки 41–44

```
43 Возвращает NewObject<UMovieSceneDataLayerSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479210"></a>

## UMovieSceneDataLayerTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDataLayerTrack.cpp, строка 46 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneDataLayerTrack::GetAllSections() const
```

Границы Ctags · строки 46–49

```
48 Возвращает Sections
```

<a id="sym-1479211"></a>

## UMovieSceneDataLayerTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDataLayerTrack.cpp, строка 51 · function

```
bool UMovieSceneDataLayerTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479212"></a>

## UMovieSceneDataLayerTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDataLayerTrack.cpp, строка 58 · function

```
FText UMovieSceneDataLayerTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Data Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LOCTEXT("DisplayName", "Data Layer")
```

<a id="sym-1479213"></a>

## UMovieSceneDoubleTrack::UMovieSceneDoubleTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDoubleTrack.cpp, строка 8 · function

```
UMovieSceneDoubleTrack::UMovieSceneDoubleTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super( ObjectInitializer )
11 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-1479214"></a>

## UMovieSceneDoubleTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDoubleTrack.cpp, строка 14 · function

```
bool UMovieSceneDoubleTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 14–17

```
16 Возвращает SectionClass == UMovieSceneDoubleSection::StaticClass()
```

<a id="sym-1479215"></a>

## UMovieSceneDoubleTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneDoubleTrack.cpp, строка 19 · function

```
UMovieSceneSection * UMovieSceneDoubleTrack::CreateNewSection()
```

AST · строки 19–22

```
21 Возвращает NewObject<UMovieSceneDoubleSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479216"></a>

## UMovieSceneEnumTrack::UMovieSceneEnumTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEnumTrack.cpp, строка 8 · function

```
UMovieSceneEnumTrack::UMovieSceneEnumTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super( ObjectInitializer )
10 Пустое тело функции.
```

<a id="sym-1479217"></a>

## UMovieSceneEnumTrack::PostLoad

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEnumTrack.cpp, строка 13 · function

```
void UMovieSceneEnumTrack::PostLoad()
```

AST · строки 13–17

```
15 Вызывает Super::PostLoad()
16 Вызывает SetEnum(Enum)
```

<a id="sym-1479218"></a>

## UMovieSceneEnumTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEnumTrack.cpp, строка 19 · function

```
bool UMovieSceneEnumTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 19–22

```
21 Возвращает SectionClass == UMovieSceneEnumSection::StaticClass()
```

<a id="sym-1479219"></a>

## UMovieSceneEnumTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEnumTrack.cpp, строка 24 · function

```
UMovieSceneSection * UMovieSceneEnumTrack::CreateNewSection()
```

AST · строки 24–29

```
26 Объявляет — UMovieSceneEnumSection* NewEnumSection = NewObject<UMovieSceneEnumSection>(this, NAME_None, RF_Transactional);
27 Вызывает NewEnumSection->EnumCurve.SetEnum(Enum)
28 Возвращает NewEnumSection
```

<a id="sym-1479220"></a>

## UMovieSceneEnumTrack::SetEnum

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEnumTrack.cpp, строка 31 · function

```
void UMovieSceneEnumTrack::SetEnum(UEnum * InEnum)
```

AST · строки 31–42

```
33 Записывает в Enum значение InEnum
35 Перебор — for (UMovieSceneSection* Section : Sections)
37   Если (UMovieSceneEnumSection* EnumSection = Cast<UMovieSceneEnumSection>(Section))
39     Вызывает EnumSection->EnumCurve.SetEnum(Enum)
```

<a id="sym-1479221"></a>

## UMovieSceneEnumTrack::GetEnum

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEnumTrack.cpp, строка 44 · function

```
UEnum * UMovieSceneEnumTrack::GetEnum() const
```

AST · строки 44–47

```
46 Возвращает Enum
```

<a id="sym-1479222"></a>

## UMovieSceneEulerTransformTrack::UMovieSceneEulerTransformTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEulerTransformTrack.cpp, строка 9 · function

```
UMovieSceneEulerTransformTrack::UMovieSceneEulerTransformTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–19

```
10 Инициализирует — : Super(ObjectInitializer)
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13   Записывает в TrackTint значение FColor(65, 173, 164, 65)
16 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
18 Записывает в EvalOptions.bEvaluateNearestSection_DEPRECATED значение EvalOptions.bCanEvaluateNearestSection = true
```

<a id="sym-1479223"></a>

## UMovieSceneEulerTransformTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEulerTransformTrack.cpp, строка 21 · function

```
bool UMovieSceneEulerTransformTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 21–24

```
23 Возвращает SectionClass == UMovieScene3DTransformSection::StaticClass()
```

<a id="sym-1479224"></a>

## UMovieSceneEulerTransformTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEulerTransformTrack.cpp, строка 26 · function

```
UMovieSceneSection * UMovieSceneEulerTransformTrack::CreateNewSection()
```

AST · строки 26–29

```
28 Возвращает NewObject<UMovieScene3DTransformSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479225"></a>

## UMovieSceneEventTrack::Serialize

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 24 · function

```
void UMovieSceneEventTrack::Serialize(FArchive & Ar)
```

AST · строки 24–38

```
26 Вызывает Ar.UsingCustomVersion(FMovieSceneEvaluationCustomVersion::GUID)
28 Если (Ar.IsLoading())
30   Если (Ar.CustomVer(FMovieSceneEvaluationCustomVersion::GUID) < FMovieSceneEvaluationCustomVersion::EntityManager)
33     Записывает в EventPosition значение EFireEventsAtPosition::AfterSpawn
37 Вызывает Super::Serialize(Ar)
```

<a id="sym-1479226"></a>

## UMovieSceneEventTrack::PostRename

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 40 · function

```
void UMovieSceneEventTrack::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 40–54

```
42 Если (OldOuter != GetOuter())
44   Вызывает Super::PostRename(OldOuter, OldName)
46   Перебор — for (UMovieSceneSection* Section : Sections)
48     Если (UMovieSceneEventSectionBase* EventSection = Cast<UMovieSceneEventSectionBase>(Section))
50       Вызывает EventSection->PostDuplicateSectionEvent.Execute(EventSection)
```

<a id="sym-1479227"></a>

## UMovieSceneEventTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 57 · function

```
void UMovieSceneEventTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Sections.Add(&Section)
```

<a id="sym-1479228"></a>

## UMovieSceneEventTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 63 · function

```
bool UMovieSceneEventTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 63–66

```
65 Возвращает SectionClass == UMovieSceneEventSection::StaticClass()
```

<a id="sym-1479229"></a>

## UMovieSceneEventTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 68 · function

```
UMovieSceneSection * UMovieSceneEventTrack::CreateNewSection()
```

AST · строки 68–71

```
70 Возвращает NewObject<UMovieSceneEventTriggerSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479230"></a>

## UMovieSceneEventTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 74 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneEventTrack::GetAllSections() const
```

Границы Ctags · строки 74–77

```
76 Возвращает Sections
```

<a id="sym-1479231"></a>

## UMovieSceneEventTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 80 · function

```
bool UMovieSceneEventTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479232"></a>

## UMovieSceneEventTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 86 · function

```
bool UMovieSceneEventTrack::IsEmpty() const
```

AST · строки 86–89

```
88 Возвращает (Sections.Num() == 0)
```

<a id="sym-1479233"></a>

## UMovieSceneEventTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 92 · function

```
void UMovieSceneEventTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает Sections.Empty()
```

<a id="sym-1479234"></a>

## UMovieSceneEventTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 98 · function

```
void UMovieSceneEventTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает Sections.Remove(&Section)
```

<a id="sym-1479235"></a>

## UMovieSceneEventTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 103 · function

```
void UMovieSceneEventTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1479236"></a>

## UMovieSceneEventTrack::CustomCompile

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 108 · function

```
EMovieSceneCompileResult UMovieSceneEventTrack::CustomCompile(FMovieSceneEvaluationTrack & Track,const FMovieSceneTrackCompilerArgs & Args) const
```

AST · строки 108–118

```
111 Объявляет — const bool bContainsLegacySections = Sections.ContainsByPredicate([](UMovieSceneSection* InSection){ return InSection && InSection->IsA<UMovieSceneEventSection>(); });
112 Если (!bContainsLegacySections)
114   Возвращает EMovieSceneCompileResult::Failure
117 Возвращает Compile(Track, Args)
```

<a id="sym-1479237"></a>

## UMovieSceneEventTrack::CustomCompile::__anonae87cef40102

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 111 · function

```
UMovieSceneEventTrack::CustomCompile::__anonae87cef40102(UMovieSceneSection* InSection)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает InSection && InSection->IsA<UMovieSceneEventSection>()
```

<a id="sym-1479238"></a>

## UMovieSceneEventTrack::CreateTemplateForSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 120 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneEventTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 120–128

```
122 Если (const UMovieSceneEventSection* LegacyEventSection = Cast<const UMovieSceneEventSection>(&InSection))
124   Возвращает FMovieSceneEventSectionTemplate(*LegacyEventSection, *this)
127 Возвращает FMovieSceneEvalTemplatePtr()
```

<a id="sym-1479239"></a>

## UMovieSceneEventTrack::PostCompile

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 130 · function

```
void UMovieSceneEventTrack::PostCompile(FMovieSceneEvaluationTrack & Track,const FMovieSceneTrackCompilerArgs & Args) const
```

AST · строки 130–149

```
132 Выбор ветви — switch (EventPosition)
134   Ветка EFireEventsAtPosition::AtStartOfEvaluation
135     Вызывает Track.SetEvaluationGroup(IMovieSceneTracksModule::GetEvaluationGroupName(EBuiltInEvaluationGroup::PreEvaluation))
136     Выходит из ближайшего цикла или switch — break;
138   Ветка EFireEventsAtPosition::AtEndOfEvaluation
139     Вызывает Track.SetEvaluationGroup(IMovieSceneTracksModule::GetEvaluationGroupName(EBuiltInEvaluationGroup::PostEvaluation))
140     Выходит из ближайшего цикла или switch — break;
142   Ветка default
143     Вызывает Track.SetEvaluationGroup(IMovieSceneTracksModule::GetEvaluationGroupName(EBuiltInEvaluationGroup::SpawnObjects))
144     Вызывает Track.SetEvaluationPriority(UMovieSceneSpawnTrack::GetEvaluationPriority() - 100)
145     Выходит из ближайшего цикла или switch — break;
148 Вызывает Track.SetEvaluationMethod(EEvaluationMethod::Swept)
```

<a id="sym-1479240"></a>

## UMovieSceneEventTrack::PopulateDeterminismData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 151 · function

```
void UMovieSceneEventTrack::PopulateDeterminismData(FMovieSceneDeterminismData & OutData,const TRange<FFrameNumber> & Range) const
```

AST · строки 151–155

```
153 Записывает в OutData.bParentSequenceRequiresLowerFence значение true
154 Записывает в OutData.bParentSequenceRequiresUpperFence значение true
```

<a id="sym-1479241"></a>

## UMovieSceneEventTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneEventTrack.cpp, строка 159 · function

```
FText UMovieSceneEventTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Events". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает LOCTEXT("TrackName", "Events")
```

<a id="sym-1479242"></a>

## UMovieSceneFadeTrack::UMovieSceneFadeTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneFadeTrack.cpp, строка 14 · function

```
UMovieSceneFadeTrack::UMovieSceneFadeTrack(const FObjectInitializer & Init)
```

AST · строки 14–18

```
15 Инициализирует — : Super(Init)
17 Записывает в EvalOptions.bEvaluateNearestSection_DEPRECATED значение EvalOptions.bCanEvaluateNearestSection = true
```

<a id="sym-1479243"></a>

## UMovieSceneFadeTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneFadeTrack.cpp, строка 20 · function

```
bool UMovieSceneFadeTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 20–23

```
22 Возвращает SectionClass == UMovieSceneFadeSection::StaticClass()
```

<a id="sym-1479244"></a>

## UMovieSceneFadeTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneFadeTrack.cpp, строка 25 · function

```
UMovieSceneSection * UMovieSceneFadeTrack::CreateNewSection()
```

AST · строки 25–28

```
27 Возвращает NewObject<UMovieSceneFadeSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479245"></a>

## UMovieSceneFadeTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneFadeTrack.cpp, строка 31 · function

```
FText UMovieSceneFadeTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Fade". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("TrackName", "Fade")
```

<a id="sym-1479246"></a>

## UMovieSceneFloatTrack::UMovieSceneFloatTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneFloatTrack.cpp, строка 8 · function

```
UMovieSceneFloatTrack::UMovieSceneFloatTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super( ObjectInitializer )
11 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-1479247"></a>

## UMovieSceneFloatTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneFloatTrack.cpp, строка 14 · function

```
bool UMovieSceneFloatTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 14–17

```
16 Возвращает SectionClass == UMovieSceneFloatSection::StaticClass()
```

<a id="sym-1479248"></a>

## UMovieSceneFloatTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneFloatTrack.cpp, строка 19 · function

```
UMovieSceneSection * UMovieSceneFloatTrack::CreateNewSection()
```

AST · строки 19–22

```
21 Возвращает NewObject<UMovieSceneFloatSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479249"></a>

## UMovieSceneIntegerTrack::UMovieSceneIntegerTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneIntegerTrack.cpp, строка 8 · function

```
UMovieSceneIntegerTrack::UMovieSceneIntegerTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super( ObjectInitializer )
11 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-1479250"></a>

## UMovieSceneIntegerTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneIntegerTrack.cpp, строка 14 · function

```
bool UMovieSceneIntegerTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 14–17

```
16 Возвращает SectionClass == UMovieSceneIntegerSection::StaticClass()
```

<a id="sym-1479251"></a>

## UMovieSceneIntegerTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneIntegerTrack.cpp, строка 19 · function

```
UMovieSceneSection * UMovieSceneIntegerTrack::CreateNewSection()
```

AST · строки 19–22

```
21 Возвращает NewObject<UMovieSceneIntegerSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479252"></a>

## UMovieSceneLevelVisibilityTrack::UMovieSceneLevelVisibilityTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneLevelVisibilityTrack.cpp, строка 13 · function

```
UMovieSceneLevelVisibilityTrack::UMovieSceneLevelVisibilityTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super( ObjectInitializer )
15 Пустое тело функции.
```

<a id="sym-1479253"></a>

## UMovieSceneLevelVisibilityTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneLevelVisibilityTrack.cpp, строка 19 · function

```
bool UMovieSceneLevelVisibilityTrack::IsEmpty() const
```

AST · строки 19–22

```
21 Возвращает Sections.Num() == 0
```

<a id="sym-1479254"></a>

## UMovieSceneLevelVisibilityTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneLevelVisibilityTrack.cpp, строка 25 · function

```
void UMovieSceneLevelVisibilityTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Sections.Add(&Section)
```

<a id="sym-1479255"></a>

## UMovieSceneLevelVisibilityTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneLevelVisibilityTrack.cpp, строка 31 · function

```
void UMovieSceneLevelVisibilityTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Sections.Remove(&Section)
```

<a id="sym-1479256"></a>

## UMovieSceneLevelVisibilityTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneLevelVisibilityTrack.cpp, строка 36 · function

```
void UMovieSceneLevelVisibilityTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1479257"></a>

## UMovieSceneLevelVisibilityTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneLevelVisibilityTrack.cpp, строка 41 · function

```
bool UMovieSceneLevelVisibilityTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 41–44

```
43 Возвращает SectionClass == UMovieSceneLevelVisibilitySection::StaticClass()
```

<a id="sym-1479258"></a>

## UMovieSceneLevelVisibilityTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneLevelVisibilityTrack.cpp, строка 46 · function

```
UMovieSceneSection * UMovieSceneLevelVisibilityTrack::CreateNewSection()
```

AST · строки 46–49

```
48 Возвращает NewObject<UMovieSceneLevelVisibilitySection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479259"></a>

## UMovieSceneLevelVisibilityTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneLevelVisibilityTrack.cpp, строка 52 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneLevelVisibilityTrack::GetAllSections() const
```

Границы Ctags · строки 52–55

```
54 Возвращает Sections
```

<a id="sym-1479260"></a>

## UMovieSceneLevelVisibilityTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneLevelVisibilityTrack.cpp, строка 58 · function

```
bool UMovieSceneLevelVisibilityTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479261"></a>

## UMovieSceneLevelVisibilityTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneLevelVisibilityTrack.cpp, строка 65 · function

```
FText UMovieSceneLevelVisibilityTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Level Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает LOCTEXT("DisplayName", "Level Visibility")
```

<a id="sym-1479262"></a>

## UMovieSceneMaterialParameterCollectionTrack::UMovieSceneMaterialParameterCollectionTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialParameterCollectionTrack.cpp, строка 16 · function

```
UMovieSceneMaterialParameterCollectionTrack::UMovieSceneMaterialParameterCollectionTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–22

```
17 Инициализирует — : Super(ObjectInitializer)
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в TrackTint значение FColor(64,192,64,65)
```

<a id="sym-1479263"></a>

## UMovieSceneMaterialParameterCollectionTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialParameterCollectionTrack.cpp, строка 24 · function

```
UMovieSceneSection * UMovieSceneMaterialParameterCollectionTrack::CreateNewSection()
```

AST · строки 24–30

```
26 Объявляет — UMovieSceneSection* NewSection = NewObject<UMovieSceneParameterSection>(this, NAME_None, RF_Transactional);
27 Вызывает NewSection->SetBlendType(EMovieSceneBlendType::Absolute)
28 Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
29 Возвращает NewSection
```

<a id="sym-1479264"></a>

## UMovieSceneMaterialParameterCollectionTrack::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialParameterCollectionTrack.cpp, строка 32 · function

```
void UMovieSceneMaterialParameterCollectionTrack::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 32–36

```
35 Вызывает checkf(false, TEXT("This track should never have created entities for itself - this assertion indicates an error in the entity-component field"))
```

<a id="sym-1479265"></a>

## UMovieSceneMaterialParameterCollectionTrack::ExtendEntityImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialParameterCollectionTrack.cpp, строка 38 · function

```
void UMovieSceneMaterialParameterCollectionTrack::ExtendEntityImpl(UMovieSceneParameterSection * Section,UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 38–54

```
40 Объявляет — using namespace UE::MovieScene;
42 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
43 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
46 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(TracksComponents->MPC, MPC) .AddTag(BuiltInComponents->Tags.Root) // If the section has no valid blend type (legacy data), make it use absolute blending. // Otherwise, the base section class will add the appropriate blend type tag in BuildDefaultComponents. .AddTagConditional(BuiltInComponents->Tags.AbsoluteBlend, !Section->GetBlendType().IsValid()) )
```

<a id="sym-1479266"></a>

## UMovieSceneMaterialParameterCollectionTrack::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialParameterCollectionTrack.cpp, строка 56 · function

```
bool UMovieSceneMaterialParameterCollectionTrack::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 56–94

```
58 Объявляет — const FMovieSceneTrackEvaluationField& LocalEvaluationField = GetEvaluationField();
61 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : LocalEvaluationField.Entries)
63   Объявляет — UMovieSceneParameterSection* ParameterSection = Cast<UMovieSceneParameterSection>(Entry.Section);
64   Объявляет — UMovieSceneComponentMaterialParameterSection* ComponentMaterialParameterSection = Cast<UMovieSceneComponentMaterialParameterSection>(Entry.Section);
65   Если (ParameterSection || ComponentMaterialParameterSection)
67     Если (IsRowEvalDisabled(Entry.Section->GetRowIndex()))
69       Переходит к следующей итерации — continue;
72     Объявляет — TRange<FFrameNumber> SectionEffectiveRange = TRange<FFrameNumber>::Intersection(EffectiveRange, Entry.Range);
73     Если (!SectionEffectiveRange.IsEmpty())
75       Объявляет — FMovieSceneEvaluationFieldEntityMetaData SectionMetaData = InMetaData;
76       Записывает в SectionMetaData.Flags значение Entry.Flags
77       Если (Entry.Section)
79         Записывает в SectionMetaData.Condition значение MovieSceneHelpers::GetSequenceCondition(this, Entry.Section, true)
81       Если (ParameterSection)
83         Вызывает ParameterSection->ExternalPopulateEvaluationField(SectionEffectiveRange, SectionMetaData, OutFieldBuilder)
85       Иначе
85         Если (ComponentMaterialParameterSection)
87           Вызывает ComponentMaterialParameterSection->ExternalPopulateEvaluationField(SectionEffectiveRange, SectionMetaData, OutFieldBuilder)
93 Возвращает true
```

<a id="sym-1479267"></a>

## UMovieSceneMaterialParameterCollectionTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialParameterCollectionTrack.cpp, строка 96 · function

```
bool UMovieSceneMaterialParameterCollectionTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 96–99

```
98 Возвращает SectionClass == UMovieSceneComponentMaterialParameterSection::StaticClass() || SectionClass == UMovieSceneParameterSection::StaticClass()
```

<a id="sym-1479268"></a>

## UMovieSceneMaterialParameterCollectionTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialParameterCollectionTrack.cpp, строка 102 · function

```
FText UMovieSceneMaterialParameterCollectionTrack::GetDefaultDisplayName() const
```

AST · строки 102–110

```
104 Если (MPC)
106   Возвращает FText::FromString(MPC->GetName())
109 Возвращает LOCTEXT("DefaultTrackName", "Material Parameter Collection")
```

<a id="sym-1479269"></a>

## UMovieSceneMaterialParameterCollectionTrack::PostLoad

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialParameterCollectionTrack.cpp, строка 115 · function

```
void UMovieSceneMaterialParameterCollectionTrack::PostLoad()
```

AST · строки 115–125

```
117 Если (!GetDisplayName_Internal().IsEmpty() && MPC && GetDisplayName_Internal().EqualTo(FText::FromString(MPC->GetName())))
119   Объявляет — UMovieSceneSequence* Sequence = GetTypedOuter<UMovieSceneSequence>();
120   Вызывает UE_LOGF(LogMovieScene, Display, "Material Parameter Collection Track: Removing display name %ls from %ls because it is identical to the material name and track names are now derived from the material name", *MPC->GetName(), *GetNameSafe(Sequence))
121   Вызывает SetDisplayName(FText::GetEmpty())
124 Вызывает Super::PostLoad()
```

<a id="sym-1479270"></a>

## UMovieSceneMaterialTrack::UMovieSceneMaterialTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 22 · function

```
UMovieSceneMaterialTrack::UMovieSceneMaterialTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–34

```
23 Инициализирует — : Super(ObjectInitializer)
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Записывает в TrackTint значение FColor(64,192,64,65)
29 Записывает в BuiltInTreePopulationMode значение ETreePopulationMode::Blended
31 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
32 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Additive)
33 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::AdditiveFromBase)
```

<a id="sym-1479271"></a>

## UMovieSceneMaterialTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 37 · function

```
bool UMovieSceneMaterialTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 37–40

```
39 Возвращает SectionClass == UMovieSceneComponentMaterialParameterSection::StaticClass() || SectionClass == UMovieSceneParameterSection::StaticClass()
```

<a id="sym-1479272"></a>

## UMovieSceneMaterialTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 43 · function

```
UMovieSceneSection * UMovieSceneMaterialTrack::CreateNewSection()
```

AST · строки 43–48

```
45 Объявляет — UMovieSceneSection* NewSection = NewObject<UMovieSceneComponentMaterialParameterSection>(this, NAME_None, RF_Transactional);
46 Вызывает NewSection->SetBlendType(EMovieSceneBlendType::Absolute)
47 Возвращает NewSection
```

<a id="sym-1479273"></a>

## UMovieSceneMaterialTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 51 · function

```
void UMovieSceneMaterialTrack::RemoveAllAnimationData()
```

AST · строки 51–55

```
53 Вызывает Sections.Empty()
54 Записывает в SectionToKey значение nullptr
```

<a id="sym-1479274"></a>

## UMovieSceneMaterialTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 58 · function

```
bool UMovieSceneMaterialTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479275"></a>

## UMovieSceneMaterialTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 64 · function

```
void UMovieSceneMaterialTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 64–72

```
66 Вызывает Sections.Add(&Section)
68 Если (Sections.Num() > 1)
70   Вызывает SetSectionToKey(&Section)
```

<a id="sym-1479276"></a>

## UMovieSceneMaterialTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 75 · function

```
void UMovieSceneMaterialTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 75–89

```
77 Вызывает Sections.Remove(&Section)
78 Если (SectionToKey == &Section)
80   Если (Sections.Num() > 0)
82     Записывает в SectionToKey значение Sections[0]
84   Иначе
86     Записывает в SectionToKey значение nullptr
```

<a id="sym-1479277"></a>

## UMovieSceneMaterialTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 91 · function

```
void UMovieSceneMaterialTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 91–101

```
93 Объявляет — bool bResetSectionToKey = (SectionToKey == Sections[SectionIndex]);
95 Вызывает Sections.RemoveAt(SectionIndex)
97 Если (bResetSectionToKey)
99   Записывает в SectionToKey значение Sections.Num() > 0 ? Sections[0] : nullptr
```

<a id="sym-1479278"></a>

## UMovieSceneMaterialTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 104 · function

```
bool UMovieSceneMaterialTrack::IsEmpty() const
```

AST · строки 104–107

```
106 Возвращает Sections.Num() == 0
```

<a id="sym-1479279"></a>

## UMovieSceneMaterialTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 109 · function

```
bool UMovieSceneMaterialTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–112

```
111 Возвращает true
```

<a id="sym-1479280"></a>

## UMovieSceneMaterialTrack::SetSectionToKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 114 · function

```
void UMovieSceneMaterialTrack::SetSectionToKey(UMovieSceneSection * InSection)
```

Выполняет присваивание SectionToKey из InSection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в SectionToKey значение InSection
```

<a id="sym-1479281"></a>

## UMovieSceneMaterialTrack::GetSectionToKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 119 · function

```
UMovieSceneSection * UMovieSceneMaterialTrack::GetSectionToKey() const
```

AST · строки 119–122

```
121 Возвращает SectionToKey
```

<a id="sym-1479282"></a>

## UMovieSceneMaterialTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 124 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneMaterialTrack::GetAllSections() const
```

Границы Ctags · строки 124–127

```
126 Возвращает Sections
```

<a id="sym-1479283"></a>

## UMovieSceneMaterialTrack::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 130 · function

```
void UMovieSceneMaterialTrack::AddScalarParameterKey(FName ParameterName,FFrameNumber Time,float Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 130–133

```
132 Вызывает AddScalarParameterKey(FMaterialParameterInfo(ParameterName), Time, INDEX_NONE, Value, FString(), FString(), DefaultInterpolation)
```

<a id="sym-1479284"></a>

## UMovieSceneMaterialTrack::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 135 · function

```
void UMovieSceneMaterialTrack::AddScalarParameterKey(FName ParameterName,FFrameNumber Time,int32 RowIndex,float Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 135–138

```
137 Вызывает AddScalarParameterKey(FMaterialParameterInfo(ParameterName), Time, RowIndex, Value, FString(), FString(), DefaultInterpolation)
```

<a id="sym-1479285"></a>

## UMovieSceneMaterialTrack::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 140 · function

```
void UMovieSceneMaterialTrack::AddScalarParameterKey(const FMaterialParameterInfo & ParameterInfo,FFrameNumber Time,float Value,const FString & InLayerName,const FString & InAssetName,EMovieSceneKeyInterpolation DefaultInterpolation)
```

Передаёт управление AddScalarParameterKey с аргументами ParameterInfo, Time, INDEX_NONE, Value, InLayerName, InAssetName, DefaultInterpolation. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает AddScalarParameterKey(ParameterInfo, Time, INDEX_NONE, Value, InLayerName, InAssetName, DefaultInterpolation)
```

<a id="sym-1479286"></a>

## UMovieSceneMaterialTrack::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 145 · function

```
void UMovieSceneMaterialTrack::AddScalarParameterKey(const FMaterialParameterInfo & ParameterInfo,FFrameNumber Time,int32 RowIndex,float Value,const FString & InLayerName,const FString & InAssetName,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 145–174

```
147 Объявляет — UMovieSceneSection* NearestSection = SectionToKey;
148 Если (NearestSection == nullptr || (RowIndex != INDEX_NONE && NearestSection->GetRowIndex() != RowIndex))
150   Записывает в NearestSection значение MovieSceneHelpers::FindNearestSectionAtTime(Sections, Time, RowIndex)
152 Если (NearestSection == nullptr)
154   Записывает в NearestSection значение CreateNewSection()
156   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
157   Вызывает check(MovieScene)
159   Вызывает NearestSection->SetRange(MovieScene->GetPlaybackRange())
160   Вызывает Sections.Add(NearestSection)
162 Если (NearestSection != nullptr && NearestSection->TryModify())
165   Если (UMovieSceneParameterSection* NearestParameterSection = Cast<UMovieSceneParameterSection>(NearestSection))
167     Вызывает NearestParameterSection->AddScalarParameterKey(ParameterInfo.Name, Time, Value, DefaultInterpolation)
169   Иначе
169     Если (UMovieSceneComponentMaterialParameterSection* NearestComponentMaterialParameterSection = Cast<UMovieSceneComponentMaterialParameterSection>(NearestSection))
171       Вызывает NearestComponentMaterialParameterSection->AddScalarParameterKey(ParameterInfo, Time, Value, InLayerName, InAssetName, DefaultInterpolation)
```

<a id="sym-1479287"></a>

## UMovieSceneMaterialTrack::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 177 · function

```
void UMovieSceneMaterialTrack::AddColorParameterKey(FName ParameterName,FFrameNumber Time,FLinearColor Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 177–180

```
179 Вызывает AddColorParameterKey(FMaterialParameterInfo(ParameterName), Time, INDEX_NONE, Value, FString(), FString(), DefaultInterpolation)
```

<a id="sym-1479288"></a>

## UMovieSceneMaterialTrack::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 183 · function

```
void UMovieSceneMaterialTrack::AddColorParameterKey(FName ParameterName,FFrameNumber Time,int32 RowIndex,FLinearColor Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 183–186

```
185 Вызывает AddColorParameterKey(FMaterialParameterInfo(ParameterName), Time, RowIndex, Value, FString(), FString(), DefaultInterpolation)
```

<a id="sym-1479289"></a>

## UMovieSceneMaterialTrack::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 188 · function

```
void UMovieSceneMaterialTrack::AddColorParameterKey(const FMaterialParameterInfo & ParameterInfo,FFrameNumber Time,FLinearColor Value,const FString & InLayerName,const FString & InAssetName,EMovieSceneKeyInterpolation DefaultInterpolation)
```

Передаёт управление AddColorParameterKey с аргументами ParameterInfo, Time, INDEX_NONE, Value, InLayerName, InAssetName, DefaultInterpolation. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает AddColorParameterKey(ParameterInfo, Time, INDEX_NONE, Value, InLayerName, InAssetName, DefaultInterpolation)
```

<a id="sym-1479290"></a>

## UMovieSceneMaterialTrack::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 194 · function

```
void UMovieSceneMaterialTrack::AddColorParameterKey(const FMaterialParameterInfo & ParameterInfo,FFrameNumber Time,int32 RowIndex,FLinearColor Value,const FString & InLayerName,const FString & InAssetName,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 194–197

```
196 Вызывает AddColorParameterKey(ParameterInfo, Time, RowIndex, Value, InLayerName, InAssetName, FParameterChannelNames(), DefaultInterpolation)
```

<a id="sym-1479291"></a>

## UMovieSceneMaterialTrack::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 199 · function

```
void UMovieSceneMaterialTrack::AddColorParameterKey(const FMaterialParameterInfo & ParameterInfo,FFrameNumber Time,int32 RowIndex,FLinearColor Value,const FString & InLayerName,const FString & InAssetName,const FParameterChannelNames & InChannelNames,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 199–228

```
201 Объявляет — UMovieSceneSection* NearestSection = SectionToKey;
202 Если (NearestSection == nullptr || (RowIndex != INDEX_NONE && NearestSection->GetRowIndex() != RowIndex))
204   Записывает в NearestSection значение MovieSceneHelpers::FindNearestSectionAtTime(Sections, Time, RowIndex)
206 Если (NearestSection == nullptr)
208   Записывает в NearestSection значение CreateNewSection()
210   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
211   Вызывает check(MovieScene)
213   Вызывает NearestSection->SetRange(MovieScene->GetPlaybackRange())
214   Вызывает Sections.Add(NearestSection)
216 Если (NearestSection != nullptr && NearestSection->TryModify())
219   Если (UMovieSceneParameterSection* NearestParameterSection = Cast<UMovieSceneParameterSection>(NearestSection))
221     Вызывает NearestParameterSection->AddColorParameterKey(ParameterInfo.Name, Time, Value, DefaultInterpolation)
223   Иначе
223     Если (UMovieSceneComponentMaterialParameterSection* NearestComponentMaterialParameterSection = Cast<UMovieSceneComponentMaterialParameterSection>(NearestSection))
225       Вызывает NearestComponentMaterialParameterSection->AddColorParameterKey(ParameterInfo, Time, Value, InLayerName, InAssetName, InChannelNames, DefaultInterpolation)
```

<a id="sym-1479292"></a>

## UMovieSceneComponentMaterialTrack::UMovieSceneComponentMaterialTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 231 · function

```
UMovieSceneComponentMaterialTrack::UMovieSceneComponentMaterialTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 231–235

```
232 Инициализирует — : Super(ObjectInitializer)
234 Записывает в BuiltInTreePopulationMode значение ETreePopulationMode::Blended
```

<a id="sym-1479293"></a>

## UMovieSceneComponentMaterialTrack::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 237 · function

```
void UMovieSceneComponentMaterialTrack::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 237–241

```
240 Вызывает checkf(false, TEXT("This track should never have created entities for itself - this assertion indicates an error in the entity-component field"))
```

<a id="sym-1479294"></a>

## UMovieSceneComponentMaterialTrack::ExtendEntityImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 243 · function

```
void UMovieSceneComponentMaterialTrack::ExtendEntityImpl(UMovieSceneParameterSection * Section,UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 243–258

```
245 Объявляет — using namespace UE::MovieScene;
247 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
248 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
251 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(TracksComponents->ComponentMaterialInfo, MaterialInfo) // If the section has no valid blend type (legacy data), make it use absolute blending. // Otherwise, the base section class will add the appropriate blend type tag in BuildDefaultComponents. .AddTagConditional(BuiltInComponents->Tags.AbsoluteBlend, !Section->GetBlendType().IsValid()) )
```

<a id="sym-1479295"></a>

## UMovieSceneComponentMaterialTrack::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 260 · function

```
bool UMovieSceneComponentMaterialTrack::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 260–298

```
262 Объявляет — const FMovieSceneTrackEvaluationField& LocalEvaluationField = GetEvaluationField();
265 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : LocalEvaluationField.Entries)
267   Объявляет — UMovieSceneParameterSection* ParameterSection = Cast<UMovieSceneParameterSection>(Entry.Section);
268   Объявляет — UMovieSceneComponentMaterialParameterSection* ComponentMaterialParameterSection = Cast<UMovieSceneComponentMaterialParameterSection>(Entry.Section);
269   Если (ParameterSection || ComponentMaterialParameterSection)
271     Если (IsRowEvalDisabled(Entry.Section->GetRowIndex()))
273       Переходит к следующей итерации — continue;
276     Объявляет — TRange<FFrameNumber> SectionEffectiveRange = TRange<FFrameNumber>::Intersection(EffectiveRange, Entry.Range);
277     Если (!SectionEffectiveRange.IsEmpty())
279       Объявляет — FMovieSceneEvaluationFieldEntityMetaData SectionMetaData = InMetaData;
280       Записывает в SectionMetaData.Flags значение Entry.Flags
281       Если (Entry.Section)
283         Записывает в SectionMetaData.Condition значение MovieSceneHelpers::GetSequenceCondition(this, Entry.Section, true)
285       Если (ParameterSection)
287         Вызывает ParameterSection->ExternalPopulateEvaluationField(SectionEffectiveRange, SectionMetaData, OutFieldBuilder)
289       Иначе
289         Если (ComponentMaterialParameterSection)
291           Вызывает ComponentMaterialParameterSection->ExternalPopulateEvaluationField(SectionEffectiveRange, SectionMetaData, OutFieldBuilder)
297 Возвращает true
```

<a id="sym-1479296"></a>

## UMovieSceneComponentMaterialTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 303 · function

```
FText UMovieSceneComponentMaterialTrack::GetDefaultDisplayName() const
```

AST · строки 303–307

```
306 Возвращает FText::FromString(FString::Printf(TEXT("Material Element %i"), MaterialIndex_DEPRECATED))
```

<a id="sym-1479297"></a>

## UMovieSceneComponentMaterialTrack::GetDisplayNameToolTipText

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 309 · function

```
FText UMovieSceneComponentMaterialTrack::GetDisplayNameToolTipText(const FMovieSceneLabelParams & LabelParams) const
```

AST · строки 309–418

```
311 Если (LabelParams.Player)
313   Объявляет — UMaterialInterface* Material = nullptr;
314   Перебор — for (TWeakObjectPtr<> WeakObject : LabelParams.Player->FindBoundObjects(LabelParams.BindingID, LabelParams.SequenceID))
316     Выбор ветви — switch (MaterialInfo.MaterialType)
318       Ветка EComponentMaterialType::Empty
319         Выходит из ближайшего цикла или switch — break;
320       Ветка EComponentMaterialType::IndexedMaterial
321         Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(WeakObject.Get()))
323           Если (!MaterialInfo.MaterialSlotName.IsNone())
325             Записывает в Material значение Component->GetMaterialByName(MaterialInfo.MaterialSlotName)
326             Объявляет — int32 FoundMaterialIndex = Component->GetMaterialIndex(MaterialInfo.MaterialSlotName);
327             Если (Material)
330               Возвращает (FoundMaterialIndex == MaterialInfo.MaterialSlotIndex) ? FText::Format(LOCTEXT("SlotMaterialTrackTooltip", "Material parameter track for slot {0} at index {1}, asset {2}"), FText::FromName(MaterialInfo.MaterialSlotName), FText::AsNumber(MaterialInfo.MaterialSlotIndex), FText::FromString(Material->GetName())) : FText::Format(LOCTEXT("SlotMaterialTrackTooltip_WrongIndexCached", "Material parameter track for slot {0} at index {1}, asset {2}. \n Asset has cached material index {3} that does not match material found with slot name. This can be corrected in right-click menu."), FText::FromName(MaterialInfo.MaterialSlotName), FText::AsNumber(FoundMaterialIndex), FText::FromString(Material->GetName()), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
334           Если (!Material)
337             Записывает в Material значение Component->GetMaterial(MaterialInfo.MaterialSlotIndex)
338             Если (Material)
341               Возвращает MaterialInfo.MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("IndexedMaterialTrackTooltip_NoSlotName", "Material parameter track for element at index {0}, asset {1}. \nBinding is missing Material Slot Name. This can be corrected in right-click menu."), FText::AsNumber(MaterialInfo.MaterialSlotIndex), FText::FromString(Material->GetName())) : FText::Format(LOCTEXT("IndexedMaterialTrackTooltip_IncorrectSlotName", "Material parameter track for element at index {0}, asset {1}. \n Binding references missing Material Slot Name {2}. This can be rebound in right-click menu."), FText::AsNumber(MaterialInfo.MaterialSlotIndex), FText::FromString(Material->GetName()), FText::FromName(MaterialInfo.MaterialSlotName))
344             Иначе
347               Возвращает FText::Format(LOCTEXT("SlotMaterialTrackTooltip_MissingMaterial", "Material could not be found for slot {0} and cached index {1}"), FText::FromName(MaterialInfo.MaterialSlotName), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
351         Выходит из ближайшего цикла или switch — break;
352       Ветка EComponentMaterialType::OverlayMaterial
353         Если (UMeshComponent* Component = Cast<UMeshComponent>(WeakObject.Get()))
355           Записывает в Material значение Component->GetOverlayMaterial()
356           Если (Material)
358             Возвращает FText::Format(LOCTEXT("OverlayMaterialTrackTooltip", "Material parameter track for overlay material {0}"), FText::FromString(Material->GetName()))
360           Иначе
362             Возвращает LOCTEXT("OverlayMaterialTrackTooltip_MissingMaterial", "No overlay material could be found")
365         Выходит из ближайшего цикла или switch — break;
366       Ветка EComponentMaterialType::DecalMaterial
367         Если (UDecalComponent* DecalComponent = Cast<UDecalComponent>(WeakObject.Get()))
369           Записывает в Material значение DecalComponent->GetDecalMaterial()
370           Если (Material)
372             Возвращает FText::Format(LOCTEXT("DecalMaterialTrackTooltip", "Material parameter track for decal material {0}"), FText::FromString(Material->GetName()))
374           Иначе
376             Возвращает LOCTEXT("DecalMaterialTrackTooltip_MissingMaterial", "No decal material could be found")
379         Выходит из ближайшего цикла или switch — break;
380       Ветка EComponentMaterialType::VolumetricCloudMaterial
381         Если (UVolumetricCloudComponent* CloudComponent = Cast<UVolumetricCloudComponent>(WeakObject.Get()))
383           Записывает в Material значение CloudComponent->GetMaterial()
384           Если (Material)
386             Возвращает FText::Format(LOCTEXT("CloudMaterialTrackTooltip", "Material parameter track for volumetric cloud material {0}"), FText::FromString(Material->GetName()))
388           Иначе
390             Возвращает LOCTEXT("CloudMaterialTrackTooltip_MissingMaterial", "No volumetric cloud material could be found")
393         Выходит из ближайшего цикла или switch — break;
394       Ветка EComponentMaterialType::SlotOverlayMaterial
395         Если (UMeshComponent* Component = Cast<UMeshComponent>(WeakObject.Get()))
397           Записывает в Material значение Component->GetOverlayMaterial(true, MaterialInfo.MaterialSlotIndex)
398           Если (Material)
400             Возвращает !MaterialInfo.MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("SlotOverlayMaterialTrackTooltip", "Material parameter track for overlay slot {0} at index {1}, asset {2}"), FText::FromName(MaterialInfo.MaterialSlotName), FText::AsNumber(MaterialInfo.MaterialSlotIndex), FText::FromString(Material->GetName())) : FText::Format(LOCTEXT("IndexedSlotOverlayMaterialTrackTooltip", "Material parameter track for overlay element at index {0}, asset {1}"), FText::AsNumber(MaterialInfo.MaterialSlotIndex), FText::FromString(Material->GetName()))
404           Иначе
406             Возвращает !MaterialInfo.MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("SlotOverlayMaterialTrackTooltip_Missing", "No overlay material found for slot {0} at index {1}"), FText::FromName(MaterialInfo.MaterialSlotName), FText::AsNumber(MaterialInfo.MaterialSlotIndex)) : FText::Format(LOCTEXT("IndexedSlotOverlayMaterialTrackTooltip_Missing", "No overlay material found at index {0}"), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
411         Выходит из ближайшего цикла или switch — break;
412       Ветка default
413         Выходит из ближайшего цикла или switch — break;
417 Возвращает FText()
```

<a id="sym-1479298"></a>

## UMovieSceneComponentMaterialTrack::GetLabelColor

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 420 · function

```
FSlateColor UMovieSceneComponentMaterialTrack::GetLabelColor(const FMovieSceneLabelParams & LabelParams) const
```

AST · строки 420–543

```
422 Объявляет — auto GetDimmedColor = [&LabelParams](FLinearColor LinearColor) { return FSlateColor(LabelParams.bIsDimmed ? LinearColor.Desaturate(0.6f) : LinearColor); };
426 Если (LabelParams.Player)
428   Перебор — for (TWeakObjectPtr<> WeakObject : LabelParams.Player->FindBoundObjects(LabelParams.BindingID, LabelParams.SequenceID))
430     Выбор ветви — switch (MaterialInfo.MaterialType)
432       Ветка EComponentMaterialType::Empty
433         Выходит из ближайшего цикла или switch — break;
434       Ветка EComponentMaterialType::IndexedMaterial
435         Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(WeakObject.Get()))
437           Если (MaterialInfo.MaterialSlotName.IsNone())
440             Если (Component->GetMaterial(MaterialInfo.MaterialSlotIndex))
443               Возвращает GetDimmedColor(FLinearColor::Yellow)
445             Иначе
448               Возвращает GetDimmedColor(FLinearColor::Red)
451           Иначе
453             Объявляет — UMaterialInterface* Material = Component->GetMaterialByName(MaterialInfo.MaterialSlotName);
454             Объявляет — int32 FoundMaterialIndex = Component->GetMaterialIndex(MaterialInfo.MaterialSlotName);
455             Если (Material)
457               Если (FoundMaterialIndex != MaterialInfo.MaterialSlotIndex)
460                 Возвращает GetDimmedColor(FLinearColor::Yellow)
463             Иначе
466               Записывает в Material значение Component->GetMaterial(MaterialInfo.MaterialSlotIndex)
467               Если (Material)
470                 Возвращает GetDimmedColor(FLinearColor::Yellow)
472               Иначе
475                 Возвращает GetDimmedColor(FLinearColor::Red)
480         Выходит из ближайшего цикла или switch — break;
481       Ветка EComponentMaterialType::OverlayMaterial
482         Если (UMeshComponent* Component = Cast<UMeshComponent>(WeakObject.Get()))
484           Объявляет — UMaterialInterface* Material = Component->GetOverlayMaterial();
485           Если (!Material)
487             Возвращает GetDimmedColor(FLinearColor::Red)
490         Иначе
492           Возвращает GetDimmedColor(FLinearColor::Red)
494         Выходит из ближайшего цикла или switch — break;
495       Ветка EComponentMaterialType::DecalMaterial
496         Если (UDecalComponent* DecalComponent = Cast<UDecalComponent>(WeakObject.Get()))
498           Объявляет — UMaterialInterface* Material = DecalComponent->GetDecalMaterial();
499           Если (!Material)
501             Возвращает GetDimmedColor(FLinearColor::Red)
504         Иначе
506           Возвращает GetDimmedColor(FLinearColor::Red)
508         Выходит из ближайшего цикла или switch — break;
509       Ветка EComponentMaterialType::VolumetricCloudMaterial
510         Если (UVolumetricCloudComponent* CloudComponent = Cast<UVolumetricCloudComponent>(WeakObject.Get()))
512           Объявляет — UMaterialInterface* Material = CloudComponent->GetMaterial();
513           Если (!Material)
515             Возвращает GetDimmedColor(FLinearColor::Red)
518         Иначе
520           Возвращает GetDimmedColor(FLinearColor::Red)
522         Выходит из ближайшего цикла или switch — break;
523       Ветка EComponentMaterialType::SlotOverlayMaterial
524         Если (UMeshComponent* Component = Cast<UMeshComponent>(WeakObject.Get()))
526           Объявляет — UMaterialInterface* Material = Component->GetOverlayMaterial(true, MaterialInfo.MaterialSlotIndex);
527           Если (!Material)
529             Возвращает GetDimmedColor(FLinearColor::Red)
532         Иначе
534           Возвращает GetDimmedColor(FLinearColor::Red)
536         Выходит из ближайшего цикла или switch — break;
537       Ветка default
538         Выходит из ближайшего цикла или switch — break;
542 Возвращает LabelParams.bIsDimmed ? FSlateColor::UseSubduedForeground() : FSlateColor::UseForeground()
```

<a id="sym-1479299"></a>

## UMovieSceneComponentMaterialTrack::GetLabelColor::__anon276755c10102

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 423 · function

```
UMovieSceneComponentMaterialTrack::GetLabelColor::__anon276755c10102(FLinearColor LinearColor)
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [&LabelParams]
424 Возвращает FSlateColor(LabelParams.bIsDimmed ? LinearColor.Desaturate(0.6f) : LinearColor)
```

<a id="sym-1479300"></a>

## UMovieSceneComponentMaterialTrack::PostLoad

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneMaterialTrack.cpp, строка 545 · function

```
void UMovieSceneComponentMaterialTrack::PostLoad()
```

AST · строки 545–554

```
547 Вызывает Super::PostLoad()
549 Если (MaterialInfo.MaterialType == EComponentMaterialType::Empty)
551   Записывает в MaterialInfo.MaterialType значение EComponentMaterialType::IndexedMaterial
552   Записывает в MaterialInfo.MaterialSlotIndex значение MaterialIndex_DEPRECATED
```

<a id="sym-1479301"></a>

## UMovieSceneObjectPropertyTrack::UMovieSceneObjectPropertyTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneObjectPropertyTrack.cpp, строка 9 · function

```
UMovieSceneObjectPropertyTrack::UMovieSceneObjectPropertyTrack(const FObjectInitializer & ObjInit)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjInit)
12 Записывает в PropertyClass значение nullptr
```

<a id="sym-1479302"></a>

## UMovieSceneObjectPropertyTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneObjectPropertyTrack.cpp, строка 15 · function

```
bool UMovieSceneObjectPropertyTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 15–18

```
17 Возвращает SectionClass == UMovieSceneObjectPropertySection::StaticClass()
```

<a id="sym-1479303"></a>

## UMovieSceneObjectPropertyTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneObjectPropertyTrack.cpp, строка 21 · function

```
UMovieSceneSection * UMovieSceneObjectPropertyTrack::CreateNewSection()
```

AST · строки 21–26

```
23 Объявляет — UMovieSceneObjectPropertySection* Section = NewObject<UMovieSceneObjectPropertySection>(this, NAME_None, RF_Transactional);
24 Вызывает Section->ObjectChannel.SetPropertyClass(PropertyClass)
25 Возвращает Section
```

<a id="sym-1479304"></a>

## UMovieSceneParticleParameterTrack::UMovieSceneParticleParameterTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 12 · function

```
UMovieSceneParticleParameterTrack::UMovieSceneParticleParameterTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super( ObjectInitializer )
15 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16   Записывает в TrackTint значение FColor(0, 170, 255, 65)
```

<a id="sym-1479305"></a>

## UMovieSceneParticleParameterTrack::CreateTemplateForSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 20 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneParticleParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 20–23

```
22 Возвращает FMovieSceneParticleParameterSectionTemplate(*CastChecked<UMovieSceneParameterSection>(&InSection), *this)
```

<a id="sym-1479306"></a>

## UMovieSceneParticleParameterTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 25 · function

```
bool UMovieSceneParticleParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 25–28

```
27 Возвращает SectionClass == UMovieSceneParameterSection::StaticClass()
```

<a id="sym-1479307"></a>

## UMovieSceneParticleParameterTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 30 · function

```
UMovieSceneSection * UMovieSceneParticleParameterTrack::CreateNewSection()
```

AST · строки 30–33

```
32 Возвращает NewObject<UMovieSceneParameterSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479308"></a>

## UMovieSceneParticleParameterTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 35 · function

```
void UMovieSceneParticleParameterTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Sections.Empty()
```

<a id="sym-1479309"></a>

## UMovieSceneParticleParameterTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 40 · function

```
bool UMovieSceneParticleParameterTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479310"></a>

## UMovieSceneParticleParameterTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 45 · function

```
void UMovieSceneParticleParameterTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Sections.Add(&Section)
```

<a id="sym-1479311"></a>

## UMovieSceneParticleParameterTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 50 · function

```
void UMovieSceneParticleParameterTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Sections.Remove(&Section)
```

<a id="sym-1479312"></a>

## UMovieSceneParticleParameterTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 55 · function

```
void UMovieSceneParticleParameterTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1479313"></a>

## UMovieSceneParticleParameterTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 60 · function

```
bool UMovieSceneParticleParameterTrack::IsEmpty() const
```

AST · строки 60–63

```
62 Возвращает Sections.Num() == 0
```

<a id="sym-1479314"></a>

## UMovieSceneParticleParameterTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 65 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneParticleParameterTrack::GetAllSections() const
```

Границы Ctags · строки 65–68

```
67 Возвращает Sections
```

<a id="sym-1479315"></a>

## UMovieSceneParticleParameterTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 72 · function

```
FText UMovieSceneParticleParameterTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Particle Parameter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает LOCTEXT("DisplayName", "Particle Parameter")
```

<a id="sym-1479316"></a>

## UMovieSceneParticleParameterTrack::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 79 · function

```
void UMovieSceneParticleParameterTrack::AddScalarParameterKey(FName ParameterName,FFrameNumber Time,float Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 79–94

```
81 Объявляет — UMovieSceneParameterSection* NearestSection = Cast<UMovieSceneParameterSection>(MovieSceneHelpers::FindNearestSectionAtTime(Sections, Time));
82 Если ( NearestSection == nullptr )
84   Записывает в NearestSection значение Cast<UMovieSceneParameterSection>(CreateNewSection())
86   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
87   Вызывает check(MovieScene)
89   Вызывает NearestSection->SetRange(MovieScene->GetPlaybackRange())
91   Вызывает Sections.Add( NearestSection )
93 Вызывает NearestSection->AddScalarParameterKey(ParameterName, Time, Value, DefaultInterpolation)
```

<a id="sym-1479317"></a>

## UMovieSceneParticleParameterTrack::AddVectorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 96 · function

```
void UMovieSceneParticleParameterTrack::AddVectorParameterKey(FName ParameterName,FFrameNumber Time,FVector Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 96–111

```
98 Объявляет — UMovieSceneParameterSection* NearestSection = Cast<UMovieSceneParameterSection>( MovieSceneHelpers::FindNearestSectionAtTime( Sections, Time ) );
99 Если ( NearestSection == nullptr )
101   Записывает в NearestSection значение Cast<UMovieSceneParameterSection>( CreateNewSection() )
103   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
104   Вызывает check(MovieScene)
106   Вызывает NearestSection->SetRange(MovieScene->GetPlaybackRange())
108   Вызывает Sections.Add( NearestSection )
110 Вызывает NearestSection->AddVectorParameterKey( ParameterName, Time, Value, DefaultInterpolation)
```

<a id="sym-1479318"></a>

## UMovieSceneParticleParameterTrack::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleParameterTrack.cpp, строка 113 · function

```
void UMovieSceneParticleParameterTrack::AddColorParameterKey(FName ParameterName,FFrameNumber Time,FLinearColor Value,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 113–128

```
115 Объявляет — UMovieSceneParameterSection* NearestSection = Cast<UMovieSceneParameterSection>( MovieSceneHelpers::FindNearestSectionAtTime( Sections, Time ) );
116 Если ( NearestSection == nullptr )
118   Записывает в NearestSection значение Cast<UMovieSceneParameterSection>( CreateNewSection() )
120   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
121   Вызывает check(MovieScene)
123   Вызывает NearestSection->SetRange(MovieScene->GetPlaybackRange())
125   Вызывает Sections.Add( NearestSection )
127 Вызывает NearestSection->AddColorParameterKey( ParameterName, Time, Value, DefaultInterpolation)
```

<a id="sym-1479319"></a>

## UMovieSceneParticleTrack::UMovieSceneParticleTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 14 · function

```
UMovieSceneParticleTrack::UMovieSceneParticleTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super( ObjectInitializer )
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Записывает в TrackTint значение FColor(255,255,255,160)
```

<a id="sym-1479320"></a>

## UMovieSceneParticleTrack::CreateTemplateForSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 23 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneParticleTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 23–26

```
25 Возвращает FMovieSceneParticleSectionTemplate(*CastChecked<const UMovieSceneParticleSection>(&InSection))
```

<a id="sym-1479321"></a>

## UMovieSceneParticleTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 29 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneParticleTrack::GetAllSections() const
```

Границы Ctags · строки 29–32

```
31 Возвращает ParticleSections
```

<a id="sym-1479322"></a>

## UMovieSceneParticleTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 35 · function

```
void UMovieSceneParticleTrack::RemoveAllAnimationData()
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-1479323"></a>

## UMovieSceneParticleTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 41 · function

```
bool UMovieSceneParticleTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат ParticleSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает ParticleSections.Contains(&Section)
```

<a id="sym-1479324"></a>

## UMovieSceneParticleTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 47 · function

```
void UMovieSceneParticleTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление ParticleSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает ParticleSections.Add(&Section)
```

<a id="sym-1479325"></a>

## UMovieSceneParticleTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 53 · function

```
void UMovieSceneParticleTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление ParticleSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает ParticleSections.Remove(&Section)
```

<a id="sym-1479326"></a>

## UMovieSceneParticleTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 59 · function

```
void UMovieSceneParticleTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление ParticleSections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает ParticleSections.RemoveAt(SectionIndex)
```

<a id="sym-1479327"></a>

## UMovieSceneParticleTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 65 · function

```
bool UMovieSceneParticleTrack::IsEmpty() const
```

AST · строки 65–68

```
67 Возвращает ParticleSections.Num() == 0
```

<a id="sym-1479328"></a>

## UMovieSceneParticleTrack::AddNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 71 · function

```
void UMovieSceneParticleTrack::AddNewSection(FFrameNumber SectionTime)
```

AST · строки 71–78

```
73 Если ( MovieSceneHelpers::FindSectionAtTime( ParticleSections, SectionTime ) == nullptr )
75   Объявляет — UMovieSceneParticleSection* NewSection = Cast<UMovieSceneParticleSection>( CreateNewSection() );
76   Вызывает ParticleSections.Add(NewSection)
```

<a id="sym-1479329"></a>

## UMovieSceneParticleTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 80 · function

```
bool UMovieSceneParticleTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 80–83

```
82 Возвращает SectionClass == UMovieSceneParticleSection::StaticClass()
```

<a id="sym-1479330"></a>

## UMovieSceneParticleTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 85 · function

```
UMovieSceneSection * UMovieSceneParticleTrack::CreateNewSection()
```

AST · строки 85–88

```
87 Возвращает NewObject<UMovieSceneParticleSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479331"></a>

## UMovieSceneParticleTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneParticleTrack.cpp, строка 91 · function

```
FText UMovieSceneParticleTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Particle System". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает LOCTEXT("DisplayName", "Particle System")
```

<a id="sym-1479332"></a>

## UMovieScenePrimitiveMaterialTrack::UMovieScenePrimitiveMaterialTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 16 · function

```
UMovieScenePrimitiveMaterialTrack::UMovieScenePrimitiveMaterialTrack(const FObjectInitializer & ObjInit)
```

AST · строки 16–25

```
17 Инициализирует — : Super(ObjInit)
19 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
20 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Additive)
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Записывает в TrackTint значение FColor(64,192,64,75)
```

<a id="sym-1479333"></a>

## UMovieScenePrimitiveMaterialTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 27 · function

```
UMovieSceneSection * UMovieScenePrimitiveMaterialTrack::CreateNewSection()
```

AST · строки 27–30

```
29 Возвращает NewObject<UMovieScenePrimitiveMaterialSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479334"></a>

## UMovieScenePrimitiveMaterialTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 32 · function

```
bool UMovieScenePrimitiveMaterialTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 32–35

```
34 Возвращает SectionClass == UMovieScenePrimitiveMaterialSection::StaticClass()
```

<a id="sym-1479335"></a>

## UMovieScenePrimitiveMaterialTrack::GetDisplayNameToolTipText

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 39 · function

```
FText UMovieScenePrimitiveMaterialTrack::GetDisplayNameToolTipText(const FMovieSceneLabelParams & LabelParams) const
```

AST · строки 39–107

```
41 Если (LabelParams.Player)
43   Объявляет — UMaterialInterface* Material = nullptr;
44   Перебор — for (TWeakObjectPtr<> WeakObject : LabelParams.Player->FindBoundObjects(LabelParams.BindingID, LabelParams.SequenceID))
46     Выбор ветви — switch (MaterialInfo.MaterialType)
48       Ветка EComponentMaterialType::Empty
49         Выходит из ближайшего цикла или switch — break;
50       Ветка EComponentMaterialType::IndexedMaterial
51         Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(WeakObject.Get()))
53           Если (!MaterialInfo.MaterialSlotName.IsNone())
55             Записывает в Material значение Component->GetMaterialByName(MaterialInfo.MaterialSlotName)
56             Объявляет — int32 FoundMaterialIndex = Component->GetMaterialIndex(MaterialInfo.MaterialSlotName);
57             Если (Material)
60               Возвращает FText::Format(LOCTEXT("SlotMaterialSwitcherTrackTooltip", "Material switcher for {0} at index {1}"), FText::FromName(MaterialInfo.MaterialSlotName), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
63           Если (!Material)
66             Записывает в Material значение Component->GetMaterial(MaterialInfo.MaterialSlotIndex)
67             Если (Material)
70               Возвращает MaterialInfo.MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("IndexedMaterialSwitcherTrackTooltip_MissingSlotName", "Material switcher for element at index {0}\nBinding is missing Material Slot Name. This can be corrected in right-click menu."), FText::AsNumber(MaterialInfo.MaterialSlotIndex)) : FText::Format(LOCTEXT("IndexedMaterialSwitcherTrackTooltip_IncorrectSlotName", "Material switcher for element at index {0} \n Binding references missing Material Slot Name {1}. This can be rebound in right-click menu."), FText::AsNumber(MaterialInfo.MaterialSlotIndex), FText::FromName(MaterialInfo.MaterialSlotName))
73             Иначе
76               Возвращает FText::Format(LOCTEXT("SlotMaterialSwitcherTrackTooltip_MissingMaterial", "Material could not be found for slot {0} and cached index {1}"), FText::FromName(MaterialInfo.MaterialSlotName), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
80         Выходит из ближайшего цикла или switch — break;
81       Ветка EComponentMaterialType::OverlayMaterial
82         Если (UMeshComponent* Component = Cast<UMeshComponent>(WeakObject.Get()))
84           Возвращает LOCTEXT("OverlayMaterialSwitcherTrackTooltip", "Material switcher for overlay material")
86         Выходит из ближайшего цикла или switch — break;
87       Ветка EComponentMaterialType::DecalMaterial
88         Если (UDecalComponent* DecalComponent = Cast<UDecalComponent>(WeakObject.Get()))
90           Возвращает LOCTEXT("DecalMaterialSwitcherTrackTooltip", "Material switcher for decal material")
92         Выходит из ближайшего цикла или switch — break;
93       Ветка EComponentMaterialType::SlotOverlayMaterial
94         Если (UMeshComponent* Component = Cast<UMeshComponent>(WeakObject.Get()))
96           Возвращает !MaterialInfo.MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("SlotOverlayMaterialSwitcherTooltip", "Material switcher for overlay slot {0} at index {1}"), FText::FromName(MaterialInfo.MaterialSlotName), FText::AsNumber(MaterialInfo.MaterialSlotIndex)) : FText::Format(LOCTEXT("IndexedSlotOverlayMaterialSwitcherTooltip", "Material switcher for overlay element at index {0}"), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
100         Выходит из ближайшего цикла или switch — break;
101       Ветка default
102         Выходит из ближайшего цикла или switch — break;
106 Возвращает FText()
```

<a id="sym-1479336"></a>

## UMovieScenePrimitiveMaterialTrack::GetLabelColor

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 109 · function

```
FSlateColor UMovieScenePrimitiveMaterialTrack::GetLabelColor(const FMovieSceneLabelParams & LabelParams) const
```

AST · строки 109–203

```
111 Объявляет — auto GetDimmedColor = [&LabelParams](FLinearColor LinearColor) { return FSlateColor(LabelParams.bIsDimmed ? LinearColor.Desaturate(0.6f) : LinearColor); };
115 Если (LabelParams.Player)
117   Перебор — for (TWeakObjectPtr<> WeakObject : LabelParams.Player->FindBoundObjects(LabelParams.BindingID, LabelParams.SequenceID))
119     Выбор ветви — switch (MaterialInfo.MaterialType)
121       Ветка EComponentMaterialType::Empty
122         Выходит из ближайшего цикла или switch — break;
123       Ветка EComponentMaterialType::IndexedMaterial
124         Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(WeakObject.Get()))
126           Если (MaterialInfo.MaterialSlotName.IsNone())
129             Если (Component->GetMaterial(MaterialInfo.MaterialSlotIndex))
132               Возвращает GetDimmedColor(FLinearColor::Yellow)
134             Иначе
137               Возвращает GetDimmedColor(FLinearColor::Red)
140           Иначе
142             Объявляет — UMaterialInterface* Material = Component->GetMaterialByName(MaterialInfo.MaterialSlotName);
143             Объявляет — int32 FoundMaterialIndex = Component->GetMaterialIndex(MaterialInfo.MaterialSlotName);
144             Если (Material)
146               Если (FoundMaterialIndex != MaterialInfo.MaterialSlotIndex)
149                 Возвращает GetDimmedColor(FLinearColor::Yellow)
152             Иначе
155               Записывает в Material значение Component->GetMaterial(MaterialInfo.MaterialSlotIndex)
156               Если (Material)
159                 Возвращает GetDimmedColor(FLinearColor::Yellow)
161               Иначе
164                 Возвращает GetDimmedColor(FLinearColor::Red)
169         Выходит из ближайшего цикла или switch — break;
170       Ветка EComponentMaterialType::OverlayMaterial
172         Объявляет — UMeshComponent* MeshComponent = Cast<UMeshComponent>(WeakObject.Get());
173         Если (!MeshComponent)
175           Возвращает GetDimmedColor(FLinearColor::Red)
178         Выходит из ближайшего цикла или switch — break;
179       Ветка EComponentMaterialType::DecalMaterial
181         Объявляет — UDecalComponent* DecalComponent = Cast<UDecalComponent>(WeakObject.Get());
182         Если (!DecalComponent)
184           Возвращает GetDimmedColor(FLinearColor::Red)
187         Выходит из ближайшего цикла или switch — break;
188       Ветка EComponentMaterialType::SlotOverlayMaterial
190         Объявляет — UMeshComponent* MeshComponent = Cast<UMeshComponent>(WeakObject.Get());
191         Если (!MeshComponent)
193           Возвращает GetDimmedColor(FLinearColor::Red)
196         Выходит из ближайшего цикла или switch — break;
197       Ветка default
198         Выходит из ближайшего цикла или switch — break;
202 Возвращает LabelParams.bIsDimmed ? FSlateColor::UseSubduedForeground() : FSlateColor::UseForeground()
```

<a id="sym-1479337"></a>

## UMovieScenePrimitiveMaterialTrack::GetLabelColor::__anonfb7c8fba0102

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 112 · function

```
UMovieScenePrimitiveMaterialTrack::GetLabelColor::__anonfb7c8fba0102(FLinearColor LinearColor)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&LabelParams]
113 Возвращает FSlateColor(LabelParams.bIsDimmed ? LinearColor.Desaturate(0.6f) : LinearColor)
```

<a id="sym-1479338"></a>

## UMovieScenePrimitiveMaterialTrack::PostLoad

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 205 · function

```
void UMovieScenePrimitiveMaterialTrack::PostLoad()
```

AST · строки 205–214

```
207 Вызывает Super::PostLoad()
209 Если (MaterialInfo.MaterialType == EComponentMaterialType::Empty)
211   Записывает в MaterialInfo.MaterialType значение EComponentMaterialType::IndexedMaterial
212   Записывает в MaterialInfo.MaterialSlotIndex значение MaterialIndex_DEPRECATED
```

<a id="sym-1479339"></a>

## UMovieScenePrimitiveMaterialTrack::GetMaterialIndex

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 217 · function

```
int32 UMovieScenePrimitiveMaterialTrack::GetMaterialIndex() const
```

AST · строки 217–220

```
219 Возвращает MaterialInfo.MaterialSlotIndex
```

<a id="sym-1479340"></a>

## UMovieScenePrimitiveMaterialTrack::SetMaterialInfo

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 222 · function

```
void UMovieScenePrimitiveMaterialTrack::SetMaterialInfo(const FComponentMaterialInfo & InMaterialInfo)
```

Выполняет присваивание MaterialInfo из InMaterialInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в MaterialInfo значение InMaterialInfo
```

<a id="sym-1479341"></a>

## UMovieScenePrimitiveMaterialTrack::GetMaterialInfo

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 227 · function

```
const FComponentMaterialInfo & UMovieScenePrimitiveMaterialTrack::GetMaterialInfo() const
```

Границы Ctags · строки 227–230

```
229 Возвращает MaterialInfo
```

<a id="sym-1479342"></a>

## UMovieScenePrimitiveMaterialTrack::SetMaterialIndex

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePrimitiveMaterialTrack.cpp, строка 232 · function

```
void UMovieScenePrimitiveMaterialTrack::SetMaterialIndex(int32 InMaterialIndex)
```

AST · строки 232–237

```
234 Записывает в MaterialInfo.MaterialSlotIndex значение InMaterialIndex
236 Записывает в MaterialInfo.MaterialType значение EComponentMaterialType::IndexedMaterial
```

<a id="sym-1479343"></a>

## UMovieScenePropertyTrack::UMovieScenePropertyTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 20 · function

```
UMovieScenePropertyTrack::UMovieScenePropertyTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–24

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в EvalOptions.bEvaluateNearestSection_DEPRECATED значение EvalOptions.bCanEvaluateNearestSection = true
```

<a id="sym-1479344"></a>

## UMovieScenePropertyTrack::SetPropertyNameAndPath

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 27 · function

```
void UMovieScenePropertyTrack::SetPropertyNameAndPath(FName InPropertyName,const FString & InPropertyPath)
```

AST · строки 27–32

```
29 Вызывает check((InPropertyName != NAME_None) && !InPropertyPath.IsEmpty())
31 Записывает в PropertyBinding значение FMovieScenePropertyBinding(InPropertyName, InPropertyPath)
```

<a id="sym-1479345"></a>

## UMovieScenePropertyTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 35 · function

```
const TArray<UMovieSceneSection * > & UMovieScenePropertyTrack::GetAllSections() const
```

Границы Ctags · строки 35–38

```
37 Возвращает Sections
```

<a id="sym-1479346"></a>

## UMovieScenePropertyTrack::PostLoad

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 41 · function

```
void UMovieScenePropertyTrack::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Super::PostLoad()
```

<a id="sym-1479347"></a>

## UMovieScenePropertyTrack::Serialize

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 46 · function

```
void UMovieScenePropertyTrack::Serialize(FArchive & Ar)
```

AST · строки 46–63

```
48 Вызывает Ar.UsingCustomVersion(FMovieSceneEvaluationCustomVersion::GUID)
50 Вызывает Super::Serialize(Ar)
51 Ветка препроцессора — #if WITH_EDITORONLY_DATA
52   Если (Ar.IsLoading())
54     Если (Ar.CustomVer(FMovieSceneEvaluationCustomVersion::GUID) < FMovieSceneEvaluationCustomVersion::EntityManager)
56       Если (PropertyName_DEPRECATED != NAME_None && !PropertyPath_DEPRECATED.IsEmpty())
58         Записывает в PropertyBinding значение FMovieScenePropertyBinding(PropertyName_DEPRECATED, PropertyPath_DEPRECATED)
```

<a id="sym-1479348"></a>

## UMovieScenePropertyTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 66 · function

```
FText UMovieScenePropertyTrack::GetDefaultDisplayName() const
```

Возвращает результат FText::FromName с аргументами PropertyBinding.PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FText::FromName(PropertyBinding.PropertyName)
```

<a id="sym-1479349"></a>

## UMovieScenePropertyTrack::GetDisplayNameToolTipText

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 71 · function

```
FText UMovieScenePropertyTrack::GetDisplayNameToolTipText(const FMovieSceneLabelParams & LabelParams) const
```

AST · строки 71–96

```
73 Если (!LabelParams.BindingID.IsValid() || !LabelParams.Player)
75   Возвращает FText()
77 Объявляет — const TArrayView<TWeakObjectPtr<>> FoundBoundObjects = LabelParams.Player->FindBoundObjects(LabelParams.BindingID, LabelParams.SequenceID);
78 Перебор — for (const TWeakObjectPtr<> BoundObject : FoundBoundObjects)
80   Если (!BoundObject.IsValid())
82     Переходит к следующей итерации — continue;
85   Объявляет — FTrackInstancePropertyBindings InstancePropertyBinding(GetPropertyName(), GetPropertyPath().ToString());
86   Если (FProperty* BoundProperty = InstancePropertyBinding.GetProperty(*BoundObject))
88     Возвращает FText::Format(LOCTEXT("DisplayNameTooltipFormat", "{0} \u00BB {1}\n(Path: {2})"), FObjectEditorUtils::GetCategoryText(BoundProperty), BoundProperty->GetDisplayNameText(), FText::FromString(InstancePropertyBinding.GetPropertyPath()))
95 Возвращает FText::FromName(PropertyBinding.PropertyPath)
```

<a id="sym-1479350"></a>

## UMovieScenePropertyTrack::GetLabelColor

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 98 · function

```
FSlateColor UMovieScenePropertyTrack::GetLabelColor(const FMovieSceneLabelParams & LabelParams) const
```

AST · строки 98–124

```
101 Если (!LabelParams.BindingID.IsValid() || !LabelParams.Player)
103   Возвращает LabelParams.bIsDimmed ? FSlateColor::UseSubduedForeground() : FSlateColor::UseForeground()
109 Объявляет — FTrackInstancePropertyBindings InstancePropertyBinding(GetPropertyName(), GetPropertyPath().ToString());
110 Объявляет — const TArrayView<TWeakObjectPtr<>> FoundBoundObjects = LabelParams.Player->FindBoundObjects(LabelParams.BindingID, LabelParams.SequenceID);
111 Перебор — for (const TWeakObjectPtr<> BoundObject : FoundBoundObjects)
113   Если (!BoundObject.IsValid())
115     Переходит к следующей итерации — continue;
118   Если (InstancePropertyBinding.HasValidBinding(*BoundObject))
120     Возвращает LabelParams.bIsDimmed ? FSlateColor::UseSubduedForeground() : FSlateColor::UseForeground()
123 Возвращает LabelParams.bIsDimmed ? FSlateColor(FLinearColor::Red.Desaturate(0.6f)) : FLinearColor::Red
```

<a id="sym-1479351"></a>

## UMovieScenePropertyTrack::GetTrackName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 127 · function

```
FName UMovieScenePropertyTrack::GetTrackName() const
```

AST · строки 127–130

```
129 Возвращает PropertyBinding.PropertyPath
```

<a id="sym-1479352"></a>

## UMovieScenePropertyTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 132 · function

```
void UMovieScenePropertyTrack::RemoveAllAnimationData()
```

AST · строки 132–136

```
134 Вызывает Sections.Empty()
135 Записывает в SectionToKey значение nullptr
```

<a id="sym-1479353"></a>

## UMovieScenePropertyTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 139 · function

```
bool UMovieScenePropertyTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479354"></a>

## UMovieScenePropertyTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 145 · function

```
void UMovieScenePropertyTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 145–153

```
147 Вызывает Sections.Add(&Section)
149 Если (Sections.Num() > 1)
151   Вызывает SetSectionToKey(&Section)
```

<a id="sym-1479355"></a>

## UMovieScenePropertyTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 156 · function

```
void UMovieScenePropertyTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 156–170

```
158 Вызывает Sections.Remove(&Section)
159 Если (SectionToKey == &Section)
161   Если (Sections.Num() > 0)
163     Записывает в SectionToKey значение Sections[0]
165   Иначе
167     Записывает в SectionToKey значение nullptr
```

<a id="sym-1479356"></a>

## UMovieScenePropertyTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 172 · function

```
void UMovieScenePropertyTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 172–182

```
174 Объявляет — bool bResetSectionToKey = (SectionToKey == Sections[SectionIndex]);
176 Вызывает Sections.RemoveAt(SectionIndex)
178 Если (bResetSectionToKey)
180   Записывает в SectionToKey значение Sections.Num() > 0 ? Sections[0] : nullptr
```

<a id="sym-1479357"></a>

## UMovieScenePropertyTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 185 · function

```
bool UMovieScenePropertyTrack::IsEmpty() const
```

AST · строки 185–188

```
187 Возвращает Sections.Num() == 0
```

<a id="sym-1479358"></a>

## UMovieScenePropertyTrack::FindAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 190 · function

```
TArray<UMovieSceneSection *,TInlineAllocator<4>> UMovieScenePropertyTrack::FindAllSections(FFrameNumber Time)
```

AST · строки 190–205

```
192 Объявляет — TArray<UMovieSceneSection*, TInlineAllocator<4>> OverlappingSections;
194 Перебор — for (UMovieSceneSection* Section : Sections)
196   Если (MovieSceneHelpers::IsSectionKeyable(Section) && Section->GetRange().Contains(Time))
198     Вызывает OverlappingSections.Add(Section)
202 Вызывает Algo::Sort(OverlappingSections, MovieSceneHelpers::SortOverlappingSections)
204 Возвращает OverlappingSections
```

<a id="sym-1479359"></a>

## UMovieScenePropertyTrack::FindSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 208 · function

```
UMovieSceneSection * UMovieScenePropertyTrack::FindSection(FFrameNumber Time)
```

AST · строки 208–225

```
210 Объявляет — TArray<UMovieSceneSection*, TInlineAllocator<4>> OverlappingSections = FindAllSections(Time);
212 Если (OverlappingSections.Num())
214   Если (SectionToKey && OverlappingSections.Contains(SectionToKey))
216     Возвращает SectionToKey
218   Иначе
220     Возвращает OverlappingSections[0]
224 Возвращает nullptr
```

<a id="sym-1479360"></a>

## UMovieScenePropertyTrack::FindOrExtendSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 228 · function

```
UMovieSceneSection * UMovieScenePropertyTrack::FindOrExtendSection(FFrameNumber Time,float & Weight)
```

AST · строки 228–337

```
230 Записывает в Weight значение 1.0f
231 Объявляет — TArray<UMovieSceneSection*, TInlineAllocator<4>> OverlappingSections = FindAllSections(Time);
232 Если (SectionToKey && MovieSceneHelpers::IsSectionKeyable(SectionToKey))
234   Объявляет — bool bCalculateWeight = false;
235   Если (!OverlappingSections.Contains(SectionToKey))
237     Если (SectionToKey->HasEndFrame() && SectionToKey->GetExclusiveEndFrame() <= Time)
239       Если (SectionToKey->GetExclusiveEndFrame() != Time)
241         Вызывает SectionToKey->SetEndFrame(Time)
244     Иначе
246       Вызывает SectionToKey->SetStartFrame(Time)
248     Если (OverlappingSections.Num() > 0)
250       Записывает в bCalculateWeight значение true
253   Иначе
255     Если (OverlappingSections.Num() > 1)
257       Записывает в bCalculateWeight значение true
261   Объявляет — FOptionalMovieSceneBlendType BlendType = SectionToKey->GetBlendType();
262   Если (bCalculateWeight)
264     Записывает в Weight значение MovieSceneHelpers::CalculateWeightForBlending(SectionToKey, Time)
266   Возвращает SectionToKey
268 Иначе
270   Если (OverlappingSections.Num() > 0)
272     Возвращает OverlappingSections[0]
277 Объявляет — TOptional<int32> MinDiff;
278 Объявляет — int32 ClosestSectionIndex = -1;
279 Объявляет — bool bStartFrame = false;
280 Цикл — for(int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
282   Объявляет — UMovieSceneSection* Section = Sections[SectionIndex];
284   Если (Section->HasStartFrame())
286     Объявляет — int32 Diff = FMath::Abs(Time.Value - Section->GetInclusiveStartFrame().Value);
288     Если (!MinDiff.IsSet())
290       Записывает в MinDiff значение Diff
291       Записывает в ClosestSectionIndex значение SectionIndex
292       Записывает в bStartFrame значение true
294     Иначе
294       Если (Diff < MinDiff.GetValue())
296         Записывает в MinDiff значение Diff
297         Записывает в ClosestSectionIndex значение SectionIndex
298         Записывает в bStartFrame значение true
302   Если (Section->HasEndFrame())
304     Объявляет — int32 Diff = FMath::Abs(Time.Value - Section->GetExclusiveEndFrame().Value);
306     Если (!MinDiff.IsSet())
308       Записывает в MinDiff значение Diff
309       Записывает в ClosestSectionIndex значение SectionIndex
310       Записывает в bStartFrame значение false
312     Иначе
312       Если (Diff < MinDiff.GetValue())
314         Записывает в MinDiff значение Diff
315         Записывает в ClosestSectionIndex значение SectionIndex
316         Записывает в bStartFrame значение false
321 Если (ClosestSectionIndex != -1)
323   Объявляет — UMovieSceneSection* ClosestSection = Sections[ClosestSectionIndex];
324   Если (bStartFrame)
326     Вызывает ClosestSection->SetStartFrame(Time)
328   Иначе
330     Вызывает ClosestSection->SetEndFrame(Time)
333   Возвращает ClosestSection
336 Возвращает nullptr
```

<a id="sym-1479361"></a>

## UMovieScenePropertyTrack::FindOrAddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 339 · function

```
UMovieSceneSection * UMovieScenePropertyTrack::FindOrAddSection(FFrameNumber Time,bool & bSectionAdded)
```

AST · строки 339–360

```
341 Записывает в bSectionAdded значение false
343 Объявляет — UMovieSceneSection* FoundSection = FindSection(Time);
344 Если (FoundSection)
346   Возвращает FoundSection
350 Объявляет — UMovieSceneSection* NewSection = CreateNewSection();
351 Вызывает ensureAlwaysMsgf(NewSection->HasAnyFlags(RF_Transactional), TEXT("CreateNewSection must return an instance with RF_Transactional set! (pass RF_Transactional to NewObject)"))
352 Вызывает NewSection->SetFlags(RF_Transactional)
353 Вызывает NewSection->SetRange(TRange<FFrameNumber>::Inclusive(Time, Time))
355 Вызывает UMovieSceneTrack::AddSection(FSectionParameter(*NewSection))
357 Записывает в bSectionAdded значение true
359 Возвращает NewSection
```

<a id="sym-1479362"></a>

## UMovieScenePropertyTrack::SetSectionToKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 362 · function

```
void UMovieScenePropertyTrack::SetSectionToKey(UMovieSceneSection * InSection)
```

Выполняет присваивание SectionToKey из InSection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 362–365

```
364 Записывает в SectionToKey значение InSection
```

<a id="sym-1479363"></a>

## UMovieScenePropertyTrack::GetSectionToKey

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 367 · function

```
UMovieSceneSection * UMovieScenePropertyTrack::GetSectionToKey() const
```

AST · строки 367–370

```
369 Возвращает SectionToKey
```

<a id="sym-1479364"></a>

## FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 375 · function

```
void FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(UMovieSceneSection & Section,const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 375–522

```
377 Объявляет — using namespace UE::MovieScene;
380 Объявляет — TArray<FString> PropertyPathSegments;
381 Ветка препроцессора — #if WITH_EDITORONLY_DATA
382   Объявляет — const UClass* ParentBoundClass = nullptr;
385 Объявляет — UMovieScenePropertyTrack* PropertyTrack = Section.GetTypedOuter<UMovieScenePropertyTrack>();
386 Объявляет — UMovieScene* MovieScene = Section.GetTypedOuter<UMovieScene>();
387 Если (PropertyTrack && MovieScene)
389   Объявляет — const FMovieScenePropertyBinding& PropertyBinding = PropertyTrack->GetPropertyBinding();
390   Вызывает PropertyBinding.PropertyPath.ToString().ParseIntoArray(PropertyPathSegments, TEXT("."), true)
392   Ветка препроцессора — #if WITH_EDITORONLY_DATA
393     Объявляет — FGuid ParentBindingGuid = OutFieldBuilder->GetSharedMetaData().ObjectBindingID;
394     Если (ParentBindingGuid.IsValid())
396       Если (const FMovieScenePossessable* ParentPossessable = MovieScene->FindPossessable(ParentBindingGuid))
398         Записывает в ParentBoundClass значение ParentPossessable->GetPossessedObjectClass()
400       Иначе
400         Если (const FMovieSceneSpawnable* ParentSpawnable = MovieScene->FindSpawnable(ParentBindingGuid))
402           Записывает в ParentBoundClass значение ParentSpawnable->GetObjectTemplate() ? ParentSpawnable->GetObjectTemplate()->GetClass() : nullptr
409 Объявляет — FMovieSceneEvaluationFieldEntityMetaData MainMetaData(InMetaData);
411 Ветка препроцессора — #if WITH_EDITORONLY_DATA
414   Если (ParentBoundClass && PropertyPathSegments.Num() > 0)
416     Если (FProperty* HeadProperty = ParentBoundClass->FindPropertyByName(*PropertyPathSegments[0]))
418       Объявляет — const FString InterpNotifyMetaData = HeadProperty->GetMetaData(TEXT("InterpNotify"));
419       Если (!InterpNotifyMetaData.IsEmpty())
421         Записывает в MainMetaData.NotifyFunctionName значение FName(InterpNotifyMetaData)
426   Ветка препроцессора — #else
432 Объявляет — int32 NumOverridenChannels = 0;
433 Объявляет — IMovieSceneChannelOverrideProvider* RegistryProvider = Cast<IMovieSceneChannelOverrideProvider>(&Section);
434 Если (RegistryProvider)
436   Если (UMovieSceneSectionChannelOverrideRegistry* OverrideRegistry = RegistryProvider->GetChannelOverrideRegistry(false))
438     Записывает в NumOverridenChannels значение OverrideRegistry->NumChannels()
439     Вызывает OverrideRegistry->PopulateEvaluationFieldImpl(EffectiveRange, MainMetaData, OutFieldBuilder, Section)
443 Объявляет — const int32 NumChannels = Section.GetChannelProxy().NumChannels();
444 Если (NumChannels > NumOverridenChannels)
447   Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(&Section, SectionPropertyValueImportingID);
448   Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(MainMetaData);
449   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
454 Если (PropertyPathSegments.Num() > 0)
465   Объявляет — FString EditConditionPropertyPath = FString::Join( MakeArrayView(PropertyPathSegments.GetData(), PropertyPathSegments.Num() - 1), TEXT("."));
468   Объявляет — bool bHasEditCondition = false;
470   Ветка препроцессора — #if WITH_EDITORONLY_DATA
472     Если (ParentBoundClass)
474       Объявляет — FCachedPropertyPath PropertyPath(PropertyPathSegments);
475       Вызывает PropertyPath.Resolve(ParentBoundClass->GetDefaultObject())
476       Если (const FProperty* LeafProperty = PropertyPath.GetFProperty())
478         Объявляет — const FString EditConditionPropertyName = LeafProperty->GetMetaData("EditCondition");
479         Если (!EditConditionPropertyName.IsEmpty())
481           Если (!EditConditionPropertyPath.IsEmpty())
483             Вызывает EditConditionPropertyPath.Append(".")
485           Вызывает EditConditionPropertyPath.Append(EditConditionPropertyName)
486           Записывает в bHasEditCondition значение true
491     Ветка препроцессора — #else
496       Если (PropertyPathSegments.Num() >= 2 && PropertyPathSegments[PropertyPathSegments.Num() - 2] == "PostProcessSettings")
498         Объявляет — FString EditConditionPropertyName = PropertyPathSegments[PropertyPathSegments.Num() - 1];
499         Вызывает EditConditionPropertyName.InsertAt(0, TEXT("bOverride_"))
501         Если (!EditConditionPropertyPath.IsEmpty())
503           Вызывает EditConditionPropertyPath.Append(".")
505         Вызывает EditConditionPropertyPath.Append(EditConditionPropertyName)
506         Записывает в bHasEditCondition значение true
511   Если (bHasEditCondition)
513     Объявляет — FMovieSceneEvaluationFieldEntityMetaData OverrideToggleMetaData(InMetaData);
514     Записывает в OverrideToggleMetaData.OverrideBoundPropertyPath значение EditConditionPropertyPath
516     Объявляет — const int32 OverrideToggleEntityIndex = OutFieldBuilder->FindOrAddEntity(&Section, SectionEditConditionToggleImportingID);
517     Объявляет — const int32 OverrideToggleMetaDataIndex = OutFieldBuilder->AddMetaData(OverrideToggleMetaData);
518     Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, OverrideToggleEntityIndex, OverrideToggleMetaDataIndex)
```

<a id="sym-1479365"></a>

## FMovieScenePropertyTrackEntityImportHelper::IsPropertyValueID

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 524 · function

```
bool FMovieScenePropertyTrackEntityImportHelper::IsPropertyValueID(const UE::MovieScene::FEntityImportParams & Params)
```

Результат определяет оператор == для левого операнда Params.EntityID и правого операнда SectionPropertyValueImportingID.

AST · строки 524–527

```
526 Возвращает Params.EntityID == SectionPropertyValueImportingID
```

<a id="sym-1479366"></a>

## FMovieScenePropertyTrackEntityImportHelper::IsEditConditionToggleID

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 529 · function

```
bool FMovieScenePropertyTrackEntityImportHelper::IsEditConditionToggleID(const UE::MovieScene::FEntityImportParams & Params)
```

Результат определяет оператор == для левого операнда Params.EntityID и правого операнда SectionEditConditionToggleImportingID.

AST · строки 529–532

```
531 Возвращает Params.EntityID == SectionEditConditionToggleImportingID
```

<a id="sym-1479367"></a>

## FMovieScenePropertyTrackEntityImportHelper::ImportEditConditionToggleEntity

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 534 · function

```
void FMovieScenePropertyTrackEntityImportHelper::ImportEditConditionToggleEntity(const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 534–577

```
536 Объявляет — using namespace UE::MovieScene;
538 Если (!ensure(Params.EntityMetaData))
540   Завершает вызов без значения
543 Объявляет — const FString& OverrideBoundPropertyPath = Params.EntityMetaData->OverrideBoundPropertyPath;
544 Если (!ensure(!OverrideBoundPropertyPath.IsEmpty()))
546   Завершает вызов без значения
550 Если (Params.InterrogationKey.IsValid())
552   Завершает вызов без значения
555 Объявляет — int32 LastDotIndex = INDEX_NONE;
556 Вызывает OverrideBoundPropertyPath.FindLastChar('.', LastDotIndex)
557 Объявляет — const FName OverrideBoundPropertyName = SanitizeBoolPropertyName( (LastDotIndex != INDEX_NONE) ? FName(OverrideBoundPropertyPath.RightChop(LastDotIndex + 1)) : FName(OverrideBoundPropertyPath) );
563 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
564 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
566 Объявляет — const FGuid ObjectBindingID = Params.GetObjectBindingID();
567 Объявляет — const FMovieScenePropertyBinding OverrideTogglePropertyBinding(OverrideBoundPropertyName, OverrideBoundPropertyPath);
569 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(Components->BoolResult, true) .Add(Components->BlenderType, UMovieScenePiecewiseBoolBlenderSystem::StaticClass()) .Add(Components->PropertyBinding, OverrideTogglePropertyBinding) .AddConditional(Components->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .AddTag(TracksComponents->Bool.PropertyTag) )
```

<a id="sym-1479368"></a>

## FMovieScenePropertyTrackEntityImportHelper::SanitizeBoolPropertyName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieScenePropertyTrack.cpp, строка 579 · function

```
FName FMovieScenePropertyTrackEntityImportHelper::SanitizeBoolPropertyName(FName InPropertyName)
```

AST · строки 579–584

```
581 Объявляет — FString PropertyVarName = InPropertyName.ToString();
582 Вызывает PropertyVarName.RemoveFromStart("b", ESearchCase::CaseSensitive)
583 Возвращает FName(*PropertyVarName)
```

<a id="sym-1479369"></a>

## UMovieSceneRotatorTrack::UMovieSceneRotatorTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneRotatorTrack.cpp, строка 10 · function

```
UMovieSceneRotatorTrack::UMovieSceneRotatorTrack(const FObjectInitializer & InObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(InObjectInitializer)
13 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-1479370"></a>

## UMovieSceneRotatorTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneRotatorTrack.cpp, строка 16 · function

```
bool UMovieSceneRotatorTrack::SupportsType(TSubclassOf<UMovieSceneSection> InSectionClass) const
```

AST · строки 16–19

```
18 Возвращает InSectionClass == UMovieSceneRotatorSection::StaticClass()
```

<a id="sym-1479371"></a>

## UMovieSceneRotatorTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneRotatorTrack.cpp, строка 21 · function

```
UMovieSceneSection * UMovieSceneRotatorTrack::CreateNewSection()
```

AST · строки 21–24

```
23 Возвращает NewObject<UMovieSceneRotatorSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479372"></a>

## UMovieSceneRotatorTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneRotatorTrack.cpp, строка 26 · function

```
void UMovieSceneRotatorTrack::AddSection(UMovieSceneSection & InSection)
```

Передаёт управление Sections.Add с аргументами &InSection. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Sections.Add(&InSection)
```

<a id="sym-1479373"></a>

## UMovieSceneRotatorTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneRotatorTrack.cpp, строка 31 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneRotatorTrack::GetAllSections() const
```

Границы Ctags · строки 31–34

```
33 Возвращает Sections
```

<a id="sym-1479374"></a>

## UMovieSceneRotatorTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneRotatorTrack.cpp, строка 36 · function

```
bool UMovieSceneRotatorTrack::HasSection(const UMovieSceneSection & InSection) const
```

Возвращает результат Sections.Contains с аргументами &InSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Sections.Contains(&InSection)
```

<a id="sym-1479375"></a>

## UMovieSceneRotatorTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneRotatorTrack.cpp, строка 41 · function

```
bool UMovieSceneRotatorTrack::IsEmpty() const
```

Возвращает результат Sections.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Sections.IsEmpty()
```

<a id="sym-1479376"></a>

## UMovieSceneRotatorTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneRotatorTrack.cpp, строка 46 · function

```
void UMovieSceneRotatorTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Sections.Empty()
```

<a id="sym-1479377"></a>

## UMovieSceneRotatorTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneRotatorTrack.cpp, строка 51 · function

```
void UMovieSceneRotatorTrack::RemoveSection(UMovieSceneSection & InSection)
```

Передаёт управление Sections.Remove с аргументами &InSection. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Sections.Remove(&InSection)
```

<a id="sym-1479378"></a>

## UMovieSceneRotatorTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneRotatorTrack.cpp, строка 56 · function

```
void UMovieSceneRotatorTrack::RemoveSectionAt(int32 InSectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами InSectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Sections.RemoveAt(InSectionIndex)
```

<a id="sym-1479379"></a>

## UMovieSceneSkeletalAnimationTrack::UMovieSceneSkeletalAnimationTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSkeletalAnimationTrack.cpp, строка 36 · function

```
UMovieSceneSkeletalAnimationTrack::UMovieSceneSkeletalAnimationTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–49

```
37 Инициализирует — : Super(ObjectInitializer) , bUseLegacySectionIndexBlend(false)
40 Ветка препроцессора — #if WITH_EDITORONLY_DATA
41   Записывает в TrackTint значение FColor(124, 15, 124, 65)
42   Записывает в bSupportsDefaultSections значение false
45 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
47 Записывает в EvalOptions.bEvaluateNearestSection_DEPRECATED значение EvalOptions.bCanEvaluateNearestSection = true
48 Записывает в SwapRootBone значение ESwapRootBone::SwapRootBone_None
```

<a id="sym-1479380"></a>

## UMovieSceneSkeletalAnimationTrack::GetAnimSectionsAtTime

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSkeletalAnimationTrack.cpp, строка 55 · function

```
TArray<UMovieSceneSection * > UMovieSceneSkeletalAnimationTrack::GetAnimSectionsAtTime(FFrameNumber Time)
```

AST · строки 55–67

```
57 Объявляет — TArray<UMovieSceneSection*> Sections;
58 Перебор — for (UMovieSceneSection* Section : AnimationSections)
60   Если (Section->IsTimeWithinSection(Time))
62     Вызывает Sections.Add(Section)
66 Возвращает Sections
```

<a id="sym-1479381"></a>

## UMovieSceneSkeletalAnimationTrack::ShouldUseRootMotions

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSkeletalAnimationTrack.cpp, строка 69 · function

```
bool UMovieSceneSkeletalAnimationTrack::ShouldUseRootMotions() const
```

AST · строки 69–90

```
75 Если (SwapRootBone != ESwapRootBone::SwapRootBone_None)
77   Возвращает true
79 Перебор — for (const UMovieSceneSection* Section : AnimationSections)
81   Если (const UMovieSceneSkeletalAnimationSection* AnimSection = Cast<const UMovieSceneSkeletalAnimationSection>(Section))
83     Если (AnimSection->Params.SwapRootBone != ESwapRootBone::SwapRootBone_None)
85       Возвращает true
89 Возвращает false
```

<a id="sym-1479382"></a>

## UMovieSceneSkeletalAnimationTrack::PostLoad

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSkeletalAnimationTrack.cpp, строка 95 · function

```
void UMovieSceneSkeletalAnimationTrack::PostLoad()
```

AST · строки 95–150

```
98 Объявляет — TOptional<ESwapRootBone> SectionsSwapRootBone;
99 Объявляет — bool bAllSectionsSameSwapRootBone = false;
100 Цикл — for (int32 SectionIndex = 0; SectionIndex < AnimationSections.Num(); )
102   Объявляет — UMovieSceneSection* Section = AnimationSections[SectionIndex];
104   Если (Section == nullptr)
106     Ветка препроцессора — #if WITH_EDITOR
107       Вызывает UE_LOGF(LogMovieScene, Warning, "Removing null section from %ls:%ls", *GetPathName(), *GetDisplayName().ToString())
109     Вызывает AnimationSections.RemoveAt(SectionIndex)
111   Иначе
111     Если (Section->GetRange().IsEmpty())
113       Ветка препроцессора — #if WITH_EDITOR
116       Вызывает AnimationSections.RemoveAt(SectionIndex)
118     Иначе
120       Операция — ++SectionIndex
121       Если (UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Section))
123         Если (SectionsSwapRootBone.IsSet())
125           Если (SectionsSwapRootBone.GetValue() != AnimSection->Params.SwapRootBone)
127             Записывает в bAllSectionsSameSwapRootBone значение false
130         Иначе
132           Записывает в SectionsSwapRootBone значение AnimSection->Params.SwapRootBone
133           Записывает в bAllSectionsSameSwapRootBone значение true
139 Если (bAllSectionsSameSwapRootBone && SectionsSwapRootBone.IsSet())
141   Записывает в SwapRootBone значение SectionsSwapRootBone.GetValue()
144 Вызывает Super::PostLoad()
146 Если (GetLinkerCustomVersion(FMovieSceneEvaluationCustomVersion::GUID) < FMovieSceneEvaluationCustomVersion::AddBlendingSupport)
148   Записывает в bUseLegacySectionIndexBlend значение true
```

<a id="sym-1479383"></a>

## UMovieSceneSkeletalAnimationTrack::SetSwapRootBone

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSkeletalAnimationTrack.cpp, строка 152 · function

```
void UMovieSceneSkeletalAnimationTrack::SetSwapRootBone(ESwapRootBone InValue)
```

AST · строки 152–164

```
154 Записывает в SwapRootBone значение InValue
155 Перебор — for (UMovieSceneSection* Section : AnimationSections)
157   Объявляет — UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Section);
158   Если (AnimSection)
160     Записывает в AnimSection->Params.SwapRootBone значение SwapRootBone
163 Записывает в RootMotionParams.bRootMotionsDirty значение true
```

<a id="sym-1479384"></a>

## UMovieSceneSkeletalAnimationTrack::GetSwapRootBone

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSkeletalAnimationTrack.cpp, строка 166 · function

```
ESwapRootBone UMovieSceneSkeletalAnimationTrack::GetSwapRootBone() const
```

AST · строки 166–169

```
168 Возвращает SwapRootBone
```

<a id="sym-1479385"></a>

## UMovieSceneSkeletalAnimationTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSkeletalAnimationTrack.cpp, строка 173 · function

```
FText UMovieSceneSkeletalAnimationTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает LOCTEXT("TrackName", "Animation")
```

<a id="sym-1479386"></a>

## UMovieSceneSkeletalAnimationTrack::PopulateEvaluationTree

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSkeletalAnimationTrack.cpp, строка 180 · function

```
bool UMovieSceneSkeletalAnimationTrack::PopulateEvaluationTree(TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData) const
```

AST · строки 180–206

```
182 Объявляет — using namespace UE::MovieScene;
184 Если (!bUseLegacySectionIndexBlend)
186   Вызывает FEvaluationTreePopulationRules::HighPassPerRow(AnimationSections, OutData)
188 Иначе
193   Объявляет — auto SortByLatestInArrayAndRow = [](const FEvaluationTreePopulationRules::FSortedSection& A, const FEvaluationTreePopulationRules::FSortedSection& B) { if (A.Row() == B.Row()) { return A.Index > B.Index; } return A.Row() < B.Row(); };
203   Вызывает UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustomPerRow(AnimationSections, OutData, SortByLatestInArrayAndRow)
205 Возвращает true
```

<a id="sym-1479387"></a>

## UMovieSceneSkeletalAnimationTrack::PopulateEvaluationTree::__anon1e7f0a470102

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSkeletalAnimationTrack.cpp, строка 194 · function

```
UMovieSceneSkeletalAnimationTrack::PopulateEvaluationTree::__anon1e7f0a470102(const FEvaluationTreePopulationRules::FSortedSection& A, const FEvaluationTreePopulationRules::FSortedSection& B)
```

Лямбда AST · строки 194–201

```
193 Захват лямбды — []
195 Если (A.Row() == B.Row())
197   Возвращает A.Index > B.Index
200 Возвращает A.Row() < B.Row()
```

<a id="sym-1479388"></a>

## UMovieSceneSlomoTrack::UMovieSceneSlomoTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSlomoTrack.cpp, строка 15 · function

```
UMovieSceneSlomoTrack::UMovieSceneSlomoTrack(const FObjectInitializer & Init)
```

AST · строки 15–19

```
16 Инициализирует — : Super(Init)
18 Записывает в EvalOptions.bCanEvaluateNearestSection значение true
```

<a id="sym-1479389"></a>

## UMovieSceneSlomoTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSlomoTrack.cpp, строка 21 · function

```
bool UMovieSceneSlomoTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 21–24

```
23 Возвращает SectionClass == UMovieSceneSlomoSection::StaticClass()
```

<a id="sym-1479390"></a>

## UMovieSceneSlomoTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSlomoTrack.cpp, строка 26 · function

```
UMovieSceneSection * UMovieSceneSlomoTrack::CreateNewSection()
```

AST · строки 26–29

```
28 Возвращает NewObject<UMovieSceneSlomoSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479391"></a>

## UMovieSceneSlomoTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneSlomoTrack.cpp, строка 33 · function

```
FText UMovieSceneSlomoTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Time Dilation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("TrackName", "Time Dilation")
```

<a id="sym-1479392"></a>

## UMovieSceneStringTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneStringTrack.cpp, строка 16 · function

```
void UMovieSceneStringTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Sections.Add(&Section)
```

<a id="sym-1479393"></a>

## UMovieSceneStringTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneStringTrack.cpp, строка 22 · function

```
bool UMovieSceneStringTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 22–25

```
24 Возвращает SectionClass == UMovieSceneStringSection::StaticClass()
```

<a id="sym-1479394"></a>

## UMovieSceneStringTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneStringTrack.cpp, строка 28 · function

```
UMovieSceneSection * UMovieSceneStringTrack::CreateNewSection()
```

AST · строки 28–31

```
30 Возвращает NewObject<UMovieSceneStringSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479395"></a>

## UMovieSceneStringTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneStringTrack.cpp, строка 34 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneStringTrack::GetAllSections() const
```

Границы Ctags · строки 34–37

```
36 Возвращает Sections
```

<a id="sym-1479396"></a>

## UMovieSceneStringTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneStringTrack.cpp, строка 40 · function

```
bool UMovieSceneStringTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479397"></a>

## UMovieSceneStringTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneStringTrack.cpp, строка 46 · function

```
bool UMovieSceneStringTrack::IsEmpty() const
```

AST · строки 46–49

```
48 Возвращает (Sections.Num() == 0)
```

<a id="sym-1479398"></a>

## UMovieSceneStringTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneStringTrack.cpp, строка 52 · function

```
void UMovieSceneStringTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Sections.Empty()
```

<a id="sym-1479399"></a>

## UMovieSceneStringTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneStringTrack.cpp, строка 58 · function

```
void UMovieSceneStringTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Sections.Remove(&Section)
```

<a id="sym-1479400"></a>

## UMovieSceneStringTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneStringTrack.cpp, строка 64 · function

```
void UMovieSceneStringTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1479401"></a>

## UMovieSceneTextTrack::UMovieSceneTextTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTextTrack.cpp, строка 8 · function

```
UMovieSceneTextTrack::UMovieSceneTextTrack()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1479402"></a>

## UMovieSceneTextTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTextTrack.cpp, строка 12 · function

```
bool UMovieSceneTextTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 12–15

```
14 Возвращает SectionClass == UMovieSceneTextSection::StaticClass()
```

<a id="sym-1479403"></a>

## UMovieSceneTextTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTextTrack.cpp, строка 17 · function

```
UMovieSceneSection * UMovieSceneTextTrack::CreateNewSection()
```

AST · строки 17–20

```
19 Возвращает NewObject<UMovieSceneTextSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479404"></a>

## UMovieSceneTextTrack::AddSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTextTrack.cpp, строка 22 · function

```
void UMovieSceneTextTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Sections.Add(&Section)
```

<a id="sym-1479405"></a>

## UMovieSceneTextTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTextTrack.cpp, строка 27 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneTextTrack::GetAllSections() const
```

Границы Ctags · строки 27–30

```
29 Возвращает Sections
```

<a id="sym-1479406"></a>

## UMovieSceneTextTrack::HasSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTextTrack.cpp, строка 32 · function

```
bool UMovieSceneTextTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Sections.Contains(&Section)
```

<a id="sym-1479407"></a>

## UMovieSceneTextTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTextTrack.cpp, строка 37 · function

```
bool UMovieSceneTextTrack::IsEmpty() const
```

Возвращает результат Sections.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Sections.IsEmpty()
```

<a id="sym-1479408"></a>

## UMovieSceneTextTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTextTrack.cpp, строка 42 · function

```
void UMovieSceneTextTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Sections.Empty()
```

<a id="sym-1479409"></a>

## UMovieSceneTextTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTextTrack.cpp, строка 47 · function

```
void UMovieSceneTextTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Sections.Remove(&Section)
```

<a id="sym-1479410"></a>

## UMovieSceneTextTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTextTrack.cpp, строка 52 · function

```
void UMovieSceneTextTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1479411"></a>

## UMovieSceneTransformTrack::UMovieSceneTransformTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTransformTrack.cpp, строка 9 · function

```
UMovieSceneTransformTrack::UMovieSceneTransformTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–19

```
10 Инициализирует — : Super(ObjectInitializer)
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13   Записывает в TrackTint значение FColor(65, 173, 164, 65)
16 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
18 Записывает в EvalOptions.bEvaluateNearestSection_DEPRECATED значение EvalOptions.bCanEvaluateNearestSection = true
```

<a id="sym-1479412"></a>

## UMovieSceneTransformTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTransformTrack.cpp, строка 21 · function

```
bool UMovieSceneTransformTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 21–24

```
23 Возвращает SectionClass == UMovieScene3DTransformSection::StaticClass()
```

<a id="sym-1479413"></a>

## UMovieSceneTransformTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneTransformTrack.cpp, строка 26 · function

```
UMovieSceneSection * UMovieSceneTransformTrack::CreateNewSection()
```

AST · строки 26–29

```
28 Возвращает NewObject<UMovieScene3DTransformSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479414"></a>

## UMovieSceneFloatVectorTrack::UMovieSceneFloatVectorTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVectorTrack.cpp, строка 9 · function

```
UMovieSceneFloatVectorTrack::UMovieSceneFloatVectorTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super( ObjectInitializer )
12 Записывает в NumChannelsUsed значение 0
13 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-1479415"></a>

## UMovieSceneFloatVectorTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVectorTrack.cpp, строка 17 · function

```
bool UMovieSceneFloatVectorTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 17–20

```
19 Возвращает SectionClass == UMovieSceneFloatVectorSection::StaticClass()
```

<a id="sym-1479416"></a>

## UMovieSceneFloatVectorTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVectorTrack.cpp, строка 22 · function

```
UMovieSceneSection * UMovieSceneFloatVectorTrack::CreateNewSection()
```

AST · строки 22–27

```
24 Объявляет — UMovieSceneFloatVectorSection* NewSection = NewObject<UMovieSceneFloatVectorSection>(this, NAME_None, RF_Transactional);
25 Вызывает NewSection->SetChannelsUsed(NumChannelsUsed)
26 Возвращает NewSection
```

<a id="sym-1479417"></a>

## UMovieSceneFloatVectorTrack::InitializeFromProperty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVectorTrack.cpp, строка 29 · function

```
void UMovieSceneFloatVectorTrack::InitializeFromProperty(const FProperty * Property,const UE::MovieScene::FPropertyDefinition * Definition)
```

AST · строки 29–51

```
31 Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(Property);
33 Объявляет — FName StructName = StructProp ? StructProp->Struct->GetFName() : NAME_None;
35 Если (StructName == NAME_Vector2f)
37   Вызывает SetNumChannelsUsed(2)
39 Иначе
39   Если (StructName == NAME_Vector3f)
41     Вызывает SetNumChannelsUsed(3)
43   Иначе
43     Если (StructName == NAME_Vector4f)
45       Вызывает SetNumChannelsUsed(4)
47     Иначе
49       Вызывает ensureAlwaysMsgf(false, TEXT("Attempting to create a vector track with an unsupported property type"))
```

<a id="sym-1479418"></a>

## UMovieSceneDoubleVectorTrack::UMovieSceneDoubleVectorTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVectorTrack.cpp, строка 54 · function

```
UMovieSceneDoubleVectorTrack::UMovieSceneDoubleVectorTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–59

```
55 Инициализирует — : Super( ObjectInitializer )
57 Записывает в NumChannelsUsed значение 0
58 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-1479419"></a>

## UMovieSceneDoubleVectorTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVectorTrack.cpp, строка 62 · function

```
bool UMovieSceneDoubleVectorTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 62–65

```
64 Возвращает SectionClass == UMovieSceneDoubleVectorSection::StaticClass()
```

<a id="sym-1479420"></a>

## UMovieSceneDoubleVectorTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVectorTrack.cpp, строка 67 · function

```
UMovieSceneSection * UMovieSceneDoubleVectorTrack::CreateNewSection()
```

AST · строки 67–72

```
69 Объявляет — UMovieSceneDoubleVectorSection* NewSection = NewObject<UMovieSceneDoubleVectorSection>(this, NAME_None, RF_Transactional);
70 Вызывает NewSection->SetChannelsUsed(NumChannelsUsed)
71 Возвращает NewSection
```

<a id="sym-1479421"></a>

## UMovieSceneDoubleVectorTrack::InitializeFromProperty

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVectorTrack.cpp, строка 74 · function

```
void UMovieSceneDoubleVectorTrack::InitializeFromProperty(const FProperty * Property,const UE::MovieScene::FPropertyDefinition * Definition)
```

AST · строки 74–96

```
76 Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(Property);
78 Объявляет — FName StructName = StructProp ? StructProp->Struct->GetFName() : NAME_None;
80 Если (StructName == NAME_Vector2D)
82   Вызывает SetNumChannelsUsed(2)
84 Иначе
84   Если (StructName == NAME_Vector3d || StructName == NAME_Vector)
86     Вызывает SetNumChannelsUsed(3)
88   Иначе
88     Если (StructName == NAME_Vector4d || StructName == NAME_Vector4)
90       Вызывает SetNumChannelsUsed(4)
92     Иначе
94       Вызывает ensureAlwaysMsgf(false, TEXT("Attempting to create a vector track with an unsupported property type"))
```

<a id="sym-1479422"></a>

## UMovieSceneVisibilityTrack::UMovieSceneVisibilityTrack

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVisibilityTrack.cpp, строка 15 · function

```
UMovieSceneVisibilityTrack::UMovieSceneVisibilityTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1479423"></a>

## UMovieSceneVisibilityTrack::PostLoad

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVisibilityTrack.cpp, строка 20 · function

```
void UMovieSceneVisibilityTrack::PostLoad()
```

AST · строки 20–53

```
23 Объявляет — TArray<uint8> Bytes;
24 Объявляет — bool bUpgraded = false;
26 Цикл — for (int32 Index = 0; Index < Sections.Num(); ++Index)
28   Объявляет — UMovieSceneBoolSection* BoolSection = ExactCast<UMovieSceneBoolSection>(Sections[Index]);
29   Если (BoolSection)
31     Вызывает BoolSection->ConditionalPostLoad()
32     Вызывает Bytes.Reset()
34     Вызывает FObjectWriter(BoolSection, Bytes)
35     Объявляет — UMovieSceneVisibilitySection* NewSection = NewObject<UMovieSceneVisibilitySection>(this, NAME_None, RF_Transactional);
38     Вызывает NewSection->GetChannel().SetDefault(false)
39     Вызывает NewSection->GetChannel().RemoveDefault()
40     Вызывает FObjectReader(NewSection, Bytes)
42     Записывает в Sections[Index] значение NewSection
43     Записывает в bUpgraded значение true
47 Если (bUpgraded)
49   Вызывает ForceUpdateEvaluationTree()
52 Вызывает Super::PostLoad()
```

<a id="sym-1479424"></a>

## UMovieSceneVisibilityTrack::Serialize

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVisibilityTrack.cpp, строка 55 · function

```
void UMovieSceneVisibilityTrack::Serialize(FArchive & Ar)
```

AST · строки 55–71

```
57 Вызывает Super::Serialize(Ar)
60 Если (Ar.IsLoading())
62   Цикл — for (int32 Index = 0; Index < Sections.Num(); ++Index)
64     Объявляет — UMovieSceneBoolSection* BoolSection = ExactCast<UMovieSceneBoolSection>(Sections[Index]);
65     Если (BoolSection)
67       Вызывает Ar.Preload(BoolSection)
```

<a id="sym-1479425"></a>

## UMovieSceneVisibilityTrack::SupportsType

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVisibilityTrack.cpp, строка 73 · function

```
bool UMovieSceneVisibilityTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 73–76

```
75 Возвращает SectionClass == UMovieSceneVisibilitySection::StaticClass()
```

<a id="sym-1479426"></a>

## UMovieSceneVisibilityTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVisibilityTrack.cpp, строка 78 · function

```
UMovieSceneSection * UMovieSceneVisibilityTrack::CreateNewSection()
```

AST · строки 78–81

```
80 Возвращает NewObject<UMovieSceneVisibilitySection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1479427"></a>

## UMovieSceneVisibilityTrack::ProcessSourceValueForKeying

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVisibilityTrack.cpp, строка 85 · function

```
void UMovieSceneVisibilityTrack::ProcessSourceValueForKeying(const FProperty * Property,UE::MovieScene::FSourcePropertyValue & InOutValue) const
```

AST · строки 85–97

```
90 Если (Property && CastField<FBoolProperty>(Property))
92   Если (const bool* CurrentValue = InOutValue.Cast<bool>())
94     Записывает в InOutValue значение UE::MovieScene::FSourcePropertyValue::FromValue(!*CurrentValue)
```

<a id="sym-1479428"></a>

## UMovieSceneVisibilityTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Private/Tracks/MovieSceneVisibilityTrack.cpp, строка 103 · function

```
FText UMovieSceneVisibilityTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает LOCTEXT("DisplayName", "Visibility")
```

<a id="sym-1479429"></a>

## UMovieSceneReplaceableActorBinding::GetBindingTypePrettyName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 29 · prototype

```
FText UMovieSceneReplaceableActorBinding::GetBindingTypePrettyName() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477126)

<a id="sym-1479430"></a>

## UMovieSceneReplaceableActorBinding::ResolveRuntimeBindingInternal

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 37 · function

```
FMovieSceneBindingResolveResult UMovieSceneReplaceableActorBinding::ResolveRuntimeBindingInternal(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

Возвращает результат FMovieSceneBindingResolveResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FMovieSceneBindingResolveResult()
```

<a id="sym-1479431"></a>

## UMovieSceneReplaceableActorBinding::InitReplaceableBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 40 · function

```
void UMovieSceneReplaceableActorBinding::InitReplaceableBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1479432"></a>

## UMovieSceneReplaceableActorBinding::GetInnerSpawnableClass

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 42 · prototype

```
TSubclassOf<UMovieSceneSpawnableBindingBase> UMovieSceneReplaceableActorBinding::GetInnerSpawnableClass() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477125)

<a id="sym-1479433"></a>

## UMovieSceneReplaceableActorBinding::GetCustomBindingPriority

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 44 · function

```
int32 UMovieSceneReplaceableActorBinding::GetCustomBindingPriority() const
```

AST · строки 44–44

```
44 Возвращает BaseEnginePriority + 1
```

<a id="sym-1479434"></a>

## UMovieSceneReplaceableActorBinding_BPBase::GetBindingTypePrettyName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 62 · prototype

```
FText UMovieSceneReplaceableActorBinding_BPBase::GetBindingTypePrettyName() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477127)

<a id="sym-1479435"></a>

## UMovieSceneReplaceableActorBinding_BPBase::GetBindingTrackIconTooltip

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 63 · prototype

```
FText UMovieSceneReplaceableActorBinding_BPBase::GetBindingTrackIconTooltip() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477128)

<a id="sym-1479436"></a>

## UMovieSceneReplaceableActorBinding_BPBase::OnBindingAddedOrChanged

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 65 · prototype

```
void UMovieSceneReplaceableActorBinding_BPBase::OnBindingAddedOrChanged(UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477129)

<a id="sym-1479437"></a>

## UMovieSceneReplaceableActorBinding_BPBase::GetCustomBindingPriority

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 94 · function

```
int32 UMovieSceneReplaceableActorBinding_BPBase::GetCustomBindingPriority() const
```

AST · строки 94–94

```
94 Возвращает CustomBindingPriority
```

<a id="sym-1479438"></a>

## UMovieSceneReplaceableActorBinding_BPBase::BP_ResolveRuntimeBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 101 · prototype

```
FMovieSceneBindingResolveResult UMovieSceneReplaceableActorBinding_BPBase::BP_ResolveRuntimeBinding(const FMovieSceneBindingResolveContext & ResolveContext) const
```

Явное объявление · строки 101–101

```
101 Объявляет событие UMovieSceneReplaceableActorBinding_BPBase::BP_ResolveRuntimeBinding для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1479439"></a>

## UMovieSceneReplaceableActorBinding_BPBase::BP_InitReplaceableBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 105 · prototype

```
void UMovieSceneReplaceableActorBinding_BPBase::BP_InitReplaceableBinding(UObject * SourceObject,UMovieScene * OwnerMovieScene)
```

Явное объявление · строки 105–105

```
105 Событие UMovieSceneReplaceableActorBinding_BPBase::BP_InitReplaceableBinding допускает переопределение в Blueprint. Нативная точка реализации — BP_InitReplaceableBinding_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1478.md#sym-1477134)

<a id="sym-1479440"></a>

## UMovieSceneReplaceableActorBinding_BPBase::BP_SupportsBindingCreationFromObject

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 109 · prototype

```
bool UMovieSceneReplaceableActorBinding_BPBase::BP_SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

Явное объявление · строки 109–109

```
109 Событие UMovieSceneReplaceableActorBinding_BPBase::BP_SupportsBindingCreationFromObject допускает переопределение в Blueprint. Нативная точка реализации — BP_SupportsBindingCreationFromObject_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1478.md#sym-1477135)

<a id="sym-1479441"></a>

## UMovieSceneReplaceableActorBinding_BPBase::CreateCustomBindingFromBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 115 · prototype

```
UMovieSceneCustomBinding * UMovieSceneReplaceableActorBinding_BPBase::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477130)

<a id="sym-1479442"></a>

## UMovieSceneReplaceableActorBinding_BPBase::ResolveRuntimeBindingInternal

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 120 · prototype

```
FMovieSceneBindingResolveResult UMovieSceneReplaceableActorBinding_BPBase::ResolveRuntimeBindingInternal(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477131)

Комментарий исходника

```
By default we return nullptr here, as we rely on Sequencer's BindingOverride mechanism to bind these actors during runtime.
This can be overridden if desired in subclasses to provide a different way to resolve to an actor at runtime while still using spawnable actor as the preview.
```

<a id="sym-1479443"></a>

## UMovieSceneReplaceableActorBinding_BPBase::InitReplaceableBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 122 · prototype

```
void UMovieSceneReplaceableActorBinding_BPBase::InitReplaceableBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477132)

<a id="sym-1479444"></a>

## UMovieSceneReplaceableActorBinding_BPBase::GetInnerSpawnableClass

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 124 · function

```
TSubclassOf<UMovieSceneSpawnableBindingBase> UMovieSceneReplaceableActorBinding_BPBase::GetInnerSpawnableClass() const
```

AST · строки 124–124

```
124 Возвращает PreviewSpawnableType
```

<a id="sym-1479445"></a>

## UMovieSceneReplaceableActorBinding_BPBase::SupportsBindingCreationFromObject

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableActorBinding.h, строка 126 · prototype

```
bool UMovieSceneReplaceableActorBinding_BPBase::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477133)

<a id="sym-1479446"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::GetBindingTypePrettyName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.h, строка 29 · prototype

```
FText UMovieSceneReplaceableDirectorBlueprintBinding::GetBindingTypePrettyName() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477136)

<a id="sym-1479447"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::OnBindingAddedOrChanged

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.h, строка 30 · prototype

```
void UMovieSceneReplaceableDirectorBlueprintBinding::OnBindingAddedOrChanged(UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477137)

<a id="sym-1479448"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::PostDuplicate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.h, строка 44 · prototype

```
void UMovieSceneReplaceableDirectorBlueprintBinding::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477139)

<a id="sym-1479449"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::CreateCustomBindingFromBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.h, строка 47 · prototype

```
UMovieSceneCustomBinding * UMovieSceneReplaceableDirectorBlueprintBinding::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477138)

<a id="sym-1479450"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::ResolveRuntimeBindingInternal

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.h, строка 52 · prototype

```
FMovieSceneBindingResolveResult UMovieSceneReplaceableDirectorBlueprintBinding::ResolveRuntimeBindingInternal(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477140)

Комментарий исходника

```
By default we return nullptr here, as we rely on Sequencer's BindingOverride mechanism to bind these actors during runtime.
This can be overridden if desired in subclasses to provide a different way to resolve to an actor at runtime while still using spawnable actor as the preview.
```

<a id="sym-1479451"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::InitReplaceableBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.h, строка 55 · function

```
void UMovieSceneReplaceableDirectorBlueprintBinding::InitReplaceableBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1479452"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::GetInnerSpawnableClass

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.h, строка 57 · function

```
TSubclassOf<UMovieSceneSpawnableBindingBase> UMovieSceneReplaceableDirectorBlueprintBinding::GetInnerSpawnableClass() const
```

AST · строки 57–57

```
57 Возвращает PreviewSpawnableType
```

<a id="sym-1479453"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::SupportsBindingCreationFromObject

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.h, строка 59 · function

```
bool UMovieSceneReplaceableDirectorBlueprintBinding::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1479454"></a>

## UMovieSceneSpawnableActorBindingBase::SupportsObjectTemplates

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 29 · function

```
bool UMovieSceneSpawnableActorBindingBase::SupportsObjectTemplates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1479455"></a>

## UMovieSceneSpawnableActorBindingBase::GetObjectTemplate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 32 · function

```
UObject * UMovieSceneSpawnableActorBindingBase::GetObjectTemplate()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-1479456"></a>

## UMovieSceneSpawnableActorBindingBase::SetObjectTemplate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 38 · function

```
void UMovieSceneSpawnableActorBindingBase::SetObjectTemplate(UObject * InObjectTemplate)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1479457"></a>

## UMovieSceneSpawnableActorBindingBase::CopyObjectTemplate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 46 · function

```
void UMovieSceneSpawnableActorBindingBase::CopyObjectTemplate(UObject * InSourceObject,UMovieSceneSequence & MovieSceneSequence)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1479458"></a>

## UMovieSceneSpawnableActorBindingBase::AutoSetNetAddressableName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 52 · prototype

```
void UMovieSceneSpawnableActorBindingBase::AutoSetNetAddressableName()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477148)

Комментарий исходника

```
Automatically determine a value for bNetAddressableName based on the spawnable type
```

<a id="sym-1479459"></a>

## UMovieSceneSpawnableActorBindingBase::GetLevelName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 57 · function

```
FName UMovieSceneSpawnableActorBindingBase::GetLevelName() const
```

AST · строки 57–57

```
57 Возвращает LevelName
```

<a id="sym-1479460"></a>

## UMovieSceneSpawnableActorBindingBase::SetLevelName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 62 · function

```
void UMovieSceneSpawnableActorBindingBase::SetLevelName(FName InLevelName)
```

Выполняет присваивание LevelName из InLevelName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в LevelName значение InLevelName
```

<a id="sym-1479461"></a>

## UMovieSceneSpawnableActorBindingBase::GetActorClass

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 78 · prototype

```
TSubclassOf<AActor> UMovieSceneSpawnableActorBindingBase::GetActorClass() const
```

Явное объявление · строки 78–78

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1479462"></a>

## UMovieSceneSpawnableActorBindingBase::GetActorTemplate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 81 · function

```
AActor * UMovieSceneSpawnableActorBindingBase::GetActorTemplate() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 81–81

```
81 Возвращает nullptr
```

<a id="sym-1479463"></a>

## UMovieSceneSpawnableActorBindingBase::GetSpawnTransform

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 84 · prototype

```
FTransform UMovieSceneSpawnableActorBindingBase::GetSpawnTransform() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477149)

Комментарий исходника

```
Returns the transform to spawn the actor at
```

<a id="sym-1479464"></a>

## UMovieSceneSpawnableActorBindingBase::GetBoundObjectClass

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 86 · function

```
UClass * UMovieSceneSpawnableActorBindingBase::GetBoundObjectClass() const
```

Возвращает результат GetActorClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает GetActorClass()
```

<a id="sym-1479465"></a>

## UMovieSceneSpawnableActorBindingBase::GetCustomBindingPriority

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 89 · function

```
int32 UMovieSceneSpawnableActorBindingBase::GetCustomBindingPriority() const
```

AST · строки 89–89

```
89 Возвращает BaseEnginePriority + 2
```

<a id="sym-1479466"></a>

## UMovieSceneSpawnableActorBindingBase::SpawnObjectInternal

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 96 · prototype

```
UObject * UMovieSceneSpawnableActorBindingBase::SpawnObjectInternal(UWorld * WorldContext,FName SpawnName,const FGuid & BindingId,int32 BindingIndex,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477146)

Комментарий исходника

```
Overridden to handle Actor-specific spawning
```

<a id="sym-1479467"></a>

## UMovieSceneSpawnableActorBindingBase::DestroySpawnedObjectInternal

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 99 · prototype

```
void UMovieSceneSpawnableActorBindingBase::DestroySpawnedObjectInternal(UObject * Object)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477147)

Комментарий исходника

```
Overridden to handle Actor-specific destruction
```

<a id="sym-1479468"></a>

## UMovieSceneSpawnableActorBindingBase::GetSpawnName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 101 · prototype

```
FName UMovieSceneSpawnableActorBindingBase::GetSpawnName(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477152)

<a id="sym-1479469"></a>

## UMovieSceneSpawnableActorBindingBase::GetNetAddressableName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 105 · prototype

```
FName UMovieSceneSpawnableActorBindingBase::GetNetAddressableName(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,const FGuid & BindingId,FMovieSceneSequenceID SequenceID,const FString & BaseName) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477153)

<a id="sym-1479470"></a>

## UMovieSceneSpawnableActorBinding::SupportsObjectTemplates

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 123 · function

```
bool UMovieSceneSpawnableActorBinding::SupportsObjectTemplates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-1479471"></a>

## UMovieSceneSpawnableActorBinding::GetObjectTemplate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 126 · function

```
UObject * UMovieSceneSpawnableActorBinding::GetObjectTemplate()
```

Возвращает результат ActorTemplate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает ActorTemplate.Get()
```

<a id="sym-1479472"></a>

## UMovieSceneSpawnableActorBinding::SetObjectTemplate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 129 · prototype

```
void UMovieSceneSpawnableActorBinding::SetObjectTemplate(UObject * InObjectTemplate)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477158)

Комментарий исходника

```
MovieSceneSpawnableBindingBase overrides
```

<a id="sym-1479473"></a>

## UMovieSceneSpawnableActorBinding::CopyObjectTemplate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 130 · prototype

```
void UMovieSceneSpawnableActorBinding::CopyObjectTemplate(UObject * InSourceObject,UMovieSceneSequence & MovieSceneSequence)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477159)

<a id="sym-1479474"></a>

## UMovieSceneSpawnableActorBinding::SupportsBindingCreationFromObject

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 133 · prototype

```
bool UMovieSceneSpawnableActorBinding::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477160)

Комментарий исходника

```
MovieSceneCustomBinding overrides
```

<a id="sym-1479475"></a>

## UMovieSceneSpawnableActorBinding::CreateNewCustomBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 134 · prototype

```
UMovieSceneCustomBinding * UMovieSceneSpawnableActorBinding::CreateNewCustomBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477161)

<a id="sym-1479476"></a>

## UMovieSceneSpawnableActorBinding::SupportsConversionFromBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 137 · prototype

```
bool UMovieSceneSpawnableActorBinding::SupportsConversionFromBinding(const FMovieSceneBindingReference & BindingReference,const UObject * SourceObject) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477163)

<a id="sym-1479477"></a>

## UMovieSceneSpawnableActorBinding::CreateCustomBindingFromBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 138 · prototype

```
UMovieSceneCustomBinding * UMovieSceneSpawnableActorBinding::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477164)

<a id="sym-1479478"></a>

## UMovieSceneSpawnableActorBinding::GetBindingTypePrettyName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 139 · prototype

```
FText UMovieSceneSpawnableActorBinding::GetBindingTypePrettyName() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477165)

<a id="sym-1479479"></a>

## UMovieSceneSpawnableActorBinding::PostDuplicate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 144 · prototype

```
void UMovieSceneSpawnableActorBinding::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477166)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1479480"></a>

## UMovieSceneSpawnableActorBinding::GetWorldContext

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 147 · prototype

```
UWorld * UMovieSceneSpawnableActorBinding::GetWorldContext(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477151)

Комментарий исходника

```
MovieSceneSpawnableBindingBase overrides
```

<a id="sym-1479481"></a>

## UMovieSceneSpawnableActorBinding::GetActorClass

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 150 · prototype

```
TSubclassOf<AActor> UMovieSceneSpawnableActorBinding::GetActorClass() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477154)

Комментарий исходника

```
MovieSceneSpawnableActorBindingBase overrides
```

<a id="sym-1479482"></a>

## UMovieSceneSpawnableActorBinding::GetActorTemplate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableActorBinding.h, строка 151 · function

```
AActor * UMovieSceneSpawnableActorBinding::GetActorTemplate() const
```

AST · строки 151–151

```
151 Возвращает ActorTemplate
```

<a id="sym-1479483"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::GetBoundObjectClass

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 24 · function

```
UClass * UMovieSceneSpawnableDirectorBlueprintBinding::GetBoundObjectClass() const
```

Возвращает результат UObject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает UObject::StaticClass()
```

<a id="sym-1479484"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::SpawnObjectInternal

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 35 · prototype

```
UObject * UMovieSceneSpawnableDirectorBlueprintBinding::SpawnObjectInternal(UWorld * WorldContext,FName SpawnName,const FGuid & BindingId,int32 BindingIndex,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477167)

Комментарий исходника

```
Overridden to handle spawning
```

<a id="sym-1479485"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::DestroySpawnedObjectInternal

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 38 · prototype

```
void UMovieSceneSpawnableDirectorBlueprintBinding::DestroySpawnedObjectInternal(UObject * Object)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477168)

Комментарий исходника

```
Overridden to handle destruction
```

<a id="sym-1479486"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::GetSpawnName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 40 · prototype

```
FName UMovieSceneSpawnableDirectorBlueprintBinding::GetSpawnName(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477170)

<a id="sym-1479487"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::SupportsBindingCreationFromObject

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 43 · prototype

```
bool UMovieSceneSpawnableDirectorBlueprintBinding::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477171)

Комментарий исходника

```
MovieSceneCustomBinding overrides
```

<a id="sym-1479488"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::CreateNewCustomBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 44 · prototype

```
UMovieSceneCustomBinding * UMovieSceneSpawnableDirectorBlueprintBinding::CreateNewCustomBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477172)

<a id="sym-1479489"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::SupportsConversionFromBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 47 · prototype

```
bool UMovieSceneSpawnableDirectorBlueprintBinding::SupportsConversionFromBinding(const FMovieSceneBindingReference & BindingReference,const UObject * SourceObject) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477173)

<a id="sym-1479490"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::CreateCustomBindingFromBinding

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 48 · prototype

```
UMovieSceneCustomBinding * UMovieSceneSpawnableDirectorBlueprintBinding::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477174)

<a id="sym-1479491"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::GetBindingTypePrettyName

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 49 · prototype

```
FText UMovieSceneSpawnableDirectorBlueprintBinding::GetBindingTypePrettyName() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477175)

<a id="sym-1479492"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::GetBindingTrackIconTooltip

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 50 · prototype

```
FText UMovieSceneSpawnableDirectorBlueprintBinding::GetBindingTrackIconTooltip() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477176)

<a id="sym-1479493"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::PostDuplicate

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 54 · prototype

```
void UMovieSceneSpawnableDirectorBlueprintBinding::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477177)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1479494"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::GetWorldContext

Source/Runtime/MovieSceneTracks/Public/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.h, строка 58 · prototype

```
UWorld * UMovieSceneSpawnableDirectorBlueprintBinding::GetWorldContext(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477169)

Комментарий исходника

```
MovieSceneSpawnableBindingBase overrides
```

<a id="sym-1479495"></a>

## FMovieSceneActorReferenceKey::FMovieSceneActorReferenceKey

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 21 · function

```
FMovieSceneActorReferenceKey::FMovieSceneActorReferenceKey()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1479496"></a>

## FMovieSceneActorReferenceKey::FMovieSceneActorReferenceKey

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 24 · function

```
FMovieSceneActorReferenceKey::FMovieSceneActorReferenceKey(const FMovieSceneObjectBindingID & InBindingID)
```

AST · строки 24–26

```
25 Инициализирует — : Object(InBindingID)
26 Пустое тело функции.
```

<a id="sym-1479497"></a>

## operator ==

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 28 · function

```
bool operator ==(const FMovieSceneActorReferenceKey & A,const FMovieSceneActorReferenceKey & B)
```

AST · строки 28–31

```
30 Возвращает A.Object == B.Object && A.ComponentName == B.ComponentName && A.SocketName == B.SocketName
```

<a id="sym-1479498"></a>

## operator !=

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 33 · function

```
bool operator !=(const FMovieSceneActorReferenceKey & A,const FMovieSceneActorReferenceKey & B)
```

AST · строки 33–36

```
35 Возвращает A.Object != B.Object || A.ComponentName != B.ComponentName || A.SocketName != B.SocketName
```

<a id="sym-1479499"></a>

## FMovieSceneActorReferenceChannel::FMovieSceneActorReferenceChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 58 · function

```
FMovieSceneActorReferenceChannel::FMovieSceneActorReferenceChannel()
```

AST · строки 58–60

```
59 Инициализирует — : DefaultValue()
60 Пустое тело функции.
```

<a id="sym-1479500"></a>

## FMovieSceneActorReferenceChannel::GetData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 67 · function

```
TMovieSceneChannelData<FMovieSceneActorReferenceKey> FMovieSceneActorReferenceChannel::GetData()
```

AST · строки 67–70

```
69 Возвращает TMovieSceneChannelData<FMovieSceneActorReferenceKey>(&KeyTimes, &KeyValues, this, &KeyHandles)
```

<a id="sym-1479501"></a>

## FMovieSceneActorReferenceChannel::GetData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 77 · function

```
TMovieSceneChannelData<const FMovieSceneActorReferenceKey> FMovieSceneActorReferenceChannel::GetData() const
```

AST · строки 77–80

```
79 Возвращает TMovieSceneChannelData<const FMovieSceneActorReferenceKey>(&KeyTimes, &KeyValues)
```

<a id="sym-1479502"></a>

## FMovieSceneActorReferenceChannel::Evaluate

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 89 · prototype

```
bool FMovieSceneActorReferenceChannel::Evaluate(FFrameTime InTime,FMovieSceneActorReferenceKey & OutValue) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477178)

Комментарий исходника

```
Evaluate this channel

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-1479503"></a>

## FMovieSceneActorReferenceChannel::GetKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 94 · prototype

```
void FMovieSceneActorReferenceChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477179)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1479504"></a>

## FMovieSceneActorReferenceChannel::GetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 95 · prototype

```
void FMovieSceneActorReferenceChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477180)

<a id="sym-1479505"></a>

## FMovieSceneActorReferenceChannel::SetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 96 · prototype

```
void FMovieSceneActorReferenceChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477181)

<a id="sym-1479506"></a>

## FMovieSceneActorReferenceChannel::DuplicateKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 97 · prototype

```
void FMovieSceneActorReferenceChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477182)

<a id="sym-1479507"></a>

## FMovieSceneActorReferenceChannel::DeleteKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 98 · prototype

```
void FMovieSceneActorReferenceChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477183)

<a id="sym-1479508"></a>

## FMovieSceneActorReferenceChannel::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 99 · prototype

```
void FMovieSceneActorReferenceChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477184)

<a id="sym-1479509"></a>

## FMovieSceneActorReferenceChannel::RemapTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 100 · prototype

```
void FMovieSceneActorReferenceChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477187)

<a id="sym-1479510"></a>

## FMovieSceneActorReferenceChannel::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 101 · prototype

```
TRange<FFrameNumber> FMovieSceneActorReferenceChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477188)

<a id="sym-1479511"></a>

## FMovieSceneActorReferenceChannel::GetNumKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 102 · prototype

```
int32 FMovieSceneActorReferenceChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477189)

<a id="sym-1479512"></a>

## FMovieSceneActorReferenceChannel::Reset

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 103 · prototype

```
void FMovieSceneActorReferenceChannel::Reset()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477190)

<a id="sym-1479513"></a>

## FMovieSceneActorReferenceChannel::Offset

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 104 · prototype

```
void FMovieSceneActorReferenceChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477191)

<a id="sym-1479514"></a>

## FMovieSceneActorReferenceChannel::ClearDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 105 · prototype

```
void FMovieSceneActorReferenceChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477192)

<a id="sym-1479515"></a>

## FMovieSceneActorReferenceChannel::GetHandle

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 106 · prototype

```
FKeyHandle FMovieSceneActorReferenceChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477185)

<a id="sym-1479516"></a>

## FMovieSceneActorReferenceChannel::GetIndex

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 107 · prototype

```
int32 FMovieSceneActorReferenceChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477186)

<a id="sym-1479517"></a>

## FMovieSceneActorReferenceChannel::SetDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 116 · function

```
void FMovieSceneActorReferenceChannel::SetDefault(FMovieSceneActorReferenceKey InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1479518"></a>

## FMovieSceneActorReferenceChannel::GetDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 126 · function

```
const FMovieSceneActorReferenceKey & FMovieSceneActorReferenceChannel::GetDefault() const
```

Границы Ctags · строки 126–129

```
128 Возвращает DefaultValue
```

<a id="sym-1479519"></a>

## FMovieSceneActorReferenceChannel::UpgradeLegacyTime

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 134 · function

```
void FMovieSceneActorReferenceChannel::UpgradeLegacyTime(UObject * Context,double Time,FMovieSceneActorReferenceKey Value)
```

AST · строки 134–143

```
136 Объявляет — FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
137 Объявляет — FFrameNumber KeyTime = UpgradeLegacyMovieSceneTime(nullptr, LegacyFrameRate, Time);
139 Вызывает check(KeyTimes.Num() == 0 || KeyTime >= KeyTimes.Last())
141 Вызывает KeyTimes.Add(KeyTime)
142 Вызывает KeyValues.Add(Value)
```

<a id="sym-1479520"></a>

## EvaluateChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 167 · function

```
bool EvaluateChannel(const FMovieSceneActorReferenceChannel * InChannel,FFrameTime InTime,FMovieSceneActorReferenceKey & OutValue)
```

Возвращает результат InChannel->Evaluate с аргументами InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает InChannel->Evaluate(InTime, OutValue)
```

<a id="sym-1479521"></a>

## GetChannelDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneActorReferenceChannel.h, строка 172 · function

```
bool GetChannelDefault(const FMovieSceneActorReferenceChannel * Channel,FMovieSceneActorReferenceKey & OutDefaultValue)
```

AST · строки 172–176

```
174 Записывает в OutDefaultValue значение Channel->GetDefault()
175 Возвращает true
```

<a id="sym-1479522"></a>

## FMovieSceneCameraShakeSourceTrigger::FMovieSceneCameraShakeSourceTrigger

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 32 · function

```
FMovieSceneCameraShakeSourceTrigger::FMovieSceneCameraShakeSourceTrigger()
```

AST · строки 32–37

```
33 Инициализирует — : ShakeClass(nullptr) , PlayScale(1.f) , PlaySpace(ECameraShakePlaySpace::CameraLocal) , UserDefinedPlaySpace(ForceInitToZero)
37 Пустое тело функции.
```

<a id="sym-1479523"></a>

## FMovieSceneCameraShakeSourceTrigger::FMovieSceneCameraShakeSourceTrigger

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 39 · function

```
FMovieSceneCameraShakeSourceTrigger::FMovieSceneCameraShakeSourceTrigger(TSubclassOf<UCameraShakeBase> InShakeClass)
```

AST · строки 39–44

```
40 Инициализирует — : ShakeClass(InShakeClass) , PlayScale(1.f) , PlaySpace(ECameraShakePlaySpace::CameraLocal) , UserDefinedPlaySpace(ForceInitToZero)
44 Пустое тело функции.
```

<a id="sym-1479524"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::GetData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 68 · function

```
TMovieSceneChannelData<FMovieSceneCameraShakeSourceTrigger> FMovieSceneCameraShakeSourceTriggerChannel::GetData()
```

AST · строки 68–71

```
70 Возвращает TMovieSceneChannelData<FMovieSceneCameraShakeSourceTrigger>(&KeyTimes, &KeyValues, this, &KeyHandles)
```

<a id="sym-1479525"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::GetData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 73 · function

```
TMovieSceneChannelData<const FMovieSceneCameraShakeSourceTrigger> FMovieSceneCameraShakeSourceTriggerChannel::GetData() const
```

AST · строки 73–76

```
75 Возвращает TMovieSceneChannelData<const FMovieSceneCameraShakeSourceTrigger>(&KeyTimes, &KeyValues)
```

<a id="sym-1479526"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::GetKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 80 · prototype

```
void FMovieSceneCameraShakeSourceTriggerChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477193)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1479527"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::GetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 81 · prototype

```
void FMovieSceneCameraShakeSourceTriggerChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477194)

<a id="sym-1479528"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::SetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 82 · prototype

```
void FMovieSceneCameraShakeSourceTriggerChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477195)

<a id="sym-1479529"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::DuplicateKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 83 · prototype

```
void FMovieSceneCameraShakeSourceTriggerChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477196)

<a id="sym-1479530"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::DeleteKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 84 · prototype

```
void FMovieSceneCameraShakeSourceTriggerChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477197)

<a id="sym-1479531"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 85 · prototype

```
void FMovieSceneCameraShakeSourceTriggerChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477198)

<a id="sym-1479532"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::RemapTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 86 · prototype

```
void FMovieSceneCameraShakeSourceTriggerChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477199)

<a id="sym-1479533"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 87 · prototype

```
TRange<FFrameNumber> FMovieSceneCameraShakeSourceTriggerChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477200)

<a id="sym-1479534"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::GetNumKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 88 · prototype

```
int32 FMovieSceneCameraShakeSourceTriggerChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477201)

<a id="sym-1479535"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::Reset

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 89 · prototype

```
void FMovieSceneCameraShakeSourceTriggerChannel::Reset()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477202)

<a id="sym-1479536"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::Offset

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 90 · prototype

```
void FMovieSceneCameraShakeSourceTriggerChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477203)

<a id="sym-1479537"></a>

## EvaluateChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneCameraShakeSourceTriggerChannel.h, строка 112 · function

```
bool EvaluateChannel(const FMovieSceneCameraShakeSourceTriggerChannel * InChannel,FFrameTime InTime,FMovieSceneCameraShakeSourceTrigger & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–115

```
114 Возвращает false
```

<a id="sym-1479538"></a>

## FMovieSceneDoublePerlinNoiseChannel::FMovieSceneDoublePerlinNoiseChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannel.h, строка 17 · prototype

```
FMovieSceneDoublePerlinNoiseChannel::FMovieSceneDoublePerlinNoiseChannel()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477204)

<a id="sym-1479539"></a>

## FMovieSceneDoublePerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannel.h, строка 25 · prototype

```
double FMovieSceneDoublePerlinNoiseChannel::Evaluate(double InSeconds) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477205)

Комментарий исходника

```
Evaluate this channel at the given time

@param InSeconds		The time, in seconds, to evaluate at
@return				The evaluated noise value
```

<a id="sym-1479540"></a>

## FMovieSceneDoublePerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannel.h, строка 35 · prototype

```
bool FMovieSceneDoublePerlinNoiseChannel::Evaluate(const UMovieSceneSection * InSection,FFrameTime InTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477206)

Комментарий исходника

```
Evaluate this channel at the given time

@param InSection		The section that contains this channel, used to lookup the sequence's tick resolution
@param InTime		The time, in ticks, to evaluate at
@param OutValue		The evaluated noise value
@return				Whether the noise was successfully evaluated
```

<a id="sym-1479541"></a>

## FMovieSceneDoublePerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannel.h, строка 49 · prototype

```
double FMovieSceneDoublePerlinNoiseChannel::Evaluate(const FPerlinNoiseParams & InParams,double InSeconds)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477207)

Комментарий исходника

```
Evaluate perlin noise

@params InParams			Perlin noise parameters
@params InInitialOffset	The initial offset for the noise
@params InSeconds		The time at which to evaluate the noise
@return					The evaluated noise value
```

<a id="sym-1479542"></a>

## EvaluateChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannel.h, строка 63 · function

```
bool EvaluateChannel(const UMovieSceneSection * InSection,const FMovieSceneDoublePerlinNoiseChannel * InChannel,FFrameTime InTime,double & OutValue)
```

Возвращает результат InChannel->Evaluate с аргументами InSection, InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает InChannel->Evaluate(InSection, InTime, OutValue)
```

<a id="sym-1479543"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::InitializeOverride

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannelContainer.h, строка 21 · prototype

```
void UMovieSceneDoublePerlinNoiseChannelContainer::InitializeOverride(FMovieSceneChannel * InChannel)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477208)

<a id="sym-1479544"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::SupportsOverride

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannelContainer.h, строка 22 · prototype

```
bool UMovieSceneDoublePerlinNoiseChannelContainer::SupportsOverride(FName DefaultChannelTypeName) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477209)

<a id="sym-1479545"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannelContainer.h, строка 23 · prototype

```
void UMovieSceneDoublePerlinNoiseChannelContainer::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & OverrideParams,const UE::MovieScene::FEntityImportParams & ImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477210)

<a id="sym-1479546"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::GetChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannelContainer.h, строка 27 · function

```
const FMovieSceneChannel * UMovieSceneDoublePerlinNoiseChannelContainer::GetChannel() const
```

Применяет унарный оператор & к PerlinNoiseChannel и возвращает результат.

AST · строки 27–27

```
27 Возвращает &PerlinNoiseChannel
```

<a id="sym-1479547"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::GetChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannelContainer.h, строка 28 · function

```
FMovieSceneChannel * UMovieSceneDoublePerlinNoiseChannelContainer::GetChannel()
```

Применяет унарный оператор & к PerlinNoiseChannel и возвращает результат.

AST · строки 28–28

```
28 Возвращает &PerlinNoiseChannel
```

<a id="sym-1479548"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::AddChannelProxy

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannelContainer.h, строка 31 · prototype

```
FMovieSceneChannelHandle UMovieSceneDoublePerlinNoiseChannelContainer::AddChannelProxy(FName ChannelName,FMovieSceneChannelProxyData & ProxyData,const FMovieSceneChannelMetaData & MetaData)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477211)

<a id="sym-1479549"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::AddChannelProxy

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneDoublePerlinNoiseChannelContainer.h, строка 33 · prototype

```
void UMovieSceneDoublePerlinNoiseChannelContainer::AddChannelProxy(FName ChannelName,FMovieSceneChannelProxyData & ProxyData)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477212)

<a id="sym-1479550"></a>

## FMovieSceneEventPtrs::FMovieSceneEventPtrs

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEvent.h, строка 51 · function

```
FMovieSceneEventPtrs::FMovieSceneEventPtrs()
```

AST · строки 51–54

```
52 Инициализирует — : Function(nullptr) , BoundObjectProperty(nullptr)
54 Пустое тело функции.
```

<a id="sym-1479551"></a>

## FMovieSceneEvent::GetBoundObjectPropertyClass

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEvent.h, строка 78 · prototype

```
UClass * FMovieSceneEvent::GetBoundObjectPropertyClass() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477213)

Комментарий исходника

```
Return the class of the bound object property
```

<a id="sym-1479552"></a>

## FMovieSceneEventChannel::GetData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 36 · function

```
TMovieSceneChannelData<FMovieSceneEvent> FMovieSceneEventChannel::GetData()
```

AST · строки 36–39

```
38 Возвращает TMovieSceneChannelData<FMovieSceneEvent>(&KeyTimes, &KeyValues, this, &KeyHandles)
```

<a id="sym-1479553"></a>

## FMovieSceneEventChannel::GetData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 46 · function

```
TMovieSceneChannelData<const FMovieSceneEvent> FMovieSceneEventChannel::GetData() const
```

AST · строки 46–49

```
48 Возвращает TMovieSceneChannelData<const FMovieSceneEvent>(&KeyTimes, &KeyValues)
```

<a id="sym-1479554"></a>

## FMovieSceneEventChannel::GetKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 54 · prototype

```
void FMovieSceneEventChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477214)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1479555"></a>

## FMovieSceneEventChannel::GetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 55 · prototype

```
void FMovieSceneEventChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477215)

<a id="sym-1479556"></a>

## FMovieSceneEventChannel::SetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 56 · prototype

```
void FMovieSceneEventChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477216)

<a id="sym-1479557"></a>

## FMovieSceneEventChannel::DuplicateKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 57 · prototype

```
void FMovieSceneEventChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477217)

<a id="sym-1479558"></a>

## FMovieSceneEventChannel::DeleteKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 58 · prototype

```
void FMovieSceneEventChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477218)

<a id="sym-1479559"></a>

## FMovieSceneEventChannel::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 59 · prototype

```
void FMovieSceneEventChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477219)

<a id="sym-1479560"></a>

## FMovieSceneEventChannel::RemapTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 60 · prototype

```
void FMovieSceneEventChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477220)

<a id="sym-1479561"></a>

## FMovieSceneEventChannel::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 61 · prototype

```
TRange<FFrameNumber> FMovieSceneEventChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477221)

<a id="sym-1479562"></a>

## FMovieSceneEventChannel::GetNumKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 62 · prototype

```
int32 FMovieSceneEventChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477222)

<a id="sym-1479563"></a>

## FMovieSceneEventChannel::Reset

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 63 · prototype

```
void FMovieSceneEventChannel::Reset()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477223)

<a id="sym-1479564"></a>

## FMovieSceneEventChannel::Offset

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 64 · prototype

```
void FMovieSceneEventChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477224)

<a id="sym-1479565"></a>

## FMovieSceneEventChannel::GetHandle

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 65 · prototype

```
FKeyHandle FMovieSceneEventChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477225)

<a id="sym-1479566"></a>

## FMovieSceneEventChannel::GetIndex

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 66 · prototype

```
int32 FMovieSceneEventChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477226)

<a id="sym-1479567"></a>

## EvaluateChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneEventChannel.h, строка 88 · function

```
bool EvaluateChannel(const FMovieSceneEventChannel * InChannel,FFrameTime InTime,FMovieSceneEvent & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-1479568"></a>

## FMovieSceneFloatPerlinNoiseChannel::FMovieSceneFloatPerlinNoiseChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannel.h, строка 17 · prototype

```
FMovieSceneFloatPerlinNoiseChannel::FMovieSceneFloatPerlinNoiseChannel()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477227)

<a id="sym-1479569"></a>

## FMovieSceneFloatPerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannel.h, строка 25 · prototype

```
float FMovieSceneFloatPerlinNoiseChannel::Evaluate(double InSeconds) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477228)

Комментарий исходника

```
Evaluate this channel at the given time

@param InSeconds		The time, in seconds, to evaluate at
@return				The evaluated noise value
```

<a id="sym-1479570"></a>

## FMovieSceneFloatPerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannel.h, строка 35 · prototype

```
bool FMovieSceneFloatPerlinNoiseChannel::Evaluate(const UMovieSceneSection * InSection,FFrameTime InTime,float & OutValue) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477229)

Комментарий исходника

```
Evaluate this channel at the given time

@param InSection		The section that contains this channel, used to lookup the sequence's tick resolution
@param InTime		The time, in ticks, to evaluate at
@param OutValue		The evaluated noise value
@return				Whether the noise was successfully evaluated
```

<a id="sym-1479571"></a>

## FMovieSceneFloatPerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannel.h, строка 49 · prototype

```
float FMovieSceneFloatPerlinNoiseChannel::Evaluate(const FPerlinNoiseParams & InParams,double InSeconds)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477230)

Комментарий исходника

```
Evaluate perlin noise

@params InParams			Perlin noise parameters
@params InInitialOffset	The initial offset for the noise
@params InSeconds		The time at which to evaluate the noise
@return					The evaluated noise value
```

<a id="sym-1479572"></a>

## EvaluateChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannel.h, строка 63 · function

```
bool EvaluateChannel(const UMovieSceneSection * InSection,const FMovieSceneFloatPerlinNoiseChannel * InChannel,FFrameTime InTime,float & OutValue)
```

Возвращает результат InChannel->Evaluate с аргументами InSection, InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает InChannel->Evaluate(InSection, InTime, OutValue)
```

<a id="sym-1479573"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::InitializeOverride

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannelContainer.h, строка 22 · prototype

```
void UMovieSceneFloatPerlinNoiseChannelContainer::InitializeOverride(FMovieSceneChannel * InChannel)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477231)

<a id="sym-1479574"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::SupportsOverride

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannelContainer.h, строка 23 · prototype

```
bool UMovieSceneFloatPerlinNoiseChannelContainer::SupportsOverride(FName DefaultChannelTypeName) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477232)

<a id="sym-1479575"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannelContainer.h, строка 24 · prototype

```
void UMovieSceneFloatPerlinNoiseChannelContainer::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & OverrideParams,const UE::MovieScene::FEntityImportParams & ImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477233)

<a id="sym-1479576"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::GetChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannelContainer.h, строка 28 · function

```
const FMovieSceneChannel * UMovieSceneFloatPerlinNoiseChannelContainer::GetChannel() const
```

Применяет унарный оператор & к PerlinNoiseChannel и возвращает результат.

AST · строки 28–28

```
28 Возвращает &PerlinNoiseChannel
```

<a id="sym-1479577"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::GetChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannelContainer.h, строка 29 · function

```
FMovieSceneChannel * UMovieSceneFloatPerlinNoiseChannelContainer::GetChannel()
```

Применяет унарный оператор & к PerlinNoiseChannel и возвращает результат.

AST · строки 29–29

```
29 Возвращает &PerlinNoiseChannel
```

<a id="sym-1479578"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::AddChannelProxy

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannelContainer.h, строка 32 · prototype

```
FMovieSceneChannelHandle UMovieSceneFloatPerlinNoiseChannelContainer::AddChannelProxy(FName ChannelName,FMovieSceneChannelProxyData & ProxyData,const FMovieSceneChannelMetaData & MetaData)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477234)

<a id="sym-1479579"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::AddChannelProxy

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneFloatPerlinNoiseChannelContainer.h, строка 34 · prototype

```
void UMovieSceneFloatPerlinNoiseChannelContainer::AddChannelProxy(FName ChannelName,FMovieSceneChannelProxyData & ProxyData)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477235)

<a id="sym-1479580"></a>

## FMovieSceneStringChannel::FMovieSceneStringChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 36 · function

```
FMovieSceneStringChannel::FMovieSceneStringChannel()
```

AST · строки 36–38

```
37 Инициализирует — : DefaultValue(), bHasDefaultValue(false)
38 Пустое тело функции.
```

<a id="sym-1479581"></a>

## FMovieSceneStringChannel::SerializeFromMismatchedTag

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 43 · prototype

```
bool FMovieSceneStringChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477237)

Комментарий исходника

```
Serialize this type from another
```

<a id="sym-1479582"></a>

## FMovieSceneStringChannel::GetData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 50 · function

```
TMovieSceneChannelData<FString> FMovieSceneStringChannel::GetData()
```

AST · строки 50–53

```
52 Возвращает TMovieSceneChannelData<FString>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-1479583"></a>

## FMovieSceneStringChannel::GetData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 60 · function

```
TMovieSceneChannelData<const FString> FMovieSceneStringChannel::GetData() const
```

AST · строки 60–63

```
62 Возвращает TMovieSceneChannelData<const FString>(&Times, &Values)
```

<a id="sym-1479584"></a>

## FMovieSceneStringChannel::GetTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 68 · function

```
TArrayView<const FFrameNumber> FMovieSceneStringChannel::GetTimes() const
```

AST · строки 68–71

```
70 Возвращает Times
```

<a id="sym-1479585"></a>

## FMovieSceneStringChannel::HasAnyData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 76 · function

```
bool FMovieSceneStringChannel::HasAnyData() const
```

AST · строки 76–79

```
78 Возвращает Times.Num() != 0 || bHasDefaultValue == true
```

<a id="sym-1479586"></a>

## FMovieSceneStringChannel::Evaluate

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 87 · prototype

```
const FString * FMovieSceneStringChannel::Evaluate(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477236)

Комментарий исходника

```
Evaluate this channel

@param InTime     The time to evaluate at
@return A pointer to the string, or nullptr
```

<a id="sym-1479587"></a>

## FMovieSceneStringChannel::AddKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 94 · function

```
void FMovieSceneStringChannel::AddKeys(const TArray<FFrameNumber> & InTimes,const TArray<FString> & InValues)
```

AST · строки 94–99

```
96 Вызывает check(InTimes.Num() == InValues.Num())
97 Вызывает Times.Append(InTimes)
98 Вызывает Values.Append(InValues)
```

<a id="sym-1479588"></a>

## FMovieSceneStringChannel::GetKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 104 · prototype

```
void FMovieSceneStringChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477238)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1479589"></a>

## FMovieSceneStringChannel::GetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 105 · prototype

```
void FMovieSceneStringChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477239)

<a id="sym-1479590"></a>

## FMovieSceneStringChannel::SetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 106 · prototype

```
void FMovieSceneStringChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477240)

<a id="sym-1479591"></a>

## FMovieSceneStringChannel::DuplicateKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 107 · prototype

```
void FMovieSceneStringChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477241)

<a id="sym-1479592"></a>

## FMovieSceneStringChannel::DeleteKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 108 · prototype

```
void FMovieSceneStringChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477242)

<a id="sym-1479593"></a>

## FMovieSceneStringChannel::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 109 · prototype

```
void FMovieSceneStringChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477243)

<a id="sym-1479594"></a>

## FMovieSceneStringChannel::RemapTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 110 · prototype

```
void FMovieSceneStringChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477246)

<a id="sym-1479595"></a>

## FMovieSceneStringChannel::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 111 · prototype

```
TRange<FFrameNumber> FMovieSceneStringChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477247)

<a id="sym-1479596"></a>

## FMovieSceneStringChannel::GetNumKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 112 · prototype

```
int32 FMovieSceneStringChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477248)

<a id="sym-1479597"></a>

## FMovieSceneStringChannel::Reset

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 113 · prototype

```
void FMovieSceneStringChannel::Reset()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477249)

<a id="sym-1479598"></a>

## FMovieSceneStringChannel::Offset

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 114 · prototype

```
void FMovieSceneStringChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477251)

<a id="sym-1479599"></a>

## FMovieSceneStringChannel::Optimize

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 115 · prototype

```
void FMovieSceneStringChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477250)

<a id="sym-1479600"></a>

## FMovieSceneStringChannel::ClearDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 116 · prototype

```
void FMovieSceneStringChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477252)

<a id="sym-1479601"></a>

## FMovieSceneStringChannel::GetHandle

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 117 · prototype

```
FKeyHandle FMovieSceneStringChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477244)

<a id="sym-1479602"></a>

## FMovieSceneStringChannel::GetIndex

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 118 · prototype

```
int32 FMovieSceneStringChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477245)

<a id="sym-1479603"></a>

## FMovieSceneStringChannel::SetDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 127 · function

```
void FMovieSceneStringChannel::SetDefault(FString InDefaultValue)
```

AST · строки 127–131

```
129 Записывает в bHasDefaultValue значение true
130 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1479604"></a>

## FMovieSceneStringChannel::GetDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 138 · function

```
TOptional<FString> FMovieSceneStringChannel::GetDefault() const
```

AST · строки 138–141

```
140 Возвращает bHasDefaultValue ? TOptional<FString>(DefaultValue) : TOptional<FString>()
```

<a id="sym-1479605"></a>

## FMovieSceneStringChannel::RemoveDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 146 · function

```
void FMovieSceneStringChannel::RemoveDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в bHasDefaultValue значение false
```

<a id="sym-1479606"></a>

## EvaluateChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 191 · function

```
bool EvaluateChannel(const FMovieSceneStringChannel * InChannel,FFrameTime InTime,FString & OutValue)
```

AST · строки 191–199

```
193 Если (const FString* Result = InChannel->Evaluate(InTime))
195   Записывает в OutValue значение *Result
196   Возвращает true
198 Возвращает false
```

<a id="sym-1479607"></a>

## ValueExistsAtTime

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneStringChannel.h, строка 201 · function

```
bool ValueExistsAtTime(const FMovieSceneStringChannel * Channel,FFrameNumber InFrameNumber,const FString & Value)
```

AST · строки 201–207

```
203 Объявляет — const FFrameTime FrameTime(InFrameNumber);
205 Объявляет — const FString* ExistingValue = Channel->Evaluate(FrameTime);
206 Возвращает ExistingValue && Value == *ExistingValue
```

<a id="sym-1479608"></a>

## FMovieSceneTextChannel::SetPackage

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 27 · prototype

```
void FMovieSceneTextChannel::SetPackage(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477253)

<a id="sym-1479609"></a>

## FMovieSceneTextChannel::GetPackage

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 29 · prototype

```
UPackage * FMovieSceneTextChannel::GetPackage() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477254)

<a id="sym-1479610"></a>

## FMovieSceneTextChannel::GetData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 36 · function

```
TMovieSceneChannelData<FText> FMovieSceneTextChannel::GetData()
```

AST · строки 36–39

```
38 Возвращает TMovieSceneChannelData<FText>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-1479611"></a>

## FMovieSceneTextChannel::GetData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 45 · function

```
TMovieSceneChannelData<const FText> FMovieSceneTextChannel::GetData() const
```

AST · строки 45–48

```
47 Возвращает TMovieSceneChannelData<const FText>(&Times, &Values)
```

<a id="sym-1479612"></a>

## FMovieSceneTextChannel::GetTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 50 · function

```
TConstArrayView<FFrameNumber> FMovieSceneTextChannel::GetTimes() const
```

AST · строки 50–53

```
52 Возвращает Times
```

<a id="sym-1479613"></a>

## FMovieSceneTextChannel::HasAnyData

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 56 · function

```
bool FMovieSceneTextChannel::HasAnyData() const
```

AST · строки 56–59

```
58 Возвращает Times.Num() != 0 || bHasDefaultValue == true
```

<a id="sym-1479614"></a>

## FMovieSceneTextChannel::Evaluate

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 66 · prototype

```
const FText * FMovieSceneTextChannel::Evaluate(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477255)

Комментарий исходника

```
Evaluate this channel
@param InTime     The time to evaluate at
@return A pointer to the string, or nullptr
```

<a id="sym-1479615"></a>

## FMovieSceneTextChannel::AddKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 73 · function

```
void FMovieSceneTextChannel::AddKeys(const TArray<FFrameNumber> & InTimes,const TArray<FText> & InValues)
```

AST · строки 73–78

```
75 Вызывает check(InTimes.Num() == InValues.Num())
76 Вызывает Times.Append(InTimes)
77 Вызывает Values.Append(InValues)
```

<a id="sym-1479616"></a>

## FMovieSceneTextChannel::SetDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 84 · function

```
void FMovieSceneTextChannel::SetDefault(FText InDefaultValue)
```

AST · строки 84–88

```
86 Записывает в bHasDefaultValue значение true
87 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1479617"></a>

## FMovieSceneTextChannel::GetDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 94 · function

```
TOptional<FText> FMovieSceneTextChannel::GetDefault() const
```

AST · строки 94–97

```
96 Возвращает bHasDefaultValue ? TOptional<FText>(DefaultValue) : TOptional<FText>()
```

<a id="sym-1479618"></a>

## FMovieSceneTextChannel::RemoveDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 100 · function

```
void FMovieSceneTextChannel::RemoveDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в bHasDefaultValue значение false
```

<a id="sym-1479619"></a>

## FMovieSceneTextChannel::GetKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 106 · prototype

```
void FMovieSceneTextChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477256)

Комментарий исходника

```
~ Begin FMovieSceneChannel
```

<a id="sym-1479620"></a>

## FMovieSceneTextChannel::GetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 107 · prototype

```
void FMovieSceneTextChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477257)

<a id="sym-1479621"></a>

## FMovieSceneTextChannel::SetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 108 · prototype

```
void FMovieSceneTextChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477258)

<a id="sym-1479622"></a>

## FMovieSceneTextChannel::DuplicateKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 109 · prototype

```
void FMovieSceneTextChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477259)

<a id="sym-1479623"></a>

## FMovieSceneTextChannel::DeleteKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 110 · prototype

```
void FMovieSceneTextChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477260)

<a id="sym-1479624"></a>

## FMovieSceneTextChannel::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 111 · prototype

```
void FMovieSceneTextChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477261)

<a id="sym-1479625"></a>

## FMovieSceneTextChannel::RemapTimes

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 112 · prototype

```
void FMovieSceneTextChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477262)

<a id="sym-1479626"></a>

## FMovieSceneTextChannel::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 113 · prototype

```
TRange<FFrameNumber> FMovieSceneTextChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477263)

<a id="sym-1479627"></a>

## FMovieSceneTextChannel::GetNumKeys

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 114 · prototype

```
int32 FMovieSceneTextChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477264)

<a id="sym-1479628"></a>

## FMovieSceneTextChannel::Reset

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 115 · prototype

```
void FMovieSceneTextChannel::Reset()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477265)

<a id="sym-1479629"></a>

## FMovieSceneTextChannel::Offset

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 116 · prototype

```
void FMovieSceneTextChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477266)

<a id="sym-1479630"></a>

## FMovieSceneTextChannel::Optimize

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 117 · prototype

```
void FMovieSceneTextChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477267)

<a id="sym-1479631"></a>

## FMovieSceneTextChannel::ClearDefault

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 118 · prototype

```
void FMovieSceneTextChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477268)

<a id="sym-1479632"></a>

## EvaluateChannel

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 155 · function

```
bool EvaluateChannel(const FMovieSceneTextChannel * InChannel,FFrameTime InTime,FText & OutValue)
```

AST · строки 155–163

```
157 Если (const FText* Result = InChannel->Evaluate(InTime))
159   Записывает в OutValue значение *Result
160   Возвращает true
162 Возвращает false
```

<a id="sym-1479633"></a>

## ValueExistsAtTime

Source/Runtime/MovieSceneTracks/Public/Channels/MovieSceneTextChannel.h, строка 165 · function

```
bool ValueExistsAtTime(const FMovieSceneTextChannel * Channel,FFrameNumber InFrameNumber,const FText & Value)
```

AST · строки 165–172

```
167 Объявляет — const FFrameTime FrameTime(InFrameNumber);
169 Объявляет — const FText* ExistingValue = Channel->Evaluate(FrameTime);
171 Возвращает ExistingValue && Value.EqualTo(*ExistingValue)
```

<a id="sym-1479634"></a>

## FMovieSceneDirectorBlueprintConditionInvoker::EvaluateDirectorBlueprintCondition

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieSceneDirectorBlueprintCondition.h, строка 81 · prototype

```
bool FMovieSceneDirectorBlueprintConditionInvoker::EvaluateDirectorBlueprintCondition(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,const FMovieSceneDirectorBlueprintConditionData & DirectorBlueprintCondition)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477269)

<a id="sym-1479635"></a>

## FMovieSceneDirectorBlueprintConditionInvoker::InvokeDirectorBlueprintCondition

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieSceneDirectorBlueprintCondition.h, строка 84 · prototype

```
bool FMovieSceneDirectorBlueprintConditionInvoker::InvokeDirectorBlueprintCondition(UObject * DirectorInstance,const FMovieSceneDirectorBlueprintConditionData & DirectorBlueprintCondition,const FMovieSceneConditionContext & ConditionContext)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477271)

<a id="sym-1479636"></a>

## UMovieSceneDirectorBlueprintCondition::EvaluateConditionInternal

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieSceneDirectorBlueprintCondition.h, строка 108 · prototype

```
UE_API bool UMovieSceneDirectorBlueprintCondition::EvaluateConditionInternal(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477272)

Комментарий исходника

```
UMovieSceneCondition overrides
```

<a id="sym-1479637"></a>

## UMovieSceneDirectorBlueprintCondition::GetScopeInternal

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieSceneDirectorBlueprintCondition.h, строка 110 · function

```
EMovieSceneConditionScope UMovieSceneDirectorBlueprintCondition::GetScopeInternal() const
```

AST · строки 110–110

```
110 Возвращает Scope
```

<a id="sym-1479638"></a>

## UMovieSceneDirectorBlueprintCondition::GetCheckFrequencyInternal

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieSceneDirectorBlueprintCondition.h, строка 112 · function

```
EMovieSceneConditionCheckFrequency UMovieSceneDirectorBlueprintCondition::GetCheckFrequencyInternal() const
```

AST · строки 112–112

```
112 Возвращает CheckFrequency
```

<a id="sym-1479639"></a>

## UMovieScenePlatformCondition::EvaluateConditionInternal

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieScenePlatformCondition.h, строка 38 · prototype

```
UE_API bool UMovieScenePlatformCondition::EvaluateConditionInternal(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477273)

Комментарий исходника

```
UMovieSceneCondition overrides
```

<a id="sym-1479640"></a>

## UMovieScenePlatformCondition::GetScopeInternal

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieScenePlatformCondition.h, строка 40 · function

```
EMovieSceneConditionScope UMovieScenePlatformCondition::GetScopeInternal() const
```

AST · строки 40–40

```
40 Возвращает EMovieSceneConditionScope::Global
```

<a id="sym-1479641"></a>

## UMovieScenePlatformCondition::GetCheckFrequencyInternal

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieScenePlatformCondition.h, строка 42 · function

```
EMovieSceneConditionCheckFrequency UMovieScenePlatformCondition::GetCheckFrequencyInternal() const
```

AST · строки 42–42

```
42 Возвращает EMovieSceneConditionCheckFrequency::Once
```

<a id="sym-1479642"></a>

## UMovieSceneScalabilityCondition::EvaluateConditionInternal

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieSceneScalabilityCondition.h, строка 88 · prototype

```
UE_API bool UMovieSceneScalabilityCondition::EvaluateConditionInternal(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477274)

Комментарий исходника

```
UMovieSceneCondition overrides
```

<a id="sym-1479643"></a>

## UMovieSceneScalabilityCondition::GetScopeInternal

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieSceneScalabilityCondition.h, строка 90 · function

```
EMovieSceneConditionScope UMovieSceneScalabilityCondition::GetScopeInternal() const
```

AST · строки 90–90

```
90 Возвращает EMovieSceneConditionScope::Global
```

<a id="sym-1479644"></a>

## UMovieSceneScalabilityCondition::GetCheckFrequencyInternal

Source/Runtime/MovieSceneTracks/Public/Conditions/MovieSceneScalabilityCondition.h, строка 92 · function

```
EMovieSceneConditionCheckFrequency UMovieSceneScalabilityCondition::GetCheckFrequencyInternal() const
```

AST · строки 92–92

```
92 Возвращает EMovieSceneConditionCheckFrequency::Once
```

<a id="sym-1479645"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::UMovieSceneInterrogatedPropertyInstantiatorSystem

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 28 · prototype

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::UMovieSceneInterrogatedPropertyInstantiatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477275)

<a id="sym-1479646"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::RecomposeBlendChannel

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 39 · prototype

```
FValueRecompositionResult UMovieSceneInterrogatedPropertyInstantiatorSystem::RecomposeBlendChannel(const UE::MovieScene::FPropertyDefinition & PropertyDefinition,int32 ChannelCompositeIndex,const UE::MovieScene::FDecompositionQuery & InQuery,double InCurrentValue)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477278)

Комментарий исходника

```
Recompose a value from the constituent parts specified in InQuery, taking into accounts the wieghtings of the specific channel defined by ChannelCompositeIndex.

@param PropertyDefinition  The property that this float channel is bound to
@param ChannelCompositeIndex  The index of the composite that this float channel represents, if it is part of a composite value (for instance when keying/recomposing Translation.Z)
@param InQuery        The query defining the entities and object to recompose
@param InCurrentValue The value of the property to recompose
@return A result containing the recomposed value for each of the entities specified in InQuery
```

<a id="sym-1479647"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::RecomposeBlend

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 52 · function

```
UE::MovieScene::TRecompositionResult<ValueType> UMovieSceneInterrogatedPropertyInstantiatorSystem::RecomposeBlend(const UE::MovieScene::TPropertyComponents<PropertyTraits> & InComponents,const UE::MovieScene::FDecompositionQuery & InQuery,const ValueType & InCurrentValue)
```

AST · строки 52–62

```
54 Объявляет — typename PropertyTraits::StorageType WorkingValue{};
55 Вызывает ConvertOperationalProperty(InCurrentValue, WorkingValue)
57 Записывает в WorkingValue значение RecomposeBlendOperational(InComponents, InQuery, WorkingValue)
59 Объявляет — ValueType Result{};
60 Вызывает ConvertOperationalProperty(WorkingValue, Result)
61 Возвращает Result
```

<a id="sym-1479648"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::RecomposeBlendOperational

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 74 · prototype

```
UE::MovieScene::TRecompositionResult<typename PropertyTraits::StorageType> UMovieSceneInterrogatedPropertyInstantiatorSystem::RecomposeBlendOperational(const UE::MovieScene::TPropertyComponents<PropertyTraits> & InComponents,const UE::MovieScene::FDecompositionQuery & InQuery,const typename PropertyTraits::StorageType & InCurrentValue)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479660)

Комментарий исходника

```
Recompose a value from the constituent parts specified in InQuery, taking into account the weightings of each channel.
For instance, if a property comprises 3 additive values (a:1, b:2, c:3), and we recompose 'a' with an InCurrentValue of 10, the result for a would be 5.

@param InComponents   The components that define the property to decompose
@param InQuery        The query defining the entities and object to recompose
@param InCurrentValue The value of the property to recompose
@return A result matching the storage type of the components, containing recomposed values for each of the entities specified in InQuery
```

<a id="sym-1479649"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::FPropertyInfo::FPropertyInfo

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 80 · function

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::FPropertyInfo::FPropertyInfo()
```

AST · строки 80–82

```
81 Инициализирует — : BlendChannel(INVALID_BLEND_CHANNEL)
82 Пустое тело функции.
```

<a id="sym-1479650"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::InitializeOutput

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 93 · prototype

```
void UMovieSceneInterrogatedPropertyInstantiatorSystem::InitializeOutput(UE::MovieScene::FInterrogationKey Key,TArrayView<const FMovieSceneEntityID> Inputs,FPropertyInfo * Output,UE::MovieScene::FEntityOutputAggregate Aggregate)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477281)

Комментарий исходника

```
TOverlappingEntityTracker handler interface
```

<a id="sym-1479651"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::UpdateOutput

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 94 · prototype

```
void UMovieSceneInterrogatedPropertyInstantiatorSystem::UpdateOutput(UE::MovieScene::FInterrogationKey Key,TArrayView<const FMovieSceneEntityID> Inputs,FPropertyInfo * Output,UE::MovieScene::FEntityOutputAggregate Aggregate)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477282)

<a id="sym-1479652"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::DestroyOutput

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 95 · prototype

```
void UMovieSceneInterrogatedPropertyInstantiatorSystem::DestroyOutput(UE::MovieScene::FInterrogationKey Key,FPropertyInfo * Output,UE::MovieScene::FEntityOutputAggregate Aggregate)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477286)

<a id="sym-1479653"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::FindPropertyInfo

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 97 · function

```
const FPropertyInfo * UMovieSceneInterrogatedPropertyInstantiatorSystem::FindPropertyInfo(UE::MovieScene::FInterrogationKey Key) const
```

Возвращает результат PropertyTracker.FindOutput с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает PropertyTracker.FindOutput(Key)
```

<a id="sym-1479654"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::FindEntityIDs

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 102 · function

```
void UMovieSceneInterrogatedPropertyInstantiatorSystem::FindEntityIDs(UE::MovieScene::FInterrogationKey Key,TArray<FMovieSceneEntityID> & OutEntityIDs) const
```

Передаёт управление PropertyTracker.FindEntityIDs с аргументами Key, OutEntityIDs. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает PropertyTracker.FindEntityIDs(Key, OutEntityIDs)
```

<a id="sym-1479655"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 109 · prototype

```
void UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477287)

<a id="sym-1479656"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 110 · prototype

```
bool UMovieSceneInterrogatedPropertyInstantiatorSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477276)

<a id="sym-1479657"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::PropertySupportsFastPath

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 112 · prototype

```
bool UMovieSceneInterrogatedPropertyInstantiatorSystem::PropertySupportsFastPath(TArrayView<const FMovieSceneEntityID> Inputs,FPropertyInfo * Output) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477279)

<a id="sym-1479658"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::ResolveBlenderClass

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 113 · prototype

```
UClass * UMovieSceneInterrogatedPropertyInstantiatorSystem::ResolveBlenderClass(const UE::MovieScene::FPropertyDefinition & PropertyDefinition,TArrayView<const FMovieSceneEntityID> Inputs) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477280)

<a id="sym-1479659"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::FindPropertyFromSource

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 114 · prototype

```
UE::MovieScene::FPropertyRecomposerPropertyInfo UMovieSceneInterrogatedPropertyInstantiatorSystem::FindPropertyFromSource(FMovieSceneEntityID EntityID,UObject * Object) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477277)

<a id="sym-1479660"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::RecomposeBlendOperational

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.h, строка 127 · function

```
UE::MovieScene::TRecompositionResult<typename PropertyTraits::StorageType> UMovieSceneInterrogatedPropertyInstantiatorSystem::RecomposeBlendOperational(const UE::MovieScene::TPropertyComponents<PropertyTraits> & Components,const UE::MovieScene::FDecompositionQuery & InQuery,const typename PropertyTraits::StorageType & InCurrentValue)
```

AST · строки 127–130

```
129 Возвращает RecomposerImpl.RecomposeBlendOperational<PropertyTraits>(Components, InQuery, InCurrentValue)
```

<a id="sym-1479661"></a>

## UE::MovieScene::FInterrogationParams::FInterrogationParams

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 39 · function

```
UE::MovieScene::FInterrogationParams::FInterrogationParams(FFrameTime InTime)
```

AST · строки 39–41

```
40 Инициализирует — : Time(InTime)
41 Пустое тело функции.
```

<a id="sym-1479662"></a>

## UE::MovieScene::FInterrogationParams::FInterrogationParams

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 42 · function

```
UE::MovieScene::FInterrogationParams::FInterrogationParams(FFrameNumber InTime)
```

AST · строки 42–44

```
43 Инициализирует — : Time(InTime)
44 Пустое тело функции.
```

<a id="sym-1479663"></a>

## UE::MovieScene::FInterrogationChannels::FInterrogationChannels

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 76 · prototype

```
UE::MovieScene::FInterrogationChannels::FInterrogationChannels()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477298)

<a id="sym-1479664"></a>

## UE::MovieScene::FInterrogationChannels::~FInterrogationChannels

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 77 · prototype

```
UE::MovieScene::FInterrogationChannels::~FInterrogationChannels()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477299)

<a id="sym-1479665"></a>

## UE::MovieScene::FInterrogationChannels::Reset

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 79 · prototype

```
void UE::MovieScene::FInterrogationChannels::Reset()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477300)

<a id="sym-1479666"></a>

## UE::MovieScene::FInterrogationChannels::GetSparseChannelInfo

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 81 · function

```
const FSparseInterrogationChannelInfo & UE::MovieScene::FInterrogationChannels::GetSparseChannelInfo() const
```

Границы Ctags · строки 81–84

```
83 Возвращает SparseChannelInfo
```

<a id="sym-1479667"></a>

## UE::MovieScene::FInterrogationChannels::AllocateChannel

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 92 · prototype

```
FInterrogationChannel UE::MovieScene::FInterrogationChannels::AllocateChannel(FInterrogationChannel ParentChannel,const FMovieScenePropertyBinding & PropertyBinding)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477301)

Комментарий исходника

```
Allocate a new interrogation channel that can be used to uniquely identify groups of tracks that animate the same property or output.

@param ParentChannel     The channel that should be considered this channel's parent, or FInterrogationChannel::Invalid if there is none
@return A new interrogation channel
```

<a id="sym-1479668"></a>

## UE::MovieScene::FInterrogationChannels::AllocateChannel

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 98 · prototype

```
FInterrogationChannel UE::MovieScene::FInterrogationChannels::AllocateChannel(UObject * Object,const FMovieScenePropertyBinding & PropertyBinding)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477302)

Комментарий исходника

```
Allocate a new interrogation channel that relates to a specific object
```

<a id="sym-1479669"></a>

## UE::MovieScene::FInterrogationChannels::AllocateChannel

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 104 · prototype

```
FInterrogationChannel UE::MovieScene::FInterrogationChannels::AllocateChannel(UObject * Object,FInterrogationChannel ParentChannel,const FMovieScenePropertyBinding & PropertyBinding)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477303)

Комментарий исходника

```
Allocate a new interrogation channel that relates to a specific object
```

<a id="sym-1479670"></a>

## UE::MovieScene::FInterrogationChannels::AllocateUnboundChannel

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 114 · prototype

```
FInterrogationChannel UE::MovieScene::FInterrogationChannels::AllocateUnboundChannel(FInterrogationChannel ParentChannel,const FTransform & CurrentValueLocalSpace)
```

Комментарий исходника

```
Allocate a new channel for a set of transform tracks that isn't bound to any particular object (but can still exist within a hierarchy)

@param ParentChannel     The channel that should be considered this channel's parent, or FInterrogationChannel::Invalid if there is none
@param CurrentValue      A value to use if this channel has now animated data after the interrogation
@return A new interrogation channel that can be passed to ImportUnboundTrack
```

<a id="sym-1479671"></a>

## UE::MovieScene::FInterrogationChannels::ImportTransformHierarchy

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 125 · prototype

```
FInterrogationChannel UE::MovieScene::FInterrogationChannels::ImportTransformHierarchy(USceneComponent * SceneComponent)
```

Комментарий исходника

```
Import the entire transform hierarchy for the specified component, including all attached parents and tracks relating to them.

@param SceneComponent    The scene component to import. A new channel will be allocated for this if one does not already exist.
@param InPlayer          The player interface to use for looking up object binding IDs pertaining to scene components or actors
@param SequenceID        The current sequence ID for the interrogation
@return The channel that was either pre-existing or allocated for SceneComponent
```

<a id="sym-1479672"></a>

## UE::MovieScene::FInterrogationChannels::FindChannel

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 134 · prototype

```
FInterrogationChannel UE::MovieScene::FInterrogationChannels::FindChannel(UObject * Object)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477304)

Комментарий исходника

```
Find the existing interrogation channel for the specified object

@param Object    The object to find a channel for
@return The (potentially invalid) interrogation channel that the specified object is on
```

<a id="sym-1479673"></a>

## UE::MovieScene::FInterrogationChannels::ActivateChannel

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 142 · prototype

```
void UE::MovieScene::FInterrogationChannels::ActivateChannel(FInterrogationChannel InChannel)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477305)

Комментарий исходника

```
Called to activate the specified channel. Inactive channels will only ever use their object's current value.

@param InChannel The channel to activate
```

<a id="sym-1479674"></a>

## UE::MovieScene::FInterrogationChannels::DeactivateChannel

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 149 · prototype

```
void UE::MovieScene::FInterrogationChannels::DeactivateChannel(FInterrogationChannel InChannel)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477306)

Комментарий исходника

```
Called to deactivate the specified channel. Inactive channels will only ever use their object's current value.

@param InChannel The channel to deactivate
```

<a id="sym-1479675"></a>

## UE::MovieScene::FInterrogationChannels::AddInterrogation

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 158 · prototype

```
int32 UE::MovieScene::FInterrogationChannels::AddInterrogation(const FInterrogationParams & Params)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477307)

Комментарий исходника

```
Add a new time to interrogate this linker at, in the time-base of the imported tracks.

@param Params    The desired time to interrogate at
@return A unique index identifier for the specified time, or INDEX_NONE if the maximum number have been reached
```

<a id="sym-1479676"></a>

## UE::MovieScene::FInterrogationChannels::GetNumChannels

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 166 · function

```
int32 UE::MovieScene::FInterrogationChannels::GetNumChannels() const
```

Возвращает результат ActiveChannelBits.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает ActiveChannelBits.Num()
```

<a id="sym-1479677"></a>

## UE::MovieScene::FInterrogationChannels::GetInterrogations

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 175 · function

```
TArrayView<const FInterrogationParams> UE::MovieScene::FInterrogationChannels::GetInterrogations() const
```

AST · строки 175–178

```
177 Возвращает Interrogations
```

<a id="sym-1479678"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 188 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,USceneComponent * SceneComponent,TArray<FIntermediate3DTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477309)

Комментарий исходника

```
Query local space transforms

@param SceneComponent    The scene component to query
@param OutTransforms     Array to output transforms into, one per Interrogation
```

<a id="sym-1479679"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 196 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,FInterrogationChannel InChannel,TArray<FIntermediate3DTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477312)

Комментарий исходника

```
Query local space transforms

@param InChannel         The channel to query
@param OutTransforms     Array to output transforms into, one per Interrogation
```

<a id="sym-1479680"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 203 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,TSparseArray<TArray<FIntermediate3DTransform>> & OutTransformsByChannel) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477316)

Комментарий исходника

```
Query all local space transforms, even including channels that do not have any variable track data

@param OutTransformsByChannel  Sparse array to receive transforms allocated by their Channel index
```

<a id="sym-1479681"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 211 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,const TBitArray<> & ChannelsToQuery,TSparseArray<TArray<FIntermediate3DTransform>> & OutTransformsByChannel) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477320)

Комментарий исходника

```
Query a specific set of channels for their local space transforms as defined by set bits within ChannelsToQuery

@param ChannelsToQuery         Bit array containing set bits for each channel to query
@param OutTransformsByChannel  Sparse array to receive transforms allocated by their Channel index
```

<a id="sym-1479682"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 221 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,USceneComponent * SceneComponent,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477308)

Комментарий исходника

```
Query world space transforms for a component

@param SceneComponent    The scene component to query
@param OutTransforms     Array to output transforms into, one per Interrogation
```

<a id="sym-1479683"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 229 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,FInterrogationChannel InChannel,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477310)

Комментарий исходника

```
Query world space transforms for a channel

@param InChannel         The channel to query
@param OutTransforms     Array to output transforms into, one per Interrogation
```

<a id="sym-1479684"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 236 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,TSparseArray<TArray<FTransform>> & OutTransformsByChannel) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477314)

Комментарий исходника

```
Query all world space transforms, even including channels that do not have any variable track data

@param OutTransformsByChannel  Sparse array to receive transforms allocated by their Channel index
```

<a id="sym-1479685"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 244 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,const TBitArray<> & ChannelsToQuery,TSparseArray<TArray<FTransform>> & OutTransformsByChannel) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477318)

Комментарий исходника

```
Query a specific set of channels for their world space transforms as defined by set bits within ChannelsToQuery

@param ChannelsToQuery         Bit array containing set bits for each channel to query
@param OutTransformsByChannel  Sparse array to receive transforms allocated by their Channel index
```

<a id="sym-1479686"></a>

## UE::MovieScene::FInterrogationChannels::QueryTransformOrigins

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 246 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryTransformOrigins(UMovieSceneEntitySystemLinker * Linker,const FMovieSceneSequenceHierarchy * Hierarchy,TArray<FTransform> & OutTransformOrigins,TArray<FMovieSceneSequenceID> & SubsequenceHierarchy,const UObject * InstanceData) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477329)

<a id="sym-1479687"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 252 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,const TBitArray<> & ChannelsToQuery,GetOutputForChannelType && OnGetOutputForChannel) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477322)

Комментарий исходника

```
Query implementation functions
```

<a id="sym-1479688"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 255 · prototype

```
void UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,const TBitArray<> & ChannelsToQuery,GetOutputForChannelType && OnGetOutputForChannel) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477326)

<a id="sym-1479689"></a>

## UE::MovieScene::FSystemInterrogator::FSystemInterrogator

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 279 · prototype

```
UE::MovieScene::FSystemInterrogator::FSystemInterrogator()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477334)

<a id="sym-1479690"></a>

## UE::MovieScene::FSystemInterrogator::~FSystemInterrogator

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 280 · prototype

```
UE::MovieScene::FSystemInterrogator::~FSystemInterrogator()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477335)

<a id="sym-1479691"></a>

## UE::MovieScene::FSystemInterrogator::GetInterrogationCategory

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 286 · prototype

```
EEntitySystemCategory UE::MovieScene::FSystemInterrogator::GetInterrogationCategory()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477332)

Комментарий исходника

```
Gets the custom system category for interrogation-specific systems
```

<a id="sym-1479692"></a>

## UE::MovieScene::FSystemInterrogator::GetExcludedFromInterrogationCategory

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 292 · prototype

```
EEntitySystemCategory UE::MovieScene::FSystemInterrogator::GetExcludedFromInterrogationCategory()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477333)

Комментарий исходника

```
Gets the custom system category for systems who should be excluded from interrogation linkers
```

<a id="sym-1479693"></a>

## UE::MovieScene::FSystemInterrogator::AllocateChannel

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 298 · function

```
FInterrogationChannel UE::MovieScene::FSystemInterrogator::AllocateChannel(UObject * Object,const FMovieScenePropertyBinding & PropertyBinding)
```

Возвращает результат Channels.AllocateChannel с аргументами Object, PropertyBinding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает Channels.AllocateChannel(Object, PropertyBinding)
```

<a id="sym-1479694"></a>

## UE::MovieScene::FSystemInterrogator::ImportTrack

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 313 · prototype

```
void UE::MovieScene::FSystemInterrogator::ImportTrack(UMovieSceneTrack * Track,FInterrogationChannel InChannel,FMovieSceneSequenceID SequenceID=MovieSceneSequenceID::Invalid)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477339)

Комментарий исходника

```
Import a track into this linker. This will add the track to the linker's evaluation field and
cause entities to be created for it at each interrogation channel (if it is relevant at such times)
Must be called before InterrogateTime() and Update().

@param Track      The track to import
@param InChannel  The channel to import this track onto. FInterrogationChannel::Default() can be used if this interrogator is only being used for a single output.
@param SequenceID The SequenceID of the subsequence if importing one.
```

<a id="sym-1479695"></a>

## UE::MovieScene::FSystemInterrogator::ImportTrack

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 326 · prototype

```
void UE::MovieScene::FSystemInterrogator::ImportTrack(UMovieSceneTrack * Track,const FGuid & ObjectBindingID,FInterrogationChannel InChannel,FMovieSceneSequenceID SequenceID=MovieSceneSequenceID::Invalid)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477340)

Комментарий исходника

```
Import a track into this linker. This will add the track to the linker's evaluation field and
cause entities to be created for it at each interrogation channel (if it is relevant at such times)
Must be called before InterrogateTime() and Update().

@param Track            The track to import
@param ObjectBindingID  The binding ID for the object binding that this track resides within
@param InChannel        The channel to import this track onto. FInterrogationChannel::Default() can be used if this interrogator is only being used for a single output.
@param SequenceID	   The SequenceID of the subsequence if importing one.
```

<a id="sym-1479696"></a>

## UE::MovieScene::FSystemInterrogator::ImportTransformHierarchy

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 337 · prototype

```
FInterrogationChannel UE::MovieScene::FSystemInterrogator::ImportTransformHierarchy(USceneComponent * SceneComponent,IMovieScenePlayer * InPlayer,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477349)

Комментарий исходника

```
Import the entire transform hierarchy for the specified component, including all attached parents and tracks relating to them.

@param SceneComponent    The scene component to import. A new channel will be allocated for this if one does not already exist.
@param InPlayer          The player interface to use for looking up object binding IDs pertaining to scene components or actors
@param SequenceID        The current sequence ID for the interrogation
@return The channel that was either pre-existing or allocated for SceneComponent
```

<a id="sym-1479697"></a>

## UE::MovieScene::FSystemInterrogator::ImportLocalTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 348 · prototype

```
FInterrogationChannel UE::MovieScene::FSystemInterrogator::ImportLocalTransforms(USceneComponent * SceneComponent,IMovieScenePlayer * InPlayer,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477348)

Комментарий исходника

```
Import any transform tracks that relate to the specified scene component, or it's AActor if it is the root

@param SceneComponent    The scene component to import. A new channel will be allocated for this if one does not already exist.
@param InPlayer          The player interface to use for looking up object binding IDs pertaining to scene components or actors
@param SequenceID        The current sequence ID for the interrogation
@return The channel that was either pre-existing or allocated for SceneComponent
```

<a id="sym-1479698"></a>

## UE::MovieScene::FSystemInterrogator::ImportTracks

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 354 · function

```
void UE::MovieScene::FSystemInterrogator::ImportTracks(TArrayView<UMovieSceneTrack * const> Tracks,FInterrogationChannel InChannel)
```

AST · строки 354–360

```
356 Перебор — for (UMovieSceneTrack* Track : Tracks)
358   Вызывает ImportTrack(Track, InChannel)
```

<a id="sym-1479699"></a>

## UE::MovieScene::FSystemInterrogator::ImportTracks

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 366 · function

```
void UE::MovieScene::FSystemInterrogator::ImportTracks(TArrayView<UMovieSceneTrack * const> Tracks,const FGuid & ObjectBindingID,FInterrogationChannel InChannel)
```

AST · строки 366–372

```
368 Перебор — for (UMovieSceneTrack* Track : Tracks)
370   Вызывает ImportTrack(Track, ObjectBindingID, InChannel)
```

<a id="sym-1479700"></a>

## UE::MovieScene::FSystemInterrogator::AddInterrogation

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 381 · prototype

```
int32 UE::MovieScene::FSystemInterrogator::AddInterrogation(const FInterrogationParams & Params)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477341)

Комментарий исходника

```
Add a new time to interrogate this linker at, in the time-base of the imported tracks.

@param Params    The desired time to interrogate at
@return A unique index identifier for the specified time, or INDEX_NONE if the maximum number have been reached
```

<a id="sym-1479701"></a>

## UE::MovieScene::FSystemInterrogator::Update

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 387 · prototype

```
void UE::MovieScene::FSystemInterrogator::Update()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477343)

Комментарий исходника

```
Flush this interrogator by running all the systems relevant to the current data and populating the interrogation outputs.
```

<a id="sym-1479702"></a>

## UE::MovieScene::FSystemInterrogator::Reset

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 393 · prototype

```
void UE::MovieScene::FSystemInterrogator::Reset()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477338)

Комментарий исходника

```
Reset this linker back to its original state
```

<a id="sym-1479703"></a>

## UE::MovieScene::FSystemInterrogator::TrackImportedEntities

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 401 · prototype

```
void UE::MovieScene::FSystemInterrogator::TrackImportedEntities(bool bInTrackImportedEntities)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477346)

Комментарий исходника

```
Indicate that consumers of this class require a reverse-lookup table for imported entities to be maintained such that the various FindEntity functions can be called.
(Not enabled by default due to performance cost with high interrogation counts)
```

<a id="sym-1479704"></a>

## UE::MovieScene::FSystemInterrogator::FindEntityFromOwner

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 408 · prototype

```
FMovieSceneEntityID UE::MovieScene::FSystemInterrogator::FindEntityFromOwner(FInterrogationKey InterrogationKey,UObject * Owner,uint32 EntityID) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477347)

Комментарий исходника

```
Find an entity given the entity's owner.
@note: Must call TrackImportedEntities(true) prior to calling ImportTrack for this function to return the correct entity
```

<a id="sym-1479705"></a>

## UE::MovieScene::FSystemInterrogator::GetLinker

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 414 · function

```
UMovieSceneEntitySystemLinker * UE::MovieScene::FSystemInterrogator::GetLinker() const
```

AST · строки 414–417

```
416 Возвращает Linker
```

<a id="sym-1479706"></a>

## UE::MovieScene::FSystemInterrogator::GetNumChannels

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 423 · function

```
int32 UE::MovieScene::FSystemInterrogator::GetNumChannels() const
```

Возвращает результат Channels.GetNumChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает Channels.GetNumChannels()
```

<a id="sym-1479707"></a>

## UE::MovieScene::FSystemInterrogator::GetInterrogations

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 432 · function

```
TArrayView<const FInterrogationParams> UE::MovieScene::FSystemInterrogator::GetInterrogations() const
```

Возвращает результат Channels.GetInterrogations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает Channels.GetInterrogations()
```

<a id="sym-1479708"></a>

## UE::MovieScene::FSystemInterrogator::FindPropertyOutputEntityIDs

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 439 · prototype

```
void UE::MovieScene::FSystemInterrogator::FindPropertyOutputEntityIDs(const FPropertyDefinition & PropertyDefinition,FInterrogationChannel Channel,TArray<FMovieSceneEntityID> & OutEntityIDs) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477351)

<a id="sym-1479709"></a>

## UE::MovieScene::FSystemInterrogator::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 449 · function

```
void UE::MovieScene::FSystemInterrogator::QueryLocalSpaceTransforms(USceneComponent * SceneComponent,TArray<FIntermediate3DTransform> & OutTransforms) const
```

Передаёт управление Channels.QueryLocalSpaceTransforms с аргументами Linker, SceneComponent, OutTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает Channels.QueryLocalSpaceTransforms(Linker, SceneComponent, OutTransforms)
```

<a id="sym-1479710"></a>

## UE::MovieScene::FSystemInterrogator::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 460 · function

```
void UE::MovieScene::FSystemInterrogator::QueryLocalSpaceTransforms(FInterrogationChannel InChannel,TArray<FIntermediate3DTransform> & OutTransforms) const
```

Передаёт управление Channels.QueryLocalSpaceTransforms с аргументами Linker, InChannel, OutTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 460–463

```
462 Вызывает Channels.QueryLocalSpaceTransforms(Linker, InChannel, OutTransforms)
```

<a id="sym-1479711"></a>

## UE::MovieScene::FSystemInterrogator::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 470 · function

```
void UE::MovieScene::FSystemInterrogator::QueryLocalSpaceTransforms(TSparseArray<TArray<FIntermediate3DTransform>> & OutTransformsByChannel) const
```

Передаёт управление Channels.QueryLocalSpaceTransforms с аргументами Linker, OutTransformsByChannel. Сам вызов записан как отдельная инструкция.

AST · строки 470–473

```
472 Вызывает Channels.QueryLocalSpaceTransforms(Linker, OutTransformsByChannel)
```

<a id="sym-1479712"></a>

## UE::MovieScene::FSystemInterrogator::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 481 · function

```
void UE::MovieScene::FSystemInterrogator::QueryLocalSpaceTransforms(const TBitArray<> & ChannelsToQuery,TSparseArray<TArray<FIntermediate3DTransform>> & OutTransformsByChannel) const
```

Передаёт управление Channels.QueryLocalSpaceTransforms с аргументами Linker, ChannelsToQuery, OutTransformsByChannel. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает Channels.QueryLocalSpaceTransforms(Linker, ChannelsToQuery, OutTransformsByChannel)
```

<a id="sym-1479713"></a>

## UE::MovieScene::FSystemInterrogator::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 494 · function

```
void UE::MovieScene::FSystemInterrogator::QueryWorldSpaceTransforms(USceneComponent * SceneComponent,TArray<FTransform> & OutTransforms) const
```

Передаёт управление Channels.QueryWorldSpaceTransforms с аргументами Linker, SceneComponent, OutTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает Channels.QueryWorldSpaceTransforms(Linker, SceneComponent, OutTransforms)
```

<a id="sym-1479714"></a>

## UE::MovieScene::FSystemInterrogator::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 505 · function

```
void UE::MovieScene::FSystemInterrogator::QueryWorldSpaceTransforms(FInterrogationChannel InChannel,TArray<FTransform> & OutTransforms) const
```

Передаёт управление Channels.QueryWorldSpaceTransforms с аргументами Linker, InChannel, OutTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 505–508

```
507 Вызывает Channels.QueryWorldSpaceTransforms(Linker, InChannel, OutTransforms)
```

<a id="sym-1479715"></a>

## UE::MovieScene::FSystemInterrogator::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 515 · function

```
void UE::MovieScene::FSystemInterrogator::QueryWorldSpaceTransforms(TSparseArray<TArray<FTransform>> & OutTransformsByChannel) const
```

Передаёт управление Channels.QueryWorldSpaceTransforms с аргументами Linker, OutTransformsByChannel. Сам вызов записан как отдельная инструкция.

AST · строки 515–518

```
517 Вызывает Channels.QueryWorldSpaceTransforms(Linker, OutTransformsByChannel)
```

<a id="sym-1479716"></a>

## UE::MovieScene::FSystemInterrogator::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 526 · function

```
void UE::MovieScene::FSystemInterrogator::QueryWorldSpaceTransforms(const TBitArray<> & ChannelsToQuery,TSparseArray<TArray<FTransform>> & OutTransformsByChannel) const
```

Передаёт управление Channels.QueryWorldSpaceTransforms с аргументами Linker, ChannelsToQuery, OutTransformsByChannel. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает Channels.QueryWorldSpaceTransforms(Linker, ChannelsToQuery, OutTransformsByChannel)
```

<a id="sym-1479717"></a>

## UE::MovieScene::FSystemInterrogator::QueryPropertyValues

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 540 · function

```
void UE::MovieScene::FSystemInterrogator::QueryPropertyValues(const TPropertyComponents<PropertyTraits> & InPropertyComponents,TArray<typename PropertyTraits::StorageType> & OutValues) const
```

AST · строки 540–543

```
542 Возвращает QueryPropertyValues(InPropertyComponents, FInterrogationChannel::Default(), OutValues)
```

<a id="sym-1479718"></a>

## UE::MovieScene::FSystemInterrogator::QueryPropertyValues

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 556 · function

```
void UE::MovieScene::FSystemInterrogator::QueryPropertyValues(const TPropertyComponents<PropertyTraits> & InPropertyComponents,FInterrogationChannel InChannel,TArray<typename PropertyTraits::StorageType> & OutValues) const
```

AST · строки 556–570

```
558 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
559 Объявляет — const FPropertyDefinition& PropertyDefinition = Components->PropertyRegistry.GetDefinition(InPropertyComponents.CompositeID);
560 Объявляет — TArrayView<const FPropertyCompositeDefinition> PropertyComposites = Components->PropertyRegistry.GetComposites(PropertyDefinition);
562 Объявляет — TArray<FMovieSceneEntityID> ValueEntityIDs;
563 Вызывает FindPropertyOutputEntityIDs(PropertyDefinition, InChannel, ValueEntityIDs)
565 Объявляет — const int32 NumPropertyValues = Channels.GetInterrogations().Num();
566 Вызывает check(ValueEntityIDs.Num() == NumPropertyValues)
567 Вызывает OutValues.SetNum(NumPropertyValues)
569 Вызывает PropertyDefinition.Handler->RebuildOperational(PropertyDefinition, PropertyComposites, ValueEntityIDs, Linker, OutValues)
```

<a id="sym-1479719"></a>

## UE::MovieScene::FSystemInterrogator::QueryTransformOrigins

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 581 · function

```
void UE::MovieScene::FSystemInterrogator::QueryTransformOrigins(TArray<FTransform> & OutTransformOrigins,TArray<FMovieSceneSequenceID> & SubsequenceHierarchy,const UObject * InstanceData) const
```

Передаёт управление Channels.QueryTransformOrigins с аргументами Linker, Hierarchy, OutTransformOrigins, SubsequenceHierarchy, InstanceData. Сам вызов записан как отдельная инструкция.

AST · строки 581–584

```
583 Вызывает Channels.QueryTransformOrigins(Linker, Hierarchy, OutTransformOrigins, SubsequenceHierarchy, InstanceData)
```

<a id="sym-1479720"></a>

## UE::MovieScene::FSystemInterrogator::GetSparseChannelInfo

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 588 · function

```
const FSparseInterrogationChannelInfo & UE::MovieScene::FSystemInterrogator::GetSparseChannelInfo() const
```

Возвращает результат Channels.GetSparseChannelInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 588–591

```
590 Возвращает Channels.GetSparseChannelInfo()
```

<a id="sym-1479721"></a>

## UE::MovieScene::FSystemInterrogator::GetHierarchy

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 593 · function

```
const FMovieSceneSequenceHierarchy * UE::MovieScene::FSystemInterrogator::GetHierarchy() const
```

AST · строки 593–596

```
595 Возвращает Hierarchy
```

<a id="sym-1479722"></a>

## UE::MovieScene::FSystemInterrogator::SetHierarchy

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 598 · function

```
void UE::MovieScene::FSystemInterrogator::SetHierarchy(FMovieSceneSequenceHierarchy * InHierarchy)
```

Выполняет присваивание Hierarchy из InHierarchy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 598–601

```
600 Записывает в Hierarchy значение InHierarchy
```

<a id="sym-1479723"></a>

## UE::MovieScene::FSystemInterrogator::ImportTransformTracks

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 608 · prototype

```
void UE::MovieScene::FSystemInterrogator::ImportTransformTracks(const FMovieSceneBinding & Binding,FInterrogationChannel Channel)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477350)

Комментарий исходника

```
Import transform tracks from this binding
```

<a id="sym-1479724"></a>

## UE::MovieScene::FSystemInterrogator::InterrogateEntity

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 613 · prototype

```
void UE::MovieScene::FSystemInterrogator::InterrogateEntity(int32 InterrogationIndex,const FMovieSceneEvaluationFieldEntityQuery & Query)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477342)

Комментарий исходника

```
Import an entity for the specified query and index
```

<a id="sym-1479725"></a>

## UE::MovieScene::FSystemInterrogator::AddReferencedObjects

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 618 · prototype

```
void UE::MovieScene::FSystemInterrogator::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477336)

<a id="sym-1479726"></a>

## UE::MovieScene::FSystemInterrogator::GetReferencerName

Source/Runtime/MovieSceneTracks/Public/EntitySystem/Interrogation/MovieSceneInterrogationLinker.h, строка 619 · prototype

```
FString UE::MovieScene::FSystemInterrogator::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477337)

<a id="sym-1479727"></a>

## UE::MovieScene::FCameraCutPlaybackCapability::ShouldUpdateCameraCut

Source/Runtime/MovieSceneTracks/Public/Evaluation/CameraCutPlaybackCapability.h, строка 31 · function

```
UE_DECLARE_MOVIESCENE_PLAYBACK_CAPABILITY_API (,FCameraCutPlaybackCapability)bool UE::MovieScene::FCameraCutPlaybackCapability::ShouldUpdateCameraCut()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1479728"></a>

## UE::MovieScene::FCameraCutPlaybackCapability::GetCameraBlendPlayRate

Source/Runtime/MovieSceneTracks/Public/Evaluation/CameraCutPlaybackCapability.h, строка 34 · function

```
float UE::MovieScene::FCameraCutPlaybackCapability::GetCameraBlendPlayRate()
```

AST · строки 34–34

```
34 Возвращает 1.f
```

<a id="sym-1479729"></a>

## UE::MovieScene::FCameraCutPlaybackCapability::GetAspectRatioAxisConstraintOverride

Source/Runtime/MovieSceneTracks/Public/Evaluation/CameraCutPlaybackCapability.h, строка 37 · function

```
TOptional<EAspectRatioAxisConstraint> UE::MovieScene::FCameraCutPlaybackCapability::GetAspectRatioAxisConstraintOverride()
```

AST · строки 37–37

```
37 Возвращает TOptional<EAspectRatioAxisConstraint>()
```

<a id="sym-1479730"></a>

## UE::MovieScene::FCameraCutPlaybackCapability::OnCameraCutUpdated

Source/Runtime/MovieSceneTracks/Public/Evaluation/CameraCutPlaybackCapability.h, строка 40 · function

```
void UE::MovieScene::FCameraCutPlaybackCapability::OnCameraCutUpdated(const FOnCameraCutUpdatedParams & Params)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1479731"></a>

## UE::MovieScene::FCameraCutPlaybackCapability::ShouldRestoreEditorViewports

Source/Runtime/MovieSceneTracks/Public/Evaluation/CameraCutPlaybackCapability.h, строка 44 · function

```
bool UE::MovieScene::FCameraCutPlaybackCapability::ShouldRestoreEditorViewports()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1479732"></a>

## FMovieSceneBaseCacheSectionTemplateParameters::FMovieSceneBaseCacheSectionTemplateParameters

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneBaseCacheTemplate.h, строка 14 · function

```
FMovieSceneBaseCacheSectionTemplateParameters::FMovieSceneBaseCacheSectionTemplateParameters()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1479733"></a>

## FMovieSceneBaseCacheSectionTemplateParameters::FMovieSceneBaseCacheSectionTemplateParameters

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneBaseCacheTemplate.h, строка 15 · function

```
FMovieSceneBaseCacheSectionTemplateParameters::FMovieSceneBaseCacheSectionTemplateParameters(FFrameNumber InSectionStartTime,FFrameNumber InSectionEndTime)
```

AST · строки 15–18

```
16 Инициализирует — : SectionStartTime(InSectionStartTime) , SectionEndTime(InSectionEndTime)
18 Пустое тело функции.
```

<a id="sym-1479734"></a>

## FMovieSceneBaseCacheSectionTemplateParameters::MapTimeToAnimation

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneBaseCacheTemplate.h, строка 21 · prototype

```
float FMovieSceneBaseCacheSectionTemplateParameters::MapTimeToAnimation(const FMovieSceneBaseCacheParams & BaseParams,float ComponentDuration,FFrameTime InPosition,FFrameRate InTickResolution) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477361)

Комментарий исходника

```
Get Frame Time as Animation Time
```

<a id="sym-1479735"></a>

## FCameraShakePreviewer::FCameraShakePreviewer

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 43 · prototype

```
FCameraShakePreviewer::FCameraShakePreviewer(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477362)

<a id="sym-1479736"></a>

## FCameraShakePreviewer::~FCameraShakePreviewer

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 44 · prototype

```
FCameraShakePreviewer::~FCameraShakePreviewer()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477363)

<a id="sym-1479737"></a>

## FCameraShakePreviewer::GetWorld

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 46 · function

```
UWorld * FCameraShakePreviewer::GetWorld() const
```

AST · строки 46–46

```
46 Возвращает World
```

<a id="sym-1479738"></a>

## FCameraShakePreviewer::ModifyView

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 48 · prototype

```
void FCameraShakePreviewer::ModifyView(FEditorViewportViewModifierParams & Params)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477372)

<a id="sym-1479739"></a>

## FCameraShakePreviewer::RegisterViewModifiers

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 50 · prototype

```
void FCameraShakePreviewer::RegisterViewModifiers(bool bIgnoreDuplicateRegistration=false)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477374)

<a id="sym-1479740"></a>

## FCameraShakePreviewer::RegisterViewModifiers

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 51 · prototype

```
void FCameraShakePreviewer::RegisterViewModifiers(FViewportFilter InViewportFilter,bool bIgnoreDuplicateRegistration=false)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477376)

<a id="sym-1479741"></a>

## FCameraShakePreviewer::UnRegisterViewModifiers

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 52 · prototype

```
void FCameraShakePreviewer::UnRegisterViewModifiers()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477378)

<a id="sym-1479742"></a>

## FCameraShakePreviewer::RegisterViewModifier

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 54 · prototype

```
void FCameraShakePreviewer::RegisterViewModifier(FLevelEditorViewportClient * ViewportClient,bool bIgnoreDuplicateRegistration=false)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477377)

<a id="sym-1479743"></a>

## FCameraShakePreviewer::UnRegisterViewModifier

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 55 · prototype

```
void FCameraShakePreviewer::UnRegisterViewModifier(FLevelEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477379)

<a id="sym-1479744"></a>

## FCameraShakePreviewer::Update

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 57 · prototype

```
void FCameraShakePreviewer::Update(float DeltaTime,bool bIsPlaying)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477369)

<a id="sym-1479745"></a>

## FCameraShakePreviewer::Scrub

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 58 · prototype

```
void FCameraShakePreviewer::Scrub(float ScrubTime)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477370)

<a id="sym-1479746"></a>

## FCameraShakePreviewer::AddCameraShake

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 60 · prototype

```
UCameraShakeBase * FCameraShakePreviewer::AddCameraShake(const FCameraShakePreviewerAddParams & Params)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477364)

<a id="sym-1479747"></a>

## FCameraShakePreviewer::RemoveCameraShake

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 61 · prototype

```
void FCameraShakePreviewer::RemoveCameraShake(UCameraShakeBase * ShakeInstance)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477365)

<a id="sym-1479748"></a>

## FCameraShakePreviewer::RemoveAllCameraShakesFromSource

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 62 · prototype

```
void FCameraShakePreviewer::RemoveAllCameraShakesFromSource(const UCameraShakeSourceComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477366)

<a id="sym-1479749"></a>

## FCameraShakePreviewer::RemoveAllCameraShakes

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 63 · prototype

```
void FCameraShakePreviewer::RemoveAllCameraShakes()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477367)

<a id="sym-1479750"></a>

## FCameraShakePreviewer::NumActiveCameraShakes

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 65 · function

```
int32 FCameraShakePreviewer::NumActiveCameraShakes() const
```

Возвращает результат ActiveShakes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает ActiveShakes.Num()
```

<a id="sym-1479751"></a>

## FCameraShakePreviewer::GetActiveCameraShakes

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 66 · prototype

```
void FCameraShakePreviewer::GetActiveCameraShakes(TArray<FActiveCameraShakeInfo> & ActiveCameraShakes) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477368)

<a id="sym-1479752"></a>

## FCameraShakePreviewer::OnObjectsReplaced

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 68 · prototype

```
void FCameraShakePreviewer::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477382)

<a id="sym-1479753"></a>

## FCameraShakePreviewer::AddReferencedObjects

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 72 · prototype

```
void FCameraShakePreviewer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477381)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1479754"></a>

## FCameraShakePreviewer::GetReferencerName

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 73 · function

```
FString FCameraShakePreviewer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCameraShakePreviewer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает TEXT("FCameraShakePreviewer")
```

<a id="sym-1479755"></a>

## FCameraShakePreviewer::OnModifyView

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 76 · prototype

```
void FCameraShakePreviewer::OnModifyView(FEditorViewportViewModifierParams & Params)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477373)

<a id="sym-1479756"></a>

## FCameraShakePreviewer::OnLevelViewportClientListChanged

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 77 · prototype

```
void FCameraShakePreviewer::OnLevelViewportClientListChanged()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477380)

<a id="sym-1479757"></a>

## FCameraShakePreviewer::ResetModifiers

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneCameraShakePreviewer.h, строка 79 · prototype

```
void FCameraShakePreviewer::ResetModifiers()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477371)

<a id="sym-1479758"></a>

## FEvaluatedParameterSectionValues::FEvaluatedParameterSectionValues

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneParameterTemplate.h, строка 20 · prototype

```
FEvaluatedParameterSectionValues::FEvaluatedParameterSectionValues()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1479759"></a>

## FEvaluatedParameterSectionValues::FEvaluatedParameterSectionValues

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneParameterTemplate.h, строка 22 · prototype

```
FEvaluatedParameterSectionValues::FEvaluatedParameterSectionValues(FEvaluatedParameterSectionValues &&)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1479760"></a>

## FEvaluatedParameterSectionValues::operator =

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneParameterTemplate.h, строка 23 · prototype

```
FEvaluatedParameterSectionValues & FEvaluatedParameterSectionValues::operator =(FEvaluatedParameterSectionValues &&)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1479761"></a>

## FEvaluatedParameterSectionValues::FEvaluatedParameterSectionValues

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneParameterTemplate.h, строка 26 · prototype

```
FEvaluatedParameterSectionValues::FEvaluatedParameterSectionValues(const FEvaluatedParameterSectionValues &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1479762"></a>

## FEvaluatedParameterSectionValues::operator =

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneParameterTemplate.h, строка 27 · prototype

```
FEvaluatedParameterSectionValues & FEvaluatedParameterSectionValues::operator =(const FEvaluatedParameterSectionValues &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1479763"></a>

## FMovieSceneParameterSectionTemplate::FMovieSceneParameterSectionTemplate

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneParameterTemplate.h, строка 49 · function

```
FMovieSceneParameterSectionTemplate::FMovieSceneParameterSectionTemplate()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1479764"></a>

## FMovieSceneParameterSectionTemplate::FMovieSceneParameterSectionTemplate

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneParameterTemplate.h, строка 54 · prototype

```
FMovieSceneParameterSectionTemplate::FMovieSceneParameterSectionTemplate(const UMovieSceneParameterSection & Section)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477393)

Комментарий исходника

```
Protected constructor to initialize from a parameter section
```

<a id="sym-1479765"></a>

## FMovieSceneParameterSectionTemplate::EvaluateCurves

Source/Runtime/MovieSceneTracks/Public/Evaluation/MovieSceneParameterTemplate.h, строка 57 · prototype

```
void FMovieSceneParameterSectionTemplate::EvaluateCurves(const FMovieSceneContext & Context,FEvaluatedParameterSectionValues & OutValues) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477394)

Комментарий исходника

```
Evaluate our curves, outputting evaluated values into the specified container
```

<a id="sym-1479766"></a>

## EMovieSceneViewportParams::EMovieSceneViewportParams

Source/Runtime/MovieSceneTracks/Public/Evaluation/ViewportSettingsPlaybackCapability.h, строка 14 · function

```
EMovieSceneViewportParams::EMovieSceneViewportParams()
```

AST · строки 14–19

```
16 Записывает в FadeAmount значение 0.f
17 Записывает в FadeColor значение FLinearColor::Black
18 Записывает в bEnableColorScaling значение false
```

<a id="sym-1479767"></a>

## UE::MovieScene::FViewportSettingsPlaybackCapability::SetViewportSettings

Source/Runtime/MovieSceneTracks/Public/Evaluation/ViewportSettingsPlaybackCapability.h, строка 52 · prototype

```
UE_DECLARE_MOVIESCENE_PLAYBACK_CAPABILITY_API (,FViewportSettingsPlaybackCapability)void UE::MovieScene::FViewportSettingsPlaybackCapability::SetViewportSettings(const TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1479768"></a>

## UE::MovieScene::FViewportSettingsPlaybackCapability::GetViewportSettings

Source/Runtime/MovieSceneTracks/Public/Evaluation/ViewportSettingsPlaybackCapability.h, строка 59 · prototype

```
void UE::MovieScene::FViewportSettingsPlaybackCapability::GetViewportSettings(TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1479769"></a>

## IMovieSceneTracksModule::Get

Source/Runtime/MovieSceneTracks/Public/IMovieSceneTracksModule.h, строка 33 · function

```
IMovieSceneTracksModule & IMovieSceneTracksModule::Get()
```

Границы Ctags · строки 33–36

```
35 Возвращает FModuleManager::LoadModuleChecked<IMovieSceneTracksModule>("MovieSceneTracks")
```

<a id="sym-1479770"></a>

## IMovieSceneTracksModule::IsAvailable

Source/Runtime/MovieSceneTracks/Public/IMovieSceneTracksModule.h, строка 43 · function

```
bool IMovieSceneTracksModule::IsAvailable()
```

AST · строки 43–46

```
45 Возвращает FModuleManager::Get().IsModuleLoaded("MovieSceneTracks")
```

<a id="sym-1479771"></a>

## IMovieSceneTracksModule::GetEvaluationGroupName

Source/Runtime/MovieSceneTracks/Public/IMovieSceneTracksModule.h, строка 51 · prototype

```
FName IMovieSceneTracksModule::GetEvaluationGroupName(EBuiltInEvaluationGroup::Type InEvalGroup)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477608)

Комментарий исходника

```
Retrieve the name of an evaluation group
```

<a id="sym-1479772"></a>

## IMovieSceneAnimationMixerItemInterface::GetMixerItemTint

Source/Runtime/MovieSceneTracks/Public/MovieSceneAnimationMixerItemInterface.h, строка 27 · function

```
FColor IMovieSceneAnimationMixerItemInterface::GetMixerItemTint() const
```

AST · строки 27–27

```
27 Возвращает FColor::White
```

<a id="sym-1479773"></a>

## IMovieSceneAnimationMixerItemInterface::GetDisplayName

Source/Runtime/MovieSceneTracks/Public/MovieSceneAnimationMixerItemInterface.h, строка 30 · function

```
FText IMovieSceneAnimationMixerItemInterface::GetDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FText::GetEmpty()
```

<a id="sym-1479774"></a>

## IMovieSceneAnimationMixerItemInterface::GetDescription

Source/Runtime/MovieSceneTracks/Public/MovieSceneAnimationMixerItemInterface.h, строка 33 · function

```
FText IMovieSceneAnimationMixerItemInterface::GetDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FText::GetEmpty()
```

<a id="sym-1479775"></a>

## IMovieSceneAnimationMixerItemInterface::GetIcon

Source/Runtime/MovieSceneTracks/Public/MovieSceneAnimationMixerItemInterface.h, строка 36 · function

```
FSlateIcon IMovieSceneAnimationMixerItemInterface::GetIcon() const
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FSlateIcon()
```

<a id="sym-1479776"></a>

## IMovieSceneAnimationMixerItemInterface::SupportsVerticalDragging

Source/Runtime/MovieSceneTracks/Public/MovieSceneAnimationMixerItemInterface.h, строка 39 · function

```
bool IMovieSceneAnimationMixerItemInterface::SupportsVerticalDragging() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1479777"></a>

## IMovieSceneAnimationMixerItemInterface::IsVisibleInAddSectionMenu

Source/Runtime/MovieSceneTracks/Public/MovieSceneAnimationMixerItemInterface.h, строка 42 · function

```
bool IMovieSceneAnimationMixerItemInterface::IsVisibleInAddSectionMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1479778"></a>

## UE::MovieScene::FindBestRotationOrder

Source/Runtime/MovieSceneTracks/Public/MovieSceneAnimationRotationUtils.h, строка 23 · function

```
ERotationOrder UE::MovieScene::FindBestRotationOrder(bool bMatchRoll,bool bMatchPitch,bool bMatchYaw)
```

AST · строки 23–34

```
25 Если (bMatchYaw)
27   Возвращает ERotationOrder::YXZ
29 Если (bMatchPitch)
31   Возвращает ERotationOrder::YZX
33 Возвращает ERotationOrder::XYZ
```

<a id="sym-1479779"></a>

## UE::MovieScene::QuatFromEuler

Source/Runtime/MovieSceneTracks/Public/MovieSceneAnimationRotationUtils.h, строка 36 · function

```
FQuat UE::MovieScene::QuatFromEuler(const FVector & XYZAnglesInDegrees,ERotationOrder RotationOrder)
```

AST · строки 36–90

```
38 Объявляет — double X = FMath::DegreesToRadians(XYZAnglesInDegrees.X);
39 Объявляет — double Y = FMath::DegreesToRadians(XYZAnglesInDegrees.Y);
40 Объявляет — double Z = FMath::DegreesToRadians(XYZAnglesInDegrees.Z);
42 Объявляет — double CosX = FMath::Cos(X * 0.5);
43 Объявляет — double CosY = FMath::Cos(Y * 0.5);
44 Объявляет — double CosZ = FMath::Cos(Z * 0.5);
46 Объявляет — double SinX = FMath::Sin(X * 0.5);
47 Объявляет — double SinY = FMath::Sin(Y * 0.5);
48 Объявляет — double SinZ = FMath::Sin(Z * 0.5);
50 Выбор ветви — switch (RotationOrder)
52   Ветка ERotationOrder::XYZ
53     Возвращает FQuat(SinX * CosY * CosZ - CosX * SinY * SinZ, CosX * SinY * CosZ + SinX * CosY * SinZ, CosX * CosY * SinZ - SinX * SinY * CosZ, CosX * CosY * CosZ + SinX * SinY * SinZ)
58   Ветка ERotationOrder::XZY
59     Возвращает FQuat(SinX * CosY * CosZ + CosX * SinY * SinZ, CosX * SinY * CosZ + SinX * CosY * SinZ, CosX * CosY * SinZ - SinX * SinY * CosZ, CosX * CosY * CosZ - SinX * SinY * SinZ)
64   Ветка ERotationOrder::YXZ
65     Возвращает FQuat(SinX * CosY * CosZ - CosX * SinY * SinZ, CosX * SinY * CosZ + SinX * CosY * SinZ, CosX * CosY * SinZ + SinX * SinY * CosZ, CosX * CosY * CosZ - SinX * SinY * SinZ)
70   Ветка ERotationOrder::YZX
71     Возвращает FQuat(SinX * CosY * CosZ - CosX * SinY * SinZ, CosX * SinY * CosZ - SinX * CosY * SinZ, CosX * CosY * SinZ + SinX * SinY * CosZ, CosX * CosY * CosZ + SinX * SinY * SinZ)
76   Ветка ERotationOrder::ZXY
77     Возвращает FQuat(SinX * CosY * CosZ + CosX * SinY * SinZ, CosX * SinY * CosZ - SinX * CosY * SinZ, CosX * CosY * SinZ - SinX * SinY * CosZ, CosX * CosY * CosZ + SinX * SinY * SinZ)
82   Ветка ERotationOrder::ZYX
83     Возвращает FQuat(SinX * CosY * CosZ + CosX * SinY * SinZ, CosX * SinY * CosZ - SinX * CosY * SinZ, CosX * CosY * SinZ + SinX * SinY * CosZ, CosX * CosY * CosZ - SinX * SinY * SinZ)
89 Возвращает FQuat::Identity
```

<a id="sym-1479780"></a>

## UE::MovieScene::EulerFromQuat

Source/Runtime/MovieSceneTracks/Public/MovieSceneAnimationRotationUtils.h, строка 92 · function

```
FVector UE::MovieScene::EulerFromQuat(const FQuat & Rotation,ERotationOrder RotationOrder)
```

AST · строки 92–220

```
94 Объявляет — double X = Rotation.X;
95 Объявляет — double Y = Rotation.Y;
96 Объявляет — double Z = Rotation.Z;
97 Объявляет — double W = Rotation.W;
98 Объявляет — double X2 = X * 2.0;
99 Объявляет — double Y2 = Y * 2.0;
100 Объявляет — double Z2 = Z * 2.0;
101 Объявляет — double XX2 = X * X2;
102 Объявляет — double XY2 = X * Y2;
103 Объявляет — double XZ2 = X * Z2;
104 Объявляет — double YX2 = Y * X2;
105 Объявляет — double YY2 = Y * Y2;
106 Объявляет — double YZ2 = Y * Z2;
107 Объявляет — double ZX2 = Z * X2;
108 Объявляет — double ZY2 = Z * Y2;
109 Объявляет — double ZZ2 = Z * Z2;
110 Объявляет — double WX2 = W * X2;
111 Объявляет — double WY2 = W * Y2;
112 Объявляет — double WZ2 = W * Z2;
114 Объявляет — FVector AxisX, AxisY, AxisZ;
115 Записывает в AxisX.X значение (1.0 - (YY2 + ZZ2))
116 Записывает в AxisY.X значение (XY2 + WZ2)
117 Записывает в AxisZ.X значение (XZ2 - WY2)
118 Записывает в AxisX.Y значение (XY2 - WZ2)
119 Записывает в AxisY.Y значение (1.0 - (XX2 + ZZ2))
120 Записывает в AxisZ.Y значение (YZ2 + WX2)
121 Записывает в AxisX.Z значение (XZ2 + WY2)
122 Записывает в AxisY.Z значение (YZ2 - WX2)
123 Записывает в AxisZ.Z значение (1.0 - (XX2 + YY2))
125 Объявляет — FVector Result = FVector::ZeroVector;
127 Если (RotationOrder == ERotationOrder::XYZ)
129   Записывает в Result.Y значение FMath::Asin(-FMath::Clamp<double>(AxisZ.X, -1.0, 1.0))
131   Если (FMath::Abs(AxisZ.X) < 1.0 - SMALL_NUMBER)
133     Записывает в Result.X значение FMath::Atan2(AxisZ.Y, AxisZ.Z)
134     Записывает в Result.Z значение FMath::Atan2(AxisY.X, AxisX.X)
136   Иначе
138     Записывает в Result.X значение 0.0
139     Записывает в Result.Z значение FMath::Atan2(-AxisX.Y, AxisY.Y)
142 Иначе
142   Если (RotationOrder == ERotationOrder::XZY)
145     Записывает в Result.Z значение FMath::Asin(FMath::Clamp<double>(AxisY.X, -1.0, 1.0))
147     Если (FMath::Abs(AxisY.X) < 1.0 - SMALL_NUMBER)
149       Записывает в Result.X значение FMath::Atan2(-AxisY.Z, AxisY.Y)
150       Записывает в Result.Y значение FMath::Atan2(-AxisZ.X, AxisX.X)
152     Иначе
154       Записывает в Result.X значение 0.0
155       Записывает в Result.Y значение FMath::Atan2(AxisX.Z, AxisZ.Z)
158   Иначе
158     Если (RotationOrder == ERotationOrder::YXZ)
160       Записывает в Result.X значение FMath::Asin(FMath::Clamp<double>(AxisZ.Y, -1.0, 1.0))
162       Если (FMath::Abs(AxisZ.Y) < 1.0 - SMALL_NUMBER)
164         Записывает в Result.Y значение FMath::Atan2(-AxisZ.X, AxisZ.Z)
165         Записывает в Result.Z значение FMath::Atan2(-AxisX.Y, AxisY.Y)
167       Иначе
169         Записывает в Result.Y значение 0.0
170         Записывает в Result.Z значение FMath::Atan2(AxisY.X, AxisX.X)
173     Иначе
173       Если (RotationOrder == ERotationOrder::YZX)
175         Записывает в Result.Z значение FMath::Asin(-FMath::Clamp<double>(AxisX.Y, -1.0, 1.0))
177         Если (FMath::Abs(AxisX.Y) < 1.0 - SMALL_NUMBER)
179           Записывает в Result.X значение FMath::Atan2(AxisZ.Y, AxisY.Y)
180           Записывает в Result.Y значение FMath::Atan2(AxisX.Z, AxisX.X)
182         Иначе
184           Записывает в Result.X значение FMath::Atan2(-AxisY.Z, AxisZ.Z)
185           Записывает в Result.Y значение 0.0
188       Иначе
188         Если (RotationOrder == ERotationOrder::ZXY)
190           Записывает в Result.X значение FMath::Asin(-FMath::Clamp<double>(AxisY.Z, -1.0, 1.0))
192           Если (FMath::Abs(AxisY.Z) < 1.0 - SMALL_NUMBER)
194             Записывает в Result.Y значение FMath::Atan2(AxisX.Z, AxisZ.Z)
195             Записывает в Result.Z значение FMath::Atan2(AxisY.X, AxisY.Y)
197           Иначе
199             Записывает в Result.Y значение FMath::Atan2(-AxisZ.X, AxisX.X)
200             Записывает в Result.Z значение 0.0
203         Иначе
203           Если (RotationOrder == ERotationOrder::ZYX)
205             Записывает в Result.Y значение FMath::Asin(FMath::Clamp<double>(AxisX.Z, -1.0, 1.0))
207             Если (FMath::Abs(AxisX.Z) < 1.0 - SMALL_NUMBER)
209               Записывает в Result.X значение FMath::Atan2(-AxisY.Z, AxisZ.Z)
210               Записывает в Result.Z значение FMath::Atan2(-AxisX.Y, AxisX.X)
212             Иначе
214               Записывает в Result.X значение FMath::Atan2(AxisZ.Y, AxisY.Y)
215               Записывает в Result.Z значение 0.0
219 Возвращает Result * 180.0 / DOUBLE_PI
```

<a id="sym-1479781"></a>

## HMovieSceneKeyProxy::DECLARE_HIT_PROXY

Source/Runtime/MovieSceneTracks/Public/MovieSceneHitProxy.h, строка 13 · prototype

```
HMovieSceneKeyProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1479782"></a>

## HMovieSceneKeyProxy::HMovieSceneKeyProxy

Source/Runtime/MovieSceneTracks/Public/MovieSceneHitProxy.h, строка 21 · prototype

```
HMovieSceneKeyProxy::HMovieSceneKeyProxy(class UMovieSceneTrack * InTrack,const FTrajectoryKey & InKey)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477450)

<a id="sym-1479783"></a>

## HMovieSceneKeyProxy::GetMouseCursor

Source/Runtime/MovieSceneTracks/Public/MovieSceneHitProxy.h, строка 23 · prototype

```
EMouseCursor::Type HMovieSceneKeyProxy::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477451)

<a id="sym-1479784"></a>

## FMovieSceneMixedAnimationTarget::~FMovieSceneMixedAnimationTarget

Source/Runtime/MovieSceneTracks/Public/MovieSceneMixedAnimationTarget.h, строка 23 · prototype

```
FMovieSceneMixedAnimationTarget::~FMovieSceneMixedAnimationTarget()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1479785"></a>

## GetTypeHash

Source/Runtime/MovieSceneTracks/Public/MovieSceneMixedAnimationTarget.h, строка 25 · function

```
uint32 GetTypeHash(const FMovieSceneMixedAnimationTarget & Target)
```

AST · строки 25–28

```
27 Возвращает GetTypeHash(FMovieSceneMixedAnimationTarget::StaticStruct())
```

<a id="sym-1479786"></a>

## FMovieSceneMixedAnimationTarget::HasFiredWarningForTarget

Source/Runtime/MovieSceneTracks/Public/MovieSceneMixedAnimationTarget.h, строка 30 · function

```
bool FMovieSceneMixedAnimationTarget::HasFiredWarningForTarget() const
```

AST · строки 30–30

```
30 Возвращает bHasFiredWarningForTarget
```

<a id="sym-1479787"></a>

## FMovieSceneMixedAnimationTarget::SetHasFiredWarningForTarget

Source/Runtime/MovieSceneTracks/Public/MovieSceneMixedAnimationTarget.h, строка 32 · function

```
void FMovieSceneMixedAnimationTarget::SetHasFiredWarningForTarget(bool bNewHasFiredState)
```

Выполняет присваивание bHasFiredWarningForTarget из bNewHasFiredState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bHasFiredWarningForTarget значение bNewHasFiredState
```

<a id="sym-1479788"></a>

## FMovieSceneMixedAnimationTarget::GetIcon

Source/Runtime/MovieSceneTracks/Public/MovieSceneMixedAnimationTarget.h, строка 36 · function

```
const FSlateBrush * FMovieSceneMixedAnimationTarget::GetIcon() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-1479789"></a>

## FMovieSceneMixedAnimationTarget::GetShortDisplayName

Source/Runtime/MovieSceneTracks/Public/MovieSceneMixedAnimationTarget.h, строка 39 · function

```
FText FMovieSceneMixedAnimationTarget::GetShortDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneMixedAnimationTarget", "Automatic", "Automatic". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает NSLOCTEXT("MovieSceneMixedAnimationTarget", "Automatic", "Automatic")
```

<a id="sym-1479790"></a>

## HMovieSceneSkeletalAnimationRootHitProxy::DECLARE_HIT_PROXY

Source/Runtime/MovieSceneTracks/Public/MovieSceneSkeletalAnimationRootHitProxy.h, строка 13 · prototype

```
HMovieSceneSkeletalAnimationRootHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1479791"></a>

## HMovieSceneSkeletalAnimationRootHitProxy::HMovieSceneSkeletalAnimationRootHitProxy

Source/Runtime/MovieSceneTracks/Public/MovieSceneSkeletalAnimationRootHitProxy.h, строка 18 · prototype

```
HMovieSceneSkeletalAnimationRootHitProxy::HMovieSceneSkeletalAnimationRootHitProxy(UMovieSceneSkeletalAnimationSection * InSection,USkeletalMeshComponent * InSkelMeshComp)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477453)

<a id="sym-1479792"></a>

## HMovieSceneSkeletalAnimationRootHitProxy::GetMouseCursor

Source/Runtime/MovieSceneTracks/Public/MovieSceneSkeletalAnimationRootHitProxy.h, строка 20 · prototype

```
EMouseCursor::Type HMovieSceneSkeletalAnimationRootHitProxy::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477454)

<a id="sym-1479793"></a>

## UE::MovieScene::TPropertyMatch::SupportsProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 44 · function

```
bool UE::MovieScene::TPropertyMatch::SupportsProperty(const FProperty & InProperty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–47

```
46 Возвращает false
```

<a id="sym-1479794"></a>

## FPerlinNoiseParams::FPerlinNoiseParams

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 69 · prototype

```
FPerlinNoiseParams::FPerlinNoiseParams()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477510)

<a id="sym-1479795"></a>

## FPerlinNoiseParams::FPerlinNoiseParams

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 70 · prototype

```
FPerlinNoiseParams::FPerlinNoiseParams(float InFrequency,double InAmplitude)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477511)

<a id="sym-1479796"></a>

## FPerlinNoiseParams::RandomizeOffset

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 73 · prototype

```
void FPerlinNoiseParams::RandomizeOffset(float InMaxOffset=100.f)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477512)

Комментарий исходника

```
Generates a new random offset between [0, InMaxOffset] and sets it
```

<a id="sym-1479797"></a>

## FMovieSceneCameraShakeComponentData::FMovieSceneCameraShakeComponentData

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 147 · function

```
FMovieSceneCameraShakeComponentData::FMovieSceneCameraShakeComponentData()
```

AST · строки 147–148

```
148 Пустое тело функции.
```

<a id="sym-1479798"></a>

## FMovieSceneCameraShakeComponentData::FMovieSceneCameraShakeComponentData

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 149 · function

```
FMovieSceneCameraShakeComponentData::FMovieSceneCameraShakeComponentData(const FMovieSceneCameraShakeSectionData & InSectionData,const UMovieSceneSection & InSection)
```

AST · строки 149–156

```
150 Инициализирует — : SectionData(InSectionData) , SectionSignature(InSection.GetSignature())
153 Объявляет — const TRange<FFrameNumber> SectionRange = InSection.GetRange();
154 Записывает в SectionStartTime значение SectionRange.HasLowerBound() ? SectionRange.GetLowerBoundValue() : 0
155 Записывает в SectionEndTime значение SectionRange.HasUpperBound() ? SectionRange.GetUpperBoundValue() : FFrameNumber(TNumericLimits<int32>::Max())
```

<a id="sym-1479799"></a>

## UE::MovieScene::FSourceActorReferenceChannel::FSourceActorReferenceChannel

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 219 · function

```
UE::MovieScene::FSourceActorReferenceChannel::FSourceActorReferenceChannel()
```

AST · строки 219–221

```
220 Инициализирует — : Source(nullptr)
221 Пустое тело функции.
```

<a id="sym-1479800"></a>

## UE::MovieScene::FSourceActorReferenceChannel::FSourceActorReferenceChannel

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 223 · function

```
UE::MovieScene::FSourceActorReferenceChannel::FSourceActorReferenceChannel(const FMovieSceneActorReferenceChannel * InSource)
```

AST · строки 223–225

```
224 Инициализирует — : Source(InSource)
225 Пустое тело функции.
```

<a id="sym-1479801"></a>

## UE::MovieScene::FComponentAttachParamsDestination::ResolveAttachment

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 248 · prototype

```
USceneComponent * UE::MovieScene::FComponentAttachParamsDestination::ResolveAttachment(AActor * InParentActor) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477489)

<a id="sym-1479802"></a>

## UE::MovieScene::FComponentAttachParams::ApplyAttach

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 257 · prototype

```
void UE::MovieScene::FComponentAttachParams::ApplyAttach(USceneComponent * NewAttachParent,USceneComponent * ChildComponentToAttach,const FName & SocketName) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477490)

<a id="sym-1479803"></a>

## UE::MovieScene::FComponentDetachParams::ApplyDetach

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 266 · prototype

```
void UE::MovieScene::FComponentDetachParams::ApplyDetach(USceneComponent * NewAttachParent,USceneComponent * ChildComponentToAttach,const FName & SocketName) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477491)

<a id="sym-1479804"></a>

## UE::MovieScene::FFloatPropertyTraits::SupportsProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 299 · function

```
bool UE::MovieScene::FFloatPropertyTraits::SupportsProperty(const FProperty & InProperty)
```

AST · строки 299–302

```
301 Возвращает InProperty.IsA<FFloatProperty>()
```

<a id="sym-1479805"></a>

## UE::MovieScene::FFloatPropertyTraits::CoercePropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 303 · function

```
FIntermediatePropertyValue UE::MovieScene::FFloatPropertyTraits::CoercePropertyValue(const FProperty & InProperty,const FSourcePropertyValue & InPropertyValue)
```

AST · строки 303–307

```
305 Вызывает check(InProperty.IsA<FFloatProperty>())
306 Возвращает FIntermediatePropertyValue::FromValue(double(*InPropertyValue.Cast<float>()))
```

<a id="sym-1479806"></a>

## UE::MovieScene::FFloatPropertyTraits::UnpackChannels

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 308 · function

```
void UE::MovieScene::FFloatPropertyTraits::UnpackChannels(float InValue,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 308–311

```
310 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneFloatChannel>(InValue, 0), NAME_None))
```

<a id="sym-1479807"></a>

## UE::MovieScene::FFloatPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 313 · function

```
void UE::MovieScene::FFloatPropertyTraits::GetObjectPropertyValue(const UObject * InObject,const FCustomPropertyAccessor & BaseCustomAccessor,double & OutValue)
```

AST · строки 313–318

```
315 Объявляет — const TCustomPropertyAccessor<FFloatPropertyTraits>& CustomAccessor = static_cast<const TCustomPropertyAccessor<FFloatPropertyTraits>&>(BaseCustomAccessor);
316 Объявляет — const float GetterValue = (*CustomAccessor.Functions.Getter)(InObject);
317 Записывает в OutValue значение (double)GetterValue
```

<a id="sym-1479808"></a>

## UE::MovieScene::FFloatPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 319 · function

```
void UE::MovieScene::FFloatPropertyTraits::GetObjectPropertyValue(const UObject * InObject,uint16 PropertyOffset,double & OutValue)
```

AST · строки 319–324

```
321 Объявляет — float Value;
322 Вызывает FloatTraitsImpl::GetObjectPropertyValue(InObject, PropertyOffset, Value)
323 Записывает в OutValue значение (double)Value
```

<a id="sym-1479809"></a>

## UE::MovieScene::FFloatPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 325 · function

```
void UE::MovieScene::FFloatPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FTrackInstancePropertyBindings * PropertyBindings,double & OutValue)
```

AST · строки 325–330

```
327 Объявляет — float Value;
328 Вызывает FloatTraitsImpl::GetObjectPropertyValue(InObject, PropertyBindings, Value)
329 Записывает в OutValue значение (double)Value
```

<a id="sym-1479810"></a>

## UE::MovieScene::FFloatPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 331 · function

```
void UE::MovieScene::FFloatPropertyTraits::GetObjectPropertyValue(const UObject * InObject,const FName & PropertyPath,double & OutValue)
```

AST · строки 331–336

```
333 Объявляет — float Value;
334 Вызывает FloatTraitsImpl::GetObjectPropertyValue(InObject, PropertyPath, Value)
335 Записывает в OutValue значение (double)Value
```

<a id="sym-1479811"></a>

## UE::MovieScene::FFloatPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 338 · function

```
void UE::MovieScene::FFloatPropertyTraits::SetObjectPropertyValue(UObject * InObject,const FCustomPropertyAccessor & BaseCustomAccessor,double InValue)
```

AST · строки 338–343

```
340 Объявляет — const TCustomPropertyAccessor<FFloatPropertyTraits>& CustomAccessor = static_cast<const TCustomPropertyAccessor<FFloatPropertyTraits>&>(BaseCustomAccessor);
341 Объявляет — const float SetterValue = (float)InValue;
342 Вызывает (*CustomAccessor.Functions.Setter)(InObject, SetterValue)
```

<a id="sym-1479812"></a>

## UE::MovieScene::FFloatPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 344 · function

```
void UE::MovieScene::FFloatPropertyTraits::SetObjectPropertyValue(UObject * InObject,uint16 PropertyOffset,double InValue)
```

AST · строки 344–348

```
346 Объявляет — const float SetterValue = (float)InValue;
347 Вызывает FloatTraitsImpl::SetObjectPropertyValue(InObject, PropertyOffset, SetterValue)
```

<a id="sym-1479813"></a>

## UE::MovieScene::FFloatPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 349 · function

```
void UE::MovieScene::FFloatPropertyTraits::SetObjectPropertyValue(UObject * InObject,FTrackInstancePropertyBindings * PropertyBindings,double InValue)
```

AST · строки 349–353

```
351 Объявляет — const float SetterValue = (float)InValue;
352 Вызывает FloatTraitsImpl::SetObjectPropertyValue(InObject, PropertyBindings, SetterValue)
```

<a id="sym-1479814"></a>

## UE::MovieScene::FBoolPropertyTraits::SupportsProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 369 · function

```
bool UE::MovieScene::FBoolPropertyTraits::SupportsProperty(const FProperty & InProperty)
```

AST · строки 369–372

```
371 Возвращает InProperty.IsA<FBoolProperty>()
```

<a id="sym-1479815"></a>

## UE::MovieScene::FBoolPropertyTraits::CoercePropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 373 · function

```
FIntermediatePropertyValue UE::MovieScene::FBoolPropertyTraits::CoercePropertyValue(const FProperty & InProperty,const FSourcePropertyValue & InPropertyValue)
```

AST · строки 373–376

```
375 Возвращает FIntermediatePropertyValue::FromValue(*InPropertyValue.Cast<bool>())
```

<a id="sym-1479816"></a>

## UE::MovieScene::FBoolPropertyTraits::UnpackChannels

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 377 · function

```
void UE::MovieScene::FBoolPropertyTraits::UnpackChannels(bool bInValue,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 377–380

```
379 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneBoolChannel>(bInValue, 0), NAME_None))
```

<a id="sym-1479817"></a>

## UE::MovieScene::FBoolPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 383 · function

```
void UE::MovieScene::FBoolPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FBoolMetaData MetaData,const FCustomPropertyAccessor & BaseCustomAccessor,bool & OutValue)
```

AST · строки 383–387

```
385 Объявляет — const TCustomPropertyAccessor<FBoolPropertyTraits>& CustomAccessor = static_cast<const TCustomPropertyAccessor<FBoolPropertyTraits>&>(BaseCustomAccessor);
386 Записывает в OutValue значение (*CustomAccessor.Functions.Getter)(InObject, MetaData)
```

<a id="sym-1479818"></a>

## UE::MovieScene::FBoolPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 388 · function

```
void UE::MovieScene::FBoolPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FBoolMetaData MetaData,uint16 PropertyOffset,bool & OutValue)
```

AST · строки 388–399

```
390 Объявляет — const void* PropertyAddress = reinterpret_cast<const uint8*>(InObject) + PropertyOffset;
391 Выбор ветви — switch(MetaData.BitFieldSize)
393   Ветка 0
393     Записывает в OutValue значение (*reinterpret_cast<const bool *>(PropertyAddress))
393     Завершает вызов без значения
394   Ветка 1
394     Записывает в OutValue значение (*reinterpret_cast<const uint8 *>(PropertyAddress) & (uint8 (1u) << MetaData.BitIndex))
394     Завершает вызов без значения
395   Ветка 2
395     Записывает в OutValue значение (*reinterpret_cast<const uint16*>(PropertyAddress) & (uint16(1u) << MetaData.BitIndex))
395     Завершает вызов без значения
396   Ветка 4
396     Записывает в OutValue значение (*reinterpret_cast<const uint32*>(PropertyAddress) & (uint32(1u) << MetaData.BitIndex))
396     Завершает вызов без значения
397   Ветка 8
397     Записывает в OutValue значение (*reinterpret_cast<const uint64*>(PropertyAddress) & (uint64(1u) << MetaData.BitIndex))
397     Завершает вызов без значения
```

<a id="sym-1479819"></a>

## UE::MovieScene::FBoolPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 400 · function

```
void UE::MovieScene::FBoolPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FBoolMetaData MetaData,FTrackInstancePropertyBindings * PropertyBindings,bool & OutValue)
```

AST · строки 400–403

```
402 Записывает в OutValue значение PropertyBindings->GetCurrentValue<bool>(*InObject)
```

<a id="sym-1479820"></a>

## UE::MovieScene::FBoolPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 404 · function

```
void UE::MovieScene::FBoolPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FBoolMetaData MetaData,const FName & PropertyPath,bool & OutValue)
```

AST · строки 404–411

```
406 Объявляет — TOptional<bool> Property = FTrackInstancePropertyBindings::StaticValue<bool>(InObject, *PropertyPath.ToString());
407 Если (Property)
409   Записывает в OutValue значение MoveTemp(Property.GetValue())
```

<a id="sym-1479821"></a>

## UE::MovieScene::FBoolPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 414 · function

```
void UE::MovieScene::FBoolPropertyTraits::SetObjectPropertyValue(UObject * InObject,FBoolMetaData MetaData,const FCustomPropertyAccessor & BaseCustomAccessor,bool InValue)
```

AST · строки 414–418

```
416 Объявляет — const TCustomPropertyAccessor<FBoolPropertyTraits>& CustomAccessor = static_cast<const TCustomPropertyAccessor<FBoolPropertyTraits>&>(BaseCustomAccessor);
417 Вызывает (*CustomAccessor.Functions.Setter)(InObject, MetaData, InValue)
```

<a id="sym-1479822"></a>

## UE::MovieScene::FBoolPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 419 · function

```
void UE::MovieScene::FBoolPropertyTraits::SetObjectPropertyValue(UObject * InObject,FBoolMetaData MetaData,uint16 PropertyOffset,bool InValue)
```

AST · строки 419–435

```
421 Объявляет — void* PropertyAddress = reinterpret_cast<uint8*>(InObject) + PropertyOffset;
427 Выбор ветви — switch(MetaData.BitFieldSize)
429   Ветка 0
429     Записывает в *reinterpret_cast<bool *>(PropertyAddress) значение InValue
429     Завершает вызов без значения
430   Ветка 1
430     Записывает в *reinterpret_cast<uint8 *>(PropertyAddress) значение (*reinterpret_cast<uint8 *>(PropertyAddress) & ~(uint8 (1u) << MetaData.BitIndex)) | (uint8 (InValue) << MetaData.BitIndex)
430     Завершает вызов без значения
431   Ветка 2
431     Записывает в *reinterpret_cast<uint16*>(PropertyAddress) значение (*reinterpret_cast<uint16*>(PropertyAddress) & ~(uint16(1u) << MetaData.BitIndex)) | (uint16(InValue) << MetaData.BitIndex)
431     Завершает вызов без значения
432   Ветка 4
432     Записывает в *reinterpret_cast<uint32*>(PropertyAddress) значение (*reinterpret_cast<uint32*>(PropertyAddress) & ~(uint32(1u) << MetaData.BitIndex)) | (uint32(InValue) << MetaData.BitIndex)
432     Завершает вызов без значения
433   Ветка 8
433     Записывает в *reinterpret_cast<uint64*>(PropertyAddress) значение (*reinterpret_cast<uint64*>(PropertyAddress) & ~(uint64(1u) << MetaData.BitIndex)) | (uint64(InValue) << MetaData.BitIndex)
433     Завершает вызов без значения
```

<a id="sym-1479823"></a>

## UE::MovieScene::FBoolPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 436 · function

```
void UE::MovieScene::FBoolPropertyTraits::SetObjectPropertyValue(UObject * InObject,FBoolMetaData MetaData,FTrackInstancePropertyBindings * PropertyBindings,bool InValue)
```

AST · строки 436–439

```
438 Вызывает PropertyBindings->CallFunction<bool>(*InObject, InValue)
```

<a id="sym-1479824"></a>

## UE::MovieScene::FObjectPropertyTraits::SupportsProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 457 · function

```
bool UE::MovieScene::FObjectPropertyTraits::SupportsProperty(const FProperty & InProperty)
```

AST · строки 457–460

```
459 Возвращает InProperty.IsA<FObjectPropertyBase>()
```

<a id="sym-1479825"></a>

## UE::MovieScene::FObjectPropertyTraits::CoercePropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 461 · function

```
FIntermediatePropertyValue UE::MovieScene::FObjectPropertyTraits::CoercePropertyValue(const FProperty & InProperty,const FSourcePropertyValue & InPropertyValue)
```

AST · строки 461–464

```
463 Возвращает FIntermediatePropertyValue::FromValue(FObjectComponent::Weak(*InPropertyValue.Cast<UObject*>()))
```

<a id="sym-1479826"></a>

## UE::MovieScene::FObjectPropertyTraits::UnpackChannels

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 465 · function

```
void UE::MovieScene::FObjectPropertyTraits::UnpackChannels(const FObjectComponent & InValue,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 465–469

```
467 Объявляет — FMovieSceneObjectPathChannelKeyValue ChannelValue = InValue.GetObject();
468 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneObjectPathChannel>(ChannelValue, 0), NAME_None))
```

<a id="sym-1479827"></a>

## UE::MovieScene::FObjectPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 471 · function

```
void UE::MovieScene::FObjectPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FObjectMetadata ObjectMetadata,const FCustomPropertyAccessor & BaseCustomAccessor,FObjectComponent & OutValue)
```

AST · строки 471–475

```
473 Объявляет — const TCustomPropertyAccessor<FObjectPropertyTraits>& CustomAccessor = static_cast<const TCustomPropertyAccessor<FObjectPropertyTraits>&>(BaseCustomAccessor);
474 Записывает в OutValue значение (*CustomAccessor.Functions.Getter)(InObject, ObjectMetadata)
```

<a id="sym-1479828"></a>

## UE::MovieScene::FObjectPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 476 · function

```
void UE::MovieScene::FObjectPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FObjectMetadata ObjectMetadata,uint16 PropertyOffset,FObjectComponent & OutValue)
```

Передаёт управление ObjectTraitsImpl::GetObjectPropertyValue с аргументами InObject, PropertyOffset, OutValue. Сам вызов записан как отдельная инструкция.

AST · строки 476–479

```
478 Вызывает ObjectTraitsImpl::GetObjectPropertyValue(InObject, PropertyOffset, OutValue)
```

<a id="sym-1479829"></a>

## UE::MovieScene::FObjectPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 480 · function

```
void UE::MovieScene::FObjectPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FObjectMetadata ObjectMetadata,FTrackInstancePropertyBindings * PropertyBindings,FObjectComponent & OutValue)
```

Передаёт управление ObjectTraitsImpl::GetObjectPropertyValue с аргументами InObject, PropertyBindings, OutValue. Сам вызов записан как отдельная инструкция.

AST · строки 480–483

```
482 Вызывает ObjectTraitsImpl::GetObjectPropertyValue(InObject, PropertyBindings, OutValue)
```

<a id="sym-1479830"></a>

## UE::MovieScene::FObjectPropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 484 · function

```
void UE::MovieScene::FObjectPropertyTraits::GetObjectPropertyValue(const UObject * InObject,FObjectMetadata ObjectMetadata,const FName & PropertyPath,StorageType & OutValue)
```

Передаёт управление ObjectTraitsImpl::GetObjectPropertyValue с аргументами InObject, PropertyPath, OutValue. Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает ObjectTraitsImpl::GetObjectPropertyValue(InObject, PropertyPath, OutValue)
```

<a id="sym-1479831"></a>

## UE::MovieScene::FObjectPropertyTraits::CanAssignValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 489 · function

```
bool UE::MovieScene::FObjectPropertyTraits::CanAssignValue(const FObjectMetadata & ObjectMetadata,UObject * DesiredValue)
```

AST · строки 489–504

```
491 Если (!ObjectMetadata.ObjectClass)
493   Возвращает false
495 Иначе
495   Если (!DesiredValue)
497     Возвращает ObjectMetadata.bAllowsClear
499   Иначе
499     Если (DesiredValue->GetClass() != nullptr)
501       Возвращает DesiredValue->GetClass()->IsChildOf(ObjectMetadata.ObjectClass)
503 Возвращает false
```

<a id="sym-1479832"></a>

## UE::MovieScene::FObjectPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 506 · function

```
void UE::MovieScene::FObjectPropertyTraits::SetObjectPropertyValue(UObject * InObject,FObjectMetadata ObjectMetadata,const FCustomPropertyAccessor & BaseCustomAccessor,const FObjectComponent & InValue)
```

AST · строки 506–510

```
508 Объявляет — const TCustomPropertyAccessor<FObjectPropertyTraits>& CustomAccessor = static_cast<const TCustomPropertyAccessor<FObjectPropertyTraits>&>(BaseCustomAccessor);
509 Вызывает (*CustomAccessor.Functions.Setter)(InObject, ObjectMetadata, InValue)
```

<a id="sym-1479833"></a>

## UE::MovieScene::FObjectPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 511 · function

```
void UE::MovieScene::FObjectPropertyTraits::SetObjectPropertyValue(UObject * InObject,FObjectMetadata ObjectMetadata,uint16 PropertyOffset,const FObjectComponent & InValue)
```

AST · строки 511–517

```
513 Если (CanAssignValue(ObjectMetadata, InValue.GetObject()))
515   Вызывает ObjectTraitsImpl::SetObjectPropertyValue(InObject, PropertyOffset, InValue)
```

<a id="sym-1479834"></a>

## UE::MovieScene::FObjectPropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 518 · function

```
void UE::MovieScene::FObjectPropertyTraits::SetObjectPropertyValue(UObject * InObject,FObjectMetadata ObjectMetadata,FTrackInstancePropertyBindings * PropertyBindings,const FObjectComponent & InValue)
```

AST · строки 518–524

```
520 Если (CanAssignValue(ObjectMetadata, InValue.GetObject()))
522   Вызывает ObjectTraitsImpl::SetObjectPropertyValue(InObject, PropertyBindings, InValue)
```

<a id="sym-1479835"></a>

## UE::MovieScene::FActorReferencePropertyTraits::SupportsProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 542 · function

```
bool UE::MovieScene::FActorReferencePropertyTraits::SupportsProperty(const FProperty & InProperty)
```

AST · строки 542–553

```
544 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(&InProperty))
546   Возвращает ObjectProperty->PropertyClass->IsChildOf<AActor>()
548 Иначе
548   Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(&InProperty))
550     Возвращает SoftObjectProperty->PropertyClass->IsChildOf<AActor>()
552 Возвращает false
```

<a id="sym-1479836"></a>

## UE::MovieScene::FActorReferencePropertyTraits::CoercePropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 554 · function

```
FIntermediatePropertyValue UE::MovieScene::FActorReferencePropertyTraits::CoercePropertyValue(const FProperty & InProperty,const FSourcePropertyValue & InPropertyValue)
```

AST · строки 554–562

```
559 Объявляет — FActorReferenceComponent ComponentData;
560 Записывает в ComponentData.WeakActor значение *InPropertyValue.Cast<AActor*>()
561 Возвращает FIntermediatePropertyValue::FromValue(ComponentData)
```

<a id="sym-1479837"></a>

## UE::MovieScene::FActorReferencePropertyTraits::UnpackChannels

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 563 · function

```
void UE::MovieScene::FActorReferencePropertyTraits::UnpackChannels(const FActorReferenceComponent & InValue,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 563–570

```
567 Объявляет — FMovieSceneActorReferenceKey ChannelValue;
568 Записывает в ChannelValue.Object значение InValue.ObjectBindingID
569 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneActorReferenceChannel>(ChannelValue, 0), NAME_None))
```

<a id="sym-1479838"></a>

## UE::MovieScene::FActorReferencePropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 572 · function

```
void UE::MovieScene::FActorReferencePropertyTraits::GetObjectPropertyValue(const UObject * InObject,FActorReferenceMetaData MetaData,const FCustomPropertyAccessor & BaseCustomAccessor,FActorReferenceComponent & OutValue)
```

AST · строки 572–576

```
574 Объявляет — const TCustomPropertyAccessor<FActorReferencePropertyTraits>& CustomAccessor = static_cast<const TCustomPropertyAccessor<FActorReferencePropertyTraits>&>(BaseCustomAccessor);
575 Записывает в OutValue значение (*CustomAccessor.Functions.Getter)(InObject, MetaData)
```

<a id="sym-1479839"></a>

## UE::MovieScene::FActorReferencePropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 577 · function

```
void UE::MovieScene::FActorReferencePropertyTraits::GetObjectPropertyValue(const UObject * InObject,FActorReferenceMetaData MetaData,uint16 PropertyOffset,FActorReferenceComponent & OutValue)
```

AST · строки 577–588

```
579 Выбор ветви — switch (MetaData.Type)
581   Ветка EActorReferenceType::ObjectPointer
582     Вызывает ObjectPointerTraitsImpl::GetObjectPropertyValue(InObject, PropertyOffset, OutValue)
583     Выходит из ближайшего цикла или switch — break;
584   Ветка EActorReferenceType::SoftObjectPointer
585     Вызывает SoftObjectPointerTraitsImpl::GetObjectPropertyValue(InObject, PropertyOffset, OutValue)
586     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1479840"></a>

## UE::MovieScene::FActorReferencePropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 589 · function

```
void UE::MovieScene::FActorReferencePropertyTraits::GetObjectPropertyValue(const UObject * InObject,FActorReferenceMetaData MetaData,FTrackInstancePropertyBindings * PropertyBindings,FActorReferenceComponent & OutValue)
```

AST · строки 589–600

```
591 Выбор ветви — switch (MetaData.Type)
593   Ветка EActorReferenceType::ObjectPointer
594     Вызывает ObjectPointerTraitsImpl::GetObjectPropertyValue(InObject, PropertyBindings, OutValue)
595     Выходит из ближайшего цикла или switch — break;
596   Ветка EActorReferenceType::SoftObjectPointer
597     Вызывает SoftObjectPointerTraitsImpl::GetObjectPropertyValue(InObject, PropertyBindings, OutValue)
598     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1479841"></a>

## UE::MovieScene::FActorReferencePropertyTraits::GetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 601 · function

```
void UE::MovieScene::FActorReferencePropertyTraits::GetObjectPropertyValue(const UObject * InObject,FActorReferenceMetaData MetaData,const FName & PropertyPath,StorageType & OutValue)
```

AST · строки 601–612

```
603 Выбор ветви — switch (MetaData.Type)
605   Ветка EActorReferenceType::ObjectPointer
606     Вызывает ObjectPointerTraitsImpl::GetObjectPropertyValue(InObject, PropertyPath, OutValue)
607     Выходит из ближайшего цикла или switch — break;
608   Ветка EActorReferenceType::SoftObjectPointer
609     Вызывает SoftObjectPointerTraitsImpl::GetObjectPropertyValue(InObject, PropertyPath, OutValue)
610     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1479842"></a>

## UE::MovieScene::FActorReferencePropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 614 · function

```
void UE::MovieScene::FActorReferencePropertyTraits::SetObjectPropertyValue(UObject * InObject,FActorReferenceMetaData MetaData,const FCustomPropertyAccessor & BaseCustomAccessor,const FActorReferenceComponent & InValue)
```

AST · строки 614–618

```
616 Объявляет — const TCustomPropertyAccessor<FActorReferencePropertyTraits>& CustomAccessor = static_cast<const TCustomPropertyAccessor<FActorReferencePropertyTraits>&>(BaseCustomAccessor);
617 Вызывает (*CustomAccessor.Functions.Setter)(InObject, MetaData, InValue)
```

<a id="sym-1479843"></a>

## UE::MovieScene::FActorReferencePropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 619 · function

```
void UE::MovieScene::FActorReferencePropertyTraits::SetObjectPropertyValue(UObject * InObject,FActorReferenceMetaData MetaData,uint16 PropertyOffset,const FActorReferenceComponent & InValue)
```

AST · строки 619–630

```
621 Выбор ветви — switch (MetaData.Type)
623   Ветка EActorReferenceType::ObjectPointer
624     Вызывает ObjectPointerTraitsImpl::SetObjectPropertyValue(InObject, PropertyOffset, InValue)
625     Выходит из ближайшего цикла или switch — break;
626   Ветка EActorReferenceType::SoftObjectPointer
627     Вызывает SoftObjectPointerTraitsImpl::SetObjectPropertyValue(InObject, PropertyOffset, InValue)
628     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1479844"></a>

## UE::MovieScene::FActorReferencePropertyTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 631 · function

```
void UE::MovieScene::FActorReferencePropertyTraits::SetObjectPropertyValue(UObject * InObject,FActorReferenceMetaData MetaData,FTrackInstancePropertyBindings * PropertyBindings,const FActorReferenceComponent & InValue)
```

AST · строки 631–642

```
633 Выбор ветви — switch (MetaData.Type)
635   Ветка EActorReferenceType::ObjectPointer
636     Вызывает ObjectPointerTraitsImpl::SetObjectPropertyValue(InObject, PropertyBindings, InValue)
637     Выходит из ближайшего цикла или switch — break;
638   Ветка EActorReferenceType::SoftObjectPointer
639     Вызывает SoftObjectPointerTraitsImpl::SetObjectPropertyValue(InObject, PropertyBindings, InValue)
640     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1479845"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::~FMovieSceneTracksComponentTypes

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 671 · prototype

```
UE::MovieScene::FMovieSceneTracksComponentTypes::~FMovieSceneTracksComponentTypes()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477507)

<a id="sym-1479846"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::FObjectPropertyRegistration::Add

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 759 · function

```
void UE::MovieScene::FMovieSceneTracksComponentTypes::FObjectPropertyRegistration::Add(UClass * ClassType,FName PropertyName,GetterFunc Getter,SetterFunc Setter)
```

AST · строки 759–762

```
761 Вызывает TCustomPropertyRegistration<FObjectPropertyTraits>::Add(ClassType, PropertyName, Getter, Setter)
```

<a id="sym-1479847"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::FObjectPropertyRegistration::Add

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 764 · function

```
void UE::MovieScene::FMovieSceneTracksComponentTypes::FObjectPropertyRegistration::Add(UClass * ClassType,FName PropertyName,GetterFunc Getter,SetterFunc Setter,FMetaData InMetaData)
```

AST · строки 764–769

```
766 Объявляет — int32 CustomIndex = CustomAccessors.Num();
767 Вызывает TCustomPropertyRegistration<FObjectPropertyTraits>::Add(ClassType, PropertyName, Getter, Setter)
768 Вызывает MetaData.Add(CustomIndex, InMetaData)
```

<a id="sym-1479848"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::FActorReferencePropertyRegistration::Add

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 781 · function

```
void UE::MovieScene::FMovieSceneTracksComponentTypes::FActorReferencePropertyRegistration::Add(UClass * ClassType,FName PropertyName,GetterFunc Getter,SetterFunc Setter)
```

AST · строки 781–784

```
783 Вызывает TCustomPropertyRegistration<FActorReferencePropertyTraits>::Add(ClassType, PropertyName, Getter, Setter)
```

<a id="sym-1479849"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::FActorReferencePropertyRegistration::Add

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 786 · function

```
void UE::MovieScene::FMovieSceneTracksComponentTypes::FActorReferencePropertyRegistration::Add(UClass * ClassType,FName PropertyName,GetterFunc Getter,SetterFunc Setter,FMetaData InMetaData)
```

AST · строки 786–791

```
788 Объявляет — int32 CustomIndex = CustomAccessors.Num();
789 Вызывает TCustomPropertyRegistration<FActorReferencePropertyTraits>::Add(ClassType, PropertyName, Getter, Setter)
790 Вызывает MetaData.Add(CustomIndex, InMetaData)
```

<a id="sym-1479850"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::Destroy

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 827 · prototype

```
void UE::MovieScene::FMovieSceneTracksComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477508)

<a id="sym-1479851"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::Get

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 829 · prototype

```
FMovieSceneTracksComponentTypes * UE::MovieScene::FMovieSceneTracksComponentTypes::Get()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477509)

<a id="sym-1479852"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::FMovieSceneTracksComponentTypes

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksComponentTypes.h, строка 832 · prototype

```
UE::MovieScene::FMovieSceneTracksComponentTypes::FMovieSceneTracksComponentTypes()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477506)

<a id="sym-1479853"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 21 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(uint8 Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477610)

<a id="sym-1479854"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 22 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(int64 Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477611)

<a id="sym-1479855"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 23 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(double Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477612)

<a id="sym-1479856"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 24 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(float Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477613)

<a id="sym-1479857"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 25 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(const FString & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477614)

<a id="sym-1479858"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 26 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(const FText & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477615)

<a id="sym-1479859"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 27 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(const FRotator & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477616)

<a id="sym-1479860"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 28 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(const FFloatIntermediateVector & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477617)

<a id="sym-1479861"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 29 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(const FDoubleIntermediateVector & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477618)

<a id="sym-1479862"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 30 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(const FIntermediateColor & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477619)

<a id="sym-1479863"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTraits.h, строка 31 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(const FIntermediate3DTransform & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477620)

<a id="sym-1479864"></a>

## UE::MovieScene::FFloatIntermediateVector::FFloatIntermediateVector

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 36 · function

```
UE::MovieScene::FFloatIntermediateVector::FFloatIntermediateVector()
```

AST · строки 36–38

```
37 Инициализирует — : X(0), Y(0), Z(0), W(0)
38 Пустое тело функции.
```

<a id="sym-1479865"></a>

## UE::MovieScene::FFloatIntermediateVector::FFloatIntermediateVector

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 40 · function

```
UE::MovieScene::FFloatIntermediateVector::FFloatIntermediateVector(double InX,double InY)
```

AST · строки 40–42

```
41 Инициализирует — : X(InX), Y(InY), Z(0), W(0)
42 Пустое тело функции.
```

<a id="sym-1479866"></a>

## UE::MovieScene::FFloatIntermediateVector::FFloatIntermediateVector

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 44 · function

```
UE::MovieScene::FFloatIntermediateVector::FFloatIntermediateVector(double InX,double InY,double InZ)
```

AST · строки 44–46

```
45 Инициализирует — : X(InX), Y(InY), Z(InZ), W(0)
46 Пустое тело функции.
```

<a id="sym-1479867"></a>

## UE::MovieScene::FFloatIntermediateVector::FFloatIntermediateVector

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 48 · function

```
UE::MovieScene::FFloatIntermediateVector::FFloatIntermediateVector(double InX,double InY,double InZ,double InW)
```

AST · строки 48–50

```
49 Инициализирует — : X(InX), Y(InY), Z(InZ), W(InW)
50 Пустое тело функции.
```

<a id="sym-1479868"></a>

## UE::MovieScene::FFloatIntermediateVector::AsVector2f

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 52 · function

```
FVector2f UE::MovieScene::FFloatIntermediateVector::AsVector2f() const
```

AST · строки 52–55

```
54 Возвращает FVector2f(static_cast<float>(X), static_cast<float>(Y))
```

<a id="sym-1479869"></a>

## UE::MovieScene::FFloatIntermediateVector::AsVector2d

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 56 · function

```
FVector2d UE::MovieScene::FFloatIntermediateVector::AsVector2d() const
```

Возвращает результат FVector2d с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FVector2d(X, Y)
```

<a id="sym-1479870"></a>

## UE::MovieScene::FFloatIntermediateVector::AsVector3f

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 61 · function

```
FVector3f UE::MovieScene::FFloatIntermediateVector::AsVector3f() const
```

AST · строки 61–64

```
63 Возвращает FVector3f(static_cast<float>(X), static_cast<float>(Y), static_cast<float>(Z))
```

<a id="sym-1479871"></a>

## UE::MovieScene::FFloatIntermediateVector::AsVector3d

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 65 · function

```
FVector3d UE::MovieScene::FFloatIntermediateVector::AsVector3d() const
```

Возвращает результат FVector3d с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FVector3d(X, Y, Z)
```

<a id="sym-1479872"></a>

## UE::MovieScene::FFloatIntermediateVector::AsVector4f

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 70 · function

```
FVector4f UE::MovieScene::FFloatIntermediateVector::AsVector4f() const
```

AST · строки 70–73

```
72 Возвращает FVector4f(static_cast<float>(X), static_cast<float>(Y), static_cast<float>(Z), static_cast<float>(W))
```

<a id="sym-1479873"></a>

## UE::MovieScene::FFloatIntermediateVector::AsVector4d

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 74 · function

```
FVector4d UE::MovieScene::FFloatIntermediateVector::AsVector4d() const
```

Возвращает результат FVector4d с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FVector4d(X, Y, Z, W)
```

<a id="sym-1479874"></a>

## UE::MovieScene::FDoubleIntermediateVector::FDoubleIntermediateVector

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 84 · function

```
UE::MovieScene::FDoubleIntermediateVector::FDoubleIntermediateVector()
```

AST · строки 84–86

```
85 Инициализирует — : X(0), Y(0), Z(0), W(0)
86 Пустое тело функции.
```

<a id="sym-1479875"></a>

## UE::MovieScene::FDoubleIntermediateVector::FDoubleIntermediateVector

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 88 · function

```
UE::MovieScene::FDoubleIntermediateVector::FDoubleIntermediateVector(double InX,double InY)
```

AST · строки 88–90

```
89 Инициализирует — : X(InX), Y(InY), Z(0), W(0)
90 Пустое тело функции.
```

<a id="sym-1479876"></a>

## UE::MovieScene::FDoubleIntermediateVector::FDoubleIntermediateVector

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 92 · function

```
UE::MovieScene::FDoubleIntermediateVector::FDoubleIntermediateVector(double InX,double InY,double InZ)
```

AST · строки 92–94

```
93 Инициализирует — : X(InX), Y(InY), Z(InZ), W(0)
94 Пустое тело функции.
```

<a id="sym-1479877"></a>

## UE::MovieScene::FDoubleIntermediateVector::FDoubleIntermediateVector

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 96 · function

```
UE::MovieScene::FDoubleIntermediateVector::FDoubleIntermediateVector(double InX,double InY,double InZ,double InW)
```

AST · строки 96–98

```
97 Инициализирует — : X(InX), Y(InY), Z(InZ), W(InW)
98 Пустое тело функции.
```

<a id="sym-1479878"></a>

## UE::MovieScene::FIntermediateColor::FIntermediateColor

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 120 · function

```
UE::MovieScene::FIntermediateColor::FIntermediateColor()
```

AST · строки 120–122

```
121 Инициализирует — : R(0.f), G(0.f), B(0.f), A(0.f)
122 Пустое тело функции.
```

<a id="sym-1479879"></a>

## UE::MovieScene::FIntermediateColor::FIntermediateColor

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 124 · function

```
UE::MovieScene::FIntermediateColor::FIntermediateColor(double InR,double InG,double InB,double InA)
```

AST · строки 124–126

```
125 Инициализирует — : R(InR), G(InG), B(InB), A(InA)
126 Пустое тело функции.
```

<a id="sym-1479880"></a>

## UE::MovieScene::FIntermediateColor::FIntermediateColor

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 127 · function

```
UE::MovieScene::FIntermediateColor::FIntermediateColor(const FLinearColor & InColor)
```

AST · строки 127–129

```
128 Инициализирует — : R(InColor.R), G(InColor.G), B(InColor.B), A(InColor.A)
129 Пустое тело функции.
```

<a id="sym-1479881"></a>

## UE::MovieScene::FIntermediateColor::FIntermediateColor

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 130 · function

```
UE::MovieScene::FIntermediateColor::FIntermediateColor(const FColor & InColor)
```

AST · строки 130–137

```
132 Объявляет — FLinearColor NewColor = FLinearColor::FromSRGBColor(InColor);
133 Записывает в R значение NewColor.R
134 Записывает в G значение NewColor.G
135 Записывает в B значение NewColor.B
136 Записывает в A значение NewColor.A
```

<a id="sym-1479882"></a>

## UE::MovieScene::FIntermediateColor::FIntermediateColor

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 139 · function

```
UE::MovieScene::FIntermediateColor::FIntermediateColor(const FSlateColor & InSlateColor)
```

AST · строки 139–146

```
141 Объявляет — FLinearColor SpecifiedColor = InSlateColor.GetSpecifiedColor();
142 Записывает в R значение SpecifiedColor.R
143 Записывает в G значение SpecifiedColor.G
144 Записывает в B значение SpecifiedColor.B
145 Записывает в A значение SpecifiedColor.A
```

<a id="sym-1479883"></a>

## UE::MovieScene::FIntermediateColor::operator []

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 148 · function

```
double UE::MovieScene::FIntermediateColor::operator [](int32 Index) const
```

AST · строки 148–152

```
150 Вызывает check(Index >= 0 && Index <= 3)
151 Возвращает (&R)[Index]
```

<a id="sym-1479884"></a>

## UE::MovieScene::FIntermediateColor::GetColor

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 154 · function

```
FColor UE::MovieScene::FIntermediateColor::GetColor() const
```

AST · строки 154–159

```
156 Объявляет — const bool bConvertBackToSRgb = true;
157 Объявляет — const FColor SRgbColor = GetLinearColor().ToFColor(bConvertBackToSRgb);
158 Возвращает SRgbColor
```

<a id="sym-1479885"></a>

## UE::MovieScene::FIntermediateColor::GetLinearColor

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 161 · function

```
FLinearColor UE::MovieScene::FIntermediateColor::GetLinearColor() const
```

AST · строки 161–164

```
163 Возвращает FLinearColor(static_cast<float>(R), static_cast<float>(G), static_cast<float>(B), static_cast<float>(A))
```

<a id="sym-1479886"></a>

## UE::MovieScene::FIntermediateColor::GetSlateColor

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 166 · function

```
FSlateColor UE::MovieScene::FIntermediateColor::GetSlateColor() const
```

AST · строки 166–169

```
168 Возвращает FSlateColor(GetLinearColor())
```

<a id="sym-1479887"></a>

## UE::MovieScene::FIntermediate3DTransform::FIntermediate3DTransform

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 180 · function

```
UE::MovieScene::FIntermediate3DTransform::FIntermediate3DTransform()
```

AST · строки 180–182

```
181 Инициализирует — : T_X(0.), T_Y(0.), T_Z(0.), R_X(0.), R_Y(0.), R_Z(0.), S_X(0.), S_Y(0.), S_Z(0.)
182 Пустое тело функции.
```

<a id="sym-1479888"></a>

## UE::MovieScene::FIntermediate3DTransform::FIntermediate3DTransform

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 184 · function

```
UE::MovieScene::FIntermediate3DTransform::FIntermediate3DTransform(double InT_X,double InT_Y,double InT_Z,double InR_X,double InR_Y,double InR_Z,double InS_X,double InS_Y,double InS_Z)
```

AST · строки 184–187

```
186 Инициализирует — : T_X(InT_X), T_Y(InT_Y), T_Z(InT_Z), R_X(InR_X), R_Y(InR_Y), R_Z(InR_Z), S_X(InS_X), S_Y(InS_Y), S_Z(InS_Z)
187 Пустое тело функции.
```

<a id="sym-1479889"></a>

## UE::MovieScene::FIntermediate3DTransform::FIntermediate3DTransform

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 189 · function

```
UE::MovieScene::FIntermediate3DTransform::FIntermediate3DTransform(const FVector & InLocation,const FRotator & InRotation,const FVector & InScale)
```

AST · строки 189–193

```
190 Инициализирует — : T_X(InLocation.X), T_Y(InLocation.Y), T_Z(InLocation.Z) , R_X(InRotation.Roll), R_Y(InRotation.Pitch), R_Z(InRotation.Yaw) , S_X(InScale.X), S_Y(InScale.Y), S_Z(InScale.Z)
193 Пустое тело функции.
```

<a id="sym-1479890"></a>

## UE::MovieScene::FIntermediate3DTransform::operator []

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 195 · function

```
double UE::MovieScene::FIntermediate3DTransform::operator [](int32 Index) const
```

AST · строки 195–199

```
197 Вызывает check(Index >= 0 && Index < 9)
198 Возвращает (&T_X)[Index]
```

<a id="sym-1479891"></a>

## UE::MovieScene::FIntermediate3DTransform::GetTranslation

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 201 · function

```
FVector UE::MovieScene::FIntermediate3DTransform::GetTranslation() const
```

Возвращает результат FVector с аргументами T_X, T_Y, T_Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает FVector(T_X, T_Y, T_Z)
```

<a id="sym-1479892"></a>

## UE::MovieScene::FIntermediate3DTransform::GetRotation

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 205 · function

```
FRotator UE::MovieScene::FIntermediate3DTransform::GetRotation() const
```

Возвращает результат FRotator с аргументами R_Y, R_Z, R_X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает FRotator(R_Y, R_Z, R_X)
```

<a id="sym-1479893"></a>

## UE::MovieScene::FIntermediate3DTransform::GetScale

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 209 · function

```
FVector UE::MovieScene::FIntermediate3DTransform::GetScale() const
```

Возвращает результат FVector с аргументами S_X, S_Y, S_Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает FVector(S_X, S_Y, S_Z)
```

<a id="sym-1479894"></a>

## UE::MovieScene::FIntermediate3DTransform::AsEuler

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 213 · function

```
FEulerTransform UE::MovieScene::FIntermediate3DTransform::AsEuler() const
```

AST · строки 213–216

```
215 Возвращает FEulerTransform(GetTranslation(), GetRotation(), GetScale())
```

<a id="sym-1479895"></a>

## UE::MovieScene::FIntermediate3DTransform::ApplyTo

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 218 · prototype

```
void UE::MovieScene::FIntermediate3DTransform::ApplyTo(USceneComponent * SceneComponent) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477486)

<a id="sym-1479896"></a>

## UE::MovieScene::FIntermediate3DTransform::ApplyTransformTo

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 220 · prototype

```
void UE::MovieScene::FIntermediate3DTransform::ApplyTransformTo(USceneComponent * SceneComponent,const FIntermediate3DTransform & Transform)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477487)

<a id="sym-1479897"></a>

## UE::MovieScene::FIntermediate3DTransform::ApplyTranslationAndRotationTo

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 221 · prototype

```
void UE::MovieScene::FIntermediate3DTransform::ApplyTranslationAndRotationTo(USceneComponent * SceneComponent,const FIntermediate3DTransform & Transform)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477488)

<a id="sym-1479898"></a>

## UE::MovieScene::GetComponentTransform

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 224 · prototype

```
FIntermediate3DTransform UE::MovieScene::GetComponentTransform(const UObject * Object)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477513)

<a id="sym-1479899"></a>

## UE::MovieScene::SetComponentTransform

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 225 · prototype

```
void UE::MovieScene::SetComponentTransform(USceneComponent * SceneComponent,const FIntermediate3DTransform & InTransform)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477515)

<a id="sym-1479900"></a>

## UE::MovieScene::SetComponentTransformAndVelocity

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 226 · prototype

```
void UE::MovieScene::SetComponentTransformAndVelocity(UObject * Object,const FIntermediate3DTransform & InTransform)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477516)

<a id="sym-1479901"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 228 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(float In,double & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477480)

<a id="sym-1479902"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 229 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(double In,float & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477481)

<a id="sym-1479903"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 231 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(int64 In,int8 & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477455)

<a id="sym-1479904"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 232 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(int64 In,int16 & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477456)

<a id="sym-1479905"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 233 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(int64 In,int32 & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477457)

<a id="sym-1479906"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 235 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediate3DTransform & In,FEulerTransform & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477458)

<a id="sym-1479907"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 236 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FEulerTransform & In,FIntermediate3DTransform & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477459)

<a id="sym-1479908"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 237 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediate3DTransform & In,FTransform & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477460)

<a id="sym-1479909"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 238 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FTransform & In,FIntermediate3DTransform & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477461)

<a id="sym-1479910"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 240 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediateColor & InColor,FColor & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477462)

<a id="sym-1479911"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 241 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediateColor & InColor,FLinearColor & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477463)

<a id="sym-1479912"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 242 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediateColor & InColor,FSlateColor & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477464)

<a id="sym-1479913"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 243 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FColor & InColor,FIntermediateColor & OutIntermediate)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477465)

<a id="sym-1479914"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 244 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FLinearColor & InColor,FIntermediateColor & OutIntermediate)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477466)

<a id="sym-1479915"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 245 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FSlateColor & InColor,FIntermediateColor & OutIntermediate)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477467)

<a id="sym-1479916"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 247 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FFloatIntermediateVector & InVector,FVector2f & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477468)

<a id="sym-1479917"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 248 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FFloatIntermediateVector & InVector,FVector3f & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477469)

<a id="sym-1479918"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 249 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FFloatIntermediateVector & InVector,FVector4f & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477470)

<a id="sym-1479919"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 250 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FVector2f & In,FFloatIntermediateVector & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477471)

<a id="sym-1479920"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 251 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FVector3f & In,FFloatIntermediateVector & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477472)

<a id="sym-1479921"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 252 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FVector4f & In,FFloatIntermediateVector & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477473)

<a id="sym-1479922"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 254 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FDoubleIntermediateVector & InVector,FVector2d & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477474)

<a id="sym-1479923"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 255 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FDoubleIntermediateVector & InVector,FVector3d & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477475)

<a id="sym-1479924"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 256 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FDoubleIntermediateVector & InVector,FVector4d & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477476)

<a id="sym-1479925"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 257 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FVector2d & In,FDoubleIntermediateVector & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477477)

<a id="sym-1479926"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 258 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FVector3d & In,FDoubleIntermediateVector & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477478)

<a id="sym-1479927"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 259 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FVector4d & In,FDoubleIntermediateVector & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477479)

<a id="sym-1479928"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 261 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FObjectComponent & In,UObject * & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477482)

<a id="sym-1479929"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 262 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(UObject * In,FObjectComponent & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477483)

<a id="sym-1479930"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 264 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FActorReferenceComponent & InComponentData,TObjectPtr<AActor> & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477492)

<a id="sym-1479931"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 265 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FActorReferenceComponent & InComponentData,TSoftObjectPtr<AActor> & Out)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477493)

<a id="sym-1479932"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 266 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const TSoftObjectPtr<AActor> InActor,FActorReferenceComponent & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1479933"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksPropertyTypes.h, строка 267 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const TObjectPtr<AActor> InActor,FActorReferenceComponent & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1479934"></a>

## UMovieSceneTracksSettings::UMovieSceneTracksSettings

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksSettings.h, строка 20 · prototype

```
UE_API UMovieSceneTracksSettings::UMovieSceneTracksSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477621)

<a id="sym-1479935"></a>

## UMovieSceneTracksSettings::GetPreviewCameraCutsInSimulate

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksSettings.h, строка 25 · function

```
bool UMovieSceneTracksSettings::GetPreviewCameraCutsInSimulate() const
```

AST · строки 25–25

```
25 Возвращает bPreviewCameraCutsInSimulate
```

<a id="sym-1479936"></a>

## UMovieSceneTracksSettings::SetPreviewCameraCutsInSimulate

Source/Runtime/MovieSceneTracks/Public/MovieSceneTracksSettings.h, строка 30 · prototype

```
UE_API void UMovieSceneTracksSettings::SetPreviewCameraCutsInSimulate(bool bInPreviewCameraCutsInSimulate)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477622)

Комментарий исходника

```
Sets whether camera cut tracks should take control of the viewport in SIE, or PIE while ejected from the player controller.
```

<a id="sym-1479937"></a>

## UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.h, строка 23 · prototype

```
UE_API void UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue(UObject * InObject,const FCustomPropertyAccessor & BaseCustomAccessor,const FIntermediate3DTransform & CachedTransform)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477625)

Комментарий исходника

```
These override the functions in FComponentTransformPropertyTraits in order to wrap them with a temporary mobility assignment
```

<a id="sym-1479938"></a>

## UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.h, строка 24 · prototype

```
UE_API void UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue(UObject * InObject,uint16 PropertyOffset,const FIntermediate3DTransform & CachedTransform)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477626)

<a id="sym-1479939"></a>

## UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Public/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.h, строка 25 · prototype

```
UE_API void UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue(UObject * InObject,FTrackInstancePropertyBindings * PropertyBindings,const FIntermediate3DTransform & CachedTransform)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477627)

<a id="sym-1479940"></a>

## UE::MovieScene::FPreAnimatedComponentTransformStorage::FPreAnimatedComponentTransformStorage

Source/Runtime/MovieSceneTracks/Public/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.h, строка 31 · prototype

```
UE::MovieScene::FPreAnimatedComponentTransformStorage::FPreAnimatedComponentTransformStorage()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477628)

<a id="sym-1479941"></a>

## UE::MovieScene::FPreAnimatedComponentTransformStorage::CachePreAnimatedTransform

Source/Runtime/MovieSceneTracks/Public/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.h, строка 35 · prototype

```
void UE::MovieScene::FPreAnimatedComponentTransformStorage::CachePreAnimatedTransform(const FCachePreAnimatedValueParams & Params,UObject * BoundObject)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477630)

<a id="sym-1479942"></a>

## UE::MovieScene::FPreAnimatedComponentTransformStorage::CachePreAnimatedTransforms

Source/Runtime/MovieSceneTracks/Public/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.h, строка 36 · prototype

```
void UE::MovieScene::FPreAnimatedComponentTransformStorage::CachePreAnimatedTransforms(const FCachePreAnimatedValueParams & Params,TArrayView<UObject * const> BoundObjects,TOptional<TFunctionRef<bool (int32)>> Predicate=TOptional<TFunctionRef<bool (int32)>> ())
```

[Разбор связанной реализации](symbols-1478.md#sym-1477629)

<a id="sym-1479943"></a>

## UMovieScene3DAttachSection::SetAttachTargetID

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DAttachSection.h, строка 32 · prototype

```
void UMovieScene3DAttachSection::SetAttachTargetID(const FMovieSceneObjectBindingID & InAttachBindingID)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477632)

Комментарий исходника

```
Sets the object to attach to

@param InAttachBindingId The object binding id to the path
```

<a id="sym-1479944"></a>

## UMovieScene3DAttachSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DAttachSection.h, строка 36 · prototype

```
void UMovieScene3DAttachSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477633)

<a id="sym-1479945"></a>

## UMovieScene3DConstraintSection::GetConstraintBindingID

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DConstraintSection.h, строка 37 · function

```
const FMovieSceneObjectBindingID & UMovieScene3DConstraintSection::GetConstraintBindingID() const
```

Границы Ctags · строки 37–40

```
39 Возвращает ConstraintBindingID
```

<a id="sym-1479946"></a>

## UMovieScene3DConstraintSection::SetConstraintBindingID

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DConstraintSection.h, строка 44 · function

```
void UMovieScene3DConstraintSection::SetConstraintBindingID(const FMovieSceneObjectBindingID & InConstraintBindingID)
```

Выполняет присваивание ConstraintBindingID из InConstraintBindingID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в ConstraintBindingID значение InConstraintBindingID
```

<a id="sym-1479947"></a>

## UMovieScene3DConstraintSection::OnBindingIDsUpdated

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DConstraintSection.h, строка 53 · prototype

```
void UMovieScene3DConstraintSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477635)

<a id="sym-1479948"></a>

## UMovieScene3DConstraintSection::GetReferencedBindings

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DConstraintSection.h, строка 55 · prototype

```
void UMovieScene3DConstraintSection::GetReferencedBindings(TArray<FGuid> & OutBindings)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477636)

<a id="sym-1479949"></a>

## UMovieScene3DConstraintSection::PostLoad

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DConstraintSection.h, строка 58 · prototype

```
void UMovieScene3DConstraintSection::PostLoad()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477637)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1479950"></a>

## UMovieScene3DPathSection::InitialPlacement

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DPathSection.h, строка 40 · prototype

```
void UMovieScene3DPathSection::InitialPlacement(const TArray<UMovieSceneSection * > & Sections,FFrameNumber InStartTime,int32 Duration,bool bAllowMultipleRows)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477639)

<a id="sym-1479951"></a>

## UMovieScene3DPathSection::Eval

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DPathSection.h, строка 47 · prototype

```
UE_API void UMovieScene3DPathSection::Eval(USceneComponent * SceneComponent,FFrameTime Time,USplineComponent * SplineComponent,FVector & OutTranslation,FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477640)

Комментарий исходника

```
Evaluates the path track.

@param Time The position in time within the movie scene.
```

<a id="sym-1479952"></a>

## UMovieScene3DPathSection::SetPathBindingID

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DPathSection.h, строка 54 · prototype

```
void UMovieScene3DPathSection::SetPathBindingID(const FMovieSceneObjectBindingID & InPathBindingID)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477641)

Комментарий исходника

```
Sets the path binding ID

@param InPathBindingID The object binding id to the path.
```

<a id="sym-1479953"></a>

## UMovieScene3DPathSection::GetFrontAxisEnum

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DPathSection.h, строка 56 · function

```
MovieScene3DPathSection_Axis UMovieScene3DPathSection::GetFrontAxisEnum() const
```

AST · строки 56–56

```
56 Возвращает FrontAxisEnum
```

<a id="sym-1479954"></a>

## UMovieScene3DPathSection::GetUpAxisEnum

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DPathSection.h, строка 57 · function

```
MovieScene3DPathSection_Axis UMovieScene3DPathSection::GetUpAxisEnum() const
```

AST · строки 57–57

```
57 Возвращает UpAxisEnum
```

<a id="sym-1479955"></a>

## UMovieScene3DPathSection::GetFollow

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DPathSection.h, строка 58 · function

```
bool UMovieScene3DPathSection::GetFollow() const
```

AST · строки 58–58

```
58 Возвращает bFollow
```

<a id="sym-1479956"></a>

## UMovieScene3DPathSection::GetReverse

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DPathSection.h, строка 59 · function

```
bool UMovieScene3DPathSection::GetReverse() const
```

AST · строки 59–59

```
59 Возвращает bReverse
```

<a id="sym-1479957"></a>

## UMovieScene3DPathSection::GetForceUpright

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DPathSection.h, строка 60 · function

```
bool UMovieScene3DPathSection::GetForceUpright() const
```

AST · строки 60–60

```
60 Возвращает bForceUpright
```

<a id="sym-1479958"></a>

## UMovieScene3DPathSection::GetTimingChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DPathSection.h, строка 64 · function

```
const FMovieSceneFloatChannel & UMovieScene3DPathSection::GetTimingChannel() const
```

Границы Ctags · строки 64–64

```
64 Возвращает TimingCurve
```

<a id="sym-1479959"></a>

## UMovieScene3DPathSection::GetTimingChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DPathSection.h, строка 65 · function

```
FMovieSceneFloatChannel & UMovieScene3DPathSection::GetTimingChannel()
```

Границы Ctags · строки 65–65

```
65 Возвращает TimingCurve
```

<a id="sym-1479960"></a>

## FMovieScene3DLocationKeyStruct::PropagateChanges

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 54 · prototype

```
void FMovieScene3DLocationKeyStruct::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477657)

<a id="sym-1479961"></a>

## FMovieScene3DRotationKeyStruct::PropagateChanges

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 78 · prototype

```
void FMovieScene3DRotationKeyStruct::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477658)

<a id="sym-1479962"></a>

## FMovieScene3DScaleKeyStruct::PropagateChanges

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 101 · prototype

```
void FMovieScene3DScaleKeyStruct::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477659)

<a id="sym-1479963"></a>

## FMovieScene3DTransformKeyStruct::PropagateChanges

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 133 · prototype

```
void FMovieScene3DTransformKeyStruct::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477660)

<a id="sym-1479964"></a>

## FMovieSceneTransformMask::FMovieSceneTransformMask

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 145 · function

```
FMovieSceneTransformMask::FMovieSceneTransformMask()
```

AST · строки 145–147

```
146 Инициализирует — : Mask(0)
147 Пустое тело функции.
```

<a id="sym-1479965"></a>

## FMovieSceneTransformMask::FMovieSceneTransformMask

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 149 · function

```
FMovieSceneTransformMask::FMovieSceneTransformMask(EMovieSceneTransformChannel Channel)
```

AST · строки 149–151

```
150 Инициализирует — : Mask((__underlying_type(EMovieSceneTransformChannel))Channel)
151 Пустое тело функции.
```

<a id="sym-1479966"></a>

## FMovieSceneTransformMask::GetChannels

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 153 · function

```
EMovieSceneTransformChannel FMovieSceneTransformMask::GetChannels() const
```

AST · строки 153–156

```
155 Возвращает (EMovieSceneTransformChannel)Mask
```

<a id="sym-1479967"></a>

## FMovieSceneTransformMask::GetTranslationFactor

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 158 · function

```
FVector FMovieSceneTransformMask::GetTranslationFactor() const
```

AST · строки 158–165

```
160 Объявляет — EMovieSceneTransformChannel Channels = GetChannels();
161 Возвращает FVector( EnumHasAllFlags(Channels, EMovieSceneTransformChannel::TranslationX) ? 1.f : 0.f, EnumHasAllFlags(Channels, EMovieSceneTransformChannel::TranslationY) ? 1.f : 0.f, EnumHasAllFlags(Channels, EMovieSceneTransformChannel::TranslationZ) ? 1.f : 0.f)
```

<a id="sym-1479968"></a>

## FMovieSceneTransformMask::GetRotationFactor

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 167 · function

```
FVector FMovieSceneTransformMask::GetRotationFactor() const
```

AST · строки 167–174

```
169 Объявляет — EMovieSceneTransformChannel Channels = GetChannels();
170 Возвращает FVector( EnumHasAllFlags(Channels, EMovieSceneTransformChannel::RotationX) ? 1.f : 0.f, EnumHasAllFlags(Channels, EMovieSceneTransformChannel::RotationY) ? 1.f : 0.f, EnumHasAllFlags(Channels, EMovieSceneTransformChannel::RotationZ) ? 1.f : 0.f)
```

<a id="sym-1479969"></a>

## FMovieSceneTransformMask::GetScaleFactor

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 176 · function

```
FVector FMovieSceneTransformMask::GetScaleFactor() const
```

AST · строки 176–183

```
178 Объявляет — EMovieSceneTransformChannel Channels = GetChannels();
179 Возвращает FVector( EnumHasAllFlags(Channels, EMovieSceneTransformChannel::ScaleX) ? 1.f : 0.f, EnumHasAllFlags(Channels, EMovieSceneTransformChannel::ScaleY) ? 1.f : 0.f, EnumHasAllFlags(Channels, EMovieSceneTransformChannel::ScaleZ) ? 1.f : 0.f)
```

<a id="sym-1479970"></a>

## UMovieScene3DTransformSectionConstraints::PostEditUndo

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 207 · prototype

```
void UMovieScene3DTransformSectionConstraints::PostEditUndo()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477704)

<a id="sym-1479971"></a>

## UMovieScene3DTransformSection::PostLoad

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 225 · prototype

```
void UMovieScene3DTransformSection::PostLoad()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477688)

<a id="sym-1479972"></a>

## UMovieScene3DTransformSection::Modify

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 229 · prototype

```
bool UMovieScene3DTransformSection::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477689)

Комментарий исходника

```
From UObject
```

<a id="sym-1479973"></a>

## UMovieScene3DTransformSection::PostDuplicate

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 230 · prototype

```
void UMovieScene3DTransformSection::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477690)

<a id="sym-1479974"></a>

## UMovieScene3DTransformSection::ShowCurveForChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 235 · prototype

```
bool UMovieScene3DTransformSection::ShowCurveForChannel(const void * Channel) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477680)

<a id="sym-1479975"></a>

## UMovieScene3DTransformSection::SetBlendType

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 236 · prototype

```
void UMovieScene3DTransformSection::SetBlendType(EMovieSceneBlendType InBlendType)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477681)

<a id="sym-1479976"></a>

## UMovieScene3DTransformSection::OnBindingIDsUpdated

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 237 · prototype

```
void UMovieScene3DTransformSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477662)

<a id="sym-1479977"></a>

## UMovieScene3DTransformSection::GetReferencedBindings

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 238 · prototype

```
void UMovieScene3DTransformSection::GetReferencedBindings(TArray<FGuid> & OutBindings)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477663)

<a id="sym-1479978"></a>

## UMovieScene3DTransformSection::PreSave

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 239 · prototype

```
void UMovieScene3DTransformSection::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477664)

<a id="sym-1479979"></a>

## UMovieScene3DTransformSection::PostPaste

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 242 · prototype

```
void UMovieScene3DTransformSection::PostPaste()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477703)

<a id="sym-1479980"></a>

## UMovieScene3DTransformSection::GetMask

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 250 · prototype

```
FMovieSceneTransformMask UMovieScene3DTransformSection::GetMask() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477671)

Комментарий исходника

```
Access the mask that defines which channels this track should animate
```

<a id="sym-1479981"></a>

## UMovieScene3DTransformSection::SetMask

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 255 · prototype

```
void UMovieScene3DTransformSection::SetMask(FMovieSceneTransformMask NewMask)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477672)

Комментарий исходника

```
Set the mask that defines which channels this track should animate
```

<a id="sym-1479982"></a>

## UMovieScene3DTransformSection::GetMaskByName

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 260 · prototype

```
FMovieSceneTransformMask UMovieScene3DTransformSection::GetMaskByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477673)

Комментарий исходника

```
Get the mask by name
```

<a id="sym-1479983"></a>

## UMovieScene3DTransformSection::GetUseQuaternionInterpolation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 265 · prototype

```
bool UMovieScene3DTransformSection::GetUseQuaternionInterpolation() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477678)

Комментарий исходника

```
Get whether we should use quaternion interpolation for our rotations.
```

<a id="sym-1479984"></a>

## UMovieScene3DTransformSection::SetUseQuaternionInterpolation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 270 · prototype

```
void UMovieScene3DTransformSection::SetUseQuaternionInterpolation(bool bInUseQuaternionInterpolation)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477679)

Комментарий исходника

```
Set whether we should use quaternion interpolation for our rotations.
```

<a id="sym-1479985"></a>

## UMovieScene3DTransformSection::GetWeightChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 275 · function

```
FMovieSceneFloatChannel * UMovieScene3DTransformSection::GetWeightChannel()
```

Применяет унарный оператор & к ManualWeight и возвращает результат.

AST · строки 275–275

```
275 Возвращает &ManualWeight
```

<a id="sym-1479986"></a>

## UMovieScene3DTransformSection::GetKeyStruct

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 278 · prototype

```
TSharedPtr<FStructOnScope> UMovieScene3DTransformSection::GetKeyStruct(TArrayView<const FKeyHandle> KeyHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477677)

<a id="sym-1479987"></a>

## UMovieScene3DTransformSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 279 · prototype

```
EMovieSceneChannelProxyType UMovieScene3DTransformSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477674)

<a id="sym-1479988"></a>

## UMovieScene3DTransformSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 283 · prototype

```
bool UMovieScene3DTransformSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477667)

<a id="sym-1479989"></a>

## UMovieScene3DTransformSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 284 · prototype

```
void UMovieScene3DTransformSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477669)

<a id="sym-1479990"></a>

## UMovieScene3DTransformSection::InterrogateEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 285 · prototype

```
void UMovieScene3DTransformSection::InterrogateEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477670)

<a id="sym-1479991"></a>

## UMovieScene3DTransformSection::BuildEntity

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 288 · prototype

```
void UMovieScene3DTransformSection::BuildEntity(BaseBuilderType & InBaseBuilder,UMovieSceneEntitySystemLinker * Linker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477665)

<a id="sym-1479992"></a>

## UMovieScene3DTransformSection::PopulateConstraintEntities

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 289 · prototype

```
void UMovieScene3DTransformSection::PopulateConstraintEntities(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477666)

<a id="sym-1479993"></a>

## UMovieScene3DTransformSection::ImportConstraintEntity

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 290 · prototype

```
void UMovieScene3DTransformSection::ImportConstraintEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477668)

<a id="sym-1479994"></a>

## UMovieScene3DTransformSection::GetChannelOverrideRegistry

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 296 · prototype

```
UMovieSceneSectionChannelOverrideRegistry * UMovieScene3DTransformSection::GetChannelOverrideRegistry(bool bCreateIfMissing)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477696)

<a id="sym-1479995"></a>

## UMovieScene3DTransformSection::GetChannelOverrideProviderTraits

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 297 · prototype

```
UE::MovieScene::FChannelOverrideProviderTraitsHandle UMovieScene3DTransformSection::GetChannelOverrideProviderTraits() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477697)

<a id="sym-1479996"></a>

## UMovieScene3DTransformSection::OnChannelOverridesChanged

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 298 · prototype

```
void UMovieScene3DTransformSection::OnChannelOverridesChanged()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477702)

<a id="sym-1479997"></a>

## UMovieScene3DTransformSection::HasConstraintChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 339 · prototype

```
bool UMovieScene3DTransformSection::HasConstraintChannel(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477682)

Комментарий исходника

```
If it has that constraint with that Name
```

<a id="sym-1479998"></a>

## UMovieScene3DTransformSection::GetConstraintChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 344 · prototype

```
FConstraintAndActiveChannel * UMovieScene3DTransformSection::GetConstraintChannel(const FGuid & InConstraintGuid)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477684)

Комментарий исходника

```
Get constraint with that name
```

<a id="sym-1479999"></a>

## UMovieScene3DTransformSection::AddConstraintChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 349 · prototype

```
void UMovieScene3DTransformSection::AddConstraintChannel(UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477691)

Комментарий исходника

```
Add Constraint channel
```

<a id="sym-1480000"></a>

## UMovieScene3DTransformSection::RemoveConstraintChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 354 · prototype

```
void UMovieScene3DTransformSection::RemoveConstraintChannel(const UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477694)

Комментарий исходника

```
Remove Constraint channel
```


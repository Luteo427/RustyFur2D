# Записи 1470001–1471000

[По модулям](README.md) · [Предыдущий том](symbols-1470.md) · [Следующий том](symbols-1472.md)

<a id="sym-1470001"></a>

## UMovieSceneSpawnSection::PopulateEvaluationFieldImpl::__anonbc59b7d30102

Source/Runtime/MovieScene/Private/Sections/MovieSceneSpawnSection.cpp, строка 62 · function

```
UMovieSceneSpawnSection::PopulateEvaluationFieldImpl::__anonbc59b7d30102(const FMovieSceneBindingReference& BindingReference)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Возвращает BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneSpawnableBindingBase>()
```

<a id="sym-1470002"></a>

## __anonea57a0140111::ReverseSwizzleFunc

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 37 · function

```
FIntVector4 __anonea57a0140111::ReverseSwizzleFunc(const FIntVector4 & InSwizzle)
```

AST · строки 37–55

```
39 Объявляет — FIntVector4 ReverseSwizzle;
40 Цикл — for (int32 i = 0; i < 4; ++i)
42   Объявляет — int32 Index = 0;
43   Цикл — for (int32 j = 0; j < 4; ++j)
45     Если (InSwizzle[j] == i)
47       Записывает в Index значение j
48       Выходит из ближайшего цикла или switch — break;
51   Записывает в ReverseSwizzle[i] значение Index
54 Возвращает ReverseSwizzle
```

<a id="sym-1470003"></a>

## FSubSectionEditorData::FSubSectionEditorData

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 63 · function

```
FSubSectionEditorData::FSubSectionEditorData(EMovieSceneTransformChannel Mask,UMovieSceneSubSection * SubSection)
```

AST · строки 63–153

```
65 Объявляет — static const TSet<FName> PropertyMetaDataKeys = { "UIMin", "UIMax", "SliderExponent", "LinearDeltaSensitivity", "Delta", "ClampMin", "ClampMax", "ForceUnits", "WheelStep" };
67 Объявляет — const EAxisList::Type XAxis = EAxisList::Forward;
68 Объявляет — const EAxisList::Type YAxis = EAxisList::Left;
69 Объявляет — const EAxisList::Type ZAxis = EAxisList::Up;
71 Объявляет — const FIntVector4 Swizzle = AxisDisplayInfo::GetTransformAxisSwizzle();
72 Объявляет — const FIntVector4 ReverseSwizzle = ReverseSwizzleFunc(Swizzle);
73 Объявляет — const int32 TranslationOrderOffset = 0;
74 Объявляет — const int32 RotationOrderOffset = TranslationOrderOffset + 3;
76 Объявляет — const FProperty* TranslationProperty = UMovieSceneSubSection::StaticClass()->FindPropertyByName(UMovieSceneSubSection::GetTranslationPropertyName());
77 Объявляет — const FProperty* RotationProperty = UMovieSceneSubSection::StaticClass()->FindPropertyByName(UMovieSceneSubSection::GetRotationPropertyName());
79 Вызывает MetaData[0].SetIdentifiers("Override.Location.X", AxisDisplayInfo::GetAxisDisplayName(XAxis), LocationGroup)
80 Записывает в MetaData[0].SubPropertyPath значение TEXT("Location.X")
81 Записывает в MetaData[0].SortOrder значение TranslationOrderOffset + ReverseSwizzle[0]
82 Записывает в MetaData[0].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::TranslationX)
83 Записывает в MetaData[0].Color значение AxisDisplayInfo::GetAxisColor(XAxis)
84 Записывает в MetaData[0].bCanCollapseToTrack значение false
85 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
87   Вызывает MetaData[0].PropertyMetaData.Add(PropertyMetaDataKey, TranslationProperty->GetMetaData(PropertyMetaDataKey))
90 Вызывает MetaData[1].SetIdentifiers("Override.Location.Y", AxisDisplayInfo::GetAxisDisplayName(YAxis), LocationGroup)
91 Записывает в MetaData[1].SubPropertyPath значение TEXT("Location.Y")
92 Записывает в MetaData[1].SortOrder значение TranslationOrderOffset + ReverseSwizzle[1]
93 Записывает в MetaData[1].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::TranslationY)
94 Записывает в MetaData[1].Color значение AxisDisplayInfo::GetAxisColor(YAxis)
95 Записывает в MetaData[1].bCanCollapseToTrack значение false
96 Записывает в MetaData[1].bInvertValue значение AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward
97 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
99   Вызывает MetaData[1].PropertyMetaData.Add(PropertyMetaDataKey, TranslationProperty->GetMetaData(PropertyMetaDataKey))
102 Вызывает MetaData[2].SetIdentifiers("Override.Location.Z", AxisDisplayInfo::GetAxisDisplayName(ZAxis), LocationGroup)
103 Записывает в MetaData[2].SubPropertyPath значение TEXT("Location.Z")
104 Записывает в MetaData[2].SortOrder значение TranslationOrderOffset + ReverseSwizzle[2]
105 Записывает в MetaData[2].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::TranslationZ)
106 Записывает в MetaData[2].Color значение AxisDisplayInfo::GetAxisColor(ZAxis)
107 Записывает в MetaData[2].bCanCollapseToTrack значение false
108 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
110   Вызывает MetaData[2].PropertyMetaData.Add(PropertyMetaDataKey, TranslationProperty->GetMetaData(PropertyMetaDataKey))
113 Вызывает MetaData[3].SetIdentifiers("Override.Rotation.X", NSLOCTEXT("MovieSceneSubSection", "RotationX", "Roll"), RotationGroup)
114 Записывает в MetaData[3].SubPropertyPath значение TEXT("Rotation.X")
115 Записывает в MetaData[3].SortOrder значение RotationOrderOffset + 0
116 Записывает в MetaData[3].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::RotationX)
117 Записывает в MetaData[3].Color значение AxisDisplayInfo::GetAxisColor(EAxisList::X)
118 Записывает в MetaData[3].bCanCollapseToTrack значение false
119 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
121   Вызывает MetaData[3].PropertyMetaData.Add(PropertyMetaDataKey, RotationProperty->GetMetaData(PropertyMetaDataKey))
124 Вызывает MetaData[4].SetIdentifiers("Override.Rotation.Y", NSLOCTEXT("MovieSceneSubSection", "RotationY", "Pitch"), RotationGroup)
125 Записывает в MetaData[4].SubPropertyPath значение TEXT("Rotation.Y")
126 Записывает в MetaData[4].SortOrder значение RotationOrderOffset + 1
127 Записывает в MetaData[4].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::RotationY)
128 Записывает в MetaData[4].Color значение AxisDisplayInfo::GetAxisColor(EAxisList::Y)
129 Записывает в MetaData[4].bCanCollapseToTrack значение false
130 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
132   Вызывает MetaData[4].PropertyMetaData.Add(PropertyMetaDataKey, RotationProperty->GetMetaData(PropertyMetaDataKey))
135 Вызывает MetaData[5].SetIdentifiers("Override.Rotation.Z", NSLOCTEXT("MovieSceneSubSection", "RotationZ", "Yaw"), RotationGroup)
136 Записывает в MetaData[5].SubPropertyPath значение TEXT("Rotation.Z")
137 Записывает в MetaData[5].SortOrder значение RotationOrderOffset + 2
138 Записывает в MetaData[5].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::RotationZ)
139 Записывает в MetaData[5].Color значение AxisDisplayInfo::GetAxisColor(EAxisList::Z)
140 Записывает в MetaData[5].bCanCollapseToTrack значение false
141 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
143   Вызывает MetaData[5].PropertyMetaData.Add(PropertyMetaDataKey, RotationProperty->GetMetaData(PropertyMetaDataKey))
146 Записывает в ExternalValues[0].OnGetExternalValue значение [SubSection](UObject& InObject, FTrackInstancePropertyBindings* Bindings) { return GetValue(SubSection, 0); }
147 Записывает в ExternalValues[1].OnGetExternalValue значение [SubSection](UObject& InObject, FTrackInstancePropertyBindings* Bindings) { return GetValue(SubSection, 1); }
148 Записывает в ExternalValues[2].OnGetExternalValue значение [SubSection](UObject& InObject, FTrackInstancePropertyBindings* Bindings) { return GetValue(SubSection, 2); }
149 Записывает в ExternalValues[3].OnGetExternalValue значение [SubSection](UObject& InObject, FTrackInstancePropertyBindings* Bindings) { return GetValue(SubSection, 3); }
150 Записывает в ExternalValues[4].OnGetExternalValue значение [SubSection](UObject& InObject, FTrackInstancePropertyBindings* Bindings) { return GetValue(SubSection, 4); }
151 Записывает в ExternalValues[5].OnGetExternalValue значение [SubSection](UObject& InObject, FTrackInstancePropertyBindings* Bindings) { return GetValue(SubSection, 5); }
```

<a id="sym-1470004"></a>

## FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140202

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 146 · function

```
FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140202(UObject& InObject, FTrackInstancePropertyBindings* Bindings)
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [SubSection]
146 Возвращает GetValue(SubSection, 0)
```

<a id="sym-1470005"></a>

## FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140302

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 147 · function

```
FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140302(UObject& InObject, FTrackInstancePropertyBindings* Bindings)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [SubSection]
147 Возвращает GetValue(SubSection, 1)
```

<a id="sym-1470006"></a>

## FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140402

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 148 · function

```
FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140402(UObject& InObject, FTrackInstancePropertyBindings* Bindings)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [SubSection]
148 Возвращает GetValue(SubSection, 2)
```

<a id="sym-1470007"></a>

## FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140502

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 149 · function

```
FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140502(UObject& InObject, FTrackInstancePropertyBindings* Bindings)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [SubSection]
149 Возвращает GetValue(SubSection, 3)
```

<a id="sym-1470008"></a>

## FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140602

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 150 · function

```
FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140602(UObject& InObject, FTrackInstancePropertyBindings* Bindings)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [SubSection]
150 Возвращает GetValue(SubSection, 4)
```

<a id="sym-1470009"></a>

## FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140702

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 151 · function

```
FSubSectionEditorData::FSubSectionEditorData::__anonea57a0140702(UObject& InObject, FTrackInstancePropertyBindings* Bindings)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [SubSection]
151 Возвращает GetValue(SubSection, 5)
```

<a id="sym-1470010"></a>

## FSubSectionEditorData::GetValue

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 155 · function

```
TOptional<double> FSubSectionEditorData::GetValue(UMovieSceneSubSection * SubSection,int32 ChannelIndex)
```

AST · строки 155–177

```
157 Если (!SubSection)
159   Возвращает TOptional<double>()
162 Выбор ветви — switch (ChannelIndex)
164   Ветка 0
165   Ветка 1
166   Ветка 2
167     Возвращает SubSection->GetKeyPreviewPosition().IsSet() ? SubSection->GetKeyPreviewPosition().GetValue()[ChannelIndex] : TOptional<double>()
168   Ветка 3
169     Возвращает SubSection->GetKeyPreviewRotation().IsSet() ? SubSection->GetKeyPreviewRotation().GetValue().Roll: TOptional<double>()
170   Ветка 4
171     Возвращает SubSection->GetKeyPreviewRotation().IsSet() ? SubSection->GetKeyPreviewRotation().GetValue().Pitch: TOptional<double>()
172   Ветка 5
173     Возвращает SubSection->GetKeyPreviewRotation().IsSet() ? SubSection->GetKeyPreviewRotation().GetValue().Yaw: TOptional<double>()
174   Ветка default
175     Возвращает TOptional<double>()
```

<a id="sym-1470011"></a>

## UMovieSceneSubSection::UMovieSceneSubSection

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 189 · function

```
UMovieSceneSubSection::UMovieSceneSubSection(const FObjectInitializer & ObjInitializer)
```

AST · строки 189–204

```
190 Инициализирует — : Super(ObjInitializer) , StartOffset_DEPRECATED(DeprecatedMagicNumber) , TimeScale_DEPRECATED(DeprecatedMagicNumber) , PrerollTime_DEPRECATED(DeprecatedMagicNumber)
195 Записывает в NetworkMask значение (uint8)(EMovieSceneServerClientMask::Server | EMovieSceneServerClientMask::Client)
197 Вызывает SetBlendType(EMovieSceneBlendType::Absolute)
199 Записывает в OriginOverrideMask значение EMovieSceneTransformChannel::None
201 Ветка препроцессора — #if WITH_EDITOR
202   Вызывает ResetKeyPreviewRotationAndLocation()
```

<a id="sym-1470012"></a>

## UMovieSceneSubSection::DeleteChannels

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 206 · function

```
void UMovieSceneSubSection::DeleteChannels(TArrayView<const FName> ChannelNames)
```

AST · строки 206–225

```
208 Объявляет — bool bDeletedAny = false;
210 Если (Parameters.TimeScale.GetType() == EMovieSceneTimeWarpType::Custom && TryModify())
212   Если (UMovieSceneTimeWarpGetter* Getter = Parameters.TimeScale.AsCustom())
214     Перебор — for (FName ChannelName : ChannelNames)
216       Обновляет bDeletedAny операцией |= с Getter->DeleteChannel(Parameters.TimeScale, ChannelName)
221 Если (bDeletedAny)
223   Записывает в ChannelProxy значение nullptr
```

<a id="sym-1470013"></a>

## UMovieSceneSubSection::CacheChannelProxy

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 227 · function

```
EMovieSceneChannelProxyType UMovieSceneSubSection::CacheChannelProxy()
```

AST · строки 227–264

```
229 Объявляет — FMovieSceneChannelProxyData Channels;
231 Если (Parameters.TimeScale.GetType() == EMovieSceneTimeWarpType::Custom)
233   Если (UMovieSceneTimeWarpGetter* Curve = Parameters.TimeScale.AsCustom())
235     Вызывает Curve->PopulateChannelProxy(Channels, UMovieSceneTimeWarpGetter::EAllowTopLevelChannels::No)
239 Ветка препроцессора — #if WITH_EDITOR
241   Объявляет — FSubSectionEditorData EditorData(OriginOverrideMask.GetChannels(), this);
243   Вызывает Channels.Add(Translation[0], EditorData.MetaData[0], EditorData.ExternalValues[0])
244   Вызывает Channels.Add(Translation[1], EditorData.MetaData[1], EditorData.ExternalValues[1])
245   Вызывает Channels.Add(Translation[2], EditorData.MetaData[2], EditorData.ExternalValues[2])
246   Вызывает Channels.Add(Rotation[0], EditorData.MetaData[3], EditorData.ExternalValues[3])
247   Вызывает Channels.Add(Rotation[1], EditorData.MetaData[4], EditorData.ExternalValues[4])
248   Вызывает Channels.Add(Rotation[2], EditorData.MetaData[5], EditorData.ExternalValues[5])
250   Ветка препроцессора — #else
252     Вызывает Channels.Add(Translation[0])
253     Вызывает Channels.Add(Translation[1])
254     Вызывает Channels.Add(Translation[2])
255     Вызывает Channels.Add(Rotation[0])
256     Вызывает Channels.Add(Rotation[1])
257     Вызывает Channels.Add(Rotation[2])
262 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
263 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-1470014"></a>

## UMovieSceneSubSection::OuterToInnerTransform_NoInnerTimeWarp

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 267 · function

```
FMovieSceneSequenceTransform UMovieSceneSubSection::OuterToInnerTransform_NoInnerTimeWarp() const
```

AST · строки 267–306

```
269 Объявляет — UMovieSceneSequence* SequencePtr = GetSequence();
270 Если (!SequencePtr)
272   Возвращает FMovieSceneSequenceTransform()
275 Объявляет — UMovieScene* MovieScenePtr = SequencePtr->GetMovieScene();
277 Объявляет — TRange<FFrameNumber> SubRange = GetRange();
278 Если (!MovieScenePtr || SubRange.GetLowerBound().IsOpen())
280   Возвращает FMovieSceneSequenceTransform()
283 Объявляет — const FFrameRate InnerFrameRate = MovieScenePtr->GetTickResolution();
284 Объявляет — const FFrameRate OuterFrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
286 Объявляет — const TRange<FFrameNumber> MovieScenePlaybackRange = GetValidatedInnerPlaybackRange(Parameters, *MovieScenePtr);
288 Объявляет — FMovieSceneSectionTimingParametersFrames TimingParams = { Parameters.TimeScale.ShallowCopy(), Parameters.StartFrameOffset, Parameters.EndFrameOffset, Parameters.FirstLoopStartFrameOffset, Parameters.bCanLoop, false, // do not clamp sub-sections by default false };
299 Объявляет — FMovieSceneSequenceTransform ClockResult;
300 Если (MovieScenePtr->GetCustomClock() && MovieScenePtr->GetCustomClock()->MakeSubSequenceTransform(TimingParams, this, ClockResult))
302   Возвращает ClockResult
305 Возвращает TimingParams.MakeTransform(OuterFrameRate, SubRange, InnerFrameRate, MovieScenePtr->GetPlaybackRange())
```

<a id="sym-1470015"></a>

## UMovieSceneSubSection::OuterToInnerTransform

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 308 · function

```
FMovieSceneSequenceTransform UMovieSceneSubSection::OuterToInnerTransform() const
```

AST · строки 308–313

```
310 Объявляет — FMovieSceneSequenceTransform OuterToInner = OuterToInnerTransform_NoInnerTimeWarp();
311 Вызывает AppendInnerTimeWarpTransform(OuterToInner)
312 Возвращает OuterToInner
```

<a id="sym-1470016"></a>

## UMovieSceneSubSection::AppendInnerTimeWarpTransform

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 315 · function

```
void UMovieSceneSubSection::AppendInnerTimeWarpTransform(FMovieSceneSequenceTransform & OutTransform) const
```

AST · строки 315–349

```
317 Объявляет — UMovieSceneSequence* Sequence = GetSequence();
318 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
320 Если (!MovieScene)
322   Завершает вызов без значения
326 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
328   Объявляет — UMovieSceneTimeWarpTrack* TimeWarpTrack = Cast<UMovieSceneTimeWarpTrack>(Track);
329   Если (TimeWarpTrack && !TimeWarpTrack->IsEvalDisabled())
331     Объявляет — FMovieSceneNestedSequenceTransform TimeWarpTransform = TimeWarpTrack->GenerateTransform();
333     Если (!TimeWarpTransform.IsIdentity())
335       Если (TimeWarpTransform.IsLinear() && OutTransform.IsLinear())
337         Записывает в OutTransform значение FMovieSceneSequenceTransform(OutTransform.AsLinear() * TimeWarpTransform.AsLinear())
339       Иначе
341         Вызывает OutTransform.NestedTransforms.Add(TimeWarpTransform)
346     Завершает вызов без значения
```

<a id="sym-1470017"></a>

## UMovieSceneSubSection::GetValidatedInnerPlaybackRange

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 351 · function

```
bool UMovieSceneSubSection::GetValidatedInnerPlaybackRange(TRange<FFrameNumber> & OutInnerPlaybackRange) const
```

AST · строки 351–364

```
353 Объявляет — UMovieSceneSequence* SequencePtr = GetSequence();
354 Если (SequencePtr != nullptr)
356   Объявляет — UMovieScene* MovieScenePtr = SequencePtr->GetMovieScene();
357   Если (MovieScenePtr != nullptr)
359     Записывает в OutInnerPlaybackRange значение GetValidatedInnerPlaybackRange(Parameters, *MovieScenePtr)
360     Возвращает true
363 Возвращает false
```

<a id="sym-1470018"></a>

## UMovieSceneSubSection::GetMask

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 366 · function

```
FMovieSceneSubSectionOriginOverrideMask UMovieSceneSubSection::GetMask() const
```

AST · строки 366–369

```
368 Возвращает OriginOverrideMask
```

<a id="sym-1470019"></a>

## UMovieSceneSubSection::SetMask

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 371 · function

```
void UMovieSceneSubSection::SetMask(EMovieSceneTransformChannel NewMask)
```

AST · строки 371–376

```
373 Записывает в OriginOverrideMask значение NewMask
375 Записывает в ChannelProxy значение nullptr
```

<a id="sym-1470020"></a>

## UMovieSceneSubSection::SetKeyPreviewPosition

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 380 · function

```
void UMovieSceneSubSection::SetKeyPreviewPosition(TOptional<FVector> InPosition)
```

AST · строки 380–387

```
382 Если (InPosition.IsSet())
384   Записывает в KeyPreviewPosition значение InPosition.GetValue()
```

<a id="sym-1470021"></a>

## UMovieSceneSubSection::SetKeyPreviewRotation

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 389 · function

```
void UMovieSceneSubSection::SetKeyPreviewRotation(TOptional<FRotator> InRotation)
```

AST · строки 389–395

```
391 Если (InRotation.IsSet())
393   Записывает в KeyPreviewRotation значение InRotation.GetValue()
```

<a id="sym-1470022"></a>

## UMovieSceneSubSection::ResetKeyPreviewRotationAndLocation

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 397 · function

```
void UMovieSceneSubSection::ResetKeyPreviewRotationAndLocation()
```

AST · строки 397–401

```
399 Вызывает KeyPreviewPosition.Reset()
400 Вызывает KeyPreviewRotation.Reset()
```

<a id="sym-1470023"></a>

## UMovieSceneSubSection::GetValidatedInnerPlaybackRange

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 405 · function

```
TRange<FFrameNumber> UMovieSceneSubSection::GetValidatedInnerPlaybackRange(const FMovieSceneSectionParameters & SubSectionParameters,const UMovieScene & InnerMovieScene)
```

AST · строки 405–421

```
407 Объявляет — const TRange<FFrameNumber> InnerPlaybackRange = InnerMovieScene.GetPlaybackRange();
408 Объявляет — TRangeBound<FFrameNumber> ValidatedLowerBound = InnerPlaybackRange.GetLowerBound();
409 Объявляет — TRangeBound<FFrameNumber> ValidatedUpperBound = InnerPlaybackRange.GetUpperBound();
410 Если (ValidatedLowerBound.IsClosed() && ValidatedUpperBound.IsClosed())
412   Объявляет — const FFrameRate TickResolution = InnerMovieScene.GetTickResolution();
413   Объявляет — const FFrameRate DisplayRate = InnerMovieScene.GetDisplayRate();
414   Объявляет — const FFrameNumber OneFrameInTicks = FFrameRate::TransformTime(FFrameTime(1), DisplayRate, TickResolution).FloorToFrame();
416   Вызывает ValidatedLowerBound.SetValue(ValidatedLowerBound.GetValue() + SubSectionParameters.StartFrameOffset)
417   Вызывает ValidatedUpperBound.SetValue(FMath::Max(ValidatedUpperBound.GetValue() - SubSectionParameters.EndFrameOffset, ValidatedLowerBound.GetValue() + OneFrameInTicks))
418   Возвращает TRange<FFrameNumber>(ValidatedLowerBound, ValidatedUpperBound)
420 Возвращает InnerPlaybackRange
```

<a id="sym-1470024"></a>

## UMovieSceneSubSection::GetPathNameInMovieScene

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 423 · function

```
FString UMovieSceneSubSection::GetPathNameInMovieScene() const
```

AST · строки 423–428

```
425 Объявляет — UMovieScene* OuterMovieScene = GetTypedOuter<UMovieScene>();
426 Вызывает check(OuterMovieScene)
427 Возвращает GetPathName(OuterMovieScene)
```

<a id="sym-1470025"></a>

## UMovieSceneSubSection::GetSequenceID

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 430 · function

```
FMovieSceneSequenceID UMovieSceneSubSection::GetSequenceID() const
```

AST · строки 430–440

```
432 Объявляет — FString FullPath = GetPathNameInMovieScene();
433 Если (SubSequence)
435   Обновляет FullPath операцией += с TEXT(" / ")
436   Обновляет FullPath операцией += с SubSequence->GetPathName()
439 Возвращает FMovieSceneSequenceID(FCrc::Strihash_DEPRECATED(*FullPath))
```

<a id="sym-1470026"></a>

## UMovieSceneSubSection::PostLoad

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 442 · function

```
void UMovieSceneSubSection::PostLoad()
```

AST · строки 442–492

```
444 Объявляет — FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
446 Объявляет — TOptional<double> StartOffsetToUpgrade;
447 Если (StartOffset_DEPRECATED != DeprecatedMagicNumber)
449   Записывает в StartOffsetToUpgrade значение StartOffset_DEPRECATED
451   Записывает в StartOffset_DEPRECATED значение DeprecatedMagicNumber
453 Иначе
453   Если (Parameters.StartOffset_DEPRECATED != 0.f)
455     Записывает в StartOffsetToUpgrade значение Parameters.StartOffset_DEPRECATED
458 Если (StartOffsetToUpgrade.IsSet())
460   Объявляет — FFrameNumber StartFrame = UpgradeLegacyMovieSceneTime(this, LegacyFrameRate, StartOffsetToUpgrade.GetValue());
461   Записывает в Parameters.StartFrameOffset значение StartFrame
464 Если (TimeScale_DEPRECATED != DeprecatedMagicNumber)
466   Записывает в Parameters.TimeScale значение TimeScale_DEPRECATED
468   Записывает в TimeScale_DEPRECATED значение DeprecatedMagicNumber
471 Если (PrerollTime_DEPRECATED != DeprecatedMagicNumber)
473   Записывает в Parameters.PrerollTime_DEPRECATED значение PrerollTime_DEPRECATED
475   Записывает в PrerollTime_DEPRECATED значение DeprecatedMagicNumber
479 Если (Parameters.PrerollTime_DEPRECATED > 0.f)
481   Объявляет — FFrameNumber ClampedPreRollFrames = UpgradeLegacyMovieSceneTime(this, LegacyFrameRate, Parameters.PrerollTime_DEPRECATED);
482   Вызывает SetPreRollFrames(ClampedPreRollFrames.Value)
485 Если (Parameters.PostrollTime_DEPRECATED > 0.f)
487   Объявляет — FFrameNumber ClampedPostRollFrames = UpgradeLegacyMovieSceneTime(this, LegacyFrameRate, Parameters.PostrollTime_DEPRECATED);
488   Вызывает SetPreRollFrames(ClampedPostRollFrames.Value)
491 Вызывает Super::PostLoad()
```

<a id="sym-1470027"></a>

## UMovieSceneSubSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 494 · function

```
bool UMovieSceneSubSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 494–504

```
496 Если (SubSequence)
498   Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, 0);
499   Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
500   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
503 Возвращает true
```

<a id="sym-1470028"></a>

## UMovieSceneSubSection::ImportEntityImpl

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 506 · function

```
void UMovieSceneSubSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 506–515

```
508 Объявляет — using namespace UE::MovieScene;
510 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder().AddTag(FBuiltInComponentTypes::Get()->Tags.Root) )
514 Вызывает BuildDefaultSubSectionComponents(EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1470029"></a>

## UMovieSceneSubSection::SetSequence

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 517 · function

```
void UMovieSceneSubSection::SetSequence(UMovieSceneSequence * Sequence)
```

AST · строки 517–539

```
519 Если (Sequence != nullptr)
522   Если (UMovieSceneSequence* CurrentSequence = GetTypedOuter<UMovieSceneSequence>(); CurrentSequence != nullptr && !CurrentSequence->IsSubSequenceCompatible(*Sequence))
525     Завершает вызов без значения
529 Если (!TryModify())
531   Завершает вызов без значения
534 Записывает в SubSequence значение Sequence
536 Ветка препроцессора — #if WITH_EDITOR
537   Вызывает OnSequenceChangedDelegate.ExecuteIfBound(SubSequence)
```

<a id="sym-1470030"></a>

## UMovieSceneSubSection::GetSequence

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 541 · function

```
UMovieSceneSequence * UMovieSceneSubSection::GetSequence() const
```

AST · строки 541–544

```
543 Возвращает SubSequence
```

<a id="sym-1470031"></a>

## UMovieSceneSubSection::GetTimeWarp

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 546 · function

```
FMovieSceneTimeWarpVariant * UMovieSceneSubSection::GetTimeWarp()
```

Применяет унарный оператор & к Parameters.TimeScale и возвращает результат.

AST · строки 546–549

```
548 Возвращает &Parameters.TimeScale
```

<a id="sym-1470032"></a>

## UMovieSceneSubSection::GetSourceObject

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 551 · function

```
UObject * UMovieSceneSubSection::GetSourceObject() const
```

Возвращает результат GetSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает GetSequence()
```

<a id="sym-1470033"></a>

## UMovieSceneSubSection::PreEditChange

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 557 · function

```
void UMovieSceneSubSection::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 557–566

```
559 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UMovieSceneSubSection, SubSequence))
562   Записывает в PreviousSubSequence значение SubSequence
565 Возвращает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-1470034"></a>

## UMovieSceneSubSection::PostEditChangeProperty

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 568 · function

```
void UMovieSceneSubSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 568–640

```
570 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMovieSceneSubSection, SubSequence))
573   Объявляет — const UMovieScene* SubSequenceMovieScene = SubSequence ? SubSequence->GetMovieScene() : nullptr;
575   Объявляет — UMovieSceneSubTrack* TrackOuter = Cast<UMovieSceneSubTrack>(GetOuter());
577   Если (SubSequenceMovieScene && TrackOuter)
579     Если (UMovieSceneSequence* CurrentSequence = TrackOuter->GetTypedOuter<UMovieSceneSequence>())
582       Если (CurrentSequence->IsSubSequenceCompatible(*SubSequence))
584         Объявляет — TArray<UMovieSceneSubTrack*> SubTracks;
586         Перебор — for (UMovieSceneTrack* Track : SubSequenceMovieScene->GetTracks())
588           Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
590             Вызывает SubTracks.Add(SubTrack)
594         Перебор — for (const FMovieSceneBinding& Binding : SubSequenceMovieScene->GetBindings())
596           Перебор — for (UMovieSceneTrack* Track : SubSequenceMovieScene->FindTracks(UMovieSceneSubTrack::StaticClass(), Binding.GetObjectGuid()))
598             Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
600               Вызывает SubTracks.Add(SubTrack)
605         Перебор — for (UMovieSceneSubTrack* SubTrack : SubTracks)
607           Если (SubTrack->ContainsSequence(*CurrentSequence, true))
609             Вызывает UE_LOGF(LogMovieScene, Error, "Invalid level sequence %ls. It is already contained by: %ls.", *SubSequence->GetDisplayName().ToString(), *CurrentSequence->GetDisplayName().ToString())
612             Записывает в SubSequence значение PreviousSubSequence
613             Выходит из ближайшего цикла или switch — break;
617       Иначе
619         Вызывает UE_LOGF(LogMovieScene, Error, "Level sequence %ls is not a compatible subsequence for %ls.", *SubSequence->GetDisplayName().ToString(), *CurrentSequence->GetDisplayName().ToString())
620         Записывает в SubSequence значение PreviousSubSequence
625   Записывает в PreviousSubSequence значение nullptr
628 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FMovieSceneSectionParameters, TimeScale))
630   Записывает в ChannelProxy значение nullptr
633 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
636 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMovieSceneSubSection, SubSequence))
638   Вызывает OnSequenceChangedDelegate.ExecuteIfBound(SubSequence)
```

<a id="sym-1470035"></a>

## UMovieSceneSubSection::GetAutoSizeRange

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 643 · function

```
TOptional<TRange<FFrameNumber>> UMovieSceneSubSection::GetAutoSizeRange() const
```

AST · строки 643–660

```
645 Объявляет — UMovieScene* MovieScene = SubSequence ? SubSequence->GetMovieScene() : nullptr;
646 Если (MovieScene)
650   Объявляет — const FMovieSceneInverseSequenceTransform InnerToOuter = OuterToInnerTransform().Inverse();
651   Объявляет — const TRange<FFrameNumber> InnerPlaybackRange = UMovieSceneSubSection::GetValidatedInnerPlaybackRange(Parameters, *MovieScene);
653   Объявляет — const FFrameTime IncAutoStartTime = InnerToOuter.TryTransformTime(UE::MovieScene::DiscreteInclusiveLower(InnerPlaybackRange)).Get(InnerPlaybackRange.GetLowerBoundValue());
654   Объявляет — const FFrameTime ExcAutoEndTime = InnerToOuter.TryTransformTime(UE::MovieScene::DiscreteExclusiveUpper(InnerPlaybackRange)).Get(InnerPlaybackRange.GetUpperBoundValue());
656   Возвращает TRange<FFrameNumber>(GetInclusiveStartFrame(), GetInclusiveStartFrame() + (ExcAutoEndTime.RoundToFrame() - IncAutoStartTime.RoundToFrame()))
659 Возвращает Super::GetAutoSizeRange()
```

<a id="sym-1470036"></a>

## UMovieSceneSubSection::TrimSection

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 662 · function

```
void UMovieSceneSubSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

AST · строки 662–711

```
664 Объявляет — TRange<FFrameNumber> InitialRange = GetRange();
665 Если ( !InitialRange.Contains( TrimTime.Time.GetFrame() ) )
667   Завершает вызов без значения
670 Вызывает SetFlags(RF_Transactional)
671 Если (!TryModify())
673   Завершает вызов без значения
677 Если (bTrimLeft && InitialRange.GetLowerBound().IsClosed() && GetSequence())
681   Объявляет — UMovieScene* LocalMovieScene = GetSequence()->GetMovieScene();
682   Объявляет — const FFrameRate LocalTickResolution = LocalMovieScene->GetTickResolution();
683   Объявляет — const FFrameTime LocalTickResolutionTrimTime = FFrameRate::TransformTime(TrimTime.Time, TrimTime.Rate, LocalTickResolution);
687   Объявляет — const FMovieSceneSequenceTransform OuterToInner(OuterToInnerTransform());
688   Объявляет — const FFrameTime LocalTrimTime = OuterToInner.TransformTime(LocalTickResolutionTrimTime);
691   Объявляет — TRange<FFrameNumber> LocalPlaybackRange = LocalMovieScene->GetPlaybackRange();
692   Объявляет — const FFrameNumber LocalPlaybackStart = LocalPlaybackRange.HasLowerBound() ? LocalPlaybackRange.GetLowerBoundValue() : FFrameNumber(0);
693   Объявляет — FFrameNumber NewStartOffset = LocalTrimTime.FrameNumber - LocalPlaybackStart;
696   Записывает в NewStartOffset значение FMath::Max(FFrameNumber(0), NewStartOffset)
698   Объявляет — const bool bCanLoop = Parameters.bCanLoop;
699   Если (!bCanLoop)
701     Записывает в Parameters.StartFrameOffset значение NewStartOffset
703   Иначе
705     Записывает в Parameters.FirstLoopStartFrameOffset значение NewStartOffset
710 Вызывает UMovieSceneSection::TrimSection(TrimTime, bTrimLeft, bDeleteKeys)
```

<a id="sym-1470037"></a>

## UMovieSceneSubSection::GetSnapTimes

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 713 · function

```
void UMovieSceneSubSection::GetSnapTimes(TArray<FFrameNumber> & OutSnapTimes,bool bGetSectionBorders) const
```

AST · строки 713–756

```
715 Объявляет — using namespace UE::MovieScene;
717 Вызывает Super::GetSnapTimes(OutSnapTimes, bGetSectionBorders)
719 Объявляет — const FFrameNumber StartFrame = GetInclusiveStartFrame();
720 Объявляет — const FFrameNumber EndFrame = GetExclusiveEndFrame();
722 Объявляет — UMovieSceneSequence* Sequence = GetSequence();
723 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
724 Если (!MovieScene)
726   Завершает вызов без значения
729 Объявляет — auto VisitBoundary = [&OutSnapTimes](FFrameTime InTime) { OutSnapTimes.Add(InTime.RoundToFrame()); return true; };
735 Объявляет — FMovieSceneSequenceTransform OuterToInner = OuterToInnerTransform();
737 Если (!OuterToInner.ExtractBoundariesWithinRange(StartFrame, EndFrame, VisitBoundary))
739   Объявляет — FMovieSceneInverseSequenceTransform InnerToOuterTransform = OuterToInner.Inverse();
741   Объявляет — TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
743   Объявляет — TOptional<FFrameTime> SequenceStart = InnerToOuterTransform.TryTransformTime(PlaybackRange.GetLowerBoundValue());
744   Объявляет — TOptional<FFrameTime> SequenceEnd = InnerToOuterTransform.TryTransformTime(PlaybackRange.GetUpperBoundValue());
746   Если (SequenceStart && SequenceStart.GetValue() >= StartFrame && SequenceStart.GetValue() < EndFrame)
748     Вызывает VisitBoundary(SequenceStart.GetValue())
751   Если (SequenceEnd && SequenceEnd.GetValue() >= StartFrame && SequenceEnd.GetValue() < EndFrame)
753     Вызывает VisitBoundary(SequenceEnd.GetValue())
```

<a id="sym-1470038"></a>

## UMovieSceneSubSection::GetSnapTimes::__anonea57a0140802

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 730 · function

```
UMovieSceneSubSection::GetSnapTimes::__anonea57a0140802(FFrameTime InTime)
```

Лямбда AST · строки 730–733

```
729 Захват лямбды — [&OutSnapTimes]
731 Вызывает OutSnapTimes.Add(InTime.RoundToFrame())
732 Возвращает true
```

<a id="sym-1470039"></a>

## UMovieSceneSubSection::MigrateFrameTimes

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 758 · function

```
void UMovieSceneSubSection::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate)
```

AST · строки 758–761

```
760 Вызывает MigrateFrameTimes(UE::MovieScene::FFrameRateRetiming(SourceRate, DestinationRate))
```

<a id="sym-1470040"></a>

## UMovieSceneSubSection::MigrateFrameTimes

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 763 · function

```
void UMovieSceneSubSection::MigrateFrameTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 763–777

```
765 Если (Parameters.StartFrameOffset.Value > 0)
767   Записывает в Parameters.StartFrameOffset значение Retimer.RemapTime(Parameters.StartFrameOffset)
769 Если (Parameters.EndFrameOffset.Value > 0)
771   Записывает в Parameters.EndFrameOffset значение Retimer.RemapTime(Parameters.EndFrameOffset)
773 Если (Parameters.FirstLoopStartFrameOffset.Value > 0)
775   Записывает в Parameters.FirstLoopStartFrameOffset значение Retimer.RemapTime(Parameters.FirstLoopStartFrameOffset)
```

<a id="sym-1470041"></a>

## UMovieSceneSubSection::GenerateSubSequenceData

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 779 · function

```
FMovieSceneSubSequenceData UMovieSceneSubSection::GenerateSubSequenceData(const FSubSequenceInstanceDataParams & Params) const
```

Возвращает результат FMovieSceneSubSequenceData с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает FMovieSceneSubSequenceData(*this)
```

<a id="sym-1470042"></a>

## UMovieSceneSubSection::IsTransformOriginEditable

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 785 · function

```
bool UMovieSceneSubSection::IsTransformOriginEditable() const
```

AST · строки 785–792

```
787 Объявляет — const EMovieSceneTransformChannel SectionTransformChannels = OriginOverrideMask.GetChannels();
789 Объявляет — const bool bChannelsActive = EnumHasAnyFlags(SectionTransformChannels, EMovieSceneTransformChannel::Translation) || EnumHasAnyFlags(SectionTransformChannels, EMovieSceneTransformChannel::Rotation);
791 Возвращает IsActive() && !IsLocked() && bChannelsActive
```

<a id="sym-1470043"></a>

## UMovieSceneSubSection::MapTimeToSectionFrame

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 795 · function

```
FFrameNumber UMovieSceneSubSection::MapTimeToSectionFrame(FFrameTime InPosition) const
```

AST · строки 795–799

```
797 Объявляет — FFrameNumber LocalPosition = ((InPosition - Parameters.StartFrameOffset) * OuterToInnerTransform()).GetFrame();
798 Возвращает LocalPosition
```

<a id="sym-1470044"></a>

## UMovieSceneSubSection::HasAnyChannelData

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 801 · function

```
bool UMovieSceneSubSection::HasAnyChannelData() const
```

AST · строки 801–813

```
803 Объявляет — bool bHasAnyData = false;
805 Обновляет bHasAnyData операцией |= с Translation[0].HasAnyData()
806 Обновляет bHasAnyData операцией |= с Translation[1].HasAnyData()
807 Обновляет bHasAnyData операцией |= с Translation[2].HasAnyData()
808 Обновляет bHasAnyData операцией |= с Rotation[0].HasAnyData()
809 Обновляет bHasAnyData операцией |= с Rotation[1].HasAnyData()
810 Обновляет bHasAnyData операцией |= с Rotation[2].HasAnyData()
812 Возвращает bHasAnyData
```

<a id="sym-1470045"></a>

## UMovieSceneSubSection::BuildDefaultSubSectionComponents

Source/Runtime/MovieScene/Private/Sections/MovieSceneSubSection.cpp, строка 815 · function

```
void UMovieSceneSubSection::BuildDefaultSubSectionComponents(UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity) const
```

AST · строки 815–889

```
817 Объявляет — using namespace UE::MovieScene;
819 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
821 Объявляет — const bool bHasEasing = Easing.GetEaseInDuration() > 0 || Easing.GetEaseOutDuration() > 0;
825 Объявляет — FMovieSceneSequenceID ResolvedSequenceID = MovieSceneSequenceID::Invalid;
827 Объявляет — const TEntitySystemLinkerExtensionID<IInterrogationExtension> ID = IInterrogationExtension::GetExtensionID();
829 Объявляет — const IInterrogationExtension* Interrogation = EntityLinker->FindExtension<IInterrogationExtension>(ID);
831 Если (Interrogation)
833   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = Interrogation->GetHierarchy();
834   Объявляет — const FSubSequencePath PathToRoot = FSubSequencePath(Params.Sequence.SequenceID, Hierarchy);
835   Записывает в ResolvedSequenceID значение PathToRoot.ResolveChildSequenceID(this->GetSequenceID())
838 Иначе
838   Если (EntityLinker->GetInstanceRegistry()->IsHandleValid(Params.Sequence.InstanceHandle))
840     Объявляет — const FSubSequencePath PathToRoot = EntityLinker->GetInstanceRegistry()->GetInstance(Params.Sequence.InstanceHandle).GetSubSequencePath();
841     Записывает в ResolvedSequenceID значение PathToRoot.ResolveChildSequenceID(this->GetSequenceID())
844 Объявляет — EMovieSceneTransformChannel Channels = OriginOverrideMask.GetChannels();
846 Объявляет — const bool ActiveChannelsMask[] = { EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::TranslationX) && Translation[0].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::TranslationY) && Translation[1].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::TranslationZ) && Translation[2].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::RotationX) && Rotation[0].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::RotationY) && Rotation[1].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::RotationZ) && Rotation[2].HasAnyData(), };
855 Объявляет — bool bKeyPreviewPositionIsSet = false;
856 Объявляет — bool bKeyPreviewRotationIsSet = false;
858 Ветка препроцессора — #if WITH_EDITOR
859   Записывает в bKeyPreviewPositionIsSet значение KeyPreviewPosition.IsSet()
860   Записывает в bKeyPreviewRotationIsSet значение KeyPreviewRotation.IsSet()
863 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(Components->SequenceID, ResolvedSequenceID) .AddTag(Components->Tags.SubInstance) .AddConditional(Components->HierarchicalEasingProvider, ResolvedSequenceID, bHasEasing) .AddConditional(Components->DoubleChannel[0], &Translation[0], ActiveChannelsMask[0] && !bKeyPreviewPositionIsSet) .AddConditional(Components->DoubleChannel[1], &Translation[1], ActiveChannelsMask[1] && !bKeyPreviewPositionIsSet) .AddConditional(Components->DoubleChannel[2], &Translation[2], ActiveChannelsMask[2] && !bKeyPreviewPositionIsSet) .AddConditional(Components->DoubleChannel[3], &Rotation[0], ActiveChannelsMask[3] && !bKeyPreviewRotationIsSet) .AddConditional(Components->DoubleChannel[4], &Rotation[1], ActiveChannelsMask[4] && !bKeyPreviewRotationIsSet) .AddConditional(Components->DoubleChannel[5], &Rotation[2], ActiveChannelsMask[5] && !bKeyPreviewRotationIsSet) )
877 Ветка препроцессора — #if WITH_EDITOR
878   Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(Components->DoubleResult[0], KeyPreviewPosition.IsSet() ? KeyPreviewPosition.GetValue().X : 0.0f, EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::TranslationX) && KeyPreviewPosition.IsSet()) .AddConditional(Components->DoubleResult[1], KeyPreviewPosition.IsSet() ? KeyPreviewPosition.GetValue().Y : 0.0f, EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::TranslationY) && KeyPreviewPosition.IsSet()) .AddConditional(Components->DoubleResult[2], KeyPreviewPosition.IsSet() ? KeyPreviewPosition.GetValue().Z : 0.0f, EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::TranslationZ) && KeyPreviewPosition.IsSet()) .AddConditional(Components->DoubleResult[3], KeyPreviewPosition.IsSet() ? KeyPreviewRotation.GetValue().Roll : 0.0f, EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::RotationX) && KeyPreviewRotation.IsSet()) .AddConditional(Components->DoubleResult[4], KeyPreviewPosition.IsSet() ? KeyPreviewRotation.GetValue().Pitch : 0.0f, EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::RotationY) && KeyPreviewRotation.IsSet()) .AddConditional(Components->DoubleResult[5], KeyPreviewPosition.IsSet() ? KeyPreviewRotation.GetValue().Yaw : 0.0f, EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::RotationX) && KeyPreviewRotation.IsSet()) )
```

<a id="sym-1470046"></a>

## UMovieSceneTimeWarpSection::UMovieSceneTimeWarpSection

Source/Runtime/MovieScene/Private/Sections/MovieSceneTimeWarpSection.cpp, строка 11 · function

```
UMovieSceneTimeWarpSection::UMovieSceneTimeWarpSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bSupportsInfiniteRange значение true
15 Вызывает SetRange(TRange<FFrameNumber>::All())
```

<a id="sym-1470047"></a>

## UMovieSceneTimeWarpSection::PostLoad

Source/Runtime/MovieScene/Private/Sections/MovieSceneTimeWarpSection.cpp, строка 18 · function

```
void UMovieSceneTimeWarpSection::PostLoad()
```

AST · строки 18–42

```
20 Вызывает Super::PostLoad()
26 Если (TimeWarp.GetType() == EMovieSceneTimeWarpType::Custom)
28   Если (UMovieSceneTimeWarpGetter* Getter = TimeWarp.AsCustom())
30     Если (UObject* GetterOuter = Getter->GetOuter())
32       Если (!GetterOuter->HasAnyFlags(RF_Public))
34         Если (UMovieSceneSequence* Sequence = GetTypedOuter<UMovieSceneSequence>())
36           Вызывает Getter->Rename(nullptr, Sequence, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
```

<a id="sym-1470048"></a>

## UMovieSceneTimeWarpSection::GenerateTransform

Source/Runtime/MovieScene/Private/Sections/MovieSceneTimeWarpSection.cpp, строка 44 · function

```
FMovieSceneNestedSequenceTransform UMovieSceneTimeWarpSection::GenerateTransform() const
```

AST · строки 44–48

```
46 Объявляет — FFrameNumber Offset = HasStartFrame() ? GetInclusiveStartFrame() : 0;
47 Возвращает FMovieSceneNestedSequenceTransform(Offset, TimeWarp.ShallowCopy())
```

<a id="sym-1470049"></a>

## UMovieSceneTimeWarpSection::CacheChannelProxy

Source/Runtime/MovieScene/Private/Sections/MovieSceneTimeWarpSection.cpp, строка 50 · function

```
EMovieSceneChannelProxyType UMovieSceneTimeWarpSection::CacheChannelProxy()
```

AST · строки 50–64

```
52 Объявляет — FMovieSceneChannelProxyData Channels;
54 Если (TimeWarp.GetType() == EMovieSceneTimeWarpType::Custom)
56   Если (UMovieSceneTimeWarpGetter* Custom = TimeWarp.AsCustom())
58     Вызывает Custom->PopulateChannelProxy(Channels, UMovieSceneTimeWarpGetter::EAllowTopLevelChannels::Yes)
62 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
63 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-1470050"></a>

## UMovieSceneTimeWarpSection::GetTimeWarp

Source/Runtime/MovieScene/Private/Sections/MovieSceneTimeWarpSection.cpp, строка 66 · function

```
FMovieSceneTimeWarpVariant * UMovieSceneTimeWarpSection::GetTimeWarp()
```

Применяет унарный оператор & к TimeWarp и возвращает результат.

AST · строки 66–69

```
68 Возвращает &TimeWarp
```

<a id="sym-1470051"></a>

## UMovieSceneTimeWarpSection::Modify

Source/Runtime/MovieScene/Private/Sections/MovieSceneTimeWarpSection.cpp, строка 73 · function

```
bool UMovieSceneTimeWarpSection::Modify(bool bAlwaysMarkDirty)
```

AST · строки 73–81

```
75 Объявляет — UMovieSceneTimeWarpGetter* Custom = TimeWarp.GetType() == EMovieSceneTimeWarpType::Custom ? TimeWarp.AsCustom() : nullptr;
76 Если (Custom)
78   Вызывает Custom->Modify(bAlwaysMarkDirty)
80 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-1470052"></a>

## UMovieSceneTimeWarpSection::PostEditChangeProperty

Source/Runtime/MovieScene/Private/Sections/MovieSceneTimeWarpSection.cpp, строка 83 · function

```
void UMovieSceneTimeWarpSection::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 83–91

```
85 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMovieSceneTimeWarpSection, TimeWarp))
87   Записывает в ChannelProxy значение nullptr
90 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1470053"></a>

## FMyTask::Run

Source/Runtime/MovieScene/Private/Tests/AutoRTFM/AutoRTFMMovieSceneTests.cpp, строка 31 · function

```
void FMyTask::Run(FEntityAllocationWriteContext & WriteContext) const
```

AST · строки 31–31

```
31 Обновляет WasHit операцией += с 1
```

<a id="sym-1470054"></a>

## FAutoRTFMMovieSceneTests::RunTest

Source/Runtime/MovieScene/Private/Tests/AutoRTFM/AutoRTFMMovieSceneTests.cpp, строка 38 · function

```
bool FAutoRTFMMovieSceneTests::RunTest(const FString & Parameters)
```

AST · строки 38–151

```
40 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
42   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMMovieSceneTests' test. AutoRTFM disabled.")))
43   Возвращает true
48 Записывает в FMyTask::WasHit значение 0
50 Объявляет — FComponentRegistry ComponentRegistry;
51 Объявляет — FEntityManager EntityManager;
52 Объявляет — FEntitySystemScheduler Scheduler(&EntityManager);
54 Объявляет — TStatId StatId;
56 Вызывает Scheduler.BeginConstruction()
60 Объявляет — FTaskID LastTask;
61 Цикл — for (int32 TaskIndex = 0; TaskIndex < 10; ++TaskIndex)
63   Объявляет — FTaskID ThisTask = Scheduler.AddTask<FMyTask>(FTaskParams(StatId));
64   Если (LastTask)
66     Вызывает Scheduler.AddPrerequisite(LastTask, ThisTask)
68   Записывает в LastTask значение ThisTask
71 Вызывает Scheduler.EndConstruction()
73 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { Scheduler.ExecuteTasks(); AutoRTFM::AbortTransaction(); });
79 Вызывает TEST_CHECK_TRUE(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
80 Вызывает TEST_CHECK_TRUE(0 == FMyTask::WasHit)
82 Записывает в Result значение AutoRTFM::Transact([&] { Scheduler.ExecuteTasks(); })
87 Вызывает TEST_CHECK_TRUE(AutoRTFM::ETransactionResult::Committed == Result)
88 Вызывает TEST_CHECK_TRUE(10 == FMyTask::WasHit)
93 Записывает в FMyTask::WasHit значение 0
95 Объявляет — FComponentRegistry ComponentRegistry;
96 Объявляет — FEntityManager EntityManager;
97 Объявляет — FEntitySystemScheduler Scheduler(&EntityManager);
99 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { TStatId StatId; Scheduler.BeginConstruction(); Scheduler.AddTask<FMyTask>(FTaskParams(StatId)); Scheduler.EndConstruction(); Scheduler.ExecuteTasks(); AutoRTFM::AbortTransaction(); });
109 Вызывает TEST_CHECK_TRUE(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
110 Вызывает TEST_CHECK_TRUE(0 == FMyTask::WasHit)
112 Записывает в Result значение AutoRTFM::Transact([&] { TStatId StatId; Scheduler.BeginConstruction(); Scheduler.AddTask<FMyTask>(FTaskParams(StatId)); Scheduler.EndConstruction(); Scheduler.ExecuteTasks(); })
121 Вызывает TEST_CHECK_TRUE(AutoRTFM::ETransactionResult::Committed == Result)
122 Вызывает TEST_CHECK_TRUE(1 == FMyTask::WasHit)
126 Объявляет — FComponentHeader Header;
127 Объявляет — FEntityManager EntityManager;
128 Объявляет — FEntityAllocationWriteContext Context(EntityManager);
130 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { TComponentLock<UE::MovieScene::FWriteErased> Lock(&Header, EComponentHeaderLockMode::Mutex, Context); });
135 Вызывает TEST_CHECK_TRUE(AutoRTFM::ETransactionResult::Committed == Result)
140 Объявляет — FEntityManager EntityManager;
142 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { FEntitySystemScheduler Scheduler(&EntityManager); });
147 Вызывает TEST_CHECK_TRUE(AutoRTFM::ETransactionResult::Committed == Result)
150 Возвращает true
```

<a id="sym-1470055"></a>

## FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660102

Source/Runtime/MovieScene/Private/Tests/AutoRTFM/AutoRTFMMovieSceneTests.cpp, строка 74 · function

```
FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660102
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [&]
75 Вызывает Scheduler.ExecuteTasks()
76 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1470056"></a>

## FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660202

Source/Runtime/MovieScene/Private/Tests/AutoRTFM/AutoRTFMMovieSceneTests.cpp, строка 83 · function

```
FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660202
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [&]
84 Вызывает Scheduler.ExecuteTasks()
```

<a id="sym-1470057"></a>

## FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660302

Source/Runtime/MovieScene/Private/Tests/AutoRTFM/AutoRTFMMovieSceneTests.cpp, строка 100 · function

```
FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660302
```

Лямбда AST · строки 100–107

```
99 Захват лямбды — [&]
101 Объявляет — TStatId StatId;
102 Вызывает Scheduler.BeginConstruction()
103 Вызывает Scheduler.AddTask<FMyTask>(FTaskParams(StatId))
104 Вызывает Scheduler.EndConstruction()
105 Вызывает Scheduler.ExecuteTasks()
106 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1470058"></a>

## FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660402

Source/Runtime/MovieScene/Private/Tests/AutoRTFM/AutoRTFMMovieSceneTests.cpp, строка 113 · function

```
FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660402
```

Лямбда AST · строки 113–119

```
112 Захват лямбды — [&]
114 Объявляет — TStatId StatId;
115 Вызывает Scheduler.BeginConstruction()
116 Вызывает Scheduler.AddTask<FMyTask>(FTaskParams(StatId))
117 Вызывает Scheduler.EndConstruction()
118 Вызывает Scheduler.ExecuteTasks()
```

<a id="sym-1470059"></a>

## FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660502

Source/Runtime/MovieScene/Private/Tests/AutoRTFM/AutoRTFMMovieSceneTests.cpp, строка 131 · function

```
FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660502
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [&]
132 Объявляет — TComponentLock<UE::MovieScene::FWriteErased> Lock(&Header, EComponentHeaderLockMode::Mutex, Context);
```

<a id="sym-1470060"></a>

## FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660602

Source/Runtime/MovieScene/Private/Tests/AutoRTFM/AutoRTFMMovieSceneTests.cpp, строка 143 · function

```
FAutoRTFMMovieSceneTests::RunTest::__anon3fdf2d660602
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [&]
144 Объявляет — FEntitySystemScheduler Scheduler(&EntityManager);
```

<a id="sym-1470061"></a>

## FInt32Actuator::FInt32Actuator

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 27 · function

```
FInt32Actuator::FInt32Actuator()
```

AST · строки 27–27

```
27 Инициализирует — : TMovieSceneBlendingActuator<int32>(GetID())
27 Пустое тело функции.
```

<a id="sym-1470062"></a>

## FInt32Actuator::GetID

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 29 · function

```
FMovieSceneBlendingActuatorID FInt32Actuator::GetID()
```

AST · строки 29–33

```
31 Объявляет — static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
32 Возвращает FMovieSceneBlendingActuatorID(TypeID)
```

<a id="sym-1470063"></a>

## FInt32Actuator::Actuate

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 35 · function

```
void FInt32Actuator::Actuate(UObject * InObject,TCallTraits<int32>::ParamType InValue,const TBlendableTokenStack<int32> & OriginalStack,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 35–41

```
37 Объявляет — using namespace UE::MovieScene::Test;
39 Вызывает ensure(!InObject)
40 Записывает в GBlendingTestValue значение InValue
```

<a id="sym-1470064"></a>

## FInt32Actuator::RetrieveCurrentValue

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 43 · function

```
int32 FInt32Actuator::RetrieveCurrentValue(UObject * InObject,IMovieScenePlayer * Player) const
```

AST · строки 43–48

```
45 Объявляет — using namespace UE::MovieScene::Test;
47 Возвращает GBlendingTestValue
```

<a id="sym-1470065"></a>

## FNullPlayer::GetEvaluationTemplate

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 54 · function

```
FMovieSceneRootEvaluationTemplateInstance & FNullPlayer::GetEvaluationTemplate()
```

Границы Ctags · строки 54–57

```
56 Возвращает RootInstance
```

<a id="sym-1470066"></a>

## FNullPlayer::SetViewportSettings

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 59 · function

```
void FNullPlayer::SetViewportSettings(const TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1470067"></a>

## FNullPlayer::GetViewportSettings

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 60 · function

```
void FNullPlayer::GetViewportSettings(TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap) const
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1470068"></a>

## FNullPlayer::GetPlaybackStatus

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 61 · function

```
EMovieScenePlayerStatus::Type FNullPlayer::GetPlaybackStatus() const
```

AST · строки 61–61

```
61 Возвращает EMovieScenePlayerStatus::Stopped
```

<a id="sym-1470069"></a>

## FNullPlayer::SetPlaybackStatus

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 62 · function

```
void FNullPlayer::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1470070"></a>

## FMovieSceneBlendingTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 66 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneBlendingTest,"System.Engine.Sequencer.Blending.Basic",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieSceneBlendingTest::RunTest(const FString & Parameters)
```

AST · строки 66–148

```
68 Объявляет — using namespace UE::MovieScene::Test;
70 Объявляет — const FMovieSceneBlendingActuatorID ID = FInt32Actuator::GetID();
71 Объявляет — const FMovieSceneEvaluationScope Scope(FMovieSceneEvaluationKey(), EMovieSceneCompletionMode::KeepState);
72 Объявляет — const FMovieSceneContext Context(FMovieSceneEvaluationRange(0, FFrameRate()));
74 Объявляет — FNullPlayer Player;
75 Объявляет — FPersistentEvaluationData PersistentDataProxy(Player);
77 Объявляет — FMovieSceneBlendingAccumulator Accumulator;
78 Вызывает Accumulator.DefineActuator(ID, MakeShared<FInt32Actuator>())
82 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 1, EMovieSceneBlendType::Absolute, 1.f)
83 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 1, EMovieSceneBlendType::Additive, 1.f)
84 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 10, EMovieSceneBlendType::Additive, .5f)
86 Вызывает Accumulator.Apply(Context, PersistentDataProxy, Player)
88 Объявляет — int32 Expected = 7;
89 Если (GBlendingTestValue != Expected)
91   Вызывает AddError(FString::Printf(TEXT("Expected result 1 to be %d, actual %d."), GBlendingTestValue, Expected))
95 Записывает в GBlendingTestValue значение GBlendingStartingValue
99 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 10, EMovieSceneBlendType::Additive, 1.f)
100 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 500, EMovieSceneBlendType::Relative, 1.f)
102 Вызывает Accumulator.Apply(Context, PersistentDataProxy, Player)
104 Объявляет — int32 Expected = GBlendingStartingValue + 510;
105 Если (GBlendingTestValue != Expected)
107   Вызывает AddError(FString::Printf(TEXT("Expected result 2 to be %d, actual %d."), GBlendingTestValue, Expected))
111 Записывает в GBlendingTestValue значение GBlendingStartingValue
115 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 7, EMovieSceneBlendType::Absolute, 1.f)
116 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 18, EMovieSceneBlendType::Absolute, 1.f)
117 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 31, EMovieSceneBlendType::Absolute, 1.f)
118 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 29, EMovieSceneBlendType::Absolute, 1.f)
120 Вызывает Accumulator.Apply(Context, PersistentDataProxy, Player)
122 Объявляет — int32 Expected = 85 / 4;
123 Если (GBlendingTestValue != Expected)
125   Вызывает AddError(FString::Printf(TEXT("Expected result 3 to be %d, actual %d."), GBlendingTestValue, Expected))
129 Записывает в GBlendingTestValue значение GBlendingStartingValue
134 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 7483647, EMovieSceneBlendType::Absolute, 1.f)
135 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 217, EMovieSceneBlendType::Absolute, .5f)
136 Вызывает Accumulator.BlendToken<int32>(ID, Scope, Context, 97483647, EMovieSceneBlendType::Absolute, .1f)
138 Вызывает Accumulator.Apply(Context, PersistentDataProxy, Player)
140 Объявляет — int32 Expected = 10770075;
141 Если (GBlendingTestValue != Expected)
143   Вызывает AddError(FString::Printf(TEXT("Expected result 4 to be %d, actual %d."), GBlendingTestValue, Expected))
147 Возвращает true
```

<a id="sym-1470071"></a>

## FMovieSceneBlendingStressTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneBlendingTests.cpp, строка 151 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneBlendingStressTest,"System.Engine.Sequencer.Blending.StressTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::Disabled)bool FMovieSceneBlendingStressTest::RunTest(const FString & Parameters)
```

AST · строки 151–189

```
153 Объявляет — TArray<FMovieSceneBlendingActuatorID> ActuatorIDs;
154 Объявляет — int32 NumActuatorTypes = 100;
155 Цикл — for (int32 Index = 0; Index < NumActuatorTypes; ++Index)
157   Вызывает ActuatorIDs.Add(FMovieSceneBlendingActuatorID(FMovieSceneAnimTypeID::Unique()))
160 Объявляет — const FMovieSceneBlendingActuatorID ID = FInt32Actuator::GetID();
161 Объявляет — const FMovieSceneEvaluationScope Scope(FMovieSceneEvaluationKey(), EMovieSceneCompletionMode::KeepState);
162 Объявляет — const FMovieSceneContext Context(FMovieSceneEvaluationRange(0, FFrameRate()));
164 Объявляет — FNullPlayer Player;
165 Объявляет — FPersistentEvaluationData PersistentDataProxy(Player);
167 Объявляет — FMovieSceneBlendingAccumulator Accumulator;
169 Объявляет — uint32 NumIterations = 1000000;
170 Объявляет — uint32 NumTokens = 100;
172 Цикл — for (uint32 Iteration = 0; Iteration < NumIterations; ++Iteration)
174   Цикл — for (uint32 Token = 0; Token < NumTokens; ++Token)
176     Объявляет — FMovieSceneBlendingActuatorID ThisID = ActuatorIDs[Token % NumActuatorTypes];
177     Если (!Accumulator.FindActuator<int32>(ThisID))
179       Вызывает Accumulator.DefineActuator(ThisID, MakeShared<FInt32Actuator>())
182     Вызывает Accumulator.BlendToken(ThisID, Scope, Context, 1, EMovieSceneBlendType::Absolute, 1.f)
185   Вызывает Accumulator.Apply(Context, PersistentDataProxy, Player)
188 Возвращает true
```

<a id="sym-1470072"></a>

## FMovieSceneCustomSchedulerTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneCustomSchedulerTests.cpp, строка 19 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneCustomSchedulerTest,"System.Engine.Sequencer.EntitySystem.Scheduler",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieSceneCustomSchedulerTest::RunTest(const FString & Parameters)
```

AST · строки 19–212

```
21 Объявляет — using namespace UE::MovieScene;
23 Объявляет — FComponentRegistry ComponentRegistry;
24 Объявляет — FEntityManager EntityManager;
25 Объявляет — FEntitySystemScheduler Scheduler(&EntityManager);
27 Вызывает EntityManager.SetComponentRegistry(&ComponentRegistry)
29 Объявляет — TComponentTypeID<int> IntComponent = ComponentRegistry.NewComponentType<int>(TEXT("Integer"));
30 Объявляет — TComponentTypeID<float> FloatComponent = ComponentRegistry.NewComponentType<float>(TEXT("Float"));
31 Объявляет — TComponentTypeID<double> DoubleComponent = ComponentRegistry.NewComponentType<double>(TEXT("Double"));
32 Объявляет — TComponentTypeID<FString> StringComponent = ComponentRegistry.NewComponentType<FString>(TEXT("String"));
34 Объявляет — TSortedMap<FMovieSceneEntityID, int> IntEntities;
35 Объявляет — TSortedMap<FMovieSceneEntityID, int> IntAndFloatEntities;
36 Объявляет — TSortedMap<FMovieSceneEntityID, int> IntAndDoubleEntities;
39 Цикл — for (int32 Index = 0; Index < 256; ++Index)
41   Объявляет — FMovieSceneEntityID Entity = FEntityBuilder() .Add(IntComponent, 0) .Add(FloatComponent, static_cast<float>(Index)) .Add(StringComponent, FString()) .CreateEntity(&EntityManager);
47   Вызывает IntEntities.Add(Entity, Index)
48   Вызывает IntAndFloatEntities.Add(Entity, Index)
50 Цикл — for (int32 Index = 0; Index < 256; ++Index)
52   Объявляет — FMovieSceneEntityID Entity = FEntityBuilder() .Add(IntComponent, 0) .Add(DoubleComponent, static_cast<double>(Index)) .Add(StringComponent, FString()) .CreateEntity(&EntityManager);
58   Вызывает IntEntities.Add(Entity, Index)
59   Вызывает IntAndDoubleEntities.Add(Entity, Index)
62 Объявляет — static float Factor = 1.f;
65 Операция — struct FIntTask { const TSortedMap<FMovieSceneEntityID, int>* IntEntitiesPtr; FIntTask(const TSortedMap<FMovieSceneEntityID, int>* InIntEntities) : IntEntitiesPtr(InIntEntities) {} void ForEachEntity(FMovieSceneEntityID EntityID, int& OutIndex) const { OutIndex = IntEntitiesPtr->FindChecked(EntityID); } }
79 Операция — struct FFloatTask { static void ForEachEntity(int InIndex, float& OutFloat) { OutFloat = static_cast<float>(InIndex) * Factor; } }
86 Операция — struct FDoubleTask { static void ForEachEntity(int InIndex, double& OutDouble) { OutDouble = static_cast<double>(InIndex) * Factor; } }
94 Операция — struct FFloatStringTask { static void ForEachEntity(float InFloat, FString& OutString) { OutString = LexToString(InFloat); } }
101 Операция — struct FDoubleStringTask { static void ForEachEntity(double InDouble, FString& OutString) { OutString = LexToString(InDouble); } }
109 Вызывает Scheduler.BeginConstruction()
111 Вызывает Scheduler.BeginSystem(0)
113 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Write(IntComponent) .Fork_PerEntity<FIntTask>(&EntityManager, &Scheduler, &IntEntities)
119 Вызывает Scheduler.PropagatePrerequisite(1)
120 Вызывает Scheduler.PropagatePrerequisite(2)
122 Вызывает Scheduler.EndSystem(0)
124 Вызывает Scheduler.BeginSystem(1)
126 Вызывает FEntityTaskBuilder() .Read(IntComponent) .Write(FloatComponent) .Fork_PerEntity<FFloatTask>(&EntityManager, &Scheduler)
131 Вызывает Scheduler.PropagatePrerequisite(3)
133 Вызывает Scheduler.EndSystem(1)
135 Вызывает Scheduler.BeginSystem(2)
137 Вызывает FEntityTaskBuilder() .Read(IntComponent) .Write(DoubleComponent) .Fork_PerEntity<FDoubleTask>(&EntityManager, &Scheduler)
142 Вызывает Scheduler.PropagatePrerequisite(4)
144 Вызывает Scheduler.EndSystem(2)
146 Вызывает Scheduler.BeginSystem(3)
148 Вызывает FEntityTaskBuilder() .Read(FloatComponent) .Write(StringComponent) .Fork_PerEntity<FFloatStringTask>(&EntityManager, &Scheduler)
153 Вызывает Scheduler.EndSystem(3)
155 Вызывает Scheduler.BeginSystem(4)
157 Вызывает FEntityTaskBuilder() .Read(DoubleComponent) .Write(StringComponent) .Fork_PerEntity<FDoubleStringTask>(&EntityManager, &Scheduler)
162 Вызывает Scheduler.EndSystem(4)
164 Вызывает Scheduler.EndConstruction()
166 Объявляет — auto TestResults = [&] { TStringBuilder<256> What; for (TPair<FMovieSceneEntityID, int> Pair : IntAndFloatEntities) { What.Reset(); What.Appendf(TEXT("Test Factor %i, entity ID %i"), Factor, Pair.Key.AsIndex()); const float ExpectedResult = static_cast<float>(Pair.Value) * Factor; const float Result = EntityManager.ReadComponentChecked(Pair.Key, FloatComponent); this->TestEqual(*What, Result, ExpectedResult); FString StringResult = EntityManager.ReadComponentChecked(Pair.Key, StringComponent); this->TestEqual(*What, *StringResult, *LexToString(ExpectedResult)); } for (TPair<FMovieSceneEntityID, int> Pair : IntAndDoubleEntities) { What.Reset(); What.Appendf(TEXT("Test Factor %i, entity ID %i"), Factor, Pair.Key.AsIndex()); const double ExpectedResult = static_cast<double>(Pair.Value) * Factor; const double Result = EntityManager.ReadComponentChecked(Pair.Key, DoubleComponent); this->TestEqual(*What, Result, ExpectedResult); FString StringResult = EntityManager.ReadComponentChecked(Pair.Key, StringComponent); this->TestEqual(*What, *StringResult, *LexToString(ExpectedResult)); } };
196 Записывает в Factor значение 1.f
197 Вызывает Scheduler.ShuffleTasks()
198 Вызывает Scheduler.ExecuteTasks()
199 Вызывает TestResults()
201 Записывает в Factor значение 10.f
202 Вызывает Scheduler.ShuffleTasks()
203 Вызывает Scheduler.ExecuteTasks()
204 Вызывает TestResults()
206 Записывает в Factor значение 20.f
207 Вызывает Scheduler.ShuffleTasks()
208 Вызывает Scheduler.ExecuteTasks()
209 Вызывает TestResults()
211 Возвращает true
```

<a id="sym-1470073"></a>

## FMovieSceneCustomSchedulerTest::RunTest::FIntTask::FIntTask

Source/Runtime/MovieScene/Private/Tests/MovieSceneCustomSchedulerTests.cpp, строка 69 · function

```
FMovieSceneCustomSchedulerTest::RunTest::FIntTask::FIntTask(const TSortedMap<FMovieSceneEntityID,int> * InIntEntities)
```

AST · строки 69–71

```
70 Инициализирует — : IntEntitiesPtr(InIntEntities)
71 Пустое тело функции.
```

<a id="sym-1470074"></a>

## FMovieSceneCustomSchedulerTest::RunTest::FIntTask::ForEachEntity

Source/Runtime/MovieScene/Private/Tests/MovieSceneCustomSchedulerTests.cpp, строка 73 · function

```
void FMovieSceneCustomSchedulerTest::RunTest::FIntTask::ForEachEntity(FMovieSceneEntityID EntityID,int & OutIndex) const
```

AST · строки 73–76

```
75 Записывает в OutIndex значение IntEntitiesPtr->FindChecked(EntityID)
```

<a id="sym-1470075"></a>

## FMovieSceneCustomSchedulerTest::RunTest::FFloatTask::ForEachEntity

Source/Runtime/MovieScene/Private/Tests/MovieSceneCustomSchedulerTests.cpp, строка 81 · function

```
void FMovieSceneCustomSchedulerTest::RunTest::FFloatTask::ForEachEntity(int InIndex,float & OutFloat)
```

AST · строки 81–84

```
83 Записывает в OutFloat значение static_cast<float>(InIndex) * Factor
```

<a id="sym-1470076"></a>

## FMovieSceneCustomSchedulerTest::RunTest::FDoubleTask::ForEachEntity

Source/Runtime/MovieScene/Private/Tests/MovieSceneCustomSchedulerTests.cpp, строка 88 · function

```
void FMovieSceneCustomSchedulerTest::RunTest::FDoubleTask::ForEachEntity(int InIndex,double & OutDouble)
```

AST · строки 88–91

```
90 Записывает в OutDouble значение static_cast<double>(InIndex) * Factor
```

<a id="sym-1470077"></a>

## FMovieSceneCustomSchedulerTest::RunTest::FFloatStringTask::ForEachEntity

Source/Runtime/MovieScene/Private/Tests/MovieSceneCustomSchedulerTests.cpp, строка 96 · function

```
void FMovieSceneCustomSchedulerTest::RunTest::FFloatStringTask::ForEachEntity(float InFloat,FString & OutString)
```

AST · строки 96–99

```
98 Записывает в OutString значение LexToString(InFloat)
```

<a id="sym-1470078"></a>

## FMovieSceneCustomSchedulerTest::RunTest::FDoubleStringTask::ForEachEntity

Source/Runtime/MovieScene/Private/Tests/MovieSceneCustomSchedulerTests.cpp, строка 103 · function

```
void FMovieSceneCustomSchedulerTest::RunTest::FDoubleStringTask::ForEachEntity(double InDouble,FString & OutString)
```

AST · строки 103–106

```
105 Записывает в OutString значение LexToString(InDouble)
```

<a id="sym-1470079"></a>

## FMovieSceneCustomSchedulerTest::RunTest::__anon5962074d0102

Source/Runtime/MovieScene/Private/Tests/MovieSceneCustomSchedulerTests.cpp, строка 167 · function

```
FMovieSceneCustomSchedulerTest::RunTest::__anon5962074d0102
```

Лямбда AST · строки 167–194

```
166 Захват лямбды — [&]
168 Объявляет — TStringBuilder<256> What;
169 Перебор — for (TPair<FMovieSceneEntityID, int> Pair : IntAndFloatEntities)
171   Вызывает What.Reset()
172   Вызывает What.Appendf(TEXT("Test Factor %i, entity ID %i"), Factor, Pair.Key.AsIndex())
174   Объявляет — const float ExpectedResult = static_cast<float>(Pair.Value) * Factor;
175   Объявляет — const float Result = EntityManager.ReadComponentChecked(Pair.Key, FloatComponent);
176   Вызывает this->TestEqual(*What, Result, ExpectedResult)
178   Объявляет — FString StringResult = EntityManager.ReadComponentChecked(Pair.Key, StringComponent);
179   Вызывает this->TestEqual(*What, *StringResult, *LexToString(ExpectedResult))
182 Перебор — for (TPair<FMovieSceneEntityID, int> Pair : IntAndDoubleEntities)
184   Вызывает What.Reset()
185   Вызывает What.Appendf(TEXT("Test Factor %i, entity ID %i"), Factor, Pair.Key.AsIndex())
187   Объявляет — const double ExpectedResult = static_cast<double>(Pair.Value) * Factor;
188   Объявляет — const double Result = EntityManager.ReadComponentChecked(Pair.Key, DoubleComponent);
189   Вызывает this->TestEqual(*What, Result, ExpectedResult)
191   Объявляет — FString StringResult = EntityManager.ReadComponentChecked(Pair.Key, StringComponent);
192   Вызывает this->TestEqual(*What, *StringResult, *LexToString(ExpectedResult))
```

<a id="sym-1470080"></a>

## FMovieSceneEntityComponentFilterTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 22 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneEntityComponentFilterTest,"System.Engine.Sequencer.EntitySystem.EntityComponentFilter",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieSceneEntityComponentFilterTest::RunTest(const FString & Parameters)
```

AST · строки 22–68

```
24 Объявляет — using namespace UE::MovieScene;
26 Объявляет — FComponentTypeID ComponentTypes[] = { FComponentTypeID::FromBitIndex(0), FComponentTypeID::FromBitIndex(1), FComponentTypeID::FromBitIndex(2), FComponentTypeID::FromBitIndex(3), FComponentTypeID::FromBitIndex(4), FComponentTypeID::FromBitIndex(5), FComponentTypeID::FromBitIndex(6), FComponentTypeID::FromBitIndex(7), };
37 Объявляет — FEntityComponentFilter Filters[4];
39 Вызывает Filters[0].Reset()
40 Вызывает Filters[1].All(FComponentMask({ ComponentTypes[0], ComponentTypes[2] }))
41 Вызывает Filters[2].None(FComponentMask({ ComponentTypes[0], ComponentTypes[2] }))
42 Вызывает Filters[3].Any(FComponentMask({ ComponentTypes[0], ComponentTypes[2] }))
45 Вызывает UTEST_TRUE("Filter 1.1", Filters[1].Match(FComponentMask({ ComponentTypes[0], ComponentTypes[2] })))
46 Вызывает UTEST_TRUE("Filter 1.2", Filters[1].Match(FComponentMask({ ComponentTypes[0], ComponentTypes[2], ComponentTypes[3] })))
47 Вызывает UTEST_FALSE("Filter 1.3", Filters[1].Match(FComponentMask({ ComponentTypes[0] })))
48 Вызывает UTEST_FALSE("Filter 1.4", Filters[1].Match(FComponentMask()))
52 Вызывает UTEST_TRUE("Filter 2.1", Filters[2].Match(FComponentMask()))
53 Вызывает UTEST_TRUE("Filter 2.2", Filters[2].Match(FComponentMask({ ComponentTypes[1] })))
54 Вызывает UTEST_TRUE("Filter 2.3", Filters[2].Match(FComponentMask({ ComponentTypes[1], ComponentTypes[3] })))
55 Вызывает UTEST_FALSE("Filter 2.4", Filters[2].Match(FComponentMask({ ComponentTypes[0] })))
56 Вызывает UTEST_FALSE("Filter 2.5", Filters[2].Match(FComponentMask({ ComponentTypes[2], ComponentTypes[3] })))
60 Вызывает UTEST_FALSE("Filter 3.1", Filters[3].Match(FComponentMask()))
61 Вызывает UTEST_FALSE("Filter 3.2", Filters[3].Match(FComponentMask({ ComponentTypes[1] })))
62 Вызывает UTEST_FALSE("Filter 3.3", Filters[3].Match(FComponentMask({ ComponentTypes[1], ComponentTypes[3] })))
63 Вызывает UTEST_TRUE("Filter 3.4", Filters[3].Match(FComponentMask({ ComponentTypes[0] })))
64 Вызывает UTEST_TRUE("Filter 3.5", Filters[3].Match(FComponentMask({ ComponentTypes[2], ComponentTypes[3] })))
67 Возвращает true
```

<a id="sym-1470081"></a>

## FMovieSceneMutuallyInclusiveComponentsTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 72 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneMutuallyInclusiveComponentsTest,"System.Engine.Sequencer.EntitySystem.MutuallyInclusiveComponents",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieSceneMutuallyInclusiveComponentsTest::RunTest(const FString & Parameters)
```

AST · строки 72–159

```
74 Объявляет — using namespace UE::MovieScene;
76 Объявляет — FComponentTypeID ComponentTypes[] = { FComponentTypeID::FromBitIndex(0), FComponentTypeID::FromBitIndex(1), FComponentTypeID::FromBitIndex(2), FComponentTypeID::FromBitIndex(3), FComponentTypeID::FromBitIndex(4), FComponentTypeID::FromBitIndex(5), FComponentTypeID::FromBitIndex(6), FComponentTypeID::FromBitIndex(7), FComponentTypeID::FromBitIndex(8), };
88 Объявляет — FMutualInclusivityGraph InclusivityGraph;
98 Вызывает InclusivityGraph.DefineMutualInclusionRule(ComponentTypes[4], { ComponentTypes[5], ComponentTypes[6] })
99 Вызывает InclusivityGraph.DefineMutualInclusionRule(ComponentTypes[3], { ComponentTypes[4] })
100 Вызывает InclusivityGraph.DefineMutualInclusionRule(ComponentTypes[0], { ComponentTypes[1] })
102 Вызывает InclusivityGraph.DefineComplexInclusionRule(FComplexInclusivityFilter({ ComponentTypes[6], ComponentTypes[2] }, EComplexInclusivityFilterMode::AllOf), { ComponentTypes[7], ComponentTypes[5] })
103 Вызывает InclusivityGraph.DefineComplexInclusionRule(FComplexInclusivityFilter({ ComponentTypes[5], ComponentTypes[1] }, EComplexInclusivityFilterMode::AnyOf), { ComponentTypes[8] })
105 Операция — struct FTest { FComponentMask Input; FComponentMask ExpectedOutput; }
110 Объявляет — FTest Tests[] = { { { ComponentTypes[0] }, { ComponentTypes[0], ComponentTypes[1], ComponentTypes[8]} }, // Test Rule A feeding E { { ComponentTypes[3] }, { ComponentTypes[3], ComponentTypes[4], ComponentTypes[5], ComponentTypes[6], ComponentTypes[8] } }, // Test Rule B feeding C feeding E { { ComponentTypes[4] }, { ComponentTypes[4], ComponentTypes[5], ComponentTypes[6], ComponentTypes[8] } }, // Test Rule C and E { { ComponentTypes[2], ComponentTypes[6] }, { ComponentTypes[2], ComponentTypes[5], ComponentTypes[6], ComponentTypes[7], ComponentTypes[8] } }, // Test Rule D which feeds E { { ComponentTypes[2], ComponentTypes[4] }, { ComponentTypes[2], ComponentTypes[4], ComponentTypes[5], ComponentTypes[6], ComponentTypes[7], ComponentTypes[8] } }, // Test Rule C feeding rule D whcih feeds rule E { { ComponentTypes[0], ComponentTypes[2], ComponentTypes[6] }, { ComponentTypes[0], ComponentTypes[1], ComponentTypes[2], ComponentTypes[5], ComponentTypes[6], ComponentTypes[7], ComponentTypes[8] } }, // Test Rule A, C, D and E (A feeds E, C feeds D) };
120 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(Tests); ++Index)
122   Объявляет — const FTest& Test = Tests[Index];
124   Объявляет — FComponentMask Result;
125   Объявляет — FMutualComponentInitializers MutualInitializers;
126   Вызывает InclusivityGraph.ComputeMutuallyInclusiveComponents(EMutuallyInclusiveComponentType::All, Test.Input, Result, MutualInitializers)
130   Вызывает Result.CombineWithBitwiseOR(Test.Input, EBitwiseOperatorFlags::MaxSize)
132   Если (!Result.CompareSetBits(Test.ExpectedOutput) || Result.NumComponents() != Test.ExpectedOutput.NumComponents())
134     Объявляет — auto ToString = [](const FComponentMask& Mask) { TStringBuilder<32> String; for (FComponentMaskIterator It(Mask.Iterate()); It; ++It) { if (String.Len() != 0) { String += TEXT("|"); } String += LexToString(It.GetIndex()); } return FString(String.ToString()); };
149     Вызывает AddError(FString::Printf(TEXT("Test %d failed: result from input %s was %s: expected %s."), Index, *ToString(Test.Input), *ToString(Result), *ToString(Test.ExpectedOutput) ))
158 Возвращает true
```

<a id="sym-1470082"></a>

## FMovieSceneMutuallyInclusiveComponentsTest::RunTest::__anon253cf62a0102

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 135 · function

```
FMovieSceneMutuallyInclusiveComponentsTest::RunTest::__anon253cf62a0102(const FComponentMask& Mask)
```

Лямбда AST · строки 135–147

```
134 Захват лямбды — []
137 Объявляет — TStringBuilder<32> String;
138 Цикл — for (FComponentMaskIterator It(Mask.Iterate()); It; ++It)
140   Если (String.Len() != 0)
142     Обновляет String операцией += с TEXT("|")
144   Обновляет String операцией += с LexToString(It.GetIndex())
146 Возвращает FString(String.ToString())
```

<a id="sym-1470083"></a>

## FMovieSceneEntityMigrationTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 165 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneEntityMigrationTest,"System.Engine.Sequencer.EntitySystem.Migration",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieSceneEntityMigrationTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 165–349

```
176 Объявляет — using namespace UE::MovieScene;
178 Объявляет — FComponentRegistry ComponentRegistry;
179 Объявляет — FEntityManager EntityManager;
181 Объявляет — TGuardValue<FEntityManager*> EntityManagerForDebugging(GEntityManagerForDebuggingVisualizers, &EntityManager);
183 Вызывает EntityManager.SetComponentRegistry(&ComponentRegistry)
185 Объявляет — TComponentTypeID<int32> IntComponentTypes[2];
186 Объявляет — TComponentTypeID<FString> StringComponentTypes[2];
191 Вызывает ComponentRegistry.NewComponentType(&IntComponentTypes[0], TEXT("Int 0"))
192 Вызывает ComponentRegistry.NewComponentType(&IntComponentTypes[1], TEXT("Int 1"))
193 Вызывает ComponentRegistry.NewComponentType(&StringComponentTypes[0], TEXT("String 0"))
194 Вызывает ComponentRegistry.NewComponentType(&StringComponentTypes[1], TEXT("String 1"))
196 Операция — struct FEntityValue { FMovieSceneEntityID ID; FString StringValues[2]; int32 IntValues[2]; uint8 EnabledMask; }
207 Объявляет — constexpr int32 Seed = 0xfeedbeef;
208 Объявляет — FRandomStream RandomStream(Seed);
210 Объявляет — TArray<FEntityValue> AllEntities;
212 Объявляет — auto TestEntities = [this, &AllEntities, &EntityManager, &IntComponentTypes, &StringComponentTypes] { for (const FEntityValue& EntityValue : AllEntities) { FEntityInfo EntityInfo = EntityManager.GetEntity(EntityValue.ID); if (EntityValue.EnabledMask == 0) { UTEST_TRUE(TEXT("Entity Is Empty"), EntityInfo.Data.Allocation == nullptr); } else if (EntityInfo.Data.Allocation) { UTEST_EQUAL(TEXT("Entity ID"), EntityValue.ID, EntityInfo.Data.Allocation->GetEntityIDs()[EntityInfo.Data.ComponentOffset]); } else { AddError(TEXT("Entity ID has no data but should")); return false; } TComponentLock<TReadOptional<int32>> IntValue0 = EntityManager.ReadComponent(EntityValue.ID, IntComponentTypes[0]); TComponentLock<TReadOptional<int32>> IntValue1 = EntityManager.ReadComponent(EntityValue.ID, IntComponentTypes[1]); bool ShouldHaveIntComponents[] = { static_cast<bool>(EntityValue.EnabledMask & (1 << 0)), static_cast<bool>(EntityValue.EnabledMask & (1 << 1)), }; UTEST_EQUAL(TEXT("Has Int Value 0"), IntValue0.IsValid(), ShouldHaveIntComponents[0]); UTEST_EQUAL(TEXT("Has Int Value 1"), IntValue1.IsValid(), ShouldHaveIntComponents[1]); if (ShouldHaveIntComponents[0] && IntValue0) { UTEST_EQUAL(TEXT("Int Value 0"), *IntValue0.AsPtr(), EntityValue.IntValues[0]) } if (ShouldHaveIntComponents[1] && IntValue1) { UTEST_EQUAL(TEXT("Int Value 1"), *IntValue1.AsPtr(), EntityValue.IntValues[1]) } TComponentLock<TReadOptional<FString>> StringValue0 = EntityManager.ReadComponent(EntityValue.ID, StringComponentTypes[0]); TComponentLock<TReadOptional<FString>> StringValue1 = EntityManager.ReadComponent(EntityValue.ID, StringComponentTypes[1]); bool ShouldHaveStringComponents[] = { static_cast<bool>(EntityValue.EnabledMask & (1 << 2)), static_cast<bool>(EntityValue.EnabledMask & (1 << 3)), }; UTEST_EQUAL(TEXT("Has String Value 0"), StringValue0.IsValid(), ShouldHaveStringComponents[0]); UTEST_EQUAL(TEXT("Has String Value 1"), StringValue1.IsValid(), ShouldHaveStringComponents[1]); if (ShouldHaveStringComponents[0] && StringValue0) { UTEST_EQUAL(TEXT("String Value 0"), *StringValue0.AsPtr(), EntityValue.StringValues[0]) } if (ShouldHaveStringComponents[1] && StringValue1) { UTEST_EQUAL(TEXT("String Value 1"), *StringValue1.AsPtr(), EntityValue.StringValues[1]) } } return true; };
275 Объявляет — constexpr int32 NumTypes = 16;
276 Объявляет — constexpr int32 NumPerType = 10;
277 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumTypes; ++TypeIndex)
279   Объявляет — const uint8 ComponentMask = TypeIndex;
282   Цикл — for (int32 EntityIndex = 0; EntityIndex < NumPerType; ++EntityIndex)
284     Объявляет — FEntityValue NewValue;
285     Записывает в NewValue.IntValues[0] значение FMath::RandRange(0, 100)
286     Записывает в NewValue.IntValues[1] значение FMath::RandRange(0, 100)
287     Записывает в NewValue.StringValues[0] значение FString::Printf(TEXT("String Value %i"), FMath::RandRange(0, 100))
288     Записывает в NewValue.StringValues[1] значение FString::Printf(TEXT("String Value %i"), FMath::RandRange(0, 100))
289     Записывает в NewValue.EnabledMask значение ComponentMask
291     Записывает в NewValue.ID значение FEntityBuilder() .AddConditional(IntComponentTypes[0], NewValue.IntValues[0], (ComponentMask & 1 << 0)) .AddConditional(IntComponentTypes[1], NewValue.IntValues[1], (ComponentMask & 1 << 1)) .AddConditional(StringComponentTypes[0], NewValue.StringValues[0], (ComponentMask & 1 << 2)) .AddConditional(StringComponentTypes[1], NewValue.StringValues[1], (ComponentMask & 1 << 3)) .CreateEntity(&EntityManager)
298     Вызывает AllEntities.Emplace(MoveTemp(NewValue))
303 Цикл — for (int32 i = 0; i < AllEntities.Num()-2; i++)
305   Объявляет — const int32 j = RandomStream.RandRange(i+1, AllEntities.Num() - 1);
306   Вызывает AllEntities.Swap(i, j)
310 Цикл — for (int32 Index = 0; Index < AllEntities.Num(); ++Index)
312   Объявляет — const uint8 NewType = RandomStream.RandRange(0, 0b1111);
314   Вызывает AddInfo(FString::Printf(TEXT("Mutating entity index %i from %i to %i"), Index, (int32)AllEntities[Index].EnabledMask, (int32)NewType))
316   Записывает в AllEntities[Index].EnabledMask значение NewType
318   Цикл — for (int32 IntIndex = 0; IntIndex < 2; ++IntIndex)
320     Если (NewType & (1 << IntIndex))
322       Вызывает EntityManager.AddComponent(AllEntities[Index].ID, IntComponentTypes[IntIndex], AllEntities[Index].IntValues[IntIndex])
324     Иначе
326       Вызывает EntityManager.RemoveComponent(AllEntities[Index].ID, IntComponentTypes[IntIndex])
330   Цикл — for (int32 StringIndex = 0; StringIndex < 2; ++StringIndex)
332     Если (NewType & (0x4 << StringIndex))
334       Вызывает EntityManager.AddComponent(AllEntities[Index].ID, StringComponentTypes[StringIndex], AllEntities[Index].StringValues[StringIndex])
336     Иначе
338       Вызывает EntityManager.RemoveComponent(AllEntities[Index].ID, StringComponentTypes[StringIndex])
342   Если (!TestEntities())
344     Возвращает false
348 Возвращает true
```

<a id="sym-1470084"></a>

## FMovieSceneEntityMigrationTest::RunTest::__anon253cf62a0202

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 213 · function

```
FMovieSceneEntityMigrationTest::RunTest::__anon253cf62a0202
```

Лямбда AST с фрагментами · строки 213–273

```
212 Захват лямбды — [this, &AllEntities, &EntityManager, &IntComponentTypes, &StringComponentTypes]
214 Перебор — for (const FEntityValue& EntityValue : AllEntities)
216   Объявляет — FEntityInfo EntityInfo = EntityManager.GetEntity(EntityValue.ID);
218   Если (EntityValue.EnabledMask == 0)
220     Вызывает UTEST_TRUE(TEXT("Entity Is Empty"), EntityInfo.Data.Allocation == nullptr)
222   Иначе
222     Если (EntityInfo.Data.Allocation)
224       Вызывает UTEST_EQUAL(TEXT("Entity ID"), EntityValue.ID, EntityInfo.Data.Allocation->GetEntityIDs()[EntityInfo.Data.ComponentOffset])
226     Иначе
228       Вызывает AddError(TEXT("Entity ID has no data but should"))
229       Возвращает false
232   Объявляет — TComponentLock<TReadOptional<int32>> IntValue0 = EntityManager.ReadComponent(EntityValue.ID, IntComponentTypes[0]);
233   Объявляет — TComponentLock<TReadOptional<int32>> IntValue1 = EntityManager.ReadComponent(EntityValue.ID, IntComponentTypes[1]);
235   Объявляет — bool ShouldHaveIntComponents[] = { static_cast<bool>(EntityValue.EnabledMask & (1 << 0)), static_cast<bool>(EntityValue.EnabledMask & (1 << 1)), };
240   Вызывает UTEST_EQUAL(TEXT("Has Int Value 0"), IntValue0.IsValid(), ShouldHaveIntComponents[0])
241   Вызывает UTEST_EQUAL(TEXT("Has Int Value 1"), IntValue1.IsValid(), ShouldHaveIntComponents[1])
243   Если (ShouldHaveIntComponents[0] && IntValue0)
245     Вызывает UTEST_EQUAL(TEXT("Int Value 0"), *IntValue0.AsPtr(), EntityValue.IntValues[0])
247   Если (ShouldHaveIntComponents[1] && IntValue1)
249     Вызывает UTEST_EQUAL(TEXT("Int Value 1"), *IntValue1.AsPtr(), EntityValue.IntValues[1])
252   Объявляет — TComponentLock<TReadOptional<FString>> StringValue0 = EntityManager.ReadComponent(EntityValue.ID, StringComponentTypes[0]);
253   Объявляет — TComponentLock<TReadOptional<FString>> StringValue1 = EntityManager.ReadComponent(EntityValue.ID, StringComponentTypes[1]);
255   Объявляет — bool ShouldHaveStringComponents[] = { static_cast<bool>(EntityValue.EnabledMask & (1 << 2)), static_cast<bool>(EntityValue.EnabledMask & (1 << 3)), };
260   Вызывает UTEST_EQUAL(TEXT("Has String Value 0"), StringValue0.IsValid(), ShouldHaveStringComponents[0])
261   Вызывает UTEST_EQUAL(TEXT("Has String Value 1"), StringValue1.IsValid(), ShouldHaveStringComponents[1])
263   Если (ShouldHaveStringComponents[0] && StringValue0)
265     Вызывает UTEST_EQUAL(TEXT("String Value 0"), *StringValue0.AsPtr(), EntityValue.StringValues[0])
267   Если (ShouldHaveStringComponents[1] && StringValue1)
269     Вызывает UTEST_EQUAL(TEXT("String Value 1"), *StringValue1.AsPtr(), EntityValue.StringValues[1])
272 Возвращает true
```

<a id="sym-1470085"></a>

## FMovieSceneBlendTargetComponentTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 355 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneBlendTargetComponentTest,"System.Engine.Sequencer.EntitySystem.BlendTargetComponent",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieSceneBlendTargetComponentTest::RunTest(const FString & Parameters)
```

AST · строки 355–635

```
362 Объявляет — using namespace UE::MovieScene;
364 Объявляет — auto CompareBlendTarget = [this](const FHierarchicalBlendTarget& BlendTarget, TArrayView<const int16> Expected, const TCHAR* InTestName) { TArrayView<const int16> Result = BlendTarget.AsArray(); if (Result.Num() != Expected.Num() || !CompareItems(Result.GetData(), Expected.GetData(), Result.Num())) { TStringBuilder<128> ErrorString; ErrorString.Appendf(TEXT("Test %s: Blend Target does not match the expected result ("), InTestName); ErrorString.Join(Result, TEXT(",")); ErrorString.Append(TEXT(" != ")); ErrorString.Join(Expected, TEXT(",")); ErrorString.Append(TEXT(")")); this->AddError(ErrorString.ToString()); } };
381 Объявляет — FHierarchicalBlendTarget BlendTarget;
382 Вызывает BlendTarget.Add(0)
383 Вызывает BlendTarget.Add(100)
384 Вызывает BlendTarget.Add(-100)
385 Вызывает BlendTarget.Add(-10)
386 Вызывает BlendTarget.Add(10)
387 Вызывает BlendTarget.Add(500)
388 Вызывает BlendTarget.Add(1000)
390 Вызывает this->TestEqual(TEXT("Inline Basic Capacity"), BlendTarget.GetCapacity(), 7)
391 Вызывает CompareBlendTarget(BlendTarget, { 1000, 500, 100, 10, 0, -10, -100 }, TEXT("Inline Basic"))
393 Операция — (void)GetTypeHash(BlendTarget)
398 Объявляет — FHierarchicalBlendTarget BlendTarget;
399 Вызывает BlendTarget.Add(0)
400 Вызывает BlendTarget.Add(100)
401 Вызывает BlendTarget.Add(-100)
402 Вызывает BlendTarget.Add(-10)
403 Вызывает BlendTarget.Add(10)
404 Вызывает BlendTarget.Add(500)
405 Вызывает BlendTarget.Add(1000)
406 Вызывает BlendTarget.Add(0)
407 Вызывает BlendTarget.Add(100)
408 Вызывает BlendTarget.Add(-100)
409 Вызывает BlendTarget.Add(-10)
410 Вызывает BlendTarget.Add(10)
411 Вызывает BlendTarget.Add(500)
412 Вызывает BlendTarget.Add(1000)
414 Вызывает this->TestEqual(TEXT("Inline Duplicate Capacity"), BlendTarget.GetCapacity(), 7)
415 Вызывает CompareBlendTarget(BlendTarget, { 1000, 500, 100, 10, 0, -10, -100 }, TEXT("Inline Duplicate"))
417 Операция — (void)GetTypeHash(BlendTarget)
422 Объявляет — FHierarchicalBlendTarget BlendTarget;
423 Вызывает BlendTarget.Add(0)
424 Вызывает BlendTarget.Add(100)
425 Вызывает BlendTarget.Add(-100)
426 Вызывает BlendTarget.Add(-10)
427 Вызывает BlendTarget.Add(10)
428 Вызывает BlendTarget.Add(500)
429 Вызывает BlendTarget.Add(1000)
431 Вызывает this->TestEqual(TEXT("Inline Basic Capacity"), BlendTarget.GetCapacity(), 7)
432 Вызывает CompareBlendTarget(BlendTarget, { 1000, 500, 100, 10, 0, -10, -100 }, TEXT("Inline Basic"))
434 Операция — (void)GetTypeHash(BlendTarget)
439 Объявляет — FRandomStream RandomStream;
440 Вызывает RandomStream.GenerateNewSeed()
442 Объявляет — FHierarchicalBlendTarget BlendTarget;
443 Объявляет — TSet<int16> ExpectedSet;
445 Цикл — for (int16 Index = 0; Index < 25; ++Index)
447   Объявляет — const int16 Value = static_cast<int16>(FMath::RandRange(-10000, 10000));
448   Вызывает BlendTarget.Add(Value)
449   Вызывает ExpectedSet.Add(Value)
452 Объявляет — TArray<int16> Expected = ExpectedSet.Array();
453 Вызывает Algo::Sort(Expected, TGreater<>())
455 Вызывает this->TestEqual(TEXT("Basic Heap Capacity"), BlendTarget.GetCapacity(), 32)
456 Вызывает CompareBlendTarget(BlendTarget, Expected, TEXT("Basic Heap"))
458 Операция — (void)GetTypeHash(BlendTarget)
463 Объявляет — FRandomStream RandomStream;
464 Вызывает RandomStream.GenerateNewSeed()
466 Объявляет — FHierarchicalBlendTarget BlendTarget;
467 Объявляет — TSet<int16> ExpectedSet;
469 Цикл — for (int16 Index = 0; Index < 25; ++Index)
471   Объявляет — const int16 Value = static_cast<int16>(FMath::RandRange(-10000, 10000));
472   Вызывает BlendTarget.Add(Value)
473   Вызывает ExpectedSet.Add(Value)
476 Перебор — for (int16 Expected : ExpectedSet)
478   Вызывает BlendTarget.Add(Expected)
481 Объявляет — TArray<int16> Expected = ExpectedSet.Array();
482 Вызывает Algo::Sort(Expected, TGreater<>())
484 Вызывает this->TestEqual(TEXT("Duplicate Heap Capacity"), BlendTarget.GetCapacity(), 32)
485 Вызывает CompareBlendTarget(BlendTarget, Expected, TEXT("Duplicate Heap"))
487 Операция — (void)GetTypeHash(BlendTarget)
492 Объявляет — FRandomStream RandomStream;
493 Вызывает RandomStream.GenerateNewSeed()
495 Объявляет — FHierarchicalBlendTarget BlendTarget[2];
496 Объявляет — TSet<int16> ExpectedSet[2];
498 Цикл — for (int16 Index = 0; Index < 25; ++Index)
500   Объявляет — const int16 Value1 = static_cast<int16>(FMath::RandRange(-10000, 10000));
501   Объявляет — const int16 Value2 = static_cast<int16>(FMath::RandRange(-10000, 10000));
502   Вызывает BlendTarget[0].Add(Value1)
503   Вызывает ExpectedSet[0].Add(Value1)
504   Вызывает BlendTarget[1].Add(Value2)
505   Вызывает ExpectedSet[1].Add(Value2)
508 Объявляет — TArray<int16> Expected[2] = { ExpectedSet[0].Array(), ExpectedSet[1].Array() };
509 Вызывает Algo::Sort(Expected[0], TGreater<>())
510 Вызывает Algo::Sort(Expected[1], TGreater<>())
515 Объявляет — FHierarchicalBlendTarget BlendTargetCopy(BlendTarget[0]);
516 Вызывает CompareBlendTarget(BlendTargetCopy, Expected[0], TEXT("Copy 1"))
517 Вызывает CompareBlendTarget(BlendTarget[0], Expected[0], TEXT("Copied From 2"))
519 Операция — (void)GetTypeHash(BlendTargetCopy)
520 Операция — (void)GetTypeHash(BlendTarget[0])
523 Записывает в BlendTargetCopy значение BlendTarget[1]
524 Вызывает CompareBlendTarget(BlendTargetCopy, Expected[1], TEXT("Copy 2"))
525 Вызывает CompareBlendTarget(BlendTarget[1], Expected[1], TEXT("Copied From 2"))
527 Операция — (void)GetTypeHash(BlendTargetCopy)
528 Операция — (void)GetTypeHash(BlendTarget[1])
533 Объявляет — FHierarchicalBlendTarget BlendTargetCopy1(BlendTarget[0]);
534 Объявляет — FHierarchicalBlendTarget BlendTargetCopy2(BlendTarget[1]);
537 Объявляет — FHierarchicalBlendTarget BlendTargetMoved(MoveTemp(BlendTargetCopy1));
538 Вызывает CompareBlendTarget(BlendTargetMoved, Expected[0], TEXT("Move 1"))
539 Вызывает CompareBlendTarget(BlendTargetCopy1, FHierarchicalBlendTarget().AsArray(), TEXT("Moved From 1"))
541 Операция — (void)GetTypeHash(BlendTargetMoved)
542 Операция — (void)GetTypeHash(BlendTargetCopy1)
545 Записывает в BlendTargetMoved значение MoveTemp(BlendTargetCopy2)
546 Вызывает CompareBlendTarget(BlendTargetMoved, Expected[1], TEXT("Move 2"))
547 Вызывает CompareBlendTarget(BlendTargetCopy2, FHierarchicalBlendTarget().AsArray(), TEXT("Moved From 2"))
549 Операция — (void)GetTypeHash(BlendTargetMoved)
550 Операция — (void)GetTypeHash(BlendTargetCopy2)
555 Объявляет — FRandomStream Random(0xfeedbeef);
557 Объявляет — auto MakeBlendTarget = [&Random](int32 Size) { FHierarchicalBlendTarget Target; while (--Size >= 0) { Target.Add(Random.RandHelper(MAX_int16)); } return Target; };
567 Объявляет — auto CopyConstruct = [&MakeBlendTarget](int32 Size1) { FHierarchicalBlendTarget A = MakeBlendTarget(Size1); FHierarchicalBlendTarget B(A); check(A.AsArray().GetData() != B.AsArray().GetData()); };
574 Объявляет — auto CopyAssign = [&MakeBlendTarget](int32 Size1, int32 Size2) { FHierarchicalBlendTarget A = MakeBlendTarget(Size1); FHierarchicalBlendTarget B = MakeBlendTarget(Size2); A = B; check(A.AsArray().GetData() != B.AsArray().GetData()); };
582 Объявляет — auto MoveConstruct = [&MakeBlendTarget](int32 Size1) { FHierarchicalBlendTarget A = MakeBlendTarget(Size1); FHierarchicalBlendTarget B(MoveTemp(A)); check(A.AsArray().GetData() != B.AsArray().GetData()); };
589 Объявляет — auto MoveAssign = [&MakeBlendTarget](int32 Size1, int32 Size2) { FHierarchicalBlendTarget A = MakeBlendTarget(Size1); FHierarchicalBlendTarget B = MakeBlendTarget(Size2); A = MoveTemp(B); check(A.AsArray().GetData() != B.AsArray().GetData()); };
599 Вызывает CopyConstruct(5)
600 Вызывает CopyAssign(5, 7)
601 Вызывает MoveConstruct(5)
602 Вызывает MoveAssign(5, 7)
605 Вызывает CopyConstruct(5)
606 Вызывает CopyAssign(5, 15)
607 Вызывает MoveConstruct(5)
608 Вызывает MoveAssign(5, 15)
611 Вызывает CopyConstruct(15)
612 Вызывает CopyAssign(15, 5)
613 Вызывает MoveConstruct(15)
614 Вызывает MoveAssign(15, 5)
617 Вызывает CopyConstruct(9)
618 Вызывает CopyAssign(9, 15)
619 Вызывает MoveConstruct(9)
620 Вызывает MoveAssign(9, 15)
623 Вызывает CopyConstruct(35)
624 Вызывает CopyAssign(35, 15)
625 Вызывает MoveConstruct(35)
626 Вызывает MoveAssign(35, 15)
629 Вызывает CopyConstruct(15)
630 Вызывает CopyAssign(15, 35)
631 Вызывает MoveConstruct(15)
632 Вызывает MoveAssign(15, 35)
634 Возвращает true
```

<a id="sym-1470086"></a>

## FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0302

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 365 · function

```
FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0302(const FHierarchicalBlendTarget& BlendTarget, TArrayView<const int16> Expected, const TCHAR* InTestName)
```

Лямбда AST · строки 365–377

```
364 Захват лямбды — [this]
366 Объявляет — TArrayView<const int16> Result = BlendTarget.AsArray();
367 Если (Result.Num() != Expected.Num() || !CompareItems(Result.GetData(), Expected.GetData(), Result.Num()))
369   Объявляет — TStringBuilder<128> ErrorString;
370   Вызывает ErrorString.Appendf(TEXT("Test %s: Blend Target does not match the expected result ("), InTestName)
371   Вызывает ErrorString.Join(Result, TEXT(","))
372   Вызывает ErrorString.Append(TEXT(" != "))
373   Вызывает ErrorString.Join(Expected, TEXT(","))
374   Вызывает ErrorString.Append(TEXT(")"))
375   Вызывает this->AddError(ErrorString.ToString())
```

<a id="sym-1470087"></a>

## FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0402

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 558 · function

```
FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0402(int32 Size)
```

Лямбда AST · строки 558–565

```
557 Захват лямбды — [&Random]
559 Объявляет — FHierarchicalBlendTarget Target;
560 Цикл с условием — while (--Size >= 0)
562   Вызывает Target.Add(Random.RandHelper(MAX_int16))
564 Возвращает Target
```

<a id="sym-1470088"></a>

## FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0502

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 568 · function

```
FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0502(int32 Size1)
```

Лямбда AST · строки 568–573

```
567 Захват лямбды — [&MakeBlendTarget]
569 Объявляет — FHierarchicalBlendTarget A = MakeBlendTarget(Size1);
570 Объявляет — FHierarchicalBlendTarget B(A);
572 Вызывает check(A.AsArray().GetData() != B.AsArray().GetData())
```

<a id="sym-1470089"></a>

## FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0602

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 575 · function

```
FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0602(int32 Size1, int32 Size2)
```

Лямбда AST · строки 575–581

```
574 Захват лямбды — [&MakeBlendTarget]
576 Объявляет — FHierarchicalBlendTarget A = MakeBlendTarget(Size1);
577 Объявляет — FHierarchicalBlendTarget B = MakeBlendTarget(Size2);
578 Записывает в A значение B
580 Вызывает check(A.AsArray().GetData() != B.AsArray().GetData())
```

<a id="sym-1470090"></a>

## FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0702

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 583 · function

```
FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0702(int32 Size1)
```

Лямбда AST · строки 583–588

```
582 Захват лямбды — [&MakeBlendTarget]
584 Объявляет — FHierarchicalBlendTarget A = MakeBlendTarget(Size1);
585 Объявляет — FHierarchicalBlendTarget B(MoveTemp(A));
587 Вызывает check(A.AsArray().GetData() != B.AsArray().GetData())
```

<a id="sym-1470091"></a>

## FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0802

Source/Runtime/MovieScene/Private/Tests/MovieSceneEntitySystemTypesTests.cpp, строка 590 · function

```
FMovieSceneBlendTargetComponentTest::RunTest::__anon253cf62a0802(int32 Size1, int32 Size2)
```

Лямбда AST · строки 590–596

```
589 Захват лямбды — [&MakeBlendTarget]
591 Объявляет — FHierarchicalBlendTarget A = MakeBlendTarget(Size1);
592 Объявляет — FHierarchicalBlendTarget B = MakeBlendTarget(Size2);
593 Записывает в A значение MoveTemp(B)
595 Вызывает check(A.AsArray().GetData() != B.AsArray().GetData())
```

<a id="sym-1470092"></a>

## UE::MovieScene::Tests::FTestSimpleCapability::FTestSimpleCapability

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 22 · function

```
UE::MovieScene::Tests::FTestSimpleCapability::FTestSimpleCapability()
```

AST · строки 22–24

```
23 Инициализирует — : IntValue(0)
24 Пустое тело функции.
```

<a id="sym-1470093"></a>

## UE::MovieScene::Tests::FTestSimpleCapability::FTestSimpleCapability

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 25 · function

```
UE::MovieScene::Tests::FTestSimpleCapability::FTestSimpleCapability(int32 InIntValue,const FString & InStringValue)
```

AST · строки 25–28

```
26 Инициализирует — : IntValue(InIntValue) , StringValue(InStringValue)
28 Пустое тело функции.
```

<a id="sym-1470094"></a>

## UE::MovieScene::Tests::FTestSimpleCapability::~FTestSimpleCapability

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 29 · function

```
UE::MovieScene::Tests::FTestSimpleCapability::~FTestSimpleCapability()
```

AST · строки 29–32

```
31 Операция — ++TimesDestroyed
```

<a id="sym-1470095"></a>

## UE::MovieScene::Tests::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 37 · prototype

```
UE::MovieScene::Tests::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY(FTestSimpleCapability)
```

[Одноимённые определения макроса](macros.md#macro-1933)

<a id="sym-1470096"></a>

## UE::MovieScene::Tests::FTestCapabilityBase::~FTestCapabilityBase

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 57 · function

```
UE::MovieScene::Tests::FTestCapabilityBase::~FTestCapabilityBase()
```

AST · строки 57–57

```
57 Операция — ++TimesDestroyedBase
```

<a id="sym-1470097"></a>

## UE::MovieScene::Tests::FTestCapabilityBase::GetIntValue

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 59 · function

```
int32 UE::MovieScene::Tests::FTestCapabilityBase::GetIntValue()
```

AST · строки 59–59

```
59 Возвращает 0
```

<a id="sym-1470098"></a>

## UE::MovieScene::Tests::FTestCapabilityBase::GetStringValue

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 60 · function

```
FString UE::MovieScene::Tests::FTestCapabilityBase::GetStringValue()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает FString()
```

<a id="sym-1470099"></a>

## UE::MovieScene::Tests::FTestCapabilityBase::DoSomething

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 61 · prototype

```
void UE::MovieScene::Tests::FTestCapabilityBase::DoSomething()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1470100"></a>

## UE::MovieScene::Tests::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 66 · prototype

```
UE::MovieScene::Tests::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY(FTestCapabilityBase)
```

[Одноимённые определения макроса](macros.md#macro-1933)

<a id="sym-1470101"></a>

## UE::MovieScene::Tests::FTestCapabilityDerived::FTestCapabilityDerived

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 77 · function

```
UE::MovieScene::Tests::FTestCapabilityDerived::FTestCapabilityDerived(int32 InIntValue,const FString & InStringValue)
```

AST · строки 77–80

```
78 Инициализирует — : IntValue(InIntValue) , StringValue(InStringValue)
80 Пустое тело функции.
```

<a id="sym-1470102"></a>

## UE::MovieScene::Tests::FTestCapabilityDerived::~FTestCapabilityDerived

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 81 · function

```
UE::MovieScene::Tests::FTestCapabilityDerived::~FTestCapabilityDerived()
```

AST · строки 81–81

```
81 Операция — ++TimesDestroyedDerived
```

<a id="sym-1470103"></a>

## UE::MovieScene::Tests::FTestCapabilityDerived::GetIntValue

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 83 · function

```
int32 UE::MovieScene::Tests::FTestCapabilityDerived::GetIntValue()
```

AST · строки 83–83

```
83 Возвращает IntValue
```

<a id="sym-1470104"></a>

## UE::MovieScene::Tests::FTestCapabilityDerived::GetStringValue

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 84 · function

```
FString UE::MovieScene::Tests::FTestCapabilityDerived::GetStringValue()
```

AST · строки 84–84

```
84 Возвращает StringValue
```

<a id="sym-1470105"></a>

## UE::MovieScene::Tests::FTestCapabilityDerived::DoSomething

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 85 · function

```
void UE::MovieScene::Tests::FTestCapabilityDerived::DoSomething()
```

AST · строки 85–85

```
85 Операция — ++IntValue
```

<a id="sym-1470106"></a>

## UE::MovieScene::Tests::FTestInvalidatableCapability::InvalidateCachedData

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 95 · function

```
void UE::MovieScene::Tests::FTestInvalidatableCapability::InvalidateCachedData(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 95–98

```
97 Операция — ++TimesInvalidated
```

<a id="sym-1470107"></a>

## UE::MovieScene::Tests::FTestSimpleCapabilityDerived::FTestSimpleCapabilityDerived

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 110 · function

```
UE::MovieScene::Tests::FTestSimpleCapabilityDerived::FTestSimpleCapabilityDerived()
```

AST · строки 110–111

```
111 Пустое тело функции.
```

<a id="sym-1470108"></a>

## UE::MovieScene::Tests::FTestSimpleCapabilityDerived::FTestSimpleCapabilityDerived

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 112 · function

```
UE::MovieScene::Tests::FTestSimpleCapabilityDerived::FTestSimpleCapabilityDerived(int32 InIntValue,const FString & InStringValue)
```

AST · строки 112–114

```
113 Инициализирует — : FTestSimpleCapability(InIntValue, InStringValue)
114 Пустое тело функции.
```

<a id="sym-1470109"></a>

## UE::MovieScene::Tests::FTestSimpleCapabilityDerived::~FTestSimpleCapabilityDerived

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 115 · function

```
UE::MovieScene::Tests::FTestSimpleCapabilityDerived::~FTestSimpleCapabilityDerived()
```

AST · строки 115–118

```
117 Операция — ++TimesDestroyedDerived
```

<a id="sym-1470110"></a>

## UE::MovieScene::Tests::FTestSimpleCapabilityDerivedWithInterface::InvalidateCachedData

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 128 · function

```
void UE::MovieScene::Tests::FTestSimpleCapabilityDerivedWithInterface::InvalidateCachedData(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 128–131

```
130 Операция — ++TimesInvalidated
```

<a id="sym-1470111"></a>

## FMovieScenePlaybackCapabilitiesSimpleTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 139 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackCapabilitiesSimpleTest,"System.Engine.Sequencer.Capabilities.Simple",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackCapabilitiesSimpleTest::RunTest(const FString & Parameters)
```

AST · строки 139–162

```
141 Объявляет — using namespace UE::MovieScene;
142 Объявляет — using namespace UE::MovieScene::Tests;
144 Записывает в FTestSimpleCapability::TimesDestroyed значение 0
146 Объявляет — FPlaybackCapabilities Caps;
147 Вызывает UTEST_FALSE("No capability", Caps.HasCapability<FTestSimpleCapability>())
149 Объявляет — FTestSimpleCapability& SimpleCap = Caps.AddCapability<FTestSimpleCapability>(42, TEXT("Just a test"));
150 Вызывает UTEST_EQUAL("Int value", SimpleCap.IntValue, 42)
151 Вызывает UTEST_EQUAL("String value", SimpleCap.StringValue, TEXT("Just a test"))
153 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestSimpleCapability>())
155 Объявляет — FTestSimpleCapability* SimpleCap2 = Caps.FindCapability<FTestSimpleCapability>();
156 Вызывает UTEST_NOT_NULL("Retrived test capacity", SimpleCap2)
157 Вызывает UTEST_EQUAL("Same capacity?", SimpleCap2, &SimpleCap)
159 Вызывает UTEST_EQUAL("Destroyed", FTestSimpleCapability::TimesDestroyed, 1)
161 Возвращает true
```

<a id="sym-1470112"></a>

## FMovieScenePlaybackCapabilitiesInlineInterfaceTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 167 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackCapabilitiesInlineInterfaceTest,"System.Engine.Sequencer.Capabilities.InlineInterface",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackCapabilitiesInlineInterfaceTest::RunTest(const FString & Parameters)
```

AST · строки 167–192

```
169 Объявляет — using namespace UE::MovieScene;
170 Объявляет — using namespace UE::MovieScene::Tests;
172 Записывает в FTestCapabilityBase::TimesDestroyedBase значение 0
173 Записывает в FTestCapabilityDerived::TimesDestroyedDerived значение 0
175 Объявляет — FPlaybackCapabilities Caps;
176 Вызывает UTEST_FALSE("No capability", Caps.HasCapability<FTestCapabilityBase>())
178 Объявляет — FTestCapabilityBase& InterfaceCap = Caps.AddCapability<FTestCapabilityDerived>(42, TEXT("Just a test"));
179 Вызывает UTEST_EQUAL("Int value", InterfaceCap.GetIntValue(), 42)
180 Вызывает UTEST_EQUAL("String value", InterfaceCap.GetStringValue(), TEXT("Just a test"))
182 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestCapabilityBase>())
184 Объявляет — FTestCapabilityBase* InterfaceCap2 = Caps.FindCapability<FTestCapabilityBase>();
185 Вызывает UTEST_NOT_NULL("Retrived interface capacity", InterfaceCap2)
186 Вызывает UTEST_EQUAL("Same capacity?", InterfaceCap2, &InterfaceCap)
188 Вызывает UTEST_EQUAL("Times destroyed", FTestCapabilityBase::TimesDestroyedBase, 1)
189 Вызывает UTEST_EQUAL("Times destroyed", FTestCapabilityDerived::TimesDestroyedDerived, 1)
191 Возвращает true
```

<a id="sym-1470113"></a>

## FMovieScenePlaybackCapabilitiesRawPointerTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 197 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackCapabilitiesRawPointerTest,"System.Engine.Sequencer.Capabilities.RawPointer",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackCapabilitiesRawPointerTest::RunTest(const FString & Parameters)
```

AST · строки 197–222

```
199 Объявляет — using namespace UE::MovieScene;
200 Объявляет — using namespace UE::MovieScene::Tests;
202 Записывает в FTestSimpleCapability::TimesDestroyed значение 0
204 Объявляет — FTestSimpleCapability ActualCap;
206 Объявляет — FPlaybackCapabilities Caps;
207 Вызывает UTEST_FALSE("No capability", Caps.HasCapability<FTestSimpleCapability>())
209 Объявляет — FTestSimpleCapability& PtrCap = Caps.AddCapabilityRaw<FTestSimpleCapability>(&ActualCap);
210 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestSimpleCapability>())
212 Объявляет — FTestSimpleCapability* PtrCap2 = Caps.FindCapability<FTestSimpleCapability>();
213 Вызывает UTEST_NOT_NULL("Retrived test capacity", PtrCap2)
214 Вызывает UTEST_EQUAL("Same capacity?", PtrCap2, &PtrCap)
215 Вызывает UTEST_EQUAL("Same capacity?", PtrCap2, &ActualCap)
217 Вызывает UTEST_EQUAL("Not destroyed", FTestSimpleCapability::TimesDestroyed, 0)
219 Вызывает UTEST_EQUAL("Destroyed", FTestSimpleCapability::TimesDestroyed, 1)
221 Возвращает true
```

<a id="sym-1470114"></a>

## FMovieScenePlaybackCapabilitiesSharedTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 227 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackCapabilitiesSharedTest,"System.Engine.Sequencer.Capabilities.Shared",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackCapabilitiesSharedTest::RunTest(const FString & Parameters)
```

AST · строки 227–255

```
229 Объявляет — using namespace UE::MovieScene;
230 Объявляет — using namespace UE::MovieScene::Tests;
232 Записывает в FTestSimpleCapability::TimesDestroyed значение 0
234 Объявляет — TSharedRef<FTestSimpleCapability> ActualCap = MakeShared<FTestSimpleCapability>();
235 Вызывает UTEST_EQUAL("Ref count", ActualCap.GetSharedReferenceCount(), 1)
237 Объявляет — FPlaybackCapabilities Caps;
238 Вызывает UTEST_FALSE("No capability", Caps.HasCapability<FTestSimpleCapability>())
240 Объявляет — FTestSimpleCapability& PtrCap = Caps.AddCapabilityShared<FTestSimpleCapability>(ActualCap);
241 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestSimpleCapability>())
242 Вызывает UTEST_EQUAL("Ref count", ActualCap.GetSharedReferenceCount(), 2)
244 Объявляет — FTestSimpleCapability* PtrCap2 = Caps.FindCapability<FTestSimpleCapability>();
245 Вызывает UTEST_NOT_NULL("Retrived test capacity", PtrCap2)
246 Вызывает UTEST_EQUAL("Same capacity?", PtrCap2, &PtrCap)
247 Вызывает UTEST_EQUAL("Same capacity?", PtrCap2, ActualCap.ToSharedPtr().Get())
249 Вызывает UTEST_EQUAL("Not destroyed", FTestSimpleCapability::TimesDestroyed, 0)
250 Вызывает UTEST_EQUAL("Ref count", ActualCap.GetSharedReferenceCount(), 1)
252 Вызывает UTEST_EQUAL("Destroyed", FTestSimpleCapability::TimesDestroyed, 1)
254 Возвращает true
```

<a id="sym-1470115"></a>

## FMovieScenePlaybackCapabilitiesInvalidateTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 260 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackCapabilitiesInvalidateTest,"System.Engine.Sequencer.Capabilities.Invalidate",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackCapabilitiesInvalidateTest::RunTest(const FString & Parameters)
```

AST · строки 260–307

```
262 Объявляет — using namespace UE::MovieScene;
263 Объявляет — using namespace UE::MovieScene::Tests;
267 Объявляет — FPlaybackCapabilities Caps;
268 Объявляет — FTestInvalidatableCapability& Cap = Caps.AddCapability<FTestInvalidatableCapability>();
269 Вызывает UTEST_EQUAL("Not invalidated", Cap.TimesInvalidated, 0)
270 Вызывает Caps.InvalidateCachedData(nullptr)
271 Вызывает UTEST_EQUAL("Invalidated", Cap.TimesInvalidated, 1)
276 Объявляет — FPlaybackCapabilities Caps;
277 Объявляет — FTestSimpleCapability& Cap = Caps.AddCapability<FTestSimpleCapabilityDerivedWithInterface>();
278 Объявляет — FTestSimpleCapabilityDerivedWithInterface* ActualCap = static_cast<FTestSimpleCapabilityDerivedWithInterface*>(&Cap);
279 Вызывает UTEST_EQUAL("Not invalidated", ActualCap->TimesInvalidated, 0)
280 Вызывает Caps.InvalidateCachedData(nullptr)
281 Вызывает UTEST_EQUAL("Invalidated", ActualCap->TimesInvalidated, 1)
286 Объявляет — FTestInvalidatableCapability ActualCap;
288 Объявляет — FPlaybackCapabilities Caps;
289 Вызывает Caps.AddCapabilityRaw<FTestInvalidatableCapability>(&ActualCap)
290 Вызывает UTEST_EQUAL("Not invalidated", ActualCap.TimesInvalidated, 0)
291 Вызывает Caps.InvalidateCachedData(nullptr)
292 Вызывает UTEST_EQUAL("Invalidated", ActualCap.TimesInvalidated, 1)
297 Объявляет — TSharedRef<FTestInvalidatableCapability> ActualCap = MakeShared<FTestInvalidatableCapability>();
299 Объявляет — FPlaybackCapabilities Caps;
300 Вызывает Caps.AddCapabilityShared<FTestInvalidatableCapability>(ActualCap)
301 Вызывает UTEST_EQUAL("Not invalidated", ActualCap->TimesInvalidated, 0)
302 Вызывает Caps.InvalidateCachedData(nullptr)
303 Вызывает UTEST_EQUAL("Invalidated", ActualCap->TimesInvalidated, 1)
306 Возвращает true
```

<a id="sym-1470116"></a>

## FMovieScenePlaybackCapabilitiesMultipleTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 312 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackCapabilitiesMultipleTest,"System.Engine.Sequencer.Capabilities.Multiple",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackCapabilitiesMultipleTest::RunTest(const FString & Parameters)
```

AST · строки 312–344

```
314 Объявляет — using namespace UE::MovieScene;
315 Объявляет — using namespace UE::MovieScene::Tests;
317 Объявляет — FTestOtherSimpleCapability RawPtrCap;
318 Объявляет — TSharedRef<FTestInvalidatableCapability> SharedCap = MakeShared<FTestInvalidatableCapability>();
320 Объявляет — FPlaybackCapabilities Caps;
322 Вызывает Caps.AddCapabilityRaw<FTestOtherSimpleCapability>(&RawPtrCap)
323 Вызывает Caps.AddCapabilityShared<FTestInvalidatableCapability>(SharedCap)
325 Вызывает UTEST_FALSE("Found capability", Caps.HasCapability<FTestSimpleCapability>())
326 Вызывает UTEST_FALSE("Found capability", Caps.HasCapability<FTestCapabilityBase>())
327 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestOtherSimpleCapability>())
328 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestInvalidatableCapability>())
330 Вызывает Caps.AddCapability<FTestSimpleCapability>(8, TEXT("Other simple test"))
331 Вызывает Caps.AddCapability<FTestCapabilityDerived>(12, TEXT("Another implementation test"))
333 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestSimpleCapability>())
334 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestCapabilityBase>())
335 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestOtherSimpleCapability>())
336 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestInvalidatableCapability>())
338 Вызывает UTEST_EQUAL("Before invalidation", SharedCap->TimesInvalidated, 0)
339 Вызывает Caps.InvalidateCachedData(nullptr)
340 Вызывает UTEST_EQUAL("After invalidation", SharedCap->TimesInvalidated, 1)
343 Возвращает true
```

<a id="sym-1470117"></a>

## FMovieScenePlaybackCapabilitiesInheritanceTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 349 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackCapabilitiesInheritanceTest,"System.Engine.Sequencer.Capabilities.Inheritance",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackCapabilitiesInheritanceTest::RunTest(const FString & Parameters)
```

AST · строки 349–385

```
351 Объявляет — using namespace UE::MovieScene;
352 Объявляет — using namespace UE::MovieScene::Tests;
354 Операция — struct ICapabilityAccessor { virtual ~ICapabilityAccessor() {} virtual FTestCapabilityBase& GetCapability() = 0; }
360 Операция — struct FCapabilityAccessor : ICapabilityAccessor { FTestCapabilityDerived Derived; FCapabilityAccessor() : Derived(42, TEXT("Life, the universe, everything")) {} virtual FTestCapabilityBase& GetCapability() override { return Derived; } }
369 Объявляет — FCapabilityAccessor Accessor;
371 Объявляет — FPlaybackCapabilities Caps;
373 Вызывает Caps.AddCapabilityRaw<FTestCapabilityBase>(&Accessor.GetCapability())
375 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestCapabilityBase>())
376 Объявляет — FTestCapabilityBase* Base = Caps.FindCapability<FTestCapabilityBase>();
377 Вызывает UTEST_NOT_NULL("Got capability pointer", Base)
378 Вызывает UTEST_EQUAL("Same capability pointer", Base, static_cast<FTestCapabilityBase*>(&Accessor.Derived))
379 Вызывает UTEST_EQUAL("Checking IntValue", Base->GetIntValue(), 42)
380 Вызывает Base->DoSomething()
381 Вызывает UTEST_EQUAL("Checking IntValue", Base->GetIntValue(), 43)
384 Возвращает true
```

<a id="sym-1470118"></a>

## FMovieScenePlaybackCapabilitiesInheritanceTest::RunTest::ICapabilityAccessor::~ICapabilityAccessor

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 356 · function

```
FMovieScenePlaybackCapabilitiesInheritanceTest::RunTest::ICapabilityAccessor::~ICapabilityAccessor()
```

AST · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-1470119"></a>

## FMovieScenePlaybackCapabilitiesInheritanceTest::RunTest::ICapabilityAccessor::GetCapability

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 357 · prototype

```
FTestCapabilityBase & FMovieScenePlaybackCapabilitiesInheritanceTest::RunTest::ICapabilityAccessor::GetCapability()
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1470120"></a>

## FMovieScenePlaybackCapabilitiesInheritanceTest::RunTest::FCapabilityAccessor::FCapabilityAccessor

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 364 · function

```
FMovieScenePlaybackCapabilitiesInheritanceTest::RunTest::FCapabilityAccessor::FCapabilityAccessor()
```

AST · строки 364–364

```
364 Инициализирует — : Derived(42, TEXT("Life, the universe, everything"))
364 Пустое тело функции.
```

<a id="sym-1470121"></a>

## FMovieScenePlaybackCapabilitiesInheritanceTest::RunTest::FCapabilityAccessor::GetCapability

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 366 · function

```
FTestCapabilityBase & FMovieScenePlaybackCapabilitiesInheritanceTest::RunTest::FCapabilityAccessor::GetCapability()
```

Границы Ctags · строки 366–366

```
366 Возвращает Derived
```

<a id="sym-1470122"></a>

## FMovieScenePlaybackCapabilitiesOverwriteTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackCapabilitiesTests.cpp, строка 390 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackCapabilitiesOverwriteTest,"System.Engine.Sequencer.Capabilities.Overwrite",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackCapabilitiesOverwriteTest::RunTest(const FString & Parameters)
```

AST · строки 390–472

```
392 Объявляет — using namespace UE::MovieScene;
393 Объявляет — using namespace UE::MovieScene::Tests;
395 Объявляет — FTestSimpleCapability Cap1(1, "First");
396 Объявляет — FTestSimpleCapability Cap2(2, "Second");
398 Объявляет — FPlaybackCapabilities Caps;
400 Вызывает Caps.AddCapabilityRaw<FTestSimpleCapability>(&Cap1)
402 Объявляет — FTestSimpleCapability* ActualCap = Caps.FindCapability<FTestSimpleCapability>();
403 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestSimpleCapability>())
404 Вызывает UTEST_EQUAL("Same capability pointer", ActualCap, &Cap1)
405 Вызывает UTEST_EQUAL("Checking IntValue", ActualCap->IntValue, 1)
406 Вызывает UTEST_EQUAL("Checking StringValue", ActualCap->StringValue, TEXT("First"))
408 Вызывает Caps.OverwriteCapabilityRaw<FTestSimpleCapability>(&Cap2)
410 Записывает в ActualCap значение Caps.FindCapability<FTestSimpleCapability>()
411 Вызывает UTEST_TRUE("Found capability", Caps.HasCapability<FTestSimpleCapability>())
412 Вызывает UTEST_EQUAL("Same capability pointer", ActualCap, &Cap2)
413 Вызывает UTEST_EQUAL("Checking IntValue", ActualCap->IntValue, 2)
414 Вызывает UTEST_EQUAL("Checking StringValue", ActualCap->StringValue, TEXT("Second"))
417 Записывает в FTestSimpleCapability::TimesDestroyed значение 0
418 Записывает в FTestSimpleCapabilityDerived::TimesDestroyedDerived значение 0
420 Объявляет — FPlaybackCapabilities Caps;
424 Вызывает Caps.AddCapability<FTestSimpleCapability>(1, TEXT("Base"))
426 Объявляет — FTestSimpleCapability* BaseCap = Caps.FindCapability<FTestSimpleCapability>();
427 Вызывает UTEST_NOT_NULL("Found capabality", BaseCap)
428 Вызывает UTEST_EQUAL("Checking IntValue", BaseCap->IntValue, 1)
429 Вызывает UTEST_EQUAL("Checking StringValue", BaseCap->StringValue, TEXT("Base"))
431 Вызывает Caps.OverwriteCapability<FTestSimpleCapabilityDerived>(2, TEXT("Derived"))
433 Вызывает UTEST_EQUAL("Times destroyed", FTestSimpleCapability::TimesDestroyed, 1)
434 Вызывает UTEST_EQUAL("Times destroyed", FTestSimpleCapabilityDerived::TimesDestroyedDerived, 0)
436 Объявляет — FTestSimpleCapability* DerivedCap = Caps.FindCapability<FTestSimpleCapability>();
437 Вызывает UTEST_NOT_NULL("Found capabality", DerivedCap)
438 Вызывает UTEST_EQUAL("Checking IntValue", DerivedCap->IntValue, 2)
439 Вызывает UTEST_EQUAL("Checking StringValue", DerivedCap->StringValue, TEXT("Derived"))
441 Вызывает UTEST_EQUAL("Times destroyed", FTestSimpleCapability::TimesDestroyed, 2)
442 Вызывает UTEST_EQUAL("Times destroyed", FTestSimpleCapabilityDerived::TimesDestroyedDerived, 1)
444 Записывает в FTestSimpleCapability::TimesDestroyed значение 0
445 Записывает в FTestSimpleCapabilityDerived::TimesDestroyedDerived значение 0
447 Объявляет — FPlaybackCapabilities Caps;
451 Вызывает Caps.AddCapability<FTestSimpleCapabilityDerived>(2, TEXT("Derived"))
453 Объявляет — FTestSimpleCapability* DerivedCap = Caps.FindCapability<FTestSimpleCapability>();
454 Вызывает UTEST_NOT_NULL("Found capabality", DerivedCap)
455 Вызывает UTEST_EQUAL("Checking IntValue", DerivedCap->IntValue, 2)
456 Вызывает UTEST_EQUAL("Checking StringValue", DerivedCap->StringValue, TEXT("Derived"))
458 Вызывает Caps.OverwriteCapability<FTestSimpleCapability>(1, TEXT("Base"))
460 Вызывает UTEST_EQUAL("Times destroyed", FTestSimpleCapability::TimesDestroyed, 1)
461 Вызывает UTEST_EQUAL("Times destroyed", FTestSimpleCapabilityDerived::TimesDestroyedDerived, 1)
463 Объявляет — FTestSimpleCapability* BaseCap = Caps.FindCapability<FTestSimpleCapability>();
464 Вызывает UTEST_NOT_NULL("Found capabality", BaseCap)
465 Вызывает UTEST_EQUAL("Checking IntValue", BaseCap->IntValue, 1)
466 Вызывает UTEST_EQUAL("Checking StringValue", BaseCap->StringValue, TEXT("Base"))
468 Вызывает UTEST_EQUAL("Times destroyed", FTestSimpleCapability::TimesDestroyed, 2)
469 Вызывает UTEST_EQUAL("Times destroyed", FTestSimpleCapabilityDerived::TimesDestroyedDerived, 1)
471 Возвращает true
```

<a id="sym-1470123"></a>

## UE::MovieScene::Test::FMakeTestSequenceParams::FMakeTestSequenceParams

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 28 · function

```
UE::MovieScene::Test::FMakeTestSequenceParams::FMakeTestSequenceParams()
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-1470124"></a>

## UE::MovieScene::Test::FMakeTestSequenceParams::FMakeTestSequenceParams

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 30 · function

```
UE::MovieScene::Test::FMakeTestSequenceParams::FMakeTestSequenceParams(int32 InDurationTicks)
```

AST · строки 30–32

```
31 Инициализирует — : DurationTicks(InDurationTicks)
32 Пустое тело функции.
```

<a id="sym-1470125"></a>

## UE::MovieScene::Test::FMakeTestSequenceParams::FMakeTestSequenceParams

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 33 · function

```
UE::MovieScene::Test::FMakeTestSequenceParams::FMakeTestSequenceParams(int32 InStartTick,int32 InDurationTicks)
```

AST · строки 33–36

```
34 Инициализирует — : StartTick(InStartTick) , DurationTicks(InDurationTicks)
36 Пустое тело функции.
```

<a id="sym-1470126"></a>

## UE::MovieScene::Test::MakeTestSequence

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 39 · function

```
UMovieSceneSequence * UE::MovieScene::Test::MakeTestSequence(const FMakeTestSequenceParams & Params)
```

AST · строки 39–48

```
41 Объявляет — UTestMovieSceneSequence* Sequence = NewObject<UTestMovieSceneSequence>(GetTransientPackage());
43 Вызывает Sequence->MovieScene->SetDisplayRate(FFrameRate(Params.DisplayRate, 1))
44 Вызывает Sequence->MovieScene->SetTickResolutionDirectly(FFrameRate(Params.TickResolution, 1))
45 Вызывает Sequence->MovieScene->SetPlaybackRange(FFrameNumber(Params.StartTick), Params.DurationTicks)
47 Возвращает Sequence
```

<a id="sym-1470127"></a>

## UE::MovieScene::Test::MakeDiscreteTimeRange

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 50 · function

```
TRange<FFrameTime> UE::MovieScene::Test::MakeDiscreteTimeRange(FFrameTime MinInclusive,FFrameTime MaxExclusive)
```

AST · строки 50–55

```
52 Возвращает TRange<FFrameTime>( TRangeBound<FFrameTime>::Inclusive(MinInclusive), TRangeBound<FFrameTime>::Exclusive(MaxExclusive))
```

<a id="sym-1470128"></a>

## UE::MovieScene::Test::MakeContinuedTimeRange

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 57 · function

```
TRange<FFrameTime> UE::MovieScene::Test::MakeContinuedTimeRange(FFrameTime MinExclusive,FFrameTime MaxInclusive)
```

AST · строки 57–62

```
59 Возвращает TRange<FFrameTime>( TRangeBound<FFrameTime>::Exclusive(MinExclusive), TRangeBound<FFrameTime>::Inclusive(MaxInclusive))
```

<a id="sym-1470129"></a>

## UE::MovieScene::Test::MakeHullTimeRange

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 64 · function

```
TRange<FFrameTime> UE::MovieScene::Test::MakeHullTimeRange(FFrameTime MinInclusive,FFrameTime MaxInclusive)
```

AST · строки 64–69

```
66 Возвращает TRange<FFrameTime>( TRangeBound<FFrameTime>::Inclusive(MinInclusive), TRangeBound<FFrameTime>::Inclusive(MaxInclusive))
```

<a id="sym-1470130"></a>

## FMovieScenePlaybackManagerTestStartEndTimes::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 77 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackManagerTestStartEndTimes,"System.Engine.Sequencer.PlaybackManager.StartEndTimes",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackManagerTestStartEndTimes::RunTest(const FString & Parameters)
```

AST · строки 77–110

```
79 Объявляет — using namespace UE::MovieScene;
80 Объявляет — using namespace UE::MovieScene::Test;
82 Объявляет — FMakeTestSequenceParams MakeParams;
83 Объявляет — UMovieSceneSequence* Sequence = MakeTestSequence(MakeParams);
85 Объявляет — FMovieScenePlaybackManager Manager(Sequence);
87 Вызывает UTEST_EQUAL("PlaybackRange", Manager.GetEffectivePlaybackRange(), MakeDiscreteTimeRange(0, 30 * 10))
91 Вызывает Manager.SetStartOffset(30 * 1)
93 Вызывает UTEST_EQUAL("PlaybackRange", Manager.GetEffectivePlaybackRange(), MakeDiscreteTimeRange(30 * 1, 30 * 10))
97 Вызывает Manager.SetEndOffset(FFrameTime(30 * 2, 0.5))
99 Вызывает UTEST_EQUAL("PlaybackRange", Manager.GetEffectivePlaybackRange(), MakeDiscreteTimeRange(FFrameTime(30 * 1), FFrameTime(30 * 7 + 29, 0.5)))
103 Вызывает Manager.SetEndOffsetAsTime(30 * 8)
105 Вызывает UTEST_EQUAL("PlaybackRange", Manager.GetEffectivePlaybackRange(), MakeDiscreteTimeRange(30 * 1, 30 * 8))
109 Возвращает true
```

<a id="sym-1470131"></a>

## FMovieScenePlaybackManagerTestLoopingNoDissection::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 116 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackManagerTestLoopingNoDissection,"System.Engine.Sequencer.PlaybackManager.Looping.NoDissection",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackManagerTestLoopingNoDissection::RunTest(const FString & Parameters)
```

AST · строки 116–217

```
118 Объявляет — using namespace UE::MovieScene;
119 Объявляет — using namespace UE::MovieScene::Test;
121 Объявляет — FMakeTestSequenceParams MakeParams;
122 Объявляет — UMovieSceneSequence* Sequence = MakeTestSequence(MakeParams);
124 Объявляет — FMovieScenePlaybackManager Manager(Sequence);
125 Вызывает Manager.SetDissectLooping(EMovieSceneLoopDissection::None)
126 Вызывает Manager.SetNumLoopsToPlay(4)
127 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
129 Объявляет — const int32 TR = 60000;
130 Объявляет — const FFrameTime LastValidTick(10 * TR - 1);
132 Объявляет — FMovieScenePlaybackManager::FContexts Contexts;
135 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
137 Вызывает Contexts.Reset()
138 Вызывает Manager.UpdateTo(30 * 5, Contexts)
139 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
140 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 5))
141 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
142 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
143 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
145 Вызывает Contexts.Reset()
146 Вызывает Manager.UpdateTo(30 * 12, Contexts)
147 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
148 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 2))
149 Вызывает UTEST_TRUE("Context0_Jumped", Contexts[0].HasJumped())
150 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
151 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
153 Вызывает Contexts.Reset()
154 Вызывает Manager.UpdateTo(30 * 23, Contexts)
155 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
156 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 3))
157 Вызывает UTEST_TRUE("Context0_Jumped", Contexts[0].HasJumped())
158 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 3)
159 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
161 Вызывает Contexts.Reset()
162 Вызывает Manager.UpdateTo(30 * 11, Contexts)
163 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
164 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 3, LastValidTick))
165 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
166 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 4)
167 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
170 Вызывает Manager.ResetNumLoopsCompleted()
171 Вызывает Manager.SetPlayDirection(EPlayDirection::Backwards)
172 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
175 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
177 Вызывает Manager.SetCurrentTime(30 * 10)
179 Вызывает Contexts.Reset()
180 Вызывает Manager.UpdateTo(30 * 5, Contexts)
181 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
182 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(TR * 5, LastValidTick))
183 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
184 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
185 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
186 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
188 Вызывает Contexts.Reset()
189 Вызывает Manager.UpdateTo(30 * -2, Contexts)
190 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
191 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(TR * 8, LastValidTick))
192 Вызывает UTEST_TRUE ("Context0_Jumped", Contexts[0].HasJumped())
193 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
194 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
195 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
197 Вызывает Contexts.Reset()
198 Вызывает Manager.UpdateTo(30 * -13, Contexts)
199 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
200 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(TR * 7, LastValidTick))
201 Вызывает UTEST_TRUE ("Context0_Jumped", Contexts[0].HasJumped())
202 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
203 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 3)
204 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
206 Вызывает Contexts.Reset()
207 Вызывает Manager.UpdateTo(30 * -1, Contexts)
208 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
209 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(0, TR * 7))
210 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
211 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
212 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 4)
213 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
216 Возвращает true
```

<a id="sym-1470132"></a>

## FMovieScenePlaybackManagerTestLoopingDissectOne::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 223 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackManagerTestLoopingDissectOne,"System.Engine.Sequencer.PlaybackManager.Looping.DissectOne",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackManagerTestLoopingDissectOne::RunTest(const FString & Parameters)
```

AST · строки 223–336

```
225 Объявляет — using namespace UE::MovieScene;
226 Объявляет — using namespace UE::MovieScene::Test;
228 Объявляет — FMakeTestSequenceParams MakeParams;
229 Объявляет — UMovieSceneSequence* Sequence = MakeTestSequence(MakeParams);
231 Объявляет — FMovieScenePlaybackManager Manager(Sequence);
232 Вызывает Manager.SetDissectLooping(EMovieSceneLoopDissection::DissectOne)
233 Вызывает Manager.SetNumLoopsToPlay(4)
234 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
236 Объявляет — const int32 TR = 60000;
237 Объявляет — const FFrameTime LastValidTick(10 * TR - 1);
239 Объявляет — FMovieScenePlaybackManager::FContexts Contexts;
243 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
245 Вызывает Contexts.Reset()
246 Вызывает Manager.UpdateTo(30 * 5, Contexts)
247 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
248 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 5))
249 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
250 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
251 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
253 Вызывает Contexts.Reset()
254 Вызывает Manager.UpdateTo(30 * 12, Contexts)
255 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
256 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 5, LastValidTick))
257 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
258 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, TR * 2))
259 Вызывает UTEST_TRUE ("Context1_Jumped", Contexts[1].HasJumped())
260 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
261 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
263 Вызывает Contexts.Reset()
264 Вызывает Manager.UpdateTo(30 * 23, Contexts)
265 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
266 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 2, LastValidTick))
267 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
268 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, TR * 3))
269 Вызывает UTEST_TRUE ("Context1_Jumped", Contexts[1].HasJumped())
270 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 3)
271 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
273 Вызывает Contexts.Reset()
274 Вызывает Manager.UpdateTo(30 * 11, Contexts)
275 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
276 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 3, LastValidTick))
277 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
278 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 4)
279 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
283 Вызывает Manager.ResetNumLoopsCompleted()
284 Вызывает Manager.SetPlayDirection(EPlayDirection::Backwards)
285 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
288 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
290 Вызывает Manager.SetCurrentTime(30 * 10)
292 Вызывает Contexts.Reset()
293 Вызывает Manager.UpdateTo(30 * 5, Contexts)
294 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
295 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(TR * 5, LastValidTick))
296 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
297 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
298 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
299 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
301 Вызывает Contexts.Reset()
302 Вызывает Manager.UpdateTo(30 * -2, Contexts)
303 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
304 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(0, TR * 5))
305 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
306 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
307 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(TR * 8, LastValidTick))
308 Вызывает UTEST_TRUE ("Context1_Jumped", Contexts[1].HasJumped())
309 Вызывает UTEST_EQUAL("Context1_Backwards", Contexts[1].GetDirection(), EPlayDirection::Backwards)
310 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
311 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
313 Вызывает Contexts.Reset()
314 Вызывает Manager.UpdateTo(30 * -13, Contexts)
315 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
316 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(0, TR * 8))
317 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
318 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
319 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(TR * 7, LastValidTick))
320 Вызывает UTEST_TRUE ("Context1_Jumped", Contexts[1].HasJumped())
321 Вызывает UTEST_EQUAL("Context1_Backwards", Contexts[1].GetDirection(), EPlayDirection::Backwards)
322 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 3)
323 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
325 Вызывает Contexts.Reset()
326 Вызывает Manager.UpdateTo(30 * -1, Contexts)
327 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
328 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(0, TR * 7))
329 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
330 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
331 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 4)
332 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
335 Возвращает true
```

<a id="sym-1470133"></a>

## FMovieScenePlaybackManagerTestLoopingDissectAll::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 342 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackManagerTestLoopingDissectAll,"System.Engine.Sequencer.PlaybackManager.Looping.DissectAll",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackManagerTestLoopingDissectAll::RunTest(const FString & Parameters)
```

AST · строки 342–459

```
344 Объявляет — using namespace UE::MovieScene;
345 Объявляет — using namespace UE::MovieScene::Test;
347 Объявляет — FMakeTestSequenceParams MakeParams;
348 Объявляет — UMovieSceneSequence* Sequence = MakeTestSequence(MakeParams);
350 Объявляет — FMovieScenePlaybackManager Manager(Sequence);
351 Вызывает Manager.SetDissectLooping(EMovieSceneLoopDissection::DissectAll)
352 Вызывает Manager.SetNumLoopsToPlay(4)
353 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
355 Объявляет — const int32 TR = 60000;
356 Объявляет — const FFrameTime LastValidTick(10 * TR - 1);
358 Объявляет — FMovieScenePlaybackManager::FContexts Contexts;
362 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
364 Вызывает Contexts.Reset()
365 Вызывает Manager.UpdateTo(30 * 5, Contexts)
366 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
367 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 5))
368 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
369 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
370 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
372 Вызывает Contexts.Reset()
373 Вызывает Manager.UpdateTo(30 * 12, Contexts)
374 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
375 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 5, LastValidTick))
376 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
377 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, TR * 2))
378 Вызывает UTEST_TRUE ("Context1_Jumped", Contexts[1].HasJumped())
379 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
380 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
382 Вызывает Contexts.Reset()
383 Вызывает Manager.UpdateTo(30 * 23, Contexts)
384 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 3)
385 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 2, LastValidTick))
386 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
387 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, LastValidTick))
388 Вызывает UTEST_TRUE ("Context1_Jumped", Contexts[1].HasJumped())
389 Вызывает UTEST_EQUAL("Context2", Contexts[2].GetRange(), MakeHullTimeRange(0, TR * 3))
390 Вызывает UTEST_TRUE ("Context2_Jumped", Contexts[2].HasJumped())
391 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 3)
392 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
394 Вызывает Contexts.Reset()
395 Вызывает Manager.UpdateTo(30 * 11, Contexts)
396 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
397 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 3, LastValidTick))
398 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
399 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 4)
400 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
404 Вызывает Manager.ResetNumLoopsCompleted()
405 Вызывает Manager.SetPlayDirection(EPlayDirection::Backwards)
406 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
409 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
411 Вызывает Manager.SetCurrentTime(30 * 10)
413 Вызывает Contexts.Reset()
414 Вызывает Manager.UpdateTo(30 * 5, Contexts)
415 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
416 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(TR * 5, LastValidTick))
417 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
418 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
419 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
421 Вызывает Contexts.Reset()
422 Вызывает Manager.UpdateTo(30 * -2, Contexts)
423 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
424 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(0, TR * 5))
425 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
426 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
427 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(TR * 8, LastValidTick))
428 Вызывает UTEST_TRUE ("Context1_Jumped", Contexts[1].HasJumped())
429 Вызывает UTEST_EQUAL("Context1_Backwards", Contexts[1].GetDirection(), EPlayDirection::Backwards)
430 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
431 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
433 Вызывает Contexts.Reset()
434 Вызывает Manager.UpdateTo(30 * -13, Contexts)
435 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 3)
436 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(0, TR * 8))
437 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
438 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
439 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, LastValidTick))
440 Вызывает UTEST_TRUE ("Context1_Jumped", Contexts[1].HasJumped())
441 Вызывает UTEST_EQUAL("Context1_Backwards", Contexts[1].GetDirection(), EPlayDirection::Backwards)
442 Вызывает UTEST_EQUAL("Context2", Contexts[2].GetRange(), MakeHullTimeRange(TR * 7, LastValidTick))
443 Вызывает UTEST_TRUE ("Context2_Jumped", Contexts[2].HasJumped())
444 Вызывает UTEST_EQUAL("Context2_Backwards", Contexts[2].GetDirection(), EPlayDirection::Backwards)
445 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 3)
446 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
448 Вызывает Contexts.Reset()
449 Вызывает Manager.UpdateTo(30 * -1, Contexts)
450 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
451 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(0, TR * 7))
452 Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
453 Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
454 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 4)
455 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
458 Возвращает true
```

<a id="sym-1470134"></a>

## FMovieScenePlaybackManagerTestUpdateToEnd::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 465 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackManagerTestUpdateToEnd,"System.Engine.Sequencer.PlaybackManager.UpdateToEnd",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackManagerTestUpdateToEnd::RunTest(const FString & Parameters)
```

AST · строки 465–530

```
467 Объявляет — using namespace UE::MovieScene;
468 Объявляет — using namespace UE::MovieScene::Test;
470 Объявляет — FMakeTestSequenceParams MakeParams;
471 Объявляет — UMovieSceneSequence* Sequence = MakeTestSequence(MakeParams);
473 Объявляет — FMovieScenePlaybackManager Manager(Sequence);
474 Вызывает Manager.SetNumLoopsToPlay(1)
476 Объявляет — const int32 TR = 60000;
477 Объявляет — const FFrameTime LastValidTick(10 * TR - 1);
478 Объявляет — const FFrameTime LastValidFrame = ConvertFrameTime(LastValidTick, FFrameRate(60000, 1), FFrameRate(30, 1));
480 Объявляет — FMovieScenePlaybackManager::FContexts Contexts;
482 Объявляет — TArray<EMovieSceneLoopDissection> Dissections{ EMovieSceneLoopDissection::None, EMovieSceneLoopDissection::DissectOne, EMovieSceneLoopDissection::DissectAll };
488 Перебор — for (EMovieSceneLoopDissection Dissection : Dissections)
490   Вызывает Manager.SetDissectLooping(Dissection)
492   Вызывает Manager.ResetNumLoopsCompleted()
493   Вызывает Manager.SetPlayDirection(EPlayDirection::Forwards)
494   Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
495   Вызывает Manager.SetCurrentTime(0)
498   Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
500   Вызывает Contexts.Reset()
501   Вызывает Manager.UpdateTo(LastValidFrame, Contexts)
502   Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
503   Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, LastValidTick))
504   Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
505   Вызывает UTEST_EQUAL("Context0_Forwards", Contexts[0].GetDirection(), EPlayDirection::Forwards)
506   Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
507   Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
510   Вызывает Manager.ResetNumLoopsCompleted()
511   Вызывает Manager.SetPlayDirection(EPlayDirection::Backwards)
512   Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
513   Вызывает Manager.SetCurrentTime(LastValidFrame)
516   Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
518   Вызывает Contexts.Reset()
519   Вызывает Manager.UpdateTo(0, Contexts)
520   Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
521   Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, LastValidTick))
522   Вызывает UTEST_FALSE("Context0_Jumped", Contexts[0].HasJumped())
523   Вызывает UTEST_EQUAL("Context0_Backwards", Contexts[0].GetDirection(), EPlayDirection::Backwards)
524   Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
525   Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
529 Возвращает true
```

<a id="sym-1470135"></a>

## FMovieScenePlaybackManagerTestCustomEndTime::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePlaybackManagerTests.cpp, строка 535 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePlaybackManagerTestCustomEndTime,"System.Engine.Sequencer.PlaybackManager.CustomEndTime",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePlaybackManagerTestCustomEndTime::RunTest(const FString & Parameters)
```

AST · строки 535–914

```
537 Объявляет — using namespace UE::MovieScene;
538 Объявляет — using namespace UE::MovieScene::Test;
540 Объявляет — FMakeTestSequenceParams MakeParams;
541 Объявляет — UMovieSceneSequence* Sequence = MakeTestSequence(MakeParams);
543 Объявляет — const int32 FPS = 30;
544 Объявляет — const int32 TR = 60000;
545 Объявляет — const FFrameTime LastValidTick(10 * TR - 1);
547 Объявляет — FMovieScenePlaybackManager Manager(Sequence);
548 Вызывает Manager.SetPlaybackEndTime(6 * FPS)
550 Объявляет — FMovieScenePlaybackManager::FContexts Contexts;
552 Вызывает Manager.SetPlayDirection(EPlayDirection::Forwards)
553 Вызывает Manager.SetDissectLooping(EMovieSceneLoopDissection::DissectOne)
555 Вызывает Manager.SetCurrentTime(0)
556 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
559 Вызывает Manager.SetNumLoopsToPlay(1)
560 Вызывает Contexts.Reset()
561 Вызывает Manager.UpdateTo(8 * FPS, Contexts)
562 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
563 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 6))
564 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
565 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
568 Вызывает Manager.ResetNumLoopsCompleted()
569 Вызывает Manager.SetCurrentTime(0)
570 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
573 Вызывает Manager.SetNumLoopsToPlay(2)
574 Вызывает Contexts.Reset()
575 Вызывает Manager.UpdateTo(8 * FPS, Contexts)
576 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
577 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 8))
578 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
579 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
581 Вызывает Contexts.Reset()
582 Вызывает Manager.UpdateTo(12 * FPS, Contexts)
583 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
584 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 8, LastValidTick))
585 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, TR * 2))
586 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
587 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
589 Вызывает Contexts.Reset()
590 Вызывает Manager.UpdateTo(8 * FPS, Contexts)
591 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
592 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 2, TR * 6))
593 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 2)
594 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
597 Вызывает Manager.ResetNumLoopsCompleted()
598 Вызывает Manager.SetCurrentTime(0)
599 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
602 Вызывает Manager.SetNumLoopsToPlay(3)
603 Вызывает Contexts.Reset()
604 Вызывает Manager.UpdateTo(40 * FPS, Contexts)
605 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
606 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, LastValidTick))
607 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, TR * 6))
608 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 3)
609 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
612 Вызывает Manager.ResetNumLoopsCompleted()
613 Вызывает Manager.SetCurrentTime(0)
614 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
617 Вызывает Manager.SetNumLoopsToPlay(4)
618 Вызывает Contexts.Reset()
619 Вызывает Manager.UpdateTo(12 * FPS, Contexts)
620 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
621 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, LastValidTick))
622 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, TR * 2))
623 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
624 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
626 Вызывает Contexts.Reset()
627 Вызывает Manager.UpdateTo(29 * FPS, Contexts)
628 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
629 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 2, LastValidTick))
630 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, TR * 6))
631 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 4)
632 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
635 Вызывает Manager.SetPlayDirection(EPlayDirection::Forwards)
636 Вызывает Manager.SetDissectLooping(EMovieSceneLoopDissection::DissectAll)
638 Вызывает Manager.ResetNumLoopsCompleted()
639 Вызывает Manager.SetCurrentTime(0)
640 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
643 Вызывает Manager.SetNumLoopsToPlay(1)
644 Вызывает Contexts.Reset()
645 Вызывает Manager.UpdateTo(8 * FPS, Contexts)
646 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
647 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 6))
648 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
649 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
652 Вызывает Manager.ResetNumLoopsCompleted()
653 Вызывает Manager.SetCurrentTime(0)
654 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
657 Вызывает Manager.SetNumLoopsToPlay(2)
658 Вызывает Contexts.Reset()
659 Вызывает Manager.UpdateTo(8 * FPS, Contexts)
660 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
661 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 8))
662 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
663 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
665 Вызывает Contexts.Reset()
666 Вызывает Manager.UpdateTo(12 * FPS, Contexts)
667 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
668 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 8, LastValidTick))
669 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, TR * 2))
670 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
671 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
673 Вызывает Contexts.Reset()
674 Вызывает Manager.UpdateTo(8 * FPS, Contexts)
675 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
676 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 2, TR * 6))
677 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 2)
678 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
681 Вызывает Manager.ResetNumLoopsCompleted()
682 Вызывает Manager.SetCurrentTime(0)
683 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
686 Вызывает Manager.SetNumLoopsToPlay(3)
687 Вызывает Contexts.Reset()
688 Вызывает Manager.UpdateTo(40 * FPS, Contexts)
689 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 3)
690 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, LastValidTick))
691 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, LastValidTick))
692 Вызывает UTEST_EQUAL("Context2", Contexts[2].GetRange(), MakeHullTimeRange(0, TR * 6))
693 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 3)
694 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
697 Вызывает Manager.ResetNumLoopsCompleted()
698 Вызывает Manager.SetCurrentTime(0)
699 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
702 Вызывает Manager.SetNumLoopsToPlay(4)
703 Вызывает Contexts.Reset()
704 Вызывает Manager.UpdateTo(12 * FPS, Contexts)
705 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
706 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, LastValidTick))
707 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, TR * 2))
708 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
709 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
711 Вызывает Contexts.Reset()
712 Вызывает Manager.UpdateTo(29 * FPS, Contexts)
713 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 3)
714 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 2, LastValidTick))
715 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, LastValidTick))
716 Вызывает UTEST_EQUAL("Context2", Contexts[2].GetRange(), MakeHullTimeRange(0, TR * 6))
717 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 4)
718 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
721 Вызывает Manager.SetPlayDirection(EPlayDirection::Backwards)
722 Вызывает Manager.SetDissectLooping(EMovieSceneLoopDissection::DissectOne)
724 Вызывает Manager.ResetNumLoopsCompleted()
725 Вызывает Manager.SetCurrentTime(10 * FPS)
726 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
729 Вызывает Manager.SetNumLoopsToPlay(1)
730 Вызывает Contexts.Reset()
731 Вызывает Manager.UpdateTo(2 * FPS, Contexts)
732 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
733 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(TR * 6, LastValidTick))
734 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Backwards)
735 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
736 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
739 Вызывает Manager.ResetNumLoopsCompleted()
740 Вызывает Manager.SetCurrentTime(10 * FPS)
741 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
744 Вызывает Manager.SetNumLoopsToPlay(2)
745 Вызывает Contexts.Reset()
746 Вызывает Manager.UpdateTo(2 * FPS, Contexts)
747 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
748 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(TR * 2, LastValidTick))
749 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Backwards)
750 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
751 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
753 Вызывает Contexts.Reset()
754 Вызывает Manager.UpdateTo(-3 * FPS, Contexts)
755 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
756 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(0, TR * 2))
757 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Backwards)
758 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(TR * 7, LastValidTick))
759 Вызывает UTEST_EQUAL("Context1_Direction", Contexts[1].GetDirection(), EPlayDirection::Backwards)
760 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
761 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
763 Вызывает Contexts.Reset()
764 Вызывает Manager.UpdateTo(4 * FPS, Contexts)
765 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
766 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(TR * 6, TR * 7))
767 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Backwards)
768 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 2)
769 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
772 Вызывает Manager.ResetNumLoopsCompleted()
773 Вызывает Manager.SetCurrentTime(10 * FPS)
774 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
777 Вызывает Manager.SetNumLoopsToPlay(3)
778 Вызывает Contexts.Reset()
779 Вызывает Manager.UpdateTo(-30 * FPS, Contexts)
780 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
781 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, LastValidTick))
782 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Backwards)
783 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(TR * 6, LastValidTick))
784 Вызывает UTEST_EQUAL("Context1_Direction", Contexts[1].GetDirection(), EPlayDirection::Backwards)
785 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 3)
786 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
789 Вызывает Manager.ResetNumLoopsCompleted()
790 Вызывает Manager.SetCurrentTime(10 * FPS)
791 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
794 Вызывает Manager.SetNumLoopsToPlay(4)
795 Вызывает Contexts.Reset()
796 Вызывает Manager.UpdateTo(-2 * FPS, Contexts)
797 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
798 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, LastValidTick))
799 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Backwards)
800 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(TR * 8, LastValidTick))
801 Вызывает UTEST_EQUAL("Context1_Direction", Contexts[1].GetDirection(), EPlayDirection::Backwards)
802 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
803 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
805 Вызывает Contexts.Reset()
806 Вызывает Manager.UpdateTo(-29 * FPS, Contexts)
807 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
808 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(0, TR * 8))
809 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Backwards)
810 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(TR * 6, LastValidTick))
811 Вызывает UTEST_EQUAL("Context1_Direction", Contexts[1].GetDirection(), EPlayDirection::Backwards)
812 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 4)
813 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
816 Вызывает Manager.SetDissectLooping(EMovieSceneLoopDissection::DissectOne)
817 Вызывает Manager.SetPingPongPlayback(true)
819 Вызывает Manager.SetPlayDirection(EPlayDirection::Forwards)
820 Вызывает Manager.ResetNumLoopsCompleted()
821 Вызывает Manager.SetCurrentTime(0)
822 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
825 Вызывает Manager.SetNumLoopsToPlay(1)
826 Вызывает Contexts.Reset()
827 Вызывает Manager.UpdateTo(8 * FPS, Contexts)
828 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
829 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 6))
830 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
831 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
834 Вызывает Manager.SetPlayDirection(EPlayDirection::Forwards)
835 Вызывает Manager.ResetNumLoopsCompleted()
836 Вызывает Manager.SetCurrentTime(0)
837 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
840 Вызывает Manager.SetNumLoopsToPlay(2)
841 Вызывает Contexts.Reset()
842 Вызывает Manager.UpdateTo(8 * FPS, Contexts)
843 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
844 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, TR * 8))
845 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 0)
846 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
848 Вызывает Contexts.Reset()
849 Вызывает Manager.UpdateTo(12 * FPS, Contexts)
850 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
851 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeContinuedTimeRange(TR * 8, LastValidTick))
852 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Forwards)
853 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(TR * 8 - 1, LastValidTick))
854 Вызывает UTEST_EQUAL("Context1_Direction", Contexts[1].GetDirection(), EPlayDirection::Backwards)
855 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
856 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
858 Вызывает Contexts.Reset()
859 Вызывает Manager.UpdateTo(2 * FPS, Contexts)
860 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 1)
861 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(TR * 6, TR * 8 - 1))
862 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Backwards)
863 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 2)
864 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
867 Вызывает Manager.SetPlayDirection(EPlayDirection::Forwards)
868 Вызывает Manager.ResetNumLoopsCompleted()
869 Вызывает Manager.SetCurrentTime(0)
870 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
873 Вызывает Manager.SetNumLoopsToPlay(3)
874 Вызывает Contexts.Reset()
875 Вызывает Manager.UpdateTo(40 * FPS, Contexts)
876 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
877 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, LastValidTick))
878 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Forwards)
879 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(0, TR * 6))
880 Вызывает UTEST_EQUAL("Context1_Direction", Contexts[1].GetDirection(), EPlayDirection::Forwards)
881 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 3)
882 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
885 Вызывает Manager.SetPlayDirection(EPlayDirection::Forwards)
886 Вызывает Manager.ResetNumLoopsCompleted()
887 Вызывает Manager.SetCurrentTime(0)
888 Вызывает Manager.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
891 Вызывает Manager.SetNumLoopsToPlay(4)
892 Вызывает Contexts.Reset()
893 Вызывает Manager.UpdateTo(12 * FPS, Contexts)
894 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
895 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeHullTimeRange(0, LastValidTick))
896 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Forwards)
897 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(TR * 8 - 1, LastValidTick))
898 Вызывает UTEST_EQUAL("Context1_Direction", Contexts[1].GetDirection(), EPlayDirection::Backwards)
899 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 1)
900 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Playing)
902 Вызывает Contexts.Reset()
903 Вызывает Manager.UpdateTo(-30 * FPS, Contexts)
904 Вызывает UTEST_EQUAL("NumContexts", Contexts.Num(), 2)
905 Вызывает UTEST_EQUAL("Context0", Contexts[0].GetRange(), MakeDiscreteTimeRange(0, TR * 8 - 1))
906 Вызывает UTEST_EQUAL("Context0_Direction", Contexts[0].GetDirection(), EPlayDirection::Backwards)
907 Вызывает UTEST_EQUAL("Context1", Contexts[1].GetRange(), MakeHullTimeRange(TR * 6, LastValidTick))
908 Вызывает UTEST_EQUAL("Context1_Direction", Contexts[1].GetDirection(), EPlayDirection::Backwards)
909 Вызывает UTEST_EQUAL("NumLoops", Manager.GetNumLoopsCompleted(), 4)
910 Вызывает UTEST_EQUAL("Status", Manager.GetPlaybackStatus(), EMovieScenePlayerStatus::Stopped)
913 Возвращает true
```

<a id="sym-1470136"></a>

## Impl::FPreAnimatedToken::FPreAnimatedToken

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 29 · function

```
Impl::FPreAnimatedToken::FPreAnimatedToken(int32 * InPtr,int32 InValue)
```

AST · строки 29–29

```
29 Инициализирует — : Ptr(InPtr), Value(InValue)
29 Пустое тело функции.
```

<a id="sym-1470137"></a>

## Impl::FPreAnimatedToken::RestoreState

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 31 · function

```
void Impl::FPreAnimatedToken::RestoreState(const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 31–34

```
33 Записывает в *Ptr значение Value
```

<a id="sym-1470138"></a>

## Impl::FPreAnimatedTokenProducer::FPreAnimatedTokenProducer

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 42 · function

```
Impl::FPreAnimatedTokenProducer::FPreAnimatedTokenProducer(int32 * InPtr)
```

AST · строки 42–42

```
42 Инициализирует — : Ptr(InPtr), InitializeCount(0)
42 Пустое тело функции.
```

<a id="sym-1470139"></a>

## Impl::FPreAnimatedTokenProducer::InitializeForAnimation

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 44 · function

```
void Impl::FPreAnimatedTokenProducer::InitializeForAnimation() const
```

AST · строки 44–48

```
46 Операция — ++InitializeCount
47 Записывает в *Ptr значение 0
```

<a id="sym-1470140"></a>

## Impl::FPreAnimatedTokenProducer::CacheExistingState

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 50 · function

```
IMovieScenePreAnimatedGlobalTokenPtr Impl::FPreAnimatedTokenProducer::CacheExistingState() const
```

Возвращает результат FPreAnimatedToken с аргументами Ptr, *Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FPreAnimatedToken(Ptr, *Ptr)
```

<a id="sym-1470141"></a>

## Impl::FTestMovieScenePlayer::GetEvaluationTemplate

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 59 · function

```
FMovieSceneRootEvaluationTemplateInstance & Impl::FTestMovieScenePlayer::GetEvaluationTemplate()
```

Границы Ctags · строки 59–59

```
59 Возвращает Template
```

<a id="sym-1470142"></a>

## Impl::FTestMovieScenePlayer::SetViewportSettings

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 60 · function

```
void Impl::FTestMovieScenePlayer::SetViewportSettings(const TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1470143"></a>

## Impl::FTestMovieScenePlayer::GetViewportSettings

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 61 · function

```
void Impl::FTestMovieScenePlayer::GetViewportSettings(TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap) const
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1470144"></a>

## Impl::FTestMovieScenePlayer::GetPlaybackStatus

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 62 · function

```
EMovieScenePlayerStatus::Type Impl::FTestMovieScenePlayer::GetPlaybackStatus() const
```

AST · строки 62–62

```
62 Возвращает EMovieScenePlayerStatus::Playing
```

<a id="sym-1470145"></a>

## Impl::FTestMovieScenePlayer::SetPlaybackStatus

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 63 · function

```
void Impl::FTestMovieScenePlayer::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1470146"></a>

## Impl::GetTestLinker

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 84 · function

```
UMovieSceneEntitySystemLinker * Impl::GetTestLinker()
```

AST · строки 84–91

```
86 Если (!GEntitySystemLinker)
88   Вызывает GEntitySystemLinker.Reset(NewObject<UMovieSceneEntitySystemLinker>(GetTransientPackage()))
90 Возвращает GEntitySystemLinker.Get()
```

<a id="sym-1470147"></a>

## Impl::Assert

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 93 · function

```
void Impl::Assert(FAutomationTestBase * Test,int32 Actual,int32 Expected,const TCHAR * Message)
```

AST · строки 93–99

```
95 Если (Actual != Expected)
97   Вызывает Test->AddError(FString::Printf(TEXT("%s. Expected %d, actual %d."), Message, Expected, Actual))
```

<a id="sym-1470148"></a>

## Impl::OnFinishedEvaluating

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 101 · function

```
void Impl::OnFinishedEvaluating(UMovieSceneEntitySystemLinker * InLinker,const FMovieSceneEvaluationKey & InKey,const UE::MovieScene::FRootInstanceHandle RootInstanceHandle)
```

AST · строки 101–109

```
103 Объявляет — using namespace UE::MovieScene;
105 Если (FPreAnimatedTemplateCaptureSources* TemplateMetaData = InLinker->PreAnimatedState.GetTemplateMetaData())
107   Вызывает TemplateMetaData->StopTrackingCaptureSource(InKey, RootInstanceHandle)
```

<a id="sym-1470149"></a>

## Impl::ResetValues

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 111 · function

```
void Impl::ResetValues()
```

AST · строки 111–115

```
113 Записывает в TestValue1 значение TestMagicNumber
114 Записывает в TestValue2 значение TestMagicNumber
```

<a id="sym-1470150"></a>

## Impl::FTestStorageValue::RestoreState

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 122 · function

```
void Impl::FTestStorageValue::RestoreState(const FObjectKey & Key,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1470151"></a>

## Impl::FPreAnimatedStorageHarness::FPreAnimatedStorageHarness

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 136 · function

```
Impl::FPreAnimatedStorageHarness::FPreAnimatedStorageHarness()
```

AST · строки 136–148

```
138 Объявляет — using namespace UE::MovieScene;
140 Вызывает Linker.Reset(NewObject<UMovieSceneEntitySystemLinker>(GetTransientPackage()))
142 Записывает в StorageID значение FPreAnimatedStateExtension::RegisterStorage<FTestPreAnimatedStorage>()
143 Записывает в Storage значение MakeShared<FTestPreAnimatedStorage>()
144 Вызывает Storage->Initialize(StorageID, &Extension())
145 Вызывает Extension().AddStorage(StorageID, Storage)
147 Записывает в GroupManager значение Extension().GetOrCreateGroupManager<FPreAnimatedObjectGroupManager>()
```

<a id="sym-1470152"></a>

## Impl::FPreAnimatedStorageHarness::Extension

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 150 · function

```
UE::MovieScene::FPreAnimatedStateExtension & Impl::FPreAnimatedStorageHarness::Extension()
```

Границы Ctags · строки 150–153

```
152 Возвращает Linker->PreAnimatedState
```

<a id="sym-1470153"></a>

## Impl::FPreAnimatedStorageHarness::SetCapturingGlobalState

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 155 · function

```
void Impl::FPreAnimatedStorageHarness::SetCapturingGlobalState(bool bEnabled)
```

AST · строки 155–158

```
157 Записывает в Extension().NumRequestsForGlobalState значение bEnabled ? 1 : 0
```

<a id="sym-1470154"></a>

## Impl::FPreAnimatedStorageHarness::MakeEntry

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 161 · function

```
UE::MovieScene::FPreAnimatedStateEntry Impl::FPreAnimatedStorageHarness::MakeEntry(UObject * Object,bool bGrouped)
```

AST · строки 161–178

```
163 Объявляет — using namespace UE::MovieScene;
165 Объявляет — FObjectKey Key(Object);
167 Объявляет — FPreAnimatedStorageIndex StorageIndex = Storage->GetOrCreateStorageIndex(Key);
169 Объявляет — FTestStorageValue CachedValue;
170 Записывает в CachedValue.Value значение 42
171 Вызывает Storage->AssignPreAnimatedValue(StorageIndex, EPreAnimatedStorageRequirement::Transient, MoveTemp(CachedValue))
173 Объявляет — FPreAnimatedStateEntry Entry;
174 Записывает в Entry.GroupHandle значение bGrouped ? GroupManager->MakeGroupForKey(Key) : FPreAnimatedStorageGroupHandle()
175 Записывает в Entry.ValueHandle.TypeID значение StorageID
176 Записывает в Entry.ValueHandle.StorageIndex значение StorageIndex
177 Возвращает Entry
```

<a id="sym-1470155"></a>

## Impl::FPreAnimatedStorageHarness::MakeContributor

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 180 · function

```
UE::MovieScene::FPreAnimatedStateMetaData Impl::FPreAnimatedStorageHarness::MakeContributor(const UE::MovieScene::FPreAnimatedStateEntry & Entry,bool bWantsRestoreState)
```

AST · строки 180–186

```
182 Объявляет — UE::MovieScene::FPreAnimatedStateMetaData MetaData;
183 Записывает в MetaData.Entry значение Entry
184 Записывает в MetaData.bWantsRestoreState значение bWantsRestoreState
185 Возвращает MetaData
```

<a id="sym-1470156"></a>

## UTestMovieSceneEvalHookSection::Begin

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 190 · function

```
void UTestMovieSceneEvalHookSection::Begin(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 190–199

```
192 Объявляет — using namespace Impl;
194 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(SharedPlaybackState, this, Params.SequenceID, EvalOptions.CompletionMode == EMovieSceneCompletionMode::RestoreState);
195 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
196 Вызывает Linker->PreAnimatedState.SavePreAnimatedState(AnimType1, FPreAnimatedTokenProducer(&TestValue1))
198 Записывает в TestValue1 значение StartValue
```

<a id="sym-1470157"></a>

## UTestMovieSceneEvalHookSection::Update

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 200 · function

```
void UTestMovieSceneEvalHookSection::Update(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 200–209

```
202 Объявляет — using namespace Impl;
204 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(SharedPlaybackState, this, Params.SequenceID, EvalOptions.CompletionMode == EMovieSceneCompletionMode::RestoreState);
205 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
206 Вызывает Linker->PreAnimatedState.SavePreAnimatedState(AnimType1, FPreAnimatedTokenProducer(&TestValue1))
208 Операция — ++TestValue1
```

<a id="sym-1470158"></a>

## UTestMovieSceneEvalHookSection::End

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 210 · function

```
void UTestMovieSceneEvalHookSection::End(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 210–219

```
212 Объявляет — using namespace Impl;
214 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(SharedPlaybackState, this, Params.SequenceID, EvalOptions.CompletionMode == EMovieSceneCompletionMode::RestoreState);
215 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
216 Вызывает Linker->PreAnimatedState.SavePreAnimatedState(AnimType1, FPreAnimatedTokenProducer(&TestValue1))
218 Записывает в TestValue1 значение EndValue
```

<a id="sym-1470159"></a>

## UTestMovieSceneEvalHookSection::Trigger

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 220 · function

```
void UTestMovieSceneEvalHookSection::Trigger(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 220–229

```
222 Объявляет — using namespace Impl;
224 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(SharedPlaybackState, this, Params.SequenceID, EvalOptions.CompletionMode == EMovieSceneCompletionMode::RestoreState);
225 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
226 Вызывает Linker->PreAnimatedState.SavePreAnimatedState(AnimType1, FPreAnimatedTokenProducer(&TestValue1))
228 Операция — --TestValue1
```

<a id="sym-1470160"></a>

## FMovieScenePreAnimatedStateGlobalTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 233 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateGlobalTest,"System.Engine.Sequencer.Pre-Animated State.Global",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateGlobalTest::RunTest(const FString & Parameters)
```

AST · строки 233–263

```
235 Объявляет — using namespace Impl;
236 Объявляет — using namespace UE::MovieScene;
238 Объявляет — UMovieSceneEntitySystemLinker* Linker = GetTestLinker();
240 Вызывает ResetValues()
242 Объявляет — TSharedRef<FSharedPlaybackState> PlaybackState = MakeShared<FSharedPlaybackState>(Linker);
243 Операция — FMovieSceneInstancePreAnimatedState& State(PlaybackState->GetPreAnimatedState())
244 Вызывает State.EnableGlobalPreAnimatedStateCapture()
246 Объявляет — FPreAnimatedTokenProducer Producer(&TestValue1);
249 Вызывает State.SavePreAnimatedState(AnimType1, Producer)
250 Вызывает State.SavePreAnimatedState(AnimType1, Producer)
251 Вызывает State.SavePreAnimatedState(AnimType1, Producer)
253 Вызывает Assert(this, Producer.InitializeCount, 1, TEXT("Should have called FPreAnimatedTokenProducer::InitializeForAnimation exactly once."))
254 Вызывает Assert(this, TestValue1, 0, TEXT("TestValue1 did not initialize correctly."))
256 Записывает в TestValue1 значение 50
258 Вызывает State.RestorePreAnimatedState()
260 Вызывает Assert(this, TestValue1, TestMagicNumber, TEXT("TestValue1 did not restore correctly."))
262 Возвращает true
```

<a id="sym-1470161"></a>

## FMovieScenePreAnimatedStateEntityTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 267 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateEntityTest,"System.Engine.Sequencer.Pre-Animated State.Entity",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateEntityTest::RunTest(const FString & Parameters)
```

AST · строки 267–299

```
269 Объявляет — using namespace Impl;
270 Объявляет — using namespace UE::MovieScene;
272 Вызывает ResetValues()
274 Объявляет — UMovieSceneEntitySystemLinker* Linker = GetTestLinker();
276 Объявляет — TSharedRef<FSharedPlaybackState> PlaybackState = MakeShared<FSharedPlaybackState>(Linker);
277 Операция — FMovieSceneInstancePreAnimatedState& State(PlaybackState->GetPreAnimatedState())
278 Вызывает State.EnableGlobalPreAnimatedStateCapture()
280 Объявляет — FPreAnimatedTokenProducer Producer(&TestValue1);
283 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(PlaybackState, SectionKey1, true);
284 Вызывает State.SavePreAnimatedState(AnimType1, Producer)
287 Вызывает Assert(this, Producer.InitializeCount, 1, TEXT("Should have called FPreAnimatedTokenProducer::InitializeForAnimation exactly once."))
288 Вызывает Assert(this, TestValue1, 0, TEXT("TestValue1 did not initialize correctly."))
290 Записывает в TestValue1 значение 50
292 Вызывает OnFinishedEvaluating(Linker, SectionKey1, FRootInstanceHandle())
293 Вызывает Assert(this, TestValue1, TestMagicNumber, TEXT("Section did not restore correctly."))
295 Записывает в TestValue1 значение 100
296 Вызывает State.RestorePreAnimatedState()
297 Вызывает Assert(this, TestValue1, 100, TEXT("Global state should not still exist (it should have been cleared with the entity)."))
298 Возвращает true
```

<a id="sym-1470162"></a>

## FMovieScenePreAnimatedStateOverlappingEntitiesTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 303 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateOverlappingEntitiesTest,"System.Engine.Sequencer.Pre-Animated State.Overlapping Entities",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateOverlappingEntitiesTest::RunTest(const FString & Parameters)
```

AST · строки 303–371

```
305 Объявляет — using namespace Impl;
306 Объявляет — using namespace UE::MovieScene;
309 Вызывает ResetValues()
311 Объявляет — UMovieSceneEntitySystemLinker* Linker = GetTestLinker();
313 Объявляет — TSharedRef<FSharedPlaybackState> PlaybackState = MakeShared<FSharedPlaybackState>(Linker);
314 Операция — FMovieSceneInstancePreAnimatedState& State(PlaybackState->GetPreAnimatedState())
315 Вызывает State.EnableGlobalPreAnimatedStateCapture()
317 Объявляет — FPreAnimatedTokenProducer Producer(&TestValue1);
321 Вызывает State.SavePreAnimatedState(AnimType1, Producer)
323 Вызывает Assert(this, Producer.InitializeCount, 1, TEXT("Should have called FPreAnimatedTokenProducer::InitializeForAnimation exactly once."))
324 Вызывает Assert(this, TestValue1, 0, TEXT("TestValue1 did not initialize correctly."))
329 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(PlaybackState, TrackKey1, true);
330 Вызывает State.SavePreAnimatedState(AnimType1, Producer)
332 Записывает в TestValue1 значение 50
333 Вызывает Assert(this, Producer.InitializeCount, 1, TEXT("Should not have called Initialize when capturing for the track."))
338 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(PlaybackState, SectionKey1, true);
339 Вызывает State.SavePreAnimatedState(AnimType1, Producer)
341 Записывает в TestValue1 значение 100
342 Вызывает Assert(this, Producer.InitializeCount, 1, TEXT("Should not have called Initialize when capturing for the section."))
347 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(PlaybackState, SectionKey2, true);
348 Вызывает State.SavePreAnimatedState(AnimType1, Producer)
350 Записывает в TestValue1 значение 150
351 Вызывает Assert(this, Producer.InitializeCount, 1, TEXT("Should not have called Initialize when capturing for the section."))
355 Вызывает OnFinishedEvaluating(Linker, SectionKey1, FRootInstanceHandle())
356 Вызывает Assert(this, TestValue1, 150, TEXT("Section 1 should not have restored."))
359 Вызывает OnFinishedEvaluating(Linker, TrackKey1, FRootInstanceHandle())
360 Вызывает Assert(this, TestValue1, 150, TEXT("Track should not have restored."))
363 Вызывает OnFinishedEvaluating(Linker, SectionKey2, FRootInstanceHandle())
364 Вызывает Assert(this, TestValue1, 0, TEXT("Section 2 did not restore correctly."))
367 Вызывает State.RestorePreAnimatedState()
368 Вызывает Assert(this, TestValue1, TestMagicNumber, TEXT("Global state did not restore correctly."))
370 Возвращает true
```

<a id="sym-1470163"></a>

## FMovieScenePreAnimatedStateKeepThenRestoreEntityTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 375 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateKeepThenRestoreEntityTest,"System.Engine.Sequencer.Pre-Animated State.Keep Then Restore Entity",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateKeepThenRestoreEntityTest::RunTest(const FString & Parameters)
```

AST · строки 375–426

```
377 Объявляет — using namespace Impl;
378 Объявляет — using namespace UE::MovieScene;
381 Вызывает ResetValues()
383 Объявляет — UMovieSceneEntitySystemLinker* Linker = GetTestLinker();
385 Объявляет — TSharedRef<FSharedPlaybackState> PlaybackState = MakeShared<FSharedPlaybackState>(Linker);
386 Операция — FMovieSceneInstancePreAnimatedState& State(PlaybackState->GetPreAnimatedState())
387 Вызывает State.EnableGlobalPreAnimatedStateCapture()
389 Объявляет — FPreAnimatedTokenProducer Producer(&TestValue1);
393 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(PlaybackState, SectionKey1, false);
395 Вызывает State.SavePreAnimatedState(AnimType1, Producer)
398 Вызывает Assert(this, Producer.InitializeCount, 1, TEXT("Should have called FPreAnimatedTokenProducer::InitializeForAnimation exactly once."))
399 Вызывает Assert(this, TestValue1, 0, TEXT("TestValue1 did not initialize correctly."))
401 Записывает в TestValue1 значение 50
404 Вызывает OnFinishedEvaluating(Linker, SectionKey1, FRootInstanceHandle())
405 Вызывает Assert(this, TestValue1, 50, TEXT("Section should not have restored state."))
409 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(PlaybackState, SectionKey2, true);
410 Вызывает State.SavePreAnimatedState(AnimType1, Producer)
413 Вызывает Assert(this, Producer.InitializeCount, 1, TEXT("Should not have called FPreAnimatedTokenProducer::InitializeForAnimation a second time."))
415 Записывает в TestValue1 значение 100
418 Вызывает OnFinishedEvaluating(Linker, SectionKey2, FRootInstanceHandle())
419 Вызывает Assert(this, TestValue1, 50, TEXT("Section 2 did not restore to the correct value. It should restore back to the value that was set in section 1 (it doesn't restore state)."))
422 Вызывает State.RestorePreAnimatedState()
423 Вызывает Assert(this, TestValue1, TestMagicNumber, TEXT("Global state did not restore correctly."))
425 Возвращает true
```

<a id="sym-1470164"></a>

## FMovieScenePreAnimatedStateTrackTypesTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 430 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateTrackTypesTest,"System.Engine.Sequencer.Pre-Animated State.Track Types",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateTrackTypesTest::RunTest(const FString & Parameters)
```

AST · строки 430–518

```
432 Объявляет — using namespace Impl;
433 Объявляет — using namespace UE::MovieScene;
435 Вызывает ResetValues()
437 Объявляет — static const int32 StartValue = 1000;
438 Объявляет — static const int32 EndValue = 2000;
439 Объявляет — static const int32 SectionLength = 1000;
441 Объявляет — FFrameRate TickResolution(1000, 1);
443 Объявляет — UTestMovieSceneSequence* Sequence = NewObject<UTestMovieSceneSequence>(GetTransientPackage());
444 Вызывает Sequence->MovieScene->SetTickResolutionDirectly(TickResolution)
448 Объявляет — UTestMovieSceneEvalHookTrack* Track = Sequence->MovieScene->AddTrack<UTestMovieSceneEvalHookTrack>();
449 Объявляет — UTestMovieSceneEvalHookSection* Section = NewObject<UTestMovieSceneEvalHookSection>(Track);
451 Записывает в Section->EvalOptions.CompletionMode значение EMovieSceneCompletionMode::KeepState
452 Записывает в Section->StartValue значение StartValue
453 Записывает в Section->EndValue значение EndValue
455 Вызывает Section->SetRange(TRange<FFrameNumber>(0, SectionLength))
456 Вызывает Track->SectionArray.Add(Section)
460 Объявляет — UTestMovieSceneEvalHookTrack* Track = Sequence->MovieScene->AddTrack<UTestMovieSceneEvalHookTrack>();
461 Объявляет — UTestMovieSceneEvalHookSection* Section = NewObject<UTestMovieSceneEvalHookSection>(Track);
463 Записывает в Section->EvalOptions.CompletionMode значение EMovieSceneCompletionMode::RestoreState
464 Записывает в Section->StartValue значение StartValue
465 Записывает в Section->EndValue значение EndValue
467 Вызывает Section->SetRange(TRange<FFrameNumber>(2000, 2000+SectionLength))
468 Вызывает Track->SectionArray.Add(Section)
471 Объявляет — FTestMovieScenePlayer TestPlayer;
473 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = UMovieSceneCompiledDataManager::GetPrecompiledData();
475 Объявляет — FMovieSceneCompiledDataID DataID = CompiledDataManager->Compile(Sequence);
476 Вызывает TestPlayer.Template.Initialize(*Sequence, TestPlayer, CompiledDataManager)
477 Вызывает TestPlayer.Template.EnableGlobalPreAnimatedStateCapture()
481 Объявляет — static const int32 NumEvaluations = 100;
482 Цикл — for (int32 i = 0; i < NumEvaluations; ++i)
484   Объявляет — FMovieSceneEvaluationRange EvaluatedRange(TRange<FFrameTime>(i*(SectionLength/NumEvaluations), (i+1)*(SectionLength/NumEvaluations)), TickResolution, EPlayDirection::Forwards);
485   Вызывает TestPlayer.Template.EvaluateSynchronousBlocking(EvaluatedRange)
487   Вызывает Assert(this, TestValue1, StartValue + i, TEXT("Keep-State EvaluationHook did not Begin or Update correctly."))
490 Объявляет — FMovieSceneEvaluationRange EvaluatedRange(TRange<FFrameTime>(SectionLength, SectionLength+100), TickResolution, EPlayDirection::Forwards);
491 Вызывает TestPlayer.Template.EvaluateSynchronousBlocking(EvaluatedRange)
492 Вызывает Assert(this, TestValue1, EndValue, TEXT("Keep-State EvaluationHook did not End correctly."))
494 Вызывает TestPlayer.RestorePreAnimatedState()
495 Вызывает Assert(this, TestValue1, TestMagicNumber, TEXT("Keep-State Global pre-animated state did not restore correctly."))
500 Объявляет — static const int32 NumEvaluations = 100;
501 Цикл — for (int32 i = 0; i < NumEvaluations; ++i)
503   Объявляет — FMovieSceneEvaluationRange EvaluatedRange(TRange<FFrameTime>(2000 + i*(SectionLength/NumEvaluations), 2000 + (i+1)*(SectionLength/NumEvaluations)), TickResolution, EPlayDirection::Forwards);
504   Вызывает TestPlayer.Template.EvaluateSynchronousBlocking(EvaluatedRange)
506   Вызывает Assert(this, TestValue1, StartValue + i, TEXT("Restore-State EvaluationHook did not Begin or Update correctly."))
509 Объявляет — FMovieSceneEvaluationRange FinalRange(TRange<FFrameTime>(2000 + SectionLength, 2000 + SectionLength + 100), TickResolution, EPlayDirection::Forwards);
510 Вызывает TestPlayer.Template.EvaluateSynchronousBlocking(FinalRange)
511 Вызывает Assert(this, TestValue1, TestMagicNumber, TEXT("Restore-State EvaluationHook did not End correctly."))
513 Вызывает TestPlayer.RestorePreAnimatedState()
514 Вызывает Assert(this, TestValue1, TestMagicNumber, TEXT("Global pre-animated state did not restore correctly after Restore-State Hook."))
517 Возвращает true
```

<a id="sym-1470165"></a>

## FMovieScenePreAnimatedStateContextChangedTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 522 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateContextChangedTest,"System.Engine.Sequencer.Pre-Animated State.Context Changed",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateContextChangedTest::RunTest(const FString & Parameters)
```

AST · строки 522–595

```
524 Объявляет — using namespace Impl;
525 Объявляет — using namespace UE::MovieScene;
527 Вызывает ResetValues()
529 Объявляет — static const int32 StartValue = 1000;
530 Объявляет — static const int32 EndValue = 2000;
531 Объявляет — static const int32 SectionLength = 1000;
533 Объявляет — FFrameRate TickResolution(1000, 1);
535 Объявляет — UTestMovieSceneSequence* Sequence = NewObject<UTestMovieSceneSequence>(GetTransientPackage());
536 Вызывает Sequence->MovieScene->SetTickResolutionDirectly(TickResolution)
540 Объявляет — UTestMovieSceneEvalHookTrack* Track = Sequence->MovieScene->AddTrack<UTestMovieSceneEvalHookTrack>();
541 Объявляет — UTestMovieSceneEvalHookSection* Section = NewObject<UTestMovieSceneEvalHookSection>(Track);
543 Записывает в Section->EvalOptions.CompletionMode значение EMovieSceneCompletionMode::KeepState
544 Записывает в Section->StartValue значение StartValue
545 Записывает в Section->EndValue значение EndValue
547 Вызывает Section->SetRange(TRange<FFrameNumber>(0, SectionLength))
548 Вызывает Track->SectionArray.Add(Section)
551 Объявляет — FTestMovieScenePlayer TestPlayer;
553 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = UMovieSceneCompiledDataManager::GetPrecompiledData();
555 Объявляет — FMovieSceneCompiledDataID DataID = CompiledDataManager->Compile(Sequence);
556 Вызывает TestPlayer.Template.Initialize(*Sequence, TestPlayer, CompiledDataManager)
557 Вызывает TestPlayer.Template.EnableGlobalPreAnimatedStateCapture()
562 Объявляет — static const int32 NumEvaluations = 5;
563 Цикл — for (int32 i = 0; i < NumEvaluations; ++i)
565   Объявляет — FMovieSceneEvaluationRange EvaluatedRange(TRange<FFrameTime>(i*(SectionLength/NumEvaluations), (i+1)*(SectionLength/NumEvaluations)), TickResolution, EPlayDirection::Forwards);
566   Вызывает TestPlayer.Template.EvaluateSynchronousBlocking(EvaluatedRange)
568   Вызывает Assert(this, TestValue1, StartValue + i, TEXT("In-Editor 1: EvaluationHook did not Begin or Update correctly."))
571 Вызывает TestPlayer.Template.PlaybackContextChanged(TestPlayer)
572 Вызывает TestEqual(TEXT("Pre-Animated State still exists for In-Editor 1."), TestPlayer.PreAnimatedState.ContainsAnyStateForSequence(), false)
573 Вызывает Assert(this, TestValue1, TestMagicNumber, TEXT("In-Editor 1: Global pre-animated state did not restore correctly."))
579 Объявляет — static const int32 NumEvaluations = 5;
580 Цикл — for (int32 i = 0; i < NumEvaluations; ++i)
582   Объявляет — FMovieSceneEvaluationRange EvaluatedRange(TRange<FFrameTime>(i*(SectionLength/NumEvaluations), (i+1)*(SectionLength/NumEvaluations)), TickResolution, EPlayDirection::Forwards);
583   Вызывает TestPlayer.Template.EvaluateSynchronousBlocking(EvaluatedRange)
585   Вызывает Assert(this, TestValue1, StartValue + i, TEXT("PIE: EvaluationHook did not Begin or Update correctly."))
588 Вызывает TestPlayer.Template.PlaybackContextChanged(TestPlayer)
589 Вызывает TestEqual(TEXT("Pre-Animated State still exists for PIE."), TestPlayer.PreAnimatedState.ContainsAnyStateForSequence(), false)
590 Вызывает Assert(this, TestValue1, TestMagicNumber, TEXT("PIE: Global pre-animated state did not restore correctly."))
593 Вызывает Assert(this, TestValue1, TestMagicNumber, TEXT("Post PIE: Global pre-animated state did not restore correctly."))
594 Возвращает true
```

<a id="sym-1470166"></a>

## FMovieScenePreAnimatedStatePerformanceTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 599 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStatePerformanceTest,"System.Engine.Sequencer.Pre-Animated State.Performance",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::Disabled)bool FMovieScenePreAnimatedStatePerformanceTest::RunTest(const FString & Parameters)
```

AST · строки 599–623

```
601 Объявляет — using namespace Impl;
602 Объявляет — using namespace UE::MovieScene;
605 Вызывает ResetValues()
607 Объявляет — UMovieSceneEntitySystemLinker* Linker = GetTestLinker();
609 Объявляет — TSharedRef<FSharedPlaybackState> PlaybackState = MakeShared<FSharedPlaybackState>(Linker);
610 Операция — FMovieSceneInstancePreAnimatedState& State(PlaybackState->GetPreAnimatedState())
611 Вызывает State.EnableGlobalPreAnimatedStateCapture()
613 Объявляет — FPreAnimatedTokenProducer Producer(&TestValue1);
616 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(PlaybackState, SectionKey1, false);
618 Цикл — for (int32 Iteration = 0; Iteration < 1000000; ++Iteration)
620   Вызывает State.SavePreAnimatedState(AnimType1, Producer)
622 Возвращает true
```

<a id="sym-1470167"></a>

## FMovieScenePreAnimatedStateGroupedKeepOutlivesRestoreNoGlobalTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 627 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateGroupedKeepOutlivesRestoreNoGlobalTest,"System.Engine.Sequencer.Pre-Animated State.Grouped Keep Outlives Restore No Global",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateGroupedKeepOutlivesRestoreNoGlobalTest::RunTest(const FString & Parameters)
```

AST · строки 627–651

```
629 Объявляет — using namespace Impl;
630 Объявляет — using namespace UE::MovieScene;
632 Объявляет — FPreAnimatedStorageHarness Harness;
633 Вызывает Harness.SetCapturingGlobalState(false)
635 Объявляет — FPreAnimatedStateEntry Entry = Harness.MakeEntry(Harness.Linker.Get(), /*bGrouped*/ true);
637 Объявляет — FPreAnimatedStateMetaData Restore = Harness.MakeContributor(Entry, /*bWantsRestoreState*/ true);
638 Объявляет — FPreAnimatedStateMetaData Keep = Harness.MakeContributor(Entry, /*bWantsRestoreState*/ false);
640 Вызывает Harness.Extension().AddMetaData(Restore)
641 Вызывает Harness.Extension().AddMetaData(Keep)
642 Вызывает TestTrue(TEXT("Entry should exist while both contributors are present."), Harness.Extension().MetaDataExists(Entry))
644 Вызывает Harness.Extension().RemoveMetaData(Restore)
645 Вызывает TestTrue(TEXT("Entry should still exist while the Keep State contributor remains."), Harness.Extension().MetaDataExists(Entry))
646 Вызывает TestTrue(TEXT("Storage entry should remain allocated while the Keep State contributor remains."), Harness.Storage->IsStorageInitialized(Entry.ValueHandle.StorageIndex))
648 Вызывает Harness.Extension().DiscardStateForGroup(Entry.GroupHandle)
650 Возвращает true
```

<a id="sym-1470168"></a>

## FMovieScenePreAnimatedStateGroupedKeepOutlivesRestoreWithGlobalTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 655 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateGroupedKeepOutlivesRestoreWithGlobalTest,"System.Engine.Sequencer.Pre-Animated State.Grouped Keep Outlives Restore With Global",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateGroupedKeepOutlivesRestoreWithGlobalTest::RunTest(const FString & Parameters)
```

AST · строки 655–675

```
657 Объявляет — using namespace Impl;
658 Объявляет — using namespace UE::MovieScene;
660 Объявляет — FPreAnimatedStorageHarness Harness;
661 Вызывает Harness.SetCapturingGlobalState(true)
663 Объявляет — FPreAnimatedStateEntry Entry = Harness.MakeEntry(Harness.Linker.Get(), /*bGrouped*/ true);
665 Вызывает Harness.Extension().AddMetaData(Harness.MakeContributor(Entry, /*bWantsRestoreState*/ true))
666 Вызывает Harness.Extension().AddMetaData(Harness.MakeContributor(Entry, /*bWantsRestoreState*/ false))
668 Вызывает Harness.Extension().RemoveMetaData(Harness.MakeContributor(Entry, /*bWantsRestoreState*/ true))
669 Вызывает TestTrue(TEXT("Entry should still exist while the Keep State contributor remains."), Harness.Extension().MetaDataExists(Entry))
670 Вызывает TestTrue(TEXT("Cached value should be kept (promoted to persistent) while capturing global state."), Harness.Storage->IsStorageInitialized(Entry.ValueHandle.StorageIndex))
672 Вызывает Harness.Extension().DiscardStateForGroup(Entry.GroupHandle)
674 Возвращает true
```

<a id="sym-1470169"></a>

## FMovieScenePreAnimatedStateGroupedDrainThenDiscardTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 679 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateGroupedDrainThenDiscardTest,"System.Engine.Sequencer.Pre-Animated State.Grouped Drain Then Discard Group",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateGroupedDrainThenDiscardTest::RunTest(const FString & Parameters)
```

AST · строки 679–702

```
681 Объявляет — using namespace Impl;
682 Объявляет — using namespace UE::MovieScene;
684 Объявляет — FPreAnimatedStorageHarness Harness;
685 Вызывает Harness.SetCapturingGlobalState(false)
687 Объявляет — FPreAnimatedStateEntry Entry = Harness.MakeEntry(Harness.Linker.Get(), /*bGrouped*/ true);
689 Объявляет — FPreAnimatedStateMetaData Restore = Harness.MakeContributor(Entry, /*bWantsRestoreState*/ true);
690 Объявляет — FPreAnimatedStateMetaData Keep = Harness.MakeContributor(Entry, /*bWantsRestoreState*/ false);
692 Вызывает Harness.Extension().AddMetaData(Restore)
693 Вызывает Harness.Extension().AddMetaData(Keep)
695 Вызывает Harness.Extension().RemoveMetaData(Restore)
696 Вызывает Harness.Extension().RemoveMetaData(Keep)
697 Вызывает TestTrue(TEXT("Entry should linger after the last contributor is removed, until the group is swept."), Harness.Extension().MetaDataExists(Entry))
699 Вызывает Harness.Extension().DiscardStateForGroup(Entry.GroupHandle)
701 Возвращает true
```

<a id="sym-1470170"></a>

## FMovieScenePreAnimatedStateGroupedReAddRestoreTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 706 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateGroupedReAddRestoreTest,"System.Engine.Sequencer.Pre-Animated State.Grouped Re-Add Restore",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateGroupedReAddRestoreTest::RunTest(const FString & Parameters)
```

AST · строки 706–730

```
708 Объявляет — using namespace Impl;
709 Объявляет — using namespace UE::MovieScene;
711 Объявляет — FPreAnimatedStorageHarness Harness;
712 Вызывает Harness.SetCapturingGlobalState(false)
714 Объявляет — FPreAnimatedStateEntry Entry = Harness.MakeEntry(Harness.Linker.Get(), /*bGrouped*/ true);
716 Вызывает Harness.Extension().AddMetaData(Harness.MakeContributor(Entry, /*bWantsRestoreState*/ true))
717 Вызывает Harness.Extension().AddMetaData(Harness.MakeContributor(Entry, /*bWantsRestoreState*/ false))
718 Вызывает Harness.Extension().RemoveMetaData(Harness.MakeContributor(Entry, /*bWantsRestoreState*/ true))
720 Вызывает Harness.Extension().AddMetaData(Harness.MakeContributor(Entry, /*bWantsRestoreState*/ true))
722 Вызывает TestEqual(TEXT("A new Restore State contributor should require transient storage."), (int32)Harness.Extension().GetStorageRequirement(Entry), (int32)EPreAnimatedStorageRequirement::Transient)
724 Вызывает TestTrue(TEXT("The kept storage entry should still be valid for the new contributor."), Harness.Storage->IsStorageInitialized(Entry.ValueHandle.StorageIndex))
727 Вызывает Harness.Extension().DiscardStateForGroup(Entry.GroupHandle)
729 Возвращает true
```

<a id="sym-1470171"></a>

## FMovieScenePreAnimatedStateUngroupedKeepOutlivesRestoreNoGlobalTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieScenePreAnimatedStateTests.cpp, строка 734 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieScenePreAnimatedStateUngroupedKeepOutlivesRestoreNoGlobalTest,"System.Engine.Sequencer.Pre-Animated State.Ungrouped Keep Outlives Restore No Global",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieScenePreAnimatedStateUngroupedKeepOutlivesRestoreNoGlobalTest::RunTest(const FString & Parameters)
```

AST · строки 734–758

```
736 Объявляет — using namespace Impl;
737 Объявляет — using namespace UE::MovieScene;
739 Объявляет — FPreAnimatedStorageHarness Harness;
740 Вызывает Harness.SetCapturingGlobalState(false)
742 Объявляет — FPreAnimatedStateEntry Entry = Harness.MakeEntry(Harness.Linker.Get(), /*bGrouped*/ false);
744 Объявляет — FPreAnimatedStateMetaData Restore = Harness.MakeContributor(Entry, /*bWantsRestoreState*/ true);
745 Объявляет — FPreAnimatedStateMetaData Keep = Harness.MakeContributor(Entry, /*bWantsRestoreState*/ false);
747 Вызывает Harness.Extension().AddMetaData(Restore)
748 Вызывает Harness.Extension().AddMetaData(Keep)
750 Вызывает Harness.Extension().RemoveMetaData(Restore)
751 Вызывает TestTrue(TEXT("Ungrouped entry should still exist while the Keep State contributor remains."), Harness.Extension().MetaDataExists(Entry))
752 Вызывает TestTrue(TEXT("Storage entry should remain allocated while the Keep State contributor remains."), Harness.Storage->IsStorageInitialized(Entry.ValueHandle.StorageIndex))
754 Вызывает Harness.Extension().RemoveMetaData(Keep)
755 Вызывает Harness.Extension().DiscardStateForStorage(Entry.ValueHandle.TypeID, Entry.ValueHandle.StorageIndex)
757 Возвращает true
```

<a id="sym-1470172"></a>

## TBitIt::TBitIt

Source/Runtime/MovieScene/Private/Tests/MovieSceneSparseBitSetTests.cpp, строка 15 · function

```
TBitIt::TBitIt()
```

AST · строки 15–17

```
16 Инициализирует — : RemainingBits(0)
17 Пустое тело функции.
```

<a id="sym-1470173"></a>

## TBitIt::TBitIt

Source/Runtime/MovieScene/Private/Tests/MovieSceneSparseBitSetTests.cpp, строка 19 · function

```
TBitIt::TBitIt(T InRemainingBits)
```

AST · строки 19–21

```
20 Инициализирует — : RemainingBits(InRemainingBits)
21 Пустое тело функции.
```

<a id="sym-1470174"></a>

## operator ==

Source/Runtime/MovieScene/Private/Tests/MovieSceneSparseBitSetTests.cpp, строка 23 · function

```
bool operator ==(const TBitIt & A,const TBitIt & B)
```

Результат определяет оператор == для левого операнда A.RemainingBits и правого операнда B.RemainingBits.

AST · строки 23–26

```
25 Возвращает A.RemainingBits == B.RemainingBits
```

<a id="sym-1470175"></a>

## TBitIt::operator bool

Source/Runtime/MovieScene/Private/Tests/MovieSceneSparseBitSetTests.cpp, строка 28 · function

```
TBitIt::operator bool() const
```

Результат определяет оператор != для левого операнда RemainingBits и правого операнда 0.

Границы Ctags · строки 28–31

```
30 Возвращает RemainingBits != 0
```

<a id="sym-1470176"></a>

## TBitIt::operator *

Source/Runtime/MovieScene/Private/Tests/MovieSceneSparseBitSetTests.cpp, строка 33 · function

```
uint32 TBitIt::operator *()
```

Возвращает результат UE::MovieScene::Private::CountTrailingZeros с аргументами RemainingBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UE::MovieScene::Private::CountTrailingZeros(RemainingBits)
```

<a id="sym-1470177"></a>

## TBitIt::operator ++

Source/Runtime/MovieScene/Private/Tests/MovieSceneSparseBitSetTests.cpp, строка 38 · function

```
TBitIt & TBitIt::operator ++()
```

Границы Ctags · строки 38–43

```
41 Записывает в RemainingBits значение RemainingBits & (RemainingBits - 1)
42 Возвращает *this
```

<a id="sym-1470178"></a>

## UE::MovieScene::Tests::TestBitSet

Source/Runtime/MovieScene/Private/Tests/MovieSceneSparseBitSetTests.cpp, строка 54 · function

```
void UE::MovieScene::Tests::TestBitSet(FAutomationTestBase * Test,SparseBitSet & InBitSet)
```

AST · строки 54–96

```
57 Объявляет — const uint32 MaxBitIndex = InBitSet.GetMaxNumBits();
60 Объявляет — static int32 SeedOverride = 0;
61 Объявляет — const int32 InitialSeed = SeedOverride == 0 ? FMath::Rand() : SeedOverride;
62 Объявляет — FRandomStream Random(InitialSeed);
64 Вызывает UE_LOGF(LogMovieScene, Display, "Running tests for %ls with a random seed %i...", GetGeneratedTypeName<SparseBitSet>(), InitialSeed)
66 Объявляет — TSet<uint32> SetIndices;
67 Объявляет — const int32 Num = Random.RandHelper(static_cast<int32>(FMath::Min(InBitSet.GetMaxNumBits(), 128u)));
69 Цикл — for (int32 Index = 0; Index < Num; ++Index)
71   Объявляет — const uint32 Bit = Random.GetUnsignedInt() % MaxBitIndex;
72   Вызывает InBitSet.SetBit(Bit)
73   Вызывает SetIndices.Add(Bit)
76 Вызывает Test->TestEqual(TEXT("Num Set Bits"), InBitSet.CountSetBits(), static_cast<uint32>(SetIndices.Num()))
79 Цикл — for (uint32 BitIndex = 0; BitIndex < FMath::Min(MaxBitIndex, 64u*64u); ++BitIndex)
81   Вызывает Test->TestEqual(FString::Printf(TEXT("Bit index %d"), BitIndex), InBitSet.IsBitSet(BitIndex), SetIndices.Contains(BitIndex))
85 Объявляет — int32 NumIterated = 0;
86 Перебор — for (int32 BitIndex : InBitSet)
88   Операция — ++NumIterated
89   Если (!SetIndices.Contains(BitIndex))
91     Вызывает Test->AddError(FString::Printf(TEXT("Bit %i was iterated but it shouldn't be set!"), BitIndex))
95 Вызывает Test->TestEqual(TEXT("Number of iterated bits"), NumIterated, SetIndices.Num())
```

<a id="sym-1470179"></a>

## FMovieSceneSparseBitSetTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneSparseBitSetTests.cpp, строка 103 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneSparseBitSetTest,"System.Engine.Sequencer.SparseBitSet",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieSceneSparseBitSetTest::RunTest(const FString & Parameters)
```

AST · строки 103–232

```
105 Объявляет — using namespace UE::MovieScene;
106 Объявляет — using namespace UE::MovieScene::Tests;
110 Объявляет — TFixedSparseBitSet<uint8, TDynamicSparseBitSetBucketStorage<uint8, 4>> BitSet8_8;
111 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint8, ...<uint8>>::GetMaxNumBits"), BitSet8_8.GetMaxNumBits(), 8u*8u)
112 Вызывает TestBitSet(this, BitSet8_8)
114 Объявляет — TFixedSparseBitSet<uint16, TDynamicSparseBitSetBucketStorage<uint8, 4>> BitSet16_8;
115 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint16, ...<uint8>>::GetMaxNumBits"), BitSet16_8.GetMaxNumBits(), 16u*8u)
116 Вызывает TestBitSet(this, BitSet16_8)
118 Объявляет — TFixedSparseBitSet<uint32, TDynamicSparseBitSetBucketStorage<uint8, 4>> BitSet32_8;
119 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint32, ...<uint8>>::GetMaxNumBits"), BitSet32_8.GetMaxNumBits(), 32u*8u)
120 Вызывает TestBitSet(this, BitSet32_8)
122 Объявляет — TFixedSparseBitSet<uint64, TDynamicSparseBitSetBucketStorage<uint8, 4>> BitSet64_8;
123 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint64, ...<uint8>>::GetMaxNumBits"), BitSet64_8.GetMaxNumBits(), 64u*8u)
124 Вызывает TestBitSet(this, BitSet64_8)
127 Объявляет — TFixedSparseBitSet<uint8, TDynamicSparseBitSetBucketStorage<uint16, 4>> BitSet8_16;
128 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint8, ...<uint16>>::GetMaxNumBits"), BitSet8_16.GetMaxNumBits(), 8u*16u)
129 Вызывает TestBitSet(this, BitSet8_16)
131 Объявляет — TFixedSparseBitSet<uint16, TDynamicSparseBitSetBucketStorage<uint16, 4>> BitSet16_16;
132 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint16, ...<uint16>>::GetMaxNumBits"), BitSet16_16.GetMaxNumBits(), 16u*16u)
133 Вызывает TestBitSet(this, BitSet16_16)
135 Объявляет — TFixedSparseBitSet<uint32, TDynamicSparseBitSetBucketStorage<uint16, 4>> BitSet32_16;
136 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint32, ...<uint16>>::GetMaxNumBits"), BitSet32_16.GetMaxNumBits(), 32u*16u)
137 Вызывает TestBitSet(this, BitSet32_16)
139 Объявляет — TFixedSparseBitSet<uint64, TDynamicSparseBitSetBucketStorage<uint16, 4>> BitSet64_16;
140 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint64, ...<uint16>>::GetMaxNumBits"), BitSet64_16.GetMaxNumBits(), 64u*16u)
141 Вызывает TestBitSet(this, BitSet64_16)
144 Объявляет — TFixedSparseBitSet<uint8, TDynamicSparseBitSetBucketStorage<uint32, 4>> BitSet8_32;
145 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint8, ...<uint32>>::GetMaxNumBits"), BitSet8_32.GetMaxNumBits(), 8u*32u)
146 Вызывает TestBitSet(this, BitSet8_32)
148 Объявляет — TFixedSparseBitSet<uint16, TDynamicSparseBitSetBucketStorage<uint32, 4>> BitSet16_32;
149 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint16, ...<uint32>>::GetMaxNumBits"), BitSet16_32.GetMaxNumBits(), 16u*32u)
150 Вызывает TestBitSet(this, BitSet16_32)
152 Объявляет — TFixedSparseBitSet<uint32, TDynamicSparseBitSetBucketStorage<uint32, 4>> BitSet32_32;
153 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint32, ...<uint32>>::GetMaxNumBits"), BitSet32_32.GetMaxNumBits(), 32u*32u)
154 Вызывает TestBitSet(this, BitSet32_32)
156 Объявляет — TFixedSparseBitSet<uint64, TDynamicSparseBitSetBucketStorage<uint32, 4>> BitSet64_32;
157 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint64, ...<uint32>>::GetMaxNumBits"), BitSet64_32.GetMaxNumBits(), 64u*32u)
158 Вызывает TestBitSet(this, BitSet64_32)
161 Объявляет — TFixedSparseBitSet<uint8, TDynamicSparseBitSetBucketStorage<uint64, 4>> BitSet8_64;
162 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint8, ...<uint64>>::GetMaxNumBits"), BitSet8_64.GetMaxNumBits(), 8u*64u)
163 Вызывает TestBitSet(this, BitSet8_64)
165 Объявляет — TFixedSparseBitSet<uint16, TDynamicSparseBitSetBucketStorage<uint64, 4>> BitSet16_64;
166 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint16, ...<uint64>>::GetMaxNumBits"), BitSet16_64.GetMaxNumBits(), 16u*64u)
167 Вызывает TestBitSet(this, BitSet16_64)
169 Объявляет — TFixedSparseBitSet<uint32, TDynamicSparseBitSetBucketStorage<uint64, 4>> BitSet32_64;
170 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint32, ...<uint64>>::GetMaxNumBits"), BitSet32_64.GetMaxNumBits(), 32u*64u)
171 Вызывает TestBitSet(this, BitSet32_64)
173 Объявляет — TFixedSparseBitSet<uint64, TDynamicSparseBitSetBucketStorage<uint64, 4>> BitSet64_64;
174 Вызывает TestEqual(TEXT("TFixedSparseBitSet<uint64, ...<uint64>>::GetMaxNumBits"), BitSet64_64.GetMaxNumBits(), 64u*64u)
175 Вызывает TestBitSet(this, BitSet64_64)
180 Объявляет — TDynamicSparseBitSet<uint8, TDynamicSparseBitSetBucketStorage<uint8, 4>> BitSet8_8;
181 Вызывает TestBitSet(this, BitSet8_8)
183 Объявляет — TDynamicSparseBitSet<uint16, TDynamicSparseBitSetBucketStorage<uint8, 4>> BitSet16_8;
184 Вызывает TestBitSet(this, BitSet16_8)
186 Объявляет — TDynamicSparseBitSet<uint32, TDynamicSparseBitSetBucketStorage<uint8, 4>> BitSet32_8;
187 Вызывает TestBitSet(this, BitSet32_8)
189 Объявляет — TDynamicSparseBitSet<uint64, TDynamicSparseBitSetBucketStorage<uint8, 4>> BitSet64_8;
190 Вызывает TestBitSet(this, BitSet64_8)
193 Объявляет — TDynamicSparseBitSet<uint8, TDynamicSparseBitSetBucketStorage<uint16, 4>> BitSet8_16;
194 Вызывает TestBitSet(this, BitSet8_16)
196 Объявляет — TDynamicSparseBitSet<uint16, TDynamicSparseBitSetBucketStorage<uint16, 4>> BitSet16_16;
197 Вызывает TestBitSet(this, BitSet16_16)
199 Объявляет — TDynamicSparseBitSet<uint32, TDynamicSparseBitSetBucketStorage<uint16, 4>> BitSet32_16;
200 Вызывает TestBitSet(this, BitSet32_16)
202 Объявляет — TDynamicSparseBitSet<uint64, TDynamicSparseBitSetBucketStorage<uint16, 4>> BitSet64_16;
203 Вызывает TestBitSet(this, BitSet64_16)
206 Объявляет — TDynamicSparseBitSet<uint8, TDynamicSparseBitSetBucketStorage<uint32, 4>> BitSet8_32;
207 Вызывает TestBitSet(this, BitSet8_32)
209 Объявляет — TDynamicSparseBitSet<uint16, TDynamicSparseBitSetBucketStorage<uint32, 4>> BitSet16_32;
210 Вызывает TestBitSet(this, BitSet16_32)
212 Объявляет — TDynamicSparseBitSet<uint32, TDynamicSparseBitSetBucketStorage<uint32, 4>> BitSet32_32;
213 Вызывает TestBitSet(this, BitSet32_32)
215 Объявляет — TDynamicSparseBitSet<uint64, TDynamicSparseBitSetBucketStorage<uint32, 4>> BitSet64_32;
216 Вызывает TestBitSet(this, BitSet64_32)
219 Объявляет — TDynamicSparseBitSet<uint8, TDynamicSparseBitSetBucketStorage<uint64, 4>> BitSet8_64;
220 Вызывает TestBitSet(this, BitSet8_64)
222 Объявляет — TDynamicSparseBitSet<uint16, TDynamicSparseBitSetBucketStorage<uint64, 4>> BitSet16_64;
223 Вызывает TestBitSet(this, BitSet16_64)
225 Объявляет — TDynamicSparseBitSet<uint32, TDynamicSparseBitSetBucketStorage<uint64, 4>> BitSet32_64;
226 Вызывает TestBitSet(this, BitSet32_64)
228 Объявляет — TDynamicSparseBitSet<uint64, TDynamicSparseBitSetBucketStorage<uint64, 4>> BitSet64_64;
229 Вызывает TestBitSet(this, BitSet64_64)
231 Возвращает true
```

<a id="sym-1470180"></a>

## UTestMovieSceneTrack::CreateTemplateForSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 9 · function

```
FMovieSceneEvalTemplatePtr UTestMovieSceneTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

Возвращает результат FTestMovieSceneEvalTemplate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает FTestMovieSceneEvalTemplate()
```

<a id="sym-1470181"></a>

## UTestMovieSceneTrack::AddSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 14 · function

```
void UTestMovieSceneTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 14–20

```
16 Если (UTestMovieSceneSection* TestSection = Cast<UTestMovieSceneSection>(&Section))
18   Вызывает SectionArray.Add(TestSection)
```

<a id="sym-1470182"></a>

## UTestMovieSceneTrack::SupportsType

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 22 · function

```
bool UTestMovieSceneTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 22–25

```
24 Возвращает SectionClass == UTestMovieSceneSection::StaticClass()
```

<a id="sym-1470183"></a>

## UTestMovieSceneTrack::CreateNewSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 27 · function

```
UMovieSceneSection * UTestMovieSceneTrack::CreateNewSection()
```

AST · строки 27–30

```
29 Возвращает NewObject<UTestMovieSceneSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1470184"></a>

## UTestMovieSceneTrack::HasSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 33 · function

```
bool UTestMovieSceneTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат SectionArray.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает SectionArray.Contains(&Section)
```

<a id="sym-1470185"></a>

## UTestMovieSceneTrack::IsEmpty

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 39 · function

```
bool UTestMovieSceneTrack::IsEmpty() const
```

AST · строки 39–42

```
41 Возвращает SectionArray.Num() == 0
```

<a id="sym-1470186"></a>

## UTestMovieSceneTrack::RemoveSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 44 · function

```
void UTestMovieSceneTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление SectionArray.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает SectionArray.Remove(&Section)
```

<a id="sym-1470187"></a>

## UTestMovieSceneTrack::RemoveSectionAt

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 49 · function

```
void UTestMovieSceneTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление SectionArray.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает SectionArray.RemoveAt(SectionIndex)
```

<a id="sym-1470188"></a>

## UTestMovieSceneEvalHookTrack::AddSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 56 · function

```
void UTestMovieSceneEvalHookTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 56–62

```
58 Если (UTestMovieSceneEvalHookSection* TestSection = Cast<UTestMovieSceneEvalHookSection>(&Section))
60   Вызывает SectionArray.Add(TestSection)
```

<a id="sym-1470189"></a>

## UTestMovieSceneEvalHookTrack::SupportsType

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 64 · function

```
bool UTestMovieSceneEvalHookTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 64–67

```
66 Возвращает SectionClass == UTestMovieSceneEvalHookSection::StaticClass()
```

<a id="sym-1470190"></a>

## UTestMovieSceneEvalHookTrack::CreateNewSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 69 · function

```
UMovieSceneSection * UTestMovieSceneEvalHookTrack::CreateNewSection()
```

AST · строки 69–72

```
71 Возвращает NewObject<UTestMovieSceneEvalHookSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1470191"></a>

## UTestMovieSceneEvalHookTrack::HasSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 75 · function

```
bool UTestMovieSceneEvalHookTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат SectionArray.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает SectionArray.Contains(&Section)
```

<a id="sym-1470192"></a>

## UTestMovieSceneEvalHookTrack::IsEmpty

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 81 · function

```
bool UTestMovieSceneEvalHookTrack::IsEmpty() const
```

AST · строки 81–84

```
83 Возвращает SectionArray.Num() == 0
```

<a id="sym-1470193"></a>

## UTestMovieSceneEvalHookTrack::RemoveSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 86 · function

```
void UTestMovieSceneEvalHookTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление SectionArray.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает SectionArray.Remove(&Section)
```

<a id="sym-1470194"></a>

## UTestMovieSceneEvalHookTrack::RemoveSectionAt

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.cpp, строка 91 · function

```
void UTestMovieSceneEvalHookTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление SectionArray.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает SectionArray.RemoveAt(SectionIndex)
```

<a id="sym-1470195"></a>

## FTestMovieSceneEvalTemplate::GetScriptStructImpl

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 24 · function

```
UScriptStruct & FTestMovieSceneEvalTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 24–24

```
24 Возвращает *StaticStruct()
```

<a id="sym-1470196"></a>

## UTestMovieSceneTrack::GetAllSections

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 34 · function

```
const TArray<UMovieSceneSection * > & UTestMovieSceneTrack::GetAllSections() const
```

Границы Ctags · строки 34–34

```
34 Возвращает SectionArray
```

<a id="sym-1470197"></a>

## UTestMovieSceneTrack::CreateTemplateForSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 35 · prototype

```
FMovieSceneEvalTemplatePtr UTestMovieSceneTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470180)

<a id="sym-1470198"></a>

## UTestMovieSceneTrack::IsEmpty

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 37 · prototype

```
bool UTestMovieSceneTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470185)

<a id="sym-1470199"></a>

## UTestMovieSceneTrack::SupportsType

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 38 · prototype

```
bool UTestMovieSceneTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470182)

<a id="sym-1470200"></a>

## UTestMovieSceneTrack::AddSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 39 · prototype

```
void UTestMovieSceneTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470181)

<a id="sym-1470201"></a>

## UTestMovieSceneTrack::CreateNewSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 40 · prototype

```
class:UMovieSceneSection * UTestMovieSceneTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470183)

<a id="sym-1470202"></a>

## UTestMovieSceneTrack::HasSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 41 · prototype

```
bool UTestMovieSceneTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470184)

<a id="sym-1470203"></a>

## UTestMovieSceneTrack::RemoveSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 42 · prototype

```
void UTestMovieSceneTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470186)

<a id="sym-1470204"></a>

## UTestMovieSceneTrack::RemoveSectionAt

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 43 · prototype

```
void UTestMovieSceneTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470187)

<a id="sym-1470205"></a>

## UTestMovieSceneTrack::GetDisplayName

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 46 · function

```
FText UTestMovieSceneTrack::GetDisplayName() const
```

AST · строки 46–46

```
46 Возвращает FText::FromString(TEXT("Unnamed Track"))
```

<a id="sym-1470206"></a>

## UTestMovieSceneSequence::UTestMovieSceneSequence

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 69 · function

```
UTestMovieSceneSequence::UTestMovieSceneSequence(const FObjectInitializer & ObjInit)
```

AST · строки 69–76

```
70 Инициализирует — : Super(ObjInit)
72 Если (!HasAnyFlags(RF_ClassDefaultObject))
74   Записывает в MovieScene значение ObjInit.CreateDefaultSubobject<UMovieScene>(this, "MovieScene")
```

<a id="sym-1470207"></a>

## UTestMovieSceneSequence::BindPossessableObject

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 79 · function

```
void UTestMovieSceneSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1470208"></a>

## UTestMovieSceneSequence::CanPossessObject

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 80 · function

```
bool UTestMovieSceneSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-1470209"></a>

## UTestMovieSceneSequence::LocateBoundObjects

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 81 · function

```
void UTestMovieSceneSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1470210"></a>

## UTestMovieSceneSequence::GetParentObject

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 82 · function

```
UObject * UTestMovieSceneSequence::GetParentObject(UObject * Object) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 82–82

```
82 Возвращает nullptr
```

<a id="sym-1470211"></a>

## UTestMovieSceneSequence::UnbindPossessableObjects

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 83 · function

```
void UTestMovieSceneSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1470212"></a>

## UTestMovieSceneSequence::UnbindObjects

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 84 · function

```
void UTestMovieSceneSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * Context)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1470213"></a>

## UTestMovieSceneSequence::UnbindInvalidObjects

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 85 · function

```
void UTestMovieSceneSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * Context)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1470214"></a>

## UTestMovieSceneSequence::GetMovieScene

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 86 · function

```
UMovieScene * UTestMovieSceneSequence::GetMovieScene() const
```

AST · строки 86–86

```
86 Возвращает MovieScene
```

<a id="sym-1470215"></a>

## UTestMovieSceneSubTrack::GetAllSections

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 98 · function

```
const TArray<UMovieSceneSection * > & UTestMovieSceneSubTrack::GetAllSections() const
```

Границы Ctags · строки 98–98

```
98 Возвращает SectionArray
```

<a id="sym-1470216"></a>

## UTestMovieSceneEvalHookTrack::GetAllSections

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 116 · function

```
const TArray<UMovieSceneSection * > & UTestMovieSceneEvalHookTrack::GetAllSections() const
```

Границы Ctags · строки 116–116

```
116 Возвращает SectionArray
```

<a id="sym-1470217"></a>

## UTestMovieSceneEvalHookTrack::IsEmpty

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 118 · prototype

```
bool UTestMovieSceneEvalHookTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470192)

<a id="sym-1470218"></a>

## UTestMovieSceneEvalHookTrack::SupportsType

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 119 · prototype

```
bool UTestMovieSceneEvalHookTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470189)

<a id="sym-1470219"></a>

## UTestMovieSceneEvalHookTrack::AddSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 120 · prototype

```
void UTestMovieSceneEvalHookTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470188)

<a id="sym-1470220"></a>

## UTestMovieSceneEvalHookTrack::CreateNewSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 121 · prototype

```
UMovieSceneSection * UTestMovieSceneEvalHookTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1471.md#sym-1470190)

<a id="sym-1470221"></a>

## UTestMovieSceneEvalHookTrack::HasSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 122 · prototype

```
bool UTestMovieSceneEvalHookTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470191)

<a id="sym-1470222"></a>

## UTestMovieSceneEvalHookTrack::RemoveSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 123 · prototype

```
void UTestMovieSceneEvalHookTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470193)

<a id="sym-1470223"></a>

## UTestMovieSceneEvalHookTrack::RemoveSectionAt

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 124 · prototype

```
void UTestMovieSceneEvalHookTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470194)

<a id="sym-1470224"></a>

## UTestMovieSceneEvalHookTrack::GetDisplayName

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 126 · function

```
FText UTestMovieSceneEvalHookTrack::GetDisplayName() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает FText()
```

<a id="sym-1470225"></a>

## UTestMovieSceneEvalHookSection::UTestMovieSceneEvalHookSection

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 139 · function

```
UTestMovieSceneEvalHookSection::UTestMovieSceneEvalHookSection(const FObjectInitializer & ObjInit)
```

AST · строки 139–145

```
140 Инициализирует — : Super(ObjInit)
142 Записывает в bRequiresRangedHook значение true
143 Записывает в bRequiresTriggerHooks значение true
144 Записывает в EvalOptions.CompletionMode значение EMovieSceneCompletionMode::RestoreState
```

<a id="sym-1470226"></a>

## UTestMovieSceneEvalHookSection::Begin

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 152 · prototype

```
void UTestMovieSceneEvalHookSection::Begin(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470156)

<a id="sym-1470227"></a>

## UTestMovieSceneEvalHookSection::Update

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 153 · prototype

```
void UTestMovieSceneEvalHookSection::Update(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470157)

<a id="sym-1470228"></a>

## UTestMovieSceneEvalHookSection::End

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 154 · prototype

```
void UTestMovieSceneEvalHookSection::End(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470158)

<a id="sym-1470229"></a>

## UTestMovieSceneEvalHookSection::Trigger

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 155 · prototype

```
void UTestMovieSceneEvalHookSection::Trigger(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470159)

<a id="sym-1470230"></a>

## UTestMovieSceneEvalHookSection::GetTriggerTimes

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 157 · function

```
TArrayView<const FFrameNumber> UTestMovieSceneEvalHookSection::GetTriggerTimes() const
```

AST · строки 157–160

```
159 Возвращает TriggerTimes
```

<a id="sym-1470231"></a>

## ATestMovieSceneArrayPropertiesActor::ATestMovieSceneArrayPropertiesActor

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 259 · function

```
ATestMovieSceneArrayPropertiesActor::ATestMovieSceneArrayPropertiesActor(const FObjectInitializer & ObjInit)
```

AST · строки 259–261

```
260 Инициализирует — : AActor(ObjInit)
261 Пустое тело функции.
```

<a id="sym-1470232"></a>

## ATestMovieSceneArrayPropertiesActor::SetTestSetterFloat

Source/Runtime/MovieScene/Private/Tests/MovieSceneTestObjects.h, строка 264 · function

```
void ATestMovieSceneArrayPropertiesActor::SetTestSetterFloat(float InValue)
```

AST · строки 264–268

```
266 Записывает в TestSetterFloat значение InValue
267 Операция — ++NumSetTestSetterFloatCalls
```

<a id="sym-1470233"></a>

## IsEqual

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 15 · function

```
bool IsEqual(TRangeBound<FFrameNumber> A,TRangeBound<FFrameNumber> B)
```

AST · строки 15–27

```
17 Если (A.IsOpen() || B.IsOpen())
19   Возвращает A.IsOpen() == B.IsOpen()
21 Иначе
21   Если (A.IsInclusive() != B.IsInclusive())
23     Возвращает false
26 Возвращает A.GetValue() == B.GetValue()
```

<a id="sym-1470234"></a>

## IsEqual

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 30 · function

```
bool IsEqual(TRange<FFrameNumber> A,TRange<FFrameNumber> B)
```

AST · строки 30–33

```
32 Возвращает IsEqual(A.GetLowerBound(), B.GetLowerBound()) && IsEqual(A.GetUpperBound(), B.GetUpperBound())
```

<a id="sym-1470235"></a>

## IsEqual

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 36 · function

```
bool IsEqual(FFrameNumber A,FFrameNumber B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 36–39

```
38 Возвращает A.Value == B.Value
```

<a id="sym-1470236"></a>

## IsEqual

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 42 · function

```
bool IsEqual(FFrameTime A,FFrameTime B)
```

AST · строки 42–45

```
44 Возвращает IsEqual(A.FrameNumber, B.FrameNumber) && FMath::IsNearlyEqual(A.GetSubFrame(), B.GetSubFrame())
```

<a id="sym-1470237"></a>

## TransformToFrameNumber

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 50 · function

```
FFrameNumber TransformToFrameNumber(TTransform Transform,FFrameNumber Value)
```

AST · строки 50–53

```
52 Возвращает (Value * Transform).FloorToFrame()
```

<a id="sym-1470238"></a>

## TestTransform

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 57 · function

```
bool TestTransform(FAutomationTestBase & Test,TTransform Transform,TArrayView<FFrameNumber> InSource,TArrayView<FFrameNumber> InExpected,const TCHAR * TestName)
```

AST · строки 57–79

```
59 Вызывает check(InSource.Num() == InExpected.Num())
61 Объявляет — bool bSuccess = true;
62 Цикл — for (int32 Index = 0; Index < InSource.Num(); ++Index)
64   Объявляет — FFrameNumber Result = TransformToFrameNumber(Transform, InSource[Index]);
65   Если (!IsEqual(Result, InExpected[Index]))
67     Вызывает Test.AddError(FString::Printf(TEXT("Test '%s' failed (Index %d). Transform %s did not apply correctly (%s != %s)"), TestName, Index, *LexToString(Transform), *LexToString(Result), *LexToString(InExpected[Index])))
74     Записывает в bSuccess значение false
78 Возвращает bSuccess
```

<a id="sym-1470239"></a>

## TestTransform

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 83 · function

```
bool TestTransform(FAutomationTestBase & Test,TTransform Transform,TArrayView<TRange<FFrameNumber>> InSource,TArrayView<TRange<FFrameNumber>> InExpected,const TCHAR * TestName)
```

AST · строки 83–105

```
85 Вызывает check(InSource.Num() == InExpected.Num())
87 Объявляет — bool bSuccess = true;
88 Цикл — for (int32 Index = 0; Index < InSource.Num(); ++Index)
90   Объявляет — TRange<FFrameNumber> Result = InSource[Index] * Transform;
91   Если (!IsEqual(Result, InExpected[Index]))
93     Вызывает Test.AddError(FString::Printf(TEXT("Test '%s' failed (Index %d). Transform %s did not apply correctly (%s != %s)"), TestName, Index, *LexToString(Transform), *LexToString(Result), *LexToString(InExpected[Index])))
100     Записывает в bSuccess значение false
104 Возвращает bSuccess
```

<a id="sym-1470240"></a>

## TransformRange

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 108 · function

```
FMovieSceneSequenceTransform TransformRange(FFrameNumber StartA,FFrameNumber EndA,FFrameNumber StartB,FFrameNumber EndB)
```

AST · строки 108–112

```
110 Объявляет — float Scale = double( (EndB - StartB).Value ) / (EndA - StartA).Value;
111 Возвращает FMovieSceneSequenceTransform(StartB, Scale) * FMovieSceneSequenceTransform(-StartA)
```

<a id="sym-1470241"></a>

## FMovieSceneSubSectionCoreLinearTransformsTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 118 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneSubSectionCoreLinearTransformsTest,"System.Engine.Sequencer.Core.LinearTransforms",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieSceneSubSectionCoreLinearTransformsTest::RunTest(const FString & Parameters)
```

AST · строки 118–173

```
120 Объявляет — FFrameNumber SourceTimes[] = { FFrameNumber(500), FFrameNumber(525) };
125 Объявляет — bool bSuccess = true;
128 Объявляет — FFrameNumber ExpectedTimes[] = { FFrameNumber(500), FFrameNumber(525) };
132 Объявляет — FMovieSceneTimeTransform Transform(0);
133 Записывает в bSuccess значение TestTransform(*this, Transform, SourceTimes, ExpectedTimes, TEXT("IdentityTransform")) && bSuccess
135 Записывает в Transform значение Transform.Inverse()
136 Записывает в bSuccess значение TestTransform(*this, Transform, ExpectedTimes, SourceTimes, TEXT("IdentityTransformInverse")) && bSuccess
140 Объявляет — FFrameNumber ExpectedTimes[] = { FFrameNumber(1000), FFrameNumber(1050) };
144 Объявляет — FMovieSceneTimeTransform Transform(0, 2.f);
145 Записывает в bSuccess значение TestTransform(*this, Transform, SourceTimes, ExpectedTimes, TEXT("OffsetTransform")) && bSuccess
147 Записывает в Transform значение Transform.Inverse()
148 Записывает в bSuccess значение TestTransform(*this, Transform, ExpectedTimes, SourceTimes, TEXT("OffsetTransformInverse")) && bSuccess
152 Объявляет — FFrameNumber ExpectedTimes[] = { FFrameNumber(0), FFrameNumber(50) };
156 Объявляет — FMovieSceneTimeTransform Transform(-1000, 2.f);
157 Записывает в bSuccess значение TestTransform(*this, Transform, SourceTimes, ExpectedTimes, TEXT("OffsetAndScaleTransform")) && bSuccess
159 Записывает в Transform значение Transform.Inverse()
160 Записывает в bSuccess значение TestTransform(*this, Transform, ExpectedTimes, SourceTimes, TEXT("OffsetAndScaleTransformInverse")) && bSuccess
164 Объявляет — FFrameNumber ExpectedTimes[] = { FFrameNumber(0), FFrameNumber(50) };
168 Объявляет — FMovieSceneTimeTransform Transform = FMovieSceneTimeTransform(0, 2.f) * FMovieSceneTimeTransform(-500);
169 Записывает в bSuccess значение TestTransform(*this, Transform, SourceTimes, ExpectedTimes, TEXT("OffsetAndScaleTransformObtainedFromMultiplication")) && bSuccess
172 Возвращает bSuccess
```

<a id="sym-1470242"></a>

## FMovieSceneSubSectionCoreSequenceTransformsTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 179 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneSubSectionCoreSequenceTransformsTest,"System.Engine.Sequencer.Core.SequenceTransforms",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieSceneSubSectionCoreSequenceTransformsTest::RunTest(const FString & Parameters)
```

AST · строки 179–265

```
182 Объявляет — static const TRangeBound<FFrameNumber> OpenBound;
184 Объявляет — TRange<FFrameNumber> InfiniteRange(OpenBound, OpenBound);
185 Объявляет — TRange<FFrameNumber> OpenLowerRange(OpenBound, FFrameNumber(200));
186 Объявляет — TRange<FFrameNumber> OpenUpperRange(FFrameNumber(100), OpenBound);
187 Объявляет — TRange<FFrameNumber> ClosedRange(FFrameNumber(100), FFrameNumber(200));
189 Объявляет — TRange<FFrameNumber> SourceRanges[] = { InfiniteRange, OpenLowerRange, OpenUpperRange, ClosedRange };
193 Объявляет — bool bSuccess = true;
197 Объявляет — FMovieSceneSequenceTransform IdentityTransform;
199 Объявляет — TRange<FFrameNumber> Expected[] = { InfiniteRange, OpenLowerRange, OpenUpperRange, ClosedRange };
203 Записывает в bSuccess значение TestTransform(*this, IdentityTransform.LinearTransform, SourceRanges, Expected, TEXT("IdentityTransform")) && bSuccess
208 Объявляет — FMovieSceneSequenceTransform Transform(100, 1);
210 Объявляет — TRange<FFrameNumber> Expected[] = { InfiniteRange, TRange<FFrameNumber>(OpenBound, FFrameNumber(300)), TRange<FFrameNumber>(FFrameNumber(200), OpenBound), TRange<FFrameNumber>(200, 300) };
214 Записывает в bSuccess значение TestTransform(*this, Transform.LinearTransform, SourceRanges, Expected, TEXT("Simple Translation")) && bSuccess
221 Объявляет — FMovieSceneSequenceTransform Transform = TransformRange(100, 200, -200, 1000);
223 Объявляет — TRange<FFrameNumber> Expected[] = { InfiniteRange, TRange<FFrameNumber>(OpenBound, FFrameNumber(1000)), TRange<FFrameNumber>(FFrameNumber(-200), OpenBound), TRange<FFrameNumber>(-200, 1000) };
227 Записывает в bSuccess значение TestTransform(*this, Transform.LinearTransform, SourceRanges, Expected, TEXT("Simple Translation + half speed")) && bSuccess
234 Объявляет — FMovieSceneSequenceTransform SeedTransform = FMovieSceneSequenceTransform(100, 0.5f);
235 Объявляет — FMovieSceneSequenceTransform AccumulatedTransform;
237 Объявляет — FFrameTime SeedValue = 10;
238 Цикл — for (int32 i = 0; i < 5; ++i)
240   Записывает в AccumulatedTransform значение SeedTransform * AccumulatedTransform
242   Записывает в SeedValue значение SeedValue * SeedTransform
245 Объявляет — FFrameTime AccumValue = FFrameTime(10) * AccumulatedTransform;
246 Если (AccumValue != SeedValue)
248   Вызывает AddError(FString::Printf(TEXT("Accumulated transform does not have the same effect as separate transformations (%i+%.5f != %i+%.5f)"), AccumValue.FrameNumber.Value, AccumValue.GetSubFrame(), SeedValue.FrameNumber.Value, SeedValue.GetSubFrame()))
251 Объявляет — FMovieSceneInverseSequenceTransform InverseTransform = AccumulatedTransform.Inverse();
253 Объявляет — TOptional<FFrameTime> InverseValue = InverseTransform.TryTransformTime(AccumValue);
254 Если (!InverseValue.IsSet())
256   Вызывает AddError(FString::Printf(TEXT("Inverse accumulated transform did not return a valid time")))
258 Иначе
258   Если (InverseValue.GetValue() != 10)
260     Вызывает AddError(FString::Printf(TEXT("Inverse accumulated transform does not return value back to its original value (%i+%.5f != 10)"), InverseValue->FrameNumber.Value, InverseValue->GetSubFrame()))
264 Возвращает true
```

<a id="sym-1470243"></a>

## FMovieSceneSubSectionCoreWarpingAndScalingTransformsTest::RunTest

Source/Runtime/MovieScene/Private/Tests/MovieSceneTransformTests.cpp, строка 271 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMovieSceneSubSectionCoreWarpingAndScalingTransformsTest,"System.Engine.Sequencer.Core.WarpingAndScalingTransforms",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMovieSceneSubSectionCoreWarpingAndScalingTransformsTest::RunTest(const FString & Parameters)
```

AST · строки 271–478

```
275 Объявляет — FMovieSceneSequenceTransform Transform;
276 Записывает в Transform.LinearTransform значение FMovieSceneTimeTransform(0, 2.f)
277 Вызывает Transform.AddLoop(0, 30)
278 Вызывает TestEqual("Transform time 1", FFrameNumber(10) * Transform, FFrameTime(20))
281 Объявляет — FMovieSceneTransformBreadcrumbs Breadcrumbs;
282 Объявляет — FMovieSceneInverseSequenceTransform Inv = Transform.Inverse();
284 Вызывает Breadcrumbs.AddBreadcrumb(15)
285 Вызывает TestEqual("Inverse time 3", Inv.TryTransformTime(FFrameNumber(20), Breadcrumbs), TOptional<FFrameTime>(10))
287 Вызывает Breadcrumbs.Reset()
288 Вызывает Breadcrumbs.AddBreadcrumb(45)
289 Вызывает TestEqual("Inverse time 4", Inv.TryTransformTime(FFrameNumber(20), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(25)))
294 Объявляет — FMovieSceneSequenceTransform Transform;
295 Записывает в Transform.LinearTransform значение FMovieSceneTimeTransform(20, 2.f)
296 Вызывает Transform.AddLoop(20, 50)
297 Вызывает TestEqual("Transform time 5", FFrameNumber(10) * Transform, FFrameTime(40))
298 Вызывает TestEqual("Transform time 6", FFrameNumber(18) * Transform, FFrameTime(26))
300 Объявляет — FMovieSceneTransformBreadcrumbs Breadcrumbs;
301 Объявляет — FMovieSceneInverseSequenceTransform Inv = Transform.Inverse();
303 Вызывает Breadcrumbs.AddBreadcrumb(35)
304 Вызывает TestEqual("Inverse time 7", Inv.TryTransformTime(FFrameNumber(40), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(10)))
306 Вызывает Breadcrumbs.Reset()
307 Вызывает Breadcrumbs.AddBreadcrumb(65)
308 Вызывает TestEqual("Inverse time 8", Inv.TryTransformTime(FFrameNumber(40), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(25)))
313 Объявляет — FMovieSceneSequenceTransform Transform;
314 Записывает в Transform.LinearTransform значение FMovieSceneTimeTransform(-6, 2.f)
315 Вызывает Transform.AddLoop(0, 30)
316 Вызывает TestEqual("Transform time 9", FFrameNumber(13) * Transform, FFrameTime(20))
317 Вызывает TestEqual("Transform time 10", FFrameNumber(21) * Transform, FFrameTime(6))
319 Объявляет — FMovieSceneTransformBreadcrumbs Breadcrumbs;
320 Объявляет — FMovieSceneInverseSequenceTransform Inv = Transform.Inverse();
322 Вызывает Breadcrumbs.AddBreadcrumb(15)
323 Вызывает TestEqual("Inverse time 11", Inv.TryTransformTime(FFrameNumber(20), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(13)))
325 Вызывает Breadcrumbs.Reset()
326 Вызывает Breadcrumbs.AddBreadcrumb(45)
327 Вызывает TestEqual("Inverse time 12", Inv.TryTransformTime(FFrameNumber(20), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(28)))
332 Объявляет — FMovieSceneSequenceTransform Transform;
333 Записывает в Transform.LinearTransform значение FMovieSceneTimeTransform(-6 + 20, 2.f)
334 Вызывает Transform.AddLoop(20, 50)
335 Вызывает TestEqual("Transform time 13", FFrameNumber(13) * Transform, FFrameTime(40))
336 Вызывает TestEqual("Transform time 14", FFrameNumber(21) * Transform, FFrameTime(26))
338 Объявляет — FMovieSceneTransformBreadcrumbs Breadcrumbs;
339 Объявляет — FMovieSceneInverseSequenceTransform Inv = Transform.Inverse();
341 Вызывает Breadcrumbs.AddBreadcrumb(35)
342 Вызывает TestEqual("Inverse time 15", Inv.TryTransformTime(FFrameNumber(40), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(13)))
344 Вызывает Breadcrumbs.Reset()
345 Вызывает Breadcrumbs.AddBreadcrumb(65)
346 Вызывает TestEqual("Inverse time 16", Inv.TryTransformTime(FFrameNumber(40), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(28)))
351 Объявляет — FMovieSceneSequenceTransform Transform;
352 Записывает в Transform.LinearTransform значение FMovieSceneTimeTransform(-10, 1.f)
353 Вызывает Transform.AddLoop(0, 30)
354 Вызывает Transform.NestedTransforms.Emplace(FMovieSceneTimeTransform(-12, 2.f))
355 Вызывает TestEqual("Transform time 17", FFrameNumber(18) * Transform, FFrameTime(4))
356 Вызывает TestEqual("Transform time 18", FFrameNumber(55) * Transform, FFrameTime(18))
358 Объявляет — FMovieSceneTransformBreadcrumbs Breadcrumbs;
359 Объявляет — FMovieSceneInverseSequenceTransform Inv = Transform.Inverse();
361 Вызывает Breadcrumbs.AddBreadcrumb(15)
362 Вызывает TestEqual("Inverse time 17", Inv.TryTransformTime(FFrameNumber(4), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(18)))
364 Вызывает Breadcrumbs.Reset()
365 Вызывает Breadcrumbs.AddBreadcrumb(45)
366 Вызывает TestEqual("Inverse time 18", Inv.TryTransformTime(FFrameNumber(18), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(55)))
371 Объявляет — FMovieSceneSequenceTransform Transform;
372 Записывает в Transform.LinearTransform значение FMovieSceneTimeTransform(-10, 1.f)
373 Вызывает Transform.NestedTransforms.Emplace(FMovieSceneTimeTransform(-12, 2.f))
374 Вызывает Transform.AddLoop(0, 14)
375 Вызывает TestEqual("Transform time 17", FFrameNumber(19) * Transform, FFrameTime(6))
376 Вызывает TestEqual("Transform time 18", FFrameNumber(32) * Transform, FFrameTime(4))
378 Объявляет — FMovieSceneTransformBreadcrumbs Breadcrumbs;
379 Объявляет — FMovieSceneInverseSequenceTransform Inv = Transform.Inverse();
381 Вызывает Breadcrumbs.AddBreadcrumb(7)
382 Вызывает TestEqual("Inverse time 17", Inv.TryTransformTime(FFrameNumber(6), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(19)))
384 Вызывает Breadcrumbs.Reset()
385 Вызывает Breadcrumbs.AddBreadcrumb(28)
386 Вызывает TestEqual("Inverse time 18", Inv.TryTransformTime(FFrameNumber(4), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(32)))
391 Объявляет — FMovieSceneSequenceTransform Transform;
392 Записывает в Transform.LinearTransform.Offset значение FFrameTime(-100)
393 Вызывает Transform.NestedTransforms.Emplace(FMovieSceneTimeTransform(-6 + 20, 2.f))
394 Вызывает Transform.AddLoop(20, 50)
396 Вызывает TestEqual("Transform time 19", FFrameNumber(113) * Transform, FFrameTime(40))
397 Вызывает TestEqual("Transform time 20", FFrameNumber(121) * Transform, FFrameTime(26))
399 Объявляет — FMovieSceneTransformBreadcrumbs Breadcrumbs;
400 Объявляет — FMovieSceneInverseSequenceTransform Inv = Transform.Inverse();
402 Вызывает Breadcrumbs.AddBreadcrumb(35)
403 Вызывает TestEqual("Inverse time 21", Inv.TryTransformTime(FFrameNumber(40), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(113)))
405 Вызывает Breadcrumbs.Reset()
406 Вызывает Breadcrumbs.AddBreadcrumb(65)
407 Вызывает TestEqual("Inverse time 22", Inv.TryTransformTime(FFrameNumber(40), Breadcrumbs), TOptional<FFrameTime>(FFrameTime(128)))
412 Объявляет — FMovieSceneSequenceTransform Transform;
413 Вызывает Transform.NestedTransforms.Add(FMovieSceneTimeTransform(0))
414 Вызывает Transform.NestedTransforms.Add(FMovieSceneTimeWarpVariant(0.0))
415 Вызывает Transform.NestedTransforms.Add(FMovieSceneTimeTransform(30))
417 Вызывает TestEqual("Outer time 40 through 0 timescale with 30 offset", FFrameNumber(40) * Transform, FFrameTime(30))
418 Вызывает TestEqual("Outer time 0 through 0 timescale with 30 offset", FFrameNumber(0) * Transform, FFrameTime(30))
419 Вызывает TestEqual("Outer time 173 through 0 timescale with 30 offset", FFrameNumber(173) * Transform, FFrameTime(30))
425 Объявляет — FMovieSceneSequenceTransform Transform;
426 Вызывает Transform.NestedTransforms.Add(FMovieSceneTimeTransform(-10))
427 Вызывает Transform.NestedTransforms.Add(FMovieSceneTimeWarpVariant(0.0))
428 Вызывает Transform.NestedTransforms.Add(FMovieSceneTimeTransform(30))
430 Объявляет — FMovieSceneInverseSequenceTransform Inv = Transform.Inverse();
431 Если (Inv.IsLinear())
433   Вызывает AddError(FString::Printf(TEXT("Inverse of a transform with zero timescale is not correctly warping")))
436 Вызывает TestEqual("Inner time 40 through inf timescale with 10 outer offset", Inv.TryTransformTime(FFrameNumber(40)), TOptional<FFrameTime>())
437 Вызывает TestEqual("Inner time 0 through inf timescale with 10 outer offset", Inv.TryTransformTime(FFrameNumber(0)), TOptional<FFrameTime>())
438 Вызывает TestEqual("Inner time 173 through inf timescale with 10 outer offset", Inv.TryTransformTime(FFrameNumber(173)), TOptional<FFrameTime>())
439 Вызывает TestEqual("Inner time 30 through inf timescale with 10 outer offset", Inv.TryTransformTime(FFrameNumber(30)), TOptional<FFrameTime>(FFrameTime(10)))
450 Объявляет — FMovieSceneSequenceTransform OuterTransform;
451 Вызывает OuterTransform.NestedTransforms.Add(FMovieSceneTimeTransform(-10))
452 Вызывает OuterTransform.NestedTransforms.Add(FMovieSceneTimeWarpVariant(0.0))
453 Вызывает OuterTransform.NestedTransforms.Add(FMovieSceneTimeTransform(30))
455 Объявляет — FMovieSceneSequenceTransform InnerTransform;
456 Записывает в InnerTransform.LinearTransform.Offset значение FFrameNumber(5)
458 Объявляет — FMovieSceneSequenceTransform CompleteTransform = InnerTransform * OuterTransform;
460 Вызывает TestEqual("Subsequence frame through zero timescale transform", FFrameNumber(40)* CompleteTransform, FFrameTime(35))
461 Вызывает TestEqual("Subsequence frame through zero timescale transform", FFrameNumber(0)* CompleteTransform, FFrameTime(35))
462 Вызывает TestEqual("Subsequence frame through zero timescale transform", FFrameNumber(173)* CompleteTransform, FFrameTime(35))
464 Объявляет — FMovieSceneInverseSequenceTransform InvCompleteTransform = CompleteTransform.Inverse();
466 Вызывает TestEqual("Inner time 40 through inf timescale with 10 outer offset", InvCompleteTransform.TryTransformTime(FFrameNumber(40)), TOptional<FFrameTime>())
467 Вызывает TestEqual("Inner time 0 through inf timescale with 10 outer offset", InvCompleteTransform.TryTransformTime(FFrameNumber(0)), TOptional<FFrameTime>())
468 Вызывает TestEqual("Inner time 173 through inf timescale with 10 outer offset", InvCompleteTransform.TryTransformTime(FFrameNumber(173)), TOptional<FFrameTime>())
469 Вызывает TestEqual("Inner time 35 through inf timescale with 10 outer offset", InvCompleteTransform.TryTransformTime(FFrameNumber(35)), TOptional<FFrameTime>(FFrameTime(10)))
477 Возвращает true
```

<a id="sym-1470244"></a>

## FTrackInstancePropertyBindingsTests::RunTest

Source/Runtime/MovieScene/Private/Tests/TrackInstancePropertyBindingsTests.cpp, строка 26 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTrackInstancePropertyBindingsTests,"System.Engine.Sequencer.TrackInstancePropertyBindings",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FTrackInstancePropertyBindingsTests::RunTest(const FString & Parameters)
```

AST · строки 26–368

```
28 Объявляет — using namespace UE::MovieScene;
32 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
34 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("TestBool"), TEXT("TestBool"));
35 Вызывает UTEST_EQUAL("", TestActor->TestBool, false)
36 Вызывает Bindings.CallFunction<bool>(*TestActor, true)
37 Вызывает UTEST_EQUAL("", TestActor->TestBool, true)
38 Вызывает UTEST_CACHED_BINDING("", Bindings, *TestActor)
43 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
45 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("TestEnum"), TEXT("TestEnum"));
46 Вызывает UTEST_EQUAL("", TestActor->TestEnum, ETestMovieSceneEnum::One)
47 Вызывает Bindings.CallFunctionForEnum(*TestActor, (int64)ETestMovieSceneEnum::Two)
48 Вызывает UTEST_EQUAL("", TestActor->TestEnum, ETestMovieSceneEnum::Two)
49 Вызывает UTEST_CACHED_BINDING("", Bindings, *TestActor)
54 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
56 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("TestInt32"), TEXT("TestInt32"));
57 Вызывает UTEST_EQUAL("", TestActor->TestInt32, 0)
58 Вызывает Bindings.CallFunction<int32>(*TestActor, 42)
59 Вызывает UTEST_EQUAL("", TestActor->TestInt32, 42)
60 Вызывает UTEST_CACHED_BINDING("", Bindings, *TestActor)
65 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
67 Объявляет — UTestMovieSceneObject* TestObject = NewObject<UTestMovieSceneObject>();
69 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("TestObject"), TEXT("TestObject"));
70 Вызывает UTEST_EQUAL("", TestActor->TestObject.Get(), (UTestMovieSceneObject*)nullptr)
71 Вызывает Bindings.CallFunction<UObject*>(*TestActor, (UObject*)TestObject)
72 Вызывает UTEST_EQUAL("", TestActor->TestObject.Get(), TestObject)
73 Вызывает UTEST_CACHED_BINDING("", Bindings, *TestActor)
78 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
80 Объявляет — FTrackInstancePropertyBindings BindingsX(TEXT("X"), TEXT("TestVector.X"));
81 Вызывает UTEST_EQUAL("", TestActor->TestVector, FVector(0, 0, 0))
82 Вызывает BindingsX.CallFunction<double>(*TestActor, 1.0)
83 Вызывает UTEST_EQUAL("", TestActor->TestVector, FVector(1, 0, 0))
84 Вызывает UTEST_CACHED_BINDING("", BindingsX, *TestActor)
86 Объявляет — FTrackInstancePropertyBindings BindingsY(TEXT("Y"), TEXT("TestVector.Y"));
87 Вызывает UTEST_EQUAL("", TestActor->TestVector, FVector(1, 0, 0))
88 Вызывает BindingsY.CallFunction<double>(*TestActor, 2.0)
89 Вызывает UTEST_EQUAL("", TestActor->TestVector, FVector(1, 2, 0))
90 Вызывает UTEST_CACHED_BINDING("", BindingsY, *TestActor)
95 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
97 Вызывает TestActor->MultipleFloats.Add(0)
98 Вызывает TestActor->MultipleFloats.Add(1)
100 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("MultipleFloats[1]"), TEXT("MultipleFloats[1]"));
101 Вызывает UTEST_EQUAL("", TestActor->MultipleFloats[1], 1.f)
102 Вызывает Bindings.CallFunction<float>(*TestActor, 11.f)
103 Вызывает UTEST_EQUAL("", TestActor->MultipleFloats[1], 11.f)
104 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
109 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
111 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("Second"), TEXT("SingleStruct.Second"));
112 Вызывает UTEST_EQUAL("", TestActor->SingleStruct.Second, 0.f)
113 Вызывает Bindings.CallFunction<float>(*TestActor, 1.f)
114 Вызывает UTEST_EQUAL("", TestActor->SingleStruct.Second, 1.f)
115 Вызывает UTEST_CACHED_BINDING("", Bindings, *TestActor)
120 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
122 Вызывает TestActor->SingleStruct.MultipleIntegers.Add(2)
123 Вызывает TestActor->SingleStruct.MultipleIntegers.Add(3)
125 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("MultipleIntegers[1]"), TEXT("SingleStruct.MultipleIntegers[1]"));
126 Вызывает UTEST_EQUAL("", TestActor->SingleStruct.MultipleIntegers[1], 3)
127 Вызывает Bindings.CallFunction<int32>(*TestActor, 4)
128 Вызывает UTEST_EQUAL("", TestActor->SingleStruct.MultipleIntegers[1], 4)
129 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
134 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
136 Вызывает TestActor->SingleStruct.MultipleVectors.Add(FVector(2, 3, 4))
137 Вызывает TestActor->SingleStruct.MultipleVectors.Add(FVector(5, 6, 7))
139 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("X"), TEXT("SingleStruct.MultipleVectors[1].X"));
140 Вызывает UTEST_EQUAL("", TestActor->SingleStruct.MultipleVectors[1].X, 5.0)
141 Вызывает Bindings.CallFunction<double>(*TestActor, 10.0)
142 Вызывает UTEST_EQUAL("", TestActor->SingleStruct.MultipleVectors[1].X, 10.0)
143 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
148 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
150 Вызывает TestActor->MultipleStructs.Reserve(2)
151 Вызывает TestActor->MultipleStructs.Add(FTestMovieSceneStruct())
152 Вызывает TestActor->MultipleStructs.Add(FTestMovieSceneStruct{ 3.f, 5.f })
154 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("Second"), TEXT("MultipleStructs[1].Second"));
155 Вызывает UTEST_EQUAL("", TestActor->MultipleStructs[1].Second, 5.f)
156 Вызывает Bindings.CallFunction<float>(*TestActor, 10.f)
157 Вызывает UTEST_EQUAL("", TestActor->MultipleStructs[1].Second, 10.f)
158 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
160 Объявляет — const FTrackInstancePropertyBindings::FResolvedPropertyAndFunction& PropAndFunction = Bindings.FindOrAdd(*TestActor);
161 Объявляет — void* OldContainerAddress = PropAndFunction.GetContainerAddress();
162 Вызывает UTEST_EQUAL("", OldContainerAddress, (void*)&TestActor->MultipleStructs[1])
165 Вызывает TestActor->MultipleStructs.Reserve(4)
166 Вызывает UTEST_NOT_EQUAL("", OldContainerAddress, (void*)&TestActor->MultipleStructs[1])
167 Объявляет — void* NewContainerAddress = PropAndFunction.GetContainerAddress();
168 Вызывает UTEST_EQUAL("", NewContainerAddress, (void*)&TestActor->MultipleStructs[1])
173 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
175 Вызывает TestActor->MultipleStructs.Reserve(2)
176 Вызывает TestActor->MultipleStructs.Add(FTestMovieSceneStruct())
177 Вызывает TestActor->MultipleStructs.Add(FTestMovieSceneStruct())
179 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("Enum"), TEXT("MultipleStructs[1].Enum"));
180 Вызывает UTEST_EQUAL("", TestActor->MultipleStructs[1].Enum, ETestMovieSceneEnum::One)
181 Вызывает Bindings.CallFunctionForEnum(*TestActor, (int64)ETestMovieSceneEnum::Two)
182 Вызывает UTEST_EQUAL("", TestActor->MultipleStructs[1].Enum, ETestMovieSceneEnum::Two)
183 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
185 Объявляет — const FTrackInstancePropertyBindings::FResolvedPropertyAndFunction& PropAndFunction = Bindings.FindOrAdd(*TestActor);
186 Объявляет — void* OldContainerAddress = PropAndFunction.GetContainerAddress();
187 Вызывает UTEST_EQUAL("", OldContainerAddress, (void*)&TestActor->MultipleStructs[1])
190 Вызывает TestActor->MultipleStructs.Reserve(4)
191 Вызывает UTEST_NOT_EQUAL("", OldContainerAddress, (void*)&TestActor->MultipleStructs[1])
192 Объявляет — void* NewContainerAddress = PropAndFunction.GetContainerAddress();
193 Вызывает UTEST_EQUAL("", NewContainerAddress, (void*)&TestActor->MultipleStructs[1])
198 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
200 Вызывает TestActor->MultipleStructs.Reserve(2)
201 Вызывает TestActor->MultipleStructs.Add(FTestMovieSceneStruct())
202 Вызывает TestActor->MultipleStructs.Add(FTestMovieSceneStruct())
203 Вызывает TestActor->MultipleStructs[1].MultipleIntegers.Add(7)
204 Вызывает TestActor->MultipleStructs[1].MultipleIntegers.Add(8)
206 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("MultipleIntegers[1]"), TEXT("MultipleStructs[1].MultipleIntegers[1]"));
207 Вызывает UTEST_EQUAL("", TestActor->MultipleStructs[1].MultipleIntegers[1], 8)
208 Вызывает Bindings.CallFunction<int32>(*TestActor, 10)
209 Вызывает UTEST_EQUAL("", TestActor->MultipleStructs[1].MultipleIntegers[1], 10)
210 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
215 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
217 Вызывает TestActor->MultipleStructs.Reserve(2)
218 Вызывает TestActor->MultipleStructs.Add(FTestMovieSceneStruct())
219 Вызывает TestActor->MultipleStructs.Add(FTestMovieSceneStruct{ 3.f, 5.f })
220 Вызывает TestActor->MultipleStructs[1].MultipleVectors.Add(FVector(11, 12, 13))
221 Вызывает TestActor->MultipleStructs[1].MultipleVectors.Add(FVector(14, 15, 16))
223 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("X"), TEXT("MultipleStructs[1].MultipleVectors[1].X"));
224 Вызывает UTEST_EQUAL("", TestActor->MultipleStructs[1].MultipleVectors[1].X, 14.0)
225 Вызывает Bindings.CallFunction<double>(*TestActor, 20.0)
226 Вызывает UTEST_EQUAL("", TestActor->MultipleStructs[1].MultipleVectors[1].X, 20.0)
227 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
232 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
234 Объявляет — FTestMovieSceneStruct& TestStruct = TestActor->SingleInstancedStruct.InitializeAs<FTestMovieSceneStruct>();
235 Записывает в TestStruct.First значение 2.f
236 Записывает в TestStruct.Second значение 4.f
238 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("Second"), TEXT("SingleInstancedStruct.Second"));
239 Вызывает UTEST_EQUAL("", TestStruct.Second, 4.f)
240 Вызывает Bindings.CallFunction<float>(*TestActor, 8.f)
241 Вызывает UTEST_EQUAL("", TestStruct.Second, 8.f)
242 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
244 Объявляет — FMovieSceneEasingSettings& Easing = TestActor->SingleInstancedStruct.InitializeAs<FMovieSceneEasingSettings>();
245 Записывает в Easing.AutoEaseInDuration значение 5000
246 Записывает в Easing.AutoEaseOutDuration значение 5000
247 Вызывает Bindings.CallFunction<float>(*TestActor, 8.f)
249 Вызывает UTEST_EQUAL("", Easing.AutoEaseInDuration, 5000)
250 Вызывает UTEST_EQUAL("", Easing.AutoEaseOutDuration, 5000)
251 Вызывает UTEST_EQUAL("", Easing.EaseIn, TScriptInterface<IMovieSceneEasingFunction>())
252 Вызывает UTEST_EQUAL("", Easing.bManualEaseIn, false)
253 Вызывает UTEST_EQUAL("", Easing.ManualEaseInDuration, 0)
254 Вызывает UTEST_EQUAL("", Easing.EaseOut, TScriptInterface<IMovieSceneEasingFunction>())
255 Вызывает UTEST_EQUAL("", Easing.bManualEaseOut, false)
256 Вызывает UTEST_EQUAL("", Easing.ManualEaseOutDuration, 0)
261 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
263 Объявляет — FTestMovieSceneStruct& TestStruct = TestActor->SingleInstancedStruct.InitializeAs<FTestMovieSceneStruct>();
264 Записывает в TestStruct.First значение 2.f
265 Записывает в TestStruct.Second значение 4.f
267 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("Second"), TEXT("SingleInstancedStruct.Second"));
268 Вызывает UTEST_EQUAL("", TestStruct.Second, 4.f)
269 Вызывает Bindings.CallFunction<float>(*TestActor, 8.f)
270 Вызывает UTEST_EQUAL("", TestStruct.Second, 8.f)
271 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
273 Объявляет — FTestMovieSceneStruct2& TestStruct2 = TestActor->SingleInstancedStruct.InitializeAs<FTestMovieSceneStruct2>();
274 Записывает в TestStruct2.Second значение 12.f
275 Вызывает Bindings.CallFunction<float>(*TestActor, 18.f)
276 Вызывает UTEST_EQUAL("", TestStruct2.Second, 18.f)
277 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
282 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
284 Объявляет — FTestMovieSceneStruct& TestStruct = TestActor->SingleInstancedStruct.InitializeAs<FTestMovieSceneStruct>();
285 Вызывает TestStruct.MultipleIntegers.Add(3)
286 Вызывает TestStruct.MultipleIntegers.Add(4)
288 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("MultipleIntegers[1]"), TEXT("SingleInstancedStruct.MultipleIntegers[1]"));
289 Вызывает UTEST_EQUAL("", TestStruct.MultipleIntegers[1], 4)
290 Вызывает Bindings.CallFunction<int32>(*TestActor, 8)
291 Вызывает UTEST_EQUAL("", TestStruct.MultipleIntegers[1], 8)
292 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
297 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
299 Объявляет — FTestMovieSceneStruct& TestStruct = TestActor->SingleInstancedStruct.InitializeAs<FTestMovieSceneStruct>();
300 Вызывает TestStruct.MultipleVectors.Add(FVector(2, 3, 4))
301 Вызывает TestStruct.MultipleVectors.Add(FVector(5, 6, 7))
303 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("X"), TEXT("SingleInstancedStruct.MultipleVectors[1].X"));
304 Вызывает UTEST_EQUAL("", TestStruct.MultipleVectors[1].X, 5.0)
305 Вызывает Bindings.CallFunction<double>(*TestActor, 10.0)
306 Вызывает UTEST_EQUAL("", TestStruct.MultipleVectors[1].X, 10.0)
307 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
312 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
314 Вызывает TestActor->MultipleInstancedStructs.Reserve(2)
315 Вызывает TestActor->MultipleInstancedStructs.Emplace()
316 Вызывает TestActor->MultipleInstancedStructs.Emplace()
318 Объявляет — FTestMovieSceneStruct& TestStruct = TestActor->MultipleInstancedStructs[1].InitializeAs<FTestMovieSceneStruct>();
319 Записывает в TestStruct.First значение 5.f
320 Записывает в TestStruct.Second значение 9.f
322 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("Second"), TEXT("MultipleInstancedStructs[1].Second"));
323 Вызывает UTEST_EQUAL("", TestStruct.Second, 9.f)
324 Вызывает Bindings.CallFunction<float>(*TestActor, 12.f)
325 Вызывает UTEST_EQUAL("", TestStruct.Second, 12.f)
326 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
331 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
333 Вызывает TestActor->MultipleInstancedStructs.Reserve(2)
334 Вызывает TestActor->MultipleInstancedStructs.Emplace()
335 Вызывает TestActor->MultipleInstancedStructs.Emplace()
337 Объявляет — FTestMovieSceneStruct& TestStruct = TestActor->MultipleInstancedStructs[1].InitializeAs<FTestMovieSceneStruct>();
338 Вызывает TestStruct.MultipleIntegers.Add(8)
339 Вызывает TestStruct.MultipleIntegers.Add(9)
341 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("MultipleIntegers[1]"), TEXT("MultipleInstancedStructs[1].MultipleIntegers[1]"));
342 Вызывает UTEST_EQUAL("", TestStruct.MultipleIntegers[1], 9)
343 Вызывает Bindings.CallFunction<int32>(*TestActor, 12)
344 Вызывает UTEST_EQUAL("", TestStruct.MultipleIntegers[1], 12)
345 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
350 Объявляет — ATestMovieSceneArrayPropertiesActor* TestActor = NewObject<ATestMovieSceneArrayPropertiesActor>();
352 Вызывает TestActor->MultipleInstancedStructs.Reserve(2)
353 Вызывает TestActor->MultipleInstancedStructs.Emplace()
354 Вызывает TestActor->MultipleInstancedStructs.Emplace()
356 Объявляет — FTestMovieSceneStruct& TestStruct = TestActor->MultipleInstancedStructs[1].InitializeAs<FTestMovieSceneStruct>();
357 Вызывает TestStruct.MultipleVectors.Add(FVector(5, 4, 3))
358 Вызывает TestStruct.MultipleVectors.Add(FVector(2, 1, 0))
360 Объявляет — FTrackInstancePropertyBindings Bindings(TEXT("Y"), TEXT("MultipleInstancedStructs[1].MultipleVectors[1].Y"));
361 Вызывает UTEST_EQUAL("", TestStruct.MultipleVectors[1].Y, 1.0)
362 Вызывает Bindings.CallFunction<double>(*TestActor, 11.0)
363 Вызывает UTEST_EQUAL("", TestStruct.MultipleVectors[1].Y, 11.0)
364 Вызывает UTEST_VOLATILE_BINDING("", Bindings, *TestActor)
367 Возвращает true
```

<a id="sym-1470245"></a>

## UE::MovieScene::FPropertyResolutionState::GetLastStep

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 27 · function

```
const FPropertyResolutionStep * UE::MovieScene::FPropertyResolutionState::GetLastStep() const
```

AST · строки 27–34

```
29 Если (!PropertySteps.IsEmpty())
31   Возвращает &PropertySteps.Last()
33 Возвращает nullptr
```

<a id="sym-1470246"></a>

## UE::MovieScene::FindProperty

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 37 · function

```
FPropertyResolutionStep UE::MovieScene::FindProperty(void * BasePointer,UStruct * InStruct,FStringView PropertyName)
```

AST · строки 37–43

```
39 Объявляет — FPropertyResolutionStep PropertyStep;
40 Записывает в PropertyStep.ContainerAddress значение BasePointer
41 Записывает в PropertyStep.Property значение FindFProperty<FProperty>(InStruct, FName(PropertyName, FNAME_Find))
42 Возвращает PropertyStep
```

<a id="sym-1470247"></a>

## UE::MovieScene::FindPropertyAndArrayIndex

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 45 · function

```
FPropertyResolutionStep UE::MovieScene::FindPropertyAndArrayIndex(void * BasePointer,UStruct * InStruct,FStringView PropertyName)
```

AST · строки 45–74

```
48 Объявляет — int32 ArrayIndex = -1;
49 Если (PropertyName.Len() > 0 && PropertyName[PropertyName.Len() - 1] == ']')
51   Объявляет — int32 OpenIndex = 0;
52   Если (PropertyName.FindLastChar('[', OpenIndex))
56     Объявляет — FStringView TruncatedPropertyName(PropertyName.GetData(), OpenIndex);
57     Объявляет — FPropertyResolutionStep PropertyStep = FindProperty(BasePointer, InStruct, TruncatedPropertyName);
59     Объявляет — const int32 NumberLength = PropertyName.Len() - OpenIndex - 2;
60     Если (NumberLength > 0 && NumberLength <= 10)
62       Объявляет — TCHAR NumberBuffer[11];
63       Вызывает FMemory::Memzero(NumberBuffer)
64       Вызывает FMemory::Memcpy(NumberBuffer, &PropertyName[OpenIndex + 1], sizeof(TCHAR) * NumberLength)
65       Вызывает LexFromString(PropertyStep.ArrayIndex, NumberBuffer)
68     Возвращает PropertyStep
73 Возвращает FindProperty(BasePointer, InStruct, PropertyName)
```

<a id="sym-1470248"></a>

## UE::MovieScene::ResolvePropertyRecursive

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 76 · function

```
void UE::MovieScene::ResolvePropertyRecursive(void * BasePointer,UStruct * InStruct,TArrayView<const FStringView> InPropertyNames,uint32 Index,FPropertyResolutionState & OutResolutionState)
```

AST · строки 76–191

```
79 Объявляет — void* ActualBasePointer = BasePointer;
80 Объявляет — UStruct* ActualStruct = InStruct;
82 Объявляет — static FProperty* const PropertyBagValueProperty = FInstancedPropertyBag::StaticStruct()->FindPropertyByName(TEXT("Value"));
87 Если (InStruct == FInstancedStruct::StaticStruct())
90   Записывает в OutResolutionState.bIsVolatile значение true
92   Объявляет — FInstancedStruct* InstancedStruct = (FInstancedStruct*)BasePointer;
93   Объявляет — const UScriptStruct* InstancedStructType = InstancedStruct->GetScriptStruct();
94   Объявляет — uint8* InstancedStructMemory = InstancedStruct->GetMutableMemory();
96   Записывает в ActualBasePointer значение (void*)InstancedStructMemory
97   Записывает в ActualStruct значение const_cast<UScriptStruct*>(InstancedStructType)
102 Иначе
102   Если (InStruct->IsChildOf<FInstancedPropertyBag>() && InPropertyNames[Index] != PropertyBagValueProperty->GetFName())
105     Записывает в OutResolutionState.bIsVolatile значение true
107     Объявляет — FInstancedPropertyBag* PropertyBag = (FInstancedPropertyBag*)BasePointer;
110     Вызывает OutResolutionState.PropertySteps.Add(FPropertyResolutionStep{ PropertyBagValueProperty, INDEX_NONE, (void*)PropertyBag })
112     Объявляет — const UPropertyBag* PropertyBagType = PropertyBag->GetPropertyBagStruct();
113     Объявляет — uint8* PropertyBagMemory = PropertyBag->GetMutableValue().GetMemory();
115     Записывает в ActualBasePointer значение (void*)PropertyBagMemory
116     Записывает в ActualStruct значение const_cast<UPropertyBag*>(PropertyBagType)
121 Объявляет — const FPropertyResolutionStep PropertyStep = FindPropertyAndArrayIndex(ActualBasePointer, ActualStruct, InPropertyNames[Index]);
122 Если (!PropertyStep.Property)
124   Записывает в OutResolutionState.bIsValid значение false
125   Завершает вызов без значения
128 Объявляет — const bool bHasMoreSteps = InPropertyNames.IsValidIndex(Index + 1);
130 Если (PropertyStep.ArrayIndex != INDEX_NONE)
133   Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(PropertyStep.Property))
135     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(ActualBasePointer));
136     Если (ArrayHelper.IsValidIndex(PropertyStep.ArrayIndex))
139       Записывает в OutResolutionState.bIsVolatile значение true
141       Вызывает OutResolutionState.PropertySteps.Add(PropertyStep)
143       Объявляет — FStructProperty* InnerStructProp = CastField<FStructProperty>(ArrayProp->Inner);
145       Если (InnerStructProp && bHasMoreSteps)
148         Объявляет — void* ArrayElement = ArrayHelper.GetRawPtr(PropertyStep.ArrayIndex);
149         Вызывает ResolvePropertyRecursive(ArrayElement, InnerStructProp->Struct, InPropertyNames, Index + 1, OutResolutionState)
151       Иначе
154         Завершает вызов без значения
157     Иначе
160       Записывает в OutResolutionState.bIsValid значение false
163   Иначе
165     Вызывает UE_LOGF(LogMovieScene, Error, "Mismatch in property evaluation. %ls is not of type: %ls", *PropertyStep.Property->GetName(), *FArrayProperty::StaticClass()->GetName())
166     Записывает в OutResolutionState.bIsValid значение false
169 Иначе
169   Если (FStructProperty* StructProp = CastField<FStructProperty>(PropertyStep.Property))
172     Вызывает OutResolutionState.PropertySteps.Add(PropertyStep)
174     Если (bHasMoreSteps)
177       Объявляет — void* StructContainer = StructProp->ContainerPtrToValuePtr<void>(ActualBasePointer);
178       Вызывает ResolvePropertyRecursive(StructContainer, StructProp->Struct, InPropertyNames, Index + 1, OutResolutionState)
180     Иначе
183       Вызывает check(StructProp->GetName() == InPropertyNames[Index])
186   Иначе
189     Вызывает OutResolutionState.PropertySteps.Add(PropertyStep)
```

<a id="sym-1470249"></a>

## UE::MovieScene::ResolveProperty

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 193 · function

```
void UE::MovieScene::ResolveProperty(const UObject & InObject,FStringView PropertyPath,FPropertyResolutionState & OutResolutionState)
```

AST · строки 193–207

```
195 Объявляет — using namespace UE::String;
197 Объявляет — TArray<FStringView, TInlineAllocator<4>> PropertyNames;
200 Объявляет — auto ProcessToken = [&PropertyNames](FStringView Token) { PropertyNames.Emplace(Token); };
201 Вызывает ParseTokens(PropertyPath, TEXT('.'), TFunctionRef<void(FWideStringView)>(ProcessToken), EParseTokensOptions::IgnoreCase | EParseTokensOptions::SkipEmpty)
203 Если (IsValid(&InObject) && PropertyNames.Num() > 0)
205   Вызывает ResolvePropertyRecursive((void*)&InObject, InObject.GetClass(), PropertyNames, 0, OutResolutionState)
```

<a id="sym-1470250"></a>

## UE::MovieScene::ResolveProperty::__anonb49ec16d0102

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 200 · function

```
UE::MovieScene::ResolveProperty::__anonb49ec16d0102(FStringView Token)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [&PropertyNames]
200 Вызывает PropertyNames.Emplace(Token)
```

<a id="sym-1470251"></a>

## UE::MovieScene::BuildVolatileProperty

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 209 · function

```
FVolatileProperty UE::MovieScene::BuildVolatileProperty(const UObject * Object,FStringView PropertyPath,const FPropertyResolutionState & ResolutionState)
```

AST с фрагментами · строки 209–336

```
211 Объявляет — FVolatileProperty VolatileProperty;
212 Записывает в VolatileProperty.RootContainer значение Object
213 Записывает в VolatileProperty.PropertyPath значение PropertyPath
214 Записывает в VolatileProperty.LeafProperty значение ResolutionState.PropertySteps.Last().Property
216 Объявляет — void* BaseContainer = (void*)VolatileProperty.RootContainer;
218 Цикл — for (int32 StepIndex = 0; StepIndex < ResolutionState.PropertySteps.Num(); ++StepIndex)
220   Объявляет — const FPropertyResolutionStep& ResolutionStep(ResolutionState.PropertySteps[StepIndex]);
247   Объявляет — const bool bIsLastStep = (StepIndex == ResolutionState.PropertySteps.Num() - 1);
249   Объявляет — bool bIsInstancedStruct = false;
250   Если (FStructProperty* StructProp = CastField<FStructProperty>(ResolutionStep.Property))
252     Если (StructProp->Struct == FInstancedStruct::StaticStruct())
254       Записывает в bIsInstancedStruct значение true
257   Иначе
257     Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(ResolutionStep.Property))
259       Если (FStructProperty* InnerStructProp = CastField<FStructProperty>(ArrayProp->Inner))
261         Если (InnerStructProp->Struct == FInstancedStruct::StaticStruct())
263           Записывает в bIsInstancedStruct значение true
270   Если (bIsLastStep)
272     Объявляет — FVolatilePropertyStep LeafContainerStep;
273     Вызывает LeafContainerStep.SetContainerOffset((uintptr_t)ResolutionStep.ContainerAddress - (uintptr_t)BaseContainer)
274     Вызывает VolatileProperty.PropertySteps.Add(LeafContainerStep)
277     Записывает в VolatileProperty.LeafContainerStepIndex значение VolatileProperty.PropertySteps.Num() - 1
278     Записывает в BaseContainer значение ResolutionStep.ContainerAddress
284   Если (bIsLastStep || bIsInstancedStruct || ResolutionStep.ArrayIndex != INDEX_NONE)
286     Объявляет — void* ValuePtr = ResolutionStep.Property->ContainerPtrToValuePtr<void>(ResolutionStep.ContainerAddress);
287     Объявляет — const uint32 ValueOffset = ((uintptr_t)ValuePtr - (uintptr_t)BaseContainer);
288     Если (ValueOffset > 0)
290       Объявляет — FVolatilePropertyStep ValueJumpStep;
291       Вызывает ValueJumpStep.SetContainerOffset(ValueOffset)
292       Вызывает VolatileProperty.PropertySteps.Add(ValueJumpStep)
297   Если (ResolutionStep.ArrayIndex != INDEX_NONE)
300     Объявляет — FVolatilePropertyStep ArrayJumpStep;
301     Вызывает ArrayJumpStep.SetCheckArrayIndex(ResolutionStep.ArrayIndex)
302     Вызывает VolatileProperty.PropertySteps.Add(ArrayJumpStep)
305     Объявляет — FArrayProperty* ArrayProp = CastFieldChecked<FArrayProperty>(ResolutionStep.Property);
306     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(ResolutionStep.ContainerAddress));
307     Объявляет — void* ArrayDataPtr = ArrayHelper.GetRawPtr(0);
308     Объявляет — void* RawElementPtr = ArrayHelper.GetRawPtr(ResolutionStep.ArrayIndex);
309     Объявляет — FVolatilePropertyStep ElementJumpStep;
310     Вызывает ElementJumpStep.SetContainerOffset((uintptr_t)RawElementPtr - (uintptr_t)ArrayDataPtr)
311     Вызывает VolatileProperty.PropertySteps.Add(ElementJumpStep)
314     Записывает в BaseContainer значение RawElementPtr
320   Если (bIsInstancedStruct && !bIsLastStep)
322     Объявляет — const FPropertyResolutionStep& NextStep = ResolutionState.PropertySteps[StepIndex + 1];
324     Объявляет — FVolatilePropertyStep InstancedStructStep;
325     Вызывает InstancedStructStep.SetCheckStruct(CastChecked<UScriptStruct>(NextStep.Property->GetOwnerStruct()))
326     Вызывает VolatileProperty.PropertySteps.Add(InstancedStructStep)
329     Записывает в BaseContainer значение NextStep.ContainerAddress
333 Вызывает ensure(VolatileProperty.LeafContainerStepIndex >= 0)
335 Возвращает VolatileProperty
```

<a id="sym-1470252"></a>

## UE::MovieScene::FVolatilePropertyStep::ResolveAddress

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 338 · function

```
void * UE::MovieScene::FVolatilePropertyStep::ResolveAddress(void * ContainerAddress,bool & bNeedsRecaching) const
```

AST · строки 338–379

```
340 Выбор ветви — switch (Data.GetIndex())
342   Ветка 0
345     Объявляет — const uint32 ContainerOffset = Data.Get<uint32>();
346     Возвращает ((uint8*)ContainerAddress + ContainerOffset)
348   Ветка 1
352     Объявляет — const int32 CheckArrayIndex = Data.Get<int32>();
353     Объявляет — FScriptArray* ScriptArray = (FScriptArray*)ContainerAddress;
354     Если (ScriptArray->IsValidIndex(CheckArrayIndex))
356       Возвращает ScriptArray->GetData()
358     Возвращает nullptr
360   Ветка 2
364     Объявляет — FInstancedStruct* InstancedStruct = (FInstancedStruct*)ContainerAddress;
365     Объявляет — const UScriptStruct* InstancedStructType = InstancedStruct->GetScriptStruct();
366     Объявляет — const UScriptStruct* CheckStructType = Data.Get<TWeakObjectPtr<UScriptStruct>>().Get();
367     Если (ensure(CheckStructType) && CheckStructType == InstancedStructType)
369       Возвращает InstancedStruct->GetMutableMemory()
371     Записывает в bNeedsRecaching значение true
372     Возвращает nullptr
374   Ветка default
376     Возвращает nullptr
```

<a id="sym-1470253"></a>

## UE::MovieScene::FVolatileProperty::ResolvePropertySteps

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 381 · function

```
void * UE::MovieScene::FVolatileProperty::ResolvePropertySteps(bool bStopAtLeafStep) const
```

AST · строки 381–413

```
383 Объявляет — bool bNeedsRecaching = false;
384 Объявляет — void* Address = ResolvePropertyStepsImpl(bStopAtLeafStep, bNeedsRecaching);
385 Если (bNeedsRecaching && RootContainer && !PropertyPath.IsEmpty())
387   Объявляет — FPropertyResolutionState ResolutionState;
388   Вызывает ResolveProperty(*RootContainer, PropertyPath, ResolutionState)
389   Объявляет — FVolatileProperty* MutableThis = const_cast<FVolatileProperty*>(this);
390   Если (ResolutionState.bIsValid)
395     Объявляет — FVolatileProperty NewVolatileProperty = BuildVolatileProperty(RootContainer, PropertyPath, ResolutionState);
396     Вызывает ensure(NewVolatileProperty.RootContainer == RootContainer)
397     Вызывает ensure(NewVolatileProperty.PropertyPath == PropertyPath)
398     Записывает в *MutableThis значение MoveTemp(NewVolatileProperty)
401     Записывает в bNeedsRecaching значение false
402     Записывает в Address значение ResolvePropertyStepsImpl(bStopAtLeafStep, bNeedsRecaching)
403     Вызывает ensure(!bNeedsRecaching)
405   Иначе
409     Вызывает MutableThis->PropertyPath.Reset()
412 Возвращает Address
```

<a id="sym-1470254"></a>

## UE::MovieScene::FVolatileProperty::ResolvePropertyStepsImpl

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 415 · function

```
void * UE::MovieScene::FVolatileProperty::ResolvePropertyStepsImpl(bool bStopAtLeafStep,bool & bNeedsRecaching) const
```

AST · строки 415–433

```
417 Если (RootContainer)
419   Объявляет — void* CurAddress = (void*)RootContainer;
420   Объявляет — const int32 NumSteps = (bStopAtLeafStep ? LeafContainerStepIndex + 1 : PropertySteps.Num());
421   Цикл — for (int32 Index = 0; Index < NumSteps; ++Index)
423     Объявляет — const FVolatilePropertyStep& PropertyStep = PropertySteps[Index];
424     Записывает в CurAddress значение PropertyStep.ResolveAddress(CurAddress, bNeedsRecaching)
425     Если (CurAddress == nullptr || bNeedsRecaching)
427       Выходит из ближайшего цикла или switch — break;
430   Возвращает CurAddress
432 Возвращает nullptr
```

<a id="sym-1470255"></a>

## FTrackInstancePropertyBindings::StaticPropertyAndValue

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 437 · function

```
TOptional<TPair<const FProperty *,UE::MovieScene::FSourcePropertyValue>> FTrackInstancePropertyBindings::StaticPropertyAndValue(const UObject * Object,FStringView InPropertyPath)
```

AST · строки 437–473

```
439 Объявляет — using namespace UE::MovieScene;
441 Вызывает checkf(Object, TEXT("No object specified"))
443 Объявляет — FPropertyResolutionState ResolutionState;
444 Вызывает UE::MovieScene::ResolveProperty(*Object, InPropertyPath, ResolutionState)
446 Если (ResolutionState.bIsValid)
448   Если (const FPropertyResolutionStep* LastStep = ResolutionState.GetLastStep())
450     Объявляет — const FProperty* Property = LastStep->Property;
451     Если (ensure(Property && LastStep->ContainerAddress && LastStep->ArrayIndex == INDEX_NONE))
453       Объявляет — const void* PropertyAddress = Property->ContainerPtrToValuePtr<void>(LastStep->ContainerAddress);
457       Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property))
459         Возвращает MakeTuple(Property, FSourcePropertyValue::FromValue(BoolProperty->GetPropertyValue(PropertyAddress)))
462       Иначе
462         Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
464           Возвращает MakeTuple(Property, FSourcePropertyValue::FromValue(ObjectProperty->GetObjectPropertyValue(PropertyAddress)))
467       Возвращает MakeTuple(Property, FSourcePropertyValue::FromAddress(PropertyAddress, *Property))
472 Возвращает TOptional<TPair<const FProperty*, UE::MovieScene::FSourcePropertyValue>>()
```

<a id="sym-1470256"></a>

## FTrackInstancePropertyBindings::StaticValue

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 475 · function

```
TOptional<UE::MovieScene::FSourcePropertyValue> FTrackInstancePropertyBindings::StaticValue(const UObject * Object,FStringView InPropertyPath)
```

AST · строки 475–483

```
477 Объявляет — TOptional<TPair<const FProperty*, UE::MovieScene::FSourcePropertyValue>> Result = StaticPropertyAndValue(Object, InPropertyPath);
478 Если (Result.IsSet())
480   Возвращает MoveTemp(Result->Value)
482 Возвращает TOptional<UE::MovieScene::FSourcePropertyValue>()
```

<a id="sym-1470257"></a>

## FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::GetValidProperty

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 485 · function

```
FProperty * FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::GetValidProperty() const
```

Границы Ctags · строки 485–499

```
487 Если (const FCachedProperty* CachedProperty = ResolvedProperty.TryGet<FCachedProperty>())
489   Возвращает CachedProperty->GetValidProperty()
491 Иначе
491   Если (const FVolatileProperty* VolatileProperty = ResolvedProperty.TryGet<FVolatileProperty>())
493     Возвращает VolatileProperty->GetValidProperty()
495   Иначе
497     Возвращает nullptr
```

<a id="sym-1470258"></a>

## FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::GetContainerAddress

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 501 · function

```
void * FTrackInstancePropertyBindings::FResolvedPropertyAndFunction::GetContainerAddress() const
```

Границы Ctags · строки 501–515

```
503 Если (const FCachedProperty* CachedProperty = ResolvedProperty.TryGet<FCachedProperty>())
505   Возвращает CachedProperty->ContainerAddress
507 Иначе
507   Если (const FVolatileProperty* VolatileProperty = ResolvedProperty.TryGet<FVolatileProperty>())
509     Возвращает VolatileProperty->GetLeafContainerAddress()
511   Иначе
513     Возвращает nullptr
```

<a id="sym-1470259"></a>

## FTrackInstancePropertyBindings::FTrackInstancePropertyBindings

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 517 · function

```
FTrackInstancePropertyBindings::FTrackInstancePropertyBindings(FName InPropertyName,const FString & InPropertyPath)
```

AST · строки 517–521

```
518 Инициализирует — : PropertyPath(InPropertyPath) , PropertyName(InPropertyName)
520 Пустое тело функции.
```

<a id="sym-1470260"></a>

## FTrackInstancePropertyBindings::FindProperty

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 523 · function

```
FProperty * FTrackInstancePropertyBindings::FindProperty(const UObject * Object,FStringView InPropertyPath)
```

AST · строки 523–536

```
525 Объявляет — using namespace UE::MovieScene;
526 Объявляет — FPropertyResolutionState ResolutionState;
527 Вызывает UE::MovieScene::ResolveProperty(*Object, InPropertyPath, ResolutionState)
528 Если (ResolutionState.bIsValid)
530   Если (const FPropertyResolutionStep* LastStep = ResolutionState.GetLastStep())
532     Возвращает LastStep->Property
535 Возвращает nullptr
```

<a id="sym-1470261"></a>

## FTrackInstancePropertyBindings::FindPropertyAndFunction

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 538 · function

```
FTrackInstancePropertyBindings::FResolvedPropertyAndFunction FTrackInstancePropertyBindings::FindPropertyAndFunction(const UObject * Object,FStringView InPropertyPath)
```

AST с фрагментами · строки 538–567

```
540 Объявляет — using namespace UE::MovieScene;
541 Объявляет — FPropertyResolutionState ResolutionState;
542 Вызывает UE::MovieScene::ResolveProperty(*Object, InPropertyPath, ResolutionState)
544 Если (!ResolutionState.bIsValid || ResolutionState.PropertySteps.IsEmpty())
546   Возвращает FResolvedPropertyAndFunction()
549 Объявляет — FResolvedPropertyAndFunction PropAndFunction;
550 Если (!ResolutionState.bIsVolatile)
554   Объявляет — const FPropertyResolutionStep& LastStep(ResolutionState.PropertySteps.Last());
555   Объявляет — FCachedProperty CachedProperty{ LastStep.Property, LastStep.ContainerAddress, LastStep.ArrayIndex };
556   Записывает в PropAndFunction.ResolvedProperty значение TVariant<FCachedProperty, FVolatileProperty>(TInPlaceType<FCachedProperty>(), CachedProperty)
558 Иначе
563   Объявляет — FVolatileProperty VolatileProperty = BuildVolatileProperty(Object, InPropertyPath, ResolutionState);
564   Записывает в PropAndFunction.ResolvedProperty значение TVariant<FCachedProperty, FVolatileProperty>(TInPlaceType<FVolatileProperty>(), VolatileProperty)
566 Возвращает PropAndFunction
```

<a id="sym-1470262"></a>

## FTrackInstancePropertyBindings::FindOrAdd

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 569 · function

```
const FTrackInstancePropertyBindings::FResolvedPropertyAndFunction & FTrackInstancePropertyBindings::FindOrAdd(const UObject & InObject)
```

Границы Ctags · строки 569–583

```
571 Объявляет — FObjectKey ObjectKey(&InObject);
573 Объявляет — const FResolvedPropertyAndFunction* PropAndFunction = RuntimeObjectToFunctionMap.Find(ObjectKey);
574 Если (PropAndFunction && ( PropAndFunction->SetterFunction.IsValid() || PropAndFunction->GetValidProperty()))
578   Возвращает *PropAndFunction
581 Вызывает CacheBinding(InObject)
582 Возвращает RuntimeObjectToFunctionMap.FindChecked(ObjectKey)
```

<a id="sym-1470263"></a>

## FTrackInstancePropertyBindings::CallFunctionForEnum

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 585 · function

```
void FTrackInstancePropertyBindings::CallFunctionForEnum(UObject & InRuntimeObject,int64 PropertyValue)
```

AST · строки 585–611

```
587 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(InRuntimeObject);
589 Объявляет — FProperty* Property = PropAndFunction.GetValidProperty();
590 Если (Property && Property->HasSetter())
592   Вызывает Property->CallSetter(&InRuntimeObject, &PropertyValue)
594 Иначе
594   Если (UFunction* SetterFunction = PropAndFunction.SetterFunction.Get())
596     Вызывает InvokeSetterFunction(&InRuntimeObject, SetterFunction, PropertyValue)
598   Иначе
598     Если (Property)
600       Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
602         Объявляет — FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
603         Объявляет — void* ValueAddr = EnumProperty->ContainerPtrToValuePtr<void>(PropAndFunction.GetContainerAddress());
604         Вызывает UnderlyingProperty->SetIntPropertyValue(ValueAddr, PropertyValue)
606       Иначе
608         Вызывает UE_LOGF(LogMovieScene, Error, "Mismatch in property evaluation. %ls is not of type: %ls", *Property->GetName(), *FEnumProperty::StaticClass()->GetName())
```

<a id="sym-1470264"></a>

## FTrackInstancePropertyBindings::CacheBinding

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 613 · function

```
void FTrackInstancePropertyBindings::CacheBinding(const UObject & Object)
```

AST · строки 613–638

```
615 Объявляет — FResolvedPropertyAndFunction PropAndFunction = FindPropertyAndFunction(&Object, PropertyPath);
617 Объявляет — FString PropertyVarName = PropertyName.ToString();
621 Объявляет — FProperty* Property = PropAndFunction.GetValidProperty();
622 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
624   Вызывает PropertyVarName.RemoveFromStart("b", ESearchCase::CaseSensitive)
627 Объявляет — static const FString Set("Set");
628 Объявляет — const FString FunctionString = Set + PropertyVarName;
630 Объявляет — UFunction* SetterFunction = Object.FindFunction(FName(*FunctionString));
631 Если (SetterFunction && SetterFunction->NumParms >= 1)
633   Записывает в PropAndFunction.SetterFunction значение SetterFunction
637 Вызывает RuntimeObjectToFunctionMap.Add(FObjectKey(&Object), PropAndFunction)
```

<a id="sym-1470265"></a>

## FTrackInstancePropertyBindings::GetProperty

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 640 · function

```
FProperty * FTrackInstancePropertyBindings::GetProperty(const UObject & Object)
```

AST · строки 640–644

```
642 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(Object);
643 Возвращает PropAndFunction.GetValidProperty()
```

<a id="sym-1470266"></a>

## FTrackInstancePropertyBindings::HasValidBinding

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 646 · function

```
bool FTrackInstancePropertyBindings::HasValidBinding(const UObject & Object)
```

AST · строки 646–650

```
648 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(Object);
649 Возвращает PropAndFunction.GetValidProperty() != nullptr
```

<a id="sym-1470267"></a>

## FTrackInstancePropertyBindings::GetPropertyStruct

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 652 · function

```
const UStruct * FTrackInstancePropertyBindings::GetPropertyStruct(const UObject & Object)
```

AST · строки 652–666

```
654 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(Object);
656 Если (FProperty* Property = PropAndFunction.GetValidProperty())
658   Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
660     Возвращает StructProperty->Struct
662   Возвращает nullptr
665 Возвращает nullptr
```

<a id="sym-1470268"></a>

## FTrackInstancePropertyBindings::GetCurrentValueForEnum

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 668 · function

```
int64 FTrackInstancePropertyBindings::GetCurrentValueForEnum(const UObject & Object)
```

AST · строки 668–690

```
670 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(Object);
672 Объявляет — FProperty* Property = PropAndFunction.GetValidProperty();
674 Если (Property)
676   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
678     Объявляет — FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
679     Объявляет — void* ValueAddr = EnumProperty->ContainerPtrToValuePtr<void>(PropAndFunction.GetContainerAddress());
680     Объявляет — int64 Result = UnderlyingProperty->GetSignedIntPropertyValue(ValueAddr);
681     Возвращает Result
683   Иначе
685     Вызывает UE_LOGF(LogMovieScene, Error, "Mismatch in property evaluation. %ls is not of type: %ls", *Property->GetName(), *FEnumProperty::StaticClass()->GetName())
689 Возвращает 0
```

<a id="sym-1470269"></a>

## FTrackInstancePropertyBindings::CallFunction

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 694 · function

```
void FTrackInstancePropertyBindings::CallFunction(UObject & InRuntimeObject,TCallTraits<bool>::ParamType PropertyValue)
```

Границы Ctags · строки 694–720

```
696 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(InRuntimeObject);
698 Объявляет — FProperty* Property = PropAndFunction.GetValidProperty();
700 Если (Property && Property->HasSetter())
702   Вызывает Property->CallSetter(&InRuntimeObject, &PropertyValue)
704 Иначе
704   Если (UFunction* SetterFunction = PropAndFunction.SetterFunction.Get())
706     Вызывает InvokeSetterFunction(&InRuntimeObject, SetterFunction, PropertyValue)
708   Иначе
708     Если (Property)
710       Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
712         Объявляет — uint8* ValuePtr = BoolProperty->ContainerPtrToValuePtr<uint8>(PropAndFunction.GetContainerAddress());
713         Вызывает BoolProperty->SetPropertyValue(ValuePtr, PropertyValue)
715       Иначе
717         Вызывает UE_LOGF(LogMovieScene, Error, "Mismatch in property evaluation. %ls is not of type: %ls", *Property->GetName(), *FBoolProperty::StaticClass()->GetName())
```

<a id="sym-1470270"></a>

## FTrackInstancePropertyBindings::TryGetPropertyValue

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 722 · function

```
bool FTrackInstancePropertyBindings::TryGetPropertyValue(const FResolvedPropertyAndFunction & PropAndFunction,bool & OutValue)
```

Границы Ctags · строки 722–739

```
724 Если (FProperty* Property = PropAndFunction.GetValidProperty())
726   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
728     Объявляет — const uint8* ValuePtr = BoolProperty->ContainerPtrToValuePtr<uint8>(PropAndFunction.GetContainerAddress());
729     Записывает в OutValue значение BoolProperty->GetPropertyValue(ValuePtr)
730     Возвращает true
732   Иначе
734     Вызывает UE_LOGF(LogMovieScene, Error, "Mismatch in property evaluation. %ls is not of type: %ls", *Property->GetName(), *FBoolProperty::StaticClass()->GetName())
738 Возвращает false
```

<a id="sym-1470271"></a>

## FTrackInstancePropertyBindings::SetCurrentValue

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 741 · function

```
void FTrackInstancePropertyBindings::SetCurrentValue(UObject & Object,TCallTraits<bool>::ParamType InValue)
```

Границы Ctags · строки 741–753

```
743 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(Object);
745 Если (FProperty* Property = PropAndFunction.GetValidProperty())
747   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
749     Объявляет — uint8* ValuePtr = BoolProperty->ContainerPtrToValuePtr<uint8>(PropAndFunction.GetContainerAddress());
750     Вызывает BoolProperty->SetPropertyValue(ValuePtr, InValue)
```

<a id="sym-1470272"></a>

## FTrackInstancePropertyBindings::CallFunction

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 757 · function

```
void FTrackInstancePropertyBindings::CallFunction(UObject & InRuntimeObject,UObject * PropertyValue)
```

Границы Ctags · строки 757–783

```
759 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(InRuntimeObject);
761 Объявляет — FProperty* Property = PropAndFunction.GetValidProperty();
763 Если (Property && Property->HasSetter())
765   Вызывает Property->CallSetter(&InRuntimeObject, &PropertyValue)
767 Иначе
767   Если (UFunction* SetterFunction = PropAndFunction.SetterFunction.Get())
769     Вызывает InvokeSetterFunction(&InRuntimeObject, SetterFunction, PropertyValue)
771   Иначе
771     Если (Property)
773       Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
775         Объявляет — uint8* ValuePtr = ObjectProperty->ContainerPtrToValuePtr<uint8>(PropAndFunction.GetContainerAddress());
776         Вызывает ObjectProperty->SetObjectPropertyValue(ValuePtr, PropertyValue)
778       Иначе
780         Вызывает UE_LOGF(LogMovieScene, Error, "Mismatch in property evaluation. %ls is not of type: %ls", *Property->GetName(), *FObjectPropertyBase::StaticClass()->GetName())
```

<a id="sym-1470273"></a>

## FTrackInstancePropertyBindings::TryGetPropertyValue

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 785 · function

```
bool FTrackInstancePropertyBindings::TryGetPropertyValue(const FResolvedPropertyAndFunction & PropAndFunction,UObject * & OutValue)
```

Границы Ctags · строки 785–802

```
787 Если (FProperty* Property = PropAndFunction.GetValidProperty())
789   Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(PropAndFunction.GetValidProperty()))
791     Объявляет — const uint8* ValuePtr = ObjectProperty->ContainerPtrToValuePtr<uint8>(PropAndFunction.GetContainerAddress());
792     Записывает в OutValue значение ObjectProperty->GetObjectPropertyValue(ValuePtr)
793     Возвращает true
795   Иначе
797     Вызывает UE_LOGF(LogMovieScene, Error, "Mismatch in property evaluation. %ls is not of type: %ls", *Property->GetName(), *FObjectPropertyBase::StaticClass()->GetName())
801 Возвращает false
```

<a id="sym-1470274"></a>

## FTrackInstancePropertyBindings::SetCurrentValue

Source/Runtime/MovieScene/Private/TrackInstancePropertyBindings.cpp, строка 804 · function

```
void FTrackInstancePropertyBindings::SetCurrentValue(UObject & Object,UObject * InValue)
```

Границы Ctags · строки 804–816

```
806 Объявляет — const FResolvedPropertyAndFunction& PropAndFunction = FindOrAdd(Object);
808 Если (FProperty* Property = PropAndFunction.GetValidProperty())
810   Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
812     Объявляет — uint8* ValuePtr = ObjectProperty->ContainerPtrToValuePtr<uint8>(PropAndFunction.GetContainerAddress());
813     Вызывает ObjectProperty->SetObjectPropertyValue(ValuePtr, InValue)
```

<a id="sym-1470275"></a>

## UMovieSceneBindingLifetimeTrack::UMovieSceneBindingLifetimeTrack

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 20 · function

```
UMovieSceneBindingLifetimeTrack::UMovieSceneBindingLifetimeTrack(const FObjectInitializer & Obj)
```

AST · строки 20–28

```
21 Инициализирует — : Super(Obj)
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Записывает в TrackTint значение FColor(26, 117, 49, 150)
25   Записывает в bSupportsConditions значение false
```

<a id="sym-1470276"></a>

## UMovieSceneBindingLifetimeTrack::SupportsType

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 31 · function

```
bool UMovieSceneBindingLifetimeTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 31–34

```
33 Возвращает SectionClass == UMovieSceneBindingLifetimeSection::StaticClass()
```

<a id="sym-1470277"></a>

## UMovieSceneBindingLifetimeTrack::CreateNewSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 36 · function

```
UMovieSceneSection * UMovieSceneBindingLifetimeTrack::CreateNewSection()
```

AST · строки 36–39

```
38 Возвращает NewObject<UMovieSceneBindingLifetimeSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1470278"></a>

## UMovieSceneBindingLifetimeTrack::HasSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 42 · function

```
bool UMovieSceneBindingLifetimeTrack::HasSection(const UMovieSceneSection & Section) const
```

AST · строки 42–45

```
44 Возвращает Sections.ContainsByPredicate([&](const UMovieSceneSection* In) { return In == &Section; })
```

<a id="sym-1470279"></a>

## UMovieSceneBindingLifetimeTrack::HasSection::__anon93b781b40102

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 44 · function

```
UMovieSceneBindingLifetimeTrack::HasSection::__anon93b781b40102(const UMovieSceneSection* In)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [&]
44 Возвращает In == &Section
```

<a id="sym-1470280"></a>

## UMovieSceneBindingLifetimeTrack::AddSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 48 · function

```
void UMovieSceneBindingLifetimeTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Sections.Add(&Section)
```

<a id="sym-1470281"></a>

## UMovieSceneBindingLifetimeTrack::RemoveSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 54 · function

```
void UMovieSceneBindingLifetimeTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 54–57

```
56 Вызывает Sections.RemoveAll([&](const UMovieSceneSection* In) { return In == &Section; })
```

<a id="sym-1470282"></a>

## UMovieSceneBindingLifetimeTrack::RemoveSection::__anon93b781b40202

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 56 · function

```
UMovieSceneBindingLifetimeTrack::RemoveSection::__anon93b781b40202(const UMovieSceneSection* In)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [&]
56 Возвращает In == &Section
```

<a id="sym-1470283"></a>

## UMovieSceneBindingLifetimeTrack::RemoveSectionAt

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 59 · function

```
void UMovieSceneBindingLifetimeTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1470284"></a>

## UMovieSceneBindingLifetimeTrack::RemoveAllAnimationData

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 64 · function

```
void UMovieSceneBindingLifetimeTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Sections.Empty()
```

<a id="sym-1470285"></a>

## UMovieSceneBindingLifetimeTrack::IsEmpty

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 70 · function

```
bool UMovieSceneBindingLifetimeTrack::IsEmpty() const
```

AST · строки 70–73

```
72 Возвращает Sections.Num() == 0
```

<a id="sym-1470286"></a>

## UMovieSceneBindingLifetimeTrack::GetAllSections

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 76 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneBindingLifetimeTrack::GetAllSections() const
```

Границы Ctags · строки 76–79

```
78 Возвращает Sections
```

<a id="sym-1470287"></a>

## UMovieSceneBindingLifetimeTrack::GetDisplayName

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 83 · function

```
FText UMovieSceneBindingLifetimeTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Binding Lifetime". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает LOCTEXT("TrackName", "Binding Lifetime")
```

<a id="sym-1470288"></a>

## UMovieSceneBindingLifetimeTrack::ImportEntityImpl

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 90 · function

```
void UMovieSceneBindingLifetimeTrack::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 90–101

```
92 Объявляет — using namespace UE::MovieScene;
94 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
96 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponentTypes->GenericObjectBinding, Params.GetObjectBindingID()) .AddConditional(BuiltInComponentTypes->BindingLifetime, FMovieSceneBindingLifetimeComponentData{ EMovieSceneBindingLifetimeState::Inactive }, Params.GetObjectBindingID().IsValid()) )
```

<a id="sym-1470289"></a>

## UMovieSceneBindingLifetimeTrack::CalculateInverseLifetimeRange

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 103 · function

```
TArray<FFrameNumberRange> UMovieSceneBindingLifetimeTrack::CalculateInverseLifetimeRange(const TArray<FFrameNumberRange> & Ranges)
```

AST · строки 103–152

```
105 Объявляет — TArray<FFrameNumberRange> InverseLifetimeRange;
106 Вызывает InverseLifetimeRange.Add(FFrameNumberRange::All())
109 Объявляет — auto RemoveRangeFromSet = [&](FFrameNumberRange SectionRange) { for (int32 Index = 0; Index < InverseLifetimeRange.Num(); ++Index) { const FFrameNumberRange& Current = InverseLifetimeRange[Index]; if (Current.Overlaps(SectionRange)) { // Special case that difference doesn't handle well
				if (!SectionRange.HasLowerBound() && !SectionRange.HasUpperBound())
				{
					InverseLifetimeRange.Reset();
					return;
				}

				TArray<FFrameNumberRange> SplitRanges = FFrameNumberRange::Difference(Current, SectionRange);
				for (const FFrameNumberRange& NewRange : SplitRanges)
				{
					// Splitting infinite ranges keeps an infinite range, which we don't want to keep if (!NewRange.HasLowerBound() && !NewRange.HasUpperBound()) { continue; } InverseLifetimeRange.Add(NewRange); } InverseLifetimeRange.RemoveAtSwap(Index--); } } };
138 Объявляет — TArray<TRange<FFrameNumber>> SectionRanges;
139 Перебор — for (const FFrameNumberRange& Range : Ranges)
141   Если (Algo::AnyOf(SectionRanges, [&](const TRange<FFrameNumber> OtherRange) { return !OtherRange.IsDegenerate() && !Range.IsDegenerate() && OtherRange.Overlaps(Range); }))
144     Вызывает ensure(false)
145     Вызывает InverseLifetimeRange.Reset()
146     Возвращает InverseLifetimeRange
148   Вызывает SectionRanges.Add(Range)
149   Вызывает RemoveRangeFromSet(Range)
151 Возвращает InverseLifetimeRange
```

<a id="sym-1470290"></a>

## UMovieSceneBindingLifetimeTrack::CalculateInverseLifetimeRange::__anon93b781b40302

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 109 · function

```
UMovieSceneBindingLifetimeTrack::CalculateInverseLifetimeRange::__anon93b781b40302(FFrameNumberRange SectionRange)
```

Лямбда AST · строки 109–136

```
109 Захват лямбды — [&]
110 Цикл — for (int32 Index = 0; Index < InverseLifetimeRange.Num(); ++Index)
112   Объявляет — const FFrameNumberRange& Current = InverseLifetimeRange[Index];
113   Если (Current.Overlaps(SectionRange))
116     Если (!SectionRange.HasLowerBound() && !SectionRange.HasUpperBound())
118       Вызывает InverseLifetimeRange.Reset()
119       Завершает вызов без значения
122     Объявляет — TArray<FFrameNumberRange> SplitRanges = FFrameNumberRange::Difference(Current, SectionRange);
123     Перебор — for (const FFrameNumberRange& NewRange : SplitRanges)
126       Если (!NewRange.HasLowerBound() && !NewRange.HasUpperBound())
128         Переходит к следующей итерации — continue;
131       Вызывает InverseLifetimeRange.Add(NewRange)
133     Вызывает InverseLifetimeRange.RemoveAtSwap(Index--)
```

<a id="sym-1470291"></a>

## UMovieSceneBindingLifetimeTrack::CalculateInverseLifetimeRange::__anon93b781b40402

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 141 · function

```
UMovieSceneBindingLifetimeTrack::CalculateInverseLifetimeRange::__anon93b781b40402(const TRange<FFrameNumber> OtherRange)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [&]
141 Возвращает !OtherRange.IsDegenerate() && !Range.IsDegenerate() && OtherRange.Overlaps(Range)
```

<a id="sym-1470292"></a>

## UMovieSceneBindingLifetimeTrack::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 154 · function

```
bool UMovieSceneBindingLifetimeTrack::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 154–187

```
156 Объявляет — const FMovieSceneTrackEvaluationField& LocalEvaluationField = GetEvaluationField();
157 Объявляет — TArray<FFrameNumberRange> Ranges;
158 Вызывает Algo::Transform(LocalEvaluationField.Entries, Ranges, [](const FMovieSceneTrackEvaluationFieldEntry& Entry) { return Entry.Range; })
160 Объявляет — TArray<FFrameNumberRange> InverseLifetimeRange = CalculateInverseLifetimeRange(Ranges);
162 Перебор — for (const FFrameNumberRange& InverseRange : InverseLifetimeRange)
164   Вызывает OutFieldBuilder->AddPersistentEntity(InverseRange, this, 0, OutFieldBuilder->AddMetaData(InMetaData))
167 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : LocalEvaluationField.Entries)
169   Объявляет — UMovieSceneBindingLifetimeSection* BindingLifetimeSection = Cast<UMovieSceneBindingLifetimeSection>(Entry.Section);
170   Если (BindingLifetimeSection)
172     Объявляет — FFrameNumberRange SectionEffectiveRange = FFrameNumberRange::Intersection(EffectiveRange, Entry.Range);
173     Если (!SectionEffectiveRange.IsEmpty())
175       Объявляет — FMovieSceneEvaluationFieldEntityMetaData SectionMetaData = InMetaData;
176       Записывает в SectionMetaData.Flags значение Entry.Flags
177       Если (Entry.Section)
179         Записывает в SectionMetaData.Condition значение MovieSceneHelpers::GetSequenceCondition(this, Entry.Section, true)
181       Вызывает BindingLifetimeSection->ExternalPopulateEvaluationField(SectionEffectiveRange, SectionMetaData, OutFieldBuilder)
186 Возвращает true
```

<a id="sym-1470293"></a>

## UMovieSceneBindingLifetimeTrack::PopulateEvaluationFieldImpl::__anon93b781b40502

Source/Runtime/MovieScene/Private/Tracks/MovieSceneBindingLifetimeTrack.cpp, строка 158 · function

```
UMovieSceneBindingLifetimeTrack::PopulateEvaluationFieldImpl::__anon93b781b40502(const FMovieSceneTrackEvaluationFieldEntry& Entry)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — []
158 Возвращает Entry.Range
```

<a id="sym-1470294"></a>

## UMovieSceneSpawnTrack::UMovieSceneSpawnTrack

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 22 · function

```
UMovieSceneSpawnTrack::UMovieSceneSpawnTrack(const FObjectInitializer & Obj)
```

AST · строки 22–30

```
23 Инициализирует — : Super(Obj)
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Записывает в TrackTint значение FColor(43, 43, 155, 65)
27   Записывает в bSupportsConditions значение false
```

<a id="sym-1470295"></a>

## UMovieSceneSpawnTrack::PostLoad

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 32 · function

```
void UMovieSceneSpawnTrack::PostLoad()
```

AST · строки 32–53

```
34 Объявляет — TArray<uint8> Bytes;
36 Цикл — for (int32 Index = 0; Index < Sections.Num(); ++Index)
38   Объявляет — UMovieSceneBoolSection* BoolSection = ExactCast<UMovieSceneBoolSection>(Sections[Index]);
39   Если (BoolSection)
41     Вызывает BoolSection->ConditionalPostLoad()
42     Вызывает Bytes.Reset()
44     Вызывает FObjectWriter(BoolSection, Bytes)
45     Объявляет — UMovieSceneSpawnSection* NewSection = NewObject<UMovieSceneSpawnSection>(this, NAME_None, RF_Transactional);
46     Вызывает FObjectReader(NewSection, Bytes)
48     Записывает в Sections[Index] значение NewSection
52 Вызывает Super::PostLoad()
```

<a id="sym-1470296"></a>

## UMovieSceneSpawnTrack::PopulateSpawnedRangeMask

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 58 · function

```
void UMovieSceneSpawnTrack::PopulateSpawnedRangeMask(const TRange<FFrameNumber> & InOverlap,TArray<TRange<FFrameNumber>,TInlineAllocator<1>> & OutRanges) const
```

AST · строки 58–131

```
60 Если (Sections.Num() > 1)
63   Вызывает OutRanges.Add(InOverlap)
64   Завершает вызов без значения
66 Иначе
66   Если (Sections.Num() == 0 || !Sections[0]->IsActive())
69     Завершает вызов без значения
72 Объявляет — const UMovieSceneSpawnSection* SpawnSection = Cast<const UMovieSceneSpawnSection>(Sections[0]);
73 Объявляет — const FMovieSceneBoolChannel& BoolCurve = SpawnSection->GetChannel();
74 Объявляет — const TRange<FFrameNumber> SectionRange = SpawnSection->GetTrueRange();
75 Объявляет — const TRange<FFrameNumber> MaskedRange = TRange<FFrameNumber>::Intersection(InOverlap, SectionRange);
76 Если (MaskedRange.IsEmpty())
78   Завершает вызов без значения
82 Объявляет — TArrayView<const FFrameNumber> Times = BoolCurve.GetTimes();
83 Объявляет — TArrayView<const bool> Values = BoolCurve.GetValues();
85 Если (Times.Num() == 0)
87   Если (BoolCurve.GetDefault().Get(false))
89     Вызывает OutRanges.Add(MaskedRange)
92 Иначе
95   Объявляет — TRangeBound<FFrameNumber> StartBound = MaskedRange.GetLowerBound();
98   Объявляет — int32 Index = FMath::Min(StartBound.IsOpen() ? 0 : Algo::UpperBound(Times, UE::MovieScene::DiscreteInclusiveLower(StartBound)), Times.Num()-1);
100   Объявляет — bool bIsSpawned = Values[StartBound.IsOpen() ? 0 : FMath::Max(0, Algo::UpperBound(Times, UE::MovieScene::DiscreteInclusiveLower(StartBound))-1)];
101   Цикл — for ( ; Index < Times.Num(); ++Index)
103     Если (!MaskedRange.Contains(Times[Index]))
105       Выходит из ближайшего цикла или switch — break;
108     Если (bIsSpawned != Values[Index])
110       Если (bIsSpawned)
112         Объявляет — TRange<FFrameNumber> LastRange(StartBound, TRangeBound<FFrameNumber>::Exclusive(Times[Index]));
113         Вызывает OutRanges.Add(LastRange)
116       Записывает в bIsSpawned значение Values[Index]
118       Если (bIsSpawned)
120         Записывает в StartBound значение TRangeBound<FFrameNumber>::Inclusive(Times[Index])
125   Объявляет — TRange<FFrameNumber> TailRange(StartBound, MaskedRange.GetUpperBound());
126   Если (!TailRange.IsEmpty() && bIsSpawned)
128     Вызывает OutRanges.Add(TailRange)
```

<a id="sym-1470297"></a>

## UMovieSceneSpawnTrack::SupportsType

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 133 · function

```
bool UMovieSceneSpawnTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 133–136

```
135 Возвращает SectionClass == UMovieSceneSpawnSection::StaticClass()
```

<a id="sym-1470298"></a>

## UMovieSceneSpawnTrack::CreateNewSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 138 · function

```
UMovieSceneSection * UMovieSceneSpawnTrack::CreateNewSection()
```

AST · строки 138–141

```
140 Возвращает NewObject<UMovieSceneSpawnSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1470299"></a>

## UMovieSceneSpawnTrack::HasSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 144 · function

```
bool UMovieSceneSpawnTrack::HasSection(const UMovieSceneSection & Section) const
```

AST · строки 144–147

```
146 Возвращает Sections.ContainsByPredicate([&](const UMovieSceneSection* In){ return In == &Section; })
```

<a id="sym-1470300"></a>

## UMovieSceneSpawnTrack::HasSection::__anond5bd90d30102

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 146 · function

```
UMovieSceneSpawnTrack::HasSection::__anond5bd90d30102(const UMovieSceneSection* In)
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [&]
146 Возвращает In == &Section
```

<a id="sym-1470301"></a>

## UMovieSceneSpawnTrack::AddSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 150 · function

```
void UMovieSceneSpawnTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает Sections.Add(&Section)
```

<a id="sym-1470302"></a>

## UMovieSceneSpawnTrack::RemoveSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 156 · function

```
void UMovieSceneSpawnTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 156–159

```
158 Вызывает Sections.RemoveAll([&](const UMovieSceneSection* In) { return In == &Section; })
```

<a id="sym-1470303"></a>

## UMovieSceneSpawnTrack::RemoveSection::__anond5bd90d30202

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 158 · function

```
UMovieSceneSpawnTrack::RemoveSection::__anond5bd90d30202(const UMovieSceneSection* In)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [&]
158 Возвращает In == &Section
```

<a id="sym-1470304"></a>

## UMovieSceneSpawnTrack::RemoveSectionAt

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 161 · function

```
void UMovieSceneSpawnTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1470305"></a>

## UMovieSceneSpawnTrack::RemoveAllAnimationData

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 166 · function

```
void UMovieSceneSpawnTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает Sections.Empty()
```

<a id="sym-1470306"></a>

## UMovieSceneSpawnTrack::IsEmpty

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 172 · function

```
bool UMovieSceneSpawnTrack::IsEmpty() const
```

AST · строки 172–175

```
174 Возвращает Sections.Num() == 0
```

<a id="sym-1470307"></a>

## UMovieSceneSpawnTrack::GetAllSections

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 178 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneSpawnTrack::GetAllSections() const
```

Границы Ctags · строки 178–181

```
180 Возвращает Sections
```

<a id="sym-1470308"></a>

## UMovieSceneSpawnTrack::GetCookOptimizationFlags

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 185 · function

```
ECookOptimizationFlags UMovieSceneSpawnTrack::GetCookOptimizationFlags() const
```

AST · строки 185–196

```
187 Объявляет — ECookOptimizationFlags CookOptimizationFlags = Super::GetCookOptimizationFlags();
190 Если (CookOptimizationFlags == ECookOptimizationFlags::RemoveTrack)
192   Возвращает ECookOptimizationFlags::RemoveObject
195 Возвращает CookOptimizationFlags
```

<a id="sym-1470309"></a>

## UMovieSceneSpawnTrack::GetDisplayName

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSpawnTrack.cpp, строка 202 · function

```
FText UMovieSceneSpawnTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Spawned". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает LOCTEXT("TrackName", "Spawned")
```

<a id="sym-1470310"></a>

## UMovieSceneSubTrack::UMovieSceneSubTrack

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 20 · function

```
UMovieSceneSubTrack::UMovieSceneSubTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–31

```
21 Инициализирует — : Super(ObjectInitializer)
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Записывает в TrackTint значение FColor(180, 0, 40, 65)
25   Записывает в RowHeight значение 50
28 Записывает в BuiltInTreePopulationMode значение ETreePopulationMode::Blended
30 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
```

<a id="sym-1470311"></a>

## UMovieSceneSubTrack::AddSequenceOnRow

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 33 · function

```
UMovieSceneSubSection * UMovieSceneSubTrack::AddSequenceOnRow(UMovieSceneSequence * Sequence,FFrameNumber StartTime,int32 Duration,int32 RowIndex)
```

AST · строки 33–79

```
35 Вызывает Modify()
37 Объявляет — UMovieSceneSubSection* NewSection = CastChecked<UMovieSceneSubSection>(CreateNewSection());
39 Вызывает NewSection->SetSequence(Sequence)
40 Вызывает NewSection->SetRange(TRange<FFrameNumber>(StartTime, StartTime + Duration))
44 Если (RowIndex == INDEX_NONE)
46   Записывает в RowIndex значение 0
47   Вызывает NewSection->SetRowIndex(RowIndex)
48   Цикл с условием — while (NewSection->OverlapsWithSections(Sections) != nullptr)
50     Операция — ++RowIndex
51     Вызывает NewSection->SetRowIndex(RowIndex)
55 Вызывает NewSection->SetRowIndex(RowIndex)
58 Если (NewSection->OverlapsWithSections(Sections))
60   Перебор — for (UMovieSceneSection* OtherSection : Sections)
62     Если (OtherSection != NewSection && OtherSection->GetRowIndex() >= RowIndex)
64       Вызывает OtherSection->SetRowIndex(OtherSection->GetRowIndex()+1)
69 Вызывает Sections.Add(NewSection)
71 Ветка препроцессора — #if WITH_EDITORONLY_DATA
72   Если (Sequence)
74     Записывает в NewSection->TimecodeSource значение Sequence->GetEarliestTimecodeSource()
78 Возвращает NewSection
```

<a id="sym-1470312"></a>

## UMovieSceneSubTrack::ContainsSequence

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 81 · function

```
bool UMovieSceneSubTrack::ContainsSequence(const UMovieSceneSequence & Sequence,bool Recursively,const UMovieSceneSection * SectionToSkip) const
```

AST · строки 81–133

```
83 Объявляет — UMovieSceneSequence* OuterSequence = GetTypedOuter<UMovieSceneSequence>();
84 Если (OuterSequence == &Sequence)
86   Возвращает true
89 Перебор — for (const auto& Section : Sections)
91   Объявляет — const auto SubSection = CastChecked<UMovieSceneSubSection>(Section);
93   Если (SubSection == SectionToSkip)
95     Переходит к следующей итерации — continue;
99   Объявляет — const UMovieSceneSequence* SubSequence = SubSection->GetSequence();
101   Если (SubSequence == nullptr)
103     Переходит к следующей итерации — continue;
106   Если (SubSequence == &Sequence)
108     Возвращает true
111   Если (!Recursively)
113     Переходит к следующей итерации — continue;
117   Объявляет — const UMovieScene* SubMovieScene = SubSequence->GetMovieScene();
119   Если (SubMovieScene == nullptr)
121     Переходит к следующей итерации — continue;
124   Объявляет — UMovieSceneSubTrack* SubSubTrack = SubMovieScene->FindTrack<UMovieSceneSubTrack>();
126   Если ((SubSubTrack != nullptr) && SubSubTrack->ContainsSequence(Sequence))
128     Возвращает true
132 Возвращает false
```

<a id="sym-1470313"></a>

## UMovieSceneSubTrack::FindAllSections

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 135 · function

```
TArray<UMovieSceneSection *,TInlineAllocator<4>> UMovieSceneSubTrack::FindAllSections(FFrameNumber Time) const
```

AST · строки 135–150

```
137 Объявляет — TArray<UMovieSceneSection*, TInlineAllocator<4>> OverlappingSections;
139 Перебор — for (UMovieSceneSection* Section : Sections)
141   Если (MovieSceneHelpers::IsSectionKeyable(Section) && Section->GetRange().Contains(Time))
143     Вызывает OverlappingSections.Add(Section)
147 Вызывает Algo::Sort(OverlappingSections, MovieSceneHelpers::SortOverlappingSections)
149 Возвращает OverlappingSections
```

<a id="sym-1470314"></a>

## UMovieSceneSubTrack::FindSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 154 · function

```
UMovieSceneSection * UMovieSceneSubTrack::FindSection(FFrameNumber Time) const
```

AST · строки 154–171

```
156 Объявляет — TArray<UMovieSceneSection*, TInlineAllocator<4>> OverlappingSections = FindAllSections(Time);
158 Если (OverlappingSections.Num())
160   Если (SectionToKey && OverlappingSections.Contains(SectionToKey))
162     Возвращает SectionToKey
164   Иначе
166     Возвращает OverlappingSections[0]
170 Возвращает nullptr
```

<a id="sym-1470315"></a>

## UMovieSceneSubTrack::FindOrExtendSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 173 · function

```
UMovieSceneSection * UMovieSceneSubTrack::FindOrExtendSection(FFrameNumber Time,float & OutWeight)
```

Возвращает результат FindSection с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FindSection(Time)
```

<a id="sym-1470316"></a>

## UMovieSceneSubTrack::FindOrAddSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 178 · function

```
UMovieSceneSection * UMovieSceneSubTrack::FindOrAddSection(FFrameNumber Time,bool & bSectionAdded)
```

AST · строки 178–199

```
180 Записывает в bSectionAdded значение false
182 Объявляет — UMovieSceneSection* FoundSection = FindSection(Time);
183 Если (FoundSection)
185   Возвращает FoundSection
189 Объявляет — UMovieSceneSection* NewSection = CreateNewSection();
190 Вызывает ensureAlwaysMsgf(NewSection->HasAnyFlags(RF_Transactional), TEXT("CreateNewSection must return an instance with RF_Transactional set! (pass RF_Transactional to NewObject)"))
191 Вызывает NewSection->SetFlags(RF_Transactional)
192 Вызывает NewSection->SetRange(TRange<FFrameNumber>::Inclusive(Time, Time))
194 Вызывает Sections.Add(NewSection)
196 Записывает в bSectionAdded значение true
198 Возвращает NewSection
```

<a id="sym-1470317"></a>

## UMovieSceneSubTrack::AddSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 206 · function

```
void UMovieSceneSubTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 206–212

```
208 Если (Section.IsA<UMovieSceneSubSection>())
210   Вызывает Sections.Add(&Section)
```

<a id="sym-1470318"></a>

## UMovieSceneSubTrack::SupportsType

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 215 · function

```
bool UMovieSceneSubTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 215–218

```
217 Возвращает SectionClass == UMovieSceneSubSection::StaticClass()
```

<a id="sym-1470319"></a>

## UMovieSceneSubTrack::CreateNewSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 220 · function

```
UMovieSceneSection * UMovieSceneSubTrack::CreateNewSection()
```

AST · строки 220–223

```
222 Возвращает NewObject<UMovieSceneSubSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1470320"></a>

## UMovieSceneSubTrack::GetAllSections

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 226 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneSubTrack::GetAllSections() const
```

Границы Ctags · строки 226–229

```
228 Возвращает Sections
```

<a id="sym-1470321"></a>

## UMovieSceneSubTrack::HasSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 232 · function

```
bool UMovieSceneSubTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает Sections.Contains(&Section)
```

<a id="sym-1470322"></a>

## UMovieSceneSubTrack::IsEmpty

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 238 · function

```
bool UMovieSceneSubTrack::IsEmpty() const
```

AST · строки 238–241

```
240 Возвращает Sections.Num() == 0
```

<a id="sym-1470323"></a>

## UMovieSceneSubTrack::RemoveAllAnimationData

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 244 · function

```
void UMovieSceneSubTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает Sections.Empty()
```

<a id="sym-1470324"></a>

## UMovieSceneSubTrack::RemoveSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 250 · function

```
void UMovieSceneSubTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает Sections.Remove(&Section)
```

<a id="sym-1470325"></a>

## UMovieSceneSubTrack::RemoveSectionAt

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 255 · function

```
void UMovieSceneSubTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1470326"></a>

## UMovieSceneSubTrack::SupportsMultipleRows

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 261 · function

```
bool UMovieSceneSubTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 261–264

```
263 Возвращает true
```

<a id="sym-1470327"></a>

## UMovieSceneSubTrack::GetDefaultDisplayName

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 267 · function

```
FText UMovieSceneSubTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Subsequences". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает LOCTEXT("TrackName", "Subsequences")
```

<a id="sym-1470328"></a>

## UMovieSceneSubTrack::SetSectionToKey

Source/Runtime/MovieScene/Private/Tracks/MovieSceneSubTrack.cpp, строка 272 · function

```
void UMovieSceneSubTrack::SetSectionToKey(UMovieSceneSection * Section)
```

Выполняет присваивание SectionToKey из Section. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–275

```
274 Записывает в SectionToKey значение Section
```

<a id="sym-1470329"></a>

## UMovieSceneTimeWarpTrack::UMovieSceneTimeWarpTrack

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 13 · function

```
UMovieSceneTimeWarpTrack::UMovieSceneTimeWarpTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–22

```
14 Инициализирует — : Super(ObjectInitializer)
16 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17   Записывает в bSupportsConditions значение false
20   Записывает в SortingOrder значение -10000
```

<a id="sym-1470330"></a>

## UMovieSceneTimeWarpTrack::SupportsType

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 24 · function

```
bool UMovieSceneTimeWarpTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 24–27

```
26 Возвращает SectionClass == UMovieSceneTimeWarpSection::StaticClass()
```

<a id="sym-1470331"></a>

## UMovieSceneTimeWarpTrack::CreateNewSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 29 · function

```
UMovieSceneSection * UMovieSceneTimeWarpTrack::CreateNewSection()
```

AST · строки 29–32

```
31 Возвращает NewObject<UMovieSceneTimeWarpSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-1470332"></a>

## UMovieSceneTimeWarpTrack::OnAddedToMovieSceneImpl

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 34 · function

```
void UMovieSceneTimeWarpTrack::OnAddedToMovieSceneImpl(UMovieScene * InMovieScene)
```

AST · строки 34–38

```
36 Объявляет — UMovieSceneTimeWarpDecoration* TimeWarp = InMovieScene->GetOrCreateDecoration<UMovieSceneTimeWarpDecoration>();
37 Вызывает TimeWarp->AddTimeWarpSource(this)
```

<a id="sym-1470333"></a>

## UMovieSceneTimeWarpTrack::OnRemovedFromMovieSceneImpl

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 40 · function

```
void UMovieSceneTimeWarpTrack::OnRemovedFromMovieSceneImpl()
```

AST · строки 40–55

```
42 Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
43 Если (MovieScene)
45   Если (UMovieSceneTimeWarpDecoration* TimeWarp = MovieScene->FindDecoration<UMovieSceneTimeWarpDecoration>())
47     Вызывает TimeWarp->RemoveTimeWarpSource(this)
49     Если (!TimeWarp->HasAnySources())
51       Вызывает MovieScene->RemoveDecoration<UMovieSceneTimeWarpDecoration>()
```

<a id="sym-1470334"></a>

## UMovieSceneTimeWarpTrack::GenerateTimeWarpTransform

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 57 · function

```
FMovieSceneNestedSequenceTransform UMovieSceneTimeWarpTrack::GenerateTimeWarpTransform()
```

Возвращает результат GenerateTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает GenerateTransform()
```

<a id="sym-1470335"></a>

## UMovieSceneTimeWarpTrack::IsTimeWarpActive

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 62 · function

```
bool UMovieSceneTimeWarpTrack::IsTimeWarpActive() const
```

AST · строки 62–65

```
64 Возвращает bIsActiveTimeWarp && !IsEvalDisabled()
```

<a id="sym-1470336"></a>

## UMovieSceneTimeWarpTrack::SetIsTimeWarpActive

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 67 · function

```
void UMovieSceneTimeWarpTrack::SetIsTimeWarpActive(bool bInActive)
```

Выполняет присваивание bIsActiveTimeWarp из bInActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в bIsActiveTimeWarp значение bInActive
```

<a id="sym-1470337"></a>

## UMovieSceneTimeWarpTrack::GetTimeWarpSortOrder

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 72 · function

```
int32 UMovieSceneTimeWarpTrack::GetTimeWarpSortOrder() const
```

AST · строки 72–79

```
74 Ветка препроцессора — #if WITH_EDITORONLY_DATA
75   Возвращает GetSortingOrder()
76   Ветка препроцессора — #else
77     Возвращает 0
```

<a id="sym-1470338"></a>

## UMovieSceneTimeWarpTrack::GenerateTransform

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 81 · function

```
FMovieSceneNestedSequenceTransform UMovieSceneTimeWarpTrack::GenerateTransform() const
```

AST · строки 81–98

```
83 Если (IsEvalDisabled())
85   Возвращает FMovieSceneNestedSequenceTransform()
88 Перебор — for (UMovieSceneSection* Section : GetAllSections())
90   Объявляет — UMovieSceneTimeWarpSection* TimeWarpSection = Cast<UMovieSceneTimeWarpSection>(Section);
91   Если (TimeWarpSection && TimeWarpSection->IsActive() && !this->IsRowEvalDisabled(TimeWarpSection->GetRowIndex()))
93     Возвращает TimeWarpSection->GenerateTransform()
97 Возвращает FMovieSceneNestedSequenceTransform()
```

<a id="sym-1470339"></a>

## UMovieSceneTimeWarpTrack::RemoveAllAnimationData

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 100 · function

```
void UMovieSceneTimeWarpTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Sections.Empty()
```

<a id="sym-1470340"></a>

## UMovieSceneTimeWarpTrack::HasSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 105 · function

```
bool UMovieSceneTimeWarpTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает Sections.Contains(&Section)
```

<a id="sym-1470341"></a>

## UMovieSceneTimeWarpTrack::AddSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 110 · function

```
void UMovieSceneTimeWarpTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.AddUnique с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает Sections.AddUnique(&Section)
```

<a id="sym-1470342"></a>

## UMovieSceneTimeWarpTrack::RemoveSection

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 115 · function

```
void UMovieSceneTimeWarpTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает Sections.Remove(&Section)
```

<a id="sym-1470343"></a>

## UMovieSceneTimeWarpTrack::RemoveSectionAt

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 120 · function

```
void UMovieSceneTimeWarpTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-1470344"></a>

## UMovieSceneTimeWarpTrack::IsEmpty

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 125 · function

```
bool UMovieSceneTimeWarpTrack::IsEmpty() const
```

AST · строки 125–128

```
127 Возвращает Sections.Num() == 0
```

<a id="sym-1470345"></a>

## UMovieSceneTimeWarpTrack::GetAllSections

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 130 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneTimeWarpTrack::GetAllSections() const
```

Границы Ctags · строки 130–133

```
132 Возвращает Sections
```

<a id="sym-1470346"></a>

## UMovieSceneTimeWarpTrack::GetDisplayName

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 136 · function

```
FText UMovieSceneTimeWarpTrack::GetDisplayName() const
```

AST · строки 136–150

```
138 Перебор — for (UMovieSceneSection* Section : Sections)
140   Объявляет — UMovieSceneTimeWarpSection* TimeWarpSection = Cast<UMovieSceneTimeWarpSection>(Section);
141   Объявляет — UMovieSceneTimeWarpGetter* Custom = (TimeWarpSection && TimeWarpSection->TimeWarp.GetType() == EMovieSceneTimeWarpType::Custom) ? TimeWarpSection->TimeWarp.AsCustom() : nullptr;
143   Если (Custom)
145     Возвращает Custom->GetClass()->GetDisplayNameText()
149 Возвращает NSLOCTEXT("MovieSceneTimeWarpTrack", "DefaultLabel", "Time Warp")
```

<a id="sym-1470347"></a>

## UMovieSceneTimeWarpTrack::GetDisplayNameToolTipText

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 152 · function

```
FText UMovieSceneTimeWarpTrack::GetDisplayNameToolTipText(const FMovieSceneLabelParams & LabelParams) const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneTimeWarpTrack", "DefaultToolTip", "Controls the playback time warping for this sequence and all its subsequences. Does not affect audio or engine-wide time dilation.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает NSLOCTEXT("MovieSceneTimeWarpTrack", "DefaultToolTip", "Controls the playback time warping for this sequence and all its subsequences. Does not affect audio or engine-wide time dilation.")
```

<a id="sym-1470348"></a>

## UMovieSceneTimeWarpTrack::GetTrackName

Source/Runtime/MovieScene/Private/Tracks/MovieSceneTimeWarpTrack.cpp, строка 157 · function

```
FName UMovieSceneTimeWarpTrack::GetTrackName() const
```

AST · строки 157–160

```
159 Возвращает "Time Warp"
```

<a id="sym-1470349"></a>

## operator ==

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 9 · function

```
bool operator ==(const FMovieSceneNumericVariant & A,const FMovieSceneNumericVariant & B)
```

AST · строки 9–59

```
11 Если (A.IsLiteral() != B.IsLiteral())
13   Возвращает false
15 Иначе
15   Если (A.IsLiteral())
17     Возвращает *reinterpret_cast<const double*>(A.Data) == *reinterpret_cast<const double*>(B.Data)
19   Иначе
19     Если (A.GetTypeBits() == B.GetTypeBits())
21       Если (A.IsCustomPtr())
24         Объявляет — UMovieSceneNumericVariantGetter* PtrA = A.GetCustomPtr();
25         Объявляет — UMovieSceneNumericVariantGetter* PtrB = B.GetCustomPtr();
26         Если (PtrA == PtrB)
28           Возвращает true
31         Если (PtrA && PtrB)
33           Объявляет — UClass* Class = PtrA->GetClass();
34           Если (Class == PtrB->GetClass())
36             Цикл — for (TFieldIterator<FProperty> It(Class); It; ++It)
38               Цикл — for (int32 i=0; i<It->ArrayDim; i++)
40                 Если (!It->Identical_InContainer(PtrA,PtrB,i,PPF_None))
42                   Возвращает false
46             Возвращает PtrA->AreNativePropertiesIdenticalTo(PtrB)
50       Иначе
53         Возвращает (*reinterpret_cast<const uint64*>(A.Data) & FMovieSceneNumericVariant::PAYLOAD_Bits) == (*reinterpret_cast<const uint64*>(B.Data) & FMovieSceneNumericVariant::PAYLOAD_Bits)
58 Возвращает false
```

<a id="sym-1470350"></a>

## operator !=

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 61 · function

```
bool operator !=(const FMovieSceneNumericVariant & A,const FMovieSceneNumericVariant & B)
```

AST · строки 61–64

```
63 Возвращает !(A == B)
```

<a id="sym-1470351"></a>

## FMovieSceneNumericVariant::FMovieSceneNumericVariant

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 66 · function

```
FMovieSceneNumericVariant::FMovieSceneNumericVariant()
```

Передаёт управление Set с аргументами 0.0. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает Set(0.0)
```

<a id="sym-1470352"></a>

## FMovieSceneNumericVariant::FMovieSceneNumericVariant

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 71 · function

```
FMovieSceneNumericVariant::FMovieSceneNumericVariant(double InValue)
```

Передаёт управление Set с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает Set(InValue)
```

<a id="sym-1470353"></a>

## FMovieSceneNumericVariant::FMovieSceneNumericVariant

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 76 · function

```
FMovieSceneNumericVariant::FMovieSceneNumericVariant(UMovieSceneNumericVariantGetter * InGetter)
```

Передаёт управление Set с аргументами InGetter. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Set(InGetter)
```

<a id="sym-1470354"></a>

## FMovieSceneNumericVariant::ShallowCopy

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 81 · function

```
FMovieSceneNumericVariant FMovieSceneNumericVariant::ShallowCopy() const
```

AST · строки 81–91

```
84 Объявляет — FMovieSceneNumericVariant New(NoInit);
85 Вызывает FMemory::Memcpy(New.Data, this->Data, sizeof(Data))
87 Ветка препроцессора — #if UE_MOVIESCENE_WEAKNUMERICVARIANT_CHECKS
88   Записывает в New.WeakCustomGetter значение this->WeakCustomGetter
90 Возвращает New
```

<a id="sym-1470355"></a>

## FMovieSceneNumericVariant::DeepCopy

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 93 · function

```
FMovieSceneNumericVariant FMovieSceneNumericVariant::DeepCopy(UObject * NewOuter) const
```

AST · строки 93–114

```
95 Если (this->IsCustomPtr())
97   Объявляет — UMovieSceneNumericVariantGetter* Getter = this->GetCustomPtr();
98   Если (Getter)
100     Записывает в Getter значение DuplicateObject(Getter, NewOuter)
103   Объявляет — FMovieSceneNumericVariant New(Getter);
105   Если (this->HasCustomWeakPtrFlag())
107     Вызывает New.MakeWeakUnsafe()
110   Возвращает New
113 Возвращает ShallowCopy()
```

<a id="sym-1470356"></a>

## FMovieSceneNumericVariant::Set

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 116 · function

```
void FMovieSceneNumericVariant::Set(double InLiteralValue)
```

AST · строки 116–123

```
118 Записывает в *reinterpret_cast<double*>(Data) значение InLiteralValue
120 Ветка препроцессора — #if UE_MOVIESCENE_WEAKNUMERICVARIANT_CHECKS
121   Записывает в WeakCustomGetter значение nullptr
```

<a id="sym-1470357"></a>

## FMovieSceneNumericVariant::Set

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 125 · function

```
void FMovieSceneNumericVariant::Set(UMovieSceneNumericVariantGetter * InDynamicValue)
```

AST · строки 125–135

```
127 Если (InDynamicValue)
129   Записывает в InDynamicValue->ReferenceToSelf значение InDynamicValue
132 Объявляет — uint64 NewValue = reinterpret_cast<const uint64>(InDynamicValue);
133 Вызывает checkf((NewValue & ~PAYLOAD_Bits) == 0, TEXT("Unable to store a pointer outside of a 48 bit address space in this container"))
134 Записывает в *reinterpret_cast<uint64*>(Data) значение NewValue | TAGGED_Bits | TYPE_CustomPtr
```

<a id="sym-1470358"></a>

## FMovieSceneNumericVariant::SetWeakUnsafe

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 137 · function

```
void FMovieSceneNumericVariant::SetWeakUnsafe(UMovieSceneNumericVariantGetter * InDynamicValue)
```

AST · строки 137–141

```
139 Вызывает Set(InDynamicValue)
140 Вызывает MakeWeakUnsafe()
```

<a id="sym-1470359"></a>

## FMovieSceneNumericVariant::MakeWeakUnsafe

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 144 · function

```
void FMovieSceneNumericVariant::MakeWeakUnsafe()
```

AST · строки 144–153

```
146 Если (IsCustomPtr())
148   Ветка препроцессора — #if UE_MOVIESCENE_WEAKNUMERICVARIANT_CHECKS
149     Записывает в WeakCustomGetter значение GetCustomPtr()
151   Обновляет *reinterpret_cast<uint64*>(Data) операцией |= с CUSTOMPTR_Weak
```

<a id="sym-1470360"></a>

## FMovieSceneNumericVariant::Get

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 155 · function

```
double FMovieSceneNumericVariant::Get() const
```

AST · строки 155–172

```
157 Если (IsLiteral())
159   Возвращает GetLiteral()
162 Если (IsCustomPtr())
164   Объявляет — UMovieSceneNumericVariantGetter* Getter = GetCustomPtr();
165   Если (Getter)
167     Возвращает Getter->GetValue()
171 Возвращает 0.0
```

<a id="sym-1470361"></a>

## FMovieSceneNumericVariant::SetTypeBits

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 174 · function

```
void FMovieSceneNumericVariant::SetTypeBits(uint8 InType)
```

AST · строки 174–184

```
176 Вызывает check(!IsLiteral() && (InType & 0x7) == InType)
178 Объявляет — const uint64 TypeMask = uint64(InType & 0x7) << 48;
179 Обновляет *reinterpret_cast<uint64*>(Data) операцией |= с (TypeMask & TYPE_Bits)
181 Ветка препроцессора — #if UE_MOVIESCENE_WEAKNUMERICVARIANT_CHECKS
182   Записывает в WeakCustomGetter значение nullptr
```

<a id="sym-1470362"></a>

## FMovieSceneNumericVariant::GetTypeBits

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 186 · function

```
uint8 FMovieSceneNumericVariant::GetTypeBits() const
```

AST · строки 186–192

```
188 Вызывает check(!IsLiteral())
190 Объявляет — const uint64 Type = (*reinterpret_cast<const uint64*>(Data)) & TYPE_Bits;
191 Возвращает uint8(Type >> 48)
```

<a id="sym-1470363"></a>

## FMovieSceneNumericVariant::HasCustomWeakPtrFlag

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 194 · function

```
bool FMovieSceneNumericVariant::HasCustomWeakPtrFlag() const
```

AST · строки 194–198

```
196 Вызывает check(!IsLiteral() && (GetTypeBits() == TYPE_CustomPtr))
197 Возвращает (*reinterpret_cast<const uint64*>(Data) & CUSTOMPTR_Weak) != 0ull
```

<a id="sym-1470364"></a>

## FMovieSceneNumericVariant::GetCustomPtr

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 200 · function

```
UMovieSceneNumericVariantGetter * FMovieSceneNumericVariant::GetCustomPtr() const
```

AST · строки 200–216

```
202 Вызывает check(IsCustomPtr())
204 Объявляет — const uint64 PtrValue = (*reinterpret_cast<const uint64*>(Data) & PAYLOAD_Bits) & ~CUSTOMPTR_FlagBits;
206 Объявляет — UMovieSceneNumericVariantGetter* Ptr = reinterpret_cast<UMovieSceneNumericVariantGetter*>(PtrValue);
208 Ветка препроцессора — #if UE_MOVIESCENE_WEAKNUMERICVARIANT_CHECKS
209   Если (Ptr && HasCustomWeakPtrFlag() && !ensureMsgf(WeakCustomGetter.Get() != nullptr, TEXT("Weakly referenced getter stored in FMovieSceneNumericVariant has been destroyed!")))
211     Возвращает nullptr
215 Возвращает Ptr
```

<a id="sym-1470365"></a>

## FMovieSceneNumericVariant::Serialize

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 218 · function

```
bool FMovieSceneNumericVariant::Serialize(FArchive & Ar)
```

AST · строки 218–268

```
220 Если (Ar.IsLoading())
222   Вызывает SerializeCustom(Ar, [this](FArchive& Ar, uint8& TypeBits, void* InOutData){ uint8 Type = 0; Ar << Type; if (Type == 0) { UMovieSceneNumericVariantGetter* Getter = nullptr; Ar << Getter; Set(Getter); } else { uint8 Payload[6]; Ar.Serialize(Payload, sizeof(Payload)); FMemory::Memcpy(InOutData, Payload, sizeof(Payload)); TypeBits = Type; } })
243 Иначе
245   Вызывает SerializeCustom(Ar, [this](FArchive& Ar, uint8& TypeBits, void* InOutData){ uint8 Type = GetTypeBits(); if (Ar.GetArchiveState().IsSaving()) { Ar << Type; } if (Type == 0) { UMovieSceneNumericVariantGetter* Getter = GetCustomPtr(); Ar << Getter; } else { uint8 Payload[6]; FMemory::Memcpy(Payload, InOutData, sizeof(Payload)); Ar.Serialize(Payload, sizeof(Payload)); } })
267 Возвращает true
```

<a id="sym-1470366"></a>

## FMovieSceneNumericVariant::Serialize::__anon224f385d0102

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 222 · function

```
FMovieSceneNumericVariant::Serialize::__anon224f385d0102(FArchive& Ar, uint8& TypeBits, void* InOutData)
```

Лямбда AST · строки 222–241

```
222 Захват лямбды — [this]
224 Объявляет — uint8 Type = 0;
225 Операция — Ar << Type
227 Если (Type == 0)
229   Объявляет — UMovieSceneNumericVariantGetter* Getter = nullptr;
230   Операция — Ar << Getter
232   Вызывает Set(Getter)
234 Иначе
236   Объявляет — uint8 Payload[6];
237   Вызывает Ar.Serialize(Payload, sizeof(Payload))
238   Вызывает FMemory::Memcpy(InOutData, Payload, sizeof(Payload))
239   Записывает в TypeBits значение Type
```

<a id="sym-1470367"></a>

## FMovieSceneNumericVariant::Serialize::__anon224f385d0202

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 245 · function

```
FMovieSceneNumericVariant::Serialize::__anon224f385d0202(FArchive& Ar, uint8& TypeBits, void* InOutData)
```

Лямбда AST · строки 245–264

```
245 Захват лямбды — [this]
246 Объявляет — uint8 Type = GetTypeBits();
248 Если (Ar.GetArchiveState().IsSaving())
250   Операция — Ar << Type
253 Если (Type == 0)
255   Объявляет — UMovieSceneNumericVariantGetter* Getter = GetCustomPtr();
256   Операция — Ar << Getter
258 Иначе
260   Объявляет — uint8 Payload[6];
261   Вызывает FMemory::Memcpy(Payload, InOutData, sizeof(Payload))
262   Вызывает Ar.Serialize(Payload, sizeof(Payload))
```

<a id="sym-1470368"></a>

## FMovieSceneNumericVariant::SerializeCustom

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 270 · function

```
bool FMovieSceneNumericVariant::SerializeCustom(FArchive & Ar,TFunctionRef<void (FArchive &,uint8 &,void *)> InCustomSerializer)
```

AST · строки 270–315

```
272 Если (Ar.IsLoading())
274   Объявляет — bool bIsLiteral = true;
275   Операция — Ar << bIsLiteral
277   Если (bIsLiteral)
279     Операция — Ar << GetLiteralRef()
281   Иначе
284     Объявляет — uint64* Value = reinterpret_cast<uint64*>(Data);
285     Записывает в *Value значение TAGGED_Bits
288     Объявляет — uint8 TypeBits = 0;
289     Вызывает InCustomSerializer(Ar, TypeBits, Data)
292     Вызывает SetTypeBits(TypeBits)
295 Иначе
297   Объявляет — bool bIsLiteral = IsLiteral();
299   Если (Ar.GetArchiveState().IsSaving())
301     Операция — Ar << bIsLiteral
304   Если (bIsLiteral)
306     Операция — Ar << GetLiteralRef()
308   Иначе
310     Объявляет — uint8 TypeBits = GetTypeBits();
311     Вызывает InCustomSerializer(Ar, TypeBits, Data)
314 Возвращает true
```

<a id="sym-1470369"></a>

## FMovieSceneNumericVariant::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 317 · function

```
bool FMovieSceneNumericVariant::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 317–388

```
319 Если (Tag.Type == NAME_DoubleProperty)
321   Объявляет — double Value = 0.0;
322   Операция — Slot << Value
323   Вызывает Set(Value)
324   Возвращает true
326 Если (Tag.Type == NAME_FloatProperty)
328   Объявляет — float Value = 0.f;
329   Операция — Slot << Value
330   Вызывает Set(Value)
331   Возвращает true
336 Если (Tag.Type == NAME_ByteProperty)
338   Объявляет — int32 Value = 0;
339   Операция — Slot << Value
340   Вызывает Set(Value)
341   Возвращает true
343 Если (Tag.Type == NAME_Int32Property || Tag.Type == NAME_IntProperty)
345   Объявляет — int32 Value = 0;
346   Операция — Slot << Value
347   Вызывает Set(Value)
348   Возвращает true
350 Если (Tag.Type == NAME_Int16Property)
352   Объявляет — int16 Value = 0;
353   Операция — Slot << Value
354   Вызывает Set(Value)
355   Возвращает true
357 Если (Tag.Type == NAME_Int8Property)
359   Объявляет — int8 Value = 0;
360   Операция — Slot << Value
361   Вызывает Set(Value)
362   Возвращает true
365 Если (Tag.Type == NAME_UInt32Property)
367   Объявляет — uint32 Value = 0;
368   Операция — Slot << Value
369   Вызывает Set(Value)
370   Возвращает true
372 Если (Tag.Type == NAME_UInt16Property)
374   Объявляет — uint16 Value = 0;
375   Операция — Slot << Value
376   Вызывает Set(Value)
377   Возвращает true
379 Если (Tag.Type == NAME_ByteProperty)
381   Объявляет — uint8 Value = 0;
382   Операция — Slot << Value
383   Вызывает Set(Value)
384   Возвращает true
387 Возвращает false
```

<a id="sym-1470370"></a>

## FMovieSceneNumericVariant::Identical

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 390 · function

```
bool FMovieSceneNumericVariant::Identical(const FMovieSceneNumericVariant * Other,uint32 PortFlags) const
```

AST · строки 390–393

```
392 Возвращает *this == *Other
```

<a id="sym-1470371"></a>

## FMovieSceneNumericVariant::AddStructReferencedObjects

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 395 · function

```
void FMovieSceneNumericVariant::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 395–408

```
397 Если (!IsLiteral() && GetTypeBits() == TYPE_CustomPtr)
399   Объявляет — UMovieSceneNumericVariantGetter* Getter = GetCustomPtr();
401   Объявляет — const bool bReportReference = !HasCustomWeakPtrFlag();
402   Если (bReportReference && Getter)
404     Объявляет — const FProperty* Property = Collector.GetSerializedProperty();
405     Вызывает Collector.AddReferencedObject(Getter->ReferenceToSelf, nullptr, Property)
```

<a id="sym-1470372"></a>

## FMovieSceneNumericVariant::ExportTextItem

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 410 · function

```
bool FMovieSceneNumericVariant::ExportTextItem(FString & ValueStr,const FMovieSceneNumericVariant & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 410–413

```
412 Возвращает false
```

<a id="sym-1470373"></a>

## FMovieSceneNumericVariant::ImportTextItem

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 415 · function

```
bool FMovieSceneNumericVariant::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 415–418

```
417 Возвращает false
```

<a id="sym-1470374"></a>

## FMovieSceneNumericVariant::GetPreloadDependencies

Source/Runtime/MovieScene/Private/Variants/MovieSceneNumericVariant.cpp, строка 420 · function

```
void FMovieSceneNumericVariant::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 420–423

```
421 Пустое тело функции.
```

<a id="sym-1470375"></a>

## UMovieScenePlayRateCurve::UMovieScenePlayRateCurve

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 16 · function

```
UMovieScenePlayRateCurve::UMovieScenePlayRateCurve()
```

AST · строки 16–21

```
18 Записывает в PlayRate.Domain значение UE::MovieScene::ETimeWarpChannelDomain::PlayRate
20 Вызывает OnSignatureChanged().AddUObject(this, &UMovieScenePlayRateCurve::InvalidateTimeWarp)
```

<a id="sym-1470376"></a>

## UMovieScenePlayRateCurve::Modify

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 24 · function

```
bool UMovieScenePlayRateCurve::Modify(bool bAlwaysMarkDirty)
```

AST · строки 24–28

```
26 Вызывает InvalidateTimeWarp()
27 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-1470377"></a>

## UMovieScenePlayRateCurve::InitializeDefaults

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 31 · function

```
void UMovieScenePlayRateCurve::InitializeDefaults(UMovieSceneSection * Section)
```

AST · строки 31–36

```
33 Объявляет — using namespace UE::MovieScene;
35 Вызывает PlayRate.SetDefault(1.0)
```

<a id="sym-1470378"></a>

## UMovieScenePlayRateCurve::PostLoad

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 38 · function

```
void UMovieScenePlayRateCurve::PostLoad()
```

AST · строки 38–50

```
40 Вызывает Super::PostLoad()
45 Если (bManualPlaybackStart && AnchorMode == EMovieScenePlayRateCurveAnchorMode::SectionRelative)
47   Записывает в AnchorMode значение EMovieScenePlayRateCurveAnchorMode::Manual
48   Записывает в bManualPlaybackStart значение false
```

<a id="sym-1470379"></a>

## UMovieScenePlayRateCurve::InvalidateTimeWarp

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 53 · function

```
void UMovieScenePlayRateCurve::InvalidateTimeWarp()
```

Выполняет присваивание bUpToDate из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в bUpToDate значение false
```

<a id="sym-1470380"></a>

## UMovieScenePlayRateCurve::GetTimeWarpCurve

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 58 · function

```
const UE::MovieScene::FPiecewiseCurve & UMovieScenePlayRateCurve::GetTimeWarpCurve() const
```

Границы Ctags · строки 58–84

```
60 Если (!bUpToDate)
62   Объявляет — UMovieSceneSequence* Sequence = GetTypedOuter<UMovieSceneSequence>();
63   Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
65   Записывает в IntegratedTimeWarp значение PlayRate.AsPiecewiseCurve().Integral()
67   Объявляет — FFrameTime IntegralStartTime = PlaybackStartFrame;
68   Если (AnchorMode == EMovieScenePlayRateCurveAnchorMode::SequencePlaybackStart && MovieScene)
70     Записывает в IntegralStartTime значение MovieScene->GetPlaybackRange().GetLowerBoundValue()
74   Объявляет — double IntegralOffset = 0.0;
75   Если (IntegratedTimeWarp.Evaluate(IntegralStartTime, IntegralOffset))
77     Вызывает IntegratedTimeWarp.Offset(-IntegralOffset)
80   Записывает в bUpToDate значение true
83 Возвращает IntegratedTimeWarp
```

<a id="sym-1470381"></a>

## UMovieScenePlayRateCurve::PopulateChannelProxy

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 88 · function

```
EMovieSceneChannelProxyType UMovieScenePlayRateCurve::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData,EAllowTopLevelChannels AllowTopLevel)
```

AST · строки 88–106

```
90 Ветка препроцессора — #if WITH_EDITOR
91   Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
92   Записывает в ChannelMetaData.Name значение "PlayRate"
93   Записывает в ChannelMetaData.bCanCollapseToTrack значение (AllowTopLevel == EAllowTopLevelChannels::Yes)
94   Записывает в ChannelMetaData.DisplayText значение NSLOCTEXT("MovieScenePlayRateCurve", "PlayRateCurve_Label", "Play Rate")
95   Записывает в ChannelMetaData.WeakOwningObject значение this
96   Записывает в ChannelMetaData.bRelativeToSection значение true
97   Записывает в ChannelMetaData.bSortEmptyGroupsLast значение false
98   Записывает в ChannelMetaData.SortOrder значение 0
99   Вызывает OutProxyData.Add(PlayRate, ChannelMetaData)
101   Ветка препроцессора — #else
102     Вызывает OutProxyData.Add(PlayRate)
105 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-1470382"></a>

## UMovieScenePlayRateCurve::DeleteChannel

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 108 · function

```
bool UMovieScenePlayRateCurve::DeleteChannel(FMovieSceneTimeWarpVariant & OutVariant,FName ChannelName)
```

AST · строки 108–116

```
110 Если (ChannelName == "PlayRate")
112   Вызывает OutVariant.Set(1.0)
113   Возвращает true
115 Возвращает false
```

<a id="sym-1470383"></a>

## UMovieScenePlayRateCurve::ComputeTraversedHull

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 118 · function

```
TRange<FFrameTime> UMovieScenePlayRateCurve::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

AST · строки 118–163

```
120 Объявляет — using namespace UE::MovieScene;
121 Объявляет — using namespace UE::MovieScene::Interpolation;
123 Объявляет — const FPiecewiseCurve& TimeWarp = GetTimeWarpCurve();
125 Объявляет — TRange<FFrameTime> Result = Range;
127 Если (TimeWarp.Values.Num() == 0)
129   Возвращает Result
132 Объявляет — FFrameTime StartTime = Range.GetLowerBound().IsOpen() ? FFrameTime(std::numeric_limits<int32>::lowest()) : Range.GetLowerBoundValue();
133 Объявляет — FFrameTime EndTime = Range.GetUpperBound().IsOpen() ? FFrameTime(std::numeric_limits<int32>::max()) : Range.GetUpperBoundValue();
135 Объявляет — FInterpolationExtents Extents = ComputePiecewiseExtents(FPiecewiseCurveData{&TimeWarp}, StartTime, EndTime);
136 Если (Extents.MinValue > Extents.MaxValue)
138   Возвращает Result
141 Вызывает check(Extents.MinValue <= Extents.MaxValue)
144 Если (Result.GetLowerBound().IsOpen())
146   Вызывает Result.SetLowerBound(TRangeBound<FFrameTime>::Inclusive(FFrameTime::FromDecimal(Extents.MinValue)))
148 Иначе
150   Вызывает Result.SetLowerBoundValue(FFrameTime::FromDecimal(Extents.MinValue))
153 Если (Result.GetUpperBound().IsOpen())
155   Вызывает Result.SetUpperBound(TRangeBound<FFrameTime>::Inclusive(FFrameTime::FromDecimal(Extents.MaxValue)))
157 Иначе
159   Вызывает Result.SetUpperBoundValue(FFrameTime::FromDecimal(Extents.MaxValue))
162 Возвращает Result
```

<a id="sym-1470384"></a>

## UMovieScenePlayRateCurve::RemapTime

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 165 · function

```
FFrameTime UMovieScenePlayRateCurve::RemapTime(FFrameTime In) const
```

AST · строки 165–170

```
167 Объявляет — double OutValue = 0.0;
168 Вызывает GetTimeWarpCurve().Evaluate(In, OutValue)
169 Возвращает FFrameTime::FromDecimal(OutValue)
```

<a id="sym-1470385"></a>

## UMovieScenePlayRateCurve::InverseRemapTimeCycled

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 172 · function

```
TOptional<FFrameTime> UMovieScenePlayRateCurve::InverseRemapTimeCycled(FFrameTime InValue,FFrameTime InTimeHint,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

AST · строки 172–175

```
174 Возвращает GetTimeWarpCurve().InverseEvaluate(InValue.AsDecimal(), InTimeHint, Params.Flags)
```

<a id="sym-1470386"></a>

## UMovieScenePlayRateCurve::InverseRemapTimeWithinRange

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 177 · function

```
bool UMovieScenePlayRateCurve::InverseRemapTimeWithinRange(FFrameTime InTime,FFrameTime RangeStart,FFrameTime RangeEnd,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

AST · строки 177–180

```
179 Возвращает GetTimeWarpCurve().InverseEvaluateBetween(InTime.AsDecimal(), RangeStart, RangeEnd, VisitorCallback)
```

<a id="sym-1470387"></a>

## UMovieScenePlayRateCurve::ScaleBy

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 182 · function

```
void UMovieScenePlayRateCurve::ScaleBy(double UnwarpedScaleFactor)
```

AST · строки 182–187

```
184 Вызывает Modify()
185 Вызывает Dilate(&PlayRate, 0, UnwarpedScaleFactor)
186 Записывает в bUpToDate значение false
```

<a id="sym-1470388"></a>

## UMovieScenePlayRateCurve::GetDomain

Source/Runtime/MovieScene/Private/Variants/MovieScenePlayRateCurve.cpp, строка 189 · function

```
UE::MovieScene::ETimeWarpChannelDomain UMovieScenePlayRateCurve::GetDomain() const
```

AST · строки 189–192

```
191 Возвращает UE::MovieScene::ETimeWarpChannelDomain::PlayRate
```

<a id="sym-1470389"></a>

## UMovieSceneTimeWarpCurve::UMovieSceneTimeWarpCurve

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpCurve.cpp, строка 15 · function

```
UMovieSceneTimeWarpCurve::UMovieSceneTimeWarpCurve()
```

Выполняет присваивание Channel.Domain из UE::MovieScene::ETimeWarpChannelDomain::Time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в Channel.Domain значение UE::MovieScene::ETimeWarpChannelDomain::Time
```

<a id="sym-1470390"></a>

## UMovieSceneTimeWarpCurve::InitializeDefaults

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpCurve.cpp, строка 20 · function

```
void UMovieSceneTimeWarpCurve::InitializeDefaults(UMovieSceneSection * Section)
```

AST · строки 20–62

```
22 Объявляет — using namespace UE::MovieScene;
24 Объявляет — UMovieSceneSequence* Sequence = GetTypedOuter<UMovieSceneSequence>();
25 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
27 Если (MovieScene)
29   Объявляет — FFrameNumber StartFrame = DiscreteInclusiveLower(MovieScene->GetPlaybackRange());
30   Объявляет — FFrameNumber EndFrame = DiscreteExclusiveUpper(MovieScene->GetPlaybackRange());
32   Если (Section)
34     Если (Section->HasStartFrame())
36       Записывает в StartFrame значение 0
37       Если (Section->HasEndFrame())
39         Записывает в EndFrame значение Section->GetExclusiveEndFrame() - Section->GetInclusiveStartFrame()
42     Иначе
42       Если (Section->HasEndFrame())
44         Записывает в EndFrame значение Section->GetExclusiveEndFrame()
48   Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = Channel.GetData();
50   Объявляет — FMovieSceneDoubleValue Value(0.0);
51   Записывает в Value.Value значение StartFrame.Value
52   Записывает в Value.InterpMode значение RCIM_Linear
54   Вызывает ChannelData.AddKey(StartFrame, Value)
56   Записывает в Value.Value значение EndFrame.Value
57   Вызывает ChannelData.AddKey(EndFrame, Value)
59   Записывает в Channel.PreInfinityExtrap значение RCCE_Constant
60   Записывает в Channel.PostInfinityExtrap значение RCCE_Constant
```

<a id="sym-1470391"></a>

## UMovieSceneTimeWarpCurve::PopulateChannelProxy

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpCurve.cpp, строка 64 · function

```
EMovieSceneChannelProxyType UMovieSceneTimeWarpCurve::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData,EAllowTopLevelChannels AllowTopLevel)
```

AST · строки 64–82

```
66 Ветка препроцессора — #if WITH_EDITOR
67   Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
68   Записывает в ChannelMetaData.Name значение "TimeWarp"
69   Записывает в ChannelMetaData.bCanCollapseToTrack значение (AllowTopLevel == EAllowTopLevelChannels::Yes)
70   Записывает в ChannelMetaData.DisplayText значение NSLOCTEXT("MovieSceneTimeWarpCurve", "TimeWarpCurve_Label", "Time Warp")
71   Записывает в ChannelMetaData.WeakOwningObject значение this
72   Записывает в ChannelMetaData.bRelativeToSection значение true
73   Записывает в ChannelMetaData.bSortEmptyGroupsLast значение false
74   Записывает в ChannelMetaData.SortOrder значение 0
75   Вызывает OutProxyData.Add(Channel, ChannelMetaData)
77   Ветка препроцессора — #else
78     Вызывает OutProxyData.Add(Channel)
81 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-1470392"></a>

## UMovieSceneTimeWarpCurve::DeleteChannel

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpCurve.cpp, строка 84 · function

```
bool UMovieSceneTimeWarpCurve::DeleteChannel(FMovieSceneTimeWarpVariant & OutVariant,FName ChannelName)
```

AST · строки 84–92

```
86 Если (ChannelName == "TimeWarp")
88   Вызывает OutVariant.Set(1.0)
89   Возвращает true
91 Возвращает false
```

<a id="sym-1470393"></a>

## UMovieSceneTimeWarpCurve::ComputeTraversedHull

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpCurve.cpp, строка 94 · function

```
TRange<FFrameTime> UMovieSceneTimeWarpCurve::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

AST · строки 94–139

```
96 Объявляет — TArrayView<const FFrameNumber> Times = Channel.GetData().GetTimes();
97 Объявляет — TArrayView<const FMovieSceneDoubleValue> Values = Channel.GetData().GetValues();
99 Если (Values.Num() == 0)
101   Объявляет — FFrameTime Time = FFrameTime::FromDecimal(Channel.GetDefault().Get(0.0));
102   Возвращает TRange<FFrameTime>::Inclusive(Time, Time)
104 Иначе
104   Если (Values.Num() == 1)
106     Объявляет — FFrameTime Time = FFrameTime::FromDecimal(Values[0].Value);
107     Возвращает TRange<FFrameTime>::Inclusive(Time, Time)
110 Объявляет — TRange<FFrameTime> Result = Range;
112 Объявляет — FFrameTime StartTime = Range.GetLowerBound().IsOpen() ? FFrameTime(std::numeric_limits<int32>::lowest()) : Range.GetLowerBoundValue();
113 Объявляет — FFrameTime EndTime = Range.GetUpperBound().IsOpen() ? FFrameTime(std::numeric_limits<int32>::max()) : Range.GetUpperBoundValue();
115 Объявляет — UE::MovieScene::Interpolation::FInterpolationExtents Extents = Channel.ComputeExtents(StartTime, EndTime);
117 Вызывает check(Extents.MinValue <= Extents.MaxValue)
120 Если (Result.GetLowerBound().IsOpen())
122   Вызывает Result.SetLowerBound(TRangeBound<FFrameTime>::Inclusive(FFrameTime::FromDecimal(Extents.MinValue)))
124 Иначе
126   Вызывает Result.SetLowerBoundValue(FFrameTime::FromDecimal(Extents.MinValue))
129 Если (Result.GetUpperBound().IsOpen())
131   Вызывает Result.SetUpperBound(TRangeBound<FFrameTime>::Inclusive(FFrameTime::FromDecimal(Extents.MaxValue)))
133 Иначе
135   Вызывает Result.SetUpperBoundValue(FFrameTime::FromDecimal(Extents.MaxValue))
138 Возвращает Result
```

<a id="sym-1470394"></a>

## UMovieSceneTimeWarpCurve::RemapTime

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpCurve.cpp, строка 141 · function

```
FFrameTime UMovieSceneTimeWarpCurve::RemapTime(FFrameTime In) const
```

AST · строки 141–146

```
143 Объявляет — double OutValue = 0.0;
144 Вызывает Channel.Evaluate(In, OutValue)
145 Возвращает FFrameTime::FromDecimal(OutValue)
```

<a id="sym-1470395"></a>

## UMovieSceneTimeWarpCurve::InverseRemapTimeCycled

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpCurve.cpp, строка 148 · function

```
TOptional<FFrameTime> UMovieSceneTimeWarpCurve::InverseRemapTimeCycled(FFrameTime InValue,FFrameTime InTimeHint,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

AST · строки 148–193

```
150 Объявляет — TOptional<FFrameTime> FrameTime = Channel.InverseEvaluate(InValue.AsDecimal(), InTimeHint, Params.Flags);
151 Если (FrameTime)
153   Возвращает FrameTime
156 Объявляет — const int32 CycleCount = Channel.GetCycleCount(InTimeHint);
157 Объявляет — TRange<FFrameNumber> CycleRange = Channel.GetCycleRange(CycleCount);
159 Если (CycleCount != 0 && CycleRange.GetLowerBound().IsClosed() && CycleRange.GetUpperBound().IsClosed())
161   Объявляет — UE::MovieScene::Interpolation::FInterpolationExtents Extents = Channel.ComputeExtents(CycleRange.GetLowerBoundValue(), CycleRange.GetUpperBoundValue());
164   Объявляет — const double CycleRangeDiff = Extents.MaxValue - Extents.MinValue;
166   Если (CycleRangeDiff != 0.0)
168     Объявляет — double ValueAsDecimal = InValue.AsDecimal();
170     Если (ValueAsDecimal > Extents.MaxValue)
172       Объявляет — const int32 CycleOffset = FMath::FloorToInt((ValueAsDecimal - Extents.MinValue) / CycleRangeDiff);
174       Обновляет ValueAsDecimal операцией -= с CycleOffset*CycleRangeDiff
175       Обновляет InTimeHint операцией += с CycleRange.Size<FFrameNumber>() * CycleOffset
177       Возвращает Channel.InverseEvaluate(ValueAsDecimal, InTimeHint, Params.Flags)
179     Иначе
179       Если (ValueAsDecimal < Extents.MinValue)
181         Объявляет — const int32 CycleOffset = FMath::FloorToInt((ValueAsDecimal - Extents.MinValue) / CycleRangeDiff);
184         Обновляет ValueAsDecimal операцией -= с CycleOffset*CycleRangeDiff
185         Обновляет InTimeHint операцией += с CycleRange.Size<FFrameNumber>() * CycleOffset
187         Возвращает Channel.InverseEvaluate(ValueAsDecimal, InTimeHint, Params.Flags)
192 Возвращает TOptional<FFrameTime>()
```

<a id="sym-1470396"></a>

## UMovieSceneTimeWarpCurve::InverseRemapTimeWithinRange

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpCurve.cpp, строка 195 · function

```
bool UMovieSceneTimeWarpCurve::InverseRemapTimeWithinRange(FFrameTime InTime,FFrameTime RangeStart,FFrameTime RangeEnd,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

AST · строки 195–198

```
197 Возвращает Channel.InverseEvaluateBetween(InTime.AsDecimal(), RangeStart, RangeEnd, VisitorCallback)
```

<a id="sym-1470397"></a>

## UMovieSceneTimeWarpCurve::ScaleBy

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpCurve.cpp, строка 200 · function

```
void UMovieSceneTimeWarpCurve::ScaleBy(double UnwarpedScaleFactor)
```

AST · строки 200–204

```
202 Вызывает Modify()
203 Вызывает Dilate(&Channel, 0, UnwarpedScaleFactor)
```

<a id="sym-1470398"></a>

## UMovieSceneTimeWarpCurve::GetDomain

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpCurve.cpp, строка 206 · function

```
UE::MovieScene::ETimeWarpChannelDomain UMovieSceneTimeWarpCurve::GetDomain() const
```

AST · строки 206–209

```
208 Возвращает UE::MovieScene::ETimeWarpChannelDomain::Time
```

<a id="sym-1470399"></a>

## UMovieSceneTimeWarpGetter::UMovieSceneTimeWarpGetter

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpGetter.cpp, строка 9 · function

```
UMovieSceneTimeWarpGetter::UMovieSceneTimeWarpGetter()
```

AST · строки 9–16

```
13 Вызывает SetFlags(RF_Public)
15 Записывает в bMuted значение false
```

<a id="sym-1470400"></a>

## UMovieSceneTimeWarpGetter::PopulateChannelProxy

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpGetter.cpp, строка 18 · function

```
EMovieSceneChannelProxyType UMovieSceneTimeWarpGetter::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData,EAllowTopLevelChannels AllowTopLevel)
```

AST · строки 18–21

```
20 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-1470401"></a>

## UMovieSceneTimeWarpGetter::DeleteChannel

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpGetter.cpp, строка 23 · function

```
bool UMovieSceneTimeWarpGetter::DeleteChannel(FMovieSceneTimeWarpVariant & OutVariant,FName ChannelName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-1470402"></a>

## UMovieSceneTimeWarpGetter::GetCapabilities

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpGetter.cpp, строка 28 · function

```
UE::MovieScene::FChannelOwnerCapabilities UMovieSceneTimeWarpGetter::GetCapabilities(FName ChannelName) const
```

AST · строки 28–33

```
30 Объявляет — UE::MovieScene::FChannelOwnerCapabilities Capabilities;
31 Записывает в Capabilities.bSupportsMute значение true
32 Возвращает Capabilities
```

<a id="sym-1470403"></a>

## UMovieSceneTimeWarpGetter::IsMuted

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpGetter.cpp, строка 35 · function

```
bool UMovieSceneTimeWarpGetter::IsMuted(FName ChannelName) const
```

AST · строки 35–38

```
37 Возвращает bMuted
```

<a id="sym-1470404"></a>

## UMovieSceneTimeWarpGetter::SetIsMuted

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpGetter.cpp, строка 40 · function

```
void UMovieSceneTimeWarpGetter::SetIsMuted(FName ChannelName,bool bIsMuted)
```

AST · строки 40–44

```
42 Вызывает Modify()
43 Записывает в bMuted значение bIsMuted
```

<a id="sym-1470405"></a>

## UMovieSceneTimeWarpGetter::IsMuted

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpGetter.cpp, строка 46 · function

```
bool UMovieSceneTimeWarpGetter::IsMuted() const
```

AST · строки 46–49

```
48 Возвращает bMuted
```

<a id="sym-1470406"></a>

## UMovieSceneTimeWarpGetter::SetIsMuted

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpGetter.cpp, строка 51 · function

```
void UMovieSceneTimeWarpGetter::SetIsMuted(bool bIsMuted)
```

AST · строки 51–55

```
53 Вызывает Modify()
54 Записывает в bMuted значение bIsMuted
```

<a id="sym-1470407"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 16 · function

```
void FMovieSceneTimeWarpVariant::Set(double InLiteralPlayRate)
```

AST · строки 16–26

```
18 Если (FMath::IsNearlyZero(InLiteralPlayRate))
20   Вызывает Set(FMovieSceneTimeWarpFixedFrame{0})
22 Иначе
24   Вызывает Variant.Set(InLiteralPlayRate)
```

<a id="sym-1470408"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 28 · function

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpFixedFrame & InValue)
```

AST · строки 28–31

```
30 Вызывает Variant.SetTypedData(InValue, (uint8)EMovieSceneTimeWarpType::FixedTime - 1)
```

<a id="sym-1470409"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 33 · function

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpFrameRate & InValue)
```

AST · строки 33–36

```
35 Вызывает Variant.SetTypedData(InValue, (uint8)EMovieSceneTimeWarpType::FrameRate - 1)
```

<a id="sym-1470410"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 38 · function

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpLoop & InValue)
```

AST · строки 38–41

```
40 Вызывает Variant.SetTypedData(InValue, (uint8)EMovieSceneTimeWarpType::Loop - 1)
```

<a id="sym-1470411"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 43 · function

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpClamp & InValue)
```

AST · строки 43–46

```
45 Вызывает Variant.SetTypedData(InValue, (uint8)EMovieSceneTimeWarpType::Clamp - 1)
```

<a id="sym-1470412"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 48 · function

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpLoopFloat & InValue)
```

AST · строки 48–51

```
50 Вызывает Variant.SetTypedData(InValue, (uint8)EMovieSceneTimeWarpType::LoopFloat - 1)
```

<a id="sym-1470413"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 53 · function

```
void FMovieSceneTimeWarpVariant::Set(const FMovieSceneTimeWarpClampFloat & InValue)
```

AST · строки 53–56

```
55 Вызывает Variant.SetTypedData(InValue, (uint8)EMovieSceneTimeWarpType::ClampFloat - 1)
```

<a id="sym-1470414"></a>

## FMovieSceneTimeWarpVariant::AsFixedPlayRate

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 58 · function

```
double FMovieSceneTimeWarpVariant::AsFixedPlayRate() const
```

AST · строки 58–62

```
60 Вызывает check(Variant.IsLiteral())
61 Возвращает Variant.GetLiteral()
```

<a id="sym-1470415"></a>

## FMovieSceneTimeWarpVariant::AsFixedPlayRateFloat

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 64 · function

```
float FMovieSceneTimeWarpVariant::AsFixedPlayRateFloat() const
```

AST · строки 64–68

```
66 Вызывает check(Variant.IsLiteral())
67 Возвращает Variant.GetLiteralAsFloat()
```

<a id="sym-1470416"></a>

## FMovieSceneTimeWarpVariant::AsFixedTime

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 70 · function

```
FMovieSceneTimeWarpFixedFrame FMovieSceneTimeWarpVariant::AsFixedTime() const
```

AST · строки 70–74

```
72 Вызывает check(GetType() == EMovieSceneTimeWarpType::FixedTime)
73 Возвращает Variant.UnsafePayloadCast<FMovieSceneTimeWarpFixedFrame>()
```

<a id="sym-1470417"></a>

## FMovieSceneTimeWarpVariant::AsFrameRate

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 76 · function

```
FMovieSceneTimeWarpFrameRate FMovieSceneTimeWarpVariant::AsFrameRate() const
```

AST · строки 76–80

```
78 Вызывает check(GetType() == EMovieSceneTimeWarpType::FrameRate)
79 Возвращает Variant.UnsafePayloadCast<FMovieSceneTimeWarpFrameRate>()
```

<a id="sym-1470418"></a>

## FMovieSceneTimeWarpVariant::AsLoop

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 82 · function

```
FMovieSceneTimeWarpLoop FMovieSceneTimeWarpVariant::AsLoop() const
```

AST · строки 82–86

```
84 Вызывает check(GetType() == EMovieSceneTimeWarpType::Loop)
85 Возвращает Variant.UnsafePayloadCast<FMovieSceneTimeWarpLoop>()
```

<a id="sym-1470419"></a>

## FMovieSceneTimeWarpVariant::AsClamp

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 88 · function

```
FMovieSceneTimeWarpClamp FMovieSceneTimeWarpVariant::AsClamp() const
```

AST · строки 88–92

```
90 Вызывает check(GetType() == EMovieSceneTimeWarpType::Clamp)
91 Возвращает Variant.UnsafePayloadCast<FMovieSceneTimeWarpClamp>()
```

<a id="sym-1470420"></a>

## FMovieSceneTimeWarpVariant::AsLoopFloat

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 94 · function

```
FMovieSceneTimeWarpLoopFloat FMovieSceneTimeWarpVariant::AsLoopFloat() const
```

AST · строки 94–98

```
96 Вызывает check(GetType() == EMovieSceneTimeWarpType::LoopFloat)
97 Возвращает Variant.UnsafePayloadCast<FMovieSceneTimeWarpLoopFloat>()
```

<a id="sym-1470421"></a>

## FMovieSceneTimeWarpVariant::AsClampFloat

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 100 · function

```
FMovieSceneTimeWarpClampFloat FMovieSceneTimeWarpVariant::AsClampFloat() const
```

AST · строки 100–104

```
102 Вызывает check(GetType() == EMovieSceneTimeWarpType::ClampFloat)
103 Возвращает Variant.UnsafePayloadCast<FMovieSceneTimeWarpClampFloat>()
```

<a id="sym-1470422"></a>

## FMovieSceneTimeWarpVariant::AsCustom

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 106 · function

```
UMovieSceneTimeWarpGetter * FMovieSceneTimeWarpVariant::AsCustom() const
```

AST · строки 106–110

```
108 Вызывает check(GetType() == EMovieSceneTimeWarpType::Custom)
109 Возвращает static_cast<UMovieSceneTimeWarpGetter*>(Variant.GetCustomPtr())
```

<a id="sym-1470423"></a>

## FMovieSceneTimeWarpVariant::Set

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 112 · function

```
void FMovieSceneTimeWarpVariant::Set(UMovieSceneTimeWarpGetter * InDynamicValue)
```

Передаёт управление Variant.Set с аргументами InDynamicValue. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает Variant.Set(InDynamicValue)
```

<a id="sym-1470424"></a>

## FMovieSceneTimeWarpVariant::ScaleBy

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 117 · function

```
void FMovieSceneTimeWarpVariant::ScaleBy(double ScaleFactor)
```

AST · строки 117–173

```
119 Выбор ветви — switch(GetType())
121   Ветка EMovieSceneTimeWarpType::FixedPlayRate
123     Объявляет — const double NewPlayRate = AsFixedPlayRate() * ScaleFactor;
125     Вызывает Set(NewPlayRate)
127     Выходит из ближайшего цикла или switch — break;
128   Ветка EMovieSceneTimeWarpType::Custom
129     Если (UMovieSceneTimeWarpGetter* Custom = AsCustom())
131       Вызывает Custom->ScaleBy(ScaleFactor)
133     Выходит из ближайшего цикла или switch — break;
135   Ветка EMovieSceneTimeWarpType::FixedTime
136     Выходит из ближайшего цикла или switch — break;
138   Ветка EMovieSceneTimeWarpType::FrameRate
139     Выходит из ближайшего цикла или switch — break;
141   Ветка EMovieSceneTimeWarpType::Loop
143     Объявляет — FMovieSceneTimeWarpLoop Loop = AsLoop();
144     Записывает в Loop.Duration значение (Loop.Duration * ScaleFactor)
145     Вызывает Set(Loop)
147     Выходит из ближайшего цикла или switch — break;
149   Ветка EMovieSceneTimeWarpType::Clamp
151     Объявляет — FMovieSceneTimeWarpClamp Clamp = AsClamp();
152     Записывает в Clamp.Max значение (Clamp.Max * ScaleFactor)
153     Вызывает Set(Clamp)
155     Выходит из ближайшего цикла или switch — break;
157   Ветка EMovieSceneTimeWarpType::LoopFloat
159     Объявляет — FMovieSceneTimeWarpLoopFloat Loop = AsLoopFloat();
160     Обновляет Loop.Duration операцией *= с ScaleFactor
161     Вызывает Set(Loop)
163     Выходит из ближайшего цикла или switch — break;
165   Ветка EMovieSceneTimeWarpType::ClampFloat
167     Объявляет — FMovieSceneTimeWarpClampFloat Clamp = AsClampFloat();
168     Обновляет Clamp.Max операцией *= с ScaleFactor
169     Вызывает Set(Clamp)
171     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1470425"></a>

## FMovieSceneTimeWarpVariant::RemapTime

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 176 · function

```
FFrameTime FMovieSceneTimeWarpVariant::RemapTime(FFrameTime InTime) const
```

AST · строки 176–210

```
178 Выбор ветви — switch(GetType())
180   Ветка EMovieSceneTimeWarpType::FixedPlayRate
181     Возвращает InTime * AsFixedPlayRate()
183   Ветка EMovieSceneTimeWarpType::Custom
184     Если (UMovieSceneTimeWarpGetter* Custom = AsCustom())
186       Возвращает Custom->RemapTime(InTime)
188     Возвращает InTime
190   Ветка EMovieSceneTimeWarpType::FixedTime
191     Возвращает AsFixedTime().FrameNumber
193   Ветка EMovieSceneTimeWarpType::FrameRate
194     Возвращает ConvertFrameTime(InTime, FFrameRate(1, 1), AsFrameRate().GetFrameRate())
196   Ветка EMovieSceneTimeWarpType::Loop
197     Возвращает AsLoop().LoopTime(InTime)
199   Ветка EMovieSceneTimeWarpType::Clamp
200     Возвращает AsClamp().Clamp(InTime)
202   Ветка EMovieSceneTimeWarpType::LoopFloat
203     Возвращает AsLoopFloat().LoopTime(InTime)
205   Ветка EMovieSceneTimeWarpType::ClampFloat
206     Возвращает AsClampFloat().Clamp(InTime)
209 Возвращает InTime
```

<a id="sym-1470426"></a>

## FMovieSceneTimeWarpVariant::Serialize

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 212 · function

```
bool FMovieSceneTimeWarpVariant::Serialize(FArchive & Ar)
```

AST · строки 212–284

```
214 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
216 Возвращает Variant.SerializeCustom(Ar, [this](FArchive& InAr, uint8& TypeBits, void* DataPtr){ const bool bIsLoading = InAr.GetArchiveState().IsLoading(); EMovieSceneTimeWarpType Type = this->GetType(); InAr << Type; if (bIsLoading) { TypeBits = (uint8)Type - 1; } switch(Type) { case EMovieSceneTimeWarpType::Custom: if (bIsLoading) { UMovieSceneNumericVariantGetter* Custom = nullptr; InAr << Custom; Variant.Set(Custom); } else { UMovieSceneNumericVariantGetter* Custom = this->AsCustom(); InAr << Custom; } break; case EMovieSceneTimeWarpType::FixedTime: FMovieSceneTimeWarpFixedFrame::StaticStruct()->SerializeItem(InAr, DataPtr, nullptr); break; case EMovieSceneTimeWarpType::FrameRate: if (bIsLoading) { FMovieSceneTimeWarpFrameRate* Rate = static_cast<FMovieSceneTimeWarpFrameRate*>(DataPtr); FFrameRate FrameRate; TBaseStructure<FFrameRate>::Get()->SerializeItem(InAr, &FrameRate, nullptr); *Rate = FMovieSceneTimeWarpFrameRate(FrameRate); } else { FMovieSceneTimeWarpFrameRate* Rate = static_cast<FMovieSceneTimeWarpFrameRate*>(DataPtr); FFrameRate FrameRate = Rate->GetFrameRate(); TBaseStructure<FFrameRate>::Get()->SerializeItem(InAr, &FrameRate, nullptr); } break; case EMovieSceneTimeWarpType::Loop: FMovieSceneTimeWarpLoop::StaticStruct()->SerializeItem(InAr, DataPtr, nullptr); break; case EMovieSceneTimeWarpType::Clamp: FMovieSceneTimeWarpClamp::StaticStruct()->SerializeItem(InAr, DataPtr, nullptr); break; case EMovieSceneTimeWarpType::LoopFloat: FMovieSceneTimeWarpLoopFloat::StaticStruct()->SerializeItem(InAr, DataPtr, nullptr); break; case EMovieSceneTimeWarpType::ClampFloat: FMovieSceneTimeWarpClampFloat::StaticStruct()->SerializeItem(InAr, DataPtr, nullptr); break; } })
```

<a id="sym-1470427"></a>

## FMovieSceneTimeWarpVariant::Serialize::__anon7dea4fd30102

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 216 · function

```
FMovieSceneTimeWarpVariant::Serialize::__anon7dea4fd30102(FArchive& InAr, uint8& TypeBits, void* DataPtr)
```

Лямбда AST · строки 216–283

```
216 Захват лямбды — [this]
218 Объявляет — const bool bIsLoading = InAr.GetArchiveState().IsLoading();
220 Объявляет — EMovieSceneTimeWarpType Type = this->GetType();
221 Операция — InAr << Type
223 Если (bIsLoading)
225   Записывает в TypeBits значение (uint8)Type - 1
228 Выбор ветви — switch(Type)
230   Ветка EMovieSceneTimeWarpType::Custom
231     Если (bIsLoading)
233       Объявляет — UMovieSceneNumericVariantGetter* Custom = nullptr;
234       Операция — InAr << Custom
235       Вызывает Variant.Set(Custom)
237     Иначе
239       Объявляет — UMovieSceneNumericVariantGetter* Custom = this->AsCustom();
240       Операция — InAr << Custom
242     Выходит из ближайшего цикла или switch — break;
244   Ветка EMovieSceneTimeWarpType::FixedTime
245     Вызывает FMovieSceneTimeWarpFixedFrame::StaticStruct()->SerializeItem(InAr, DataPtr, nullptr)
246     Выходит из ближайшего цикла или switch — break;
248   Ветка EMovieSceneTimeWarpType::FrameRate
249     Если (bIsLoading)
251       Объявляет — FMovieSceneTimeWarpFrameRate* Rate = static_cast<FMovieSceneTimeWarpFrameRate*>(DataPtr);
253       Объявляет — FFrameRate FrameRate;
254       Вызывает TBaseStructure<FFrameRate>::Get()->SerializeItem(InAr, &FrameRate, nullptr)
256       Записывает в *Rate значение FMovieSceneTimeWarpFrameRate(FrameRate)
258     Иначе
260       Объявляет — FMovieSceneTimeWarpFrameRate* Rate = static_cast<FMovieSceneTimeWarpFrameRate*>(DataPtr);
262       Объявляет — FFrameRate FrameRate = Rate->GetFrameRate();
263       Вызывает TBaseStructure<FFrameRate>::Get()->SerializeItem(InAr, &FrameRate, nullptr)
265     Выходит из ближайшего цикла или switch — break;
267   Ветка EMovieSceneTimeWarpType::Loop
268     Вызывает FMovieSceneTimeWarpLoop::StaticStruct()->SerializeItem(InAr, DataPtr, nullptr)
269     Выходит из ближайшего цикла или switch — break;
271   Ветка EMovieSceneTimeWarpType::Clamp
272     Вызывает FMovieSceneTimeWarpClamp::StaticStruct()->SerializeItem(InAr, DataPtr, nullptr)
273     Выходит из ближайшего цикла или switch — break;
275   Ветка EMovieSceneTimeWarpType::LoopFloat
276     Вызывает FMovieSceneTimeWarpLoopFloat::StaticStruct()->SerializeItem(InAr, DataPtr, nullptr)
277     Выходит из ближайшего цикла или switch — break;
279   Ветка EMovieSceneTimeWarpType::ClampFloat
280     Вызывает FMovieSceneTimeWarpClampFloat::StaticStruct()->SerializeItem(InAr, DataPtr, nullptr)
281     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1470428"></a>

## FMovieSceneTimeWarpVariant::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 286 · function

```
bool FMovieSceneTimeWarpVariant::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 286–357

```
288 Если (Tag.Type == NAME_DoubleProperty)
290   Объявляет — double Value = 0.0;
291   Операция — Slot << Value
292   Вызывает Set(Value)
293   Возвращает true
295 Если (Tag.Type == NAME_FloatProperty)
297   Объявляет — float Value = 0.f;
298   Операция — Slot << Value
299   Вызывает Set(Value)
300   Возвращает true
305 Если (Tag.Type == NAME_ByteProperty)
307   Объявляет — int32 Value = 0;
308   Операция — Slot << Value
309   Вызывает Set(Value)
310   Возвращает true
312 Если (Tag.Type == NAME_Int32Property || Tag.Type == NAME_IntProperty)
314   Объявляет — int32 Value = 0;
315   Операция — Slot << Value
316   Вызывает Set(Value)
317   Возвращает true
319 Если (Tag.Type == NAME_Int16Property)
321   Объявляет — int16 Value = 0;
322   Операция — Slot << Value
323   Вызывает Set(Value)
324   Возвращает true
326 Если (Tag.Type == NAME_Int8Property)
328   Объявляет — int8 Value = 0;
329   Операция — Slot << Value
330   Вызывает Set(Value)
331   Возвращает true
334 Если (Tag.Type == NAME_UInt32Property)
336   Объявляет — uint32 Value = 0;
337   Операция — Slot << Value
338   Вызывает Set(Value)
339   Возвращает true
341 Если (Tag.Type == NAME_UInt16Property)
343   Объявляет — uint16 Value = 0;
344   Операция — Slot << Value
345   Вызывает Set(Value)
346   Возвращает true
348 Если (Tag.Type == NAME_ByteProperty)
350   Объявляет — uint8 Value = 0;
351   Операция — Slot << Value
352   Вызывает Set(Value)
353   Возвращает true
356 Возвращает false
```

<a id="sym-1470429"></a>

## FMovieSceneTimeWarpVariant::ExportTextItem

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 359 · function

```
bool FMovieSceneTimeWarpVariant::ExportTextItem(FString & ValueStr,const FMovieSceneTimeWarpVariant & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 359–425

```
361 Объявляет — EMovieSceneTimeWarpType Type = this->GetType();
362 Обновляет ValueStr операцией += с UEnum::GetValueAsString(Type)
364 Выбор ветви — switch(Type)
366   Ветка EMovieSceneTimeWarpType::FixedPlayRate
368     Объявляет — FMovieSceneFixedPlayRateStruct Struct = {this->AsFixedPlayRate()};
369     Вызывает FMovieSceneFixedPlayRateStruct::StaticStruct()->ExportText(ValueStr, &Struct, nullptr, Parent, PortFlags, ExportRootScope)
370     Возвращает true
373   Ветка EMovieSceneTimeWarpType::Custom
375     Объявляет — FMovieSceneCustomTimeWarpGetterStruct Struct = {this->AsCustom()};
376     Вызывает FMovieSceneCustomTimeWarpGetterStruct::StaticStruct()->ExportText(ValueStr, &Struct, nullptr, Parent, PortFlags, ExportRootScope)
377     Возвращает true
380   Ветка EMovieSceneTimeWarpType::FixedTime
382     Объявляет — FMovieSceneTimeWarpFixedFrame Struct = this->AsFixedTime();
383     Вызывает FMovieSceneTimeWarpFixedFrame::StaticStruct()->ExportText(ValueStr, &Struct, nullptr, Parent, PortFlags, ExportRootScope)
384     Возвращает true
387   Ветка EMovieSceneTimeWarpType::FrameRate
389     Объявляет — FMovieSceneTimeWarpFrameRate Struct = this->AsFrameRate();
390     Вызывает FMovieSceneTimeWarpFrameRate::StaticStruct()->ExportText(ValueStr, &Struct, nullptr, Parent, PortFlags, ExportRootScope)
391     Возвращает true
394   Ветка EMovieSceneTimeWarpType::Loop
396     Объявляет — FMovieSceneTimeWarpLoop Struct = this->AsLoop();
397     Вызывает FMovieSceneTimeWarpLoop::StaticStruct()->ExportText(ValueStr, &Struct, nullptr, Parent, PortFlags, ExportRootScope)
398     Возвращает true
401   Ветка EMovieSceneTimeWarpType::Clamp
403     Объявляет — FMovieSceneTimeWarpClamp Struct = this->AsClamp();
404     Вызывает FMovieSceneTimeWarpClamp::StaticStruct()->ExportText(ValueStr, &Struct, nullptr, Parent, PortFlags, ExportRootScope)
405     Возвращает true
408   Ветка EMovieSceneTimeWarpType::LoopFloat
410     Объявляет — FMovieSceneTimeWarpLoopFloat Struct = this->AsLoopFloat();
411     Вызывает FMovieSceneTimeWarpLoopFloat::StaticStruct()->ExportText(ValueStr, &Struct, nullptr, Parent, PortFlags, ExportRootScope)
412     Возвращает true
415   Ветка EMovieSceneTimeWarpType::ClampFloat
417     Объявляет — FMovieSceneTimeWarpClampFloat Struct = this->AsClampFloat();
418     Вызывает FMovieSceneTimeWarpClampFloat::StaticStruct()->ExportText(ValueStr, &Struct, nullptr, Parent, PortFlags, ExportRootScope)
419     Возвращает true
421   Ветка default
422     Вызывает ensureMsgf(false, TEXT("Unimplemented type found when exporting text!"))
423     Возвращает false
```

<a id="sym-1470430"></a>

## FMovieSceneTimeWarpVariant::ImportTextItem

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 427 · function

```
bool FMovieSceneTimeWarpVariant::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 427–578

```
429 Объявляет — FNameBuilder TypeEnumEntry;
431 Объявляет — TStringView<TCHAR> EnumToken = TEXTVIEW("EMovieSceneTimeWarpType::");
432 Если (FCString::Strncmp(EnumToken.GetData(), Buffer, EnumToken.Len()) != 0)
434   Возвращает false
437 Обновляет Buffer операцией += с EnumToken.Len()
438 Обновляет TypeEnumEntry операцией += с EnumToken
439 Если (const TCHAR* TypeNameEnd = FPropertyHelpers::ReadToken(Buffer, TypeEnumEntry))
441   Записывает в Buffer значение TypeNameEnd
443 Иначе
445   Возвращает false
448 Объявляет — FName EnumEntryName(TypeEnumEntry.ToView(), FNAME_Find);
449 Если (EnumEntryName.IsNone())
451   Возвращает false
454 Объявляет — UEnum* Enum = StaticEnum<EMovieSceneTimeWarpType>();
455 Вызывает check(Enum)
457 Объявляет — const int64 EnumValue = Enum->GetValueByName(EnumEntryName);
458 Если (EnumValue == INDEX_NONE)
460   Возвращает false
463 Объявляет — EMovieSceneTimeWarpType NewType = (EMovieSceneTimeWarpType)EnumValue;
465 Выбор ветви — switch(NewType)
467   Ветка EMovieSceneTimeWarpType::FixedPlayRate
469     Объявляет — FMovieSceneFixedPlayRateStruct Struct;
470     Если (const TCHAR* Result = FMovieSceneFixedPlayRateStruct::StaticStruct()->ImportText(Buffer, &Struct, Parent, PortFlags, ErrorText, []{ return FMovieSceneFixedPlayRateStruct::StaticStruct()->GetName(); }))
472       Записывает в Buffer значение Result
473       Вызывает Set(Struct.PlayRate)
474       Возвращает true
476     Возвращает false
479   Ветка EMovieSceneTimeWarpType::Custom
481     Объявляет — FMovieSceneCustomTimeWarpGetterStruct Struct;
482     Если (const TCHAR* Result = FMovieSceneCustomTimeWarpGetterStruct::StaticStruct()->ImportText(Buffer, &Struct, Parent, PortFlags, ErrorText, []{ return FMovieSceneCustomTimeWarpGetterStruct::StaticStruct()->GetName(); }))
484       Записывает в Buffer значение Result
490       Объявляет — UMovieSceneTimeWarpGetter* Getter = Struct.Object;
491       Если (Getter && Parent)
493         Объявляет — UObject* GetterOuter = Parent->GetTypedOuter<UMovieSceneSequence>();
494         Записывает в Getter значение DuplicateObject(Getter, GetterOuter ? GetterOuter : Parent)
497       Вызывает Set(Getter)
498       Возвращает true
500     Возвращает false
503   Ветка EMovieSceneTimeWarpType::FixedTime
505     Объявляет — FMovieSceneTimeWarpFixedFrame Struct;
506     Если (const TCHAR* Result = FMovieSceneTimeWarpFixedFrame::StaticStruct()->ImportText(Buffer, &Struct, Parent, PortFlags, ErrorText, []{ return FMovieSceneTimeWarpFixedFrame::StaticStruct()->GetName(); }))
508       Записывает в Buffer значение Result
509       Вызывает Set(Struct)
510       Возвращает true
512     Возвращает false
515   Ветка EMovieSceneTimeWarpType::FrameRate
517     Объявляет — FMovieSceneTimeWarpFrameRate Struct;
518     Если (const TCHAR* Result = FMovieSceneTimeWarpFrameRate::StaticStruct()->ImportText(Buffer, &Struct, Parent, PortFlags, ErrorText, []{ return FMovieSceneTimeWarpFrameRate::StaticStruct()->GetName(); }))
520       Записывает в Buffer значение Result
521       Вызывает Set(Struct)
522       Возвращает true
524     Возвращает false
527   Ветка EMovieSceneTimeWarpType::Loop
529     Объявляет — FMovieSceneTimeWarpLoop Struct;
530     Если (const TCHAR* Result = FMovieSceneTimeWarpLoop::StaticStruct()->ImportText(Buffer, &Struct, Parent, PortFlags, ErrorText, []{ return FMovieSceneTimeWarpLoop::StaticStruct()->GetName(); }))
532       Записывает в Buffer значение Result
533       Вызывает Set(Struct)
534       Возвращает true
536     Возвращает false
539   Ветка EMovieSceneTimeWarpType::Clamp
541     Объявляет — FMovieSceneTimeWarpClamp Struct;
542     Если (const TCHAR* Result = FMovieSceneTimeWarpClamp::StaticStruct()->ImportText(Buffer, &Struct, Parent, PortFlags, ErrorText, []{ return FMovieSceneTimeWarpClamp::StaticStruct()->GetName(); }))
544       Записывает в Buffer значение Result
545       Вызывает Set(Struct)
546       Возвращает true
548     Возвращает false
551   Ветка EMovieSceneTimeWarpType::LoopFloat
553     Объявляет — FMovieSceneTimeWarpLoopFloat Struct;
554     Если (const TCHAR* Result = FMovieSceneTimeWarpLoopFloat::StaticStruct()->ImportText(Buffer, &Struct, Parent, PortFlags, ErrorText, []{ return FMovieSceneTimeWarpLoopFloat::StaticStruct()->GetName(); }))
556       Записывает в Buffer значение Result
557       Вызывает Set(Struct)
558       Возвращает true
560     Возвращает false
563   Ветка EMovieSceneTimeWarpType::ClampFloat
565     Объявляет — FMovieSceneTimeWarpClampFloat Struct;
566     Если (const TCHAR* Result = FMovieSceneTimeWarpClampFloat::StaticStruct()->ImportText(Buffer, &Struct, Parent, PortFlags, ErrorText, []{ return FMovieSceneTimeWarpClampFloat::StaticStruct()->GetName(); }))
568       Записывает в Buffer значение Result
569       Вызывает Set(Struct)
570       Возвращает true
572     Возвращает false
574   Ветка default
575     Вызывает ensureMsgf(false, TEXT("Unimplemented type found when importing text!"))
576     Возвращает false
```

<a id="sym-1470431"></a>

## FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30202

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 470 · function

```
FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30202
```

Лямбда AST · строки 470–470

```
470 Захват лямбды — []
470 Возвращает FMovieSceneFixedPlayRateStruct::StaticStruct()->GetName()
```

<a id="sym-1470432"></a>

## FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30302

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 482 · function

```
FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30302
```

Лямбда AST · строки 482–482

```
482 Захват лямбды — []
482 Возвращает FMovieSceneCustomTimeWarpGetterStruct::StaticStruct()->GetName()
```

<a id="sym-1470433"></a>

## FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30402

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 506 · function

```
FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30402
```

Лямбда AST · строки 506–506

```
506 Захват лямбды — []
506 Возвращает FMovieSceneTimeWarpFixedFrame::StaticStruct()->GetName()
```

<a id="sym-1470434"></a>

## FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30502

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 518 · function

```
FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30502
```

Лямбда AST · строки 518–518

```
518 Захват лямбды — []
518 Возвращает FMovieSceneTimeWarpFrameRate::StaticStruct()->GetName()
```

<a id="sym-1470435"></a>

## FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30602

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 530 · function

```
FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30602
```

Лямбда AST · строки 530–530

```
530 Захват лямбды — []
530 Возвращает FMovieSceneTimeWarpLoop::StaticStruct()->GetName()
```

<a id="sym-1470436"></a>

## FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30702

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 542 · function

```
FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30702
```

Лямбда AST · строки 542–542

```
542 Захват лямбды — []
542 Возвращает FMovieSceneTimeWarpClamp::StaticStruct()->GetName()
```

<a id="sym-1470437"></a>

## FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30802

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 554 · function

```
FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30802
```

Лямбда AST · строки 554–554

```
554 Захват лямбды — []
554 Возвращает FMovieSceneTimeWarpLoopFloat::StaticStruct()->GetName()
```

<a id="sym-1470438"></a>

## FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30902

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariant.cpp, строка 566 · function

```
FMovieSceneTimeWarpVariant::ImportTextItem::__anon7dea4fd30902
```

Лямбда AST · строки 566–566

```
566 Захват лямбды — []
566 Возвращает FMovieSceneTimeWarpClampFloat::StaticStruct()->GetName()
```

<a id="sym-1470439"></a>

## FMovieSceneTimeWarpLoop::LoopTime

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 18 · function

```
FFrameTime FMovieSceneTimeWarpLoop::LoopTime(FFrameTime InTime) const
```

AST · строки 18–22

```
20 Объявляет — int32 Unused;
21 Возвращает LoopTime(InTime, Unused)
```

<a id="sym-1470440"></a>

## FMovieSceneTimeWarpLoop::LoopTime

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 24 · function

```
FFrameTime FMovieSceneTimeWarpLoop::LoopTime(FFrameTime InTime,int32 & OutLoop) const
```

AST · строки 24–40

```
26 Объявляет — const int32 Frame = InTime.FrameNumber.Value;
27 Объявляет — const int32 Dur = Duration.Value;
31 Объявляет — const uint32 FrameAsBits = *reinterpret_cast<const uint32*>(&Frame);
32 Объявляет — const uint32 SignAsBits = (FrameAsBits&0x80000000)>>31;
33 Объявляет — const int32 Sign = -static_cast<int32>(SignAsBits);
35 Записывает в OutLoop значение Frame / Dur + Sign
38 Записывает в InTime.FrameNumber значение Frame - Dur*OutLoop
39 Возвращает InTime
```

<a id="sym-1470441"></a>

## FMovieSceneTimeWarpLoop::ComputeTraversedHull

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 42 · function

```
TRange<FFrameTime> FMovieSceneTimeWarpLoop::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

AST · строки 42–92

```
44 Объявляет — int32 StartLoop = 0;
45 Объявляет — int32 EndLoop = 0;
47 Объявляет — TRangeBound<FFrameTime> LoopStart = TRangeBound<FFrameTime>::Inclusive(0);
48 Объявляет — TRangeBound<FFrameTime> LoopEnd = TRangeBound<FFrameTime>::Exclusive(Duration);
50 Если (Range.IsEmpty())
53   Возвращает TRange<FFrameTime>(0, 0)
55 Иначе
55   Если (Range.GetLowerBound().IsOpen() || Range.GetUpperBound().IsOpen())
57     Возвращает TRange<FFrameTime>(LoopStart, LoopEnd)
60 Объявляет — TRangeBound<FFrameTime> WarpedStart = Range.GetLowerBound();
61 Объявляет — TRangeBound<FFrameTime> WarpedEnd = Range.GetUpperBound();
63 Вызывает WarpedStart.SetValue(LoopTime(WarpedStart.GetValue(), StartLoop))
64 Вызывает WarpedEnd.SetValue(LoopTime(WarpedEnd.GetValue(), EndLoop))
67 Если (WarpedEnd.GetValue() == 0 && WarpedEnd.IsExclusive())
69   Операция — --EndLoop
70   Записывает в WarpedEnd значение LoopEnd
73 Если (StartLoop == EndLoop)
75   Возвращает TRange<FFrameTime>(WarpedStart, WarpedEnd)
78 Объявляет — const int32 NumCompleteLoops = EndLoop - StartLoop - 1;
79 Если (NumCompleteLoops >= 1)
81   Возвращает TRange<FFrameTime>(LoopStart, LoopEnd)
85 Если (WarpedEnd.GetValue() > WarpedStart.GetValue())
87   Возвращает TRange<FFrameTime>(LoopStart, LoopEnd)
91 Возвращает TRange<FFrameTime>(LoopStart, WarpedEnd)
```

<a id="sym-1470442"></a>

## FMovieSceneTimeWarpLoop::InverseRemapTimeCycled

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 94 · function

```
TOptional<FFrameTime> FMovieSceneTimeWarpLoop::InverseRemapTimeCycled(FFrameTime InValue,FFrameTime InTimeHint,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

AST · строки 94–111

```
96 Если ((InValue.FrameNumber >= 0 && InValue.FrameNumber < Duration) || EnumHasAnyFlags(Params.Flags, UE::MovieScene::EInverseEvaluateFlags::Cycle))
99   Объявляет — int32 HintCycle = 0;
100   Объявляет — FFrameTime LoopedHint = LoopTime(InTimeHint, HintCycle);
102   Объявляет — FFrameTime Difference(InValue - LoopedHint);
103   Объявляет — int32 DifferenceCycle = 0;
104   Объявляет — FFrameTime LoopedDiff = LoopTime(Difference, DifferenceCycle);
106   Объявляет — const int32 Length = Duration.Value;
108   Возвращает Length*HintCycle + Length*DifferenceCycle + LoopedHint + LoopedDiff
110 Возвращает TOptional<FFrameTime>()
```

<a id="sym-1470443"></a>

## FMovieSceneTimeWarpLoop::InverseRemapTimeWithinRange

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 113 · function

```
bool FMovieSceneTimeWarpLoop::InverseRemapTimeWithinRange(FFrameTime InTime,FFrameTime RangeStart,FFrameTime RangeEnd,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

AST · строки 113–164

```
115 Объявляет — int32 Length = Duration.Value;
117 Объявляет — int32 InputLoop = 0;
118 Объявляет — int32 StartLoop = 0;
119 Объявляет — int32 EndLoop = 0;
121 Объявляет — FFrameTime LoopedInput = LoopTime(InTime, InputLoop);
122 Объявляет — FFrameTime StartTime = LoopTime(RangeStart, StartLoop);
123 Объявляет — FFrameTime EndTime = LoopTime(RangeEnd, EndLoop);
125 Если (StartLoop > EndLoop || (StartLoop == EndLoop && EndTime < StartTime) )
127   Вызывает Swap(StartLoop, EndLoop)
128   Вызывает Swap(StartTime, EndTime)
131 Объявляет — int32 LoopIndex = InputLoop;
132 Объявляет — FFrameTime Result = LoopedInput + FFrameTime(Length*LoopIndex);
135 Если (InputLoop != StartLoop || LoopedInput >= StartTime)
137   Если (!VisitorCallback(Result))
139     Возвращает false
143 Операция — ++LoopIndex
144 Цикл — for ( ; LoopIndex < EndLoop; ++LoopIndex)
146   Обновляет Result операцией += с FFrameTime(Length)
147   Если (!VisitorCallback(Result))
149     Возвращает false
154 Если (EndLoop != StartLoop && LoopedInput < EndTime)
156   Обновляет Result операцией += с FFrameTime(Length)
157   Если (!VisitorCallback(Result))
159     Возвращает false
163 Возвращает true
```

<a id="sym-1470444"></a>

## FMovieSceneTimeWarpLoop::ExtractBoundariesWithinRange

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 166 · function

```
bool FMovieSceneTimeWarpLoop::ExtractBoundariesWithinRange(const TRange<FFrameTime> & Range,const TFunctionRef<bool (FFrameTime)> & InVisitor) const
```

AST · строки 166–191

```
168 Объявляет — const int32 Start = Range.GetLowerBound().IsClosed() ? Range.GetLowerBoundValue().FrameNumber.Value : MIN_int32;
169 Объявляет — const int32 End = Range.GetUpperBound().IsClosed() ? Range.GetUpperBoundValue().FrameNumber.Value : MAX_int32;
171 Объявляет — int32 LoopIndex = 0;
172 Объявляет — int32 EndLoop = 0;
174 Вызывает LoopTime(Start, LoopIndex)
175 Вызывает LoopTime(End, EndLoop)
177 Цикл — for ( ; LoopIndex <= EndLoop; ++LoopIndex)
179   Объявляет — FFrameTime StartResult = FFrameTime(Duration*LoopIndex);
181   Если (StartResult.FrameNumber.Value >= Start)
183     Если (!InVisitor(StartResult))
185       Возвращает false
190 Возвращает true
```

<a id="sym-1470445"></a>

## FMovieSceneTimeWarpClamp::Clamp

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 193 · function

```
FFrameTime FMovieSceneTimeWarpClamp::Clamp(FFrameTime InTime) const
```

AST · строки 193–204

```
195 Если (InTime < 0)
197   Возвращает FFrameTime(0)
199 Если (InTime > Max)
201   Возвращает Max
203 Возвращает InTime
```

<a id="sym-1470446"></a>

## FMovieSceneTimeWarpClamp::ComputeTraversedHull

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 206 · function

```
TRange<FFrameTime> FMovieSceneTimeWarpClamp::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

AST · строки 206–218

```
208 Объявляет — TRange<FFrameTime> Result = Range;
209 Если (!Range.GetLowerBound().IsOpen())
211   Вызывает Result.SetLowerBoundValue(Clamp(Range.GetLowerBoundValue()))
213 Если (!Range.GetUpperBound().IsOpen())
215   Вызывает Result.SetUpperBoundValue(Clamp(Range.GetUpperBoundValue()))
217 Возвращает Result
```

<a id="sym-1470447"></a>

## FMovieSceneTimeWarpLoopFloat::LoopTime

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 221 · function

```
FFrameTime FMovieSceneTimeWarpLoopFloat::LoopTime(FFrameTime InTime) const
```

AST · строки 221–225

```
223 Объявляет — int32 Unused;
224 Возвращает LoopTime(InTime, Unused)
```

<a id="sym-1470448"></a>

## FMovieSceneTimeWarpLoopFloat::LoopTime

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 227 · function

```
FFrameTime FMovieSceneTimeWarpLoopFloat::LoopTime(FFrameTime InTime,int32 & OutLoop) const
```

AST · строки 227–233

```
229 Объявляет — const double Time = InTime.AsDecimal();
231 Записывает в OutLoop значение FMath::FloorToInt(Time / Duration)
232 Возвращает FFrameTime::FromDecimal(Time - Duration*OutLoop)
```

<a id="sym-1470449"></a>

## FMovieSceneTimeWarpLoopFloat::ComputeTraversedHull

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 235 · function

```
TRange<FFrameTime> FMovieSceneTimeWarpLoopFloat::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

AST · строки 235–273

```
237 Объявляет — int32 StartLoop = 0;
238 Объявляет — int32 EndLoop = 0;
240 Объявляет — FFrameTime LoopStart = 0;
241 Объявляет — FFrameTime LoopEnd = FFrameTime::FromDecimal(Duration);
243 Если (Range.GetLowerBound().IsOpen() || Range.GetUpperBound().IsOpen())
245   Возвращает TRange<FFrameTime>(LoopStart, LoopEnd)
248 Объявляет — const FFrameTime WarpedStart = LoopTime(Range.GetLowerBoundValue(), StartLoop);
249 Объявляет — const FFrameTime WarpedEnd = LoopTime(Range.GetUpperBoundValue(), EndLoop);
251 Если (StartLoop == EndLoop)
253   Объявляет — TRange<FFrameTime> Result = Range;
254   Вызывает Result.SetLowerBoundValue(WarpedStart)
255   Вызывает Result.SetUpperBoundValue(WarpedEnd)
256   Возвращает Result
259 Объявляет — const int32 NumCompleteLoops = EndLoop - StartLoop - 1;
260 Если (NumCompleteLoops >= 1)
262   Возвращает TRange<FFrameTime>(LoopStart, LoopEnd)
266 Если (WarpedEnd > WarpedStart)
268   Возвращает TRange<FFrameTime>(LoopStart, LoopEnd)
272 Возвращает TRange<FFrameTime>(LoopStart, WarpedEnd)
```

<a id="sym-1470450"></a>

## FMovieSceneTimeWarpLoopFloat::InverseRemapTimeCycled

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 275 · function

```
TOptional<FFrameTime> FMovieSceneTimeWarpLoopFloat::InverseRemapTimeCycled(FFrameTime InValue,FFrameTime InTimeHint,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

AST · строки 275–287

```
277 Если (InValue.FrameNumber >= 0 && InValue <= FFrameTime::FromDecimal(Duration))
279   Объявляет — int32 HintCycle = 0;
280   Вызывает LoopTime(InTimeHint, HintCycle)
283   Объявляет — double Result = FMath::Fmod(InValue.AsDecimal(), Duration) + Duration*HintCycle;
284   Возвращает FFrameTime::FromDecimal(Result)
286 Возвращает TOptional<FFrameTime>()
```

<a id="sym-1470451"></a>

## FMovieSceneTimeWarpLoopFloat::InverseRemapTimeWithinRange

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 289 · function

```
bool FMovieSceneTimeWarpLoopFloat::InverseRemapTimeWithinRange(FFrameTime InTime,FFrameTime RangeStart,FFrameTime RangeEnd,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

AST · строки 289–336

```
291 Вызывает ensure(RangeStart < RangeEnd)
293 Объявляет — FFrameTime Length = FFrameTime::FromDecimal(Duration);
295 Объявляет — int32 InputLoop = 0;
296 Объявляет — int32 StartLoop = 0;
297 Объявляет — int32 EndLoop = 0;
299 Объявляет — FFrameTime LoopedInput = LoopTime(InTime, InputLoop);
300 Объявляет — FFrameTime StartTime = LoopTime(RangeStart, StartLoop);
301 Объявляет — FFrameTime EndTime = LoopTime(RangeEnd, EndLoop);
303 Объявляет — int32 LoopIndex = InputLoop;
304 Объявляет — FFrameTime Result = LoopedInput + Length*LoopIndex;
307 Если (InputLoop != StartLoop || LoopedInput >= StartTime)
309   Если (!VisitorCallback(Result))
311     Возвращает false
315 Операция — ++LoopIndex
316 Цикл — for ( ; LoopIndex < EndLoop; ++LoopIndex)
318   Обновляет Result операцией += с Length
319   Если (!VisitorCallback(Result))
321     Возвращает false
326 Если (EndLoop != StartLoop && LoopedInput < EndTime)
328   Обновляет Result операцией += с Length
329   Если (!VisitorCallback(Result))
331     Возвращает false
335 Возвращает true
```

<a id="sym-1470452"></a>

## FMovieSceneTimeWarpLoopFloat::ExtractBoundariesWithinRange

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 338 · function

```
bool FMovieSceneTimeWarpLoopFloat::ExtractBoundariesWithinRange(const TRange<FFrameTime> & Range,const TFunctionRef<bool (FFrameTime)> & InVisitor) const
```

AST · строки 338–359

```
340 Объявляет — const double Start = Range.GetLowerBound().IsClosed() ? Range.GetLowerBoundValue().AsDecimal() : double(MIN_int32);
341 Объявляет — const double End = Range.GetUpperBound().IsClosed() ? Range.GetUpperBoundValue().AsDecimal() : double(MAX_int32);
343 Объявляет — int32 LoopIndex = FMath::FloorToInt(Start / Duration);
344 Объявляет — int32 EndLoop = FMath::FloorToInt(End / Duration);
346 Цикл — for (; LoopIndex <= EndLoop; ++LoopIndex)
348   Объявляет — const double Result = Duration*LoopIndex;
349   Если (Result >= Start)
351     Если (!InVisitor(FFrameTime::FromDecimal(Result)))
353       Возвращает false
358 Возвращает true
```

<a id="sym-1470453"></a>

## FMovieSceneTimeWarpClampFloat::Clamp

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 361 · function

```
FFrameTime FMovieSceneTimeWarpClampFloat::Clamp(FFrameTime InTime) const
```

AST · строки 361–372

```
363 Если (InTime < 0)
365   Возвращает FFrameTime(0)
367 Если (InTime.AsDecimal() > Max)
369   Возвращает FFrameTime::FromDecimal(Max)
371 Возвращает InTime
```

<a id="sym-1470454"></a>

## FMovieSceneTimeWarpClampFloat::ComputeTraversedHull

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 374 · function

```
TRange<FFrameTime> FMovieSceneTimeWarpClampFloat::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

AST · строки 374–386

```
376 Объявляет — TRange<FFrameTime> Result = Range;
377 Если (!Range.GetLowerBound().IsOpen())
379   Вызывает Result.SetLowerBoundValue(Clamp(Range.GetLowerBoundValue()))
381 Если (!Range.GetUpperBound().IsOpen())
383   Вызывает Result.SetUpperBoundValue(Clamp(Range.GetUpperBoundValue()))
385 Возвращает Result
```

<a id="sym-1470455"></a>

## FMovieSceneTimeWarpFrameRate::FMovieSceneTimeWarpFrameRate

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 388 · function

```
FMovieSceneTimeWarpFrameRate::FMovieSceneTimeWarpFrameRate()
```

AST · строки 388–390

```
389 Инициализирует — : FMovieSceneTimeWarpFrameRate(FFrameRate())
390 Пустое тело функции.
```

<a id="sym-1470456"></a>

## FMovieSceneTimeWarpFrameRate::FMovieSceneTimeWarpFrameRate

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 392 · function

```
FMovieSceneTimeWarpFrameRate::FMovieSceneTimeWarpFrameRate(FFrameRate InRate)
```

AST · строки 392–412

```
394 Объявляет — constexpr int32 SignBit32 = 0x80000000;
395 Объявляет — constexpr int32 SignBit24 = 0x00800000;
396 Объявляет — constexpr int32 InvalidBits = 0x7F800000;
398 Объявляет — int32 Numerator = InRate.Numerator;
399 Объявляет — int32 Denominator = InRate.Denominator;
402 Вызывает ensureMsgf((Numerator & InvalidBits) == 0, TEXT("Found invalid numerator: %d, in frame rate: %s"), Numerator, *InRate.ToPrettyText().ToString())
403 Вызывает ensureMsgf((Denominator & InvalidBits) == 0, TEXT("Found invalid denominator: %d, in frame rate: %s"), Denominator, *InRate.ToPrettyText().ToString())
406 Обновляет Numerator операцией |= с ( (Numerator & SignBit32) >> 8 )
407 Обновляет Denominator операцией |= с ( (Denominator & SignBit32) >> 8 )
410 Вызывает FMemory::Memcpy(FrameRateNumerator, &Numerator, sizeof(FrameRateNumerator))
411 Вызывает FMemory::Memcpy(FrameRateDenominator, &Denominator, sizeof(FrameRateDenominator))
```

<a id="sym-1470457"></a>

## FMovieSceneTimeWarpFrameRate::GetFrameRate

Source/Runtime/MovieScene/Private/Variants/MovieSceneTimeWarpVariantPayloads.cpp, строка 414 · function

```
FFrameRate FMovieSceneTimeWarpFrameRate::GetFrameRate() const
```

AST · строки 414–430

```
416 Объявляет — constexpr int32 SignBit24 = 0x00800000;
418 Объявляет — int32 Numerator = 0;
419 Объявляет — int32 Denominator = 0;
422 Вызывает FMemory::Memcpy(&Numerator, FrameRateNumerator, sizeof(FrameRateNumerator))
423 Вызывает FMemory::Memcpy(&Denominator, FrameRateDenominator, sizeof(FrameRateDenominator))
426 Записывает в Numerator значение ((Numerator & SignBit24) << 8) | (Numerator & ~SignBit24)
427 Записывает в Denominator значение ((Denominator & SignBit24) << 8) | (Denominator & ~SignBit24)
429 Возвращает FFrameRate(Numerator, Denominator)
```

<a id="sym-1470458"></a>

## FActorForWorldTransforms::FActorForWorldTransforms

Source/Runtime/MovieScene/Public/ActorForWorldTransforms.h, строка 15 · function

```
FActorForWorldTransforms::FActorForWorldTransforms()
```

AST · строки 15–15

```
15 Инициализирует — : Actor(nullptr), Component(nullptr), SocketName(NAME_None)
15 Пустое тело функции.
```

<a id="sym-1470459"></a>

## FActorForWorldTransforms::operator ==

Source/Runtime/MovieScene/Public/ActorForWorldTransforms.h, строка 26 · function

```
bool FActorForWorldTransforms::operator ==(const FActorForWorldTransforms & Other) const
```

AST · строки 26–46

```
28 Если (Actor == Other.Actor)
30   Если (Component.IsValid())
32     Если (Component == Other.Component)
34       Если (SocketName == Other.SocketName)
36         Возвращает true
40   Иначе
40     Если (Other.Component.IsValid() == false)
42       Возвращает true
45 Возвращает false
```

<a id="sym-1470460"></a>

## UMovieSceneCustomBinding::GetBaseEnginePriority

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 71 · function

```
int32 UMovieSceneCustomBinding::GetBaseEnginePriority()
```

AST · строки 71–71

```
71 Возвращает BaseEnginePriority
```

<a id="sym-1470461"></a>

## UMovieSceneCustomBinding::GetBaseCustomPriority

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 74 · function

```
int32 UMovieSceneCustomBinding::GetBaseCustomPriority()
```

AST · строки 74–74

```
74 Возвращает BaseCustomPriority
```

<a id="sym-1470462"></a>

## UMovieSceneCustomBinding::ResolveBinding

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 79 · prototype

```
FMovieSceneBindingResolveResult UMovieSceneCustomBinding::ResolveBinding(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

Явное объявление · строки 79–79

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1470463"></a>

## UMovieSceneCustomBinding::WillSpawnObject

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 82 · function

```
bool UMovieSceneCustomBinding::WillSpawnObject(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-1470464"></a>

## UMovieSceneCustomBinding::GetCustomBindingPriority

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 89 · function

```
int32 UMovieSceneCustomBinding::GetCustomBindingPriority() const
```

AST · строки 89–89

```
89 Возвращает BaseEnginePriority
```

<a id="sym-1470465"></a>

## UMovieSceneCustomBinding::SupportsBindingCreationFromObject

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 95 · prototype

```
bool UMovieSceneCustomBinding::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

Явное объявление · строки 95–95

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1470466"></a>

## UMovieSceneCustomBinding::CreateNewCustomBinding

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 103 · prototype

```
UMovieSceneCustomBinding * UMovieSceneCustomBinding::CreateNewCustomBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

Явное объявление · строки 103–103

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1470467"></a>

## UMovieSceneCustomBinding::GetDesiredBindingName

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 108 · function

```
FString UMovieSceneCustomBinding::GetDesiredBindingName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает FString()
```

<a id="sym-1470468"></a>

## UMovieSceneCustomBinding::AsSpawnable

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 114 · function

```
const UMovieSceneSpawnableBindingBase * UMovieSceneCustomBinding::AsSpawnable(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 114–114

```
114 Возвращает nullptr
```

<a id="sym-1470469"></a>

## UMovieSceneCustomBinding::AsSpawnable

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 120 · function

```
UMovieSceneSpawnableBindingBase * UMovieSceneCustomBinding::AsSpawnable(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 120–120

```
120 Возвращает const_cast<UMovieSceneSpawnableBindingBase*>(const_cast<const UMovieSceneCustomBinding*>(this)->AsSpawnable(SharedPlaybackState))
```

<a id="sym-1470470"></a>

## UMovieSceneCustomBinding::GetBoundObjectClass

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 126 · prototype

```
UClass * UMovieSceneCustomBinding::GetBoundObjectClass() const
```

Явное объявление · строки 126–126

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1470471"></a>

## UMovieSceneCustomBinding::SetupDefaults

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 134 · function

```
void UMovieSceneCustomBinding::SetupDefaults(UObject * SpawnedObject,FGuid ObjectBindingId,UMovieScene & OwnerMovieScene)
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1470472"></a>

## UMovieSceneCustomBinding::GetBindingTrackCustomIconOverlay

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 139 · function

```
FSlateIcon UMovieSceneCustomBinding::GetBindingTrackCustomIconOverlay() const
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает FSlateIcon()
```

<a id="sym-1470473"></a>

## UMovieSceneCustomBinding::GetBindingTrackIconTooltip

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 144 · function

```
FText UMovieSceneCustomBinding::GetBindingTrackIconTooltip() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает FText()
```

<a id="sym-1470474"></a>

## UMovieSceneCustomBinding::SupportsConversionFromBinding

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 149 · function

```
bool UMovieSceneCustomBinding::SupportsConversionFromBinding(const FMovieSceneBindingReference & BindingReference,const UObject * SourceObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–149

```
149 Возвращает false
```

<a id="sym-1470475"></a>

## UMovieSceneCustomBinding::CreateCustomBindingFromBinding

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 154 · function

```
UMovieSceneCustomBinding * UMovieSceneCustomBinding::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 154–154

```
154 Возвращает nullptr
```

<a id="sym-1470476"></a>

## UMovieSceneCustomBinding::GetBindingTypePrettyName

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 159 · prototype

```
FText UMovieSceneCustomBinding::GetBindingTypePrettyName() const
```

Явное объявление · строки 159–159

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1470477"></a>

## UMovieSceneCustomBinding::CanConvertToPossessable

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 165 · function

```
bool UMovieSceneCustomBinding::CanConvertToPossessable(const FGuid & Guid,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 165–165

```
165 Возвращает true
```

<a id="sym-1470478"></a>

## UMovieSceneCustomBinding::OnBindingAddedOrChanged

Source/Runtime/MovieScene/Public/Bindings/MovieSceneCustomBinding.h, строка 170 · function

```
void UMovieSceneCustomBinding::OnBindingAddedOrChanged(UMovieScene & OwnerMovieScene)
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1470479"></a>

## UMovieSceneReplaceableBindingBase::SupportsBindingCreationFromObject

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 43 · prototype

```
UE_API bool UMovieSceneReplaceableBindingBase::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467210)

Комментарий исходника

```
UMovieSceneCustomBinding overrides
```

<a id="sym-1470480"></a>

## UMovieSceneReplaceableBindingBase::GetBoundObjectClass

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 44 · prototype

```
UE_API UClass * UMovieSceneReplaceableBindingBase::GetBoundObjectClass() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467209)

<a id="sym-1470481"></a>

## UMovieSceneReplaceableBindingBase::SetupDefaults

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 46 · prototype

```
UE_API void UMovieSceneReplaceableBindingBase::SetupDefaults(UObject * SpawnedObject,FGuid ObjectBindingId,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467204)

<a id="sym-1470482"></a>

## UMovieSceneReplaceableBindingBase::GetBindingTrackCustomIconOverlay

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 47 · prototype

```
UE_API FSlateIcon UMovieSceneReplaceableBindingBase::GetBindingTrackCustomIconOverlay() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467205)

<a id="sym-1470483"></a>

## UMovieSceneReplaceableBindingBase::GetBindingTrackIconTooltip

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 48 · prototype

```
UE_API FText UMovieSceneReplaceableBindingBase::GetBindingTrackIconTooltip() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467206)

<a id="sym-1470484"></a>

## UMovieSceneReplaceableBindingBase::SupportsConversionFromBinding

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 50 · prototype

```
UE_API bool UMovieSceneReplaceableBindingBase::SupportsConversionFromBinding(const FMovieSceneBindingReference & BindingReference,const UObject * SourceObject) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467207)

<a id="sym-1470485"></a>

## UMovieSceneReplaceableBindingBase::CreateCustomBindingFromBinding

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 51 · prototype

```
UE_API UMovieSceneCustomBinding * UMovieSceneReplaceableBindingBase::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467208)

<a id="sym-1470486"></a>

## UMovieSceneReplaceableBindingBase::CreateNewCustomBinding

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 66 · prototype

```
UE_API UMovieSceneCustomBinding * UMovieSceneReplaceableBindingBase::CreateNewCustomBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467215)

Комментарий исходника

```
Note that we choose to implement CreateCustomBinding here rather than in subclasses.
 Instead we rely on subclasses to implement CreateInnerSpawnable and InitReplaceableBinding which we call here.
```

<a id="sym-1470487"></a>

## UMovieSceneReplaceableBindingBase::PostDuplicate

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 70 · prototype

```
UE_API void UMovieSceneReplaceableBindingBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467216)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1470488"></a>

## UMovieSceneReplaceableBindingBase::ResolveRuntimeBindingInternal

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 76 · prototype

```
FMovieSceneBindingResolveResult UMovieSceneReplaceableBindingBase::ResolveRuntimeBindingInternal(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

Явное объявление · строки 76–76

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1470489"></a>

## UMovieSceneReplaceableBindingBase::CreateInnerSpawnable

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 79 · prototype

```
UE_API UMovieSceneSpawnableBindingBase * UMovieSceneReplaceableBindingBase::CreateInnerSpawnable(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467214)

Комментарий исходника

```
Called from CreateNewCustomBinding to create the inner spawnable used for sequencer preview. By default will just call GetInnerSpawnableClass and call CreateNewCustomBinding on that.
```

<a id="sym-1470490"></a>

## UMovieSceneReplaceableBindingBase::GetInnerSpawnableClass

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 84 · prototype

```
TSubclassOf<UMovieSceneSpawnableBindingBase> UMovieSceneReplaceableBindingBase::GetInnerSpawnableClass() const
```

Явное объявление · строки 84–84

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1470491"></a>

## UMovieSceneReplaceableBindingBase::InitReplaceableBinding

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 87 · prototype

```
void UMovieSceneReplaceableBindingBase::InitReplaceableBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

Явное объявление · строки 87–87

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1470492"></a>

## UMovieSceneReplaceableBindingBase::WillSpawnObject

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 92 · prototype

```
UE_API bool UMovieSceneReplaceableBindingBase::WillSpawnObject(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467211)

Комментарий исходника

```
UMovieSceneCustomBinding overrides
```

<a id="sym-1470493"></a>

## UMovieSceneReplaceableBindingBase::ResolveBinding

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 93 · prototype

```
UE_API FMovieSceneBindingResolveResult UMovieSceneReplaceableBindingBase::ResolveBinding(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467212)

<a id="sym-1470494"></a>

## UMovieSceneReplaceableBindingBase::AsSpawnable

Source/Runtime/MovieScene/Public/Bindings/MovieSceneReplaceableBinding.h, строка 94 · prototype

```
UE_API const UMovieSceneSpawnableBindingBase * UMovieSceneReplaceableBindingBase::AsSpawnable(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467213)

<a id="sym-1470495"></a>

## UMovieSceneSpawnableBindingBase::SpawnObject

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 41 · prototype

```
UE_API UObject * UMovieSceneSpawnableBindingBase::SpawnObject(const FGuid & BindingId,int32 BindingIndex,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467217)

Комментарий исходника

```
Called by the Movie Scene Spawner for this spawnable binding to spawn its object.
```

<a id="sym-1470496"></a>

## UMovieSceneSpawnableBindingBase::PreDestroyObject

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 44 · function

```
void UMovieSceneSpawnableBindingBase::PreDestroyObject(UObject * Object,const FGuid & BindingId,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1470497"></a>

## UMovieSceneSpawnableBindingBase::DestroySpawnedObject

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 47 · prototype

```
UE_API void UMovieSceneSpawnableBindingBase::DestroySpawnedObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467218)

Комментарий исходника

```
Called by the Movie Scene Spawner to destroy this previously spawned object
```

<a id="sym-1470498"></a>

## UMovieSceneSpawnableBindingBase::SupportsObjectTemplates

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 52 · function

```
bool UMovieSceneSpawnableBindingBase::SupportsObjectTemplates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1470499"></a>

## UMovieSceneSpawnableBindingBase::GetObjectTemplate

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 55 · function

```
UObject * UMovieSceneSpawnableBindingBase::GetObjectTemplate()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-1470500"></a>

## UMovieSceneSpawnableBindingBase::SetObjectTemplate

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 61 · function

```
void UMovieSceneSpawnableBindingBase::SetObjectTemplate(UObject * InObjectTemplate)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1470501"></a>

## UMovieSceneSpawnableBindingBase::CopyObjectTemplate

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 66 · function

```
void UMovieSceneSpawnableBindingBase::CopyObjectTemplate(UObject * InSourceObject,UMovieSceneSequence & MovieSceneSequence)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1470502"></a>

## UMovieSceneSpawnableBindingBase::SetupDefaults

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 83 · prototype

```
UE_API void UMovieSceneSpawnableBindingBase::SetupDefaults(UObject * SpawnedObject,FGuid ObjectBindingId,UMovieScene & OwnerMovieScene)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467219)

Комментарий исходника

```
UMovieSceneCustomBinding overrides
```

<a id="sym-1470503"></a>

## UMovieSceneSpawnableBindingBase::GetBindingTrackCustomIconOverlay

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 84 · prototype

```
UE_API FSlateIcon UMovieSceneSpawnableBindingBase::GetBindingTrackCustomIconOverlay() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467220)

<a id="sym-1470504"></a>

## UMovieSceneSpawnableBindingBase::GetBindingTrackIconTooltip

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 85 · prototype

```
UE_API FText UMovieSceneSpawnableBindingBase::GetBindingTrackIconTooltip() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467221)

<a id="sym-1470505"></a>

## UMovieSceneSpawnableBindingBase::SpawnObjectInternal

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 91 · prototype

```
UObject * UMovieSceneSpawnableBindingBase::SpawnObjectInternal(UWorld * WorldContext,FName SpawnName,const FGuid & BindingId,int32 BindingIndex,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

Явное объявление · строки 91–91

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1470506"></a>

## UMovieSceneSpawnableBindingBase::DestroySpawnedObjectInternal

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 94 · prototype

```
void UMovieSceneSpawnableBindingBase::DestroySpawnedObjectInternal(UObject * Object)
```

Явное объявление · строки 94–94

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1470507"></a>

## UMovieSceneSpawnableBindingBase::GetWorldContext

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 99 · prototype

```
UE_API UWorld * UMovieSceneSpawnableBindingBase::GetWorldContext(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467222)

Комментарий исходника

```
By default, objects will be spawned in Sequencer's current world context. However, derived classes can override for more specialized behavior
```

<a id="sym-1470508"></a>

## UMovieSceneSpawnableBindingBase::GetSpawnName

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 102 · function

```
FName UMovieSceneSpawnableBindingBase::GetSpawnName(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 102–102

```
102 Возвращает NAME_None
```

<a id="sym-1470509"></a>

## UMovieSceneSpawnableBindingBase::PostSpawnObject

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 105 · function

```
void UMovieSceneSpawnableBindingBase::PostSpawnObject(UObject * SpawnedObject,UWorld * WorldContext,const FGuid & BindingId,int32 BindingIndex,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1470510"></a>

## UMovieSceneSpawnableBindingBase::WillSpawnObject

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 114 · function

```
bool UMovieSceneSpawnableBindingBase::WillSpawnObject(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-1470511"></a>

## UMovieSceneSpawnableBindingBase::ResolveBinding

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 115 · prototype

```
UE_API FMovieSceneBindingResolveResult UMovieSceneSpawnableBindingBase::ResolveBinding(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467223)

<a id="sym-1470512"></a>

## UMovieSceneSpawnableBindingBase::AsSpawnable

Source/Runtime/MovieScene/Public/Bindings/MovieSceneSpawnableBinding.h, строка 116 · prototype

```
UE_API const UMovieSceneSpawnableBindingBase * UMovieSceneSpawnableBindingBase::AsSpawnable(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467224)

<a id="sym-1470513"></a>

## UE::MovieScene::FChannelOverrideNames::FChannelOverrideNames

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 20 · function

```
UE::MovieScene::FChannelOverrideNames::FChannelOverrideNames(int32 InIndexOffset,std::initializer_list<FName> InChannelNames)
```

AST · строки 20–24

```
21 Инициализирует — : ChannelNames(InChannelNames) , IndexOffset(InIndexOffset)
23 Пустое тело функции.
```

<a id="sym-1470514"></a>

## UE::MovieScene::FChannelOverrideNames::GetIndex

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 26 · function

```
int32 UE::MovieScene::FChannelOverrideNames::GetIndex(const FName & InChannelName) const
```

AST · строки 26–34

```
28 Объявляет — int32 Index = ChannelNames.Find(InChannelName);
29 Если (Index != INDEX_NONE)
31   Обновляет Index операцией += с IndexOffset
33 Возвращает Index
```

<a id="sym-1470515"></a>

## UE::MovieScene::FChannelOverrideNames::GetChannelName

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 36 · function

```
FName UE::MovieScene::FChannelOverrideNames::GetChannelName(int32 InIndex) const
```

AST · строки 36–44

```
38 Объявляет — const int32 Index = InIndex - IndexOffset;
39 Если (ChannelNames.IsValidIndex(Index))
41   Возвращает ChannelNames[Index]
43 Возвращает NAME_None
```

<a id="sym-1470516"></a>

## UE::MovieScene::FChannelOverrideProviderTraits::~FChannelOverrideProviderTraits

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 55 · prototype

```
UE::MovieScene::FChannelOverrideProviderTraits::~FChannelOverrideProviderTraits()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1470517"></a>

## UE::MovieScene::FChannelOverrideProviderTraits::GetDefaultChannelTypeName

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 60 · prototype

```
FName UE::MovieScene::FChannelOverrideProviderTraits::GetDefaultChannelTypeName(FName ChannelName) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1470518"></a>

## UE::MovieScene::FChannelOverrideProviderTraits::GetChannelOverrideEntityID

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 65 · prototype

```
int32 UE::MovieScene::FChannelOverrideProviderTraits::GetChannelOverrideEntityID(FName ChannelName) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1470519"></a>

## UE::MovieScene::FChannelOverrideProviderTraits::GetChannelOverrideName

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 70 · prototype

```
FName UE::MovieScene::FChannelOverrideProviderTraits::GetChannelOverrideName(int32 EntityID) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1470520"></a>

## UE::MovieScene::TSingleChannelOverrideProviderTraits::TSingleChannelOverrideProviderTraits

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 83 · function

```
UE::MovieScene::TSingleChannelOverrideProviderTraits::TSingleChannelOverrideProviderTraits(FName InChannelName)
```

AST · строки 83–86

```
84 Инициализирует — : SingleChannelName(InChannelName)
85 Пустое тело функции.
```

<a id="sym-1470521"></a>

## UE::MovieScene::TSingleChannelOverrideProviderTraits::GetDefaultChannelTypeName

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 88 · function

```
FName UE::MovieScene::TSingleChannelOverrideProviderTraits::GetDefaultChannelTypeName(FName ChannelName) const
```

AST · строки 88–91

```
90 Возвращает DefaultChannelType::StaticStruct()->GetFName()
```

<a id="sym-1470522"></a>

## UE::MovieScene::TSingleChannelOverrideProviderTraits::GetChannelOverrideEntityID

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 93 · function

```
int32 UE::MovieScene::TSingleChannelOverrideProviderTraits::GetChannelOverrideEntityID(FName ChannelName) const
```

AST · строки 93–97

```
95 Вызывает ensure(ChannelName == SingleChannelName)
96 Возвращает OverrideEntityID
```

<a id="sym-1470523"></a>

## UE::MovieScene::TSingleChannelOverrideProviderTraits::GetChannelOverrideName

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 99 · function

```
FName UE::MovieScene::TSingleChannelOverrideProviderTraits::GetChannelOverrideName(int32 EntityID) const
```

AST · строки 99–103

```
101 Вызывает ensure(EntityID == OverrideEntityID)
102 Возвращает SingleChannelName
```

<a id="sym-1470524"></a>

## UE::MovieScene::TNamedChannelOverrideProviderTraits::TNamedChannelOverrideProviderTraits

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 112 · function

```
UE::MovieScene::TNamedChannelOverrideProviderTraits::TNamedChannelOverrideProviderTraits(const FChannelOverrideNames * InChannelNames)
```

AST · строки 112–115

```
113 Инициализирует — : ChannelNames(InChannelNames) , ChannelTypes{ OverrideChannelTypes::StaticStruct()->GetFName()... }
115 Пустое тело функции.
```

<a id="sym-1470525"></a>

## UE::MovieScene::TNamedChannelOverrideProviderTraits::GetDefaultChannelTypeName

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 117 · function

```
FName UE::MovieScene::TNamedChannelOverrideProviderTraits::GetDefaultChannelTypeName(FName ChannelName) const
```

AST · строки 117–122

```
119 Объявляет — const int32 ChannelIndex = ChannelNames->GetIndex(ChannelName);
120 Вызывает check(ChannelIndex >= 0 && ChannelIndex < sizeof(ChannelTypes))
121 Возвращает ChannelTypes[ChannelIndex]
```

<a id="sym-1470526"></a>

## UE::MovieScene::TNamedChannelOverrideProviderTraits::GetChannelOverrideEntityID

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 124 · function

```
int32 UE::MovieScene::TNamedChannelOverrideProviderTraits::GetChannelOverrideEntityID(FName ChannelName) const
```

Возвращает результат ChannelNames->GetIndex с аргументами ChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает ChannelNames->GetIndex(ChannelName)
```

<a id="sym-1470527"></a>

## UE::MovieScene::TNamedChannelOverrideProviderTraits::GetChannelOverrideName

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 129 · function

```
FName UE::MovieScene::TNamedChannelOverrideProviderTraits::GetChannelOverrideName(int32 EntityID) const
```

Возвращает результат ChannelNames->GetChannelName с аргументами EntityID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает ChannelNames->GetChannelName(EntityID)
```

<a id="sym-1470528"></a>

## IMovieSceneChannelOverrideProvider::GetChannelOverrideRegistry

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 160 · prototype

```
UMovieSceneSectionChannelOverrideRegistry * IMovieSceneChannelOverrideProvider::GetChannelOverrideRegistry(bool bCreateIfMissing)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1470529"></a>

## IMovieSceneChannelOverrideProvider::GetChannelOverrideProviderTraits

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 165 · prototype

```
FChannelOverrideProviderTraitsHandle IMovieSceneChannelOverrideProvider::GetChannelOverrideProviderTraits() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1470530"></a>

## IMovieSceneChannelOverrideProvider::OnChannelOverridesChanged

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOverrideProvider.h, строка 170 · prototype

```
void IMovieSceneChannelOverrideProvider::OnChannelOverridesChanged()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1470531"></a>

## UE::MovieScene::FChannelOwnerCapabilities::FChannelOwnerCapabilities

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOwner.h, строка 13 · function

```
UE::MovieScene::FChannelOwnerCapabilities::FChannelOwnerCapabilities()
```

AST · строки 13–15

```
14 Инициализирует — : bSupportsMute (false)
15 Пустое тело функции.
```

<a id="sym-1470532"></a>

## IMovieSceneChannelOwner::GetCapabilities

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOwner.h, строка 42 · function

```
UE::MovieScene::FChannelOwnerCapabilities IMovieSceneChannelOwner::GetCapabilities(FName ChannelName) const
```

Возвращает результат UE::MovieScene::FChannelOwnerCapabilities без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает UE::MovieScene::FChannelOwnerCapabilities()
```

<a id="sym-1470533"></a>

## IMovieSceneChannelOwner::IsMuted

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOwner.h, строка 51 · function

```
bool IMovieSceneChannelOwner::IsMuted(FName ChannelName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-1470534"></a>

## IMovieSceneChannelOwner::SetIsMuted

Source/Runtime/MovieScene/Public/Channels/IMovieSceneChannelOwner.h, строка 60 · function

```
void IMovieSceneChannelOwner::SetIsMuted(FName ChannelName,bool bIsMuted)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1470535"></a>

## FMovieSceneAudioTriggerChannel::FMovieSceneAudioTriggerChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 36 · prototype

```
FMovieSceneAudioTriggerChannel::FMovieSceneAudioTriggerChannel()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1470536"></a>

## FMovieSceneAudioTriggerChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 43 · function

```
TMovieSceneChannelData<bool> FMovieSceneAudioTriggerChannel::GetData()
```

AST · строки 43–46

```
45 Возвращает TMovieSceneChannelData<bool>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-1470537"></a>

## FMovieSceneAudioTriggerChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 53 · function

```
TMovieSceneChannelData<const bool> FMovieSceneAudioTriggerChannel::GetData() const
```

AST · строки 53–56

```
55 Возвращает TMovieSceneChannelData<const bool>(&Times, &Values)
```

<a id="sym-1470538"></a>

## FMovieSceneAudioTriggerChannel::GetTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 61 · function

```
TArrayView<const FFrameNumber> FMovieSceneAudioTriggerChannel::GetTimes() const
```

AST · строки 61–64

```
63 Возвращает Times
```

<a id="sym-1470539"></a>

## FMovieSceneAudioTriggerChannel::HasAnyData

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 69 · function

```
bool FMovieSceneAudioTriggerChannel::HasAnyData() const
```

AST · строки 69–72

```
71 Возвращает Times.Num() != 0
```

<a id="sym-1470540"></a>

## FMovieSceneAudioTriggerChannel::EvaluatePossibleTriggers

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 82 · prototype

```
bool FMovieSceneAudioTriggerChannel::EvaluatePossibleTriggers(const FMovieSceneContext & InContext,FMoveSceneAudioTriggerState & InState,bool & OutTriggered) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467225)

Комментарий исходника

```
Evaluate this channel

@param InContext   Scene Context with time and directionality necessary to compute triggers
@param InState    A persistent state regard if the trigger has fired
@param OutTriggered   A Value that if set to true combined with the function returning true means there's a trigger
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-1470541"></a>

## FMovieSceneAudioTriggerChannel::GetKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 87 · prototype

```
void FMovieSceneAudioTriggerChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467226)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1470542"></a>

## FMovieSceneAudioTriggerChannel::GetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 88 · prototype

```
void FMovieSceneAudioTriggerChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467227)

<a id="sym-1470543"></a>

## FMovieSceneAudioTriggerChannel::SetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 89 · prototype

```
void FMovieSceneAudioTriggerChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467228)

<a id="sym-1470544"></a>

## FMovieSceneAudioTriggerChannel::DuplicateKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 90 · prototype

```
void FMovieSceneAudioTriggerChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467229)

<a id="sym-1470545"></a>

## FMovieSceneAudioTriggerChannel::DeleteKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 91 · prototype

```
void FMovieSceneAudioTriggerChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467230)

<a id="sym-1470546"></a>

## FMovieSceneAudioTriggerChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 92 · prototype

```
void FMovieSceneAudioTriggerChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467231)

<a id="sym-1470547"></a>

## FMovieSceneAudioTriggerChannel::RemapTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 93 · prototype

```
void FMovieSceneAudioTriggerChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467232)

<a id="sym-1470548"></a>

## FMovieSceneAudioTriggerChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 94 · prototype

```
TRange<FFrameNumber> FMovieSceneAudioTriggerChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467233)

<a id="sym-1470549"></a>

## FMovieSceneAudioTriggerChannel::GetNumKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 95 · prototype

```
int32 FMovieSceneAudioTriggerChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467234)

<a id="sym-1470550"></a>

## FMovieSceneAudioTriggerChannel::Reset

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 96 · prototype

```
void FMovieSceneAudioTriggerChannel::Reset()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467235)

<a id="sym-1470551"></a>

## FMovieSceneAudioTriggerChannel::Offset

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 97 · prototype

```
void FMovieSceneAudioTriggerChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467239)

<a id="sym-1470552"></a>

## FMovieSceneAudioTriggerChannel::Optimize

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 98 · prototype

```
void FMovieSceneAudioTriggerChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467236)

<a id="sym-1470553"></a>

## FMovieSceneAudioTriggerChannel::GetHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 99 · prototype

```
FKeyHandle FMovieSceneAudioTriggerChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467237)

<a id="sym-1470554"></a>

## FMovieSceneAudioTriggerChannel::GetIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 100 · prototype

```
int32 FMovieSceneAudioTriggerChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467238)

<a id="sym-1470555"></a>

## EvaluateChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneAudioTriggerChannel.h, строка 115 · function

```
bool EvaluateChannel(const FMovieSceneAudioTriggerChannel * InChannel,FFrameTime InTime,bool & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–118

```
117 Возвращает false
```

<a id="sym-1470556"></a>

## FMovieSceneBoolChannel::FMovieSceneBoolChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 37 · function

```
FMovieSceneBoolChannel::FMovieSceneBoolChannel()
```

AST · строки 37–39

```
38 Инициализирует — : PreInfinityExtrap(RCCE_Constant), PostInfinityExtrap(RCCE_Constant), DefaultValue(false), bHasDefaultValue(false)
39 Пустое тело функции.
```

<a id="sym-1470557"></a>

## FMovieSceneBoolChannel::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 44 · prototype

```
bool FMovieSceneBoolChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467240)

Комментарий исходника

```
Serialize this type from another
```

<a id="sym-1470558"></a>

## FMovieSceneBoolChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 51 · function

```
TMovieSceneChannelData<bool> FMovieSceneBoolChannel::GetData()
```

AST · строки 51–54

```
53 Возвращает TMovieSceneChannelData<bool>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-1470559"></a>

## FMovieSceneBoolChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 61 · function

```
TMovieSceneChannelData<const bool> FMovieSceneBoolChannel::GetData() const
```

AST · строки 61–64

```
63 Возвращает TMovieSceneChannelData<const bool>(&Times, &Values)
```

<a id="sym-1470560"></a>

## FMovieSceneBoolChannel::GetTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 69 · function

```
TArrayView<const FFrameNumber> FMovieSceneBoolChannel::GetTimes() const
```

AST · строки 69–72

```
71 Возвращает Times
```

<a id="sym-1470561"></a>

## FMovieSceneBoolChannel::GetValues

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 77 · function

```
TArrayView<const bool> FMovieSceneBoolChannel::GetValues() const
```

AST · строки 77–80

```
79 Возвращает Values
```

<a id="sym-1470562"></a>

## FMovieSceneBoolChannel::HasAnyData

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 85 · function

```
bool FMovieSceneBoolChannel::HasAnyData() const
```

AST · строки 85–88

```
87 Возвращает Times.Num() != 0 || bHasDefaultValue == true
```

<a id="sym-1470563"></a>

## FMovieSceneBoolChannel::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 97 · prototype

```
bool FMovieSceneBoolChannel::Evaluate(FFrameTime InTime,bool & OutValue) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467241)

Комментарий исходника

```
Evaluate this channel

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-1470564"></a>

## FMovieSceneBoolChannel::AddKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 104 · function

```
void FMovieSceneBoolChannel::AddKeys(const TArray<FFrameNumber> & InTimes,const TArray<bool> & InValues)
```

AST · строки 104–109

```
106 Вызывает check(InTimes.Num() == InValues.Num())
107 Вызывает Times.Append(InTimes)
108 Вызывает Values.Append(InValues)
```

<a id="sym-1470565"></a>

## FMovieSceneBoolChannel::GetKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 114 · prototype

```
void FMovieSceneBoolChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467242)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1470566"></a>

## FMovieSceneBoolChannel::GetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 115 · prototype

```
void FMovieSceneBoolChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467243)

<a id="sym-1470567"></a>

## FMovieSceneBoolChannel::SetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 116 · prototype

```
void FMovieSceneBoolChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467244)

<a id="sym-1470568"></a>

## FMovieSceneBoolChannel::DuplicateKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 117 · prototype

```
void FMovieSceneBoolChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467245)

<a id="sym-1470569"></a>

## FMovieSceneBoolChannel::DeleteKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 118 · prototype

```
void FMovieSceneBoolChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467246)

<a id="sym-1470570"></a>

## FMovieSceneBoolChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 119 · prototype

```
void FMovieSceneBoolChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467247)

<a id="sym-1470571"></a>

## FMovieSceneBoolChannel::RemapTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 120 · prototype

```
void FMovieSceneBoolChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467248)

<a id="sym-1470572"></a>

## FMovieSceneBoolChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 121 · prototype

```
TRange<FFrameNumber> FMovieSceneBoolChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467249)

<a id="sym-1470573"></a>

## FMovieSceneBoolChannel::GetNumKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 122 · prototype

```
int32 FMovieSceneBoolChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467250)

<a id="sym-1470574"></a>

## FMovieSceneBoolChannel::Reset

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 123 · prototype

```
void FMovieSceneBoolChannel::Reset()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467251)

<a id="sym-1470575"></a>

## FMovieSceneBoolChannel::Offset

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 124 · prototype

```
void FMovieSceneBoolChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467253)

<a id="sym-1470576"></a>

## FMovieSceneBoolChannel::Optimize

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 125 · prototype

```
void FMovieSceneBoolChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467252)

<a id="sym-1470577"></a>

## FMovieSceneBoolChannel::ClearDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 126 · prototype

```
void FMovieSceneBoolChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467256)

<a id="sym-1470578"></a>

## FMovieSceneBoolChannel::GetHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 127 · prototype

```
FKeyHandle FMovieSceneBoolChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467254)

<a id="sym-1470579"></a>

## FMovieSceneBoolChannel::GetIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 128 · prototype

```
int32 FMovieSceneBoolChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467255)

<a id="sym-1470580"></a>

## FMovieSceneBoolChannel::SetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 137 · function

```
void FMovieSceneBoolChannel::SetDefault(bool InDefaultValue)
```

AST · строки 137–141

```
139 Записывает в bHasDefaultValue значение true
140 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1470581"></a>

## FMovieSceneBoolChannel::GetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 148 · function

```
TOptional<bool> FMovieSceneBoolChannel::GetDefault() const
```

AST · строки 148–151

```
150 Возвращает bHasDefaultValue ? TOptional<bool>(DefaultValue) : TOptional<bool>()
```

<a id="sym-1470582"></a>

## FMovieSceneBoolChannel::RemoveDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneBoolChannel.h, строка 156 · function

```
void FMovieSceneBoolChannel::RemoveDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в bHasDefaultValue значение false
```

<a id="sym-1470583"></a>

## FMovieSceneByteChannel::FMovieSceneByteChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 38 · function

```
FMovieSceneByteChannel::FMovieSceneByteChannel()
```

AST · строки 38–45

```
39 Инициализирует — : PreInfinityExtrap(RCCE_Constant) , PostInfinityExtrap(RCCE_Constant) , DefaultValue(0) , bHasDefaultValue(false) , Enum(nullptr) , KeyHandles()
45 Пустое тело функции.
```

<a id="sym-1470584"></a>

## FMovieSceneByteChannel::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 50 · prototype

```
bool FMovieSceneByteChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467257)

Комментарий исходника

```
Serialize this type from another
```

<a id="sym-1470585"></a>

## FMovieSceneByteChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 57 · function

```
TMovieSceneChannelData<uint8> FMovieSceneByteChannel::GetData()
```

AST · строки 57–60

```
59 Возвращает TMovieSceneChannelData<uint8>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-1470586"></a>

## FMovieSceneByteChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 67 · function

```
TMovieSceneChannelData<const uint8> FMovieSceneByteChannel::GetData() const
```

AST · строки 67–70

```
69 Возвращает TMovieSceneChannelData<const uint8>(&Times, &Values)
```

<a id="sym-1470587"></a>

## FMovieSceneByteChannel::GetTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 75 · function

```
TArrayView<const FFrameNumber> FMovieSceneByteChannel::GetTimes() const
```

AST · строки 75–78

```
77 Возвращает Times
```

<a id="sym-1470588"></a>

## FMovieSceneByteChannel::GetValues

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 83 · function

```
TArrayView<const uint8> FMovieSceneByteChannel::GetValues() const
```

AST · строки 83–86

```
85 Возвращает Values
```

<a id="sym-1470589"></a>

## FMovieSceneByteChannel::HasAnyData

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 91 · function

```
bool FMovieSceneByteChannel::HasAnyData() const
```

AST · строки 91–94

```
93 Возвращает Times.Num() != 0 || bHasDefaultValue == true
```

<a id="sym-1470590"></a>

## FMovieSceneByteChannel::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 103 · prototype

```
bool FMovieSceneByteChannel::Evaluate(FFrameTime InTime,uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467258)

Комментарий исходника

```
Evaluate this channel

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-1470591"></a>

## FMovieSceneByteChannel::AddKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 110 · function

```
void FMovieSceneByteChannel::AddKeys(const TArray<FFrameNumber> & InTimes,const TArray<uint8> & InValues)
```

AST · строки 110–115

```
112 Вызывает check(InTimes.Num() == InValues.Num())
113 Вызывает Times.Append(InTimes)
114 Вызывает Values.Append(InValues)
```

<a id="sym-1470592"></a>

## FMovieSceneByteChannel::GetKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 120 · prototype

```
void FMovieSceneByteChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467259)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1470593"></a>

## FMovieSceneByteChannel::GetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 121 · prototype

```
void FMovieSceneByteChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467260)

<a id="sym-1470594"></a>

## FMovieSceneByteChannel::SetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 122 · prototype

```
void FMovieSceneByteChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467261)

<a id="sym-1470595"></a>

## FMovieSceneByteChannel::DuplicateKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 123 · prototype

```
void FMovieSceneByteChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467262)

<a id="sym-1470596"></a>

## FMovieSceneByteChannel::DeleteKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 124 · prototype

```
void FMovieSceneByteChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467263)

<a id="sym-1470597"></a>

## FMovieSceneByteChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 125 · prototype

```
void FMovieSceneByteChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467264)

<a id="sym-1470598"></a>

## FMovieSceneByteChannel::RemapTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 126 · prototype

```
void FMovieSceneByteChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467265)

<a id="sym-1470599"></a>

## FMovieSceneByteChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 127 · prototype

```
TRange<FFrameNumber> FMovieSceneByteChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467266)

<a id="sym-1470600"></a>

## FMovieSceneByteChannel::GetNumKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 128 · prototype

```
int32 FMovieSceneByteChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467267)

<a id="sym-1470601"></a>

## FMovieSceneByteChannel::Reset

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 129 · prototype

```
void FMovieSceneByteChannel::Reset()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467268)

<a id="sym-1470602"></a>

## FMovieSceneByteChannel::Offset

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 130 · prototype

```
void FMovieSceneByteChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467270)

<a id="sym-1470603"></a>

## FMovieSceneByteChannel::Optimize

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 131 · prototype

```
void FMovieSceneByteChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467269)

<a id="sym-1470604"></a>

## FMovieSceneByteChannel::ClearDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 132 · prototype

```
void FMovieSceneByteChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467271)

<a id="sym-1470605"></a>

## FMovieSceneByteChannel::SetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 141 · function

```
void FMovieSceneByteChannel::SetDefault(uint8 InDefaultValue)
```

AST · строки 141–145

```
143 Записывает в bHasDefaultValue значение true
144 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1470606"></a>

## FMovieSceneByteChannel::GetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 152 · function

```
TOptional<uint8> FMovieSceneByteChannel::GetDefault() const
```

AST · строки 152–155

```
154 Возвращает bHasDefaultValue ? TOptional<uint8>(DefaultValue) : TOptional<uint8>()
```

<a id="sym-1470607"></a>

## FMovieSceneByteChannel::RemoveDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 160 · function

```
void FMovieSceneByteChannel::RemoveDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в bHasDefaultValue значение false
```

<a id="sym-1470608"></a>

## FMovieSceneByteChannel::GetEnum

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 168 · function

```
UEnum * FMovieSceneByteChannel::GetEnum() const
```

AST · строки 168–171

```
170 Возвращает Enum
```

<a id="sym-1470609"></a>

## FMovieSceneByteChannel::SetEnum

Source/Runtime/MovieScene/Public/Channels/MovieSceneByteChannel.h, строка 173 · function

```
void FMovieSceneByteChannel::SetEnum(UEnum * InEnum)
```

Выполняет присваивание Enum из InEnum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в Enum значение InEnum
```

<a id="sym-1470610"></a>

## FKeyAddOrDeleteEventItem::FKeyAddOrDeleteEventItem

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 36 · function

```
FKeyAddOrDeleteEventItem::FKeyAddOrDeleteEventItem(int32 InIndex,FFrameNumber InFrame)
```

AST · строки 36–36

```
36 Инициализирует — : Index(InIndex), Frame(InFrame)
36 Пустое тело функции.
```

<a id="sym-1470611"></a>

## FKeyMoveEventItem::FKeyMoveEventItem

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 46 · function

```
FKeyMoveEventItem::FKeyMoveEventItem(int32 InIndex,FFrameNumber InFrame,int32 InNewIndex,FFrameNumber InNewFrame)
```

AST · строки 46–46

```
46 Инициализирует — : Index(InIndex), Frame(InFrame), NewIndex(InNewIndex), NewFrame(InNewFrame)
46 Пустое тело функции.
```

<a id="sym-1470612"></a>

## UE::MovieScene::FCycleParams::FCycleParams

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 67 · function

```
UE::MovieScene::FCycleParams::FCycleParams(FFrameTime InTime,int32 InDuration)
```

AST · строки 67–73

```
68 Инициализирует — : ValueOffset(0.0) , Time(InTime) , CycleCount(0) , Duration(InDuration) , bMirrorCurve(false)
73 Пустое тело функции.
```

<a id="sym-1470613"></a>

## UE::MovieScene::FCycleParams::ComputePreValueOffset

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 75 · function

```
void UE::MovieScene::FCycleParams::ComputePreValueOffset(double FirstValue,double LastValue)
```

AST · строки 75–79

```
78 Записывает в ValueOffset значение (LastValue - FirstValue) * CycleCount
```

<a id="sym-1470614"></a>

## UE::MovieScene::FCycleParams::ComputePostValueOffset

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 80 · function

```
void UE::MovieScene::FCycleParams::ComputePostValueOffset(double FirstValue,double LastValue)
```

AST · строки 80–83

```
82 Записывает в ValueOffset значение (LastValue - FirstValue) * CycleCount
```

<a id="sym-1470615"></a>

## UE::MovieScene::FCycleParams::ShouldMirrorCurve

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 84 · function

```
bool UE::MovieScene::FCycleParams::ShouldMirrorCurve() const
```

AST · строки 84–87

```
86 Возвращает bMirrorCurve
```

<a id="sym-1470616"></a>

## UE::MovieScene::FCycleParams::Oscillate

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 88 · function

```
void UE::MovieScene::FCycleParams::Oscillate(int32 MinFrame,int32 MaxFrame)
```

AST · строки 88–97

```
90 Если (FMath::Abs(CycleCount) % 2 == 1)
92   Записывает в bMirrorCurve значение true
94   Объявляет — const int64 Offset = int64(MaxFrame) - int64(Time.FrameNumber.Value);
95   Записывает в Time значение FFrameTime(MinFrame) + FFrameTime(static_cast<int32>(Offset)) - FFrameTime(0, Time.GetSubFrame())
```

<a id="sym-1470617"></a>

## UE::MovieScene::CycleTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 99 · prototype

```
FCycleParams UE::MovieScene::CycleTime(FFrameNumber MinFrame,FFrameNumber MaxFrame,FFrameTime InTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467319)

<a id="sym-1470618"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 106 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FMovieSceneChannelDataKeyAddedEvent,FMovieSceneChannel *,const TArray<FKeyAddOrDeleteEventItem> & Items)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneChannelDataKeyAddedEvent,FMovieSceneChannel *,const TArray<FKeyAddOrDeleteEventItem> & Items). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1470619"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 107 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FMovieSceneChannelDataKeyDeletedEvent,FMovieSceneChannel *,const TArray<FKeyAddOrDeleteEventItem> & Items)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneChannelDataKeyDeletedEvent,FMovieSceneChannel *,const TArray<FKeyAddOrDeleteEventItem> & Items). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1470620"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 108 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FMovieSceneChannelDataKeyMovedEvent,FMovieSceneChannel *,const TArray<FKeyMoveEventItem> & Items)
```

Явное объявление · строки 108–108

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneChannelDataKeyMovedEvent,FMovieSceneChannel *,const TArray<FKeyMoveEventItem> & Items). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1470621"></a>

## FMovieSceneChannel::FMovieSceneChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 115 · function

```
FMovieSceneChannel::FMovieSceneChannel()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1470622"></a>

## FMovieSceneChannel::~FMovieSceneChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 117 · prototype

```
FMovieSceneChannel::~FMovieSceneChannel()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1470623"></a>

## FMovieSceneChannel::GetKeyTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 125 · prototype

```
void FMovieSceneChannel::GetKeyTime(const FKeyHandle InHandle,FFrameNumber & OutKeyTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467272)

Комментарий исходника

```
Get the time for the specified key handle

@param InHandle              The handle of the key to get the time for
@param OutKeyTime            Out parameter to receive the key's time
```

<a id="sym-1470624"></a>

## FMovieSceneChannel::SetKeyTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 133 · prototype

```
void FMovieSceneChannel::SetKeyTime(const FKeyHandle InHandle,const FFrameNumber InKeyTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467273)

Комментарий исходника

```
Set the time for the specified key handle

@param InHandle              The handle of the key to get the time for
@param InKeyTime             The new time for the key
```

<a id="sym-1470625"></a>

## FMovieSceneChannel::GetKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 142 · function

```
void FMovieSceneChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 142–143

```
143 Пустое тело функции.
```

<a id="sym-1470626"></a>

## FMovieSceneChannel::GetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 151 · function

```
void FMovieSceneChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 151–152

```
152 Пустое тело функции.
```

<a id="sym-1470627"></a>

## FMovieSceneChannel::SetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 160 · function

```
void FMovieSceneChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 160–161

```
161 Пустое тело функции.
```

<a id="sym-1470628"></a>

## FMovieSceneChannel::DuplicateKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 169 · function

```
void FMovieSceneChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 169–170

```
170 Пустое тело функции.
```

<a id="sym-1470629"></a>

## FMovieSceneChannel::DeleteKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 177 · function

```
void FMovieSceneChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 177–178

```
178 Пустое тело функции.
```

<a id="sym-1470630"></a>

## FMovieSceneChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 186 · function

```
void FMovieSceneChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 186–187

```
187 Пустое тело функции.
```

<a id="sym-1470631"></a>

## FMovieSceneChannel::ChangeFrameResolution

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 196 · prototype

```
void FMovieSceneChannel::ChangeFrameResolution(FFrameRate SourceRate,FFrameRate DestinationRate)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467274)

Комментарий исходника

```
Called when the frame resolution of this channel is to be changed.

@param SourceRate      The previous frame resolution that the channel is currently in
@param DestinationRate The desired new frame resolution. All keys should be transformed into this time-base.
```

<a id="sym-1470632"></a>

## FMovieSceneChannel::RemapTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 201 · function

```
void FMovieSceneChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 201–202

```
202 Пустое тело функции.
```

<a id="sym-1470633"></a>

## FMovieSceneChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 209 · function

```
TRange<FFrameNumber> FMovieSceneChannel::ComputeEffectiveRange() const
```

AST · строки 209–212

```
211 Возвращает TRange<FFrameNumber>::Empty()
```

<a id="sym-1470634"></a>

## FMovieSceneChannel::GetNumKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 219 · function

```
int32 FMovieSceneChannel::GetNumKeys() const
```

AST · строки 219–222

```
221 Возвращает 0
```

<a id="sym-1470635"></a>

## FMovieSceneChannel::Reset

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 227 · function

```
void FMovieSceneChannel::Reset()
```

AST · строки 227–228

```
228 Пустое тело функции.
```

<a id="sym-1470636"></a>

## FMovieSceneChannel::Offset

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 235 · function

```
void FMovieSceneChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 235–236

```
236 Пустое тело функции.
```

<a id="sym-1470637"></a>

## FMovieSceneChannel::Optimize

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 243 · function

```
void FMovieSceneChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

AST · строки 243–244

```
244 Пустое тело функции.
```

<a id="sym-1470638"></a>

## FMovieSceneChannel::ClearDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 249 · function

```
void FMovieSceneChannel::ClearDefault()
```

AST · строки 249–250

```
250 Пустое тело функции.
```

<a id="sym-1470639"></a>

## FMovieSceneChannel::PostEditChange

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 256 · function

```
void FMovieSceneChannel::PostEditChange()
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1470640"></a>

## FMovieSceneChannel::GetHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 264 · function

```
FKeyHandle FMovieSceneChannel::GetHandle(int32 Index)
```

Возвращает результат FKeyHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1470641"></a>

## FMovieSceneChannel::GetIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 275 · function

```
int32 FMovieSceneChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 275–278

```
277 Возвращает INDEX_NONE
```

<a id="sym-1470642"></a>

## FMovieSceneChannel::OnKeyAddedEvent

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 286 · function

```
FMovieSceneChannelDataKeyAddedEvent & FMovieSceneChannel::OnKeyAddedEvent()
```

Границы Ctags · строки 286–286

```
286 Возвращает KeyAddedEvent
```

<a id="sym-1470643"></a>

## FMovieSceneChannel::OnKeyDeletedEvent

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 291 · function

```
FMovieSceneChannelDataKeyDeletedEvent & FMovieSceneChannel::OnKeyDeletedEvent()
```

Границы Ctags · строки 291–291

```
291 Возвращает KeyDeletedEvent
```

<a id="sym-1470644"></a>

## FMovieSceneChannel::OnKeyMovedEvent

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannel.h, строка 296 · function

```
FMovieSceneChannelDataKeyMovedEvent & FMovieSceneChannel::OnKeyMovedEvent()
```

Границы Ctags · строки 296–296

```
296 Возвращает KeyMovedEvent
```

<a id="sym-1470645"></a>

## UE::MovieScene::OnRemapChannelKeyTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 30 · function

```
void UE::MovieScene::OnRemapChannelKeyTime(const FMovieSceneChannel * Channel,const IRetimingInterface & Retimer,FFrameNumber PreviousTime,FFrameNumber CurrentTime,ValueType & InOutValue)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-1470646"></a>

## FMovieSceneKeyHandleMap::FMovieSceneKeyHandleMap

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 41 · prototype

```
FMovieSceneKeyHandleMap::FMovieSceneKeyHandleMap()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1470647"></a>

## FMovieSceneKeyHandleMap::FMovieSceneKeyHandleMap

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 42 · function

```
FMovieSceneKeyHandleMap::FMovieSceneKeyHandleMap(const FMovieSceneKeyHandleMap & RHS)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1470648"></a>

## FMovieSceneKeyHandleMap::operator =

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 43 · function

```
FMovieSceneKeyHandleMap & FMovieSceneKeyHandleMap::operator =(const FMovieSceneKeyHandleMap & RHS)
```

Границы Ctags · строки 43–47

```
45 Вызывает Reset()
46 Возвращает *this
```

<a id="sym-1470649"></a>

## UE::MovieScene::EvaluateTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 73 · prototype

```
void UE::MovieScene::EvaluateTime(TArrayView<const FFrameNumber> InTimes,FFrameTime InTime,int32 & OutIndex1,int32 & OutIndex2)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467275)

Комментарий исходника

```
Evaluate the specified time array by finding the two indices that are adjacent to the supplied time

@param InTimes        A sorted array of frame numbers
@param InTime         The time to find within the array
@param OutIndex1      The first time in the array that's >= InTime, or INDEX_NONE if there are none
@param OutIndex2      OutIndex1 + 1 if it is a valid index in the array, INDEX_NONE otherwise
```

<a id="sym-1470650"></a>

## UE::MovieScene::EvaluateTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 85 · prototype

```
void UE::MovieScene::EvaluateTime(TArrayView<const FFrameNumber> InTimes,FFrameTime InTime,int32 & OutIndex1,int32 & OutIndex2,double & OutInterp)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467276)

Комментарий исходника

```
Evaluate the specified time array by finding the two indices and an interpolation value that are adjacent to the supplied time

@param InTimes        A sorted array of frame numbers
@param InTime         The time to find within the array
@param OutIndex1      The first time in the array that's >= InTime, or INDEX_NONE if there are none
@param OutIndex2      OutIndex1 + 1 if it is a valid index in the array, INDEX_NONE otherwise
@param OutInterp      A value from 0.0 -> 1.0 specifying how a linear interpolation value from index 1 to index 2
```

<a id="sym-1470651"></a>

## UE::MovieScene::FindRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 98 · prototype

```
void UE::MovieScene::FindRange(TArrayView<const FFrameNumber> InTimes,FFrameNumber PredicateTime,FFrameNumber InTolerance,int32 MaxNum,int32 & OutMin,int32 & OutMax)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467277)

Комментарий исходника

```
Find the range of times that fall around PredicateTime +/- InTolerance up to a maximum

@param InTimes        A sorted array of frame numbers
@param PredicateTime  The time around which to search
@param InTolerance    The tolerance range to search around PredicateTime with
@param MaxNum         A maximum number of times to find, starting with those closest to the predicate time
@param OutMin         The earliest index that met the conditions of the search
@param OutMax         The latest index that met the conditions of the search
```

<a id="sym-1470652"></a>

## FMovieSceneChannelData::GetTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 113 · function

```
TArrayView<const FFrameNumber> FMovieSceneChannelData::GetTimes() const
```

AST · строки 113–116

```
115 Возвращает *Times
```

<a id="sym-1470653"></a>

## FMovieSceneChannelData::GetTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 122 · function

```
TArrayView<FFrameNumber> FMovieSceneChannelData::GetTimes()
```

AST · строки 122–125

```
124 Возвращает *Times
```

<a id="sym-1470654"></a>

## FMovieSceneChannelData::GetHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 133 · prototype

```
FKeyHandle FMovieSceneChannelData::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467280)

Комментарий исходника

```
Retrieve a key handle for the specified key time index

@param Index          The index to retrieve
@return A key handle that identifies the key at the specified index, regardless of re-ordering
```

<a id="sym-1470655"></a>

## FMovieSceneChannelData::GetIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 141 · prototype

```
int32 FMovieSceneChannelData::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467281)

Комментарий исходника

```
Attempt to retrieve the index of key from its handle

@param Handle         The handle to retrieve
@return The index of the key, or INDEX_NONE
```

<a id="sym-1470656"></a>

## FMovieSceneChannelData::FindKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 150 · prototype

```
int32 FMovieSceneChannelData::FindKey(FFrameNumber InTime,FFrameNumber InTolerance=0)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467282)

Комментарий исходника

```
Attempt to find a key at a given time and tolerance

@param InTime         The time at which to search
@param InTolerance    A tolerance of frame numbers to allow either side of the specified time
@return The index of the key closest to InTime and within InTolerance, or INDEX_NONE
```

<a id="sym-1470657"></a>

## FMovieSceneChannelData::FindKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 161 · prototype

```
void FMovieSceneChannelData::FindKeys(FFrameNumber InTime,int32 MaxNum,int32 & OutMinIndex,int32 & OutMaxIndex,int32 InTolerance)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467283)

Комментарий исходника

```
Find the range of keys that fall around InTime +/- InTolerance up to a maximum

@param InTime         The time around which to search
@param MaxNum         A maximum number of times to find, starting with those closest to the predicate time
@param OutMin         The earliest index that met the conditions of the search
@param OutMax         The latest index that met the conditions of the search
@param InTolerance    The tolerance range to search around PredicateTime with
```

<a id="sym-1470658"></a>

## FMovieSceneChannelData::GetTotalRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 168 · prototype

```
TRange<FFrameNumber> FMovieSceneChannelData::GetTotalRange() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467287)

Комментарий исходника

```
Compute the total time range of the channel data.

@return The range of this channel data
```

<a id="sym-1470659"></a>

## FMovieSceneChannelData::ChangeFrameResolution

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 177 · prototype

```
void FMovieSceneChannelData::ChangeFrameResolution(FFrameRate SourceRate,FFrameRate DestinationRate)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467288)

Комментарий исходника

```
Convert the frame resolution of a movie scene channel by moving the key times to the equivalent frame time

@param SourceRate      The frame rate the channel is currently in
@param DestinationRate The new frame rate to convert the channel to
```

<a id="sym-1470660"></a>

## FMovieSceneChannelData::GetKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 186 · prototype

```
void FMovieSceneChannelData::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467289)

Комментарий исходника

```
Get all the keys in the given range. Resulting arrays must be the same size where indices correspond to both arrays.

@param WithinRange        The bounds to get keys for
@param OutKeyTimes        Array to receive all key times within the given range
@param OutKeyHandles      Array to receive all key handles within the given range
```

<a id="sym-1470661"></a>

## FMovieSceneChannelData::GetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 194 · prototype

```
void FMovieSceneChannelData::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467290)

Комментарий исходника

```
Get key times for a number of keys in the channel data

@param InHandles          Array of key handles that should have their times set
@param OutKeyTimes        Array of times that should be set for each key handle. Must be exactly the size of InHandles
```

<a id="sym-1470662"></a>

## FMovieSceneChannelData::Offset

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 201 · prototype

```
void FMovieSceneChannelData::Offset(FFrameNumber DeltaTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467291)

Комментарий исходника

```
Offset the channel data by a given delta time

@param DeltaTime     The time to offset by
```

<a id="sym-1470663"></a>

## FMovieSceneChannelData::FMovieSceneChannelData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 212 · prototype

```
FMovieSceneChannelData::FMovieSceneChannelData(FMovieSceneChannel * InChannel,TArray<FFrameNumber> * InTimes,FKeyHandleLookupTable * InKeyHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467278)

Комментарий исходника

```
Constructor that takes a non-owning pointer to an array of times and a key handle map

@param InTimes        A pointer to an array that should be operated on by this class. Externally owned.
@param InKeyHandles   A key handle map used for persistent, order independent identification of keys
@param InChannel      A pointer to the owning channel.
```

<a id="sym-1470664"></a>

## FMovieSceneChannelData::FMovieSceneChannelData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 215 · prototype

```
FMovieSceneChannelData::FMovieSceneChannelData(TArray<FFrameNumber> * InTimes,FKeyHandleLookupTable * InKeyHandles,FMovieSceneChannel * InChannel=nullptr)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467279)

<a id="sym-1470665"></a>

## FMovieSceneChannelData::MoveKeyInternal

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 222 · prototype

```
int32 FMovieSceneChannelData::MoveKeyInternal(int32 KeyIndex,FFrameNumber InNewTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467286)

Комментарий исходника

```
Move the key at index KeyIndex to a new time

@return The index of the key in its new position
```

<a id="sym-1470666"></a>

## FMovieSceneChannelData::AddKeyInternal

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 229 · prototype

```
int32 FMovieSceneChannelData::AddKeyInternal(FFrameNumber InTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467284)

Комментарий исходника

```
Add a new key at the specified time

@return The index of the key in its new position
```

<a id="sym-1470667"></a>

## FMovieSceneChannelData::ReplaceKeyHandlesInternal

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 237 · prototype

```
void FMovieSceneChannelData::ReplaceKeyHandlesInternal(TConstArrayView<int32> KeyIndices,TConstArrayView<FKeyHandle> NewHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467285)

Комментарий исходника

```
Replaces the key handle at the given Index with NewHandle. Fails if the handle is already in use.

@param KeyIndices	The index of the key to replace
@param NewHandles	The key handle instance that should be at the given index.
```

<a id="sym-1470668"></a>

## TMovieSceneChannelData::TMovieSceneChannelData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 272 · function

```
TMovieSceneChannelData::TMovieSceneChannelData(TArray<FFrameNumber> * InTimes,TArray<ValueType> * InValues,FKeyHandleLookupTable * InKeyHandles,FMovieSceneChannel * InChannel=nullptr)
```

AST · строки 272–276

```
273 Инициализирует — : FMovieSceneChannelData(InChannel, InTimes, InKeyHandles), Values(InValues)
275 Вызывает check(Times && Values)
```

<a id="sym-1470669"></a>

## TMovieSceneChannelData::TMovieSceneChannelData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 287 · function

```
TMovieSceneChannelData::TMovieSceneChannelData(TArray<FFrameNumber> * InTimes,TArray<ValueType> * InValues,FMovieSceneChannel * InChannel,FKeyHandleLookupTable * InKeyHandles)
```

AST · строки 287–291

```
288 Инициализирует — : FMovieSceneChannelData(InChannel, InTimes, InKeyHandles), Values(InValues)
290 Вызывает check(Times && Values)
```

<a id="sym-1470670"></a>

## TMovieSceneChannelData::operator TMovieSceneChannelData<const ValueType>

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 297 · function

```
TMovieSceneChannelData::operator TMovieSceneChannelData<const ValueType>()
```

Границы Ctags · строки 297–300

```
299 Возвращает TMovieSceneChannelData<const ValueType>(Times, Values)
```

<a id="sym-1470671"></a>

## TMovieSceneChannelData::GetValues

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 305 · function

```
TArrayView<const ValueType> TMovieSceneChannelData::GetValues() const
```

AST · строки 305–308

```
307 Возвращает *Values
```

<a id="sym-1470672"></a>

## TMovieSceneChannelData::GetValues

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 313 · function

```
TArrayView<ValueType> TMovieSceneChannelData::GetValues()
```

AST · строки 313–316

```
315 Возвращает *Values
```

<a id="sym-1470673"></a>

## TMovieSceneChannelData::AddKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 325 · function

```
int32 TMovieSceneChannelData::AddKey(FFrameNumber InTime,ParamType InValue)
```

AST · строки 325–337

```
327 Объявляет — int32 KeyIndex = AddKeyInternal(InTime);
328 Вызывает Values->Insert(InValue, KeyIndex)
329 Если (OwningChannel && OwningChannel->OnKeyAddedEvent().IsBound())
331   Объявляет — TArray<FKeyAddOrDeleteEventItem> Items;
332   Вызывает Items.Add(FKeyAddOrDeleteEventItem(KeyIndex, InTime))
333   Вызывает OwningChannel->OnKeyAddedEvent().Broadcast(OwningChannel, Items)
336 Возвращает KeyIndex
```

<a id="sym-1470674"></a>

## TMovieSceneChannelData::MoveKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 347 · function

```
int32 TMovieSceneChannelData::MoveKey(int32 KeyIndex,FFrameNumber NewTime,bool bRemoveDuplicateKeys=false)
```

AST · строки 347–350

```
349 Возвращает MoveKey(KeyIndex, NewTime, bRemoveDuplicateKeys, [](const FKeyHandle& KeyHandle){ return true; })
```

<a id="sym-1470675"></a>

## TMovieSceneChannelData::MoveKey::__anon76aca4350202

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 349 · function

```
TMovieSceneChannelData::MoveKey::__anon76aca4350202(const FKeyHandle& KeyHandle)
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — []
349 Возвращает true
```

<a id="sym-1470676"></a>

## TMovieSceneChannelData::MoveKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 353 · function

```
requires std::is_invocable_r_v<bool,TCanRemove,const FKeyHandle &> int32 TMovieSceneChannelData::MoveKey(int32 KeyIndex,FFrameNumber NewTime,bool bRemoveDuplicateKeys,TCanRemove && CanRemove)
```

AST · строки 353–389

```
355 Если (bRemoveDuplicateKeys)
357   Объявляет — FKeyHandle KeyHandle = GetHandle(KeyIndex);
359   Объявляет — TArray<FKeyHandle> KeysToRemove;
360   Объявляет — TArray<FFrameNumber> DummyTimes;
361   Вызывает GetKeys(TRange<FFrameNumber>(NewTime, NewTime), &DummyTimes, &KeysToRemove)
362   Вызывает KeysToRemove.Remove(KeyHandle)
363   Вызывает KeysToRemove.SetNum(Algo::RemoveIf(KeysToRemove, CanRemove))
365   Если (KeysToRemove.Num() > 0)
367     Вызывает DeleteKeys(KeysToRemove)
370   Записывает в KeyIndex значение GetIndex(KeyHandle)
373 Если (KeyIndex == INDEX_NONE)
375   Возвращает KeyIndex
378 Объявляет — int32 NewIndex = MoveKeyInternal(KeyIndex, NewTime);
379 Если (NewIndex != KeyIndex)
383   Объявляет — ValueType OldValue = (*Values)[KeyIndex];
384   Вызывает Values->RemoveAt(KeyIndex, EAllowShrinking::No)
385   Вызывает Values->Insert(OldValue, NewIndex)
388 Возвращает NewIndex
```

<a id="sym-1470677"></a>

## TMovieSceneChannelData::SetKeyTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 398 · function

```
int32 TMovieSceneChannelData::SetKeyTime(int32 KeyIndex,FFrameNumber InNewTime)
```

Возвращает результат MoveKey с аргументами KeyIndex, InNewTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает MoveKey(KeyIndex, InNewTime)
```

<a id="sym-1470678"></a>

## TMovieSceneChannelData::RemapTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 410 · function

```
void TMovieSceneChannelData::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 410–478

```
412 Объявляет — using namespace UE::MovieScene;
414 Объявляет — const int32 Num = Times->Num();
415 Если (Num == 0)
417   Завершает вызов без значения
420 Объявляет — bool bIsSorted = true;
422 Объявляет — int32 Index = 0;
426 Объявляет — FFrameNumber& NewTime = (*Times)[Index];
427 Объявляет — FFrameNumber OldTime = NewTime;
429 Записывает в NewTime значение Retimer.RemapTime(OldTime)
430 Вызывает OnRemapChannelKeyTime(OwningChannel, Retimer, OldTime, NewTime, (*Values)[Index])
432 Операция — ++Index
435 Цикл — for ( ; Index < Num; ++Index)
437   Объявляет — FFrameNumber& NewTime = (*Times)[Index];
438   Объявляет — FFrameNumber OldTime = NewTime;
439   Объявляет — FFrameNumber Previous = (*Times)[Index-1];
441   Записывает в NewTime значение Retimer.RemapTime(OldTime)
442   Обновляет bIsSorted операцией &= с NewTime >= Previous
444   Вызывает OnRemapChannelKeyTime(OwningChannel, Retimer, OldTime, NewTime, (*Values)[Index])
448 Если (!bIsSorted)
451   Объявляет — TArray<int32, TInlineAllocator<128>> Indices;
452   Цикл — for (int32 Index = 0; Index < Num; ++Index)
454     Вызывает Indices.Add(Index)
457   Вызывает Algo::Sort(Indices, [this](int32 A, int32 B){ return (*Times)[A] < (*Times)[B]; })
461   Цикл — for (int32 Index = 0; Index < Num; ++Index)
463     Вызывает KeyHandles->MoveHandle(Index, Indices[Index])
467   Цикл — for (int32 Index = 0; Index < Num; ++Index)
469     Цикл с условием — while (Indices[Index] != Index)
471       Объявляет — const int32 DestIndex = Indices[Index];
472       Вызывает Swap((*Times)[Index], (*Times)[DestIndex])
473       Вызывает Swap((*Values)[Index], (*Values)[DestIndex])
474       Вызывает Swap(Indices[Index], Indices[DestIndex])
```

<a id="sym-1470679"></a>

## TMovieSceneChannelData::RemapTimes::__anon76aca4350302

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 457 · function

```
TMovieSceneChannelData::RemapTimes::__anon76aca4350302(int32 A, int32 B)
```

Лямбда AST · строки 457–459

```
457 Захват лямбды — [this]
458 Возвращает (*Times)[A] < (*Times)[B]
```

<a id="sym-1470680"></a>

## TMovieSceneChannelData::ReplaceKeyHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 486 · function

```
void TMovieSceneChannelData::ReplaceKeyHandle(int32 KeyIndex,FKeyHandle NewHandle)
```

AST · строки 486–489

```
488 Вызывает ReplaceKeyHandles(TConstArrayView<int32>(&KeyIndex, 1), TConstArrayView<FKeyHandle>(&NewHandle, 1))
```

<a id="sym-1470681"></a>

## TMovieSceneChannelData::ReplaceKeyHandles

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 496 · function

```
void TMovieSceneChannelData::ReplaceKeyHandles(TConstArrayView<int32> KeyIndices,TConstArrayView<FKeyHandle> NewHandles)
```

Передаёт управление ReplaceKeyHandlesInternal с аргументами KeyIndices, NewHandles. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает ReplaceKeyHandlesInternal(KeyIndices, NewHandles)
```

<a id="sym-1470682"></a>

## TMovieSceneChannelData::RemoveKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 506 · function

```
void TMovieSceneChannelData::RemoveKey(int32 KeyIndex)
```

AST · строки 506–523

```
508 Вызывает check(Times->IsValidIndex(KeyIndex))
509 Если (OwningChannel && OwningChannel->OnKeyDeletedEvent().IsBound())
511   Объявляет — const FFrameNumber Time = (*Times)[KeyIndex];
512   Объявляет — TArray<FKeyAddOrDeleteEventItem> Items;
513   Вызывает Items.Add(FKeyAddOrDeleteEventItem(KeyIndex, Time))
514   Вызывает OwningChannel->OnKeyDeletedEvent().Broadcast(OwningChannel, Items)
516 Вызывает Times->RemoveAt(KeyIndex, EAllowShrinking::No)
517 Вызывает Values->RemoveAt(KeyIndex, EAllowShrinking::No)
519 Если (KeyHandles)
521   Вызывает KeyHandles->DeallocateHandle(KeyIndex)
```

<a id="sym-1470683"></a>

## TMovieSceneChannelData::UpdateOrAddKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 532 · function

```
FKeyHandle TMovieSceneChannelData::UpdateOrAddKey(FFrameNumber InTime,ParamType InValue)
```

AST · строки 532–545

```
534 Объявляет — int32 ExistingKey = FindKey(InTime);
535 Если (ExistingKey != INDEX_NONE)
537   Записывает в (*Values)[ExistingKey] значение InValue
539 Иначе
541   Записывает в ExistingKey значение AddKey(InTime, InValue)
544 Возвращает GetHandle(ExistingKey)
```

<a id="sym-1470684"></a>

## TMovieSceneChannelData::UpdateOrAddKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 554 · function

```
void TMovieSceneChannelData::UpdateOrAddKeys(const TArrayView<const FFrameNumber> InTimes,const TArrayView<ValueType> InValues)
```

AST · строки 554–605

```
556 Вызывает check(InTimes.Num() == InValues.Num())
557 Объявляет — const int32 UpdateNum = InTimes.Num();
558 Объявляет — int32 CurrIdx = 0;
559 Объявляет — int32 UpdateIdx = 0;
561 Цикл с условием — while (true)
563   Если (UpdateIdx == UpdateNum)
566     Выходит из ближайшего цикла или switch — break;
569   Если (CurrIdx == Times->Num())
572     Вызывает Times->Append(InTimes.RightChop(UpdateIdx))
573     Вызывает Values->Append(InValues.RightChop(UpdateIdx))
574     Выходит из ближайшего цикла или switch — break;
576   Если ((*Times)[CurrIdx] == InTimes[UpdateIdx])
579     Записывает в (*Values)[CurrIdx] значение InValues[UpdateIdx]
580     Операция — CurrIdx++
581     Операция — UpdateIdx++
582     Переходит к следующей итерации — continue;
584   Если ((*Times)[CurrIdx] > InTimes[UpdateIdx])
587     Вызывает Times->Insert(InTimes[UpdateIdx], CurrIdx)
588     Вызывает Values->Insert(InValues[UpdateIdx], CurrIdx)
589     Операция — CurrIdx++
590     Операция — UpdateIdx++
591     Переходит к следующей итерации — continue;
593   Если ((*Times)[CurrIdx] < InTimes[UpdateIdx])
596     Операция — CurrIdx++
597     Переходит к следующей итерации — continue;
600 Вызывает KeyHandles->Reset()
601 Цикл — for (int32 Index = 0; Index < Times->Num(); ++Index)
603   Вызывает KeyHandles->AllocateHandle(Index)
```

<a id="sym-1470685"></a>

## TMovieSceneChannelData::SetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 613 · function

```
void TMovieSceneChannelData::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 613–625

```
615 Вызывает check(InHandles.Num() == InKeyTimes.Num())
617 Цикл — for (int32 Index = 0; Index < InHandles.Num(); ++Index)
619   Объявляет — const int32 KeyIndex = GetIndex(InHandles[Index]);
620   Если (KeyIndex != INDEX_NONE)
622     Вызывает MoveKey(KeyIndex, InKeyTimes[Index])
```

<a id="sym-1470686"></a>

## TMovieSceneChannelData::DuplicateKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 633 · function

```
void TMovieSceneChannelData::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 633–651

```
635 Цикл — for (int32 Index = 0; Index < InHandles.Num(); ++Index)
637   Объявляет — const int32 KeyIndex = GetIndex(InHandles[Index]);
638   Если (KeyIndex == INDEX_NONE)
641     Записывает в OutNewHandles[Index] значение FKeyHandle::Invalid()
643   Иначе
646     Объявляет — auto KeyCopy = (*Values)[KeyIndex];
647     Объявляет — int32 NewKeyIndex = AddKey((*Times)[KeyIndex], MoveTemp(KeyCopy));
648     Записывает в OutNewHandles[Index] значение GetHandle(NewKeyIndex)
```

<a id="sym-1470687"></a>

## TMovieSceneChannelData::DeleteKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 658 · function

```
void TMovieSceneChannelData::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 658–668

```
660 Цикл — for (int32 Index = 0; Index < InHandles.Num(); ++Index)
662   Объявляет — const int32 KeyIndex = GetIndex(InHandles[Index]);
663   Если (KeyIndex != INDEX_NONE)
665     Вызывает RemoveKey(KeyIndex)
```

<a id="sym-1470688"></a>

## TMovieSceneChannelData::DeleteKeysFrom

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 677 · function

```
void TMovieSceneChannelData::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 677–703

```
679 Объявляет — TArray<FFrameNumber> OutKeyTimes;
680 Объявляет — TArray<FKeyHandle> OutKeyHandles;
681 Вызывает GetKeys(TRange<FFrameNumber>::All(), &OutKeyTimes, &OutKeyHandles)
683 Объявляет — TArray<FKeyHandle> KeysToRemove;
684 Цикл — for (int32 Index = 0; Index < OutKeyTimes.Num(); ++Index)
686   Если (bDeleteKeysBefore)
688     Если (OutKeyTimes[Index] < InTime)
690       Вызывает KeysToRemove.Add(OutKeyHandles[Index])
693   Иначе
695     Если (OutKeyTimes[Index] > InTime)
697       Вызывает KeysToRemove.Add(OutKeyHandles[Index])
702 Вызывает DeleteKeys(KeysToRemove)
```

<a id="sym-1470689"></a>

## TMovieSceneChannelData::Reset

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 708 · function

```
void TMovieSceneChannelData::Reset()
```

AST · строки 708–726

```
710 Если (OwningChannel && OwningChannel->OnKeyDeletedEvent().IsBound())
712   Объявляет — TArray<FKeyAddOrDeleteEventItem> Items;
713   Цикл — for (int32 Index = 0; Index < Times->Num(); ++Index)
715     Объявляет — const FFrameNumber Time = (*Times)[Index];
716     Вызывает Items.Add(FKeyAddOrDeleteEventItem(Index, Time))
718   Вызывает OwningChannel->OnKeyDeletedEvent().Broadcast(OwningChannel, Items)
720 Вызывает Times->Reset()
721 Вызывает Values->Reset()
722 Если (KeyHandles)
724   Вызывает KeyHandles->Reset()
```

<a id="sym-1470690"></a>

## TMovieSceneChannelData::TMovieSceneChannelData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 752 · function

```
TMovieSceneChannelData::TMovieSceneChannelData(const TArray<FFrameNumber> * InTimes,const TArray<ValueType> * InValues)
```

AST · строки 752–756

```
753 Инициализирует — : Times(InTimes), Values(InValues)
755 Вызывает check(Times && Values)
```

<a id="sym-1470691"></a>

## TMovieSceneChannelData::GetTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 761 · function

```
TArrayView<const FFrameNumber> TMovieSceneChannelData::GetTimes() const
```

AST · строки 761–764

```
763 Возвращает *Times
```

<a id="sym-1470692"></a>

## TMovieSceneChannelData::GetValues

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 769 · function

```
TArrayView<const ValueType> TMovieSceneChannelData::GetValues() const
```

AST · строки 769–772

```
771 Возвращает *Values
```

<a id="sym-1470693"></a>

## TMovieSceneChannelData::FindKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 781 · function

```
int32 TMovieSceneChannelData::FindKey(FFrameNumber InTime,FFrameNumber InTolerance=0) const
```

AST · строки 781–786

```
783 Объявляет — int32 MinIndex = 0, MaxIndex = 0;
784 Вызывает UE::MovieScene::FindRange(*Times, InTime, InTolerance, 1, MinIndex, MaxIndex)
785 Возвращает MinIndex
```

<a id="sym-1470694"></a>

## TMovieSceneChannelData::FindKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 797 · function

```
void TMovieSceneChannelData::FindKeys(FFrameNumber InTime,int32 MaxNum,int32 & OutMinIndex,int32 & OutMaxIndex,FFrameNumber InTolerance) const
```

Передаёт управление UE::MovieScene::FindRange с аргументами *Times, InTime, InTolerance, MaxNum, OutMinIndex, OutMaxIndex. Сам вызов записан как отдельная инструкция.

AST · строки 797–800

```
799 Вызывает UE::MovieScene::FindRange(*Times, InTime, InTolerance, MaxNum, OutMinIndex, OutMaxIndex)
```

<a id="sym-1470695"></a>

## TMovieSceneChannelData::GetTotalRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelData.h, строка 807 · function

```
TRange<FFrameNumber> TMovieSceneChannelData::GetTotalRange() const
```

AST · строки 807–810

```
809 Возвращает Times->Num() ? TRange<FFrameNumber>((*Times)[0], TRangeBound<FFrameNumber>::Inclusive((*Times)[Times->Num()-1])) : TRange<FFrameNumber>::Empty()
```

<a id="sym-1470696"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorData.h, строка 27 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(FText,FGetMovieSceneTooltipText,IMovieScenePlayer *,FGuid,FMovieSceneSequenceID)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetMovieSceneTooltipText,IMovieScenePlayer *,FGuid,FMovieSceneSequenceID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1470697"></a>

## FMovieSceneChannelMetaData::FMovieSceneChannelMetaData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorData.h, строка 36 · prototype

```
FMovieSceneChannelMetaData::FMovieSceneChannelMetaData()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467292)

Комментарий исходника

```
Default Constructor
```

<a id="sym-1470698"></a>

## FMovieSceneChannelMetaData::FMovieSceneChannelMetaData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorData.h, строка 46 · prototype

```
FMovieSceneChannelMetaData::FMovieSceneChannelMetaData(FName InName,FText InDisplayText,FText InGroup=FText (),bool bInEnabled=true)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467293)

Комментарий исходника

```
Construction from a name and display text. Necessary when there is more than one channel.

@param InName           The unique name of this channel within the section
@param InDisplayText    Text to display on the sequencer node tree
@param InGroup          (Optional) When not empty, specifies a name to group channels by
@param bInEnabled        (Optional) When true the channel is enabled, if false it is not.
```

<a id="sym-1470699"></a>

## FMovieSceneChannelMetaData::SetIdentifiers

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorData.h, строка 55 · prototype

```
void FMovieSceneChannelMetaData::SetIdentifiers(FName InName,FText InDisplayText,FText InGroup=FText ())
```

[Разбор связанной реализации](symbols-1468.md#sym-1467294)

Комментарий исходника

```
Set the identifiers for this editor data

@param InName           The unique name of this channel within the section
@param InDisplayText    Text to display on the sequencer node tree
@param InGroup          (Optional) When not empty, specifies a name to group channels by
```

<a id="sym-1470700"></a>

## FMovieSceneChannelMetaData::GetPropertyMetaData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorData.h, строка 62 · prototype

```
FString FMovieSceneChannelMetaData::GetPropertyMetaData(const FName & InKey) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467295)

Комментарий исходника

```
Get property metadata that corresponds to the given key.

@param InKey The requested key to get metadata for
```

<a id="sym-1470701"></a>

## FMovieSceneChannelMetaData::GetOffsetTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorData.h, строка 67 · prototype

```
FFrameNumber FMovieSceneChannelMetaData::GetOffsetTime(const UMovieSceneSection * InSection) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467296)

Комментарий исходника

```
Get the amount that all of this channel's keys are offset by
```

<a id="sym-1470702"></a>

## TMovieSceneExternalValue::TMovieSceneExternalValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorData.h, строка 133 · function

```
TMovieSceneExternalValue::TMovieSceneExternalValue()
```

AST · строки 133–134

```
134 Пустое тело функции.
```

<a id="sym-1470703"></a>

## TMovieSceneExternalValue::Make

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorData.h, строка 142 · function

```
TMovieSceneExternalValue<T> TMovieSceneExternalValue::Make()
```

AST · строки 142–147

```
144 Объявляет — TMovieSceneExternalValue<T> Result;
145 Записывает в Result.OnGetExternalValue значение GetValue
146 Возвращает Result
```

<a id="sym-1470704"></a>

## TMovieSceneExternalValue::GetValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorData.h, строка 156 · function

```
TOptional<T> TMovieSceneExternalValue::GetValue(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 156–159

```
158 Возвращает Bindings ? Bindings->GetCurrentValue<T>(InObject) : TOptional<T>()
```

<a id="sym-1470705"></a>

## FMovieSceneChannelEditorDataEntry::FMovieSceneChannelEditorDataEntry

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 26 · function

```
FMovieSceneChannelEditorDataEntry::FMovieSceneChannelEditorDataEntry(const ChannelType & Channel)
```

AST · строки 26–29

```
28 Вызывает ConstructExtendedEditorDataArray<ChannelType>((typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType*)nullptr)
```

<a id="sym-1470706"></a>

## FMovieSceneChannelEditorDataEntry::GetMetaData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 34 · function

```
TArrayView<const FMovieSceneChannelMetaData> FMovieSceneChannelEditorDataEntry::GetMetaData() const
```

AST · строки 34–37

```
36 Возвращает MetaDataArray
```

<a id="sym-1470707"></a>

## FMovieSceneChannelEditorDataEntry::GetExtendedEditorData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 42 · function

```
const void * FMovieSceneChannelEditorDataEntry::GetExtendedEditorData(int32 ChannelIndex) const
```

AST · строки 42–49

```
44 Если (ExtendedEditorDataArray.IsValid())
46   Возвращает ExtendedEditorDataArray->GetChannel(ChannelIndex)
48 Возвращает nullptr
```

<a id="sym-1470708"></a>

## FMovieSceneChannelEditorDataEntry::AddMetaData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 57 · function

```
void FMovieSceneChannelEditorDataEntry::AddMetaData(const FMovieSceneChannelMetaData & MetaData)
```

AST · строки 57–69

```
59 Операция — static_assert(std::is_same_v<typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType, void>, "Must supply extended editor data according to the channel's traits.");
62 Объявляет — FMovieSceneChannelMetaData& AddedMetaData = MetaDataArray.Add_GetRef(MetaData);
65 Если (!TMovieSceneChannelTraits<ChannelType>::SupportsKeying)
67   Записывает в AddedMetaData.bCanBeKeyed значение false
```

<a id="sym-1470709"></a>

## FMovieSceneChannelEditorDataEntry::AddMetaData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 75 · function

```
void FMovieSceneChannelEditorDataEntry::AddMetaData(const FMovieSceneChannelMetaData & MetaData,ExtendedEditorDataType && InExtendedEditorData)
```

AST · строки 75–89

```
78 Объявляет — FMovieSceneChannelMetaData& AddedMetaData = MetaDataArray.Add_GetRef(MetaData);
81 Если (!TMovieSceneChannelTraits<ChannelType>::SupportsKeying)
83   Записывает в AddedMetaData.bCanBeKeyed значение false
87 Объявляет — auto& TypedImpl = static_cast<TMovieSceneExtendedEditorDataArray<ChannelType>&>(ExtendedEditorDataArray.GetValue());
88 Вызывает TypedImpl.Data.Add(Forward<ExtendedEditorDataType>(InExtendedEditorData))
```

<a id="sym-1470710"></a>

## FMovieSceneChannelEditorDataEntry::SetExtendedEditorData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 95 · function

```
void FMovieSceneChannelEditorDataEntry::SetExtendedEditorData(int32 EntryIndex,ExtendedEditorDataType && InExtendedEditorData)
```

AST · строки 95–100

```
98 Объявляет — auto& TypedImpl = static_cast<TMovieSceneExtendedEditorDataArray<ChannelType>&>(ExtendedEditorDataArray.GetValue());
99 Записывает в TypedImpl.Data[EntryIndex] значение Forward<ExtendedEditorDataType>(InExtendedEditorData)
```

<a id="sym-1470711"></a>

## FMovieSceneChannelEditorDataEntry::GetAllExtendedEditorData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 106 · function

```
TArrayView<const typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType> FMovieSceneChannelEditorDataEntry::GetAllExtendedEditorData() const
```

AST · строки 106–112

```
108 Операция — static_assert(!std::is_same_v<typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType, void>, "This channel type does not define any extended editor data.");
110 Объявляет — const auto& TypedImpl = static_cast<const TMovieSceneExtendedEditorDataArray<ChannelType>&>(ExtendedEditorDataArray.GetValue());
111 Возвращает TypedImpl.Data
```

<a id="sym-1470712"></a>

## FMovieSceneChannelEditorDataEntry::ConstructExtendedEditorDataArray

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 118 · function

```
void FMovieSceneChannelEditorDataEntry::ConstructExtendedEditorDataArray(ExtendedEditorDataType *)
```

AST · строки 118–121

```
120 Записывает в ExtendedEditorDataArray значение TMovieSceneExtendedEditorDataArray<ChannelType>()
```

<a id="sym-1470713"></a>

## FMovieSceneChannelEditorDataEntry::ConstructExtendedEditorDataArray

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 124 · function

```
void FMovieSceneChannelEditorDataEntry::ConstructExtendedEditorDataArray(void *)
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-1470714"></a>

## FMovieSceneChannelEditorDataEntry::IMovieSceneExtendedEditorDataArray::~IMovieSceneExtendedEditorDataArray

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 140 · prototype

```
FMovieSceneChannelEditorDataEntry::IMovieSceneExtendedEditorDataArray::~IMovieSceneExtendedEditorDataArray()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1470715"></a>

## FMovieSceneChannelEditorDataEntry::IMovieSceneExtendedEditorDataArray::GetChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 141 · prototype

```
const void * FMovieSceneChannelEditorDataEntry::IMovieSceneExtendedEditorDataArray::GetChannel(int32 Index) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1470716"></a>

## FMovieSceneChannelEditorDataEntry::TMovieSceneExtendedEditorDataArray::GetChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 149 · function

```
const void * FMovieSceneChannelEditorDataEntry::TMovieSceneExtendedEditorDataArray::GetChannel(int32 Index) const
```

AST · строки 149–149

```
149 Возвращает &Data[Index]
```

<a id="sym-1470717"></a>

## FMovieSceneChannelEditorDataEntry::FMovieSceneChannelEditorDataEntry

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelEditorDataEntry.h, строка 164 · function

```
FMovieSceneChannelEditorDataEntry::FMovieSceneChannelEditorDataEntry(const ChannelType &)
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1470718"></a>

## FMovieSceneChannelHandle::FMovieSceneChannelHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 24 · prototype

```
FMovieSceneChannelHandle::FMovieSceneChannelHandle()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467297)

Комментарий исходника

```
Default constructor
```

<a id="sym-1470719"></a>

## FMovieSceneChannelHandle::FMovieSceneChannelHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 29 · prototype

```
FMovieSceneChannelHandle::FMovieSceneChannelHandle(TWeakPtr<FMovieSceneChannelProxy> InWeakChannelProxy,FName InChannelTypeName,int32 InChannelIndex)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467298)

Комментарий исходника

```
Construction from a weak channel proxy, the channel's type, and its index
```

<a id="sym-1470720"></a>

## operator ==

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 36 · function

```
bool operator ==(const FMovieSceneChannelHandle & A,const FMovieSceneChannelHandle & B)
```

AST · строки 36–47

```
38 Если (A.ChannelIndex == B.ChannelIndex && A.ChannelTypeName == B.ChannelTypeName)
40   Объявляет — FMovieSceneChannelProxy* ProxyA = A.WeakChannelProxy.Pin().Get();
41   Объявляет — FMovieSceneChannelProxy* ProxyB = B.WeakChannelProxy.Pin().Get();
44   Возвращает ProxyA && ProxyA == ProxyB
46 Возвращает false
```

<a id="sym-1470721"></a>

## operator !=

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 52 · function

```
bool operator !=(const FMovieSceneChannelHandle & A,const FMovieSceneChannelHandle & B)
```

AST · строки 52–55

```
54 Возвращает !(A == B)
```

<a id="sym-1470722"></a>

## FMovieSceneChannelHandle::TrackChannelTypeName

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 58 · function

```
void FMovieSceneChannelHandle::TrackChannelTypeName()
```

AST · строки 58–63

```
60 Ветка препроцессора — #if DO_CHECK
61   Вызывает TrackChannelTypeNameInternal(ChannelType::StaticStruct())
```

<a id="sym-1470723"></a>

## FMovieSceneChannelHandle::Cast

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 71 · prototype

```
TMovieSceneChannelHandle<OtherChannelType> FMovieSceneChannelHandle::Cast() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470741)

Комментарий исходника

```
Cast this handle to a handle of a related type. Callee is responsible for ensuring that the type's are compatible.
```

<a id="sym-1470724"></a>

## FMovieSceneChannelHandle::GetChannelTypeName

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 76 · prototype

```
FName FMovieSceneChannelHandle::GetChannelTypeName() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467300)

Комментарий исходника

```
Access this channel's type identifier
```

<a id="sym-1470725"></a>

## FMovieSceneChannelHandle::GetChannelIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 81 · prototype

```
int32 FMovieSceneChannelHandle::GetChannelIndex() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467301)

Комментарий исходника

```
Access this channel's index
```

<a id="sym-1470726"></a>

## FMovieSceneChannelHandle::Get

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 88 · prototype

```
FMovieSceneChannel * FMovieSceneChannelHandle::Get() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467299)

Комментарий исходника

```
Get the channel pointer this handle represents.

@return the channel's pointer, or nullptr if the proxy it was created with is no longer alive.
```

<a id="sym-1470727"></a>

## FMovieSceneChannelHandle::GetChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 93 · function

```
FMovieSceneChannelProxy * FMovieSceneChannelHandle::GetChannelProxy() const
```

AST · строки 93–96

```
95 Возвращает WeakChannelProxy.Pin().Get()
```

<a id="sym-1470728"></a>

## FMovieSceneChannelHandle::GetMetaData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 105 · prototype

```
const FMovieSceneChannelMetaData * FMovieSceneChannelHandle::GetMetaData() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467302)

Комментарий исходника

```
Get the meta data associated with this channel

@return the channel's meta data, or nullptr if the proxy it was created with is no longer alive.
```

<a id="sym-1470729"></a>

## FMovieSceneChannelHandle::GetExtendedEditorData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 112 · prototype

```
const void * FMovieSceneChannelHandle::GetExtendedEditorData() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467303)

Комментарий исходника

```
Get the extended editor data associated with this channel

@return the channel's extended editor data, or nullptr if the proxy it was created with is no longer alive.
```

<a id="sym-1470730"></a>

## FMovieSceneChannelHandle::TrackChannelTypeNameInternal

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 119 · prototype

```
void FMovieSceneChannelHandle::TrackChannelTypeNameInternal(UStruct * ChannelType)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467304)

<a id="sym-1470731"></a>

## FMovieSceneChannelHandle::GetChannelTypeByName

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 120 · prototype

```
UStruct * FMovieSceneChannelHandle::GetChannelTypeByName(FName ChannelName)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467305)

<a id="sym-1470732"></a>

## FMovieSceneChannelHandle::IsCastValidInternal

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 121 · prototype

```
bool FMovieSceneChannelHandle::IsCastValidInternal(UStruct * OtherType) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467306)

<a id="sym-1470733"></a>

## FMovieSceneChannelHandle::IsCastValid

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 124 · function

```
bool FMovieSceneChannelHandle::IsCastValid() const
```

AST · строки 124–127

```
126 Возвращает IsCastValidInternal(OtherChannelType::StaticStruct())
```

<a id="sym-1470734"></a>

## TMovieSceneChannelHandle::TMovieSceneChannelHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 153 · function

```
TMovieSceneChannelHandle::TMovieSceneChannelHandle()
```

AST · строки 153–154

```
154 Пустое тело функции.
```

<a id="sym-1470735"></a>

## TMovieSceneChannelHandle::TMovieSceneChannelHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 156 · function

```
TMovieSceneChannelHandle::TMovieSceneChannelHandle(TWeakPtr<FMovieSceneChannelProxy> InWeakChannelProxy,FName InName,int32 InChannelIndex)
```

AST · строки 156–158

```
157 Инициализирует — : FMovieSceneChannelHandle(InWeakChannelProxy, InName, InChannelIndex)
158 Пустое тело функции.
```

<a id="sym-1470736"></a>

## TMovieSceneChannelHandle::TMovieSceneChannelHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 168 · function

```
TMovieSceneChannelHandle::TMovieSceneChannelHandle()
```

AST · строки 168–169

```
169 Пустое тело функции.
```

<a id="sym-1470737"></a>

## TMovieSceneChannelHandle::TMovieSceneChannelHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 174 · function

```
TMovieSceneChannelHandle::TMovieSceneChannelHandle(TWeakPtr<FMovieSceneChannelProxy> InWeakChannelProxy,int32 InChannelIndex)
```

AST · строки 174–176

```
175 Инициализирует — : TMovieSceneChannelHandle<typename ChannelType::Super>(InWeakChannelProxy, ChannelType::StaticStruct()->GetFName(), InChannelIndex)
176 Пустое тело функции.
```

<a id="sym-1470738"></a>

## TMovieSceneChannelHandle::Get

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 183 · function

```
ChannelType * TMovieSceneChannelHandle::Get() const
```

AST · строки 183–186

```
185 Возвращает static_cast<ChannelType*>(FMovieSceneChannelHandle::Get())
```

<a id="sym-1470739"></a>

## TMovieSceneChannelHandle::GetExtendedEditorData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 195 · function

```
const typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType * TMovieSceneChannelHandle::GetExtendedEditorData() const
```

AST · строки 195–198

```
197 Возвращает static_cast<const typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType*>(FMovieSceneChannelHandle::GetExtendedEditorData())
```

<a id="sym-1470740"></a>

## TMovieSceneChannelHandle::TMovieSceneChannelHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 204 · function

```
TMovieSceneChannelHandle::TMovieSceneChannelHandle(TWeakPtr<FMovieSceneChannelProxy> InWeakChannelProxy,FName InChannelTypeName,int32 InChannelIndex)
```

AST · строки 204–206

```
205 Инициализирует — : TMovieSceneChannelHandle<typename ChannelType::Super>(InWeakChannelProxy, InChannelTypeName, InChannelIndex)
206 Пустое тело функции.
```

<a id="sym-1470741"></a>

## FMovieSceneChannelHandle::Cast

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelHandle.h, строка 213 · function

```
TMovieSceneChannelHandle<OtherChannelType> FMovieSceneChannelHandle::Cast() const
```

AST · строки 213–220

```
215 Ветка препроцессора — #if DO_CHECK
216   Вызывает checkf(IsCastValid<OtherChannelType>(), TEXT("Invalid cast between unrelated channel types"))
219 Возвращает TMovieSceneChannelHandle<OtherChannelType>(WeakChannelProxy, ChannelTypeName, ChannelIndex)
```

<a id="sym-1470742"></a>

## UMovieSceneChannelOverrideContainer::InitializeOverride

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelOverrideContainer.h, строка 55 · function

```
void UMovieSceneChannelOverrideContainer::InitializeOverride(FMovieSceneChannel * InChannel)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1470743"></a>

## UMovieSceneChannelOverrideContainer::SupportsOverride

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelOverrideContainer.h, строка 58 · function

```
bool UMovieSceneChannelOverrideContainer::SupportsOverride(FName DefaultChannelTypeName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1470744"></a>

## UMovieSceneChannelOverrideContainer::ImportEntityImpl

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelOverrideContainer.h, строка 61 · function

```
void UMovieSceneChannelOverrideContainer::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & OverrideParams,const UE::MovieScene::FEntityImportParams & ImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

Границы Ctags · строки 61–63

```
63 Пустое тело функции.
```

<a id="sym-1470745"></a>

## UMovieSceneChannelOverrideContainer::GetChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelOverrideContainer.h, строка 66 · function

```
const FMovieSceneChannel * UMovieSceneChannelOverrideContainer::GetChannel() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–66

```
66 Возвращает nullptr
```

<a id="sym-1470746"></a>

## UMovieSceneChannelOverrideContainer::GetChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelOverrideContainer.h, строка 68 · function

```
FMovieSceneChannel * UMovieSceneChannelOverrideContainer::GetChannel()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 68–68

```
68 Возвращает nullptr
```

<a id="sym-1470747"></a>

## UMovieSceneChannelOverrideContainer::AddChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelOverrideContainer.h, строка 72 · function

```
FMovieSceneChannelHandle UMovieSceneChannelOverrideContainer::AddChannelProxy(FName ChannelName,FMovieSceneChannelProxyData & ProxyData,const FMovieSceneChannelMetaData & MetaData)
```

Возвращает результат FMovieSceneChannelHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает FMovieSceneChannelHandle()
```

<a id="sym-1470748"></a>

## UMovieSceneChannelOverrideContainer::AddChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelOverrideContainer.h, строка 74 · function

```
void UMovieSceneChannelOverrideContainer::AddChannelProxy(FName ChannelName,FMovieSceneChannelProxyData & ProxyData)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1470749"></a>

## UMovieSceneChannelOverrideContainer::GetOverrideCandidates

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelOverrideContainer.h, строка 82 · prototype

```
void UMovieSceneChannelOverrideContainer::GetOverrideCandidates(FName InDefaultChannelTypeName,FOverrideCandidates & OutCandidates)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467307)

Комментарий исходника

```
Get a list of channel overrides that can work in the place of the given channel type
```

<a id="sym-1470750"></a>

## FMovieSceneChannelEntry::GetChannelTypeName

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 33 · function

```
FName FMovieSceneChannelEntry::GetChannelTypeName() const
```

AST · строки 33–36

```
35 Возвращает ChannelTypeName
```

<a id="sym-1470751"></a>

## FMovieSceneChannelEntry::GetChannels

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 41 · function

```
TArrayView<FMovieSceneChannel * const> FMovieSceneChannelEntry::GetChannels() const
```

AST · строки 41–44

```
43 Возвращает Channels
```

<a id="sym-1470752"></a>

## FMovieSceneChannelEntry::GetAllExtendedEditorData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 52 · function

```
TArrayView<const typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType> FMovieSceneChannelEntry::GetAllExtendedEditorData() const
```

AST · строки 52–56

```
54 Вызывает check(ChannelType::StaticStruct()->GetFName() == ChannelTypeName)
55 Возвращает FMovieSceneChannelEditorDataEntry::GetAllExtendedEditorData<ChannelType>()
```

<a id="sym-1470753"></a>

## FMovieSceneChannelEntry::FMovieSceneChannelEntry

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 68 · function

```
FMovieSceneChannelEntry::FMovieSceneChannelEntry(FName InChannelTypeName,const ChannelType & Channel)
```

AST · строки 68–71

```
69 Инициализирует — : FMovieSceneChannelEditorDataEntry(Channel) , ChannelTypeName(InChannelTypeName)
71 Пустое тело функции.
```

<a id="sym-1470754"></a>

## FMovieSceneChannelProxyData::Add

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 97 · function

```
void FMovieSceneChannelProxyData::Add(ChannelType & InChannel,const FMovieSceneChannelMetaData & InMetaData)
```

AST · строки 97–106

```
99 Операция — static_assert(std::is_same_v<typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType, void>, "Must supply extended editor data according to the channel's traits.");
100 Операция — static_assert(!std::is_same_v<ChannelType, FMovieSceneChannel>, "Cannot add channels by their base FMovieSceneChannel type.");
103 Объявляет — const int32 ChannelTypeIndex = AddInternal(InChannel);
105 Вызывает Entries[ChannelTypeIndex].AddMetaData<ChannelType>(InMetaData)
```

<a id="sym-1470755"></a>

## FMovieSceneChannelProxyData::AddWithDefaultEditorData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 115 · function

```
FMovieSceneChannelHandle FMovieSceneChannelProxyData::AddWithDefaultEditorData(ChannelType & InChannel,const FMovieSceneChannelMetaData & InMetaData)
```

AST с фрагментами · строки 115–127

```
117 Операция — static_assert(!std::is_same_v<typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType, void>, "This method is for channels with typed editor data. You *must* call SetExtendedEditorData afterwards.");
118 Операция — static_assert(!std::is_same_v<ChannelType, FMovieSceneChannel>, "Cannot add channels by their base FMovieSceneChannel type.");
121 Объявляет — const int32 ChannelTypeIndex = AddInternal(InChannel);
123 Вызывает Entries[ChannelTypeIndex].AddMetaData<ChannelType>(InMetaData, typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType())
125 Объявляет — const FName ChannelTypeName = ChannelType::StaticStruct()->GetFName();
126 Возвращает FMovieSceneChannelHandle(nullptr, ChannelTypeName, Entries[ChannelTypeIndex].GetChannels().Num() - 1)
```

<a id="sym-1470756"></a>

## FMovieSceneChannelProxyData::Add

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 137 · function

```
void FMovieSceneChannelProxyData::Add(ChannelType & InChannel,const FMovieSceneChannelMetaData & InMetaData,ExtendedEditorDataType && InExtendedEditorData)
```

AST · строки 137–146

```
139 Операция — static_assert(!std::is_same_v<typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType, void>, "Must supply typed editor data according to the channel's traits. Define TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType to use this function.");
140 Операция — static_assert(!std::is_same_v<ChannelType, FMovieSceneChannel>, "Cannot add channels by their base FMovieSceneChannel type.");
143 Объявляет — const int32 ChannelTypeIndex = AddInternal(InChannel);
145 Вызывает Entries[ChannelTypeIndex].AddMetaData<ChannelType>(InMetaData, Forward<ExtendedEditorDataType>(InExtendedEditorData))
```

<a id="sym-1470757"></a>

## FMovieSceneChannelProxyData::SetExtendedEditorData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 149 · function

```
void FMovieSceneChannelProxyData::SetExtendedEditorData(FMovieSceneChannelHandle ChannelHandle,ExtendedEditorDataType && InExtendedEditorData)
```

AST · строки 149–160

```
153 Объявляет — const FName ChannelTypeName = ChannelHandle.GetChannelTypeName();
154 Объявляет — FMovieSceneChannelEntry* Entry = Entries.FindByPredicate([=](const FMovieSceneChannelEntry& CurEntry) { return CurEntry.ChannelTypeName == ChannelTypeName; });
156 Если (ensure(Entry))
158   Вызывает Entry->SetExtendedEditorData<ChannelType>(ChannelHandle.GetChannelIndex(), InExtendedEditorData)
```

<a id="sym-1470758"></a>

## FMovieSceneChannelProxyData::SetExtendedEditorData::__anon0f5710bd0102

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 155 · function

```
FMovieSceneChannelProxyData::SetExtendedEditorData::__anon0f5710bd0102(const FMovieSceneChannelEntry& CurEntry)
```

Лямбда AST · строки 155–155

```
154 Захват лямбды — [=]
155 Возвращает CurEntry.ChannelTypeName == ChannelTypeName
```

<a id="sym-1470759"></a>

## FMovieSceneChannelProxyData::AddInternal

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 185 · prototype

```
int32 FMovieSceneChannelProxyData::AddInternal(ChannelType & InChannel)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470785)

Комментарий исходника

```
Implementation that adds a channel to an entry, creating a new entry for this channel type if necessary

@param InChannel    The channel to add to this proxy. Should live for as long as the proxy does. Any re-allocation should be accompanied with a re-creation of the proxy
```

<a id="sym-1470760"></a>

## FMovieSceneChannelProxy::FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 204 · function

```
FMovieSceneChannelProxy::FMovieSceneChannelProxy()
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1470761"></a>

## FMovieSceneChannelProxy::~FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 206 · function

```
FMovieSceneChannelProxy::~FMovieSceneChannelProxy()
```

Передаёт управление OnDestroy.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает OnDestroy.Broadcast()
```

<a id="sym-1470762"></a>

## FMovieSceneChannelProxy::FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 214 · function

```
FMovieSceneChannelProxy::FMovieSceneChannelProxy(FMovieSceneChannelProxyData && InChannels)
```

AST · строки 214–216

```
215 Инициализирует — : Entries(MoveTemp(InChannels.Entries))
216 Пустое тело функции.
```

<a id="sym-1470763"></a>

## FMovieSceneChannelProxy::FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 219 · prototype

```
FMovieSceneChannelProxy::FMovieSceneChannelProxy(const FMovieSceneChannelProxy &)
```

Явное объявление · строки 219–219

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1470764"></a>

## FMovieSceneChannelProxy::operator =

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 220 · prototype

```
FMovieSceneChannelProxy & FMovieSceneChannelProxy::operator =(const FMovieSceneChannelProxy &)
```

Явное объявление · строки 220–220

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1470765"></a>

## FMovieSceneChannelProxy::FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 222 · prototype

```
FMovieSceneChannelProxy::FMovieSceneChannelProxy(FMovieSceneChannelProxy &&)
```

Явное объявление · строки 222–222

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1470766"></a>

## FMovieSceneChannelProxy::operator =

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 223 · prototype

```
FMovieSceneChannelProxy & FMovieSceneChannelProxy::operator =(FMovieSceneChannelProxy &&)
```

Явное объявление · строки 223–223

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1470767"></a>

## FMovieSceneChannelProxy::GetAllEntries

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 232 · function

```
TArrayView<const FMovieSceneChannelEntry> FMovieSceneChannelProxy::GetAllEntries() const
```

AST · строки 232–235

```
234 Возвращает Entries
```

<a id="sym-1470768"></a>

## FMovieSceneChannelProxy::FindEntry

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 242 · prototype

```
const FMovieSceneChannelEntry * FMovieSceneChannelProxy::FindEntry(FName ChannelTypeName) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467310)

Комментарий исходника

```
Find an entry by its channel type name

@return A pointer to the channel, or nullptr
```

<a id="sym-1470769"></a>

## FMovieSceneChannelProxy::FindIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 251 · prototype

```
int32 FMovieSceneChannelProxy::FindIndex(FName ChannelTypeName,const FMovieSceneChannel * ChannelPtr) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467311)

Комментарий исходника

```
Find the index of the specified channel ptr in this proxy

@param ChannelTypeName  The type name of the channel
@param ChannelPtr       The channel pointer to find
@return The index of the channel if found, else INDEX_NONE
```

<a id="sym-1470770"></a>

## FMovieSceneChannelProxy::GetChannels

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 259 · prototype

```
TArrayView<ChannelType * > FMovieSceneChannelProxy::GetChannels() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470786)

Комментарий исходника

```
Get all channels of the specified type

@return A possibly empty array view of all the channels in this proxy that match the template type
```

<a id="sym-1470771"></a>

## FMovieSceneChannelProxy::GetChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 267 · prototype

```
ChannelType * FMovieSceneChannelProxy::GetChannel(int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470787)

Комментарий исходника

```
Get the channel for the specified index of a particular type.

@return A pointer to the channel, or nullptr if the index was invalid, or the type was not present
```

<a id="sym-1470772"></a>

## FMovieSceneChannelProxy::GetChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 274 · prototype

```
FMovieSceneChannel * FMovieSceneChannelProxy::GetChannel(FName ChannelTypeName,int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467312)

Комментарий исходника

```
Get the channel for the specified index of a particular type.

@return A pointer to the channel, or nullptr if the index was invalid, or the type was not present
```

<a id="sym-1470773"></a>

## FMovieSceneChannelProxy::NumChannels

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 280 · prototype

```
int32 FMovieSceneChannelProxy::NumChannels() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467308)

Комментарий исходника

```
Returns the total number of channels
@return The total number of channels
```

<a id="sym-1470774"></a>

## FMovieSceneChannelProxy::MakeHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 287 · prototype

```
FMovieSceneChannelHandle FMovieSceneChannelProxy::MakeHandle(FName ChannelTypeName,int32 Index)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467309)

Комментарий исходника

```
Make a channel handle out for the specified index and channel type name

@return A handle to the supplied channel that will become nullptr when the proxy is reallocated, or nullptr if the index or channel type name are invalid.
```

<a id="sym-1470775"></a>

## FMovieSceneChannelProxy::MakeHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 295 · function

```
TMovieSceneChannelHandle<ChannelType> FMovieSceneChannelProxy::MakeHandle(int32 Index)
```

AST · строки 295–299

```
297 Объявляет — FName ChannelTypeName = ChannelType::StaticStruct()->GetFName();
298 Возвращает MakeHandle(ChannelTypeName, Index).template Cast<ChannelType>()
```

<a id="sym-1470776"></a>

## FMovieSceneChannelProxy::CopyHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 307 · function

```
TMovieSceneChannelHandle<ChannelType> FMovieSceneChannelProxy::CopyHandle(TMovieSceneChannelHandle<ChannelType> InOtherHandle)
```

AST · строки 307–310

```
309 Возвращает MakeHandle(InOtherHandle.GetChannelTypeName(), InOtherHandle.GetChannelIndex()).template Cast<ChannelType>()
```

<a id="sym-1470777"></a>

## FMovieSceneChannelProxy::FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 319 · prototype

```
FMovieSceneChannelProxy::FMovieSceneChannelProxy(ChannelType & InChannel)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470788)

Комментарий исходника

```
Construction via a single channel, and its editor data
Channel's address is stored internally as a voic* and should exist as long as this channel proxy does.
```

<a id="sym-1470778"></a>

## FMovieSceneChannelProxy::FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 328 · prototype

```
FMovieSceneChannelProxy::FMovieSceneChannelProxy(ChannelType & InChannel,const FMovieSceneChannelMetaData & InMetaData)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470789)

Комментарий исходника

```
Construction via a single channel, and its editor data
Channel's address is stored internally as a voic* and should exist as long as this channel proxy does.
```

<a id="sym-1470779"></a>

## FMovieSceneChannelProxy::FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 335 · prototype

```
FMovieSceneChannelProxy::FMovieSceneChannelProxy(ChannelType & InChannel,const FMovieSceneChannelMetaData & InMetaData,ExtendedEditorDataType && InExtendedEditorData)
```

[Разбор связанной реализации](symbols-1471.md#sym-1470790)

Комментарий исходника

```
Construction via a single channel, and its editor data
Channel's address is stored internally as a voic* and should exist as long as this channel proxy does.
```

<a id="sym-1470780"></a>

## FMovieSceneChannelProxy::GetMetaData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 344 · prototype

```
TArrayView<const FMovieSceneChannelMetaData> FMovieSceneChannelProxy::GetMetaData() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470792)

Комментарий исходника

```
Access all the editor meta data for the templated channel type

@return A potentially empty array view for all the editor meta data for the template channel type
```

<a id="sym-1470781"></a>

## FMovieSceneChannelProxy::GetChannelByName

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 352 · prototype

```
TMovieSceneChannelHandle<ChannelType> FMovieSceneChannelProxy::GetChannelByName(FName ChannelName) const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470793)

Комментарий исходника

```
Get the channel with the specified name, assuming it is of a given type

@return A typed handle to the channel, or an invalid handle if no channel of that name was found, or it wasn't of the specified type
```

<a id="sym-1470782"></a>

## FMovieSceneChannelProxy::GetChannelByName

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 359 · prototype

```
FMovieSceneChannelHandle FMovieSceneChannelProxy::GetChannelByName(FName ChannelName) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467314)

Комментарий исходника

```
Get the channel with the specified name

@return A handle to the channel, or an invalid handle if no channel of that name was found
```

<a id="sym-1470783"></a>

## FMovieSceneChannelProxy::GetAllExtendedEditorData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 367 · prototype

```
TArrayView<const typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType> FMovieSceneChannelProxy::GetAllExtendedEditorData() const
```

[Разбор связанной реализации](symbols-1471.md#sym-1470791)

Комментарий исходника

```
Access all the extended data for the templated channel type

@return A potentially empty array view for all the extended editor data for the template channel type
```

<a id="sym-1470784"></a>

## FMovieSceneChannelProxy::EnsureHandlesByNamePopulated

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 382 · prototype

```
void FMovieSceneChannelProxy::EnsureHandlesByNamePopulated() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467313)

Комментарий исходника

```
Populate the named channel table
```

<a id="sym-1470785"></a>

## FMovieSceneChannelProxyData::AddInternal

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 399 · function

```
int32 FMovieSceneChannelProxyData::AddInternal(ChannelType & InChannel)
```

AST · строки 399–420

```
401 Вызывает FMovieSceneChannelHandle::TrackChannelTypeName<ChannelType>()
404 Объявляет — FName ChannelTypeName = ChannelType::StaticStruct()->GetFName();
407 Объявляет — int32 ChannelTypeIndex = Algo::LowerBoundBy(Entries, ChannelTypeName, &FMovieSceneChannelEntry::GetChannelTypeName, FNameLexicalLess());
410 Если (ChannelTypeIndex >= Entries.Num() || Entries[ChannelTypeIndex].GetChannelTypeName() != ChannelTypeName)
412   Вызывает Entries.Insert(FMovieSceneChannelEntry(ChannelTypeName, InChannel), ChannelTypeIndex)
415 Вызывает check(Entries.IsValidIndex(ChannelTypeIndex))
418 Вызывает Entries[ChannelTypeIndex].Channels.Add(&InChannel)
419 Возвращает ChannelTypeIndex
```

<a id="sym-1470786"></a>

## FMovieSceneChannelProxy::GetChannels

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 429 · function

```
TArrayView<ChannelType * > FMovieSceneChannelProxy::GetChannels() const
```

AST · строки 429–439

```
431 Объявляет — FName ChannelTypeName = ChannelType::StaticStruct()->GetFName();
432 Объявляет — const FMovieSceneChannelEntry* FoundEntry = FindEntry(ChannelTypeName);
434 Если (FoundEntry)
436   Возвращает TArrayView<ChannelType*>((ChannelType**)(FoundEntry->Channels.GetData()), FoundEntry->Channels.Num())
438 Возвращает TArrayView<ChannelType*>()
```

<a id="sym-1470787"></a>

## FMovieSceneChannelProxy::GetChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 448 · function

```
ChannelType * FMovieSceneChannelProxy::GetChannel(int32 ChannelIndex) const
```

AST · строки 448–452

```
450 Объявляет — TArrayView<ChannelType*> Channels = GetChannels<ChannelType>();
451 Возвращает Channels.IsValidIndex(ChannelIndex) ? Channels[ChannelIndex] : nullptr
```

<a id="sym-1470788"></a>

## FMovieSceneChannelProxy::FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 462 · function

```
FMovieSceneChannelProxy::FMovieSceneChannelProxy(ChannelType & InChannel)
```

AST · строки 462–469

```
464 Операция — static_assert(!std::is_same_v<ChannelType, FMovieSceneChannel>, "Cannot add channels by their base FMovieSceneChannel type..");
466 Объявляет — const FName ChannelTypeName = ChannelType::StaticStruct()->GetFName();
467 Вызывает Entries.Add(FMovieSceneChannelEntry(ChannelTypeName, InChannel))
468 Вызывает Entries[0].Channels.Add(&InChannel)
```

<a id="sym-1470789"></a>

## FMovieSceneChannelProxy::FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 480 · function

```
FMovieSceneChannelProxy::FMovieSceneChannelProxy(ChannelType & InChannel,const FMovieSceneChannelMetaData & InMetaData)
```

AST · строки 480–489

```
482 Операция — static_assert(!std::is_same_v<ChannelType, FMovieSceneChannel>, "Cannot add channels by their base FMovieSceneChannel type..");
483 Операция — static_assert(std::is_same_v<typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType, void>, "Must supply typed editor data according to the channel's traits.");
485 Объявляет — const FName ChannelTypeName = ChannelType::StaticStruct()->GetFName();
486 Вызывает Entries.Add(FMovieSceneChannelEntry(ChannelTypeName, InChannel))
487 Вызывает Entries[0].Channels.Add(&InChannel)
488 Вызывает Entries[0].AddMetaData<ChannelType>(InMetaData)
```

<a id="sym-1470790"></a>

## FMovieSceneChannelProxy::FMovieSceneChannelProxy

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 497 · function

```
FMovieSceneChannelProxy::FMovieSceneChannelProxy(ChannelType & InChannel,const FMovieSceneChannelMetaData & InMetaData,ExtendedEditorDataType && InExtendedEditorDataType)
```

AST · строки 497–506

```
499 Операция — static_assert(!std::is_same_v<ChannelType, FMovieSceneChannel>, "Cannot add channels by their base FMovieSceneChannel type..");
500 Операция — static_assert(!std::is_same_v<typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType, void>, "Must supply typed editor data according to the channel's traits. Define TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType to use this function.");
502 Объявляет — const FName ChannelTypeName = ChannelType::StaticStruct()->GetFName();
503 Вызывает Entries.Add(FMovieSceneChannelEntry(ChannelTypeName, InChannel))
504 Вызывает Entries[0].Channels.Add(&InChannel)
505 Вызывает Entries[0].AddMetaData<ChannelType>(InMetaData, Forward<ExtendedEditorDataType>(InExtendedEditorDataType))
```

<a id="sym-1470791"></a>

## FMovieSceneChannelProxy::GetAllExtendedEditorData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 515 · function

```
TArrayView<const typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType> FMovieSceneChannelProxy::GetAllExtendedEditorData() const
```

AST · строки 515–525

```
517 Объявляет — FName ChannelTypeName = ChannelType::StaticStruct()->GetFName();
518 Объявляет — const FMovieSceneChannelEntry* FoundEntry = FindEntry(ChannelTypeName);
520 Если (FoundEntry)
522   Возвращает FoundEntry->GetAllExtendedEditorData<ChannelType>()
524 Возвращает TArrayView<const typename TMovieSceneChannelTraits<ChannelType>::ExtendedEditorDataType>()
```

<a id="sym-1470792"></a>

## FMovieSceneChannelProxy::GetMetaData

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 534 · function

```
TArrayView<const FMovieSceneChannelMetaData> FMovieSceneChannelProxy::GetMetaData() const
```

AST · строки 534–544

```
536 Объявляет — FName ChannelTypeName = ChannelType::StaticStruct()->GetFName();
537 Объявляет — const FMovieSceneChannelEntry* FoundEntry = FindEntry(ChannelTypeName);
539 Если (FoundEntry)
541   Возвращает FoundEntry->GetMetaData()
543 Возвращает TArrayView<const FMovieSceneChannelMetaData>()
```

<a id="sym-1470793"></a>

## FMovieSceneChannelProxy::GetChannelByName

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelProxy.h, строка 553 · function

```
TMovieSceneChannelHandle<ChannelType> FMovieSceneChannelProxy::GetChannelByName(FName ChannelName) const
```

AST · строки 553–563

```
555 Объявляет — const FMovieSceneChannelHandle UntypedHandle = GetChannelByName(ChannelName);
556 Объявляет — const FName ChannelTypeName = ChannelType::StaticStruct()->GetFName();
558 Если (UntypedHandle.GetChannelTypeName() == ChannelTypeName)
560   Возвращает UntypedHandle.Cast<ChannelType>()
562 Возвращает TMovieSceneChannelHandle<ChannelType>()
```

<a id="sym-1470794"></a>

## UE::MovieScene::EvaluateChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 85 · function

```
bool UE::MovieScene::EvaluateChannel(const ChannelType * InChannel,FFrameTime InTime,ValueType & OutValue)
```

Возвращает результат InChannel->Evaluate с аргументами InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает InChannel->Evaluate(InTime, OutValue)
```

<a id="sym-1470795"></a>

## UE::MovieScene::EvaluateChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 100 · function

```
bool UE::MovieScene::EvaluateChannel(const UMovieSceneSection * InSection,const ChannelType * InChannel,FFrameTime InTime,ValueType & OutValue)
```

Возвращает результат EvaluateChannel с аргументами InChannel, InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает EvaluateChannel(InChannel, InTime, OutValue)
```

<a id="sym-1470796"></a>

## UE::MovieScene::AssignValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 114 · function

```
bool UE::MovieScene::AssignValue(ChannelType * InChannel,FKeyHandle InKeyHandle,ValueType && InValue)
```

AST · строки 114–127

```
116 Объявляет — auto ChannelData = InChannel->GetData();
117 Объявляет — int32 ValueIndex = ChannelData.GetIndex(InKeyHandle);
119 Если (ValueIndex != INDEX_NONE)
121   Записывает в ChannelData.GetValues()[ValueIndex] значение Forward<ValueType>(InValue)
122   Возвращает true
126 Возвращает false
```

<a id="sym-1470797"></a>

## UE::MovieScene::GetKeyValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 130 · function

```
bool UE::MovieScene::GetKeyValue(ChannelType * InChannel,FKeyHandle InKeyHandle,ValueType & OutValue)
```

AST · строки 130–143

```
132 Объявляет — auto ChannelData = InChannel->GetData();
133 Объявляет — int32 ValueIndex = ChannelData.GetIndex(InKeyHandle);
135 Если (ValueIndex != INDEX_NONE)
137   Записывает в OutValue значение ChannelData.GetValues()[ValueIndex]
138   Возвращает true
142 Возвращает false
```

<a id="sym-1470798"></a>

## UE::MovieScene::GetInterpolationMode

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 146 · function

```
EMovieSceneKeyInterpolation UE::MovieScene::GetInterpolationMode(ChannelType * InChannel,const FFrameNumber & InTime,EMovieSceneKeyInterpolation DefaultInterpolationMode)
```

AST · строки 146–149

```
148 Возвращает DefaultInterpolationMode
```

<a id="sym-1470799"></a>

## UE::MovieScene::AddKeyToChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 160 · function

```
FKeyHandle UE::MovieScene::AddKeyToChannel(ChannelType * InChannel,FFrameNumber InTime,ValueType && Value,EMovieSceneKeyInterpolation Interpolation)
```

AST · строки 160–179

```
162 Объявляет — auto ChannelInterface = InChannel->GetData();
163 Объявляет — int32 ExistingIndex = ChannelInterface.FindKey(InTime);
165 Объявляет — FKeyHandle Handle = FKeyHandle::Invalid();
167 Если (ExistingIndex != INDEX_NONE)
169   Записывает в Handle значение ChannelInterface.GetHandle(ExistingIndex)
170   Вызывает AssignValue(InChannel, Handle, Forward<ValueType>(Value))
172 Иначе
174   Записывает в ExistingIndex значение ChannelInterface.AddKey(InTime, Forward<ValueType>(Value))
175   Записывает в Handle значение ChannelInterface.GetHandle(ExistingIndex)
178 Возвращает Handle
```

<a id="sym-1470800"></a>

## UE::MovieScene::ValueExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 190 · function

```
bool UE::MovieScene::ValueExistsAtTime(const ChannelType * InChannel,FFrameNumber InTime,const ValueType & InValue)
```

AST · строки 190–194

```
192 Объявляет — ValueType ExistingValue{};
193 Возвращает EvaluateChannel(InChannel, InTime, ExistingValue) && ExistingValue == InValue
```

<a id="sym-1470801"></a>

## UE::MovieScene::SetChannelDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 203 · function

```
TEnableIf<TGetMovieSceneChannelTraits<ChannelType>::SupportsDefaults>::Type UE::MovieScene::SetChannelDefault(ChannelType * Channel,ValueType && DefaultValue)
```

Передаёт управление Channel->SetDefault с аргументами DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает Channel->SetDefault(DefaultValue)
```

<a id="sym-1470802"></a>

## UE::MovieScene::SetChannelDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 208 · function

```
TEnableIf<!TGetMovieSceneChannelTraits<ChannelType>::SupportsDefaults>::Type UE::MovieScene::SetChannelDefault(ChannelType * Channel,ValueType && DefaultValue)
```

AST · строки 208–209

```
209 Пустое тело функции.
```

<a id="sym-1470803"></a>

## UE::MovieScene::RemoveChannelDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 217 · function

```
TEnableIf<TGetMovieSceneChannelTraits<ChannelType>::SupportsDefaults>::Type UE::MovieScene::RemoveChannelDefault(ChannelType * Channel)
```

Передаёт управление Channel->RemoveDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Channel->RemoveDefault()
```

<a id="sym-1470804"></a>

## UE::MovieScene::RemoveChannelDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 222 · function

```
TEnableIf<!TGetMovieSceneChannelTraits<ChannelType>::SupportsDefaults>::Type UE::MovieScene::RemoveChannelDefault(ChannelType * Channel)
```

AST · строки 222–223

```
223 Пустое тело функции.
```

<a id="sym-1470805"></a>

## UE::MovieScene::GetChannelDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 232 · function

```
TEnableIf<TGetMovieSceneChannelTraits<ChannelType>::SupportsDefaults,bool>::Type UE::MovieScene::GetChannelDefault(ChannelType * Channel,ValueType & OutDefaultValue)
```

AST · строки 232–240

```
234 Если (Channel->GetDefault().IsSet())
236   Записывает в OutDefaultValue значение Channel->GetDefault().GetValue()
237   Возвращает true
239 Возвращает false
```

<a id="sym-1470806"></a>

## UE::MovieScene::GetChannelDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 243 · function

```
TEnableIf<!TGetMovieSceneChannelTraits<ChannelType>::SupportsDefaults,bool>::Type UE::MovieScene::GetChannelDefault(ChannelType * Channel,ValueType & OutDefaultValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 243–246

```
245 Возвращает false
```

<a id="sym-1470807"></a>

## UE::MovieScene::Optimize

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 255 · function

```
void UE::MovieScene::Optimize(ChannelType * InChannel,const FKeyDataOptimizationParams & Params)
```

AST · строки 255–289

```
257 Объявляет — using namespace UE::MovieScene;
259 Объявляет — auto ChannelInterface = InChannel->GetData();
260 Если (ChannelInterface.GetTimes().Num() > 1)
262   Объявляет — int32 StartIndex = 0;
263   Объявляет — int32 EndIndex = 0;
266   Объявляет — TArrayView<const FFrameNumber> Times = ChannelInterface.GetTimes();
267   Записывает в StartIndex значение Params.Range.GetLowerBound().IsClosed() ? Algo::LowerBound(Times, Params.Range.GetLowerBoundValue()) : 0
268   Записывает в EndIndex значение Params.Range.GetUpperBound().IsClosed() ? Algo::UpperBound(Times, Params.Range.GetUpperBoundValue()) : Times.Num()
271   Цикл — for (int32 Index = StartIndex; Index < EndIndex && Index < ChannelInterface.GetTimes().Num(); ++Index)
274     Объявляет — FFrameNumber Time = ChannelInterface.GetTimes()[Index];
275     Объявляет — auto OriginalValue = ChannelInterface.GetValues()[Index];
278     Вызывает ChannelInterface.RemoveKey(Index)
279     Если (ValueExistsAtTime(InChannel, Time, OriginalValue))
281       Операция — Index--
283     Иначе
285       Вызывает ChannelInterface.AddKey(Time, MoveTemp(OriginalValue))
```

<a id="sym-1470808"></a>

## UE::MovieScene::InvertValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 292 · function

```
void UE::MovieScene::InvertValue(ValueType & InOutValue)
```

AST · строки 292–292

```
292 Пустое тело функции.
```

<a id="sym-1470809"></a>

## UE::MovieScene::ReciprocalValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 295 · function

```
void UE::MovieScene::ReciprocalValue(ValueType & InOutValue)
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1470810"></a>

## UE::MovieScene::TransformValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneChannelTraits.h, строка 298 · function

```
void UE::MovieScene::TransformValue(ValueType & InOutValue,const FMovieSceneChannelTraitsTransform<ValueType> & Transform)
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1470811"></a>

## FMovieSceneTangentData::FMovieSceneTangentData

Source/Runtime/MovieScene/Public/Channels/MovieSceneCurveChannelCommon.h, строка 29 · function

```
FMovieSceneTangentData::FMovieSceneTangentData()
```

AST · строки 29–36

```
30 Инициализирует — : ArriveTangent(0.f) , LeaveTangent(0.f) , ArriveTangentWeight(0.f) , LeaveTangentWeight(0.f) , TangentWeightMode(RCTWM_WeightedNone)
36 Пустое тело функции.
```

<a id="sym-1470812"></a>

## FMovieSceneTangentData::Serialize

Source/Runtime/MovieScene/Public/Channels/MovieSceneCurveChannelCommon.h, строка 38 · prototype

```
bool FMovieSceneTangentData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467315)

<a id="sym-1470813"></a>

## FMovieSceneTangentData::operator ==

Source/Runtime/MovieScene/Public/Channels/MovieSceneCurveChannelCommon.h, строка 39 · prototype

```
bool FMovieSceneTangentData::operator ==(const FMovieSceneTangentData & Other) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467316)

<a id="sym-1470814"></a>

## FMovieSceneTangentData::operator !=

Source/Runtime/MovieScene/Public/Channels/MovieSceneCurveChannelCommon.h, строка 40 · prototype

```
bool FMovieSceneTangentData::operator !=(const FMovieSceneTangentData & Other) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467317)

<a id="sym-1470815"></a>

## operator <<

Source/Runtime/MovieScene/Public/Channels/MovieSceneCurveChannelCommon.h, строка 41 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneTangentData & P)
```

Границы Ctags · строки 41–45

```
43 Вызывает P.Serialize(Ar)
44 Возвращает Ar
```

<a id="sym-1470816"></a>

## UE::MovieScene::OnRemapChannelKeyTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 42 · prototype

```
void UE::MovieScene::OnRemapChannelKeyTime(const FMovieSceneChannel * Channel,const IRetimingInterface & Retimer,FFrameNumber PreviousTime,FFrameNumber CurrentTime,FMovieSceneDoubleValue & InOutValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467384)

<a id="sym-1470817"></a>

## FMovieSceneDoubleValue::FMovieSceneDoubleValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 56 · function

```
FMovieSceneDoubleValue::FMovieSceneDoubleValue()
```

AST · строки 56–58

```
57 Инициализирует — : Value(0.f), InterpMode(RCIM_Cubic), TangentMode(RCTM_Auto), PaddingByte(0)
58 Пустое тело функции.
```

<a id="sym-1470818"></a>

## FMovieSceneDoubleValue::FMovieSceneDoubleValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 60 · function

```
FMovieSceneDoubleValue::FMovieSceneDoubleValue(double InValue)
```

AST · строки 60–62

```
61 Инициализирует — : Value(InValue), InterpMode(RCIM_Cubic), TangentMode(RCTM_Auto), PaddingByte(0)
62 Пустое тело функции.
```

<a id="sym-1470819"></a>

## FMovieSceneDoubleValue::Serialize

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 64 · prototype

```
bool FMovieSceneDoubleValue::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467399)

<a id="sym-1470820"></a>

## FMovieSceneDoubleValue::operator ==

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 65 · prototype

```
bool FMovieSceneDoubleValue::operator ==(const FMovieSceneDoubleValue & Other) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467400)

<a id="sym-1470821"></a>

## FMovieSceneDoubleValue::operator !=

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 66 · prototype

```
bool FMovieSceneDoubleValue::operator !=(const FMovieSceneDoubleValue & Other) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467401)

<a id="sym-1470822"></a>

## operator <<

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 67 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneDoubleValue & P)
```

Границы Ctags · строки 67–71

```
69 Вызывает P.Serialize(Ar)
70 Возвращает Ar
```

<a id="sym-1470823"></a>

## FMovieSceneDoubleChannel::FMovieSceneDoubleChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 131 · function

```
FMovieSceneDoubleChannel::FMovieSceneDoubleChannel()
```

AST · строки 131–139

```
132 Инициализирует — : PreInfinityExtrap(RCCE_Constant) , PostInfinityExtrap(RCCE_Constant) , DefaultValue(0.0) , bHasDefaultValue(false) #if WITH_EDITORONLY_DATA , bShowCurve(false)
139 Пустое тело функции.
```

<a id="sym-1470824"></a>

## FMovieSceneDoubleChannel::AsPiecewiseCurve

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 141 · prototype

```
UE::MovieScene::FPiecewiseCurve FMovieSceneDoubleChannel::AsPiecewiseCurve(bool bWithPreAndPostInfinityExtrap=true) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467434)

<a id="sym-1470825"></a>

## FMovieSceneDoubleChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 148 · function

```
TMovieSceneChannelData<FMovieSceneDoubleValue> FMovieSceneDoubleChannel::GetData()
```

AST · строки 148–151

```
150 Возвращает TMovieSceneChannelData<FMovieSceneDoubleValue>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-1470826"></a>

## FMovieSceneDoubleChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 158 · function

```
TMovieSceneChannelData<const FMovieSceneDoubleValue> FMovieSceneDoubleChannel::GetData() const
```

AST · строки 158–161

```
160 Возвращает TMovieSceneChannelData<const FMovieSceneDoubleValue>(&Times, &Values)
```

<a id="sym-1470827"></a>

## FMovieSceneDoubleChannel::GetTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 166 · function

```
TArrayView<const FFrameNumber> FMovieSceneDoubleChannel::GetTimes() const
```

AST · строки 166–169

```
168 Возвращает Times
```

<a id="sym-1470828"></a>

## FMovieSceneDoubleChannel::GetValues

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 174 · function

```
TArrayView<const FMovieSceneDoubleValue> FMovieSceneDoubleChannel::GetValues() const
```

AST · строки 174–177

```
176 Возвращает Values
```

<a id="sym-1470829"></a>

## FMovieSceneDoubleChannel::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 187 · prototype

```
bool FMovieSceneDoubleChannel::Evaluate(FFrameTime InTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467405)

Комментарий исходника

```
Evaluate this channel with the frame resolution 

@param InTime     The time to evaluate at
@param InTime     The Frame Rate the time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-1470830"></a>

## FMovieSceneDoubleChannel::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 192 · prototype

```
bool FMovieSceneDoubleChannel::Evaluate(FFrameTime InTime,float & OutValue) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467406)

Комментарий исходника

```
Type shortening version of Evaluate above.
```

<a id="sym-1470831"></a>

## FMovieSceneDoubleChannel::GetInterpolationForTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 197 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation FMovieSceneDoubleChannel::GetInterpolationForTime(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467407)

Комментарий исходника

```
Retrieve a cached interpolation from this channel for the specified time
```

<a id="sym-1470832"></a>

## FMovieSceneDoubleChannel::ComputeExtents

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 207 · prototype

```
UE::MovieScene::Interpolation::FInterpolationExtents FMovieSceneDoubleChannel::ComputeExtents(FFrameTime StartTime,FFrameTime EndTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467433)

Комментарий исходника

```
Compute the value extents of this curve within the specified limits

@param StartTime     The start of the range within which to compute extents
@param EndTime       The end of the range within which to compute extents
@return The extents of this channel
```

<a id="sym-1470833"></a>

## FMovieSceneDoubleChannel::InverseEvaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 218 · prototype

```
TOptional<FFrameTime> FMovieSceneDoubleChannel::InverseEvaluate(double Value,FFrameTime TimeHint,UE::MovieScene::EInverseEvaluateFlags Flags) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467431)

Комментарий исходника

```
Solve this curve for a given (y). Where more than one solution exists, TimeHint will be used to find the solution closest to the hint.

@param Value         The result to solve for
@param TimeHint      Predicate time to use for locating the most relevant solution
@param Flags         Flag structure used to control how to solve the curve
@return The solution if one exists, false otherwise
```

<a id="sym-1470834"></a>

## FMovieSceneDoubleChannel::InverseEvaluateBetween

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 230 · prototype

```
bool FMovieSceneDoubleChannel::InverseEvaluateBetween(double Value,FFrameTime StartTime,FFrameTime EndTime,const TFunctionRef<bool (FFrameTime)> & Visitor) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467430)

Комментарий исходника

```
Solve this curve for a given (y), only considering solutions that lie within a certain range.

@param Value         The result to solve for
@param StartTime     Start time before which solutions will not be considered
@param EndTime       End time after which solutions will not be considered
@param Visitor       Callback that is invoked for each solution. Returning true allows the algorithm to continue, false will terminate the algorithm.
@return False if any invocation of Visitor returned false, true otherwise.
```

<a id="sym-1470835"></a>

## FMovieSceneDoubleChannel::GetCycleCount

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 237 · prototype

```
int32 FMovieSceneDoubleChannel::GetCycleCount(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467428)

Комментарий исходника

```
Retrieve the index of the cycle that the specified time falls within according to this channel's extrapolation modes.
@note Negative cycle counts are returned for cycles that lie before the first key
```

<a id="sym-1470836"></a>

## FMovieSceneDoubleChannel::GetCycleRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 243 · prototype

```
TRange<FFrameNumber> FMovieSceneDoubleChannel::GetCycleRange(int32 InCycleCount) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467429)

Комментарий исходника

```
Retrieve the time range of a single cycle of this channel
```

<a id="sym-1470837"></a>

## FMovieSceneDoubleChannel::Set

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 249 · prototype

```
void FMovieSceneDoubleChannel::Set(TArray<FFrameNumber> InTimes,TArray<FMovieSceneDoubleValue> InValues)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467408)

Комментарий исходника

```
Set the channel's times and values to the requested values
```

<a id="sym-1470838"></a>

## FMovieSceneDoubleChannel::SetKeysOnly

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 254 · prototype

```
void FMovieSceneDoubleChannel::SetKeysOnly(TArrayView<FFrameNumber> InTimes,TArrayView<FMovieSceneDoubleValue> InValues)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467409)

Комментарий исходника

```
Set the channel's times and values to the requested values, but does not allocate key handles
```

<a id="sym-1470839"></a>

## FMovieSceneDoubleChannel::GetKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 258 · prototype

```
void FMovieSceneDoubleChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467412)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1470840"></a>

## FMovieSceneDoubleChannel::GetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 259 · prototype

```
void FMovieSceneDoubleChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467413)

<a id="sym-1470841"></a>

## FMovieSceneDoubleChannel::SetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 260 · prototype

```
void FMovieSceneDoubleChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467414)

<a id="sym-1470842"></a>

## FMovieSceneDoubleChannel::DuplicateKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 261 · prototype

```
void FMovieSceneDoubleChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467415)

<a id="sym-1470843"></a>

## FMovieSceneDoubleChannel::DeleteKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 262 · prototype

```
void FMovieSceneDoubleChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467416)

<a id="sym-1470844"></a>

## FMovieSceneDoubleChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 263 · prototype

```
void FMovieSceneDoubleChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467417)

<a id="sym-1470845"></a>

## FMovieSceneDoubleChannel::RemapTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 264 · prototype

```
void FMovieSceneDoubleChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467418)

<a id="sym-1470846"></a>

## FMovieSceneDoubleChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 265 · prototype

```
TRange<FFrameNumber> FMovieSceneDoubleChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467419)

<a id="sym-1470847"></a>

## FMovieSceneDoubleChannel::GetNumKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 266 · prototype

```
int32 FMovieSceneDoubleChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467420)

<a id="sym-1470848"></a>

## FMovieSceneDoubleChannel::Reset

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 267 · prototype

```
void FMovieSceneDoubleChannel::Reset()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467421)

<a id="sym-1470849"></a>

## FMovieSceneDoubleChannel::Offset

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 268 · prototype

```
void FMovieSceneDoubleChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467423)

<a id="sym-1470850"></a>

## FMovieSceneDoubleChannel::Optimize

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 269 · prototype

```
void FMovieSceneDoubleChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467426)

<a id="sym-1470851"></a>

## FMovieSceneDoubleChannel::ClearDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 270 · prototype

```
void FMovieSceneDoubleChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467427)

<a id="sym-1470852"></a>

## FMovieSceneDoubleChannel::PostEditChange

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 271 · prototype

```
void FMovieSceneDoubleChannel::PostEditChange()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467422)

<a id="sym-1470853"></a>

## FMovieSceneDoubleChannel::GetHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 272 · prototype

```
FKeyHandle FMovieSceneDoubleChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467424)

<a id="sym-1470854"></a>

## FMovieSceneDoubleChannel::GetIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 273 · prototype

```
int32 FMovieSceneDoubleChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467425)

<a id="sym-1470855"></a>

## FMovieSceneDoubleChannel::HasAnyData

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 280 · function

```
bool FMovieSceneDoubleChannel::HasAnyData() const
```

AST · строки 280–283

```
282 Возвращает Times.Num() != 0 || bHasDefaultValue == true
```

<a id="sym-1470856"></a>

## FMovieSceneDoubleChannel::SetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 290 · function

```
void FMovieSceneDoubleChannel::SetDefault(double InDefaultValue)
```

AST · строки 290–294

```
292 Записывает в bHasDefaultValue значение true
293 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1470857"></a>

## FMovieSceneDoubleChannel::GetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 301 · function

```
TOptional<double> FMovieSceneDoubleChannel::GetDefault() const
```

AST · строки 301–304

```
303 Возвращает bHasDefaultValue ? TOptional<double>(DefaultValue) : TOptional<double>()
```

<a id="sym-1470858"></a>

## FMovieSceneDoubleChannel::RemoveDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 309 · function

```
void FMovieSceneDoubleChannel::RemoveDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 309–312

```
311 Записывает в bHasDefaultValue значение false
```

<a id="sym-1470859"></a>

## FMovieSceneDoubleChannel::Serialize

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 316 · prototype

```
bool FMovieSceneDoubleChannel::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467450)

<a id="sym-1470860"></a>

## operator <<

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 317 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneDoubleChannel & Me)
```

Границы Ctags · строки 317–321

```
319 Вызывает Me.Serialize(Ar)
320 Возвращает Ar
```

<a id="sym-1470861"></a>

## FMovieSceneDoubleChannel::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 324 · prototype

```
bool FMovieSceneDoubleChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467451)

Комментарий исходника

```
Serialize this double channel from a mismatching property tag (FRichCurve or FMovieSceneFloatChannel)
```

<a id="sym-1470862"></a>

## FMovieSceneDoubleChannel::AddConstantKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 326 · prototype

```
int32 FMovieSceneDoubleChannel::AddConstantKey(FFrameNumber InTime,double InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467402)

<a id="sym-1470863"></a>

## FMovieSceneDoubleChannel::AddLinearKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 328 · prototype

```
int32 FMovieSceneDoubleChannel::AddLinearKey(FFrameNumber InTime,double InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467403)

<a id="sym-1470864"></a>

## FMovieSceneDoubleChannel::AddCubicKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 330 · prototype

```
int32 FMovieSceneDoubleChannel::AddCubicKey(FFrameNumber InTime,double InValue,ERichCurveTangentMode TangentMode=RCTM_Auto,const FMovieSceneTangentData & Tangent=FMovieSceneTangentData ())
```

[Разбор связанной реализации](symbols-1468.md#sym-1467404)

<a id="sym-1470865"></a>

## FMovieSceneDoubleChannel::AutoSetTangents

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 332 · prototype

```
void FMovieSceneDoubleChannel::AutoSetTangents(float Tension=0.f)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467410)

<a id="sym-1470866"></a>

## FMovieSceneDoubleChannel::GetTickResolution

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 335 · function

```
FFrameRate FMovieSceneDoubleChannel::GetTickResolution() const
```

AST · строки 335–335

```
335 Возвращает TickResolution
```

<a id="sym-1470867"></a>

## FMovieSceneDoubleChannel::SetTickResolution

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 337 · function

```
void FMovieSceneDoubleChannel::SetTickResolution(FFrameRate InTickSolution)
```

Выполняет присваивание TickResolution из InTickSolution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–337

```
337 Записывает в TickResolution значение InTickSolution
```

<a id="sym-1470868"></a>

## FMovieSceneDoubleChannel::PopulateCurvePoints

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 349 · prototype

```
void FMovieSceneDoubleChannel::PopulateCurvePoints(double StartTimeSeconds,double EndTimeSeconds,double TimeThreshold,double ValueThreshold,FFrameRate TickResolution,TArray<TTuple<double,double>> & InOutPoints) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467411)

Комментарий исходника

```
Populate the specified array with times and values that represent the smooth interpolation of this channel across the specified range

@param StartTimeSeconds      The first time in seconds to include in the resulting array
@param EndTimeSeconds        The last time in seconds to include in the resulting array
@param TimeThreshold         A small time threshold in seconds below which we should stop adding new points
@param ValueThreshold        A small value threshold below which we should stop adding new points where the linear interpolation would suffice
@param TickResolution        The tick resolution with which to interpret this channel's times
@param InOutPoints           An array to populate with the evaluated points
```

<a id="sym-1470869"></a>

## FMovieSceneDoubleChannel::AddKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 357 · prototype

```
void FMovieSceneDoubleChannel::AddKeys(const TArray<FFrameNumber> & InTimes,const TArray<FMovieSceneDoubleValue> & InValues)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467446)

Комментарий исходника

```
Add keys with these times to channel. The number of elements in both arrays much match or nothing is added.
Also assume that the times are greater than last time in the channel and are increasing. If not bad things can happen.
@param InTimes Times to add
@param InValues Values to add
```

<a id="sym-1470870"></a>

## FMovieSceneDoubleChannel::UpdateOrAddKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 359 · prototype

```
void FMovieSceneDoubleChannel::UpdateOrAddKeys(const TArrayView<const FFrameNumber> InTimes,const TArrayView<FMovieSceneDoubleValue> InValues)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467447)

<a id="sym-1470871"></a>

## FMovieSceneDoubleChannel::GetShowCurve

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 363 · prototype

```
bool FMovieSceneDoubleChannel::GetShowCurve() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467448)

Комментарий исходника

```
Get whether to show this curve in the UI
```

<a id="sym-1470872"></a>

## FMovieSceneDoubleChannel::SetShowCurve

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 365 · prototype

```
void FMovieSceneDoubleChannel::SetShowCurve(bool bInShowCurve)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467449)

Комментарий исходника

```
Set whether to show this curve in the UI
```

<a id="sym-1470873"></a>

## GetInterpolationMode

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 435 · prototype

```
EMovieSceneKeyInterpolation GetInterpolationMode(FMovieSceneDoubleChannel * InChannel,const FFrameNumber & InTime,EMovieSceneKeyInterpolation DefaultInterpolationMode)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467435)

Комментарий исходника

```
Overload for getting the interpolation mode for a channel at a specified time, it could be the previous key's mode.See UE::MovieScene::GetInterpolationMode for default implementation.
```

<a id="sym-1470874"></a>

## AddKeyToChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 440 · prototype

```
FKeyHandle AddKeyToChannel(FMovieSceneDoubleChannel * Channel,FFrameNumber InFrameNumber,double InValue,EMovieSceneKeyInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467436)

Комментарий исходника

```
Overload for adding a new key to a double channel at a given time. See UE::MovieScene::AddKeyToChannel for default implementation.
```

<a id="sym-1470875"></a>

## Dilate

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 446 · prototype

```
void Dilate(FMovieSceneDoubleChannel * InChannel,FFrameNumber Origin,double DilationFactor)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467437)

Комментарий исходника

```
Overload for dilating double channel data. See UE::MovieScene::Dilate for default implementation.
```

<a id="sym-1470876"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 452 · prototype

```
bool ValueExistsAtTime(const FMovieSceneDoubleChannel * InChannel,FFrameNumber InFrameNumber,const FMovieSceneDoubleValue & InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467438)

Комментарий исходника

```
Overloads for common utility functions.
```

<a id="sym-1470877"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 453 · prototype

```
bool ValueExistsAtTime(const FMovieSceneDoubleChannel * InChannel,FFrameNumber InFrameNumber,double Value)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467439)

<a id="sym-1470878"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 454 · prototype

```
bool ValueExistsAtTime(const FMovieSceneDoubleChannel * InChannel,FFrameNumber InFrameNumber,float Value)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467440)

<a id="sym-1470879"></a>

## AssignValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 455 · prototype

```
void AssignValue(FMovieSceneDoubleChannel * InChannel,FKeyHandle InKeyHandle,double InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467441)

<a id="sym-1470880"></a>

## AssignValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 456 · prototype

```
void AssignValue(FMovieSceneDoubleChannel * InChannel,FKeyHandle InKeyHandle,float InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467442)

<a id="sym-1470881"></a>

## InvertValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 457 · prototype

```
void InvertValue(double & InOutValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467443)

<a id="sym-1470882"></a>

## ReciprocalValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 458 · prototype

```
void ReciprocalValue(double & InOutValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467444)

<a id="sym-1470883"></a>

## TransformValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneDoubleChannel.h, строка 459 · prototype

```
void TransformValue(double & InOutValue,const FMovieSceneChannelTraitsTransform<double> & Transform)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467445)

<a id="sym-1470884"></a>

## UE::MovieScene::OnRemapChannelKeyTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 40 · prototype

```
void UE::MovieScene::OnRemapChannelKeyTime(const FMovieSceneChannel * Channel,const IRetimingInterface & Retimer,FFrameNumber PreviousTime,FFrameNumber CurrentTime,FMovieSceneFloatValue & InOutValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467467)

<a id="sym-1470885"></a>

## FMovieSceneFloatValue::FMovieSceneFloatValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 53 · function

```
FMovieSceneFloatValue::FMovieSceneFloatValue()
```

AST · строки 53–55

```
54 Инициализирует — : Value(0.f), InterpMode(RCIM_Cubic), TangentMode(RCTM_Auto), PaddingByte(0)
55 Пустое тело функции.
```

<a id="sym-1470886"></a>

## FMovieSceneFloatValue::FMovieSceneFloatValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 57 · function

```
FMovieSceneFloatValue::FMovieSceneFloatValue(float InValue)
```

AST · строки 57–59

```
58 Инициализирует — : Value(InValue), InterpMode(RCIM_Cubic), TangentMode(RCTM_Auto), PaddingByte(0)
59 Пустое тело функции.
```

<a id="sym-1470887"></a>

## FMovieSceneFloatValue::Serialize

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 61 · prototype

```
bool FMovieSceneFloatValue::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467482)

<a id="sym-1470888"></a>

## FMovieSceneFloatValue::operator ==

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 62 · prototype

```
bool FMovieSceneFloatValue::operator ==(const FMovieSceneFloatValue & Other) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467483)

<a id="sym-1470889"></a>

## FMovieSceneFloatValue::operator !=

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 63 · prototype

```
bool FMovieSceneFloatValue::operator !=(const FMovieSceneFloatValue & Other) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467484)

<a id="sym-1470890"></a>

## operator <<

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 64 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneFloatValue & P)
```

Границы Ctags · строки 64–68

```
66 Вызывает P.Serialize(Ar)
67 Возвращает Ar
```

<a id="sym-1470891"></a>

## FMovieSceneFloatChannel::FMovieSceneFloatChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 128 · prototype

```
FMovieSceneFloatChannel::FMovieSceneFloatChannel()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467485)

<a id="sym-1470892"></a>

## FMovieSceneFloatChannel::~FMovieSceneFloatChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 130 · prototype

```
FMovieSceneFloatChannel::~FMovieSceneFloatChannel()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467486)

<a id="sym-1470893"></a>

## FMovieSceneFloatChannel::ComputeExtents

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 139 · prototype

```
UE::MovieScene::Interpolation::FInterpolationExtents FMovieSceneFloatChannel::ComputeExtents(FFrameTime StartTime,FFrameTime EndTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467487)

Комментарий исходника

```
Compute the value extents of this curve within the specified limits

@param StartTime     The start of the range within which to compute extents
@param EndTime       The end of the range within which to compute extents
@return The extents of this channel
```

<a id="sym-1470894"></a>

## FMovieSceneFloatChannel::AsPiecewiseCurve

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 141 · prototype

```
UE::MovieScene::FPiecewiseCurve FMovieSceneFloatChannel::AsPiecewiseCurve(bool bWithPreAndPostInfinityExtrap=true) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467488)

<a id="sym-1470895"></a>

## FMovieSceneFloatChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 148 · function

```
TMovieSceneChannelData<FMovieSceneFloatValue> FMovieSceneFloatChannel::GetData()
```

AST · строки 148–151

```
150 Возвращает TMovieSceneChannelData<FMovieSceneFloatValue>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-1470896"></a>

## FMovieSceneFloatChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 158 · function

```
TMovieSceneChannelData<const FMovieSceneFloatValue> FMovieSceneFloatChannel::GetData() const
```

AST · строки 158–161

```
160 Возвращает TMovieSceneChannelData<const FMovieSceneFloatValue>(&Times, &Values)
```

<a id="sym-1470897"></a>

## FMovieSceneFloatChannel::GetTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 166 · function

```
TArrayView<const FFrameNumber> FMovieSceneFloatChannel::GetTimes() const
```

AST · строки 166–169

```
168 Возвращает Times
```

<a id="sym-1470898"></a>

## FMovieSceneFloatChannel::GetValues

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 174 · function

```
TArrayView<const FMovieSceneFloatValue> FMovieSceneFloatChannel::GetValues() const
```

AST · строки 174–177

```
176 Возвращает Values
```

<a id="sym-1470899"></a>

## FMovieSceneFloatChannel::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 187 · prototype

```
bool FMovieSceneFloatChannel::Evaluate(FFrameTime InTime,float & OutValue) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467492)

Комментарий исходника

```
Evaluate this channel with the frame resolution 

@param InTime     The time to evaluate at
@param InTime     The Frame Rate the time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-1470900"></a>

## FMovieSceneFloatChannel::GetInterpolationForTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 192 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation FMovieSceneFloatChannel::GetInterpolationForTime(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467493)

Комментарий исходника

```
Retrieve a cached interpolation from this channel for the specified time
```

<a id="sym-1470901"></a>

## FMovieSceneFloatChannel::Set

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 197 · prototype

```
void FMovieSceneFloatChannel::Set(TArray<FFrameNumber> InTimes,TArray<FMovieSceneFloatValue> InValues)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467494)

Комментарий исходника

```
Set the channel's times and values to the requested values
```

<a id="sym-1470902"></a>

## FMovieSceneFloatChannel::SetKeysOnly

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 202 · prototype

```
void FMovieSceneFloatChannel::SetKeysOnly(TArrayView<FFrameNumber> InTimes,TArrayView<FMovieSceneFloatValue> InValues)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467495)

Комментарий исходника

```
Set the channel's times and values to the requested values, but does not allocate key handles
```

<a id="sym-1470903"></a>

## FMovieSceneFloatChannel::GetKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 206 · prototype

```
void FMovieSceneFloatChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467498)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1470904"></a>

## FMovieSceneFloatChannel::GetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 207 · prototype

```
void FMovieSceneFloatChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467499)

<a id="sym-1470905"></a>

## FMovieSceneFloatChannel::SetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 208 · prototype

```
void FMovieSceneFloatChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467500)

<a id="sym-1470906"></a>

## FMovieSceneFloatChannel::DuplicateKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 209 · prototype

```
void FMovieSceneFloatChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467501)

<a id="sym-1470907"></a>

## FMovieSceneFloatChannel::DeleteKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 210 · prototype

```
void FMovieSceneFloatChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467502)

<a id="sym-1470908"></a>

## FMovieSceneFloatChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 211 · prototype

```
void FMovieSceneFloatChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467503)

<a id="sym-1470909"></a>

## FMovieSceneFloatChannel::RemapTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 212 · prototype

```
void FMovieSceneFloatChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467504)

<a id="sym-1470910"></a>

## FMovieSceneFloatChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 213 · prototype

```
TRange<FFrameNumber> FMovieSceneFloatChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467505)

<a id="sym-1470911"></a>

## FMovieSceneFloatChannel::GetNumKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 214 · prototype

```
int32 FMovieSceneFloatChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467506)

<a id="sym-1470912"></a>

## FMovieSceneFloatChannel::Reset

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 215 · prototype

```
void FMovieSceneFloatChannel::Reset()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467507)

<a id="sym-1470913"></a>

## FMovieSceneFloatChannel::Offset

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 216 · prototype

```
void FMovieSceneFloatChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467509)

<a id="sym-1470914"></a>

## FMovieSceneFloatChannel::Optimize

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 217 · prototype

```
void FMovieSceneFloatChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467512)

<a id="sym-1470915"></a>

## FMovieSceneFloatChannel::ClearDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 218 · prototype

```
void FMovieSceneFloatChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467513)

<a id="sym-1470916"></a>

## FMovieSceneFloatChannel::PostEditChange

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 219 · prototype

```
void FMovieSceneFloatChannel::PostEditChange()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467508)

<a id="sym-1470917"></a>

## FMovieSceneFloatChannel::GetHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 220 · prototype

```
FKeyHandle FMovieSceneFloatChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467510)

<a id="sym-1470918"></a>

## FMovieSceneFloatChannel::GetIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 221 · prototype

```
int32 FMovieSceneFloatChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467511)

<a id="sym-1470919"></a>

## FMovieSceneFloatChannel::HasAnyData

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 228 · function

```
bool FMovieSceneFloatChannel::HasAnyData() const
```

AST · строки 228–231

```
230 Возвращает Times.Num() != 0 || bHasDefaultValue == true
```

<a id="sym-1470920"></a>

## FMovieSceneFloatChannel::SetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 238 · function

```
void FMovieSceneFloatChannel::SetDefault(float InDefaultValue)
```

AST · строки 238–242

```
240 Записывает в bHasDefaultValue значение true
241 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1470921"></a>

## FMovieSceneFloatChannel::GetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 249 · function

```
TOptional<float> FMovieSceneFloatChannel::GetDefault() const
```

AST · строки 249–252

```
251 Возвращает bHasDefaultValue ? TOptional<float>(DefaultValue) : TOptional<float>()
```

<a id="sym-1470922"></a>

## FMovieSceneFloatChannel::RemoveDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 257 · function

```
void FMovieSceneFloatChannel::RemoveDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в bHasDefaultValue значение false
```

<a id="sym-1470923"></a>

## FMovieSceneFloatChannel::Serialize

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 264 · prototype

```
bool FMovieSceneFloatChannel::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467527)

<a id="sym-1470924"></a>

## FMovieSceneFloatChannel::PostSerialize

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 266 · prototype

```
void FMovieSceneFloatChannel::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467528)

<a id="sym-1470925"></a>

## operator <<

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 268 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneFloatChannel & Me)
```

Границы Ctags · строки 268–272

```
270 Вызывает Me.Serialize(Ar)
271 Возвращает Ar
```

<a id="sym-1470926"></a>

## FMovieSceneFloatChannel::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 275 · prototype

```
bool FMovieSceneFloatChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467529)

Комментарий исходника

```
Serialize this float function from a mismatching property tag (FRichCurve)
```

<a id="sym-1470927"></a>

## FMovieSceneFloatChannel::AddConstantKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 277 · prototype

```
int32 FMovieSceneFloatChannel::AddConstantKey(FFrameNumber InTime,float InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467489)

<a id="sym-1470928"></a>

## FMovieSceneFloatChannel::AddLinearKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 279 · prototype

```
int32 FMovieSceneFloatChannel::AddLinearKey(FFrameNumber InTime,float InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467490)

<a id="sym-1470929"></a>

## FMovieSceneFloatChannel::AddCubicKey

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 281 · prototype

```
int32 FMovieSceneFloatChannel::AddCubicKey(FFrameNumber InTime,float InValue,ERichCurveTangentMode TangentMode=RCTM_Auto,const FMovieSceneTangentData & Tangent=FMovieSceneTangentData ())
```

[Разбор связанной реализации](symbols-1468.md#sym-1467491)

<a id="sym-1470930"></a>

## FMovieSceneFloatChannel::AutoSetTangents

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 283 · prototype

```
void FMovieSceneFloatChannel::AutoSetTangents(float Tension=0.f)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467496)

<a id="sym-1470931"></a>

## FMovieSceneFloatChannel::GetTickResolution

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 286 · function

```
FFrameRate FMovieSceneFloatChannel::GetTickResolution() const
```

AST · строки 286–286

```
286 Возвращает TickResolution
```

<a id="sym-1470932"></a>

## FMovieSceneFloatChannel::SetTickResolution

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 288 · function

```
void FMovieSceneFloatChannel::SetTickResolution(FFrameRate InTickSolution)
```

Выполняет присваивание TickResolution из InTickSolution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 288–288

```
288 Записывает в TickResolution значение InTickSolution
```

<a id="sym-1470933"></a>

## FMovieSceneFloatChannel::PopulateCurvePoints

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 300 · prototype

```
void FMovieSceneFloatChannel::PopulateCurvePoints(double StartTimeSeconds,double EndTimeSeconds,double TimeThreshold,float ValueThreshold,FFrameRate TickResolution,TArray<TTuple<double,double>> & InOutPoints) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467497)

Комментарий исходника

```
Populate the specified array with times and values that represent the smooth interpolation of this channel across the specified range

@param StartTimeSeconds      The first time in seconds to include in the resulting array
@param EndTimeSeconds        The last time in seconds to include in the resulting array
@param TimeThreshold         A small time threshold in seconds below which we should stop adding new points
@param ValueThreshold        A small value threshold below which we should stop adding new points where the linear interpolation would suffice
@param TickResolution        The tick resolution with which to interpret this channel's times
@param InOutPoints           An array to populate with the evaluated points
```

<a id="sym-1470934"></a>

## FMovieSceneFloatChannel::AddKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 308 · prototype

```
void FMovieSceneFloatChannel::AddKeys(const TArray<FFrameNumber> & InTimes,const TArray<FMovieSceneFloatValue> & InValues)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467523)

Комментарий исходника

```
Add keys with these times to channel. The number of elements in both arrays much match or nothing is added.
Also assume that the times are greater than last time in the channel and are increasing. If not bad things can happen.
@param InTimes Times to add
@param InValues Values to add
```

<a id="sym-1470935"></a>

## FMovieSceneFloatChannel::UpdateOrAddKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 310 · prototype

```
void FMovieSceneFloatChannel::UpdateOrAddKeys(const TArrayView<const FFrameNumber> InTimes,const TArrayView<FMovieSceneFloatValue> InValues)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467524)

<a id="sym-1470936"></a>

## FMovieSceneFloatChannel::GetShowCurve

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 314 · prototype

```
bool FMovieSceneFloatChannel::GetShowCurve() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467525)

Комментарий исходника

```
Get whether to show this curve in the UI
```

<a id="sym-1470937"></a>

## FMovieSceneFloatChannel::SetShowCurve

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 316 · prototype

```
void FMovieSceneFloatChannel::SetShowCurve(bool bInShowCurve)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467526)

Комментарий исходника

```
Set whether to show this curve in the UI
```

<a id="sym-1470938"></a>

## GetInterpolationMode

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 389 · prototype

```
EMovieSceneKeyInterpolation GetInterpolationMode(FMovieSceneFloatChannel * InChannel,const FFrameNumber & InTime,EMovieSceneKeyInterpolation DefaultInterpolationMode)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467514)

Комментарий исходника

```
Overload for getting the interpolation mode for a channel at a specified time, it could be the previous key's mode.See UE::MovieScene::GetInterpolationMode for default implementation.
```

<a id="sym-1470939"></a>

## AddKeyToChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 394 · prototype

```
FKeyHandle AddKeyToChannel(FMovieSceneFloatChannel * Channel,FFrameNumber InFrameNumber,float InValue,EMovieSceneKeyInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467515)

Комментарий исходника

```
Overload for adding a new key to a float channel at a given time. See UE::MovieScene::AddKeyToChannel for default implementation.
```

<a id="sym-1470940"></a>

## Dilate

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 399 · prototype

```
void Dilate(FMovieSceneFloatChannel * InChannel,FFrameNumber Origin,float DilationFactor)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467516)

Комментарий исходника

```
Overload for dilating float channel data. See UE::MovieScene::Dilate for default implementation.
```

<a id="sym-1470941"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 405 · prototype

```
bool ValueExistsAtTime(const FMovieSceneFloatChannel * InChannel,FFrameNumber InFrameNumber,float InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467517)

Комментарий исходника

```
Overloads for common utility functions.
```

<a id="sym-1470942"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 406 · prototype

```
bool ValueExistsAtTime(const FMovieSceneFloatChannel * InChannel,FFrameNumber InFrameNumber,const FMovieSceneFloatValue & InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467518)

<a id="sym-1470943"></a>

## AssignValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 407 · prototype

```
void AssignValue(FMovieSceneFloatChannel * InChannel,FKeyHandle InKeyHandle,float InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467519)

<a id="sym-1470944"></a>

## InvertValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 408 · prototype

```
void InvertValue(float & InOutValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467520)

<a id="sym-1470945"></a>

## ReciprocalValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 409 · prototype

```
void ReciprocalValue(float & InOutValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467521)

<a id="sym-1470946"></a>

## TransformValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneFloatChannel.h, строка 410 · prototype

```
void TransformValue(float & InOutValue,const FMovieSceneChannelTraitsTransform<float> & Transform)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467522)

<a id="sym-1470947"></a>

## FMovieSceneIntegerChannel::FMovieSceneIntegerChannel

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 38 · function

```
FMovieSceneIntegerChannel::FMovieSceneIntegerChannel()
```

AST · строки 38–44

```
39 Инициализирует — : PreInfinityExtrap(RCCE_Constant) , PostInfinityExtrap(RCCE_Constant) , bInterpolateLinearKeys(false) , DefaultValue(0) , bHasDefaultValue(false)
44 Пустое тело функции.
```

<a id="sym-1470948"></a>

## FMovieSceneIntegerChannel::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 49 · prototype

```
bool FMovieSceneIntegerChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467530)

Комментарий исходника

```
Serialize this type from another
```

<a id="sym-1470949"></a>

## FMovieSceneIntegerChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 56 · function

```
TMovieSceneChannelData<int32> FMovieSceneIntegerChannel::GetData()
```

AST · строки 56–59

```
58 Возвращает TMovieSceneChannelData<int32>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-1470950"></a>

## FMovieSceneIntegerChannel::GetData

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 66 · function

```
TMovieSceneChannelData<const int32> FMovieSceneIntegerChannel::GetData() const
```

AST · строки 66–69

```
68 Возвращает TMovieSceneChannelData<const int32>(&Times, &Values)
```

<a id="sym-1470951"></a>

## FMovieSceneIntegerChannel::GetTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 74 · function

```
TArrayView<const FFrameNumber> FMovieSceneIntegerChannel::GetTimes() const
```

AST · строки 74–77

```
76 Возвращает Times
```

<a id="sym-1470952"></a>

## FMovieSceneIntegerChannel::GetValues

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 82 · function

```
TArrayView<const int32> FMovieSceneIntegerChannel::GetValues() const
```

AST · строки 82–85

```
84 Возвращает Values
```

<a id="sym-1470953"></a>

## FMovieSceneIntegerChannel::HasAnyData

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 90 · function

```
bool FMovieSceneIntegerChannel::HasAnyData() const
```

AST · строки 90–93

```
92 Возвращает Times.Num() != 0 || bHasDefaultValue == true
```

<a id="sym-1470954"></a>

## FMovieSceneIntegerChannel::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 102 · prototype

```
bool FMovieSceneIntegerChannel::Evaluate(FFrameTime InTime,int64 & OutValue) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467531)

Комментарий исходника

```
Evaluate this channel

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-1470955"></a>

## FMovieSceneIntegerChannel::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 103 · function

```
bool FMovieSceneIntegerChannel::Evaluate(FFrameTime InTime,int32 & OutValue) const
```

AST · строки 103–112

```
105 Объявляет — int64 Value = 0;
106 Если (Evaluate(InTime, Value))
108   Записывает в OutValue значение static_cast<int32>(Value)
109   Возвращает true
111 Возвращает false
```

<a id="sym-1470956"></a>

## FMovieSceneIntegerChannel::EvaluateInterp

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 121 · prototype

```
bool FMovieSceneIntegerChannel::EvaluateInterp(FFrameTime InTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467532)

Комментарий исходника

```
Evaluate the interpolated value when bInterpolateLinearKeys is true

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-1470957"></a>

## FMovieSceneIntegerChannel::Set

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 126 · function

```
void FMovieSceneIntegerChannel::Set(TArray<FFrameNumber> InTimes,TArray<int32> InValues)
```

AST · строки 126–138

```
128 Вызывает check(InTimes.Num() == InValues.Num())
130 Записывает в Times значение MoveTemp(InTimes)
131 Записывает в Values значение MoveTemp(InValues)
133 Вызывает KeyHandles.Reset()
134 Цикл — for (int32 Index = 0; Index < Times.Num(); ++Index)
136   Вызывает KeyHandles.AllocateHandle(Index)
```

<a id="sym-1470958"></a>

## FMovieSceneIntegerChannel::AddKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 145 · function

```
void FMovieSceneIntegerChannel::AddKeys(const TArray<FFrameNumber> & InTimes,const TArray<int32> & InValues)
```

AST · строки 145–155

```
147 Вызывает check(InTimes.Num() == InValues.Num())
148 Объявляет — int32 Index = Times.Num();
149 Вызывает Times.Append(InTimes)
150 Вызывает Values.Append(InValues)
151 Цикл — for (; Index < Times.Num(); ++Index)
153   Вызывает KeyHandles.AllocateHandle(Index)
```

<a id="sym-1470959"></a>

## FMovieSceneIntegerChannel::GetKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 160 · prototype

```
void FMovieSceneIntegerChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467533)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1470960"></a>

## FMovieSceneIntegerChannel::GetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 161 · prototype

```
void FMovieSceneIntegerChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467534)

<a id="sym-1470961"></a>

## FMovieSceneIntegerChannel::SetKeyTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 162 · prototype

```
void FMovieSceneIntegerChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467535)

<a id="sym-1470962"></a>

## FMovieSceneIntegerChannel::DuplicateKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 163 · prototype

```
void FMovieSceneIntegerChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467536)

<a id="sym-1470963"></a>

## FMovieSceneIntegerChannel::DeleteKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 164 · prototype

```
void FMovieSceneIntegerChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467537)

<a id="sym-1470964"></a>

## FMovieSceneIntegerChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 165 · prototype

```
void FMovieSceneIntegerChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467538)

<a id="sym-1470965"></a>

## FMovieSceneIntegerChannel::RemapTimes

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 166 · prototype

```
void FMovieSceneIntegerChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467539)

<a id="sym-1470966"></a>

## FMovieSceneIntegerChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 167 · prototype

```
TRange<FFrameNumber> FMovieSceneIntegerChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467540)

<a id="sym-1470967"></a>

## FMovieSceneIntegerChannel::GetNumKeys

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 168 · prototype

```
int32 FMovieSceneIntegerChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467541)

<a id="sym-1470968"></a>

## FMovieSceneIntegerChannel::Reset

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 169 · prototype

```
void FMovieSceneIntegerChannel::Reset()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467542)

<a id="sym-1470969"></a>

## FMovieSceneIntegerChannel::Offset

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 170 · prototype

```
void FMovieSceneIntegerChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467544)

<a id="sym-1470970"></a>

## FMovieSceneIntegerChannel::Optimize

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 171 · prototype

```
void FMovieSceneIntegerChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467543)

<a id="sym-1470971"></a>

## FMovieSceneIntegerChannel::ClearDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 172 · prototype

```
void FMovieSceneIntegerChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467547)

<a id="sym-1470972"></a>

## FMovieSceneIntegerChannel::GetHandle

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 173 · prototype

```
FKeyHandle FMovieSceneIntegerChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467545)

<a id="sym-1470973"></a>

## FMovieSceneIntegerChannel::GetIndex

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 174 · prototype

```
int32 FMovieSceneIntegerChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467546)

<a id="sym-1470974"></a>

## FMovieSceneIntegerChannel::SetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 183 · function

```
void FMovieSceneIntegerChannel::SetDefault(int32 InDefaultValue)
```

AST · строки 183–187

```
185 Записывает в bHasDefaultValue значение true
186 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1470975"></a>

## FMovieSceneIntegerChannel::GetDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 194 · function

```
TOptional<int32> FMovieSceneIntegerChannel::GetDefault() const
```

AST · строки 194–197

```
196 Возвращает bHasDefaultValue ? TOptional<int32>(DefaultValue) : TOptional<int32>()
```

<a id="sym-1470976"></a>

## FMovieSceneIntegerChannel::RemoveDefault

Source/Runtime/MovieScene/Public/Channels/MovieSceneIntegerChannel.h, строка 202 · function

```
void FMovieSceneIntegerChannel::RemoveDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–205

```
204 Записывает в bHasDefaultValue значение false
```

<a id="sym-1470977"></a>

## UE::MovieScene::Interpolation::TInterpSolutions::TInterpSolutions

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 58 · function

```
UE::MovieScene::Interpolation::TInterpSolutions::TInterpSolutions(T (& In)[N])
```

AST · строки 58–60

```
59 Инициализирует — : Array(In)
60 Пустое тело функции.
```

<a id="sym-1470978"></a>

## UE::MovieScene::Interpolation::TInterpSolutions::operator TInterpSolutions<T,OtherN>

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 66 · function

```
UE::MovieScene::Interpolation::TInterpSolutions::operator TInterpSolutions<T,OtherN>() const
```

Границы Ctags · строки 66–69

```
68 Возвращает TInterpSolutions<T, OtherN>(Array)
```

<a id="sym-1470979"></a>

## UE::MovieScene::Interpolation::TInterpSolutions::operator []

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 74 · function

```
T & UE::MovieScene::Interpolation::TInterpSolutions::operator [](int Index) const
```

Границы Ctags · строки 74–78

```
76 Вызывает check(Index<MinN)
77 Возвращает Array[Index]
```

<a id="sym-1470980"></a>

## UE::MovieScene::Interpolation::TInterpSolutions::TInterpSolutions

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 85 · function

```
UE::MovieScene::Interpolation::TInterpSolutions::TInterpSolutions(T * InArray)
```

AST · строки 85–87

```
86 Инициализирует — : Array(InArray)
87 Пустое тело функции.
```

<a id="sym-1470981"></a>

## UE::MovieScene::Interpolation::FInterpolationExtents::IsValid

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 105 · prototype

```
bool UE::MovieScene::Interpolation::FInterpolationExtents::IsValid() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467548)

<a id="sym-1470982"></a>

## UE::MovieScene::Interpolation::FInterpolationExtents::AddPoint

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 107 · prototype

```
void UE::MovieScene::Interpolation::FInterpolationExtents::AddPoint(double Value,FFrameTime Time)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467549)

<a id="sym-1470983"></a>

## UE::MovieScene::Interpolation::FInterpolationExtents::Combine

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 109 · prototype

```
void UE::MovieScene::Interpolation::FInterpolationExtents::Combine(const FInterpolationExtents & Other)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467550)

<a id="sym-1470984"></a>

## UE::MovieScene::Interpolation::FConstantValue::FConstantValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 133 · function

```
UE::MovieScene::Interpolation::FConstantValue::FConstantValue(double InValue)
```

AST · строки 133–135

```
134 Инициализирует — : FConstantValue(0, InValue)
135 Пустое тело функции.
```

<a id="sym-1470985"></a>

## UE::MovieScene::Interpolation::FConstantValue::FConstantValue

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 137 · function

```
UE::MovieScene::Interpolation::FConstantValue::FConstantValue(FFrameNumber InOrigin,double InValue)
```

AST · строки 137–140

```
138 Инициализирует — : Value(InValue) , Origin(InOrigin)
140 Пустое тело функции.
```

<a id="sym-1470986"></a>

## UE::MovieScene::Interpolation::FConstantValue::Derivative

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 142 · prototype

```
FConstantValue UE::MovieScene::Interpolation::FConstantValue::Derivative() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467577)

<a id="sym-1470987"></a>

## UE::MovieScene::Interpolation::FConstantValue::Integral

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 143 · prototype

```
FLinearInterpolation UE::MovieScene::Interpolation::FConstantValue::Integral(double ConstantOffset=0.0) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467578)

<a id="sym-1470988"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::FLinearInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 158 · function

```
UE::MovieScene::Interpolation::FLinearInterpolation::FLinearInterpolation(FFrameNumber InOrigin,double InCoefficient,double InConstant)
```

AST · строки 158–162

```
159 Инициализирует — : Coefficient(InCoefficient) , Constant(InConstant) , Origin(InOrigin)
162 Пустое тело функции.
```

<a id="sym-1470989"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 167 · prototype

```
double UE::MovieScene::Interpolation::FLinearInterpolation::Evaluate(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467579)

Комментарий исходника

```
Evaluate the expression
```

<a id="sym-1470990"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::Solve

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 172 · prototype

```
int32 UE::MovieScene::Interpolation::FLinearInterpolation::Solve(double Value,TInterpSolutions<FFrameTime,1> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467580)

Комментарий исходника

```
Attempt to solve this interpolation for x
```

<a id="sym-1470991"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::SolveWithin

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 177 · prototype

```
int32 UE::MovieScene::Interpolation::FLinearInterpolation::SolveWithin(FFrameTime Start,FFrameTime End,double Value,TInterpSolutions<FFrameTime,1> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467581)

Комментарий исходника

```
Attempt to solve this interpolation for x within limits
```

<a id="sym-1470992"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::Derivative

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 182 · prototype

```
FConstantValue UE::MovieScene::Interpolation::FLinearInterpolation::Derivative() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467582)

Комментарий исходника

```
Compute this expression's derivative
```

<a id="sym-1470993"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::Integral

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 187 · prototype

```
FQuadraticInterpolation UE::MovieScene::Interpolation::FLinearInterpolation::Integral(double ConstantOffset=0.0) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467583)

Комментарий исходника

```
Compute this expression's integral with an optional constant offset
```

<a id="sym-1470994"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::FQuadraticInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 202 · function

```
UE::MovieScene::Interpolation::FQuadraticInterpolation::FQuadraticInterpolation(FFrameNumber InOrigin,double InA,double InB,double InConstant)
```

AST · строки 202–206

```
203 Инициализирует — : A(InA), B(InB) , Constant(InConstant) , Origin(InOrigin)
206 Пустое тело функции.
```

<a id="sym-1470995"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::Evaluate

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 211 · prototype

```
double UE::MovieScene::Interpolation::FQuadraticInterpolation::Evaluate(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467584)

Комментарий исходника

```
Evaluate the expression
```

<a id="sym-1470996"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::Solve

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 216 · prototype

```
int32 UE::MovieScene::Interpolation::FQuadraticInterpolation::Solve(double Value,TInterpSolutions<FFrameTime,2> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467585)

Комментарий исходника

```
Attempt to solve this interpolation for x
```

<a id="sym-1470997"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::SolveWithin

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 221 · prototype

```
int32 UE::MovieScene::Interpolation::FQuadraticInterpolation::SolveWithin(FFrameTime Start,FFrameTime End,double Value,TInterpSolutions<FFrameTime,2> OutResults) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467586)

Комментарий исходника

```
Attempt to solve this interpolation for x within limits
```

<a id="sym-1470998"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::Derivative

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 226 · prototype

```
FLinearInterpolation UE::MovieScene::Interpolation::FQuadraticInterpolation::Derivative() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467587)

Комментарий исходника

```
Compute this expression's derivative
```

<a id="sym-1470999"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::Integral

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 231 · prototype

```
FCubicInterpolation UE::MovieScene::Interpolation::FQuadraticInterpolation::Integral(double ConstantOffset=0.0) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467588)

Комментарий исходника

```
Compute this expression's integral with an optional constant offset
```

<a id="sym-1471000"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::FCubicInterpolation

Source/Runtime/MovieScene/Public/Channels/MovieSceneInterpolation.h, строка 249 · function

```
UE::MovieScene::Interpolation::FCubicInterpolation::FCubicInterpolation(FFrameNumber InOrigin,double InA,double InB,double InC,double InConstant,double InDX=1.0)
```

AST · строки 249–254

```
250 Инициализирует — : A(InA), B(InB), C(InC) , Constant(InConstant) , DX(InDX) , Origin(InOrigin)
254 Пустое тело функции.
```


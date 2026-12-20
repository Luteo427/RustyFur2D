# Записи 274001–275000

[По модулям](README.md) · [Предыдущий том](symbols-0274.md) · [Следующий том](symbols-0276.md)

<a id="sym-274001"></a>

## UE::MovieScene::FMovieSceneAnimMixerModule::ShutdownModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerModule.cpp, строка 73 · function

```
void UE::MovieScene::FMovieSceneAnimMixerModule::ShutdownModule()
```

AST · строки 73–86

```
75 Если (IMovieSceneModule::IsAvailable() && UObjectInitialized())
77   Вызывает IMovieSceneModule::Get().UnregisterCompatibleDecoration(UMovieSceneAnimationMixerTrack::StaticClass(), UMovieSceneRootMotionTargetDecoration::StaticClass())
78   Вызывает IMovieSceneModule::Get().UnregisterCompatibleDecoration(UMovieSceneSkeletalAnimationSection::StaticClass(), UMovieSceneRootMotionSettingsDecoration::StaticClass())
79   Вызывает IMovieSceneModule::Get().UnregisterCompatibleDecoration(UMovieSceneAnimBusSection::StaticClass(), UMovieSceneRootMotionSettingsDecoration::StaticClass())
80   Вызывает IMovieSceneModule::Get().UnregisterCompatibleDecoration(UMovieSceneAnimationMixerLayer::StaticClass(), UMovieSceneAnimationMaskDecoration::StaticClass())
81   Вызывает IMovieSceneModule::Get().UnregisterCompatibleDecoration(UMovieSceneAnimationMixerLayer::StaticClass(), UMovieSceneLayerWeightDecoration::StaticClass())
82   Вызывает IMovieSceneModule::Get().UnregisterCompatibleDecoration(UMovieSceneSkeletalAnimationSection::StaticClass(), UMovieSceneMirroringDecoration::StaticClass())
85 Вызывает IModularFeatures::Get().UnregisterModularFeature(IAnimGraphRuntime_SequencerMixerTargetConnector::GetModularFeatureName(), this)
```

<a id="sym-274002"></a>

## UE::MovieScene::FMovieSceneAnimMixerModule::ApplySequencerMixedPose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerModule.cpp, строка 88 · function

```
void UE::MovieScene::FMovieSceneAnimMixerModule::ApplySequencerMixedPose(FPoseContext & Output,FName InTargetName) const
```

Передаёт управление FAnimNode_SequencerMixerTarget::ApplySequencerMixedPose с аргументами Output, InTargetName. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает FAnimNode_SequencerMixerTarget::ApplySequencerMixedPose(Output, InTargetName)
```

<a id="sym-274003"></a>

## UMovieSceneAnimMixerSettings::GetCategoryName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerSettings.cpp, строка 9 · function

```
FName UMovieSceneAnimMixerSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает TEXT("Plugins")
```

<a id="sym-274004"></a>

## UMovieSceneAnimMixerSettings::PostEditChangeProperty

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerSettings.cpp, строка 17 · function

```
void UMovieSceneAnimMixerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 17–22

```
19 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
21 Вызывает UE::MovieScene::CVarDefaultAnimNextInjectionSite->Set(*DefaultInjectionSite.ToString(), ECVF_SetByProjectSetting)
```

<a id="sym-274005"></a>

## UMovieSceneAnimMixerSettings::GetSectionText

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerSettings.cpp, строка 24 · function

```
FText UMovieSceneAnimMixerSettings::GetSectionText() const
```

Возвращает результат Super::GetSectionText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает Super::GetSectionText()
```

<a id="sym-274006"></a>

## UMovieSceneAnimTransitionSectionBase::UMovieSceneAnimTransitionSectionBase

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 15 · function

```
UMovieSceneAnimTransitionSectionBase::UMovieSceneAnimTransitionSectionBase(const FObjectInitializer & ObjInit)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjInit)
17 Пустое тело функции.
```

<a id="sym-274007"></a>

## UMovieSceneAnimTransitionSectionBase::IsValid

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 20 · function

```
bool UMovieSceneAnimTransitionSectionBase::IsValid() const
```

AST · строки 20–57

```
22 Если (!FromSection || !ToSection)
24   Возвращает false
28 Объявляет — const int32 TransitionRow = GetRowIndex();
29 Если (FromSection->GetRowIndex() != TransitionRow || ToSection->GetRowIndex() != TransitionRow)
31   Возвращает false
34 Объявляет — TRange<FFrameNumber> FromRange = FromSection->GetRange();
35 Объявляет — TRange<FFrameNumber> ToRange = ToSection->GetRange();
38 Если (!FromRange.HasLowerBound() || !FromRange.HasUpperBound() || !ToRange.HasLowerBound() || !ToRange.HasUpperBound())
41   Возвращает false
47 Если (FromRange.Contains(ToRange) || ToRange.Contains(FromRange))
49   Возвращает false
55 Объявляет — TRange<FFrameNumber> Overlap = TRange<FFrameNumber>::Intersection(FromRange, ToRange);
56 Возвращает UMovieSceneAnimationMixerTrack::IsOverlapLargeEnoughForTransition(Overlap, this)
```

<a id="sym-274008"></a>

## UMovieSceneAnimTransitionSectionBase::ComputeOverlapRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 59 · function

```
TRange<FFrameNumber> UMovieSceneAnimTransitionSectionBase::ComputeOverlapRange() const
```

AST · строки 59–70

```
61 Если (!IsValid())
63   Возвращает TRange<FFrameNumber>::Empty()
66 Возвращает TRange<FFrameNumber>::Intersection( FromSection->GetRange(), ToSection->GetRange() )
```

<a id="sym-274009"></a>

## UMovieSceneAnimTransitionSectionBase::UpdateBoundsFromSourceSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 72 · function

```
bool UMovieSceneAnimTransitionSectionBase::UpdateBoundsFromSourceSections()
```

AST · строки 72–117

```
75 Если (!IsValid())
77   Возвращает false
80 Объявляет — TRange<FFrameNumber> FromRange = FromSection->GetRange();
81 Объявляет — TRange<FFrameNumber> ToRange = ToSection->GetRange();
85 Если (ToRange.GetLowerBoundValue() < FromRange.GetLowerBoundValue())
88   Вызывает Modify()
89   Вызывает Swap(FromSection, ToSection)
92   Записывает в FromRange значение FromSection->GetRange()
93   Записывает в ToRange значение ToSection->GetRange()
96 Объявляет — TRange<FFrameNumber> NewOverlap = TRange<FFrameNumber>::Intersection(FromRange, ToRange);
99 Если (UMovieSceneAnimationMixerTrack* MixerTrack = GetTypedOuter<UMovieSceneAnimationMixerTrack>())
101   Если (MixerTrack->CountSectionsOverlappingRange(NewOverlap, GetRowIndex()) > 2)
103     Возвращает false
108 Объявляет — TRange<FFrameNumber> OldRange = GetRange();
111 Вызывает SetRange(NewOverlap)
114 Вызывает ScaleKeysToRange(OldRange, NewOverlap)
116 Возвращает true
```

<a id="sym-274010"></a>

## UMovieSceneAnimTransitionSectionBase::ScaleKeysToRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 119 · function

```
void UMovieSceneAnimTransitionSectionBase::ScaleKeysToRange(const TRange<FFrameNumber> & OldRange,const TRange<FFrameNumber> & NewRange)
```

AST · строки 119–171

```
121 Объявляет — const FMovieSceneFloatChannel* ConstChannel = GetBlendWeightChannel();
122 Если (!ConstChannel)
124   Завершает вызов без значения
127 Если (!OldRange.HasLowerBound() || !OldRange.HasUpperBound() || !NewRange.HasLowerBound() || !NewRange.HasUpperBound())
130   Завершает вызов без значения
133 Объявляет — const FFrameNumber OldStart = OldRange.GetLowerBoundValue();
134 Объявляет — const FFrameNumber OldEnd = OldRange.GetUpperBoundValue();
135 Объявляет — const FFrameNumber NewStart = NewRange.GetLowerBoundValue();
136 Объявляет — const FFrameNumber NewEnd = NewRange.GetUpperBoundValue();
138 Объявляет — const double OldDuration = (OldEnd - OldStart).Value;
139 Объявляет — const double NewDuration = (NewEnd - NewStart).Value;
141 Если (OldDuration <= 0 || NewDuration <= 0)
143   Завершает вызов без значения
147 Объявляет — FMovieSceneFloatChannel* Channel = const_cast<FMovieSceneFloatChannel*>(ConstChannel);
150 Объявляет — TArrayView<const FFrameNumber> OldTimes = Channel->GetData().GetTimes();
151 Объявляет — TArrayView<const FMovieSceneFloatValue> OldValues = Channel->GetValues();
153 Объявляет — TArray<FFrameNumber> NewTimes;
154 Объявляет — TArray<FMovieSceneFloatValue> NewValues;
155 Вызывает NewTimes.Reserve(OldTimes.Num())
156 Вызывает NewValues.Reserve(OldValues.Num())
158 Цикл — for (int32 i = 0; i < OldTimes.Num(); ++i)
161   Объявляет — double NormalizedPos = (OldTimes[i] - OldStart).Value / OldDuration;
163   Объявляет — FFrameNumber ScaledTime = NewStart + FFrameNumber(static_cast<int32>(NormalizedPos * NewDuration));
164   Вызывает NewTimes.Add(ScaledTime)
165   Вызывает NewValues.Add(OldValues[i])
169 Вызывает Channel->Reset()
170 Вызывает Channel->AddKeys(NewTimes, NewValues)
```

<a id="sym-274011"></a>

## UMovieSceneAnimTransitionSectionBase::GetTransitionProgress

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 173 · function

```
float UMovieSceneAnimTransitionSectionBase::GetTransitionProgress(FFrameTime InTime) const
```

AST · строки 173–192

```
175 Объявляет — TRange<FFrameNumber> Range = GetRange();
176 Если (Range.IsEmpty() || !Range.HasLowerBound() || !Range.HasUpperBound())
178   Возвращает 0.0f
181 Объявляет — FFrameNumber Start = Range.GetLowerBoundValue();
182 Объявляет — FFrameNumber End = Range.GetUpperBoundValue();
183 Объявляет — FFrameNumber Duration = End - Start;
185 Если (Duration.Value <= 0)
187   Возвращает 0.0f
190 Объявляет — double Progress = (InTime.AsDecimal() - Start.Value) / Duration.Value;
191 Возвращает FMath::Clamp(static_cast<float>(Progress), 0.0f, 1.0f)
```

<a id="sym-274012"></a>

## UMovieSceneAnimTransitionSectionBase::CacheChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 194 · function

```
EMovieSceneChannelProxyType UMovieSceneAnimTransitionSectionBase::CacheChannelProxy()
```

AST · строки 194–203

```
196 Объявляет — FMovieSceneChannelProxyData Channels;
199 Вызывает RebuildChannelProxy(Channels)
201 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
202 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-274013"></a>

## UMovieSceneAnimTransitionSectionBase::ImportEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 205 · function

```
void UMovieSceneAnimTransitionSectionBase::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 205–233

```
210 Объявляет — using namespace UE::MovieScene;
212 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
213 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
215 Если (Params.GetObjectBindingID().IsValid())
220   Объявляет — TSharedPtr<FAnimNextTransitionEvaluationTask> TransitionTask = CreateTransitionTask();
221   Объявляет — const FMovieSceneFloatChannel* BlendChannel = GetBlendWeightChannel();
223   Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponents->GenericObjectBinding, Params.GetObjectBindingID()) .Add(BuiltInComponents->BoundObjectResolver, UMovieSceneSkeletalAnimationSystem::ResolveSkeletalMeshComponentBinding) .Add(AnimMixerComponents->Task, TransitionTask) .Add(AnimMixerComponents->EntityOwner, FObjectKey(this)) .AddTag(AnimMixerComponents->Tags.Transition) .AddConditional(BuiltInComponents->WeightChannel, BlendChannel, BlendChannel != nullptr) )
```

<a id="sym-274014"></a>

## IsSectionEffectivelyDisabled

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 235 · function

```
bool IsSectionEffectivelyDisabled(const UMovieSceneSection * Section)
```

AST · строки 235–258

```
237 Если (!Section || !Section->IsActive())
239   Возвращает true
242 Ветка препроцессора — #if WITH_EDITOR
243   Если (Section->IsLocalEvalDisabled())
245     Возвращает true
249 Если (const UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>())
251   Если (Track->IsRowEvalDisabled(Section->GetRowIndex()))
253     Возвращает true
257 Возвращает false
```

<a id="sym-274015"></a>

## UMovieSceneAnimTransitionSectionBase::PopulateEvaluationFieldImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 260 · function

```
bool UMovieSceneAnimTransitionSectionBase::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 260–274

```
266 Если (IsSectionEffectivelyDisabled(FromSection) || IsSectionEffectivelyDisabled(ToSection))
268   Возвращает true
271 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
272 Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, this, 0, MetaDataIndex)
273 Возвращает true
```

<a id="sym-274016"></a>

## UMovieSceneAnimTransitionSectionBase::IsLocalEvalDisabled

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimTransitionSectionBase.cpp, строка 277 · function

```
bool UMovieSceneAnimTransitionSectionBase::IsLocalEvalDisabled() const
```

AST · строки 277–284

```
281 Возвращает Super::IsLocalEvalDisabled() || IsSectionEffectivelyDisabled(FromSection) || IsSectionEffectivelyDisabled(ToSection)
```

<a id="sym-274017"></a>

## UMovieSceneAnimationMaskDecoration::UMovieSceneAnimationMaskDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMaskDecoration.cpp, строка 9 · function

```
UMovieSceneAnimationMaskDecoration::UMovieSceneAnimationMaskDecoration(const FObjectInitializer & ObjInit)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjInit)
11 Пустое тело функции.
```

<a id="sym-274018"></a>

## UMovieSceneAnimationMaskDecoration::CreateNewSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMaskDecoration.cpp, строка 15 · function

```
UMovieSceneSection * UMovieSceneAnimationMaskDecoration::CreateNewSection()
```

AST · строки 15–18

```
17 Возвращает NewObject<UMovieSceneAnimMixerMaskSection>(this, UMovieSceneAnimMixerMaskSection::StaticClass(), NAME_None, RF_Transactional)
```

<a id="sym-274019"></a>

## UMovieSceneAnimationMaskDecoration::GetHostedSectionClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMaskDecoration.cpp, строка 20 · function

```
TSubclassOf<UMovieSceneSection> UMovieSceneAnimationMaskDecoration::GetHostedSectionClass() const
```

Возвращает результат UMovieSceneAnimMixerMaskSection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UMovieSceneAnimMixerMaskSection::StaticClass()
```

<a id="sym-274020"></a>

## UMovieSceneAnimationMaskDecoration::AddSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMaskDecoration.cpp, строка 25 · function

```
void UMovieSceneAnimationMaskDecoration::AddSection(UMovieSceneSection * InSection)
```

AST · строки 25–75

```
27 Объявляет — UMovieSceneAnimMixerMaskSection* NewMaskSection = Cast<UMovieSceneAnimMixerMaskSection>(InSection);
28 Если (!NewMaskSection)
30   Завершает вызов без значения
33 Вызывает Modify()
35 Объявляет — const TRange<FFrameNumber> NewSectionRange = NewMaskSection->GetRange();
37 Если (NewSectionRange.GetLowerBound().IsClosed() && NewSectionRange.GetUpperBound().IsClosed())
39   Перебор — for (UMovieSceneSection* Section : MaskSections)
41     Объявляет — const TRange<FFrameNumber> CurrentSectionRange = Section->GetRange();
42     Если (CurrentSectionRange.GetUpperBound().IsOpen() || CurrentSectionRange.GetLowerBound().IsOpen())
44       Переходит к следующей итерации — continue;
46     Если (CurrentSectionRange.Overlaps(NewSectionRange))
48       Если (Section->GetInclusiveStartFrame() < NewMaskSection->GetInclusiveStartFrame())
50         Вызывает Section->SetEndFrame(NewMaskSection->GetInclusiveStartFrame())
52       Иначе
54         Вызывает NewMaskSection->SetEndFrame(Section->GetInclusiveStartFrame())
60 Вызывает MaskSections.Add(NewMaskSection)
62 Вызывает MarkAsChanged()
63 Ветка препроцессора — #if WITH_EDITOR
64   Вызывает MarkStructureChanged()
67 Объявляет — UMovieSceneAnimationMixerLayer* Layer = GetTypedOuter<UMovieSceneAnimationMixerLayer>();
68 Вызывает NewMaskSection->SetAnimMixerLayer(Layer)
71 Если (Layer)
73   Вызывает NewMaskSection->SetRowIndex(Layer->GetLayerIndex())
```

<a id="sym-274021"></a>

## UMovieSceneAnimationMaskDecoration::RemoveSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMaskDecoration.cpp, строка 77 · function

```
void UMovieSceneAnimationMaskDecoration::RemoveSection(UMovieSceneSection & SectionToRemove)
```

AST · строки 77–85

```
79 Вызывает Modify()
80 Вызывает MaskSections.RemoveAll([&SectionToRemove](const UMovieSceneSection* InSection){ return InSection == &SectionToRemove; })
81 Вызывает MarkAsChanged()
82 Ветка препроцессора — #if WITH_EDITOR
83   Вызывает MarkStructureChanged()
```

<a id="sym-274022"></a>

## UMovieSceneAnimationMaskDecoration::RemoveSection::__anoneb4ba59e0102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMaskDecoration.cpp, строка 80 · function

```
UMovieSceneAnimationMaskDecoration::RemoveSection::__anoneb4ba59e0102(const UMovieSceneSection* InSection)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [&SectionToRemove]
80 Возвращает InSection == &SectionToRemove
```

<a id="sym-274023"></a>

## UMovieSceneAnimationMaskDecoration::PostEditUndo

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMaskDecoration.cpp, строка 88 · function

```
void UMovieSceneAnimationMaskDecoration::PostEditUndo()
```

AST · строки 88–103

```
90 Вызывает Super::PostEditUndo()
93 Объявляет — UMovieSceneAnimationMixerLayer* Layer = GetTypedOuter<UMovieSceneAnimationMixerLayer>();
94 Перебор — for (TObjectPtr<UMovieSceneSection> Section : MaskSections)
96   Если (UMovieSceneAnimMixerMaskSection* MaskSection = Cast<UMovieSceneAnimMixerMaskSection>(Section))
98     Вызывает MaskSection->SetAnimMixerLayer(Layer)
102 Вызывает MarkStructureChanged()
```

<a id="sym-274024"></a>

## UMovieSceneAnimationMixerLayer::UMovieSceneAnimationMixerLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerLayer.cpp, строка 8 · function

```
UMovieSceneAnimationMixerLayer::UMovieSceneAnimationMixerLayer(const FObjectInitializer & ObjInit)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjInit)
10 Пустое тело функции.
```

<a id="sym-274025"></a>

## UMovieSceneAnimationMixerLayer::SetChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerLayer.cpp, строка 13 · function

```
void UMovieSceneAnimationMixerLayer::SetChildTrack(UMovieSceneTrack * InTrack)
```

AST · строки 13–28

```
15 Если (ChildTrack != InTrack)
17   Вызывает Modify()
20   Если (InTrack && Sections.Num() > 0)
22     Вызывает Sections.Empty()
25   Записывает в ChildTrack значение InTrack
26   Вызывает MarkAsChanged()
```

<a id="sym-274026"></a>

## UMovieSceneAnimationMixerLayer::AddSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerLayer.cpp, строка 30 · function

```
void UMovieSceneAnimationMixerLayer::AddSection(UMovieSceneSection * Section)
```

AST · строки 30–45

```
32 Если (Section && !Sections.Contains(Section))
34   Вызывает Modify()
37   Если (ChildTrack)
39     Записывает в ChildTrack значение nullptr
42   Вызывает Sections.Add(Section)
43   Вызывает MarkAsChanged()
```

<a id="sym-274027"></a>

## UMovieSceneAnimationMixerLayer::RemoveSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerLayer.cpp, строка 47 · function

```
void UMovieSceneAnimationMixerLayer::RemoveSection(UMovieSceneSection * Section)
```

AST · строки 47–55

```
49 Если (Sections.Contains(Section))
51   Вызывает Modify()
52   Вызывает Sections.Remove(Section)
53   Вызывает MarkAsChanged()
```

<a id="sym-274028"></a>

## UMovieSceneAnimationMixerLayer::ContainsSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerLayer.cpp, строка 57 · function

```
bool UMovieSceneAnimationMixerLayer::ContainsSection(UMovieSceneSection * Section) const
```

Возвращает результат Sections.Contains с аргументами Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Sections.Contains(Section)
```

<a id="sym-274029"></a>

## UMovieSceneAnimationMixerLayer::GetLayerIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerLayer.cpp, строка 62 · function

```
int32 UMovieSceneAnimationMixerLayer::GetLayerIndex() const
```

AST · строки 62–70

```
64 Если (const UMovieSceneAnimationMixerTrack* MixerTrack = GetMixerTrack())
66   Возвращает MixerTrack->GetLayers().IndexOfByKey(this)
69 Возвращает INDEX_NONE
```

<a id="sym-274030"></a>

## UMovieSceneAnimationMixerLayer::GetMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerLayer.cpp, строка 72 · function

```
const UMovieSceneAnimationMixerTrack * UMovieSceneAnimationMixerLayer::GetMixerTrack() const
```

AST · строки 72–75

```
74 Возвращает GetTypedOuter<UMovieSceneAnimationMixerTrack>()
```

<a id="sym-274031"></a>

## UMovieSceneAnimationMixerLayer::GetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerLayer.cpp, строка 79 · function

```
FText UMovieSceneAnimationMixerLayer::GetDisplayName() const
```

AST · строки 79–107

```
81 Если (!DisplayName.IsEmpty())
83   Возвращает DisplayName
86 Объявляет — FText LayerNumberText = NSLOCTEXT("MovieSceneAnimationMixerLayer", "DefaultLayerName", "Mix Layer");
88 Объявляет — UMovieSceneAnimationMixerTrack* ParentTrack = Cast<UMovieSceneAnimationMixerTrack>(GetOuter());
89 Если (ParentTrack)
91   Объявляет — int32 LayerIndex = ParentTrack->GetLayers().IndexOfByKey(this);
92   Если (LayerIndex != INDEX_NONE)
94     Записывает в LayerNumberText значение FText::Format(NSLOCTEXT("MovieSceneAnimationMixerLayer", "LayerNameFormat", "Mix Layer {0}"), FText::AsNumber(LayerIndex + 1))
99 Если (ChildTrack)
101   Возвращает FText::Format(NSLOCTEXT("MovieSceneAnimationMixerLayer", "ChildTrackLayerNameFormat", "{0}: {1}"), LayerNumberText, ChildTrack->GetDisplayName())
103 Иначе
105   Возвращает LayerNumberText
```

<a id="sym-274032"></a>

## UMovieSceneAnimationMixerLayer::SetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerLayer.cpp, строка 109 · function

```
void UMovieSceneAnimationMixerLayer::SetDisplayName(const FText & InDisplayName)
```

AST · строки 109–116

```
111 Если (!GetDisplayName().EqualTo(InDisplayName))
113   Записывает в DisplayName значение InDisplayName
114   Вызывает MarkAsChanged()
```

<a id="sym-274033"></a>

## __anonbd365a440111::ComputeEvalDisabledSig

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 33 · function

```
uint32 __anonbd365a440111::ComputeEvalDisabledSig(const UMovieSceneTrack * Track)
```

AST · строки 33–45

```
35 Объявляет — uint32 Sig = Track->IsEvalDisabled(/*bInCheckLocal=*/true) ? 0xF00Du : 0u;
36 Объявляет — const int32 MaxRow = Track->GetMaxRowIndex();
37 Цикл — for (int32 Row = 0; Row <= MaxRow; ++Row)
39   Если (Track->IsRowEvalDisabled(Row, /*bInCheckLocal=*/true))
41     Записывает в Sig значение HashCombineFast(Sig, (uint32)(Row + 1))
44 Возвращает Sig
```

<a id="sym-274034"></a>

## FMovieSceneByteChannelDefaultOnly::SerializeFromMismatchedTag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 48 · function

```
bool FMovieSceneByteChannelDefaultOnly::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 48–58

```
50 Объявляет — static const FName MovieSceneByteChannel("MovieSceneByteChannel");
51 Если (Tag.GetType().IsStruct(MovieSceneByteChannel))
53   Вызывает StaticStruct()->SerializeItem(Slot, this, nullptr)
54   Возвращает true
57 Возвращает false
```

<a id="sym-274035"></a>

## UMovieSceneRootMotionHostSection::SetOwnerDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 60 · function

```
void UMovieSceneRootMotionHostSection::SetOwnerDecoration(UObject * InOwnerDecoration)
```

Выполняет присваивание OwnerDecoration из InOwnerDecoration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в OwnerDecoration значение InOwnerDecoration
```

<a id="sym-274036"></a>

## UMovieSceneRootMotionHostSection::CacheChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 65 · function

```
EMovieSceneChannelProxyType UMovieSceneRootMotionHostSection::CacheChannelProxy()
```

AST · строки 65–76

```
67 Если (IMovieSceneChannelDecoration* ChannelDecoration = Cast<IMovieSceneChannelDecoration>(OwnerDecoration))
69   Объявляет — FMovieSceneChannelProxyData ChannelProxyData;
70   Объявляет — EMovieSceneChannelProxyType ProxyType = ChannelDecoration->PopulateChannelProxy(ChannelProxyData);
71   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(ChannelProxyData))
72   Возвращает ProxyType
74 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>()
75 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-274037"></a>

## UMovieSceneRootMotionSettingsDecoration::UMovieSceneRootMotionSettingsDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 78 · function

```
UMovieSceneRootMotionSettingsDecoration::UMovieSceneRootMotionSettingsDecoration(const FObjectInitializer & ObjInit)
```

AST · строки 78–121

```
79 Инициализирует — : Super(ObjInit)
81 Вызывает Location[0].SetDefault(0.0)
82 Вызывает Location[1].SetDefault(0.0)
83 Вызывает Location[2].SetDefault(0.0)
84 Вызывает Rotation[0].SetDefault(0.0)
85 Вызывает Rotation[1].SetDefault(0.0)
86 Вызывает Rotation[2].SetDefault(0.0)
88 Вызывает RootMotionSpace.SetEnum(StaticEnum<EMovieSceneRootMotionSpace>())
89 Вызывает RootMotionSpace.SetDefault((uint8)EMovieSceneRootMotionSpace::AnimationSpace)
91 Вызывает RootMotionSourceChannel.SetEnum(StaticEnum<EMovieSceneRootMotionSource>())
92 Вызывает RootMotionSourceChannel.SetDefault((uint8)EMovieSceneRootMotionSource::RootBone)
94 Вызывает TransformMode.SetEnum(StaticEnum<EMovieSceneRootMotionTransformMode>())
95 Вызывает TransformMode.SetDefault((uint8)EMovieSceneRootMotionTransformMode::Offset)
97 Вызывает KeepStateChannel.SetEnum(StaticEnum<EMovieSceneRootMotionKeepState>())
98 Вызывает KeepStateChannel.SetDefault((uint8)EMovieSceneRootMotionKeepState::DontKeep)
100 Вызывает LoopModeChannel.SetEnum(StaticEnum<EMovieSceneAnimLoopMode>())
101 Вызывает LoopModeChannel.SetDefault((uint8)EMovieSceneAnimLoopMode::Accumulated)
106 Объявляет — auto InvalidateCacheLambda = [this]() { if (UMovieSceneAnimationMixerTrack* MixerTrack = GetTypedOuter<UMovieSceneAnimationMixerTrack>()) { MixerTrack->InvalidateAccumulatedOffsetCache(); } };
114 Вызывает OnSignatureChanged().AddWeakLambda(this, InvalidateCacheLambda)
117 Если (UMovieSceneSection* OwnerSection = GetTypedOuter<UMovieSceneSection>())
119   Вызывает OwnerSection->OnSignatureChanged().AddWeakLambda(this, InvalidateCacheLambda)
```

<a id="sym-274038"></a>

## UMovieSceneRootMotionSettingsDecoration::UMovieSceneRootMotionSettingsDecoration::__anonbd365a440202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 107 · function

```
UMovieSceneRootMotionSettingsDecoration::UMovieSceneRootMotionSettingsDecoration::__anonbd365a440202()
```

Лямбда AST · строки 107–112

```
106 Захват лямбды — [this]
108 Если (UMovieSceneAnimationMixerTrack* MixerTrack = GetTypedOuter<UMovieSceneAnimationMixerTrack>())
110   Вызывает MixerTrack->InvalidateAccumulatedOffsetCache()
```

<a id="sym-274039"></a>

## UMovieSceneRootMotionSettingsDecoration::OnDecorationAdded

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 123 · function

```
void UMovieSceneRootMotionSettingsDecoration::OnDecorationAdded(UMovieSceneSection * Section)
```

AST · строки 123–134

```
127 Если (UMovieSceneAnimationMixerTrack* MixerTrack = Section ? Section->GetTypedOuter<UMovieSceneAnimationMixerTrack>() : nullptr)
129   Если (!MixerTrack->FindDecoration<UMovieSceneRootMotionTargetDecoration>())
131     Вызывает MixerTrack->GetOrCreateDecoration<UMovieSceneRootMotionTargetDecoration>()
```

<a id="sym-274040"></a>

## UMovieSceneRootMotionSettingsDecoration::OnDecorationAdded

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 136 · function

```
void UMovieSceneRootMotionSettingsDecoration::OnDecorationAdded(UMovieSceneTrack * Track)
```

AST · строки 136–150

```
140 Если (UMovieSceneAnimationTrackDecoration* TrackDecoration = Track ? Track->FindDecoration<UMovieSceneAnimationTrackDecoration>() : nullptr)
142   Если (UMovieSceneAnimationMixerTrack* MixerTrack = TrackDecoration->MixerTrack)
144     Если (!MixerTrack->FindDecoration<UMovieSceneRootMotionTargetDecoration>())
146       Вызывает MixerTrack->GetOrCreateDecoration<UMovieSceneRootMotionTargetDecoration>()
```

<a id="sym-274041"></a>

## UMovieSceneRootMotionSettingsDecoration::GetFirstLoopBoundary

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 152 · function

```
TOptional<FFrameTime> UMovieSceneRootMotionSettingsDecoration::GetFirstLoopBoundary(const FFrameRate & TickResolution) const
```

AST · строки 152–184

```
154 Объявляет — UMovieSceneSection* OwnerSection = GetTypedOuter<UMovieSceneSection>();
155 Объявляет — auto* SkelAnimSection = OwnerSection ? Cast<UMovieSceneSkeletalAnimationSection>(OwnerSection) : nullptr;
156 Если (!SkelAnimSection || !OwnerSection->HasStartFrame() || !OwnerSection->HasEndFrame())
158   Возвращает {}
161 Объявляет — const float SequenceLength = SkelAnimSection->Params.GetSequenceLength();
162 Если (SequenceLength <= KINDA_SMALL_NUMBER)
164   Возвращает {}
170 Объявляет — FMovieSceneSequenceTransform Transform = SkelAnimSection->Params.MakeTransform( TickResolution, OwnerSection->GetRange());
173 Объявляет — TOptional<FFrameTime> FirstBoundary;
174 Вызывает Transform.ExtractBoundariesWithinRange( FFrameTime(OwnerSection->GetInclusiveStartFrame()), FFrameTime(OwnerSection->GetExclusiveEndFrame()), [&FirstBoundary, &Transform, SequenceLength](FFrameTime Boundary) -> bool { FirstBoundary = FFrameTime(UMovieSceneRootMotionSection::ResolveLoopTransitionTick(Transform, Boundary, SequenceLength)); return false; // stop after first })
183 Возвращает FirstBoundary
```

<a id="sym-274042"></a>

## UMovieSceneRootMotionSettingsDecoration::GetFirstLoopBoundary::__anonbd365a440302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 178 · function

```
bool UMovieSceneRootMotionSettingsDecoration::GetFirstLoopBoundary::__anonbd365a440302(FFrameTime Boundary)
```

Лямбда AST · строки 178–181

```
177 Захват лямбды — [&FirstBoundary, &Transform, SequenceLength]
179 Записывает в FirstBoundary значение FFrameTime(UMovieSceneRootMotionSection::ResolveLoopTransitionTick(Transform, Boundary, SequenceLength))
180 Возвращает false
```

<a id="sym-274043"></a>

## UMovieSceneRootMotionSettingsDecoration::GetInitialRootTransformAtTime

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 186 · function

```
FTransform UMovieSceneRootMotionSettingsDecoration::GetInitialRootTransformAtTime(FFrameTime Time,const FFrameRate & TickResolution) const
```

AST · строки 186–199

```
188 Если (!bInitialRootTransformValid)
190   Возвращает FTransform::Identity
193 Объявляет — TOptional<FFrameTime> FirstLoop = GetFirstLoopBoundary(TickResolution);
194 Если (FirstLoop.IsSet() && Time >= FirstLoop.GetValue())
196   Возвращает LoopStartRootTransform
198 Возвращает InitialRootTransform
```

<a id="sym-274044"></a>

## UMovieSceneRootMotionSettingsDecoration::GetRootTransformMode

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 201 · function

```
EMovieSceneRootMotionTransformMode UMovieSceneRootMotionSettingsDecoration::GetRootTransformMode() const
```

AST · строки 201–204

```
203 Возвращает (EMovieSceneRootMotionTransformMode)TransformMode.GetDefault().Get((uint8)EMovieSceneRootMotionTransformMode::Offset)
```

<a id="sym-274045"></a>

## UMovieSceneRootMotionSettingsDecoration::GetRootMotionSource

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 206 · function

```
EMovieSceneRootMotionSource UMovieSceneRootMotionSettingsDecoration::GetRootMotionSource() const
```

AST · строки 206–209

```
208 Возвращает (EMovieSceneRootMotionSource)RootMotionSourceChannel.GetDefault().Get((uint8)EMovieSceneRootMotionSource::RootBone)
```

<a id="sym-274046"></a>

## UMovieSceneRootMotionSettingsDecoration::PopulateChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 211 · function

```
EMovieSceneChannelProxyType UMovieSceneRootMotionSettingsDecoration::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData)
```

AST · строки 211–358

```
213 Объявляет — EMovieSceneRootMotionTransformMode CurrentTransformMode = GetRootTransformMode();
215 Ветка препроцессора — #if WITH_EDITOR
216   Объявляет — int32 SortOrder = 0;
218   Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
219   Вызывает ChannelMetaData.SetIdentifiers("Space", LOCTEXT("Space", "Space"))
220   Записывает в ChannelMetaData.WeakOwningObject значение this
221   Записывает в ChannelMetaData.SortOrder значение SortOrder++
222   Вызывает OutProxyData.Add(RootMotionSpace, ChannelMetaData, TMovieSceneExternalValue<uint8>())
225   Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
226   Вызывает ChannelMetaData.SetIdentifiers("RootMotionSource", LOCTEXT("Source", "Source"))
227   Записывает в ChannelMetaData.WeakOwningObject значение this
228   Записывает в ChannelMetaData.SortOrder значение SortOrder++
229   Вызывает OutProxyData.Add(RootMotionSourceChannel, ChannelMetaData, TMovieSceneExternalValue<uint8>())
232   Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
233   Вызывает ChannelMetaData.SetIdentifiers("Root Mode", LOCTEXT("Mode", "Mode"))
234   Записывает в ChannelMetaData.WeakOwningObject значение this
235   Записывает в ChannelMetaData.SortOrder значение SortOrder++
236   Вызывает OutProxyData.Add(TransformMode, ChannelMetaData, TMovieSceneExternalValue<uint8>())
238   Если (CurrentTransformMode != EMovieSceneRootMotionTransformMode::Override)
240     Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
241     Вызывает ChannelMetaData.SetIdentifiers("LoopMode", LOCTEXT("LoopMode", "Loop Mode"))
242     Записывает в ChannelMetaData.WeakOwningObject значение this
243     Записывает в ChannelMetaData.SortOrder значение SortOrder++
244     Вызывает OutProxyData.Add(LoopModeChannel, ChannelMetaData, TMovieSceneExternalValue<uint8>())
247   Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
248   Вызывает ChannelMetaData.SetIdentifiers("KeepState", LOCTEXT("KeepState", "Keep Root Motion"))
249   Записывает в ChannelMetaData.WeakOwningObject значение this
250   Записывает в ChannelMetaData.SortOrder значение SortOrder++
251   Вызывает OutProxyData.Add(KeepStateChannel, ChannelMetaData, TMovieSceneExternalValue<uint8>())
254   Если (CurrentTransformMode != EMovieSceneRootMotionTransformMode::Asset)
256     Объявляет — FName SliderExponent("SliderExponent");
257     Объявляет — FText OffsetGroup = LOCTEXT("RootMotionOffset", "Offset");
260     Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
261     Вызывает ChannelMetaData.SetIdentifiers("RootBaseLocation.X", AxisDisplayInfo::GetAxisDisplayName(EAxisList::X), OffsetGroup)
262     Записывает в ChannelMetaData.Color значение AxisDisplayInfo::GetAxisColor(EAxisList::X)
263     Записывает в ChannelMetaData.WeakOwningObject значение this
264     Записывает в ChannelMetaData.SortOrder значение SortOrder++
265     Вызывает ChannelMetaData.PropertyMetaData.Add(SliderExponent, TEXT("0.2"))
266     Вызывает OutProxyData.Add(Location[0], ChannelMetaData, TMovieSceneExternalValue<double>())
269     Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
270     Вызывает ChannelMetaData.SetIdentifiers("RootBaseLocation.Y", AxisDisplayInfo::GetAxisDisplayName(EAxisList::Y), OffsetGroup)
271     Записывает в ChannelMetaData.Color значение AxisDisplayInfo::GetAxisColor(EAxisList::Y)
272     Записывает в ChannelMetaData.WeakOwningObject значение this
273     Записывает в ChannelMetaData.SortOrder значение SortOrder++
274     Вызывает ChannelMetaData.PropertyMetaData.Add(SliderExponent, TEXT("0.2"))
275     Вызывает OutProxyData.Add(Location[1], ChannelMetaData, TMovieSceneExternalValue<double>())
278     Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
279     Вызывает ChannelMetaData.SetIdentifiers("RootBaseLocation.Z", AxisDisplayInfo::GetAxisDisplayName(EAxisList::Z), OffsetGroup)
280     Записывает в ChannelMetaData.Color значение AxisDisplayInfo::GetAxisColor(EAxisList::Z)
281     Записывает в ChannelMetaData.WeakOwningObject значение this
282     Записывает в ChannelMetaData.SortOrder значение SortOrder++
283     Вызывает ChannelMetaData.PropertyMetaData.Add(SliderExponent, TEXT("0.2"))
284     Вызывает OutProxyData.Add(Location[2], ChannelMetaData, TMovieSceneExternalValue<double>())
287     Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
288     Вызывает ChannelMetaData.SetIdentifiers("RootBaseRotation.X", LOCTEXT("RotationX", "Roll"), OffsetGroup)
289     Записывает в ChannelMetaData.Color значение AxisDisplayInfo::GetAxisColor(EAxisList::X)
290     Записывает в ChannelMetaData.WeakOwningObject значение this
291     Записывает в ChannelMetaData.SortOrder значение SortOrder++
292     Вызывает ChannelMetaData.PropertyMetaData.Add(SliderExponent, TEXT("0.2"))
293     Вызывает OutProxyData.Add(Rotation[0], ChannelMetaData, TMovieSceneExternalValue<double>())
296     Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
297     Вызывает ChannelMetaData.SetIdentifiers("RootBaseRotation.Y", LOCTEXT("RotationY", "Pitch"), OffsetGroup)
298     Записывает в ChannelMetaData.Color значение AxisDisplayInfo::GetAxisColor(EAxisList::Y)
299     Записывает в ChannelMetaData.WeakOwningObject значение this
300     Записывает в ChannelMetaData.SortOrder значение SortOrder++
301     Вызывает ChannelMetaData.PropertyMetaData.Add(SliderExponent, TEXT("0.2"))
302     Вызывает OutProxyData.Add(Rotation[1], ChannelMetaData, TMovieSceneExternalValue<double>())
305     Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
306     Вызывает ChannelMetaData.SetIdentifiers("RootBaseRotation.Z", LOCTEXT("RotationZ", "Yaw"), OffsetGroup)
307     Записывает в ChannelMetaData.Color значение AxisDisplayInfo::GetAxisColor(EAxisList::Z)
308     Записывает в ChannelMetaData.WeakOwningObject значение this
309     Записывает в ChannelMetaData.SortOrder значение SortOrder++
310     Вызывает ChannelMetaData.PropertyMetaData.Add(SliderExponent, TEXT("0.2"))
311     Вызывает OutProxyData.Add(Rotation[2], ChannelMetaData, TMovieSceneExternalValue<double>())
315   Ветка препроцессора — #if WITH_EDITOR
316     Если (CurrentTransformMode == EMovieSceneRootMotionTransformMode::BoneMatch && BoneMatchChannel.GetNumKeys() > 0)
318       Объявляет — const bool bMatchValid = GetBoneMatchData().bIsValid;
319       Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
320       Вызывает ChannelMetaData.SetIdentifiers("BoneMatch", bMatchValid ? LOCTEXT("BoneMatch", "Bone Match") : LOCTEXT("BoneMatchInvalid", "Bone Match (invalid)"))
324       Записывает в ChannelMetaData.WeakOwningObject значение this
325       Записывает в ChannelMetaData.SortOrder значение SortOrder++
326       Вызывает OutProxyData.Add(BoneMatchChannel, ChannelMetaData)
330   Ветка препроцессора — #else
332     Если (CurrentTransformMode != EMovieSceneRootMotionTransformMode::Asset)
334       Вызывает OutProxyData.Add(RootMotionSpace)
335       Вызывает OutProxyData.Add(RootMotionSourceChannel)
336       Вызывает OutProxyData.Add(TransformMode)
339     Если (CurrentTransformMode != EMovieSceneRootMotionTransformMode::Override)
341       Вызывает OutProxyData.Add(LoopModeChannel)
343     Вызывает OutProxyData.Add(KeepStateChannel)
345     Вызывает OutProxyData.Add(Location[0])
346     Вызывает OutProxyData.Add(Location[1])
347     Вызывает OutProxyData.Add(Location[2])
349     Вызывает OutProxyData.Add(Rotation[0])
350     Вызывает OutProxyData.Add(Rotation[1])
351     Вызывает OutProxyData.Add(Rotation[2])
353     Вызывает OutProxyData.Add(BoneMatchChannel)
357 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-274047"></a>

## UMovieSceneRootMotionSettingsDecoration::ExtendEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 360 · function

```
void UMovieSceneRootMotionSettingsDecoration::ExtendEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 360–396

```
362 Объявляет — using namespace UE::MovieScene;
363 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
365 Объявляет — FMovieSceneRootMotionSettings RootMotionSettings;
367 Записывает в RootMotionSettings.RootMotionSpace значение (EMovieSceneRootMotionSpace)RootMotionSpace.GetDefault().Get((uint8)EMovieSceneRootMotionSpace::AnimationSpace)
368 Записывает в RootMotionSettings.RootMotionSource значение GetRootMotionSource()
369 Записывает в RootMotionSettings.TransformMode значение GetRootTransformMode()
370 Записывает в RootMotionSettings.LoopMode значение GetLoopMode()
372 Объявляет — UMovieSceneSkeletalAnimationSection* AnimSection = GetTypedOuter<UMovieSceneSkeletalAnimationSection>();
373 Если (AnimSection)
375   Записывает в RootMotionSettings.LegacySwapRootBone значение AnimSection->Params.SwapRootBone
379 Записывает в RootMotionSettings.RootOriginLocation значение RootOriginLocation
381 Если (RootMotionSettings.TransformMode != EMovieSceneRootMotionTransformMode::Asset)
383   Записывает в RootMotionSettings.OffsetChannels[0] значение &Location[0]
384   Записывает в RootMotionSettings.OffsetChannels[1] значение &Location[1]
385   Записывает в RootMotionSettings.OffsetChannels[2] значение &Location[2]
386   Записывает в RootMotionSettings.OffsetChannels[3] значение &Rotation[0]
387   Записывает в RootMotionSettings.OffsetChannels[4] значение &Rotation[1]
388   Записывает в RootMotionSettings.OffsetChannels[5] значение &Rotation[2]
391 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(AnimMixerComponents->RootMotionSettings, RootMotionSettings) .AddConditional(AnimMixerComponents->BoneMatchTransform, GetBoneMatchData().MatchTransform, HasBoneMatch() && GetBoneMatchData().bIsValid) )
```

<a id="sym-274048"></a>

## UMovieSceneRootMotionSettingsDecoration::GetSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 398 · function

```
TArrayView<TObjectPtr<UMovieSceneSection>> UMovieSceneRootMotionSettingsDecoration::GetSections()
```

AST · строки 398–408

```
402 Если (!GetTypedOuter<UMovieSceneSection>())
404   Вызывает EnsureHostSection()
405   Возвращает TArrayView<TObjectPtr<UMovieSceneSection>>(&HostSection, 1)
407 Возвращает TArrayView<TObjectPtr<UMovieSceneSection>>()
```

<a id="sym-274049"></a>

## UMovieSceneRootMotionSettingsDecoration::EnsureHostSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 410 · function

```
void UMovieSceneRootMotionSettingsDecoration::EnsureHostSection()
```

AST · строки 410–420

```
412 Если (!HostSection)
414   Объявляет — UMovieSceneRootMotionHostSection* NewSection = NewObject<UMovieSceneRootMotionHostSection>(this, NAME_None, RF_Transactional);
415   Вызывает NewSection->SetOwnerDecoration(this)
416   Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
417   Вызывает NewSection->SetColorTint(FColor(20, 70, 70, 200))
418   Записывает в HostSection значение NewSection
```

<a id="sym-274050"></a>

## UMovieSceneAnimationSectionDecoration::ExtendEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 422 · function

```
void UMovieSceneAnimationSectionDecoration::ExtendEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 422–451

```
424 Объявляет — using namespace UE::MovieScene;
425 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
427 Объявляет — UMovieSceneSection* Section = GetTypedOuter<UMovieSceneSection>();
428 Объявляет — UMovieSceneAnimationMixerLayer* MixerLayer = MixerTrack ? MixerTrack->GetLayerForSection(Section) : nullptr;
430 Объявляет — TInstancedStruct<FMovieSceneMixedAnimationTarget> Target;
431 Если (MixerTrack != nullptr && MixerTrack->MixedAnimationTarget.IsValid())
433   Записывает в Target значение MixerTrack->MixedAnimationTarget
435 Иначе
437   Записывает в Target значение TInstancedStruct<FMovieSceneMixedAnimationTarget>::Make()
440 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddTag(FMovieSceneTracksComponentTypes::Get()->Tags.AnimMixerPoseProducer) // Mixer pose producers are routed/blended by the mixer (by target), not by hierarchical bias. .AddTag(FBuiltInComponentTypes::Get()->Tags.IgnoreHierarchicalBias) .Add(AnimMixerComponents->Target, Target) .Add(AnimMixerComponents->Priority, MixerLayer ? MixerLayer->GetLayerIndex() : 0) .Add(AnimMixerComponents->MixerLayer, MixerLayer) .Add(AnimMixerComponents->EntityOwner, FObjectKey(Section)) .AddMutualComponents() )
```

<a id="sym-274051"></a>

## WouldCreateBoneMatchCycle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 453 · function

```
bool WouldCreateBoneMatchCycle(UMovieSceneSection * CandidateSection,UMovieSceneSection * TargetSection)
```

AST · строки 453–477

```
455 Объявляет — TSet<UMovieSceneSection*> Visited;
456 Объявляет — UMovieSceneSection* Current = CandidateSection;
457 Цикл с условием — while (Current)
459   Если (Current == TargetSection)
461     Возвращает true
463   Если (Visited.Contains(Current))
465     Выходит из ближайшего цикла или switch — break;
467   Вызывает Visited.Add(Current)
469   Объявляет — UMovieSceneRootMotionSettingsDecoration* Decoration = Current->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
470   Если (!Decoration || !Decoration->HasBoneMatch())
472     Выходит из ближайшего цикла или switch — break;
474   Записывает в Current значение Decoration->GetBoneMatchData().ReferenceSection.Get()
476 Возвращает false
```

<a id="sym-274052"></a>

## UMovieSceneAnimationMixerTrack::UMovieSceneAnimationMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 479 · function

```
UMovieSceneAnimationMixerTrack::UMovieSceneAnimationMixerTrack(const FObjectInitializer & ObjInit)
```

AST · строки 479–507

```
480 Инициализирует — : Super(ObjInit)
482 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
484 Ветка препроцессора — #if WITH_EDITORONLY_DATA
485   Записывает в TrackTint значение FColor(66, 56, 88, 255)
486   Записывает в bSupportsDefaultSections значение false
489 Записывает в MixedAnimationTarget значение TInstancedStruct<FMovieSceneMixedAnimationTarget>::Make()
494 Вызывает OnSignatureChanged().AddWeakLambda(this, [this]() { if (UMovieSceneRootMotionTargetDecoration* Decoration = FindDecoration<UMovieSceneRootMotionTargetDecoration>()) { if (UMovieSceneRootMotionSection* RootMotionSection = Decoration->GetRootMotionSection()) { if (RootMotionSection->CacheBuiltEvalDisabledSig != ComputeEvalDisabledSig(this)) { InvalidateAccumulatedOffsetCache(); } } } })
```

<a id="sym-274053"></a>

## UMovieSceneAnimationMixerTrack::UMovieSceneAnimationMixerTrack::__anonbd365a440402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 495 · function

```
UMovieSceneAnimationMixerTrack::UMovieSceneAnimationMixerTrack::__anonbd365a440402()
```

Лямбда AST · строки 495–506

```
494 Захват лямбды — [this]
496 Если (UMovieSceneRootMotionTargetDecoration* Decoration = FindDecoration<UMovieSceneRootMotionTargetDecoration>())
498   Если (UMovieSceneRootMotionSection* RootMotionSection = Decoration->GetRootMotionSection())
500     Если (RootMotionSection->CacheBuiltEvalDisabledSig != ComputeEvalDisabledSig(this))
502       Вызывает InvalidateAccumulatedOffsetCache()
```

<a id="sym-274054"></a>

## UMovieSceneAnimationMixerTrack::SupportsType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 510 · function

```
bool UMovieSceneAnimationMixerTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 510–528

```
512 Если (Super::SupportsType(SectionClass))
514   Возвращает true
517 Объявляет — UClass* Class = SectionClass.Get();
518 Если (!Class || !Class->ImplementsInterface(UMovieSceneAnimationMixerItemInterface::StaticClass()))
520   Возвращает false
526 Объявляет — const IMovieSceneAnimationMixerItemInterface* MixerItem = Cast<IMovieSceneAnimationMixerItemInterface>(Class->GetDefaultObject());
527 Возвращает MixerItem && MixerItem->IsVisibleInAddSectionMenu()
```

<a id="sym-274055"></a>

## UMovieSceneAnimationMixerTrack::GetDecorationContainerForRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 530 · function

```
UMovieSceneDecorationContainerObject * UMovieSceneAnimationMixerTrack::GetDecorationContainerForRow(int32 RowIndex) const
```

Возвращает результат GetLayer с аргументами RowIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает GetLayer(RowIndex)
```

<a id="sym-274056"></a>

## UMovieSceneAnimationMixerTrack::PopulateEvaluationTree

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 535 · function

```
bool UMovieSceneAnimationMixerTrack::PopulateEvaluationTree(TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData) const
```

AST · строки 535–550

```
537 Вызывает UE::MovieScene::FEvaluationTreePopulationRules::HighPassPerRow(AnimationSections, OutData)
539 Перебор — for (const UMovieSceneAnimationMixerLayer* Layer : GetLayers())
541   Перебор — for (UObject* Decoration : Layer->GetActiveDecorations())
543     Если (IMovieSceneSectionProviderDecoration* SectionProvider = Cast<IMovieSceneSectionProviderDecoration>(Decoration))
545       Вызывает UE::MovieScene::FEvaluationTreePopulationRules::Blended(SectionProvider->GetSections(), OutData)
549 Возвращает true
```

<a id="sym-274057"></a>

## UMovieSceneAnimationMixerTrack::FixRowIndices

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 552 · function

```
bool UMovieSceneAnimationMixerTrack::FixRowIndices()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 552–556

```
555 Возвращает false
```

<a id="sym-274058"></a>

## UMovieSceneAnimationMixerTrack::RemoveSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 558 · function

```
void UMovieSceneAnimationMixerTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 558–568

```
560 Вызывает Modify()
564 Вызывает OnSectionRemovedImpl(&Section)
567 Вызывает Super::RemoveSection(Section)
```

<a id="sym-274059"></a>

## UMovieSceneAnimationMixerTrack::OnSectionAddedImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 570 · function

```
void UMovieSceneAnimationMixerTrack::OnSectionAddedImpl(UMovieSceneSection * Section)
```

AST · строки 570–623

```
572 Если (Section)
574   Объявляет — UMovieSceneAnimationSectionDecoration* ExistingDecoration = Section->FindDecoration<UMovieSceneAnimationSectionDecoration>();
575   Если (!ExistingDecoration)
577     Объявляет — UMovieSceneAnimationSectionDecoration* NewDecoration = NewObject<UMovieSceneAnimationSectionDecoration>(Section, UMovieSceneAnimationSectionDecoration::StaticClass(), NAME_None, RF_Transactional);
578     Записывает в NewDecoration->MixerTrack значение this
579     Вызывает Section->AddDecoration(NewDecoration)
581   Иначе
583     Записывает в ExistingDecoration->MixerTrack значение this
586   Если (UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Section))
588     Если (!AnimSection->FindDecoration<UMovieSceneRootMotionSettingsDecoration>())
590       Если (UAnimSequenceBase* Animation = AnimSection->Params.Animation)
592         Если (Animation->HasRootMotion())
594           Объявляет — UMovieSceneRootMotionSettingsDecoration* RootMotionSettings = NewObject<UMovieSceneRootMotionSettingsDecoration>(AnimSection, UMovieSceneRootMotionSettingsDecoration::StaticClass(), NAME_None, RF_Transactional);
595           Вызывает AnimSection->AddDecoration(RootMotionSettings)
601   Ветка препроцессора — #if WITH_EDITOR
602     Если (IMovieSceneAnimationMixerItemInterface* AnimationItemInterface = Cast<IMovieSceneAnimationMixerItemInterface>(Section))
604       Вызывает Section->SetColorTint(AnimationItemInterface->GetMixerItemTint())
609   Объявляет — int32 RowIndex = Section->GetRowIndex();
610   Объявляет — UMovieSceneAnimationMixerLayer* Layer = GetOrCreateLayer(RowIndex);
611   Если (Layer)
613     Вызывает Layer->AddSection(Section)
616   Если (!Section->IsA<UMovieSceneAnimTransitionSectionBase>())
618     Вызывает UpdateTransitionsForRow(RowIndex)
621   Вызывает InvalidateAccumulatedOffsetCache()
```

<a id="sym-274060"></a>

## UMovieSceneAnimationMixerTrack::OnSectionRemovedImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 625 · function

```
void UMovieSceneAnimationMixerTrack::OnSectionRemovedImpl(UMovieSceneSection * Section)
```

AST · строки 625–671

```
628 Если (Section)
630   Объявляет — UMovieSceneAnimationMixerLayer* Layer = GetLayerForSection(Section);
631   Если (Layer)
633     Вызывает Layer->RemoveSection(Section)
637   Объявляет — TArray<UMovieSceneAnimTransitionSectionBase*> RelatedTransitions = FindTransitionsForSection(Section);
638   Перебор — for (UMovieSceneAnimTransitionSectionBase* Transition : RelatedTransitions)
640     Вызывает RemoveSection(*Transition)
644   Перебор — for (UMovieSceneSection* OtherSection : GetAllSections())
646     Если (!OtherSection || OtherSection == Section || OtherSection->IsA<UMovieSceneAnimTransitionSectionBase>())
648       Переходит к следующей итерации — continue;
651     Объявляет — UMovieSceneRootMotionSettingsDecoration* OtherDecoration = OtherSection->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
652     Если (!OtherDecoration || !OtherDecoration->HasBoneMatch())
654       Переходит к следующей итерации — continue;
657     Объявляет — TMovieSceneChannelData<FMovieSceneBoneMatchData> Data = OtherDecoration->BoneMatchChannel.GetData();
658     Объявляет — TArrayView<FMovieSceneBoneMatchData> Values = Data.GetValues();
659     Перебор — for (FMovieSceneBoneMatchData& Value : Values)
661       Если (Value.ReferenceSection.Get() == Section)
663         Записывает в Value.bIsValid значение false
664         Записывает в Value.bIsDirty значение true
669   Вызывает InvalidateAccumulatedOffsetCache()
```

<a id="sym-274061"></a>

## UMovieSceneAnimationMixerTrack::FindTransitionsForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 673 · function

```
TArray<UMovieSceneAnimTransitionSectionBase * > UMovieSceneAnimationMixerTrack::FindTransitionsForSection(UMovieSceneSection * Section) const
```

AST · строки 673–694

```
675 Объявляет — TArray<UMovieSceneAnimTransitionSectionBase*> Result;
677 Если (!Section)
679   Возвращает Result
682 Перебор — for (UMovieSceneSection* Sec : GetAllSections())
684   Если (UMovieSceneAnimTransitionSectionBase* Transition = Cast<UMovieSceneAnimTransitionSectionBase>(Sec))
686     Если (Transition->FromSection == Section || Transition->ToSection == Section)
688       Вызывает Result.Add(Transition)
693 Возвращает Result
```

<a id="sym-274062"></a>

## UMovieSceneAnimationMixerTrack::IsOverlapLargeEnoughForTransition

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 696 · function

```
bool UMovieSceneAnimationMixerTrack::IsOverlapLargeEnoughForTransition(const TRange<FFrameNumber> & Overlap,const UObject * ContextObject)
```

AST · строки 696–728

```
698 Если (Overlap.IsEmpty() || !Overlap.HasLowerBound() || !Overlap.HasUpperBound())
700   Возвращает false
703 Объявляет — int32 OverlapTicks = Overlap.GetUpperBoundValue().Value - Overlap.GetLowerBoundValue().Value;
704 Если (OverlapTicks <= 0)
706   Возвращает false
714 Если (const UMovieScene* MovieScene = ContextObject ? ContextObject->GetTypedOuter<UMovieScene>() : nullptr)
716   Объявляет — const double DisplayRateFPS = MovieScene->GetDisplayRate().AsDecimal();
717   Если (DisplayRateFPS > 0.0)
719     Объявляет — int32 MinOverlapTicks = FMath::FloorToInt32(MovieScene->GetTickResolution().AsDecimal() / DisplayRateFPS);
720     Если (OverlapTicks < MinOverlapTicks)
722       Возвращает false
727 Возвращает true
```

<a id="sym-274063"></a>

## UMovieSceneAnimationMixerTrack::FindOverlappingSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 730 · function

```
TArray<UMovieSceneSection * > UMovieSceneAnimationMixerTrack::FindOverlappingSections(UMovieSceneSection * Section) const
```

AST · строки 730–764

```
732 Объявляет — TArray<UMovieSceneSection*> Result;
734 Если (!Section)
736   Возвращает Result
739 Объявляет — const int32 RowIndex = Section->GetRowIndex();
740 Объявляет — const TRange<FFrameNumber> SectionRange = Section->GetRange();
742 Если (UMovieSceneAnimationMixerLayer* Layer = GetLayer(RowIndex))
744   Перебор — for (UMovieSceneSection* OtherSection : Layer->GetSections())
747     Если (OtherSection == Section || OtherSection->IsA<UMovieSceneAnimTransitionSectionBase>())
750       Переходит к следующей итерации — continue;
755     Объявляет — TRange<FFrameNumber> Overlap = TRange<FFrameNumber>::Intersection(SectionRange, OtherSection->GetRange());
756     Если (IsOverlapLargeEnoughForTransition(Overlap, this))
758       Вызывает Result.Add(OtherSection)
763 Возвращает Result
```

<a id="sym-274064"></a>

## UMovieSceneAnimationMixerTrack::CountSectionsOverlappingRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 766 · function

```
int32 UMovieSceneAnimationMixerTrack::CountSectionsOverlappingRange(const TRange<FFrameNumber> & Range,int32 RowIndex) const
```

AST · строки 766–790

```
768 Объявляет — int32 Count = 0;
770 Если (UMovieSceneAnimationMixerLayer* Layer = GetLayer(RowIndex))
772   Перебор — for (UMovieSceneSection* Section : Layer->GetSections())
775     Если (Section->IsA<UMovieSceneAnimTransitionSectionBase>())
777       Переходит к следующей итерации — continue;
781     Объявляет — TRange<FFrameNumber> Overlap = TRange<FFrameNumber>::Intersection(Range, Section->GetRange());
782     Если (!Overlap.IsEmpty())
784       Операция — Count++
789 Возвращает Count
```

<a id="sym-274065"></a>

## UMovieSceneAnimationMixerTrack::FindTransitionForPair

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 792 · function

```
UMovieSceneAnimTransitionSectionBase * UMovieSceneAnimationMixerTrack::FindTransitionForPair(UMovieSceneSection * FromSection,UMovieSceneSection * ToSection) const
```

AST · строки 792–811

```
794 Если (!FromSection || !ToSection)
796   Возвращает nullptr
799 Перебор — for (UMovieSceneSection* Sec : GetAllSections())
801   Если (UMovieSceneAnimTransitionSectionBase* Transition = Cast<UMovieSceneAnimTransitionSectionBase>(Sec))
803     Если (Transition->FromSection == FromSection && Transition->ToSection == ToSection)
805       Возвращает Transition
810 Возвращает nullptr
```

<a id="sym-274066"></a>

## UMovieSceneAnimationMixerTrack::CreateTransitionSectionOfType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 813 · function

```
UMovieSceneAnimTransitionSectionBase * UMovieSceneAnimationMixerTrack::CreateTransitionSectionOfType(UMovieSceneSection * FromSection,UMovieSceneSection * ToSection,TSubclassOf<UMovieSceneAnimTransitionSectionBase> TransitionClass)
```

AST · строки 813–866

```
818 Если (!FromSection || !ToSection || !TransitionClass)
820   Возвращает nullptr
824 Если (TransitionClass->HasAnyClassFlags(CLASS_Abstract))
826   Возвращает nullptr
830 Если (FromSection->GetRowIndex() != ToSection->GetRowIndex())
832   Возвращает nullptr
836 Объявляет — TRange<FFrameNumber> Overlap = TRange<FFrameNumber>::Intersection( FromSection->GetRange(), ToSection->GetRange() );
841 Если (!IsOverlapLargeEnoughForTransition(Overlap, this))
843   Возвращает nullptr
846 Вызывает Modify()
849 Объявляет — UMovieSceneAnimTransitionSectionBase* TransitionSection = NewObject<UMovieSceneAnimTransitionSectionBase>( this, TransitionClass, NAME_None, RF_Transactional);
851 Вызывает TransitionSection->SetRange(Overlap)
852 Вызывает TransitionSection->SetRowIndex(FromSection->GetRowIndex())
853 Записывает в TransitionSection->FromSection значение FromSection
854 Записывает в TransitionSection->ToSection значение ToSection
857 Вызывает TransitionSection->SetOverlapPriority(INT32_MAX)
860 Вызывает TransitionSection->InitializeDefaultCurve()
863 Вызывает UMovieSceneTrack::AddSection(FSectionParameter{*TransitionSection})
865 Возвращает TransitionSection
```

<a id="sym-274067"></a>

## UMovieSceneAnimationMixerTrack::AutoCreateTransitionsForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 868 · function

```
void UMovieSceneAnimationMixerTrack::AutoCreateTransitionsForSection(UMovieSceneSection * Section)
```

AST · строки 868–936

```
870 Если (!Section || Section->IsA<UMovieSceneAnimTransitionSectionBase>())
872   Завершает вызов без значения
875 Объявляет — TArray<UMovieSceneSection*> OverlappingSections = FindOverlappingSections(Section);
877 Перебор — for (UMovieSceneSection* OtherSection : OverlappingSections)
879   Объявляет — TRange<FFrameNumber> SectionRange = Section->GetRange();
880   Объявляет — TRange<FFrameNumber> OtherRange = OtherSection->GetRange();
883   Если (!SectionRange.HasLowerBound() || !SectionRange.HasUpperBound() || !OtherRange.HasLowerBound() || !OtherRange.HasUpperBound())
886     Переходит к следующей итерации — continue;
889   Объявляет — FFrameNumber SectionStart = SectionRange.GetLowerBoundValue();
890   Объявляет — FFrameNumber SectionEnd = SectionRange.GetUpperBoundValue();
891   Объявляет — FFrameNumber OtherStart = OtherRange.GetLowerBoundValue();
892   Объявляет — FFrameNumber OtherEnd = OtherRange.GetUpperBoundValue();
896   Объявляет — bool bSectionInsideOther = (OtherStart <= SectionStart && SectionEnd <= OtherEnd);
897   Объявляет — bool bOtherInsideSection = (SectionStart <= OtherStart && OtherEnd <= SectionEnd);
899   Если (bSectionInsideOther || bOtherInsideSection)
902     Переходит к следующей итерации — continue;
906   Объявляет — TRange<FFrameNumber> OverlapRange = TRange<FFrameNumber>::Intersection(SectionRange, OtherRange);
909   Если (CountSectionsOverlappingRange(OverlapRange, Section->GetRowIndex()) > 2)
911     Переходит к следующей итерации — continue;
915   Объявляет — UMovieSceneSection* FromSection = nullptr;
916   Объявляет — UMovieSceneSection* ToSection = nullptr;
918   Если (SectionStart <= OtherStart)
920     Записывает в FromSection значение Section
921     Записывает в ToSection значение OtherSection
923   Иначе
925     Записывает в FromSection значение OtherSection
926     Записывает в ToSection значение Section
930   Если (!FindTransitionForPair(FromSection, ToSection))
933     Вызывает CreateTransitionSection<UMovieSceneAnimCrossfadeTransitionSection>(FromSection, ToSection)
```

<a id="sym-274068"></a>

## UMovieSceneAnimationMixerTrack::UpdateTransitionsForRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 938 · function

```
bool UMovieSceneAnimationMixerTrack::UpdateTransitionsForRow(int32 RowIndex)
```

AST · строки 938–988

```
940 Объявляет — const int32 InitialSectionCount = GetAllSections().Num();
942 Объявляет — UMovieSceneAnimationMixerLayer* Layer = GetLayer(RowIndex);
943 Если (!Layer)
945   Возвращает false
950 Объявляет — TArray<UMovieSceneSection*> SectionsOnRow;
951 Объявляет — TArray<UMovieSceneAnimTransitionSectionBase*> TransitionsOnRow;
952 Перебор — for (UMovieSceneSection* Sec : Layer->GetSections())
954   Если (Sec)
956     Если (UMovieSceneAnimTransitionSectionBase* Transition = Cast<UMovieSceneAnimTransitionSectionBase>(Sec))
958       Вызывает TransitionsOnRow.Add(Transition)
960     Иначе
962       Вызывает SectionsOnRow.Add(Sec)
973 Перебор — for (UMovieSceneAnimTransitionSectionBase* Transition : TransitionsOnRow)
975   Если (!Transition->UpdateBoundsFromSourceSections())
977     Вызывает RemoveSection(*Transition)
982 Перебор — for (UMovieSceneSection* Sec : SectionsOnRow)
984   Вызывает AutoCreateTransitionsForSection(Sec)
987 Возвращает GetAllSections().Num() != InitialSectionCount
```

<a id="sym-274069"></a>

## UMovieSceneAnimationMixerTrack::UpdateTransitionsForRows

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 990 · function

```
bool UMovieSceneAnimationMixerTrack::UpdateTransitionsForRows(const TSet<int32> & RowIndices)
```

AST · строки 990–998

```
992 Объявляет — bool bAnyChanges = false;
993 Перебор — for (int32 RowIndex : RowIndices)
995   Обновляет bAnyChanges операцией |= с UpdateTransitionsForRow(RowIndex)
997 Возвращает bAnyChanges
```

<a id="sym-274070"></a>

## UMovieSceneAnimationMixerTrack::HandleTransitionSectionMoved

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1001 · function

```
EMovieSceneSectionMovedResult UMovieSceneAnimationMixerTrack::HandleTransitionSectionMoved(UMovieSceneAnimTransitionSectionBase & TransitionSection)
```

AST · строки 1001–1116

```
1003 Если (!TransitionSection.FromSection || !TransitionSection.ToSection)
1005   Возвращает EMovieSceneSectionMovedResult::None
1009 Если (TransitionSection.FromSection->IsLocked() || TransitionSection.ToSection->IsLocked())
1011   Вызывает TransitionSection.UpdateBoundsFromSourceSections()
1012   Возвращает EMovieSceneSectionMovedResult::None
1017 Объявляет — int32 CorrectRowIndex = TransitionSection.FromSection->GetRowIndex();
1018 Если (TransitionSection.GetRowIndex() != CorrectRowIndex)
1020   Вызывает TransitionSection.SetRowIndex(CorrectRowIndex)
1025 Объявляет — TRange<FFrameNumber> CurrentOverlap = TRange<FFrameNumber>::Intersection( TransitionSection.FromSection->GetRange(), TransitionSection.ToSection->GetRange() );
1029 Объявляет — TRange<FFrameNumber> NewTransitionRange = TransitionSection.GetRange();
1031 Если (CurrentOverlap == NewTransitionRange && !CurrentOverlap.IsEmpty())
1034   Возвращает EMovieSceneSectionMovedResult::None
1039 Если (NewTransitionRange.IsEmpty() || !NewTransitionRange.HasLowerBound() || !NewTransitionRange.HasUpperBound())
1041   Возвращает EMovieSceneSectionMovedResult::None
1044 Объявляет — FFrameNumber TransitionStart = NewTransitionRange.GetLowerBoundValue();
1045 Объявляет — FFrameNumber TransitionEnd = NewTransitionRange.GetUpperBoundValue();
1046 Объявляет — FFrameNumber TransitionSize = TransitionEnd - TransitionStart;
1049 Объявляет — FFrameNumber FromStart = TransitionSection.FromSection->HasStartFrame() ? TransitionSection.FromSection->GetInclusiveStartFrame() : TNumericLimits<int32>::Min();
1052 Объявляет — FFrameNumber ToEnd = TransitionSection.ToSection->HasEndFrame() ? TransitionSection.ToSection->GetExclusiveEndFrame() : TNumericLimits<int32>::Max();
1057 Объявляет — FFrameNumber FinalStart = TransitionStart;
1058 Объявляет — FFrameNumber FinalEnd = TransitionEnd;
1060 Если (TransitionStart < FromStart)
1063   Записывает в FinalStart значение FromStart
1064   Записывает в FinalEnd значение FromStart + TransitionSize
1067 Если (FinalEnd > ToEnd)
1070   Записывает в FinalEnd значение ToEnd
1071   Записывает в FinalStart значение ToEnd - TransitionSize
1075 Если (FinalStart < FromStart || FinalEnd > ToEnd || FinalStart >= FinalEnd)
1077   Вызывает TransitionSection.UpdateBoundsFromSourceSections()
1078   Возвращает EMovieSceneSectionMovedResult::None
1082 Вызывает TransitionSection.FromSection->Modify()
1083 Вызывает TransitionSection.FromSection->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive(FinalEnd))
1086 Вызывает TransitionSection.ToSection->Modify()
1087 Вызывает TransitionSection.ToSection->SetStartFrame(TRangeBound<FFrameNumber>::Inclusive(FinalStart))
1090 Вызывает TransitionSection.Modify()
1091 Вызывает TransitionSection.SetRange(TRange<FFrameNumber>( TRangeBound<FFrameNumber>::Inclusive(FinalStart), TRangeBound<FFrameNumber>::Exclusive(FinalEnd) ))
1100 Объявляет — FFrameNumber KeyCorrection = FinalStart - TransitionStart;
1101 Если (KeyCorrection != 0)
1103   Перебор — for (const FMovieSceneChannelEntry& Entry : TransitionSection.GetChannelProxy().GetAllEntries())
1105     Перебор — for (FMovieSceneChannel* Channel : Entry.GetChannels())
1107       Если (Channel)
1109         Вызывает Channel->Offset(KeyCorrection)
1115 Возвращает EMovieSceneSectionMovedResult::None
```

<a id="sym-274071"></a>

## UMovieSceneAnimationMixerTrack::OnSectionMoved

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1118 · function

```
EMovieSceneSectionMovedResult UMovieSceneAnimationMixerTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

AST · строки 1118–1220

```
1121 Если (UMovieSceneAnimTransitionSectionBase* TransitionSection = Cast<UMovieSceneAnimTransitionSectionBase>(&Section))
1123   Возвращает HandleTransitionSectionMoved(*TransitionSection)
1126 Объявляет — const bool bSectionsChanged = UpdateTransitionsForRow(Section.GetRowIndex());
1133 Перебор — for (UMovieSceneSection* OtherSection : GetAllSections())
1135   Если (!OtherSection || OtherSection == &Section || OtherSection->IsA<UMovieSceneAnimTransitionSectionBase>())
1137     Переходит к следующей итерации — continue;
1140   Объявляет — UMovieSceneRootMotionSettingsDecoration* OtherDecoration = OtherSection->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
1141   Если (!OtherDecoration || !OtherDecoration->HasBoneMatch())
1143     Переходит к следующей итерации — continue;
1146   Объявляет — FMovieSceneBoneMatchData MatchData = OtherDecoration->GetBoneMatchData();
1147   Если (MatchData.ReferenceSection.Get() != &Section)
1149     Переходит к следующей итерации — continue;
1153   Объявляет — FFrameNumber NewTime;
1154   Выбор ветви — switch (MatchData.MatchTimeMode)
1156     Ветка EBoneMatchTimeMode::AtStartOfReferenceSection
1157       Записывает в NewTime значение Section.HasStartFrame() ? Section.GetInclusiveStartFrame() : FFrameNumber(0)
1158       Выходит из ближайшего цикла или switch — break;
1160     Ветка EBoneMatchTimeMode::AtEndOfReferenceSection
1161       Записывает в NewTime значение Section.HasEndFrame() ? (Section.GetExclusiveEndFrame() - 1) : FFrameNumber(0)
1162       Выходит из ближайшего цикла или switch — break;
1164     Ветка EBoneMatchTimeMode::InBetween
1166       Объявляет — FFrameNumber TargetStart = OtherSection->HasStartFrame() ? OtherSection->GetInclusiveStartFrame() : FFrameNumber(0);
1168       Объявляет — FFrameNumber RefEnd = Section.HasEndFrame() ? Section.GetExclusiveEndFrame() : TargetStart;
1170       Записывает в NewTime значение FFrameNumber((TargetStart.Value + RefEnd.Value) / 2)
1171       Выходит из ближайшего цикла или switch — break;
1174     Ветка default
1175       Переходит к следующей итерации — continue;
1178   Объявляет — const bool bWasValid = MatchData.bIsValid;
1180   Вызывает OtherDecoration->Modify()
1181   Вызывает OtherDecoration->BoneMatchChannel.NotifyReferenceChanged(NewTime)
1185   Объявляет — FMovieSceneBoneMatchData UpdatedData = OtherDecoration->GetBoneMatchData();
1186   Если (UpdatedData.bIsValid != bWasValid)
1188     Вызывает OtherDecoration->InvalidateDecorationChannelProxy()
1192 Вызывает InvalidateAccumulatedOffsetCache()
1194 Если (UMovieSceneRootMotionSettingsDecoration* Decoration = Section.FindDecoration<UMovieSceneRootMotionSettingsDecoration>())
1196   Если (Decoration->HasBoneMatch())
1198     Объявляет — TOptional<FFrameNumber> NewStart;
1199     Объявляет — TOptional<FFrameNumber> NewEnd;
1200     Если (Section.HasStartFrame())
1202       Записывает в NewStart значение Section.GetInclusiveStartFrame()
1204     Если (Section.HasEndFrame())
1206       Записывает в NewEnd значение Section.GetExclusiveEndFrame() - 1
1209     Вызывает Decoration->Modify()
1210     Вызывает Decoration->BoneMatchChannel.ApplyOwningSectionRange(NewStart, NewEnd)
1212     Если (Params.MoveType == EPropertyChangeType::ValueSet)
1214       Вызывает Decoration->InvalidateDecorationChannelProxy()
1219 Возвращает bSectionsChanged ? EMovieSceneSectionMovedResult::SectionsChanged : EMovieSceneSectionMovedResult::None
```

<a id="sym-274072"></a>

## UMovieSceneAnimationMixerTrack::SupportsEasing

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1223 · function

```
EMovieSceneTrackEasingSupportFlags UMovieSceneAnimationMixerTrack::SupportsEasing(FMovieSceneSupportsEasingParams & Params) const
```

AST · строки 1223–1233

```
1225 Если (Params.ForSection && Params.ForSection->IsA(UMovieSceneAnimMixerMaskSection::StaticClass()))
1227   Возвращает EMovieSceneTrackEasingSupportFlags::All
1232 Возвращает EMovieSceneTrackEasingSupportFlags::None
```

<a id="sym-274073"></a>

## UMovieSceneAnimationMixerTrack::UpdateEasing

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1235 · function

```
void UMovieSceneAnimationMixerTrack::UpdateEasing()
```

AST · строки 1235–1363

```
1240 Перебор — for (TObjectPtr<UMovieSceneAnimationMixerLayer> Layer : Layers)
1242   Если (!Layer)
1244     Переходит к следующей итерации — continue;
1246   Перебор — for (UObject* Decoration : Layer.Get()->GetActiveDecorations())
1248     Если (IMovieSceneSectionProviderDecoration* SectionProvider = Cast<IMovieSceneSectionProviderDecoration>(Decoration))
1250       Объявляет — TArrayView<TObjectPtr<UMovieSceneSection>> Sections = SectionProvider->GetSections();
1251       Объявляет — int32 MaxRowIndex = 0;
1252       Объявляет — TArray<UMovieSceneSection*> RowSections;
1253       Перебор — for (TObjectPtr<UMovieSceneSection> Section : Sections)
1255         Записывает в MaxRowIndex значение FMath::Max(MaxRowIndex, Section->GetRowIndex())
1257       Цикл — for (int32 RowIndex = 0; RowIndex <= MaxRowIndex; ++RowIndex)
1259         Вызывает RowSections.Reset()
1260         Перебор — for (TObjectPtr<UMovieSceneSection> Section : Sections)
1262           Если (Section && Section->GetRowIndex() == RowIndex)
1264             Вызывает RowSections.Add(Section)
1267         Цикл — for (int32 SectionIndex = 0; SectionIndex < RowSections.Num(); ++SectionIndex)
1269           Объявляет — UMovieSceneSection* CurrentSection = RowSections[SectionIndex];
1271           Объявляет — FMovieSceneSupportsEasingParams SupportsEasingParams(CurrentSection);
1272           Объявляет — EMovieSceneTrackEasingSupportFlags EasingFlags = SupportsEasing(SupportsEasingParams);
1275           Если (!EnumHasAllFlags(EasingFlags, EMovieSceneTrackEasingSupportFlags::ManualEaseIn))
1277             Записывает в CurrentSection->Easing.bManualEaseIn значение false
1279           Если (!EnumHasAllFlags(EasingFlags, EMovieSceneTrackEasingSupportFlags::ManualEaseOut))
1281             Записывает в CurrentSection->Easing.bManualEaseOut значение false
1284           Если (!EnumHasAllFlags(EasingFlags, EMovieSceneTrackEasingSupportFlags::AutomaticEasing))
1286             Если (CurrentSection->Easing.AutoEaseInDuration != 0 || CurrentSection->Easing.AutoEaseOutDuration != 0)
1288               Вызывает CurrentSection->Modify()
1290               Записывает в CurrentSection->Easing.AutoEaseInDuration значение 0
1291               Записывает в CurrentSection->Easing.AutoEaseOutDuration значение 0
1293             Переходит к следующей итерации — continue;
1297           Объявляет — UMovieSceneTrack* OuterTrack = CurrentSection->GetTypedOuter<UMovieSceneTrack>();
1298           Объявляет — int32 MaxEaseIn = 0;
1299           Объявляет — int32 MaxEaseOut = 0;
1300           Объявляет — bool bIsEntirelyUnderlapped = false;
1302           Объявляет — TRange<FFrameNumber> CurrentSectionRange = CurrentSection->GetRange();
1303           Цикл — for (int32 OtherIndex = 0; OtherIndex < RowSections.Num(); ++OtherIndex)
1305             Если (OtherIndex == SectionIndex)
1307               Переходит к следующей итерации — continue;
1310             Объявляет — UMovieSceneSection* Other = RowSections[OtherIndex];
1311             Объявляет — TRange<FFrameNumber> OtherSectionRange = Other->GetRange();
1313             Если (!OtherSectionRange.HasLowerBound() && !OtherSectionRange.HasUpperBound())
1317               Объявляет — UMovieScene* OuterScene = OuterTrack->GetTypedOuter<UMovieScene>();
1318               Записывает в OtherSectionRange значение OuterScene->GetPlaybackRange()
1321             Записывает в bIsEntirelyUnderlapped значение bIsEntirelyUnderlapped || OtherSectionRange.Contains(CurrentSectionRange)
1324             Объявляет — const bool bSectionRangeContainsOtherUpperBound = !OtherSectionRange.GetUpperBound().IsOpen() && !CurrentSectionRange.GetLowerBound().IsOpen() && CurrentSectionRange.Contains(OtherSectionRange.GetUpperBoundValue());
1325             Объявляет — const bool bSectionRangeContainsOtherLowerBound = !OtherSectionRange.GetLowerBound().IsOpen() && !CurrentSectionRange.GetUpperBound().IsOpen() && CurrentSectionRange.Contains(OtherSectionRange.GetLowerBoundValue());
1326             Если (bSectionRangeContainsOtherUpperBound && !bSectionRangeContainsOtherLowerBound)
1328               Объявляет — const int32 Difference = UE::MovieScene::DiscreteSize(TRange<FFrameNumber>(CurrentSectionRange.GetLowerBound(), OtherSectionRange.GetUpperBound()));
1329               Записывает в MaxEaseIn значение FMath::Max(MaxEaseIn, Difference)
1332             Если (bSectionRangeContainsOtherLowerBound &&!bSectionRangeContainsOtherUpperBound)
1334               Объявляет — const int32 Difference = UE::MovieScene::DiscreteSize(TRange<FFrameNumber>(OtherSectionRange.GetLowerBound(), CurrentSectionRange.GetUpperBound()));
1335               Записывает в MaxEaseOut значение FMath::Max(MaxEaseOut, Difference)
1339           Объявляет — const bool bIsFinite = CurrentSectionRange.HasLowerBound() && CurrentSectionRange.HasUpperBound();
1340           Объявляет — const int32 MaxSize = bIsFinite ? UE::MovieScene::DiscreteSize(CurrentSectionRange) : TNumericLimits<int32>::Max();
1342           Если (MaxEaseOut == 0 && MaxEaseIn == 0 && bIsEntirelyUnderlapped)
1344             Записывает в MaxEaseOut значение MaxEaseIn = MaxSize / 4
1348           Записывает в MaxEaseIn значение FMath::Clamp(MaxEaseIn, 0, MaxSize)
1349           Записывает в MaxEaseOut значение FMath::Clamp(MaxEaseOut, 0, MaxSize)
1351           Если (CurrentSection->Easing.AutoEaseInDuration != MaxEaseIn || CurrentSection->Easing.AutoEaseOutDuration != MaxEaseOut)
1353             Вызывает CurrentSection->Modify()
1355             Записывает в CurrentSection->Easing.AutoEaseInDuration значение MaxEaseIn
1356             Записывает в CurrentSection->Easing.AutoEaseOutDuration значение MaxEaseOut
```

<a id="sym-274074"></a>

## UMovieSceneAnimationMixerTrack::GetTrackRowDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1367 · function

```
FText UMovieSceneAnimationMixerTrack::GetTrackRowDisplayName(int32 RowIndex) const
```

AST · строки 1367–1370

```
1369 Возвращает FText::Format(LOCTEXT("AnimMixer", "Mix Layer {0}"), RowIndex)
```

<a id="sym-274075"></a>

## UMovieSceneAnimationMixerTrack::GetDefaultDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1372 · function

```
FText UMovieSceneAnimationMixerTrack::GetDefaultDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AnimMixer", "DefaultTrackName", "Animation Mixer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1372–1375

```
1374 Возвращает NSLOCTEXT("AnimMixer", "DefaultTrackName", "Animation Mixer")
```

<a id="sym-274076"></a>

## UMovieSceneAnimationMixerTrack::CanRename

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1377 · function

```
bool UMovieSceneAnimationMixerTrack::CanRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1377–1380

```
1379 Возвращает true
```

<a id="sym-274077"></a>

## UMovieSceneAnimationMixerTrack::AddChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1385 · function

```
UMovieSceneTrack * UMovieSceneAnimationMixerTrack::AddChildTrack(FGuid ObjectBinding,TSubclassOf<UMovieSceneTrack> TrackClass,int32 RowIndex)
```

AST · строки 1385–1419

```
1387 Если (UMovieSceneSequence* OuterSequence = GetTypedOuter<UMovieSceneSequence>())
1389   Если (UMovieScene* MovieScene = OuterSequence->GetMovieScene())
1391     Если (ObjectBinding.IsValid())
1393       Вызывает Modify()
1394       Объявляет — UMovieSceneTrack* NewTrack = NewObject<UMovieSceneTrack>(this, TrackClass, NAME_None, RF_Transactional);
1396       Записывает в NewTrack->ParentTrack значение this
1397       Если (MovieScene->AddGivenTrack(NewTrack, ObjectBinding))
1399         Вызывает ChildTracks.Add(NewTrack, RowIndex)
1402         Объявляет — UMovieSceneAnimationTrackDecoration* Decoration = NewObject<UMovieSceneAnimationTrackDecoration>(NewTrack, NAME_None, RF_Transactional);
1403         Записывает в Decoration->MixerTrack значение this
1404         Вызывает NewTrack->AddDecoration(Decoration)
1407         Объявляет — UMovieSceneAnimationMixerLayer* Layer = GetOrCreateLayer(RowIndex);
1408         Если (Layer)
1410           Вызывает Layer->SetChildTrack(NewTrack)
1413         Возвращает NewTrack
1418 Возвращает nullptr
```

<a id="sym-274078"></a>

## UMovieSceneAnimationMixerTrack::GetNextChildTrackRowIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1421 · function

```
int32 UMovieSceneAnimationMixerTrack::GetNextChildTrackRowIndex() const
```

AST · строки 1421–1429

```
1423 Объявляет — int32 MaxRowIndex = -1;
1424 Перебор — for (const auto& Pair : ChildTracks)
1426   Записывает в MaxRowIndex значение FMath::Max(MaxRowIndex, Pair.Value)
1428 Возвращает MaxRowIndex + 1
```

<a id="sym-274079"></a>

## UMovieSceneAnimationMixerTrack::AddNewAnimationOnRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1431 · function

```
UMovieSceneSection * UMovieSceneAnimationMixerTrack::AddNewAnimationOnRow(FFrameNumber KeyTime,UAnimSequenceBase * AnimSequence,int32 RowIndex)
```

AST · строки 1431–1460

```
1434 Если (RowIndex == INDEX_NONE)
1436   Возвращает Super::AddNewAnimationOnRow(KeyTime, AnimSequence, RowIndex)
1441 Объявляет — UMovieSceneSkeletalAnimationSection* NewSection = Cast<UMovieSceneSkeletalAnimationSection>(CreateNewSection());
1442 Если (!NewSection)
1444   Возвращает nullptr
1448 Объявляет — FFrameTime AnimationLength = AnimSequence->GetPlayLength() * GetTypedOuter<UMovieScene>()->GetTickResolution();
1449 Объявляет — int32 IFrameNumber = AnimationLength.FrameNumber.Value + (int32)(AnimationLength.GetSubFrame() + 0.5f) + 1;
1452 Вызывает NewSection->SetRange(TRange<FFrameNumber>(KeyTime, KeyTime + IFrameNumber))
1453 Вызывает NewSection->SetRowIndex(RowIndex)
1454 Записывает в NewSection->Params.Animation значение AnimSequence
1457 Вызывает UMovieSceneTrack::AddSection(FSectionParameter{ *NewSection })
1459 Возвращает NewSection
```

<a id="sym-274080"></a>

## UMovieSceneAnimationMixerTrack::AddSectionWithAutoRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1462 · function

```
void UMovieSceneAnimationMixerTrack::AddSectionWithAutoRow(UMovieSceneSection * Section)
```

AST · строки 1462–1481

```
1464 Если (!Section)
1466   Завершает вызов без значения
1470 Вызывает Section->Rename(nullptr, this)
1473 Объявляет — int32 NextRowIndex = ComputeNextAvailableRowIndex();
1476 Вызывает Section->SetRowIndex(NextRowIndex)
1480 Вызывает UMovieSceneTrack::AddSection(FSectionParameter{*Section})
```

<a id="sym-274081"></a>

## UMovieSceneAnimationMixerTrack::ComputeNextAvailableRowIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1483 · function

```
int32 UMovieSceneAnimationMixerTrack::ComputeNextAvailableRowIndex() const
```

Возвращает результат Layers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1483–1486

```
1485 Возвращает Layers.Num()
```

<a id="sym-274082"></a>

## UMovieSceneAnimationMixerTrack::GetAllChildTracks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1488 · function

```
void UMovieSceneAnimationMixerTrack::GetAllChildTracks(TArray<TObjectPtr<UMovieSceneTrack>> & OutChildTracks) const
```

Передаёт управление ChildTracks.GenerateKeyArray с аргументами OutChildTracks. Сам вызов записан как отдельная инструкция.

AST · строки 1488–1491

```
1490 Вызывает ChildTracks.GenerateKeyArray(OutChildTracks)
```

<a id="sym-274083"></a>

## UMovieSceneAnimationMixerTrack::RemoveChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1493 · function

```
void UMovieSceneAnimationMixerTrack::RemoveChildTrack(UMovieSceneTrack * Track)
```

AST · строки 1493–1522

```
1495 Если (!Track)
1497   Завершает вызов без значения
1500 Вызывает Modify()
1504 Объявляет — UMovieSceneAnimationMixerLayer* Layer = GetLayerForChildTrack(Track);
1505 Если (Layer)
1507   Вызывает Layer->SetChildTrack(nullptr)
1510 Вызывает ChildTracks.Remove(Track)
1513 Вызывает Track->RemoveDecoration(UMovieSceneAnimationTrackDecoration::StaticClass())
1515 Если (UMovieSceneSequence* OuterSequence = GetTypedOuter<UMovieSceneSequence>())
1517   Если (UMovieScene* MovieScene = OuterSequence->GetMovieScene())
1519     Вызывает MovieScene->RemoveTrack(*Track)
```

<a id="sym-274084"></a>

## UMovieSceneAnimationMixerTrack::OnRemovedFromMovieSceneImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1524 · function

```
void UMovieSceneAnimationMixerTrack::OnRemovedFromMovieSceneImpl()
```

AST · строки 1524–1541

```
1532 Объявляет — TArray<TObjectPtr<UMovieSceneTrack>> TracksToRemove;
1533 Вызывает ChildTracks.GenerateKeyArray(TracksToRemove)
1534 Перебор — for (const TObjectPtr<UMovieSceneTrack>& ChildTrack : TracksToRemove)
1536   Если (ChildTrack)
1538     Вызывает RemoveChildTrack(ChildTrack)
```

<a id="sym-274085"></a>

## UMovieSceneAnimationMixerTrack::GetChildTrackAtRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1543 · function

```
UMovieSceneTrack * UMovieSceneAnimationMixerTrack::GetChildTrackAtRow(int32 RowIndex) const
```

AST · строки 1543–1553

```
1545 Перебор — for (const auto& Pair : ChildTracks)
1547   Если (Pair.Value == RowIndex)
1549     Возвращает Pair.Key
1552 Возвращает nullptr
```

<a id="sym-274086"></a>

## UMovieSceneAnimationMixerTrack::IsChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1555 · function

```
bool UMovieSceneAnimationMixerTrack::IsChildTrack(UMovieSceneTrack * Track) const
```

Возвращает результат ChildTracks.Contains с аргументами Track. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1555–1558

```
1557 Возвращает ChildTracks.Contains(Track)
```

<a id="sym-274087"></a>

## UMovieSceneAnimationMixerTrack::GetChildTrackRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1560 · function

```
int32 UMovieSceneAnimationMixerTrack::GetChildTrackRow(UMovieSceneTrack * Track) const
```

AST · строки 1560–1565

```
1562 Объявляет — const int32* RowPtr = ChildTracks.Find(Track);
1564 Возвращает RowPtr ? *RowPtr : INDEX_NONE
```

<a id="sym-274088"></a>

## UMovieSceneAnimationMixerTrack::SetChildTrackRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1567 · function

```
void UMovieSceneAnimationMixerTrack::SetChildTrackRow(UMovieSceneTrack * Track,int32 NewRowIndex)
```

AST · строки 1567–1583

```
1569 Если (!Track || !IsChildTrack(Track))
1571   Завершает вызов без значения
1574 Объявляет — int32 OldRowIndex = GetChildTrackRow(Track);
1575 Если (OldRowIndex == NewRowIndex)
1577   Завершает вызов без значения
1580 Вызывает Modify()
1582 Записывает в ChildTracks[Track] значение NewRowIndex
```

<a id="sym-274089"></a>

## UMovieSceneAnimationMixerTrack::GetOrCreateLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1585 · function

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimationMixerTrack::GetOrCreateLayer(int32 RowIndex)
```

AST · строки 1585–1613

```
1588 Перебор — for (UMovieSceneAnimationMixerLayer* Layer : Layers)
1590   Если (Layer)
1592     Объявляет — int32 LayerIndex = Layers.IndexOfByKey(Layer);
1593     Если (LayerIndex == RowIndex)
1595       Возвращает Layer
1601 Вызывает Modify()
1602 Объявляет — UMovieSceneAnimationMixerLayer* NewLayer = NewObject<UMovieSceneAnimationMixerLayer>(this, NAME_None, RF_Transactional);
1605 Если (RowIndex >= Layers.Num())
1608   Вызывает Layers.SetNum(RowIndex + 1)
1611 Записывает в Layers[RowIndex] значение NewLayer
1612 Возвращает NewLayer
```

<a id="sym-274090"></a>

## UMovieSceneAnimationMixerTrack::GetLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1615 · function

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimationMixerTrack::GetLayer(int32 RowIndex) const
```

AST · строки 1615–1622

```
1617 Если (Layers.IsValidIndex(RowIndex))
1619   Возвращает Layers[RowIndex]
1621 Возвращает nullptr
```

<a id="sym-274091"></a>

## UMovieSceneAnimationMixerTrack::GetLayerForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1624 · function

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimationMixerTrack::GetLayerForSection(UMovieSceneSection * Section) const
```

AST · строки 1624–1633

```
1626 Если (!Section)
1628   Возвращает nullptr
1631 Объявляет — int32 RowIndex = Section->GetRowIndex();
1632 Возвращает GetLayer(RowIndex)
```

<a id="sym-274092"></a>

## UMovieSceneAnimationMixerTrack::GetLayerForChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1635 · function

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimationMixerTrack::GetLayerForChildTrack(UMovieSceneTrack * Track) const
```

AST · строки 1635–1648

```
1637 Если (!Track)
1639   Возвращает nullptr
1642 Объявляет — const int32* RowIndex = ChildTracks.Find(Track);
1643 Если (RowIndex)
1645   Возвращает GetLayer(*RowIndex)
1647 Возвращает nullptr
```

<a id="sym-274093"></a>

## UMovieSceneAnimationMixerTrack::InsertLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1650 · function

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimationMixerTrack::InsertLayer(int32 InsertIndex)
```

AST · строки 1650–1708

```
1653 Записывает в InsertIndex значение FMath::Clamp(InsertIndex, 0, Layers.Num())
1656 Объявляет — UMovieSceneAnimationMixerLayer* NewLayer = NewObject<UMovieSceneAnimationMixerLayer>(this, NAME_None, RF_Transactional);
1659 Вызывает Layers.Insert(NewLayer, InsertIndex)
1662 Цикл — for (int32 LayerIndex = InsertIndex; LayerIndex < Layers.Num(); ++LayerIndex)
1664   Объявляет — UMovieSceneAnimationMixerLayer* Layer = Layers[LayerIndex];
1665   Если (!Layer)
1667     Переходит к следующей итерации — continue;
1671   Перебор — for (UMovieSceneSection* Section : Layer->GetSections())
1673     Если (Section)
1675       Вызывает Section->Modify()
1676       Вызывает Section->SetRowIndex(LayerIndex)
1682   Перебор — for (UObject* Decoration : Layer->GetDecorations())
1684     Если (IMovieSceneSectionProviderDecoration* SectionProvider = Cast<IMovieSceneSectionProviderDecoration>(Decoration))
1686       Перебор — for (UMovieSceneSection* DecSection : SectionProvider->GetSections())
1688         Если (DecSection)
1690           Вызывает DecSection->Modify()
1691           Вызывает DecSection->SetRowIndex(LayerIndex)
1698   Если (UMovieSceneTrack* ChildTrack = Layer->GetChildTrack())
1700     Если (int32* TrackRowIndex = ChildTracks.Find(ChildTrack))
1702       Записывает в *TrackRowIndex значение LayerIndex
1707 Возвращает NewLayer
```

<a id="sym-274094"></a>

## UMovieSceneAnimationMixerTrack::InvalidateAccumulatedOffsetCache

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1710 · function

```
void UMovieSceneAnimationMixerTrack::InvalidateAccumulatedOffsetCache()
```

AST · строки 1710–1721

```
1712 Вызывает SetRootMotionsDirty()
1714 Если (UMovieSceneRootMotionTargetDecoration* Decoration = FindDecoration<UMovieSceneRootMotionTargetDecoration>())
1716   Если (UMovieSceneRootMotionSection* RootMotionSection = Decoration->GetRootMotionSection())
1718     Вызывает RootMotionSection->InvalidateAccumulatedOffsetCache()
```

<a id="sym-274095"></a>

## UMovieSceneAnimationMixerTrack::HasDirtyAccumulatedOffsetCache

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1723 · function

```
bool UMovieSceneAnimationMixerTrack::HasDirtyAccumulatedOffsetCache() const
```

AST · строки 1723–1733

```
1725 Если (UMovieSceneRootMotionTargetDecoration* Decoration = FindDecoration<UMovieSceneRootMotionTargetDecoration>())
1727   Если (const UMovieSceneRootMotionSection* RootMotionSection = Decoration->GetRootMotionSection())
1729     Возвращает RootMotionSection->bAccumulatedOffsetCacheDirty
1732 Возвращает false
```

<a id="sym-274096"></a>

## UMovieSceneAnimationMixerTrack::RebuildDirtyAccumulatedOffsetCache

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationMixerTrack.cpp, строка 1735 · function

```
void UMovieSceneAnimationMixerTrack::RebuildDirtyAccumulatedOffsetCache(UMovieSceneEntitySystemLinker * Linker,UE::MovieScene::FInstanceHandle InstanceHandle)
```

AST · строки 1735–1824

```
1739 Если (UMovieSceneRootMotionTargetDecoration* Decoration = FindDecoration<UMovieSceneRootMotionTargetDecoration>())
1741   Если (UMovieSceneRootMotionSection* RootMotionSection = Decoration->GetRootMotionSection())
1743     Если (!RootMotionSection->bAccumulatedOffsetCacheDirty)
1745       Завершает вызов без значения
1748     Записывает в RootMotionSection->bAccumulatedOffsetCacheDirty значение false
1752     Перебор — for (UMovieSceneSection* Section : GetAllSections())
1754       Если (!Section)
1756         Переходит к следующей итерации — continue;
1759       Объявляет — auto* Settings = Section->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
1760       Если (!Settings || !Section->HasStartFrame())
1762         Переходит к следующей итерации — continue;
1767       Записывает в Settings->InitialRootTransform значение FTransform::Identity
1768       Записывает в Settings->LoopStartRootTransform значение FTransform::Identity
1769       Записывает в Settings->bInitialRootTransformValid значение false
1771       Объявляет — const EMovieSceneRootMotionTransformMode Mode = Settings->GetRootTransformMode();
1772       Если (Mode == EMovieSceneRootMotionTransformMode::Override)
1774         Переходит к следующей итерации — continue;
1776       Объявляет — const bool bIsAccumulatedOffset = Mode == EMovieSceneRootMotionTransformMode::AccumulatedOffset;
1777       Объявляет — const bool bWantsLoopAccumulation = Settings->GetLoopMode() == EMovieSceneAnimLoopMode::Accumulated;
1779       Если (!bIsAccumulatedOffset && !bWantsLoopAccumulation)
1781         Переходит к следующей итерации — continue;
1784       Объявляет — FFrameTime SectionStart(Section->GetInclusiveStartFrame());
1786       Объявляет — using namespace UE::MovieScene::AnimMixerBakeEvaluation;
1787       Объявляет — FBakeFilter Filter;
1788       Вызывает Filter.IncludeOnlySections.Add(FObjectKey(Section))
1789       Записывает в Filter.bSkipRootMotionConversion значение true
1791       Объявляет — FBakeResult Result = EvaluateAtTime( Linker, InstanceHandle, this, SectionStart, Filter);
1794       Записывает в Settings->InitialRootTransform значение Result.RootMotionTransform
1801       Объявляет — const FFrameRate TickResolution = GetTypedOuter<UMovieScene>()->GetTickResolution();
1802       Объявляет — TOptional<FFrameTime> FirstLoopBoundary = Settings->GetFirstLoopBoundary(TickResolution);
1803       Если (FirstLoopBoundary.IsSet())
1805         Объявляет — FBakeResult LoopResult = EvaluateAtTime( Linker, InstanceHandle, this, FirstLoopBoundary.GetValue(), Filter);
1807         Записывает в Settings->LoopStartRootTransform значение LoopResult.RootMotionTransform
1809       Иначе
1811         Записывает в Settings->LoopStartRootTransform значение Result.RootMotionTransform
1815       Записывает в Settings->bInitialRootTransformValid значение true
1818     Вызывает RootMotionSection->RebuildAccumulatedOffsetCache(Linker, InstanceHandle, this)
1821     Записывает в RootMotionSection->CacheBuiltEvalDisabledSig значение ComputeEvalDisabledSig(this)
```

<a id="sym-274097"></a>

## UMovieSceneAnimationTrackDecoration::ExtendEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimationTrackDecoration.cpp, строка 12 · function

```
void UMovieSceneAnimationTrackDecoration::ExtendEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 12–42

```
14 Объявляет — using namespace UE::MovieScene;
15 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
17 Объявляет — UMovieSceneTrack* ChildTrack = GetTypedOuter<UMovieSceneTrack>();
19 Объявляет — UMovieSceneAnimationMixerLayer* MixerLayer = MixerTrack ? MixerTrack->GetLayerForChildTrack(ChildTrack) : nullptr;
21 Объявляет — TInstancedStruct<FMovieSceneMixedAnimationTarget> Target;
22 Если (MixerTrack != nullptr && MixerTrack->MixedAnimationTarget.IsValid())
24   Записывает в Target значение MixerTrack->MixedAnimationTarget
26 Иначе
28   Записывает в Target значение TInstancedStruct<FMovieSceneMixedAnimationTarget>::Make()
31 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddTag(FMovieSceneTracksComponentTypes::Get()->Tags.AnimMixerPoseProducer) // Exempt mixer pose producers from hierarchical-bias override - they are routed/blended by the // mixer (by target), not overridden by sequence depth. .AddTag(FBuiltInComponentTypes::Get()->Tags.IgnoreHierarchicalBias) .Add(AnimMixerComponents->Target, Target) .Add(AnimMixerComponents->Priority, MixerLayer ? MixerLayer->GetLayerIndex() : 0) .Add(AnimMixerComponents->MixerLayer, MixerLayer) .AddMutualComponents() )
```

<a id="sym-274098"></a>

## FMovieSceneBoneMatchChannel::GetKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 7 · function

```
void FMovieSceneBoneMatchChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 7–10

```
9 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-274099"></a>

## FMovieSceneBoneMatchChannel::GetKeyTimes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 12 · function

```
void FMovieSceneBoneMatchChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 12–15

```
14 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-274100"></a>

## FMovieSceneBoneMatchChannel::SetKeyTimes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 17 · function

```
void FMovieSceneBoneMatchChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 17–33

```
21 Цикл — for (int32 i = 0; i < InHandles.Num(); ++i)
23   Объявляет — const int32 KeyIndex = GetData().GetIndex(InHandles[i]);
24   Если (KeyIndex != INDEX_NONE)
26     Записывает в Values[KeyIndex].MatchTimeMode значение EBoneMatchTimeMode::AtCurrentTime
27     Записывает в Values[KeyIndex].ReferenceSection значение nullptr
32 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-274101"></a>

## FMovieSceneBoneMatchChannel::DuplicateKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 35 · function

```
void FMovieSceneBoneMatchChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 35–38

```
37 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-274102"></a>

## FMovieSceneBoneMatchChannel::DeleteKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 40 · function

```
void FMovieSceneBoneMatchChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 40–43

```
42 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-274103"></a>

## FMovieSceneBoneMatchChannel::DeleteKeysFrom

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 45 · function

```
void FMovieSceneBoneMatchChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 45–48

```
47 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-274104"></a>

## FMovieSceneBoneMatchChannel::RemapTimes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 50 · function

```
void FMovieSceneBoneMatchChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 50–53

```
52 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-274105"></a>

## FMovieSceneBoneMatchChannel::ComputeEffectiveRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 55 · function

```
TRange<FFrameNumber> FMovieSceneBoneMatchChannel::ComputeEffectiveRange() const
```

AST · строки 55–58

```
57 Возвращает GetData().GetTotalRange()
```

<a id="sym-274106"></a>

## FMovieSceneBoneMatchChannel::GetNumKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 60 · function

```
int32 FMovieSceneBoneMatchChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Times.Num()
```

<a id="sym-274107"></a>

## FMovieSceneBoneMatchChannel::Reset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 65 · function

```
void FMovieSceneBoneMatchChannel::Reset()
```

AST · строки 65–68

```
67 Вызывает GetData().Reset()
```

<a id="sym-274108"></a>

## FMovieSceneBoneMatchChannel::ApplyOwningSectionRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 70 · function

```
void FMovieSceneBoneMatchChannel::ApplyOwningSectionRange(TOptional<FFrameNumber> NewStart,TOptional<FFrameNumber> NewEnd)
```

AST · строки 70–101

```
72 Объявляет — TArray<FKeyMoveEventItem> Items;
73 Цикл — for (int32 i = 0; i < Times.Num(); ++i)
75   Объявляет — const EBoneMatchTimeMode Mode = Values[i].MatchTimeMode;
77   Объявляет — TOptional<FFrameNumber> Target;
78   Если (Mode == EBoneMatchTimeMode::AtStartOfSelectedSection && NewStart.IsSet())
80     Записывает в Target значение NewStart.GetValue()
82   Иначе
82     Если (Mode == EBoneMatchTimeMode::AtEndOfSelectedSection && NewEnd.IsSet())
84       Записывает в Target значение NewEnd.GetValue()
87   Если (!Target.IsSet() || Times[i] == Target.GetValue())
89     Переходит к следующей итерации — continue;
92   Объявляет — const FFrameNumber OldTime = Times[i];
93   Записывает в Times[i] значение Target.GetValue()
94   Вызывает Items.Add(FKeyMoveEventItem(i, OldTime, i, Times[i]))
97 Если (Items.Num() > 0)
99   Вызывает OnKeyMovedEvent().Broadcast(this, Items)
```

<a id="sym-274109"></a>

## FMovieSceneBoneMatchChannel::NotifyReferenceChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 103 · function

```
void FMovieSceneBoneMatchChannel::NotifyReferenceChanged(FFrameNumber NewResolvedTime)
```

AST · строки 103–128

```
108 Объявляет — TArray<FKeyMoveEventItem> Items;
109 Цикл — for (int32 i = 0; i < Times.Num(); ++i)
111   Объявляет — const EBoneMatchTimeMode Mode = Values[i].MatchTimeMode;
112   Если (Mode != EBoneMatchTimeMode::AtStartOfReferenceSection && Mode != EBoneMatchTimeMode::AtEndOfReferenceSection && Mode != EBoneMatchTimeMode::InBetween)
116     Переходит к следующей итерации — continue;
119   Объявляет — const FFrameNumber OldTime = Times[i];
120   Записывает в Times[i] значение NewResolvedTime
121   Вызывает Items.Add(FKeyMoveEventItem(i, OldTime, i, NewResolvedTime))
124 Если (Items.Num() > 0)
126   Вызывает OnKeyMovedEvent().Broadcast(this, Items)
```

<a id="sym-274110"></a>

## FMovieSceneBoneMatchChannel::Optimize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 130 · function

```
void FMovieSceneBoneMatchChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-274111"></a>

## FMovieSceneBoneMatchChannel::ClearDefault

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 134 · function

```
void FMovieSceneBoneMatchChannel::ClearDefault()
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-274112"></a>

## FMovieSceneBoneMatchChannel::GetHandle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 138 · function

```
FKeyHandle FMovieSceneBoneMatchChannel::GetHandle(int32 Index)
```

AST · строки 138–141

```
140 Возвращает GetData().GetHandle(Index)
```

<a id="sym-274113"></a>

## FMovieSceneBoneMatchChannel::GetIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneBoneMatchChannel.cpp, строка 143 · function

```
int32 FMovieSceneBoneMatchChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 143–146

```
145 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-274114"></a>

## UMovieSceneLayerWeightDecoration::UMovieSceneLayerWeightDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneLayerWeightDecoration.cpp, строка 11 · function

```
UMovieSceneLayerWeightDecoration::UMovieSceneLayerWeightDecoration(const FObjectInitializer & ObjInit)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjInit)
14 Вызывает WeightChannel.SetDefault(1.0f)
```

<a id="sym-274115"></a>

## UMovieSceneLayerWeightDecoration::PopulateChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneLayerWeightDecoration.cpp, строка 17 · function

```
EMovieSceneChannelProxyType UMovieSceneLayerWeightDecoration::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData)
```

AST · строки 17–27

```
19 Ветка препроцессора — #if WITH_EDITOR
20   Объявляет — FMovieSceneChannelMetaData MetaData(TEXT("WeightChannel"), LOCTEXT("Weight", "Weight"));
21   Записывает в MetaData.WeakOwningObject значение this
22   Вызывает OutProxyData.Add(WeightChannel, MetaData, TMovieSceneExternalValue<float>())
23   Ветка препроцессора — #else
24     Вызывает OutProxyData.Add(WeightChannel)
26 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-274116"></a>

## UMovieSceneLayerWeightDecoration::CreateNewSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneLayerWeightDecoration.cpp, строка 29 · function

```
UMovieSceneSection * UMovieSceneLayerWeightDecoration::CreateNewSection()
```

AST · строки 29–32

```
31 Возвращает NewObject<UMovieSceneAnimMixerLayerWeightSection>(this, UMovieSceneAnimMixerLayerWeightSection::StaticClass(), NAME_None, RF_Transactional)
```

<a id="sym-274117"></a>

## UMovieSceneLayerWeightDecoration::GetHostedSectionClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneLayerWeightDecoration.cpp, строка 34 · function

```
TSubclassOf<UMovieSceneSection> UMovieSceneLayerWeightDecoration::GetHostedSectionClass() const
```

Возвращает результат UMovieSceneAnimMixerLayerWeightSection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает UMovieSceneAnimMixerLayerWeightSection::StaticClass()
```

<a id="sym-274118"></a>

## UMovieSceneLayerWeightDecoration::AddSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneLayerWeightDecoration.cpp, строка 39 · function

```
void UMovieSceneLayerWeightDecoration::AddSection(UMovieSceneSection * InSection)
```

AST · строки 39–63

```
41 Объявляет — UMovieSceneAnimMixerLayerWeightSection* NewWeightSection = Cast<UMovieSceneAnimMixerLayerWeightSection>(InSection);
42 Если (!NewWeightSection || WeightSections.Num() > 0)
44   Завершает вызов без значения
47 Вызывает Modify()
49 Вызывает WeightSections.Add(NewWeightSection)
51 Вызывает MarkAsChanged()
52 Ветка препроцессора — #if WITH_EDITOR
53   Вызывает MarkStructureChanged()
56 Объявляет — UMovieSceneAnimationMixerLayer* Layer = GetTypedOuter<UMovieSceneAnimationMixerLayer>();
57 Вызывает NewWeightSection->SetAnimMixerLayer(Layer)
59 Если (Layer)
61   Вызывает NewWeightSection->SetRowIndex(Layer->GetLayerIndex())
```

<a id="sym-274119"></a>

## UMovieSceneLayerWeightDecoration::RemoveSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneLayerWeightDecoration.cpp, строка 65 · function

```
void UMovieSceneLayerWeightDecoration::RemoveSection(UMovieSceneSection & SectionToRemove)
```

AST · строки 65–73

```
67 Вызывает Modify()
68 Вызывает WeightSections.RemoveAll([&SectionToRemove](const UMovieSceneSection* InSection){ return InSection == &SectionToRemove; })
69 Вызывает MarkAsChanged()
70 Ветка препроцессора — #if WITH_EDITOR
71   Вызывает MarkStructureChanged()
```

<a id="sym-274120"></a>

## UMovieSceneLayerWeightDecoration::RemoveSection::__anonc0b93c970102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneLayerWeightDecoration.cpp, строка 68 · function

```
UMovieSceneLayerWeightDecoration::RemoveSection::__anonc0b93c970102(const UMovieSceneSection* InSection)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [&SectionToRemove]
68 Возвращает InSection == &SectionToRemove
```

<a id="sym-274121"></a>

## UMovieSceneLayerWeightDecoration::PostEditUndo

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneLayerWeightDecoration.cpp, строка 76 · function

```
void UMovieSceneLayerWeightDecoration::PostEditUndo()
```

AST · строки 76–90

```
78 Вызывает Super::PostEditUndo()
80 Объявляет — UMovieSceneAnimationMixerLayer* Layer = GetTypedOuter<UMovieSceneAnimationMixerLayer>();
81 Перебор — for (TObjectPtr<UMovieSceneSection> Section : WeightSections)
83   Если (UMovieSceneAnimMixerLayerWeightSection* WeightSection = Cast<UMovieSceneAnimMixerLayerWeightSection>(Section))
85     Вызывает WeightSection->SetAnimMixerLayer(Layer)
89 Вызывает MarkStructureChanged()
```

<a id="sym-274122"></a>

## UMovieSceneMirroringDecoration::ExtendEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneMirroringDecoration.cpp, строка 8 · function

```
void UMovieSceneMirroringDecoration::ExtendEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 8–21

```
10 Объявляет — using namespace UE::MovieScene;
12 Если (MirrorDataTable)
14   Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
15   Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(AnimMixerComponents->MirrorTable, MirrorDataTable) .AddMutualComponents() )
```

<a id="sym-274123"></a>

## __anon19c058790111::SectionUsesAccumulatedLoopMode

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 23 · function

```
bool __anon19c058790111::SectionUsesAccumulatedLoopMode(const UMovieSceneRootMotionSettingsDecoration * Settings)
```

AST · строки 23–34

```
25 Если (!Settings)
27   Возвращает false
29 Если (Settings->GetLoopMode() != EMovieSceneAnimLoopMode::Accumulated)
31   Возвращает false
33 Возвращает Settings->GetRootTransformMode() != EMovieSceneRootMotionTransformMode::Override
```

<a id="sym-274124"></a>

## __anon19c058790111::SectionUsesAccumulatedOffsetDeltaPath

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 39 · function

```
bool __anon19c058790111::SectionUsesAccumulatedOffsetDeltaPath(const UMovieSceneRootMotionSettingsDecoration * Settings)
```

AST · строки 39–55

```
41 Если (!Settings)
43   Возвращает false
45 Объявляет — const EMovieSceneRootMotionTransformMode Mode = Settings->GetRootTransformMode();
46 Если (Mode == EMovieSceneRootMotionTransformMode::Override)
48   Возвращает false
50 Если (Mode == EMovieSceneRootMotionTransformMode::AccumulatedOffset)
52   Возвращает true
54 Возвращает Settings->GetLoopMode() == EMovieSceneAnimLoopMode::Accumulated
```

<a id="sym-274125"></a>

## __anon19c058790111::GetRuntimeLoopIndexAt

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 62 · function

```
int32 __anon19c058790111::GetRuntimeLoopIndexAt(const FMovieSceneSequenceTransform & Transform,FFrameNumber Tick,float Duration)
```

AST · строки 62–78

```
67 Объявляет — FMovieSceneTransformBreadcrumbs Crumbs;
68 Объявляет — UE::MovieScene::FTransformTimeParams Params;
69 Вызывает Params.HarvestBreadcrumbs(Crumbs)
70 Вызывает Transform.TransformTime(FFrameTime(Tick), Params)
72 Если (Crumbs.Num() == 0)
74   Возвращает 0
76 Объявляет — const FFrameTime LoopInput = Crumbs[Crumbs.Num() - 1];
77 Возвращает FMath::FloorToInt(LoopInput.AsDecimal() / (double)Duration)
```

<a id="sym-274126"></a>

## UMovieSceneRootMotionSection::ResolveLoopTransitionTick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 81 · function

```
FFrameNumber UMovieSceneRootMotionSection::ResolveLoopTransitionTick(const FMovieSceneSequenceTransform & Transform,FFrameTime ApproximateBoundary,float Duration)
```

AST · строки 81–113

```
86 Объявляет — const FFrameNumber Floor = ApproximateBoundary.FloorToFrame();
89 Если (!(Duration > 0.0f))
91   Возвращает Floor + 1
98 Объявляет — constexpr int32 SearchBefore = 2;
99 Объявляет — constexpr int32 SearchAfter = 3;
101 Объявляет — int32 PrevIndex = GetRuntimeLoopIndexAt(Transform, Floor - (SearchBefore + 1), Duration);
102 Цикл — for (int32 Offset = -SearchBefore; Offset <= SearchAfter; ++Offset)
104   Объявляет — const FFrameNumber T = Floor + Offset;
105   Объявляет — const int32 Index = GetRuntimeLoopIndexAt(Transform, T, Duration);
106   Если (Index != PrevIndex)
108     Возвращает T
110   Записывает в PrevIndex значение Index
112 Возвращает Floor + 1
```

<a id="sym-274127"></a>

## UMovieSceneRootMotionSection::UMovieSceneRootMotionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 115 · function

```
UMovieSceneRootMotionSection::UMovieSceneRootMotionSection(const FObjectInitializer & ObjInit)
```

AST · строки 115–131

```
116 Инициализирует — : Super(ObjInit)
118 Вызывает RootDestinationChannel.SetEnum(StaticEnum<EMovieSceneRootMotionDestination>())
119 Вызывает RootDestinationChannel.SetDefault((uint8)EMovieSceneRootMotionDestination::RootBone)
121 Записывает в SectionRange.Value значение TRange<FFrameNumber>::All()
124 Вызывает OnSignatureChanged().AddWeakLambda(this, [this]() { if (UMovieSceneAnimationMixerTrack* MixerTrack = GetTypedOuter<UMovieSceneAnimationMixerTrack>()) { MixerTrack->InvalidateAccumulatedOffsetCache(); } })
```

<a id="sym-274128"></a>

## UMovieSceneRootMotionSection::UMovieSceneRootMotionSection::__anon19c058790202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 125 · function

```
UMovieSceneRootMotionSection::UMovieSceneRootMotionSection::__anon19c058790202()
```

Лямбда AST · строки 125–130

```
124 Захват лямбды — [this]
126 Если (UMovieSceneAnimationMixerTrack* MixerTrack = GetTypedOuter<UMovieSceneAnimationMixerTrack>())
128   Вызывает MixerTrack->InvalidateAccumulatedOffsetCache()
```

<a id="sym-274129"></a>

## UMovieSceneRootMotionSection::CacheChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 133 · function

```
EMovieSceneChannelProxyType UMovieSceneRootMotionSection::CacheChannelProxy()
```

AST · строки 133–153

```
135 Объявляет — FMovieSceneChannelProxyData Channels;
137 Ветка препроцессора — #if WITH_EDITOR
139   Объявляет — FMovieSceneChannelMetaData MetaData("RootDestination", NSLOCTEXT("AnimMixer", "RootDestinationName", "Root Destination"));
140   Записывает в MetaData.bCanCollapseToTrack значение false
141   Записывает в MetaData.WeakOwningObject значение this
143   Вызывает Channels.Add(RootDestinationChannel, MetaData, TMovieSceneExternalValue<uint8>())
145   Ветка препроцессора — #else
147     Вызывает Channels.Add(RootDestinationChannel)
151 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
152 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-274130"></a>

## UMovieSceneRootMotionSection::GetRowSortOrder

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 155 · function

```
int32 UMovieSceneRootMotionSection::GetRowSortOrder() const
```

AST · строки 155–159

```
158 Возвращает MIN_int32
```

<a id="sym-274131"></a>

## UMovieSceneRootMotionSection::ImportEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 161 · function

```
void UMovieSceneRootMotionSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 161–189

```
163 Объявляет — using namespace UE::MovieScene;
165 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
166 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
168 Если (Params.GetObjectBindingID().IsValid())
170   Объявляет — UMovieSceneAnimationMixerTrack* AnimTrack = GetTypedOuter<UMovieSceneAnimationMixerTrack>();
172   Объявляет — const bool bPersistGaps = (GapBehavior == EMovieSceneRootMotionGapBehavior::PersistPreviousTransform);
174   Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponents->GenericObjectBinding, Params.GetObjectBindingID()) .Add(BuiltInComponents->BoundObjectResolver, UMovieSceneSkeletalAnimationSystem::ResolveSkeletalMeshComponentBinding) .Add(AnimMixerComponents->Target, AnimTrack->MixedAnimationTarget) .Add(BuiltInComponents->ByteChannel, FSourceByteChannel{ &RootDestinationChannel }) .AddDefaulted(AnimMixerComponents->RootDestination) .Add(AnimMixerComponents->GapBehavior, GapBehavior) .Add(AnimMixerComponents->EntityOwner, FObjectKey(this)) .Add(AnimMixerComponents->Priority, MIN_int32) // Add a null Task so the mixer system creates a gap sentinel entry, // keeping the mixer alive during gaps for root motion persistence. .AddConditional(AnimMixerComponents->Task, TSharedPtr<FAnimNextEvaluationTask>(), bPersistGaps) )
```

<a id="sym-274132"></a>

## UMovieSceneRootMotionSection::PopulateEvaluationFieldImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 191 · function

```
bool UMovieSceneRootMotionSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 191–201

```
193 Если (RootDestinationChannel.HasAnyData() || GapBehavior == EMovieSceneRootMotionGapBehavior::PersistPreviousTransform)
196   Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
197   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, this, 0, MetaDataIndex)
200 Возвращает true
```

<a id="sym-274133"></a>

## UMovieSceneRootMotionSection::GetAccumulatedOffsetAt

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 203 · function

```
FTransform UMovieSceneRootMotionSection::GetAccumulatedOffsetAt(FFrameTime Time) const
```

AST · строки 203–220

```
205 Объявляет — FTransform Result = FTransform::Identity;
207 Перебор — for (const FRootMotionAccumulatedOffset& Offset : AccumulatedOffsetCache)
209   Если (Offset.StartFrame <= Time)
211     Записывает в Result значение Offset.AccumulatedOffset
213   Иначе
215     Выходит из ближайшего цикла или switch — break;
219 Возвращает Result
```

<a id="sym-274134"></a>

## UMovieSceneRootMotionSection::GetAccumulatedOffsetForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 222 · function

```
FTransform UMovieSceneRootMotionSection::GetAccumulatedOffsetForSection(FFrameTime Time,UMovieSceneSection * Section,bool bAllowCrossSection) const
```

Возвращает результат FindAccumulatedOffsetForSection с аргументами Time, Section, false, bAllowCrossSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает FindAccumulatedOffsetForSection(Time, Section, false, bAllowCrossSection)
```

<a id="sym-274135"></a>

## UMovieSceneRootMotionSection::GetAnimSpaceAccumulatedOffsetAt

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 227 · function

```
FTransform UMovieSceneRootMotionSection::GetAnimSpaceAccumulatedOffsetAt(FFrameTime Time) const
```

Возвращает результат FindAccumulatedOffsetForSection с аргументами Time, nullptr, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает FindAccumulatedOffsetForSection(Time, nullptr, true, true)
```

<a id="sym-274136"></a>

## UMovieSceneRootMotionSection::GetAnimSpaceAccumulatedOffsetForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 232 · function

```
FTransform UMovieSceneRootMotionSection::GetAnimSpaceAccumulatedOffsetForSection(FFrameTime Time,UMovieSceneSection * Section,bool bAllowCrossSection) const
```

Возвращает результат FindAccumulatedOffsetForSection с аргументами Time, Section, true, bAllowCrossSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FindAccumulatedOffsetForSection(Time, Section, true, bAllowCrossSection)
```

<a id="sym-274137"></a>

## UMovieSceneRootMotionSection::HasApplicableAccumulatedEntry

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 237 · function

```
bool UMovieSceneRootMotionSection::HasApplicableAccumulatedEntry(FFrameTime Time,UMovieSceneSection * Section,bool bAllowCrossSection) const
```

AST · строки 237–256

```
239 Объявляет — const FFrameTime SectionStart = Section && Section->HasStartFrame() ? FFrameTime(Section->GetInclusiveStartFrame()) : FFrameTime();
242 Перебор — for (const FRootMotionAccumulatedOffset& Offset : AccumulatedOffsetCache)
244   Если (Offset.StartFrame > Time)
246     Выходит из ближайшего цикла или switch — break;
248   Объявляет — const bool bIsOwn = !Section || Offset.OwnerSection == Section || !Offset.OwnerSection;
249   Объявляет — const bool bIsCrossSection = bAllowCrossSection && Offset.StartFrame <= SectionStart;
250   Если (bIsOwn || bIsCrossSection)
252     Возвращает true
255 Возвращает false
```

<a id="sym-274138"></a>

## UMovieSceneRootMotionSection::FindAccumulatedOffsetForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 258 · function

```
FTransform UMovieSceneRootMotionSection::FindAccumulatedOffsetForSection(FFrameTime Time,UMovieSceneSection * Section,bool bAnimSpace,bool bAllowCrossSection) const
```

AST · строки 258–283

```
260 Объявляет — FTransform Result = FTransform::Identity;
262 Объявляет — const FFrameTime SectionStart = Section && Section->HasStartFrame() ? FFrameTime(Section->GetInclusiveStartFrame()) : FFrameTime();
265 Перебор — for (const FRootMotionAccumulatedOffset& Offset : AccumulatedOffsetCache)
267   Если (Offset.StartFrame <= Time)
269     Объявляет — const bool bIsOwn = !Section || Offset.OwnerSection == Section || !Offset.OwnerSection;
270     Объявляет — const bool bIsCrossSection = bAllowCrossSection && Offset.StartFrame <= SectionStart;
271     Если (bIsOwn || bIsCrossSection)
273       Записывает в Result значение bAnimSpace ? Offset.AnimSpaceAccumulatedOffset : Offset.AccumulatedOffset
276   Иначе
278     Выходит из ближайшего цикла или switch — break;
282 Возвращает Result
```

<a id="sym-274139"></a>

## UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 285 · function

```
void UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache(UMovieSceneEntitySystemLinker * Linker,UE::MovieScene::FInstanceHandle InstanceHandle,UMovieSceneAnimationMixerTrack * MixerTrack)
```

AST · строки 285–683

```
290 Объявляет — using namespace UE::MovieScene;
292 Вызывает AccumulatedOffsetCache.Reset()
294 Объявляет — UMovieSceneTrack* OwningTrack = GetTypedOuter<UMovieSceneTrack>();
295 Если (!OwningTrack || !Linker || !MixerTrack)
297   Завершает вызов без значения
302 Объявляет — auto InsertSortedByStartFrame = [this](const FRootMotionAccumulatedOffset& Entry) { int32 Idx = AccumulatedOffsetCache.Num(); while (Idx > 0 && AccumulatedOffsetCache[Idx - 1].StartFrame > Entry.StartFrame) { --Idx; } AccumulatedOffsetCache.Insert(Entry, Idx); };
314 Операция — struct FPendingEntry { FFrameTime EntryStartFrame; UMovieSceneSection* Section; FFrameTime EvalTime; // If set, the cache entry's OwnerSection is this section; the bake
		// still samples Section. Used to anchor a downstream section to an
		// upstream section's accumulated position. UMovieSceneSection* OwnerSectionOverride = nullptr; // Set for a section's own loop-boundary entries; their loop delta is // conjugated by the keyed offset rather than post-multiplied by it. bool bIsLoopBoundary = false; }
328 Объявляет — TArray<FPendingEntry> PendingEntries;
329 Объявляет — TArray<UMovieSceneAnimTransitionSectionBase*> Transitions;
331 Объявляет — auto AddLoopBoundaryEntries = [](UMovieSceneSection* Section, TArray<FPendingEntry>& OutEntries) { UMovieSceneSkeletalAnimationSection* SkelAnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Section); if (!SkelAnimSection || !Section->HasStartFrame() || !Section->HasEndFrame()) { return; } const float SequenceLength = SkelAnimSection->Params.GetSequenceLength(); if (!(SequenceLength > KINDA_SMALL_NUMBER)) { return; } const UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>(); if (!MovieScene) { return; } const FFrameRate TickResolution = MovieScene->GetTickResolution(); FMovieSceneSequenceTransform Transform = SkelAnimSection->Params.MakeTransform( TickResolution, Section->GetRange()); Transform.ExtractBoundariesWithinRange( FFrameTime(Section->GetInclusiveStartFrame()), FFrameTime(Section->GetExclusiveEndFrame()), [&OutEntries, Section, &Transform, SequenceLength](FFrameTime Boundary) -> bool { const FFrameNumber TransitionTick = ResolveLoopTransitionTick(Transform, Boundary, SequenceLength); FPendingEntry LoopEntry; LoopEntry.EntryStartFrame = FFrameTime(TransitionTick); LoopEntry.Section = Section; LoopEntry.EvalTime = FFrameTime(TransitionTick) - 1; LoopEntry.bIsLoopBoundary = true; OutEntries.Add(LoopEntry); return true; // continue to get all boundaries }); };
369 Перебор — for (UMovieSceneSection* Section : OwningTrack->GetAllSections())
371   Если (!Section)
373     Переходит к следующей итерации — continue;
376   Если (auto* TransitionSection = Cast<UMovieSceneAnimTransitionSectionBase>(Section))
378     Если (TransitionSection->IsValid())
380       Вызывает Transitions.Add(TransitionSection)
382     Переходит к следующей итерации — continue;
385   Если (!Section->HasEndFrame())
387     Переходит к следующей итерации — continue;
390   Объявляет — auto* Settings = Section->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
392   Если (Settings && Settings->GetKeepStateAfterSectionEnds())
394     Объявляет — FPendingEntry Entry;
395     Записывает в Entry.EntryStartFrame значение Section->GetExclusiveEndFrame()
396     Записывает в Entry.Section значение Section
397     Записывает в Entry.EvalTime значение FFrameTime(Section->GetExclusiveEndFrame() - 1)
398     Вызывает PendingEntries.Add(Entry)
401   Если (SectionUsesAccumulatedLoopMode(Settings))
403     Вызывает AddLoopBoundaryEntries(Section, PendingEntries)
407 Объявляет — TSet<TPair<UMovieSceneSection*, UMovieSceneSection*>> ExplicitTransitions;
409 Перебор — for (UMovieSceneAnimTransitionSectionBase* Transition : Transitions)
411   Объявляет — TRange<FFrameNumber> TransitionRange = Transition->GetRange();
412   Если (TransitionRange.IsEmpty() || !TransitionRange.HasLowerBound() || !TransitionRange.HasUpperBound())
414     Переходит к следующей итерации — continue;
417   Объявляет — UMovieSceneSection* FromSection = Transition->FromSection.Get();
418   Объявляет — UMovieSceneSection* ToSection = Transition->ToSection.Get();
419   Если (!FromSection || !ToSection)
421     Переходит к следующей итерации — continue;
424   Вызывает ExplicitTransitions.Add({FromSection, ToSection})
426   Объявляет — auto* FromSettings = FromSection->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
427   Если (!FromSettings || !FromSettings->GetKeepStateAfterSectionEnds())
429     Переходит к следующей итерации — continue;
433   Объявляет — auto* ToSettings = ToSection->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
434   Если (!ToSettings || ToSettings->GetRootTransformMode() != EMovieSceneRootMotionTransformMode::AccumulatedOffset)
436     Переходит к следующей итерации — continue;
439   Объявляет — FFrameNumber TransitionStart = TransitionRange.GetLowerBoundValue();
441   Если (FromSection->HasEndFrame() && TransitionStart >= FromSection->GetExclusiveEndFrame())
443     Переходит к следующей итерации — continue;
446   Объявляет — FPendingEntry Entry;
447   Записывает в Entry.EntryStartFrame значение TransitionStart
448   Записывает в Entry.Section значение FromSection
449   Записывает в Entry.EvalTime значение FFrameTime(TransitionStart)
450   Записывает в Entry.OwnerSectionOverride значение ToSection
451   Вызывает PendingEntries.Add(Entry)
458 Объявляет — TArray<UMovieSceneSection*> SortedSections;
459 Перебор — for (UMovieSceneSection* Section : OwningTrack->GetAllSections())
461   Если (!Section || Cast<UMovieSceneAnimTransitionSectionBase>(Section) || !Section->HasStartFrame() || !Section->HasEndFrame())
464     Переходит к следующей итерации — continue;
466   Объявляет — auto* Settings = Section->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
467   Если (Settings && (Settings->GetRootTransformMode() == EMovieSceneRootMotionTransformMode::AccumulatedOffset || Settings->GetKeepStateAfterSectionEnds()))
471     Вызывает SortedSections.Add(Section)
474 Вызывает SortedSections.Sort([](const UMovieSceneSection& X, const UMovieSceneSection& Y) { return X.GetInclusiveStartFrame() < Y.GetInclusiveStartFrame(); })
479 Цикл — for (int32 SectionIndex = 0; SectionIndex + 1 < SortedSections.Num(); ++SectionIndex)
481   Объявляет — UMovieSceneSection* From = SortedSections[SectionIndex];
482   Объявляет — UMovieSceneSection* To = SortedSections[SectionIndex + 1];
483   Если (ExplicitTransitions.Contains({From, To}))
485     Переходит к следующей итерации — continue;
487   Если (From->GetRowIndex() != To->GetRowIndex())
489     Переходит к следующей итерации — continue;
491   Объявляет — auto* ToSettings = To->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
492   Если (!ToSettings || ToSettings->GetRootTransformMode() != EMovieSceneRootMotionTransformMode::AccumulatedOffset)
495     Переходит к следующей итерации — continue;
497   Объявляет — const FFrameNumber FromEnd = From->GetExclusiveEndFrame();
498   Объявляет — const FFrameNumber ToStart = To->GetInclusiveStartFrame();
499   Если (ToStart >= FromEnd)
501     Переходит к следующей итерации — continue;
504   Объявляет — FPendingEntry Entry;
505   Записывает в Entry.EntryStartFrame значение ToStart
506   Записывает в Entry.Section значение From
507   Записывает в Entry.EvalTime значение FFrameTime(ToStart)
508   Записывает в Entry.OwnerSectionOverride значение To
509   Вызывает PendingEntries.Add(Entry)
513 Вызывает PendingEntries.StableSort([](const FPendingEntry& A, const FPendingEntry& B) { return A.EntryStartFrame < B.EntryStartFrame; })
520 Перебор — for (UMovieSceneSection* Section : OwningTrack->GetAllSections())
522   Объявляет — auto* SkelAnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Section);
523   Если (!SkelAnimSection || !Section->HasStartFrame())
525     Переходит к следующей итерации — continue;
527   Объявляет — auto* Settings = Section->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
528   Если (!Settings || !Settings->bInitialRootTransformValid || !SectionUsesAccumulatedLoopMode(Settings))
531     Переходит к следующей итерации — continue;
533   Объявляет — const UMovieScene* SeedMovieScene = MixerTrack->GetTypedOuter<UMovieScene>();
534   Если (!SeedMovieScene)
536     Переходит к следующей итерации — continue;
538   Объявляет — TOptional<FFrameTime> FirstBoundary = Settings->GetFirstLoopBoundary( SeedMovieScene->GetTickResolution());
540   Если (FirstBoundary.IsSet())
542     Объявляет — FRootMotionAccumulatedOffset InitialEntry;
543     Записывает в InitialEntry.StartFrame значение FFrameTime(Section->GetInclusiveStartFrame())
544     Записывает в InitialEntry.AccumulatedOffset значение Settings->InitialRootTransform
545     Записывает в InitialEntry.AnimSpaceAccumulatedOffset значение Settings->InitialRootTransform
546     Записывает в InitialEntry.Weight значение 1.0f
547     Записывает в InitialEntry.OwnerSection значение Section
548     Вызывает InsertSortedByStartFrame(InitialEntry)
552 Перебор — for (const FPendingEntry& Pending : PendingEntries)
554   Объявляет — auto* Settings = Pending.Section->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
555   Объявляет — const bool bUsesAccumulatedOffset = SectionUsesAccumulatedOffsetDeltaPath(Settings);
557   Если (bUsesAccumulatedOffset && Settings->bInitialRootTransformValid)
559     Объявляет — FRootMotionAccumulatedOffset CacheEntry;
560     Записывает в CacheEntry.StartFrame значение Pending.EntryStartFrame
561     Записывает в CacheEntry.Weight значение 1.0f
562     Записывает в CacheEntry.OwnerSection значение Pending.OwnerSectionOverride ? Pending.OwnerSectionOverride : Pending.Section
567     Объявляет — AnimMixerBakeEvaluation::FBakeFilter Filter;
568     Вызывает Filter.IncludeOnlySections.Add(FObjectKey(Pending.Section))
569     Записывает в Filter.bSkipRootMotionConversion значение true
571     Объявляет — AnimMixerBakeEvaluation::FBakeResult Result = AnimMixerBakeEvaluation::EvaluateAtTime( Linker, InstanceHandle, MixerTrack, Pending.EvalTime, Filter);
574     Объявляет — const UMovieScene* CacheMovieScene = MixerTrack->GetTypedOuter<UMovieScene>();
575     Объявляет — FTransform InitialRoot = CacheMovieScene ? Settings->GetInitialRootTransformAtTime(Pending.EvalTime, CacheMovieScene->GetTickResolution()) : Settings->InitialRootTransform;
578     Объявляет — FTransform Delta = Result.RootMotionTransform * InitialRoot.Inverse();
583     Объявляет — const bool bIsEndOfSectionEntry = Pending.Section->HasEndFrame() && Pending.EntryStartFrame.FrameNumber == Pending.Section->GetExclusiveEndFrame();
585     Объявляет — const bool bShouldBakeOffset = Pending.OwnerSectionOverride || bIsEndOfSectionEntry;
586     Если (bShouldBakeOffset || Pending.bIsLoopBoundary)
588       Объявляет — FVector OffsetLocation = FVector::ZeroVector;
589       Объявляет — FRotator OffsetRotation = FRotator::ZeroRotator;
590       Объявляет — double Val = 0.0;
591       Если (Settings->Location[0].Evaluate(Pending.EvalTime, Val))
591         Записывает в OffsetLocation.X значение Val
592       Если (Settings->Location[1].Evaluate(Pending.EvalTime, Val))
592         Записывает в OffsetLocation.Y значение Val
593       Если (Settings->Location[2].Evaluate(Pending.EvalTime, Val))
593         Записывает в OffsetLocation.Z значение Val
594       Если (Settings->Rotation[0].Evaluate(Pending.EvalTime, Val))
594         Записывает в OffsetRotation.Roll значение Val
595       Если (Settings->Rotation[1].Evaluate(Pending.EvalTime, Val))
595         Записывает в OffsetRotation.Pitch значение Val
596       Если (Settings->Rotation[2].Evaluate(Pending.EvalTime, Val))
596         Записывает в OffsetRotation.Yaw значение Val
598       Если (!OffsetLocation.IsZero() || !OffsetRotation.IsZero())
600         Объявляет — FTransform OffsetTransform(OffsetRotation, OffsetLocation);
601         Объявляет — FVector Pivot = Settings->RootOriginLocation;
602         Объявляет — const FTransform PivotOffset = FTransform(-Pivot) * OffsetTransform * FTransform(Pivot);
603         Если (Pending.bIsLoopBoundary)
607           Записывает в Delta значение PivotOffset.Inverse() * Delta * PivotOffset
609         Иначе
611           Записывает в Delta значение Delta * PivotOffset
616     Если (Pending.Section->HasStartFrame())
619       Объявляет — const bool bAllowCrossSection = Settings->GetRootTransformMode() == EMovieSceneRootMotionTransformMode::AccumulatedOffset;
622       Объявляет — FTransform Prior = GetAccumulatedOffsetForSection(Pending.EntryStartFrame, Pending.Section, bAllowCrossSection);
623       Объявляет — FTransform AnimSpacePrior = GetAnimSpaceAccumulatedOffsetForSection(Pending.EntryStartFrame, Pending.Section, bAllowCrossSection);
627       Если (Prior.Equals(FTransform::Identity))
629         Записывает в Prior значение InitialRoot
631       Если (AnimSpacePrior.Equals(FTransform::Identity))
633         Записывает в AnimSpacePrior значение InitialRoot
636       Записывает в CacheEntry.AccumulatedOffset значение Delta * Prior
637       Записывает в CacheEntry.AnimSpaceAccumulatedOffset значение Delta * AnimSpacePrior
639     Иначе
641       Записывает в CacheEntry.AccumulatedOffset значение Delta * InitialRoot
642       Записывает в CacheEntry.AnimSpaceAccumulatedOffset значение Delta * InitialRoot
647     Если (bShouldBakeOffset && Settings->GetRootTransformMode() == EMovieSceneRootMotionTransformMode::BoneMatch && Settings->HasBoneMatch())
651       Объявляет — const FMovieSceneBoneMatchData BoneMatch = Settings->GetBoneMatchData();
652       Если (BoneMatch.bIsValid)
654         Записывает в CacheEntry.AccumulatedOffset значение CacheEntry.AccumulatedOffset * BoneMatch.MatchTransform
655         Записывает в CacheEntry.AnimSpaceAccumulatedOffset значение CacheEntry.AnimSpaceAccumulatedOffset * BoneMatch.MatchTransform
659     Вызывает InsertSortedByStartFrame(CacheEntry)
661   Иначе
665     Объявляет — AnimMixerBakeEvaluation::FBakeFilter Filter;
666     Вызывает Filter.IncludeOnlySections.Add(FObjectKey(Pending.Section))
668     Объявляет — AnimMixerBakeEvaluation::FBakeResult Result = AnimMixerBakeEvaluation::EvaluateAtTime( Linker, InstanceHandle, MixerTrack, Pending.EvalTime, Filter);
671     Объявляет — FRootMotionAccumulatedOffset CacheEntry;
672     Записывает в CacheEntry.StartFrame значение Pending.EntryStartFrame
673     Записывает в CacheEntry.AccumulatedOffset значение Result.RootMotionTransform
674     Записывает в CacheEntry.AnimSpaceAccumulatedOffset значение Result.AnimationSpaceRootMotion
675     Записывает в CacheEntry.Weight значение 1.0f
676     Записывает в CacheEntry.OwnerSection значение Pending.OwnerSectionOverride ? Pending.OwnerSectionOverride : Pending.Section
678     Вызывает InsertSortedByStartFrame(CacheEntry)
682 Записывает в bAccumulatedOffsetCacheDirty значение false
```

<a id="sym-274140"></a>

## UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache::__anon19c058790302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 303 · function

```
UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache::__anon19c058790302(const FRootMotionAccumulatedOffset& Entry)
```

Лямбда AST · строки 303–310

```
302 Захват лямбды — [this]
304 Объявляет — int32 Idx = AccumulatedOffsetCache.Num();
305 Цикл с условием — while (Idx > 0 && AccumulatedOffsetCache[Idx - 1].StartFrame > Entry.StartFrame)
307   Операция — --Idx
309 Вызывает AccumulatedOffsetCache.Insert(Entry, Idx)
```

<a id="sym-274141"></a>

## UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache::__anon19c058790402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 332 · function

```
UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache::__anon19c058790402(UMovieSceneSection* Section, TArray<FPendingEntry>& OutEntries)
```

Лямбда AST · строки 332–367

```
331 Захват лямбды — []
333 Объявляет — UMovieSceneSkeletalAnimationSection* SkelAnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Section);
334 Если (!SkelAnimSection || !Section->HasStartFrame() || !Section->HasEndFrame())
336   Завершает вызов без значения
338 Объявляет — const float SequenceLength = SkelAnimSection->Params.GetSequenceLength();
339 Если (!(SequenceLength > KINDA_SMALL_NUMBER))
341   Завершает вызов без значения
343 Объявляет — const UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
344 Если (!MovieScene)
346   Завершает вызов без значения
348 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
349 Объявляет — FMovieSceneSequenceTransform Transform = SkelAnimSection->Params.MakeTransform( TickResolution, Section->GetRange());
352 Вызывает Transform.ExtractBoundariesWithinRange( FFrameTime(Section->GetInclusiveStartFrame()), FFrameTime(Section->GetExclusiveEndFrame()), [&OutEntries, Section, &Transform, SequenceLength](FFrameTime Boundary) -> bool { const FFrameNumber TransitionTick = ResolveLoopTransitionTick(Transform, Boundary, SequenceLength); FPendingEntry LoopEntry; LoopEntry.EntryStartFrame = FFrameTime(TransitionTick); LoopEntry.Section = Section; LoopEntry.EvalTime = FFrameTime(TransitionTick) - 1; LoopEntry.bIsLoopBoundary = true; OutEntries.Add(LoopEntry); return true; // continue to get all boundaries })
```

<a id="sym-274142"></a>

## UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache::__anon19c058790402::__anon19c058790502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 356 · function

```
bool UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache::__anon19c058790402::__anon19c058790502(FFrameTime Boundary)
```

Лямбда AST · строки 356–366

```
355 Захват лямбды — [&OutEntries, Section, &Transform, SequenceLength]
357 Объявляет — const FFrameNumber TransitionTick = ResolveLoopTransitionTick(Transform, Boundary, SequenceLength);
359 Объявляет — FPendingEntry LoopEntry;
360 Записывает в LoopEntry.EntryStartFrame значение FFrameTime(TransitionTick)
361 Записывает в LoopEntry.Section значение Section
362 Записывает в LoopEntry.EvalTime значение FFrameTime(TransitionTick) - 1
363 Записывает в LoopEntry.bIsLoopBoundary значение true
364 Вызывает OutEntries.Add(LoopEntry)
365 Возвращает true
```

<a id="sym-274143"></a>

## UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache::__anon19c058790602

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 475 · function

```
UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache::__anon19c058790602(const UMovieSceneSection& X, const UMovieSceneSection& Y)
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — []
476 Возвращает X.GetInclusiveStartFrame() < Y.GetInclusiveStartFrame()
```

<a id="sym-274144"></a>

## UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache::__anon19c058790702

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionSection.cpp, строка 514 · function

```
UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache::__anon19c058790702(const FPendingEntry& A, const FPendingEntry& B)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — []
515 Возвращает A.EntryStartFrame < B.EntryStartFrame
```

<a id="sym-274145"></a>

## UMovieSceneRootMotionTargetDecoration::UMovieSceneRootMotionTargetDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionTargetDecoration.cpp, строка 11 · function

```
UMovieSceneRootMotionTargetDecoration::UMovieSceneRootMotionTargetDecoration(const FObjectInitializer & Init)
```

AST · строки 11–23

```
12 Инициализирует — : Super(Init)
16 Вызывает OnSignatureChanged().AddWeakLambda(this, [this]() { if (UMovieSceneAnimationMixerTrack* MixerTrack = GetTypedOuter<UMovieSceneAnimationMixerTrack>()) { MixerTrack->InvalidateAccumulatedOffsetCache(); } })
```

<a id="sym-274146"></a>

## UMovieSceneRootMotionTargetDecoration::UMovieSceneRootMotionTargetDecoration::__anonc931e1930102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionTargetDecoration.cpp, строка 17 · function

```
UMovieSceneRootMotionTargetDecoration::UMovieSceneRootMotionTargetDecoration::__anonc931e1930102()
```

Лямбда AST · строки 17–22

```
16 Захват лямбды — [this]
18 Если (UMovieSceneAnimationMixerTrack* MixerTrack = GetTypedOuter<UMovieSceneAnimationMixerTrack>())
20   Вызывает MixerTrack->InvalidateAccumulatedOffsetCache()
```

<a id="sym-274147"></a>

## UMovieSceneRootMotionTargetDecoration::OnDecorationAdded

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionTargetDecoration.cpp, строка 25 · function

```
void UMovieSceneRootMotionTargetDecoration::OnDecorationAdded(UMovieSceneTrack * Track)
```

AST · строки 25–32

```
28 Если (!RootMotionSection)
30   Записывает в RootMotionSection значение NewObject<UMovieSceneRootMotionSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-274148"></a>

## UMovieSceneRootMotionTargetDecoration::OnDecorationRemoved

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionTargetDecoration.cpp, строка 34 · function

```
void UMovieSceneRootMotionTargetDecoration::OnDecorationRemoved()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-274149"></a>

## UMovieSceneRootMotionTargetDecoration::GetSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionTargetDecoration.cpp, строка 38 · function

```
TArrayView<TObjectPtr<UMovieSceneSection>> UMovieSceneRootMotionTargetDecoration::GetSections()
```

Возвращает результат MakeArrayView с аргументами &RootMotionSection, RootMotionSection ? 1 : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает MakeArrayView(&RootMotionSection, RootMotionSection ? 1 : 0)
```

<a id="sym-274150"></a>

## UMovieSceneRootMotionTargetDecoration::GetHostedSectionClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneRootMotionTargetDecoration.cpp, строка 43 · function

```
TSubclassOf<UMovieSceneSection> UMovieSceneRootMotionTargetDecoration::GetHostedSectionClass() const
```

Возвращает результат UMovieSceneRootMotionSection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает UMovieSceneRootMotionSection::StaticClass()
```

<a id="sym-274151"></a>

## UE::MovieScene::FPreAnimatedAnimBlueprintMixedSkeletalAnimationTraits::CachePreAnimatedValue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBlueprintTargetSystem.cpp, строка 37 · function

```
FPreAnimatedAnimBlueprintMixerState UE::MovieScene::FPreAnimatedAnimBlueprintMixedSkeletalAnimationTraits::CachePreAnimatedValue(const KeyType & Object)
```

AST · строки 37–48

```
39 Объявляет — FPreAnimatedAnimBlueprintMixerState OutCachedValue;
41 Объявляет — USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(Object.ResolveObjectPtr());
42 Если (ensure(Component))
44   Вызывает OutCachedValue.MeshRestoreState.SaveState(Component)
47 Возвращает OutCachedValue
```

<a id="sym-274152"></a>

## UE::MovieScene::FPreAnimatedAnimBlueprintMixedSkeletalAnimationTraits::RestorePreAnimatedValue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBlueprintTargetSystem.cpp, строка 50 · function

```
void UE::MovieScene::FPreAnimatedAnimBlueprintMixedSkeletalAnimationTraits::RestorePreAnimatedValue(const KeyType & Object,StorageType & InOutCachedValue,const FRestoreStateParams & Params)
```

AST · строки 50–90

```
52 Объявляет — USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(Object.ResolveObjectPtr());
53 Если (!Component || !Component->IsRegistered())
55   Завершает вызов без значения
59 Если (UAnimInstance* AnimInstance = Component->GetAnimInstance())
61   Если (FAnimSubsystem_SequencerMixer* MixerSubsystem = AnimInstance->FindSubsystem<FAnimSubsystem_SequencerMixer>())
63     Вызывает MixerSubsystem->ResetEvalTasks()
67 Вызывает InOutCachedValue.MeshRestoreState.RestoreLOD()
70 Вызывает Component->SetUpdateAnimationInEditor(true)
71 Вызывает Component->SetUpdateClothInEditor(true)
72 Если (!Component->IsPostEvaluatingAnimation())
74   Вызывает Component->TickAnimation(0.f, false)
75   Вызывает Component->RefreshBoneTransforms()
76   Вызывает Component->RefreshFollowerComponents()
77   Вызывает Component->UpdateComponentToWorld()
78   Вызывает Component->FinalizeBoneTransform()
79   Вызывает Component->MarkRenderTransformDirty()
80   Вызывает Component->MarkRenderDynamicDataDirty()
83 Вызывает InOutCachedValue.MeshRestoreState.RestoreState()
86 Если (Component->GetWorld() != nullptr && Component->GetWorld()->IsGameWorld() == false)
88   Вызывает Component->ClearMotionVector()
```

<a id="sym-274153"></a>

## UE::MovieScene::FEvaluateAndApplyAnimationTasksAnimBP::FEvaluateAndApplyAnimationTasksAnimBP

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBlueprintTargetSystem.cpp, строка 114 · function

```
UE::MovieScene::FEvaluateAndApplyAnimationTasksAnimBP::FEvaluateAndApplyAnimationTasksAnimBP(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 114–118

```
115 Инициализирует — : Linker(InLinker)
117 Записывает в PreAnimatedStorage значение Linker->PreAnimatedState.GetOrCreateStorage<FPreAnimatedBlueprintMixedSkeletalAnimationStorage>()
```

<a id="sym-274154"></a>

## UE::MovieScene::FEvaluateAndApplyAnimationTasksAnimBP::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBlueprintTargetSystem.cpp, строка 120 · function

```
void UE::MovieScene::FEvaluateAndApplyAnimationTasksAnimBP::ForEachEntity(FMovieSceneEntityID EntityID,FObjectComponent MeshComponent,const TInstancedStruct<FMovieSceneMixedAnimationTarget> & Target,TSharedPtr<FAnimNextEvaluationTask> MixerTask) const
```

AST · строки 120–176

```
128 Если (!Target.GetPtr<FMovieSceneAnimBlueprintTarget>())
130   Завершает вызов без значения
134 Если (!IsValid(MeshComponent.GetObject()))
136   Завершает вызов без значения
139 Объявляет — const FName BlueprintNodeName = Target.GetPtr<FMovieSceneAnimBlueprintTarget>()->BlueprintNodeName;
141 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = CastChecked<USkeletalMeshComponent>(MeshComponent.GetObject());
142 Вызывает ensureMsgf(SkeletalMeshComponent, TEXT("Attempting to apply animation to an anim instance without a valid skeletal mesh component."))
144 Если (!SkeletalMeshComponent || !SkeletalMeshComponent->GetSkeletalMeshAsset() || !SkeletalMeshComponent->GetAnimInstance())
146   Завершает вызов без значения
149 Вызывает PreAnimatedStorage->BeginTrackingEntity(EntityID, true, FRootInstanceHandle(), SkeletalMeshComponent)
151 Вызывает PreAnimatedStorage->CachePreAnimatedValue(FCachePreAnimatedValueParams(), SkeletalMeshComponent)
153 Объявляет — UAnimInstance* AnimInstance = SkeletalMeshComponent->GetAnimInstance();
155 Объявляет — FAnimSubsystem_SequencerMixer* MixerSubsystem = AnimInstance->FindSubsystem<FAnimSubsystem_SequencerMixer>();
157 Если (MixerSubsystem)
159   Вызывает MixerSubsystem->RegisterEvalTask(BlueprintNodeName, MixerTask)
161   Вызывает MixerSubsystem->StagePendingNotifyBatches(BlueprintNodeName, UMovieSceneAnimMixerSystem::ConsumeMixerNotifyBatches(Linker, SkeletalMeshComponent, Target))
165 Если (!SkeletalMeshComponent->IsPostEvaluatingAnimation() && SkeletalMeshComponent->PoseTickedThisFrame())
167   Вызывает SkeletalMeshComponent->TickAnimation(0.f, false)
169   Вызывает SkeletalMeshComponent->RefreshBoneTransforms()
170   Вызывает SkeletalMeshComponent->RefreshFollowerComponents()
171   Вызывает SkeletalMeshComponent->UpdateComponentToWorld()
172   Вызывает SkeletalMeshComponent->FinalizeBoneTransform()
173   Вызывает SkeletalMeshComponent->MarkRenderTransformDirty()
174   Вызывает SkeletalMeshComponent->MarkRenderDynamicDataDirty()
```

<a id="sym-274155"></a>

## UMovieSceneAnimBlueprintTargetSystem::UMovieSceneAnimBlueprintTargetSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBlueprintTargetSystem.cpp, строка 181 · function

```
UMovieSceneAnimBlueprintTargetSystem::UMovieSceneAnimBlueprintTargetSystem(const FObjectInitializer & ObjInit)
```

AST · строки 181–198

```
182 Инициализирует — : Super(ObjInit)
184 Объявляет — using namespace UE::MovieScene;
186 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
188 Записывает в RelevantComponent значение AnimMixerComponents->MixerTask
189 Записывает в Phase значение ESystemPhase::Scheduling
191 Обновляет SystemCategories операцией |= с FSystemInterrogator::GetExcludedFromInterrogationCategory()
193 Если (HasAnyFlags(RF_ClassDefaultObject))
195   Вызывает DefineImplicitPrerequisite(UMovieSceneAnimMixerSystem::StaticClass(), GetClass())
196   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneRestorePreAnimatedStateSystem::StaticClass())
```

<a id="sym-274156"></a>

## UMovieSceneAnimBlueprintTargetSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBlueprintTargetSystem.cpp, строка 200 · function

```
void UMovieSceneAnimBlueprintTargetSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 200–216

```
202 Объявляет — using namespace UE::MovieScene;
204 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
207 Объявляет — FTaskParams Params(TEXT("Apply Animation Tasks AnimBP"));
208 Вызывает Params.ForceGameThread()
209 Объявляет — FTaskID EvaluateTask = FEntityTaskBuilder() .ReadEntityIDs() .Read(AnimMixerComponents->MeshComponent) .Read(AnimMixerComponents->Target) .Read(AnimMixerComponents->MixerTask) .SetParams(Params) .Schedule_PerEntity<FEvaluateAndApplyAnimationTasksAnimBP>(&Linker->EntityManager, TaskScheduler, Linker);
```

<a id="sym-274157"></a>

## FMovieSceneAnimBusReadTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBusSystem.cpp, строка 18 · function

```
FMovieSceneAnimBusReadTask FMovieSceneAnimBusReadTask::Make(FName InBusName,FObjectKey InBoundObjectKey,UMovieSceneAnimMixerSystem * InMixerSystem)
```

AST · строки 18–25

```
20 Объявляет — FMovieSceneAnimBusReadTask Task;
21 Записывает в Task.BusName значение InBusName
22 Записывает в Task.BoundObjectKey значение InBoundObjectKey
23 Записывает в Task.MixerSystem значение InMixerSystem
24 Возвращает Task
```

<a id="sym-274158"></a>

## FMovieSceneAnimBusReadTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBusSystem.cpp, строка 27 · function

```
void FMovieSceneAnimBusReadTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 27–51

```
29 Объявляет — using namespace UE::UAF;
31 Если (!MixerSystem.IsValid())
33   Объявляет — FKeyframeState RefKeyframe = VM.MakeReferenceKeyframe(false);
34   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(RefKeyframe)))
35   Завершает вызов без значения
38 Объявляет — TSharedPtr<FMovieSceneAnimBusData> BusData = MixerSystem->ReadBusData(BoundObjectKey, BusName);
39 Если (BusData && BusData->IsValid())
43   Вызывает BusData->Program->Execute(VM)
45 Иначе
48   Объявляет — FKeyframeState RefKeyframe = VM.MakeReferenceKeyframe(false);
49   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(RefKeyframe)))
```

<a id="sym-274159"></a>

## UE::MovieScene::FPopulateBusReadTasks::FPopulateBusReadTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBusSystem.cpp, строка 60 · function

```
UE::MovieScene::FPopulateBusReadTasks::FPopulateBusReadTasks(UMovieSceneAnimMixerSystem * InMixerSystem)
```

AST · строки 60–63

```
61 Инициализирует — : MixerSystem(InMixerSystem)
62 Пустое тело функции.
```

<a id="sym-274160"></a>

## UE::MovieScene::FPopulateBusReadTasks::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBusSystem.cpp, строка 65 · function

```
void UE::MovieScene::FPopulateBusReadTasks::ForEachEntity(FObjectKey BoundObjectKey,FName BusName,TSharedPtr<FAnimNextEvaluationTask> & OutTask) const
```

AST · строки 65–77

```
70 Если (BusName.IsNone() || !MixerSystem)
72   Завершает вызов без значения
75 Записывает в OutTask значение MakeShared<FMovieSceneAnimBusReadTask>( FMovieSceneAnimBusReadTask::Make(BusName, BoundObjectKey, MixerSystem))
```

<a id="sym-274161"></a>

## UMovieSceneAnimBusSystem::UMovieSceneAnimBusSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBusSystem.cpp, строка 82 · function

```
UMovieSceneAnimBusSystem::UMovieSceneAnimBusSystem(const FObjectInitializer & ObjInit)
```

AST · строки 82–99

```
83 Инициализирует — : Super(ObjInit)
85 Объявляет — using namespace UE::MovieScene;
87 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
89 Записывает в RelevantComponent значение AnimMixerComponents->BusName
90 Записывает в Phase значение ESystemPhase::Scheduling
92 Обновляет SystemCategories операцией |= с FSystemInterrogator::GetExcludedFromInterrogationCategory()
94 Если (HasAnyFlags(RF_ClassDefaultObject))
97   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneAnimMixerSystem::StaticClass())
```

<a id="sym-274162"></a>

## UMovieSceneAnimBusSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimBusSystem.cpp, строка 101 · function

```
void UMovieSceneAnimBusSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 101–119

```
103 Объявляет — using namespace UE::MovieScene;
105 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
106 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
108 Объявляет — UMovieSceneAnimMixerSystem* MixerSystem = Linker->FindSystem<UMovieSceneAnimMixerSystem>();
110 Объявляет — FTaskParams Params(TEXT("Populate Bus Read Tasks"));
111 Вызывает Params.ForceGameThread()
112 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObjectKey) .Read(AnimMixerComponents->BusName) .Write(AnimMixerComponents->Task) .FilterNone({ BuiltInComponents->Tags.NeedsUnlink }) .SetParams(Params) .Schedule_PerEntity<FPopulateBusReadTasks>(&Linker->EntityManager, TaskScheduler, MixerSystem)
```

<a id="sym-274163"></a>

## USequencerMixedAnimInstance::USequencerMixedAnimInstance

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 55 · function

```
USequencerMixedAnimInstance::USequencerMixedAnimInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 55–59

```
56 Инициализирует — : Super(ObjectInitializer)
58 Записывает в bUseMultiThreadedAnimationUpdate значение false
```

<a id="sym-274164"></a>

## USequencerMixedAnimInstance::CreateAnimInstanceProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 61 · function

```
FAnimInstanceProxy * USequencerMixedAnimInstance::CreateAnimInstanceProxy()
```

AST · строки 61–64

```
63 Возвращает new FSequencerMixedAnimInstanceProxy(this)
```

<a id="sym-274165"></a>

## USequencerMixedAnimInstance::GetSourceAnimInstance

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 66 · function

```
UAnimInstance * USequencerMixedAnimInstance::GetSourceAnimInstance()
```

AST · строки 66–69

```
68 Возвращает GetProxyOnGameThread<FSequencerMixedAnimInstanceProxy>().GetSourceAnimInstance()
```

<a id="sym-274166"></a>

## USequencerMixedAnimInstance::SetSourceAnimInstance

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 72 · function

```
void USequencerMixedAnimInstance::SetSourceAnimInstance(UAnimInstance * SourceAnimInstance)
```

AST · строки 72–94

```
74 Объявляет — USkeletalMeshComponent* MeshComponent = GetOwningComponent();
75 Вызывает ensure(MeshComponent->GetAnimInstance() != SourceAnimInstance)
77 Если (SourceAnimInstance)
80   Вызывает FLinkedInstancesAdapter::AddLinkedInstance(MeshComponent, SourceAnimInstance)
83   Вызывает GetProxyOnGameThread<FSequencerMixedAnimInstanceProxy>().SetSourceAnimInstance(SourceAnimInstance, UAnimInstance::GetProxyOnGameThreadStatic<FAnimInstanceProxy>(SourceAnimInstance))
85 Иначе
87   Объявляет — UAnimInstance* CurrentSourceAnimInstance = GetProxyOnGameThread<FSequencerMixedAnimInstanceProxy>().GetSourceAnimInstance();
89   Вызывает FLinkedInstancesAdapter::RemoveLinkedInstance(MeshComponent, CurrentSourceAnimInstance)
92   Вызывает GetProxyOnGameThread<FSequencerMixedAnimInstanceProxy>().SetSourceAnimInstance(nullptr, nullptr)
```

<a id="sym-274167"></a>

## USequencerMixedAnimInstance::SetMixerTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 96 · function

```
void USequencerMixedAnimInstance::SetMixerTask(TSharedPtr<FAnimNextEvaluationTask> InEvalTask)
```

AST · строки 96–99

```
98 Вызывает GetProxyOnGameThread<FSequencerMixedAnimInstanceProxy>().SetMixerTask(InEvalTask)
```

<a id="sym-274168"></a>

## USequencerMixedAnimInstance::StagePendingNotifyBatches

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 101 · function

```
void USequencerMixedAnimInstance::StagePendingNotifyBatches(TArray<FSequencerMixerPendingNotifyBatch> && InBatches)
```

AST · строки 101–104

```
103 Вызывает GetProxyOnGameThread<FSequencerMixedAnimInstanceProxy>().StagePendingNotifyBatches(MoveTemp(InBatches))
```

<a id="sym-274169"></a>

## FSequencerMixedAnimInstanceProxy::Initialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 106 · function

```
void FSequencerMixedAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 106–110

```
108 Вызывает FAnimInstanceProxy::Initialize(InAnimInstance)
109 Вызывает UpdateCounter.Reset()
```

<a id="sym-274170"></a>

## FSequencerMixedAnimInstanceProxy::CacheBones

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 112 · function

```
void FSequencerMixedAnimInstanceProxy::CacheBones()
```

AST · строки 112–131

```
114 Если (bBoneCachesInvalidated)
116   Если (CurrentSourceProxy)
118     Объявляет — FAnimationCacheBonesContext InputContext(CurrentSourceProxy);
119     Если (SourcePose.GetLinkNode())
121       Вызывает SourcePose.CacheBones(InputContext)
123     Иначе
125       Вызывает CacheBonesInputProxy(CurrentSourceProxy)
129   Записывает в bBoneCachesInvalidated значение false
```

<a id="sym-274171"></a>

## FSequencerMixedAnimInstanceProxy::PreEvaluateAnimation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 133 · function

```
void FSequencerMixedAnimInstanceProxy::PreEvaluateAnimation(UAnimInstance * InAnimInstance)
```

AST · строки 133–141

```
135 Вызывает Super::PreEvaluateAnimation(InAnimInstance)
137 Если (CurrentSourceAnimInstance)
139   Вызывает CurrentSourceAnimInstance->PreEvaluateAnimation()
```

<a id="sym-274172"></a>

## FSequencerMixedAnimInstanceProxy::Evaluate

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 143 · function

```
bool FSequencerMixedAnimInstanceProxy::Evaluate(FPoseContext & Output)
```

AST · строки 143–235

```
145 Объявляет — using namespace UE::MovieScene;
147 Объявляет — bool bHasValidOutput = false;
148 Если (CurrentSourceProxy)
150   Объявляет — FBoneContainer& SourceRequiredBones = CurrentSourceProxy->GetRequiredBones();
151   Если (SourceRequiredBones.IsValid())
153     Объявляет — FPoseContext InnerOutput(CurrentSourceProxy, Output.ExpectsAdditivePose());
156     Если (FAnimNode_Base* InputNode = SourcePose.GetLinkNode())
158       Вызывает CurrentSourceProxy->EvaluateAnimation_WithRoot(InnerOutput, InputNode)
160     Иначе
160       Если (CurrentSourceProxy->HasRootNode())
162         Вызывает CurrentSourceProxy->EvaluateAnimationNode(InnerOutput)
164       Иначе
166         Вызывает EvaluateInputProxy(CurrentSourceProxy, InnerOutput)
169     Вызывает Output.Pose.MoveBonesFrom(InnerOutput.Pose)
170     Вызывает Output.Curve.MoveFrom(InnerOutput.Curve)
171     Вызывает Output.CustomAttributes.MoveFrom(InnerOutput.CustomAttributes)
172     Записывает в bHasValidOutput значение true
174   Иначе
176     Вызывает Output.ResetToRefPose()
179 Иначе
181   Вызывает Output.ResetToRefPose()
184 Если (MixerTask)
186   Объявляет — using namespace UE::UAF;
187   Объявляет — FDataHandle RefPoseHandle = FDataRegistry::Get()->GetOrGenerateReferencePose(SkeletalMeshComponent);
188   Объявляет — FAnimNextGraphReferencePose GraphReferencePose(RefPoseHandle);
190   Объявляет — const UE::UAF::FReferencePose& RefPose = RefPoseHandle.GetRef<UE::UAF::FReferencePose>();
191   Объявляет — FAnimNextGraphLODPose ResultPose;
192   Записывает в ResultPose.LODPose значение FLODPoseHeap(RefPose, LODLevel, true, Output.ExpectsAdditivePose())
195   Объявляет — FEvaluationVM EvaluationVM(EEvaluationFlags::All, RefPose, LODLevel);
199   Объявляет — FKeyframeState Keyframe = EvaluationVM.MakeReferenceKeyframe(false);
200   Вызывает FGenerationTools::RemapPose(Output, Keyframe.Pose)
201   Вызывает Keyframe.Curves.CopyFrom(Output.Curve)
203   Вызывает Keyframe.Attributes.CopyFrom(Output.CustomAttributes)
205   Вызывает EvaluationVM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(Keyframe)))
207   Вызывает MixerTask->Execute(EvaluationVM)
209   Объявляет — TUniquePtr<FKeyframeState> EvaluatedKeyframe;
210   Если (EvaluationVM.PopValue(KEYFRAME_STACK_NAME, EvaluatedKeyframe))
212     Вызывает ResultPose.LODPose.CopyFrom(EvaluatedKeyframe->Pose)
213     Вызывает ResultPose.Curves.CopyFrom(EvaluatedKeyframe->Curves)
214     Вызывает ResultPose.Attributes.CopyFrom(EvaluatedKeyframe->Attributes)
215     Записывает в bHasValidOutput значение true
218   Если (!bHasValidOutput)
221     Объявляет — FKeyframeState ReferenceKeyframe = EvaluationVM.MakeReferenceKeyframe(Output.ExpectsAdditivePose());
222     Вызывает ResultPose.LODPose.CopyFrom(ReferenceKeyframe.Pose)
223     Вызывает ResultPose.Curves.CopyFrom(ReferenceKeyframe.Curves)
224     Вызывает ResultPose.Attributes.CopyFrom(ReferenceKeyframe.Attributes)
228   Вызывает FGenerationTools::RemapPose(ResultPose.LODPose, Output)
229   Вызывает Output.Curve.CopyFrom(ResultPose.Curves)
230   Вызывает FGenerationTools::RemapAttributes(ResultPose.LODPose, ResultPose.Attributes, Output)
234 Возвращает true
```

<a id="sym-274173"></a>

## FSequencerMixedAnimInstanceProxy::UpdateAnimationNode

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 237 · function

```
void FSequencerMixedAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 237–265

```
239 Вызывает UpdateCounter.Increment()
241 Если (CurrentSourceProxy)
243   Объявляет — FAnimationUpdateContext SourceContext = InContext.WithOtherProxy(CurrentSourceProxy);
244   Если (FAnimNode_Base* SourceNode = SourcePose.GetLinkNode())
246     Вызывает CurrentSourceProxy->UpdateAnimation_WithRoot(SourceContext, SourceNode, TEXT("AnimGraph"))
248   Иначе
248     Если (CurrentSourceProxy->HasRootNode())
250       Вызывает CurrentSourceProxy->UpdateAnimationNode(SourceContext)
252     Иначе
254       Вызывает UpdateInputProxy(CurrentSourceProxy, SourceContext)
260 Перебор — for (FSequencerMixerPendingNotifyBatch& Batch : PendingNotifyBatches)
262   Вызывает NotifyQueue.AddAnimNotifies(/*bSrcIsLeader=*/true, Batch.Notifies, Batch.Weight)
264 Вызывает PendingNotifyBatches.Reset()
```

<a id="sym-274174"></a>

## FSequencerMixedAnimInstanceProxy::LinkSourcePose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 267 · function

```
void FSequencerMixedAnimInstanceProxy::LinkSourcePose(UAnimInstance * InSourceInstance,FAnimInstanceProxy * InSourceProxy)
```

AST · строки 267–280

```
269 Вызывает UnlinkSourcePose()
271 Если (InSourceInstance)
273   Записывает в CurrentSourceAnimInstance значение InSourceInstance
274   Записывает в CurrentSourceProxy значение InSourceProxy
275   Вызывает SourcePose.SetLinkNode(CurrentSourceProxy->GetRootNode())
278   Вызывает ResetCounterInputProxy(CurrentSourceProxy)
```

<a id="sym-274175"></a>

## FSequencerMixedAnimInstanceProxy::UnlinkSourcePose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 282 · function

```
void FSequencerMixedAnimInstanceProxy::UnlinkSourcePose()
```

AST · строки 282–287

```
284 Записывает в CurrentSourceProxy значение nullptr
285 Записывает в CurrentSourceAnimInstance значение nullptr
286 Вызывает SourcePose.SetLinkNode(nullptr)
```

<a id="sym-274176"></a>

## FSequencerMixedAnimInstanceProxy::SetSourceAnimInstance

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 290 · function

```
void FSequencerMixedAnimInstanceProxy::SetSourceAnimInstance(UAnimInstance * SourceAnimInstance,FAnimInstanceProxy * SourceAnimInputProxy)
```

AST · строки 290–298

```
292 Вызывает UnlinkSourcePose()
294 Если (SourceAnimInstance)
296   Вызывает LinkSourcePose(SourceAnimInstance, SourceAnimInputProxy)
```

<a id="sym-274177"></a>

## FSequencerMixedAnimInstanceProxy::SetMixerTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 300 · function

```
void FSequencerMixedAnimInstanceProxy::SetMixerTask(TSharedPtr<FAnimNextEvaluationTask> InEvalTask)
```

Выполняет присваивание MixerTask из InEvalTask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–303

```
302 Записывает в MixerTask значение InEvalTask
```

<a id="sym-274178"></a>

## FSequencerMixedAnimInstanceProxy::StagePendingNotifyBatches

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 305 · function

```
void FSequencerMixedAnimInstanceProxy::StagePendingNotifyBatches(TArray<FSequencerMixerPendingNotifyBatch> && InBatches)
```

AST · строки 305–308

```
307 Записывает в PendingNotifyBatches значение MoveTemp(InBatches)
```

<a id="sym-274179"></a>

## UE::MovieScene::FPreAnimatedAnimInstanceMixedSkeletalAnimationTraits::CachePreAnimatedValue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 328 · function

```
FPreAnimatedMixedSkeletalAnimationState UE::MovieScene::FPreAnimatedAnimInstanceMixedSkeletalAnimationTraits::CachePreAnimatedValue(const KeyType & Object)
```

AST · строки 328–339

```
330 Объявляет — FPreAnimatedMixedSkeletalAnimationState OutCachedValue;
331 Объявляет — USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(Object.ResolveObjectPtr());
332 Если (ensure(Component))
334   Записывает в OutCachedValue.AnimationMode значение Component->GetAnimationMode()
335   Записывает в OutCachedValue.CachedAnimInstance значение Component->AnimScriptInstance
336   Вызывает OutCachedValue.SkeletalMeshRestoreState.SaveState(Component)
338 Возвращает OutCachedValue
```

<a id="sym-274180"></a>

## UE::MovieScene::FPreAnimatedAnimInstanceMixedSkeletalAnimationTraits::RestorePreAnimatedValue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 341 · function

```
void UE::MovieScene::FPreAnimatedAnimInstanceMixedSkeletalAnimationTraits::RestorePreAnimatedValue(const KeyType & Object,StorageType & InOutCachedValue,const FRestoreStateParams & Params)
```

AST · строки 341–421

```
343 Объявляет — USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(Object.ResolveObjectPtr());
344 Если (!Component || !Component->IsRegistered())
346   Завершает вызов без значения
351 Если (USequencerMixedAnimInstance* SequencerInstance = Cast<USequencerMixedAnimInstance>(Component->GetAnimInstance()))
353   Вызывает SequencerInstance->SetMixerTask(nullptr)
356 Вызывает FAnimCustomInstanceHelper::UnbindFromSkeletalMeshComponent<USequencerMixedAnimInstance>(Component)
359 Вызывает InOutCachedValue.SkeletalMeshRestoreState.RestoreLOD()
361 Если (Component->GetAnimationMode() != InOutCachedValue.AnimationMode)
365   Вызывает Component->SetAnimationMode(InOutCachedValue.AnimationMode)
368 Объявляет — TStrongObjectPtr<UAnimInstance> PreviousAnimInstance = InOutCachedValue.CachedAnimInstance.Pin();
369 Если (PreviousAnimInstance && IsValid(PreviousAnimInstance.Get()) && PreviousAnimInstance->GetSkelMeshComponent() == Component)
371   Объявляет — bool bNeedsReInit = false;
373   Если (Component->AnimScriptInstance != PreviousAnimInstance.Get())
375     Записывает в Component->AnimScriptInstance значение PreviousAnimInstance.Get()
376     Записывает в bNeedsReInit значение true
379   Вызывает InOutCachedValue.CachedAnimInstance.Reset()
381   Если (Component->AnimScriptInstance)
384     Если (Component->GetSkeletalMeshAsset() && Component->AnimScriptInstance->CurrentSkeleton != Component->GetSkeletalMeshAsset()->GetSkeleton())
386       Записывает в Component->AnimScriptInstance->CurrentSkeleton значение Component->GetSkeletalMeshAsset()->GetSkeleton()
387       Записывает в bNeedsReInit значение true
391   Если (bNeedsReInit)
395     Вызывает Component->InitializeAnimScriptInstance(true)
400 Вызывает Component->SetUpdateAnimationInEditor(true)
401 Вызывает Component->SetUpdateClothInEditor(true)
402 Если (!Component->IsPostEvaluatingAnimation())
404   Вызывает Component->TickAnimation(0.f, false)
405   Вызывает Component->RefreshBoneTransforms()
406   Вызывает Component->RefreshFollowerComponents()
407   Вызывает Component->UpdateComponentToWorld()
408   Вызывает Component->FinalizeBoneTransform()
409   Вызывает Component->MarkRenderTransformDirty()
410   Вызывает Component->MarkRenderDynamicDataDirty()
414 Вызывает InOutCachedValue.SkeletalMeshRestoreState.RestoreState()
417 Если (Component->GetWorld() != nullptr && Component->GetWorld()->IsGameWorld() == false)
419   Вызывает Component->ClearMotionVector()
```

<a id="sym-274181"></a>

## UE::MovieScene::FEvaluateAndApplyAnimationTasks::FEvaluateAndApplyAnimationTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 445 · function

```
UE::MovieScene::FEvaluateAndApplyAnimationTasks::FEvaluateAndApplyAnimationTasks(UMovieSceneEntitySystemLinker * InLinker,UMovieSceneAnimInstanceTargetSystem * InSystem)
```

AST · строки 445–450

```
446 Инициализирует — : Linker(InLinker) , System(InSystem)
449 Записывает в PreAnimatedStorage значение InLinker->PreAnimatedState.GetOrCreateStorage<FPreAnimatedAnimInstanceMixedSkeletalAnimationStorage>()
```

<a id="sym-274182"></a>

## UE::MovieScene::FEvaluateAndApplyAnimationTasks::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 452 · function

```
void UE::MovieScene::FEvaluateAndApplyAnimationTasks::ForEachEntity(FMovieSceneEntityID EntityID,FObjectComponent MeshComponent,TInstancedStruct<FMovieSceneMixedAnimationTarget> & Target,const TSharedPtr<FAnimNextEvaluationTask> & MixerTask) const
```

AST с фрагментами · строки 452–560

```
461 Объявляет — FMovieSceneAnimInstanceTarget* AnimInstanceTarget = Target.GetMutablePtr<FMovieSceneAnimInstanceTarget>();
462 Если (!AnimInstanceTarget)
464   Завершает вызов без значения
467 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent.GetObject());
469 Если (!SkeletalMeshComponent || !SkeletalMeshComponent->GetSkeletalMeshAsset())
471   Завершает вызов без значения
480 Вызывает PreAnimatedStorage->BeginTrackingEntity(EntityID, true, FRootInstanceHandle(), SkeletalMeshComponent)
482 Объявляет — FCachePreAnimatedValueParams CacheParams;
483 Вызывает PreAnimatedStorage->CachePreAnimatedValue(CacheParams, SkeletalMeshComponent)
487 Объявляет — bool bWasCreated = false;
489 Ветка препроцессора — #if WITH_EDITOR
490   Объявляет — TWeakObjectPtr CurrentAnimInstanceWeakPtr (SkeletalMeshComponent->GetAnimInstance());
491   Объявляет — TWeakObjectPtr SkeletalMeshComponentWeakPtr (SkeletalMeshComponent);
494 Если (SkeletalMeshComponent->GetAnimationMode() != EAnimationMode::AnimationCustomMode)
496   Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationCustomMode)
499 Объявляет — USequencerMixedAnimInstance* SequencerInstance = FAnimCustomInstanceHelper::BindToSkeletalMeshComponent<USequencerMixedAnimInstance>(SkeletalMeshComponent, bWasCreated);
501 Если (SequencerInstance)
503   Вызывает SequencerInstance->SetMixerTask(MixerTask)
505   Вызывает SequencerInstance->StagePendingNotifyBatches( UMovieSceneAnimMixerSystem::ConsumeMixerNotifyBatches(Linker, SkeletalMeshComponent, Target))
508 Иначе
508   Если (!AnimInstanceTarget->HasFiredWarningForTarget())
512     Вызывает UE_LOGF(LogMovieSceneAnimMixer, Warning, "Unable to bind anim mixer custom instance to skeletal mesh: %ls on actor: %ls. This is usually caused by a conflict with a control rig track. Currently it is unsupported to use the Sequenccer Anim Mixer with a Custom Anim Instance target and control rig tracks, if the actor has an animation blueprint assigned. Please remove one to resolve this issue.", *SkeletalMeshComponent->GetName(), *SkeletalMeshComponent->GetOwner()->GetName())
516     Вызывает AnimInstanceTarget->SetHasFiredWarningForTarget(true)
519 Ветка препроцессора — #if WITH_EDITOR
520   Если (GEditor && bWasCreated)
522     Объявляет — FDelegateHandle PreCompileHandle = GEditor->OnBlueprintPreCompile().AddLambda([CurrentAnimInstanceWeakPtr, SkeletalMeshComponentWeakPtr](const UBlueprint* InBlueprint) { if (CurrentAnimInstanceWeakPtr.IsValid() && SkeletalMeshComponentWeakPtr.IsValid() && InBlueprint && CurrentAnimInstanceWeakPtr->GetClass() == InBlueprint->GeneratedClass) { FAnimCustomInstanceHelper::UnbindFromSkeletalMeshComponent<USequencerMixedAnimInstance>(SkeletalMeshComponentWeakPtr.Get()); } });
530     Вызывает System->PreCompileHandles.Add(PreCompileHandle)
549 Если (!SkeletalMeshComponent->IsPostEvaluatingAnimation() && SkeletalMeshComponent->PoseTickedThisFrame())
551   Вызывает SkeletalMeshComponent->TickAnimation(0.f, false)
553   Вызывает SkeletalMeshComponent->RefreshBoneTransforms()
554   Вызывает SkeletalMeshComponent->RefreshFollowerComponents()
555   Вызывает SkeletalMeshComponent->UpdateComponentToWorld()
556   Вызывает SkeletalMeshComponent->FinalizeBoneTransform()
557   Вызывает SkeletalMeshComponent->MarkRenderTransformDirty()
558   Вызывает SkeletalMeshComponent->MarkRenderDynamicDataDirty()
```

<a id="sym-274183"></a>

## UE::MovieScene::FEvaluateAndApplyAnimationTasks::ForEachEntity::__anonf69e5ed70102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 523 · function

```
UE::MovieScene::FEvaluateAndApplyAnimationTasks::ForEachEntity::__anonf69e5ed70102(const UBlueprint* InBlueprint)
```

Лямбда AST · строки 523–528

```
522 Захват лямбды — [CurrentAnimInstanceWeakPtr, SkeletalMeshComponentWeakPtr]
524 Если (CurrentAnimInstanceWeakPtr.IsValid() && SkeletalMeshComponentWeakPtr.IsValid() && InBlueprint && CurrentAnimInstanceWeakPtr->GetClass() == InBlueprint->GeneratedClass)
526   Вызывает FAnimCustomInstanceHelper::UnbindFromSkeletalMeshComponent<USequencerMixedAnimInstance>(SkeletalMeshComponentWeakPtr.Get())
```

<a id="sym-274184"></a>

## UMovieSceneAnimInstanceTargetSystem::UMovieSceneAnimInstanceTargetSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 565 · function

```
UMovieSceneAnimInstanceTargetSystem::UMovieSceneAnimInstanceTargetSystem(const FObjectInitializer & ObjInit)
```

AST · строки 565–583

```
566 Инициализирует — : Super(ObjInit)
568 Объявляет — using namespace UE::MovieScene;
570 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
571 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
573 Записывает в RelevantComponent значение AnimMixerComponents->MixerTask
574 Записывает в Phase значение ESystemPhase::Scheduling
576 Обновляет SystemCategories операцией |= с FSystemInterrogator::GetExcludedFromInterrogationCategory()
578 Если (HasAnyFlags(RF_ClassDefaultObject))
580   Вызывает DefineImplicitPrerequisite(UMovieSceneAnimMixerSystem::StaticClass(), GetClass())
581   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneRestorePreAnimatedStateSystem::StaticClass())
```

<a id="sym-274185"></a>

## UMovieSceneAnimInstanceTargetSystem::~UMovieSceneAnimInstanceTargetSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 586 · function

```
UMovieSceneAnimInstanceTargetSystem::~UMovieSceneAnimInstanceTargetSystem()
```

AST · строки 586–595

```
588 Если (GEditor)
590   Перебор — for (FDelegateHandle Handle : PreCompileHandles)
592     Вызывает GEditor->OnBlueprintPreCompile().Remove(Handle)
```

<a id="sym-274186"></a>

## UMovieSceneAnimInstanceTargetSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimInstanceTargetSystem.cpp, строка 598 · function

```
void UMovieSceneAnimInstanceTargetSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 598–617

```
600 Объявляет — using namespace UE::MovieScene;
602 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
603 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
604 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
607 Объявляет — FTaskParams Params(TEXT("Apply Animation Tasks"));
608 Вызывает Params.ForceGameThread()
609 Объявляет — FTaskID EvaluateTask = FEntityTaskBuilder() .ReadEntityIDs() .Read(AnimMixerComponents->MeshComponent) .Write(AnimMixerComponents->Target) .Read(AnimMixerComponents->MixerTask) .SetParams(Params) .Schedule_PerEntity<FEvaluateAndApplyAnimationTasks>(&Linker->EntityManager, TaskScheduler, Linker, this);
```

<a id="sym-274187"></a>

## FCachedMaskAssetData::CacheFromAsset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 26 · function

```
void FCachedMaskAssetData::CacheFromAsset(UUAFBlendMask * InBlendMask)
```

AST · строки 26–59

```
28 Если (!InBlendMask)
30   Вызывает DampingValues.Reset()
31   Вызывает AttributeDampingValues.Reset()
32   Вызывает CurveDampingValues.Reset()
33   Записывает в BlendMask значение nullptr
34   Завершает вызов без значения
37 Записывает в BlendMask значение InBlendMask
39 Объявляет — const TArray<float>& AssetBoneWeights = InBlendMask->GetSkeletonBoneWeights();
40 Вызывает DampingValues.SetNumUninitialized(AssetBoneWeights.Num())
41 Цикл — for (int32 Index = 0; Index < AssetBoneWeights.Num(); ++Index)
43   Записывает в DampingValues[Index] значение 1.0f - AssetBoneWeights[Index]
46 Объявляет — const TArray<FBlendProfileStandaloneCachedData::FMaskedAttributeWeight> AssetAttributeWeights = InBlendMask->GetSkeletonAttributeWeights();
47 Вызывает AttributeDampingValues.Reset(AssetAttributeWeights.Num())
48 Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& AttrWeight : AssetAttributeWeights)
50   Вызывает AttributeDampingValues.Add(FBlendProfileStandaloneCachedData::FMaskedAttributeWeight(AttrWeight.Attribute, 1.0f - AttrWeight.Weight))
53 Вызывает CurveDampingValues.Reset()
54 Объявляет — auto GatherCurveDamping = [this](UE::Anim::FCurveElement CurveElement) { CurveDampingValues.Add(CurveElement.Name, 1.0f - CurveElement.Value); };
58 Вызывает InBlendMask->GetSkeletonCurveWeights().ForEachElement(GatherCurveDamping)
```

<a id="sym-274188"></a>

## FCachedMaskAssetData::CacheFromAsset::__anona9da080c0102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 55 · function

```
FCachedMaskAssetData::CacheFromAsset::__anona9da080c0102(UE::Anim::FCurveElement CurveElement)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this]
56 Вызывает CurveDampingValues.Add(CurveElement.Name, 1.0f - CurveElement.Value)
```

<a id="sym-274189"></a>

## FCachedMaskAssetData::IsStale

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 61 · function

```
bool FCachedMaskAssetData::IsStale(const UUAFBlendMask * InBlendMask) const
```

AST · строки 61–64

```
63 Возвращает BlendMask.Get() != InBlendMask || !BlendMask.IsValid()
```

<a id="sym-274190"></a>

## FMaskLayerAccumulation::ResetAccumulation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 70 · function

```
void FMaskLayerAccumulation::ResetAccumulation()
```

AST · строки 70–79

```
72 Вызывает AccumulationBoneWeights.Reset()
73 Вызывает CurveWeightsMap.Reset()
74 Вызывает AttributeWeightsMap.Reset()
75 Записывает в MaskSkeleton значение nullptr
76 Записывает в NumContributingSections значение 0
77 Записывает в SingleContributingMask значение nullptr
78 Записывает в bSingleSectionFullWeight значение false
```

<a id="sym-274191"></a>

## FMaskLayerAccumulation::AccumulateMask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 81 · function

```
void FMaskLayerAccumulation::AccumulateMask(UUAFBlendMask * BlendMask,double EasingWeight)
```

AST · строки 81–154

```
83 Если (!BlendMask)
85   Завершает вызов без значения
88 Если (!MaskSkeleton.IsValid())
90   Записывает в MaskSkeleton значение BlendMask->GetSkeleton()
94 Объявляет — TObjectKey<UUAFBlendMask> AssetKey(BlendMask);
95 Объявляет — FCachedMaskAssetData& CachedData = CachedAssets.FindOrAdd(AssetKey);
96 Если (CachedData.IsStale(BlendMask))
98   Вызывает CachedData.CacheFromAsset(BlendMask)
101 Операция — ++NumContributingSections
104 Если (NumContributingSections == 1 && FMath::IsNearlyEqual(EasingWeight, 1.0, KINDA_SMALL_NUMBER))
106   Записывает в bSingleSectionFullWeight значение true
107   Записывает в SingleContributingMask значение BlendMask
109 Иначе
111   Записывает в bSingleSectionFullWeight значение false
112   Записывает в SingleContributingMask значение nullptr
116 Если (CachedData.DampingValues.Num() > AccumulationBoneWeights.Num())
118   Вызывает AccumulationBoneWeights.AddDefaulted(CachedData.DampingValues.Num() - AccumulationBoneWeights.Num())
121 Цикл — for (int32 BoneIndex = 0; BoneIndex < CachedData.DampingValues.Num(); ++BoneIndex)
123   Объявляет — const float EasingAdjustedWeight = static_cast<float>(EasingWeight) * CachedData.DampingValues[BoneIndex];
124   Записывает в AccumulationBoneWeights[BoneIndex] значение FMath::Clamp(AccumulationBoneWeights[BoneIndex] + EasingAdjustedWeight, 0.0f, 1.0f)
128 Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& AttrDamping : CachedData.AttributeDampingValues)
130   Объявляет — const float EasingAdjustedWeight = static_cast<float>(EasingWeight) * AttrDamping.Weight;
131   Если (float* CurrentWeight = AttributeWeightsMap.Find(AttrDamping.Attribute))
133     Записывает в *CurrentWeight значение FMath::Clamp(*CurrentWeight + EasingAdjustedWeight, 0.0f, 1.0f)
135   Иначе
137     Вызывает AttributeWeightsMap.Add(AttrDamping.Attribute, FMath::Clamp(EasingAdjustedWeight, 0.0f, 1.0f))
142 Перебор — for (const TTuple<FName, float>& CurveDamping : CachedData.CurveDampingValues)
144   Объявляет — const float EasingAdjustedValue = static_cast<float>(EasingWeight) * CurveDamping.Value;
145   Если (float* CurrentValue = CurveWeightsMap.Find(CurveDamping.Key))
147     Записывает в *CurrentValue значение FMath::Clamp(*CurrentValue + EasingAdjustedValue, 0.0f, 1.0f)
149   Иначе
151     Вызывает CurveWeightsMap.Add(CurveDamping.Key, FMath::Clamp(EasingAdjustedValue, 0.0f, 1.0f))
```

<a id="sym-274192"></a>

## FMaskLayerAccumulation::BuildBlendTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 156 · function

```
TSharedPtr<FAnimNextEvaluationTask> FMaskLayerAccumulation::BuildBlendTask(float LayerWeight)
```

AST · строки 156–194

```
158 Если (AccumulationBoneWeights.IsEmpty())
160   Возвращает nullptr
165 Если (bSingleSectionFullWeight && FMath::IsNearlyEqual(LayerWeight, 1.0f, KINDA_SMALL_NUMBER) && SingleContributingMask.IsValid())
167   Возвращает MakeShared<FAnimNextBlendKeyframePerBoneWithScaleTask>( FAnimNextBlendKeyframePerBoneWithScaleTask::Make(SingleContributingMask.Get(), 1.0f))
172 Вызывает TaskCurveWeights.Empty()
173 Вызывает TaskAttributeWeights.Reset()
174 Вызывает TaskBoneWeights.Reset()
176 Цикл — for (int32 WeightIndex = 0; WeightIndex < AccumulationBoneWeights.Num(); ++WeightIndex)
178   Вызывает TaskBoneWeights.Add(1.0f - AccumulationBoneWeights[WeightIndex])
181 Перебор — for (const TTuple<UE::Anim::FAttributeId, float>& CurrentAttributeWeight : AttributeWeightsMap)
183   Вызывает TaskAttributeWeights.Add(FBlendProfileStandaloneCachedData::FMaskedAttributeWeight(CurrentAttributeWeight.Key, 1.0f - CurrentAttributeWeight.Value))
186 Перебор — for (const TTuple<FName, float>& CurrentCurveWeight : CurveWeightsMap)
188   Вызывает TaskCurveWeights.Add(UE::Anim::FCurveElement(CurrentCurveWeight.Key, 1.0f - CurrentCurveWeight.Value))
191 Возвращает MakeShared<FAnimNextBlendKeyframePerBoneWithScaleTask>( FAnimNextBlendKeyframePerBoneWithScaleTask::Make(MaskSkeleton.Get(), &TaskBoneWeights, &TaskCurveWeights, &TaskAttributeWeights, LayerWeight))
```

<a id="sym-274193"></a>

## UE::MovieScene::FGatherMaskData::FGatherMaskData

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 208 · function

```
UE::MovieScene::FGatherMaskData::FGatherMaskData(TMap<FMaskLayerKey,FMaskLayerAccumulation> * InAccumulations,UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 208–212

```
209 Инициализирует — : Accumulations(InAccumulations) , Linker(InLinker)
211 Пустое тело функции.
```

<a id="sym-274194"></a>

## UE::MovieScene::FGatherMaskData::PreTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 214 · function

```
void UE::MovieScene::FGatherMaskData::PreTask()
```

AST · строки 214–221

```
217 Перебор — for (auto& [Key, Accum] : *Accumulations)
219   Вызывает Accum.ResetAccumulation()
```

<a id="sym-274195"></a>

## UE::MovieScene::FGatherMaskData::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 223 · function

```
void UE::MovieScene::FGatherMaskData::ForEachEntity(FObjectKey BoundObjectKey,TObjectPtr<UMovieSceneAnimationMixerLayer> MixerLayer,const TInstancedStruct<FMovieSceneAnimMixerBlendProviderData> & BlendData,const double * WeightAndEasing) const
```

AST · строки 223–244

```
229 Если (!MixerLayer)
231   Завершает вызов без значения
234 Объявляет — const FMovieSceneMaskBlendProviderData* MaskData = BlendData.GetPtr<FMovieSceneMaskBlendProviderData>();
235 Если (!MaskData || !MaskData->BlendMask.IsValid())
237   Завершает вызов без значения
240 Объявляет — const double Weight = WeightAndEasing ? *WeightAndEasing : 1.0;
241 Объявляет — FMaskLayerKey Key{BoundObjectKey, MixerLayer};
242 Объявляет — FMaskLayerAccumulation& Accum = Accumulations->FindOrAdd(Key);
243 Вызывает Accum.AccumulateMask(MaskData->BlendMask.Get(), Weight)
```

<a id="sym-274196"></a>

## UE::MovieScene::FGatherMaskData::PostTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 246 · function

```
void UE::MovieScene::FGatherMaskData::PostTask()
```

AST · строки 246–321

```
248 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
249 Перебор — for (auto& [Key, Accum] : *Accumulations)
251   Если (!Accum.OutputEntityID)
253     Переходит к следующей итерации — continue;
256   Объявляет — FLayerBlendTaskBuilder Builder;
260   Объявляет — float MaxBoneWeight = 0.0f;
261   Перебор — for (float Damping : Accum.AccumulationBoneWeights)
263     Записывает в MaxBoneWeight значение FMath::Max(MaxBoneWeight, 1.0f - Damping)
265   Записывает в Builder.MaskMaxBoneWeight значение MaxBoneWeight
267   Если (Accum.NumContributingSections > 0)
273     Объявляет — TSharedPtr<FAnimNextBlendKeyframePerBoneWithScaleTask> Task = StaticCastSharedPtr<FAnimNextBlendKeyframePerBoneWithScaleTask>(Accum.BuildBlendTask(1.0f));
275     Если (Task)
277       Объявляет — auto* AccumulationsMap = Accumulations;
278       Объявляет — FMaskLayerKey AccumKey = Key;
279       Записывает в Builder.BuildTask значение [Task, AccumulationsMap, AccumKey](double LayerWeight) -> TSharedPtr<FAnimNextEvaluationTask> { FMaskLayerAccumulation* AccumData = AccumulationsMap->Find(AccumKey); if (!AccumData) { return Task; } const float Scale = static_cast<float>(LayerWeight); AccumData->TaskBoneWeights.Reset(); AccumData->TaskCurveWeights.Empty(); AccumData->TaskAttributeWeights.Reset(); for (int32 i = 0; i < AccumData->AccumulationBoneWeights.Num(); ++i) { AccumData->TaskBoneWeights.Add((1.0f - AccumData->AccumulationBoneWeights[i]) * Scale); } for (const TTuple<FName, float>& CurveWeight : AccumData->CurveWeightsMap) { AccumData->TaskCurveWeights.Add(UE::Anim::FCurveElement(CurveWeight.Key, (1.0f - CurveWeight.Value) * Scale)); } for (const TTuple<UE::Anim::FAttributeId, float>& AttrWeight : AccumData->AttributeWeightsMap) { AccumData->TaskAttributeWeights.Add(FBlendProfileStandaloneCachedData::FMaskedAttributeWeight( AttrWeight.Key, (1.0f - AttrWeight.Value) * Scale)); } *Task = FAnimNextBlendKeyframePerBoneWithScaleTask::Make( AccumData->MaskSkeleton.Get(), &AccumData->TaskBoneWeights, &AccumData->TaskCurveWeights, &AccumData->TaskAttributeWeights, Scale); return Task; }
318   Вызывает Linker->EntityManager.WriteComponentChecked( Accum.OutputEntityID, AnimMixerComponents->LayerBlendTask, MoveTemp(Builder))
```

<a id="sym-274197"></a>

## UE::MovieScene::FGatherMaskData::PostTask::__anona9da080c0202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 280 · function

```
TSharedPtr<FAnimNextEvaluationTask> UE::MovieScene::FGatherMaskData::PostTask::__anona9da080c0202(double LayerWeight)
```

Лямбда AST · строки 280–314

```
279 Захват лямбды — [Task, AccumulationsMap, AccumKey]
281 Объявляет — FMaskLayerAccumulation* AccumData = AccumulationsMap->Find(AccumKey);
282 Если (!AccumData)
284   Возвращает Task
287 Объявляет — const float Scale = static_cast<float>(LayerWeight);
289 Вызывает AccumData->TaskBoneWeights.Reset()
290 Вызывает AccumData->TaskCurveWeights.Empty()
291 Вызывает AccumData->TaskAttributeWeights.Reset()
293 Цикл — for (int32 i = 0; i < AccumData->AccumulationBoneWeights.Num(); ++i)
295   Вызывает AccumData->TaskBoneWeights.Add((1.0f - AccumData->AccumulationBoneWeights[i]) * Scale)
298 Перебор — for (const TTuple<FName, float>& CurveWeight : AccumData->CurveWeightsMap)
300   Вызывает AccumData->TaskCurveWeights.Add(UE::Anim::FCurveElement(CurveWeight.Key, (1.0f - CurveWeight.Value) * Scale))
303 Перебор — for (const TTuple<UE::Anim::FAttributeId, float>& AttrWeight : AccumData->AttributeWeightsMap)
305   Вызывает AccumData->TaskAttributeWeights.Add(FBlendProfileStandaloneCachedData::FMaskedAttributeWeight( AttrWeight.Key, (1.0f - AttrWeight.Value) * Scale))
309 Записывает в *Task значение FAnimNextBlendKeyframePerBoneWithScaleTask::Make( AccumData->MaskSkeleton.Get(), &AccumData->TaskBoneWeights, &AccumData->TaskCurveWeights, &AccumData->TaskAttributeWeights, Scale)
313 Возвращает Task
```

<a id="sym-274198"></a>

## UMovieSceneAnimMixerMaskSystem::UMovieSceneAnimMixerMaskSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 326 · function

```
UMovieSceneAnimMixerMaskSystem::UMovieSceneAnimMixerMaskSystem(const FObjectInitializer & ObjInit)
```

AST · строки 326–348

```
327 Инициализирует — : Super(ObjInit)
329 Объявляет — using namespace UE::MovieScene;
331 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
332 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
334 Записывает в RelevantComponent значение AnimMixerComponents->BlendProviderData
335 Записывает в Phase значение ESystemPhase::Instantiation | ESystemPhase::Scheduling
337 Если (HasAnyFlags(RF_ClassDefaultObject))
339   Вызывает DefineImplicitPrerequisite(UMovieSceneGenericBoundObjectInstantiator::StaticClass(), GetClass())
340   Вызывает DefineImplicitPrerequisite(UMovieSceneBoundSceneComponentInstantiator::StaticClass(), GetClass())
341   Вызывает DefineImplicitPrerequisite(UWeightAndEasingEvaluatorSystem::StaticClass(), GetClass())
342   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneAnimMixerSystem::StaticClass())
343   Вызывает DefineComponentConsumer(GetClass(), AnimMixerComponents->BlendProviderData)
344   Вызывает DefineComponentConsumer(GetClass(), AnimMixerComponents->MixerLayer)
345   Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->BoundObjectKey)
346   Вызывает DefineComponentProducer(GetClass(), AnimMixerComponents->LayerBlendTask)
```

<a id="sym-274199"></a>

## UMovieSceneAnimMixerMaskSystem::OnLink

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 350 · function

```
void UMovieSceneAnimMixerMaskSystem::OnLink()
```

AST · строки 350–352

```
351 Пустое тело функции.
```

<a id="sym-274200"></a>

## UMovieSceneAnimMixerMaskSystem::UpdateAccumulationLifetimes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 354 · function

```
void UMovieSceneAnimMixerMaskSystem::UpdateAccumulationLifetimes()
```

AST · строки 354–388

```
356 Объявляет — using namespace UE::MovieScene;
357 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
358 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
362 Объявляет — TSet<FMaskLayerKey> ActiveKeys;
364 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObjectKey) .Read(AnimMixerComponents->MixerLayer) .FilterAll({ AnimMixerComponents->BlendProviderData }) .FilterNone({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, [&ActiveKeys](FObjectKey BoundObjectKey, TObjectPtr<UMovieSceneAnimationMixerLayer> MixerLayer) { if (MixerLayer) { ActiveKeys.Add(FMaskLayerKey{BoundObjectKey, MixerLayer}); } } )
380 Цикл — for (auto It = Accumulations.CreateIterator(); It; ++It)
382   Если (!ActiveKeys.Contains(It.Key()) && It.Value().OutputEntityID)
384     Вызывает Linker->EntityManager.AddComponent(It.Value().OutputEntityID, BuiltInComponents->Tags.NeedsUnlink)
385     Вызывает It.RemoveCurrent()
```

<a id="sym-274201"></a>

## UMovieSceneAnimMixerMaskSystem::UpdateAccumulationLifetimes::__anona9da080c0302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 371 · function

```
UMovieSceneAnimMixerMaskSystem::UpdateAccumulationLifetimes::__anona9da080c0302(FObjectKey BoundObjectKey, TObjectPtr<UMovieSceneAnimationMixerLayer> MixerLayer)
```

Лямбда AST · строки 371–376

```
370 Захват лямбды — [&ActiveKeys]
372 Если (MixerLayer)
374   Вызывает ActiveKeys.Add(FMaskLayerKey{BoundObjectKey, MixerLayer})
```

<a id="sym-274202"></a>

## UMovieSceneAnimMixerMaskSystem::IsRelevantImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 390 · function

```
bool UMovieSceneAnimMixerMaskSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 390–395

```
392 Объявляет — using namespace UE::MovieScene;
393 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
394 Возвращает InLinker->EntityManager.ContainsAnyComponent({AnimMixerComponents->BlendProviderData})
```

<a id="sym-274203"></a>

## UMovieSceneAnimMixerMaskSystem::OnRun

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 397 · function

```
void UMovieSceneAnimMixerMaskSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 397–456

```
399 Объявляет — using namespace UE::MovieScene;
401 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
402 Если (Runner->GetCurrentPhase() != ESystemPhase::Instantiation)
404   Завершает вызов без значения
407 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
408 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
411 Вызывает UpdateAccumulationLifetimes()
415 Операция — struct FPendingOutputEntity { FMaskLayerKey Key; FObjectKey BoundObjectKey; TObjectPtr<UMovieSceneAnimationMixerLayer> MixerLayer; }
421 Объявляет — TArray<FPendingOutputEntity> PendingOutputEntities;
423 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObjectKey) .Read(AnimMixerComponents->MixerLayer) .Read(AnimMixerComponents->BlendProviderData) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, [this, &PendingOutputEntities](FObjectKey BoundObjectKey, TObjectPtr<UMovieSceneAnimationMixerLayer> MixerLayer, const TInstancedStruct<FMovieSceneAnimMixerBlendProviderData>& BlendData) { if (!MixerLayer) { return; } FMaskLayerKey Key{BoundObjectKey, MixerLayer}; if (!Accumulations.Contains(Key)) { PendingOutputEntities.Add({ Key, BoundObjectKey, MixerLayer }); } } )
444 Перебор — for (const FPendingOutputEntity& Pending : PendingOutputEntities)
446   Объявляет — FMaskLayerAccumulation& Accum = Accumulations.FindOrAdd(Pending.Key);
447   Если (!Accum.OutputEntityID)
449     Записывает в Accum.OutputEntityID значение FEntityBuilder() .Add(BuiltInComponents->BoundObjectKey, Pending.BoundObjectKey) .Add(AnimMixerComponents->MixerLayer, Pending.MixerLayer) .Add(AnimMixerComponents->LayerBlendTask, FLayerBlendTaskBuilder()) .CreateEntity(&Linker->EntityManager)
```

<a id="sym-274204"></a>

## UMovieSceneAnimMixerMaskSystem::OnRun::__anona9da080c0402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 430 · function

```
UMovieSceneAnimMixerMaskSystem::OnRun::__anona9da080c0402(FObjectKey BoundObjectKey, TObjectPtr<UMovieSceneAnimationMixerLayer> MixerLayer, const TInstancedStruct<FMovieSceneAnimMixerBlendProviderData>& BlendData)
```

Лямбда AST · строки 430–441

```
429 Захват лямбды — [this, &PendingOutputEntities]
431 Если (!MixerLayer)
433   Завершает вызов без значения
436 Объявляет — FMaskLayerKey Key{BoundObjectKey, MixerLayer};
437 Если (!Accumulations.Contains(Key))
439   Вызывает PendingOutputEntities.Add({ Key, BoundObjectKey, MixerLayer })
```

<a id="sym-274205"></a>

## UMovieSceneAnimMixerMaskSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 458 · function

```
void UMovieSceneAnimMixerMaskSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 458–472

```
460 Объявляет — using namespace UE::MovieScene;
462 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
463 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
465 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObjectKey) .Read(AnimMixerComponents->MixerLayer) .Read(AnimMixerComponents->BlendProviderData) .ReadOptional(BuiltInComponents->WeightAndEasingResult) .FilterNone({ BuiltInComponents->Tags.NeedsLink, BuiltInComponents->Tags.Ignored }) .Schedule_PerEntity<FGatherMaskData>(&Linker->EntityManager, TaskScheduler, &Accumulations, Linker)
```

<a id="sym-274206"></a>

## UMovieSceneAnimMixerMaskSystem::OnCleanTaggedGarbage

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerMaskSystem.cpp, строка 474 · function

```
void UMovieSceneAnimMixerMaskSystem::OnCleanTaggedGarbage()
```

Передаёт управление UpdateAccumulationLifetimes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает UpdateAccumulationLifetimes()
```

<a id="sym-274207"></a>

## UE::MovieScene::PassesFilter

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 114 · function

```
bool UE::MovieScene::PassesFilter(const FMovieSceneAnimMixerEntry & Entry,const FProgramBuildFilter & Filter)
```

AST · строки 114–133

```
116 Если (Filter.ExcludeSections && Filter.ExcludeSections->Contains(Entry.EntityOwner))
118   Возвращает false
120 Если (Filter.IncludeOnly && !Filter.IncludeOnly->Contains(Entry.EntityOwner))
122   Возвращает false
124 Если (Filter.MinPriority >= 0 && Entry.Priority < Filter.MinPriority)
126   Возвращает false
128 Если (Filter.MaxPriority >= 0 && Entry.Priority > Filter.MaxPriority)
130   Возвращает false
132 Возвращает true
```

<a id="sym-274208"></a>

## UE::MovieScene::BuildSpaceConversionTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 138 · function

```
TOptional<FAnimNextConvertRootMotionToWorldSpaceTask> UE::MovieScene::BuildSpaceConversionTask(const FMovieSceneAnimMixerEntry & MixerEntry,const FProgramBuildContext & Context,bool bRootComponentHasKeyedTransform)
```

AST · строки 138–297

```
143 Операция — using ESpaceConversions = FAnimNextConvertRootMotionToWorldSpaceTask::ESpaceConversions;
145 Объявляет — FTransform TransformOrigin = FTransform::Identity;
146 Объявляет — FTransform RootTransform = FTransform::Identity;
147 Объявляет — FVector RootOffsetOrigin = FVector(ForceInitToZero);
149 Объявляет — ESpaceConversions Conversion = ESpaceConversions::None;
150 Объявляет — EMovieSceneRootMotionSpace ThisRootSpace = EMovieSceneRootMotionSpace::AnimationSpace;
152 Объявляет — bool bUseAccumulatedOffset = false;
153 Объявляет — FTransform ResolvedAnimSpaceAccumulatedTransform = FTransform::Identity;
154 Объявляет — FTransform ResolvedInitialRootTransform = FTransform::Identity;
156 Если (MixerEntry.RootMotionSettings)
158   Записывает в ThisRootSpace значение MixerEntry.RootMotionSettings->RootMotionSpace
160   Объявляет — const bool bHasLocation = !MixerEntry.RootMotionSettings->RootLocation.IsZero();
161   Объявляет — const bool bHasRotation = !MixerEntry.RootMotionSettings->RootRotation.IsIdentity();
163   Объявляет — const EMovieSceneRootMotionTransformMode Mode = MixerEntry.RootMotionSettings->TransformMode;
166   Выбор ветви — switch (Mode)
168     Ветка EMovieSceneRootMotionTransformMode::Override
169       Обновляет Conversion операцией |= с ESpaceConversions::RootTransformOverride
170       Записывает в RootTransform значение FTransform( MixerEntry.RootMotionSettings->RootRotation, MixerEntry.RootMotionSettings->RootLocation)
173       Выходит из ближайшего цикла или switch — break;
175     Ветка EMovieSceneRootMotionTransformMode::Offset
176     Ветка EMovieSceneRootMotionTransformMode::AccumulatedOffset
177     Ветка EMovieSceneRootMotionTransformMode::BoneMatch
178       Если (bHasLocation || bHasRotation)
180         Обновляет Conversion операцией |= с ESpaceConversions::RootTransformOffset
181         Записывает в RootOffsetOrigin значение MixerEntry.RootMotionSettings->RootOriginLocation
182         Записывает в RootTransform значение FTransform( MixerEntry.RootMotionSettings->RootRotation, MixerEntry.RootMotionSettings->RootLocation)
186       Если (Mode == EMovieSceneRootMotionTransformMode::BoneMatch && MixerEntry.BoneMatchTransform.IsSet())
189         Обновляет Conversion операцией |= с ESpaceConversions::BoneMatchOffset
191       Выходит из ближайшего цикла или switch — break;
193     Ветка EMovieSceneRootMotionTransformMode::Asset
194     Ветка default
195       Выходит из ближайшего цикла или switch — break;
200   Объявляет — const bool bWantsCrossSectionAccumulation = Mode == EMovieSceneRootMotionTransformMode::AccumulatedOffset;
202   Объявляет — const bool bWantsLoopAccumulation = MixerEntry.RootMotionSettings->LoopMode == EMovieSceneAnimLoopMode::Accumulated && Mode != EMovieSceneRootMotionTransformMode::Override;
206   Объявляет — UMovieSceneSection* OwnerSection = Cast<UMovieSceneSection>(MixerEntry.EntityOwner.ResolveObjectPtr());
208   Если (OwnerSection && Context.Linker && MixerEntry.InstanceHandle.IsValid())
210     Если (auto* Settings = OwnerSection->FindDecoration<UMovieSceneRootMotionSettingsDecoration>())
212       Если (Settings->bInitialRootTransformValid)
214         Объявляет — const FMovieSceneContext& MovieContext = Context.Linker->GetInstanceRegistry()->GetContext(MixerEntry.InstanceHandle);
216         Записывает в ResolvedInitialRootTransform значение Settings->GetInitialRootTransformAtTime( MovieContext.GetTime(), MovieContext.GetFrameRate())
222   Если (bWantsCrossSectionAccumulation || bWantsLoopAccumulation)
224     Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = OwnerSection ? OwnerSection->GetTypedOuter<UMovieSceneAnimationMixerTrack>() : nullptr;
226     Объявляет — UMovieSceneRootMotionSection* RootMotionSection = nullptr;
227     Если (MixerTrack)
229       Если (auto* TargetDecoration = MixerTrack->FindDecoration<UMovieSceneRootMotionTargetDecoration>())
231         Записывает в RootMotionSection значение TargetDecoration->GetRootMotionSection()
235     Если (RootMotionSection && OwnerSection)
237       Объявляет — const FFrameTime SectionStart(OwnerSection->HasStartFrame() ? OwnerSection->GetInclusiveStartFrame() : FFrameNumber(0));
240       Записывает в bUseAccumulatedOffset значение RootMotionSection->HasApplicableAccumulatedEntry( SectionStart, OwnerSection, bWantsCrossSectionAccumulation)
243       Если (bUseAccumulatedOffset)
245         Объявляет — FFrameTime CurrentTime = SectionStart;
246         Если (Context.Linker && MixerEntry.InstanceHandle.IsValid())
248           Записывает в CurrentTime значение Context.Linker->GetInstanceRegistry()->GetContext(MixerEntry.InstanceHandle).GetTime()
251         Записывает в ResolvedAnimSpaceAccumulatedTransform значение RootMotionSection->GetAnimSpaceAccumulatedOffsetForSection( CurrentTime, OwnerSection, bWantsCrossSectionAccumulation)
259 Если (ThisRootSpace == EMovieSceneRootMotionSpace::AnimationSpace)
261   Обновляет Conversion операцией |= с ESpaceConversions::ComponentToActorRotation
263   Если (bRootComponentHasKeyedTransform)
265     Обновляет Conversion операцией |= с ESpaceConversions::AnimationToWorld
267   Иначе
267     Если (Context.TransformOriginSystem && Context.TransformOriginSystem->GetTransformOrigin(MixerEntry.InstanceHandle, TransformOrigin))
269       Обновляет Conversion операцией |= с ESpaceConversions::TransformOriginToWorld
272 Иначе
274   Обновляет Conversion операцией |= с ESpaceConversions::WorldSpaceComponentTransformCompensation
277 Если (Conversion != ESpaceConversions::None)
279   Объявляет — FAnimNextConvertRootMotionToWorldSpaceTask Task = FAnimNextConvertRootMotionToWorldSpaceTask::Make( Context.RootMotion, TransformOrigin, RootTransform, RootOffsetOrigin, Conversion);
283   Записывает в Task.InitialAnimRootTransform значение ResolvedInitialRootTransform
284   Записывает в Task.AnimSpaceAccumulatedTransform значение bUseAccumulatedOffset ? ResolvedAnimSpaceAccumulatedTransform : ResolvedInitialRootTransform
288   Если (EnumHasAnyFlags(Conversion, ESpaceConversions::BoneMatchOffset) && MixerEntry.BoneMatchTransform.IsSet())
290     Записывает в Task.BoneMatchTransform значение MixerEntry.BoneMatchTransform.GetValue()
293   Возвращает Task
296 Возвращает {}
```

<a id="sym-274209"></a>

## UE::MovieScene::BuildProgramFromEntries

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 326 · function

```
TSharedPtr<UE::UAF::FEvaluationProgram> UE::MovieScene::BuildProgramFromEntries(const FMovieSceneAnimMixer & Mixer,const FProgramBuildContext & Context,const FProgramBuildFilter & Filter={},TArray<FSequencerMixerPendingNotifyBatch> * OutNotifyBatches=nullptr)
```

AST · строки 326–916

```
334 Объявляет — TMap<FMovieSceneAnimMixerEntry*, double> TransitionAlphaByEntry;
338 Объявляет — TArray<FNotifyLayerInfo> NotifyLayers;
341 Объявляет — TSet<FObjectKey> IncludedSectionOwners;
342 Перебор — for (const TWeakPtr<FMovieSceneAnimMixerEntry>& WeakEntry : Mixer.WeakEntries)
344   Объявляет — TSharedPtr<FMovieSceneAnimMixerEntry> Entry = WeakEntry.Pin();
345   Если (!Entry || !Entry->EvalTask.IsValid() || Entry->bIsTransition)
347     Переходит к следующей итерации — continue;
349   Если (PassesFilter(*Entry, Filter))
352     Если (UMovieSceneAnimationMixerTrack* MixerTrack = Mixer.OwnerTrack.Get())
354       Если (MixerTrack->IsRowEvalDisabled(Entry->Priority))
356         Переходит к следующей итерации — continue;
359     Вызывает IncludedSectionOwners.Add(Entry->EntityOwner)
363 Объявляет — USceneComponent* Component = Context.Component;
364 Объявляет — AActor* Owner = Component ? Component->GetOwner() : nullptr;
365 Объявляет — USceneComponent* Root = Owner ? Owner->GetRootComponent() : nullptr;
366 Объявляет — const bool bRootComponentHasKeyedTransform = (Root && Context.RootMotionSystem && Context.RootMotionSystem->IsTransformKeyed(Root));
371 Объявляет — TSet<FObjectKey> SectionsInTransition;
373 Перебор — for (const TWeakPtr<FMovieSceneAnimMixerEntry>& WeakEntry : Mixer.WeakEntries)
375   Объявляет — TSharedPtr<FMovieSceneAnimMixerEntry> Entry = WeakEntry.Pin();
376   Если (!Entry || !Entry->bIsTransition || !Entry->EvalTask.IsValid())
378     Переходит к следующей итерации — continue;
380   Если (!PassesFilter(*Entry, Filter))
382     Переходит к следующей итерации — continue;
385   Объявляет — UMovieSceneAnimTransitionSectionBase* TransitionSection = Cast<UMovieSceneAnimTransitionSectionBase>(Entry->EntityOwner.ResolveObjectPtr());
386   Если (!TransitionSection || !TransitionSection->IsValid())
388     Переходит к следующей итерации — continue;
391   Объявляет — FObjectKey FromKey(TransitionSection->FromSection);
392   Объявляет — FObjectKey ToKey(TransitionSection->ToSection);
395   Если (!IncludedSectionOwners.Contains(FromKey) || !IncludedSectionOwners.Contains(ToKey))
397     Переходит к следующей итерации — continue;
400   Вызывает SectionsInTransition.Add(FromKey)
401   Вызывает SectionsInTransition.Add(ToKey)
403   Объявляет — TSharedPtr<FMovieSceneAnimMixerEntry> FromEntry = Mixer.FindEntryByOwner(FromKey);
404   Объявляет — TSharedPtr<FMovieSceneAnimMixerEntry> ToEntry = Mixer.FindEntryByOwner(ToKey);
410   Объявляет — auto WrapEntryTask = [&](const TSharedPtr<FMovieSceneAnimMixerEntry>& WrapEntry) -> TSharedPtr<FAnimNextEvaluationTask> { if (!WrapEntry || !WrapEntry->EvalTask.IsValid()) { return nullptr; } bool bNeedsMirror = (WrapEntry->MirrorTable != nullptr); bool bNeedsExtraction = WrapEntry->RootMotionSettings.IsSet(); TOptional<FAnimNextConvertRootMotionToWorldSpaceTask> SpaceTask; if (!Filter.bSkipRootMotionConversion) { SpaceTask = BuildSpaceConversionTask(*WrapEntry, Context, bRootComponentHasKeyedTransform); } if (!bNeedsMirror && !bNeedsExtraction && !SpaceTask.IsSet()) { return WrapEntry->EvalTask; } TSharedPtr<UE::UAF::FEvaluationProgram> MiniProgram = MakeShared<UE::UAF::FEvaluationProgram>(); MiniProgram->AppendTaskPtr(WrapEntry->EvalTask); if (bNeedsMirror) { TSharedPtr<FAnimNextEvaluationMirroringTask> MirrorTask = MakeShared<FAnimNextEvaluationMirroringTask>(); MirrorTask->Setup.MirrorDataTable = WrapEntry->MirrorTable; MiniProgram->AppendTaskPtr(MirrorTask); } if (bNeedsExtraction) { MiniProgram->AppendTask(FAnimNextExtractRootMotionTask::Make( WrapEntry->RootMotionSettings->RootMotionSource)); } if (Filter.CaptureAnimSpaceRoot && SpaceTask.IsSet()) { SpaceTask->CaptureAnimSpaceRoot = Filter.CaptureAnimSpaceRoot; } if (Filter.CaptureAnimSpaceAccumulated && SpaceTask.IsSet()) { SpaceTask->CaptureAnimSpaceAccumulated = Filter.CaptureAnimSpaceAccumulated; } if (SpaceTask.IsSet()) { MiniProgram->AppendTask(MoveTemp(SpaceTask.GetValue())); } TSharedPtr<FAnimNextExecuteProgramTask> WrappedTask = MakeShared<FAnimNextExecuteProgramTask>(); WrappedTask->Program = MiniProgram; return WrappedTask; };
466   Объявляет — TSharedPtr<FAnimNextEvaluationTask> FromTask = WrapEntryTask(FromEntry);
467   Объявляет — TSharedPtr<FAnimNextEvaluationTask> ToTask = WrapEntryTask(ToEntry);
469   Если (FAnimNextTransitionEvaluationTask* TransitionTask = static_cast<FAnimNextTransitionEvaluationTask*>(Entry->EvalTask.Get()))
472     Объявляет — float DeltaTime = 0.0f;
473     Если (Context.Linker && Entry->InstanceHandle.IsValid())
475       Объявляет — const FMovieSceneContext& MovieContext = Context.Linker->GetInstanceRegistry()->GetContext(Entry->InstanceHandle);
476       Объявляет — const FFrameTime FrameDelta = MovieContext.GetDelta();
477       Объявляет — const FFrameRate FrameRate = MovieContext.GetFrameRate();
478       Записывает в DeltaTime значение static_cast<float>(FrameDelta.AsDecimal() / FrameRate.AsDecimal())
481     Объявляет — double BlendWeight = Entry->CombinedWeight;
482     Вызывает TransitionTask->Update(FromTask, ToTask, BlendWeight, DeltaTime)
487   Объявляет — double TransitionAlpha = Entry->CombinedWeight;
488   Объявляет — double FromWeight = FromEntry ? FromEntry->SectionWeight : 1.0;
489   Объявляет — double ToWeight = ToEntry ? ToEntry->SectionWeight : 1.0;
490   Записывает в Entry->SectionWeight значение FMath::Lerp(FromWeight, ToWeight, TransitionAlpha)
491   Записывает в Entry->CombinedWeight значение 1.0
493   Вызывает TransitionAlphaByEntry.Add(Entry.Get(), TransitionAlpha)
499 Объявляет — TArray<TSharedPtr<FMovieSceneAnimMixerEntry>> FinalEntries;
500 Перебор — for (const TWeakPtr<FMovieSceneAnimMixerEntry>& WeakEntry : Mixer.WeakEntries)
502   Объявляет — TSharedPtr<FMovieSceneAnimMixerEntry> Entry = WeakEntry.Pin();
503   Если (!Entry || !Entry->EvalTask.IsValid())
505     Переходит к следующей итерации — continue;
507   Если (!PassesFilter(*Entry, Filter))
509     Переходит к следующей итерации — continue;
511   Если (UMovieSceneAnimationMixerTrack* MixerTrack = Mixer.OwnerTrack.Get())
513     Если (MixerTrack->IsRowEvalDisabled(Entry->Priority))
515       Переходит к следующей итерации — continue;
519   Если (!Entry->bIsTransition && SectionsInTransition.Contains(Entry->EntityOwner))
521     Переходит к следующей итерации — continue;
524   Если (Entry->bIsTransition)
526     Объявляет — UMovieSceneAnimTransitionSectionBase* TransitionSection = Cast<UMovieSceneAnimTransitionSectionBase>(Entry->EntityOwner.ResolveObjectPtr());
527     Если (!TransitionSection || !TransitionSection->IsValid())
529       Переходит к следующей итерации — continue;
531     Если (!IncludedSectionOwners.Contains(FObjectKey(TransitionSection->FromSection)) || !IncludedSectionOwners.Contains(FObjectKey(TransitionSection->ToSection)))
534       Переходит к следующей итерации — continue;
537   Вызывает FinalEntries.Add(Entry)
540 Если (FinalEntries.Num() == 0)
542   Возвращает nullptr
545 Объявляет — TSharedPtr<UE::UAF::FEvaluationProgram> Program = MakeShared<UE::UAF::FEvaluationProgram>();
549 Если (Filter.bPushImplicitReferenceBase)
551   Вызывает Program->AppendTask(FAnimNextPushReferenceKeyframeTask::MakeFromSkeleton())
554 Объявляет — const int32 NumEntries = FinalEntries.Num();
557 Объявляет — auto LookaheadComputeAccumulatedWeight = [&FinalEntries, NumEntries](int32 StartAtIndex, int32 Priority, bool bBackwardsCompat, float& OutAccumulatedWeight) -> bool { int32 NumAbsoluteBlends = 0; int32 NumSkippedBlends = 0; float AccumulatedWeight = 0.f; for (int32 NextIndex = StartAtIndex; NextIndex < NumEntries; ++NextIndex) { const TSharedPtr<FMovieSceneAnimMixerEntry>& NextEntry = FinalEntries[NextIndex]; if (!NextEntry->EvalTask.IsValid()) { continue; } if (NextEntry->Priority != Priority || NextEntry->bAdditive) { break; } const double EntryWeight = bBackwardsCompat ? NextEntry->CombinedWeight : NextEntry->EasingWeight; if (!FMath::IsNearlyEqual(AccumulatedWeight, AccumulatedWeight + EntryWeight, KINDA_SMALL_NUMBER)) { ++NumAbsoluteBlends; AccumulatedWeight += EntryWeight; } else { ++NumSkippedBlends; } } if (NumAbsoluteBlends + NumSkippedBlends > 1 && !FMath::IsNearlyZero(AccumulatedWeight, KINDA_SMALL_NUMBER)) { OutAccumulatedWeight = AccumulatedWeight; return true; } return false; };
594 Объявляет — auto AppendEntryEvaluation = [&](const TSharedPtr<FMovieSceneAnimMixerEntry>& MixerEntry) { // Pre-bake root motion entries (e.g. layered Control Rigs) read bone[0] from the // previous pose to drive their hierarchy; bake accumulated root motion into bone[0] // so they see the moved root rather than the identity left by the previous extract. // Restricted to component-space-root destinations (RootBone, Component-non-root) // since the attribute is in actor-relative space only in those modes. // Also skipped when the eval task itself populates the attribute (legacy SwapRootBone // override) - the bake's write would just be discarded. const bool bHasRootMotionOverride = MixerEntry->RootMotionSettings.IsSet() && MixerEntry->RootMotionSettings->bHasRootMotionOverride; const bool bWantsBakedBone = MixerEntry->bPreBakeRootMotion && Context.RootMotion.IsValid() && Context.RootMotion->bComponentSpaceRoot && !MixerEntry->bIsTransition && MixerEntry->MixerLayer.IsValid() && !bHasRootMotionOverride; if (bWantsBakedBone) { Program->AppendTask(FAnimNextBakeRootAttributeToBoneTask::Make(Context.RootMotion)); } Program->AppendTaskPtr(MixerEntry->EvalTask); if (MixerEntry->MirrorTable) { TSharedPtr<FAnimNextEvaluationMirroringTask> MirrorTask = MakeShared<FAnimNextEvaluationMirroringTask>(); MirrorTask->Setup.MirrorDataTable = MixerEntry->MirrorTable; Program->AppendTaskPtr(MirrorTask); } if (MixerEntry->RootMotionSettings.IsSet() && !MixerEntry->bIsTransition) { // Two reasons to skip extraction here: // (a) A legacy root motion override (SwapRootBone on the track/section) has the eval task // populate the RootTransformAttribute directly and zero the root bone, so running extract // would overwrite the correct attribute value with identity. // (b) Entries without a mixer layer are on the backwards-compat path (Animation track + // Control Rig track with the plugin enabled but no Animation Mixer track). In that // configuration, no downstream layer consumes the RootTransformAttribute, and a // subsequent pose producer like a Control Rig layer peeks the top-of-stack pose to // drive its hierarchy -- if we zero bone 0 here, the Control Rig sees an identity root // and its controls stop following the mesh. const bool bEvalTaskHandledExtraction = MixerEntry->RootMotionSettings->bHasRootMotionOverride; const bool bBackwardsCompat = !MixerEntry->MixerLayer.IsValid(); if (!bEvalTaskHandledExtraction && !bBackwardsCompat) { Program->AppendTask(FAnimNextExtractRootMotionTask::Make( MixerEntry->RootMotionSettings->RootMotionSource)); } } if (bWantsBakedBone) { Program->AppendTask(FAnimNextResetRootBoneTask::Make()); } if (!Filter.bSkipRootMotionConversion && !MixerEntry->bIsTransition && MixerEntry->RootMotionSettings.IsSet()) { TOptional<FAnimNextConvertRootMotionToWorldSpaceTask> SpaceTask = BuildSpaceConversionTask(*MixerEntry, Context, bRootComponentHasKeyedTransform); if (SpaceTask.IsSet()) { if (Filter.CaptureAnimSpaceRoot) { SpaceTask->CaptureAnimSpaceRoot = Filter.CaptureAnimSpaceRoot; } if (Filter.CaptureAnimSpaceAccumulated) { SpaceTask->CaptureAnimSpaceAccumulated = Filter.CaptureAnimSpaceAccumulated; } Program->AppendTask(MoveTemp(SpaceTask.GetValue())); } } };
674 Объявляет — auto AppendAdditive = [&](const TSharedPtr<FMovieSceneAnimMixerEntry>& MixerEntry, FNotifyLayerInfo& InNotifyLayer) { AppendEntryEvaluation(MixerEntry); Program->AppendTask(FAnimNextApplyAdditiveKeyframeTask::Make(MixerEntry->EasingWeight)); if (OutNotifyBatches) { InNotifyLayer.Contributions.Add({MixerEntry, MixerEntry->EasingWeight}); } };
685 Цикл — for (int32 Index = 0; Index < NumEntries; )
687   Объявляет — const TSharedPtr<FMovieSceneAnimMixerEntry>& PeekEntry = FinalEntries[Index];
688   Объявляет — const int32 Priority = PeekEntry->Priority;
689   Объявляет — const TWeakObjectPtr<UMovieSceneAnimationMixerLayer> Layer = PeekEntry->MixerLayer;
694   Объявляет — const bool bBackwardsCompat = !Layer.IsValid();
698   Объявляет — double LayerWeight = 1.0;
701   Объявляет — TSharedPtr<FMovieSceneAnimMixerEntry> TransitionEntry;
702   Цикл — for (int32 ScanIndex = Index; ScanIndex < NumEntries; ++ScanIndex)
704     Объявляет — const TSharedPtr<FMovieSceneAnimMixerEntry>& ScanEntry = FinalEntries[ScanIndex];
705     Если (ScanEntry->Priority != Priority)
705       Выходит из ближайшего цикла или switch — break;
706     Если (ScanEntry->bIsTransition && ScanEntry->EvalTask.IsValid())
708       Записывает в TransitionEntry значение ScanEntry
709       Выходит из ближайшего цикла или switch — break;
713   Объявляет — FNotifyLayerInfo NotifyLayer;
715   Если (TransitionEntry)
718     Вызывает AppendEntryEvaluation(TransitionEntry)
719     Записывает в LayerWeight значение TransitionEntry->SectionWeight
723     Если (OutNotifyBatches)
725       Объявляет — const double TransitionAlpha = TransitionAlphaByEntry.FindRef(TransitionEntry.Get());
727       Объявляет — UMovieSceneAnimTransitionSectionBase* TransitionSection = Cast<UMovieSceneAnimTransitionSectionBase>(TransitionEntry->EntityOwner.ResolveObjectPtr());
729       Если (TransitionSection && TransitionSection->IsValid())
731         Если (TSharedPtr<FMovieSceneAnimMixerEntry> FromEntry = Mixer.FindEntryByOwner(FObjectKey(TransitionSection->FromSection)))
733           Вызывает NotifyLayer.Contributions.Add({FromEntry, 1.0 - TransitionAlpha})
735         Если (TSharedPtr<FMovieSceneAnimMixerEntry> ToEntry = Mixer.FindEntryByOwner(FObjectKey(TransitionSection->ToSection)))
737           Вызывает NotifyLayer.Contributions.Add({ToEntry, TransitionAlpha})
743     Цикл — for ( ; Index < NumEntries; ++Index)
745       Объявляет — const TSharedPtr<FMovieSceneAnimMixerEntry>& MixerEntry = FinalEntries[Index];
746       Если (MixerEntry->Priority != Priority)
748         Выходит из ближайшего цикла или switch — break;
750       Если (MixerEntry->bAdditive && MixerEntry->EvalTask.IsValid())
752         Вызывает AppendAdditive(MixerEntry, NotifyLayer)
756   Иначе
759     Объявляет — float AccumulatedGroupWeight = 1.f;
760     Объявляет — const bool bNeedsSeparateWeightStack = LookaheadComputeAccumulatedWeight(Index, Priority, bBackwardsCompat, AccumulatedGroupWeight);
762     Объявляет — double MaxSectionWeight = 0.0;
763     Объявляет — bool bIsFirstAbsoluteBlend = true;
765     Цикл — for ( ; Index < NumEntries; ++Index)
767       Объявляет — const TSharedPtr<FMovieSceneAnimMixerEntry>& MixerEntry = FinalEntries[Index];
768       Если (MixerEntry->Priority != Priority)
770         Выходит из ближайшего цикла или switch — break;
773       Если (!MixerEntry->EvalTask.IsValid())
775         Переходит к следующей итерации — continue;
778       Если (MixerEntry->bAdditive)
781         Вызывает AppendAdditive(MixerEntry, NotifyLayer)
782         Переходит к следующей итерации — continue;
785       Объявляет — const double IntraWeight = bBackwardsCompat ? MixerEntry->CombinedWeight : MixerEntry->EasingWeight;
787       Если (bNeedsSeparateWeightStack && FMath::IsNearlyZero(IntraWeight, KINDA_SMALL_NUMBER))
789         Переходит к следующей итерации — continue;
792       Записывает в MaxSectionWeight значение FMath::Max(MaxSectionWeight, MixerEntry->SectionWeight)
794       Вызывает AppendEntryEvaluation(MixerEntry)
797       Если (bNeedsSeparateWeightStack)
799         Если (bIsFirstAbsoluteBlend)
801           Записывает в bIsFirstAbsoluteBlend значение false
802           Вызывает Program->AppendTask(FAnimNextBlendOverwriteKeyframeWithScaleTask::Make( static_cast<float>(IntraWeight / AccumulatedGroupWeight)))
805         Иначе
807           Вызывает Program->AppendTask(FMovieSceneAccumulateAbsoluteBlendTask::Make( static_cast<float>(IntraWeight / AccumulatedGroupWeight)))
814       Если (OutNotifyBatches)
816         Объявляет — const double NormalizedIntra = bNeedsSeparateWeightStack ? IntraWeight / AccumulatedGroupWeight : 1.0;
819         Вызывает NotifyLayer.Contributions.Add({MixerEntry, NormalizedIntra})
823     Если (bNeedsSeparateWeightStack)
825       Вызывает Program->AppendTask(FAnimNextNormalizeKeyframeRotationsTask())
826       Записывает в LayerWeight значение bBackwardsCompat ? 1.0 : MaxSectionWeight
828     Иначе
832       Записывает в LayerWeight значение PeekEntry->CombinedWeight
842   Если (Layer.IsValid() && Context.DecorationLayerWeightMap)
844     Если (const double* DecWeight = Context.DecorationLayerWeightMap->Find(Layer))
846       Обновляет LayerWeight операцией *= с *DecWeight
850   Объявляет — TSharedPtr<FAnimNextEvaluationTask> LayerBlendTask;
851   Если (Layer.IsValid() && Context.LayerBlendTaskMap)
853     Если (const FLayerBlendTaskBuilder* Builder = Context.LayerBlendTaskMap->Find(Layer))
855       Если (Builder->IsValid())
857         Записывает в LayerBlendTask значение Builder->Build(LayerWeight)
858         Записывает в NotifyLayer.MaskMaxBoneWeight значение Builder->MaskMaxBoneWeight
863   Если (LayerBlendTask)
865     Вызывает Program->AppendTaskPtr(LayerBlendTask)
866     Вызывает Program->AppendTask(FAnimNextNormalizeKeyframeRotationsTask())
868   Иначе
870     Вызывает Program->AppendTask(FAnimNextBlendTwoKeyframesPreserveRootMotionTask::Make(LayerWeight))
873   Если (OutNotifyBatches)
875     Записывает в NotifyLayer.LayerWeight значение LayerWeight
876     Вызывает NotifyLayers.Add(MoveTemp(NotifyLayer))
883 Если (OutNotifyBatches)
885   Объявляет — double Exposure = 1.0;
886   Цикл — for (int32 LayerIdx = NotifyLayers.Num() - 1; LayerIdx >= 0; --LayerIdx)
888     Объявляет — FNotifyLayerInfo& NotifyLayer = NotifyLayers[LayerIdx];
889     Перебор — for (FNotifyContribution& Contribution : NotifyLayer.Contributions)
891       Объявляет — TSharedPtr<FMovieSceneAnimMixerEntry>& Entry = Contribution.Entry;
892       Если (!Entry || Entry->PendingNotifies.IsEmpty())
894         Переходит к следующей итерации — continue;
897       Объявляет — const double EffectiveWeight = Contribution.IntraLayerWeight * NotifyLayer.LayerWeight * Exposure;
898       Если (EffectiveWeight > ZERO_ANIMWEIGHT_THRESH)
900         Объявляет — FSequencerMixerPendingNotifyBatch Batch;
901         Записывает в Batch.Notifies значение MoveTemp(Entry->PendingNotifies)
902         Записывает в Batch.Weight значение static_cast<float>(EffectiveWeight)
903         Вызывает OutNotifyBatches->Add(MoveTemp(Batch))
905       Иначе
907         Вызывает Entry->PendingNotifies.Reset()
911     Обновляет Exposure операцией *= с FMath::Clamp(1.0 - NotifyLayer.LayerWeight * NotifyLayer.MaskMaxBoneWeight, 0.0, 1.0)
915 Возвращает Program
```

<a id="sym-274210"></a>

## UE::MovieScene::BuildProgramFromEntries::__anone10fbf000102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 412 · function

```
TSharedPtr<FAnimNextEvaluationTask> UE::MovieScene::BuildProgramFromEntries::__anone10fbf000102(const TSharedPtr<FMovieSceneAnimMixerEntry>& WrapEntry)
```

Лямбда AST · строки 412–464

```
410 Захват лямбды — [&]
413 Если (!WrapEntry || !WrapEntry->EvalTask.IsValid())
415   Возвращает nullptr
418 Объявляет — bool bNeedsMirror = (WrapEntry->MirrorTable != nullptr);
419 Объявляет — bool bNeedsExtraction = WrapEntry->RootMotionSettings.IsSet();
420 Объявляет — TOptional<FAnimNextConvertRootMotionToWorldSpaceTask> SpaceTask;
421 Если (!Filter.bSkipRootMotionConversion)
423   Записывает в SpaceTask значение BuildSpaceConversionTask(*WrapEntry, Context, bRootComponentHasKeyedTransform)
426 Если (!bNeedsMirror && !bNeedsExtraction && !SpaceTask.IsSet())
428   Возвращает WrapEntry->EvalTask
431 Объявляет — TSharedPtr<UE::UAF::FEvaluationProgram> MiniProgram = MakeShared<UE::UAF::FEvaluationProgram>();
432 Вызывает MiniProgram->AppendTaskPtr(WrapEntry->EvalTask)
434 Если (bNeedsMirror)
436   Объявляет — TSharedPtr<FAnimNextEvaluationMirroringTask> MirrorTask = MakeShared<FAnimNextEvaluationMirroringTask>();
437   Записывает в MirrorTask->Setup.MirrorDataTable значение WrapEntry->MirrorTable
438   Вызывает MiniProgram->AppendTaskPtr(MirrorTask)
441 Если (bNeedsExtraction)
443   Вызывает MiniProgram->AppendTask(FAnimNextExtractRootMotionTask::Make( WrapEntry->RootMotionSettings->RootMotionSource))
447 Если (Filter.CaptureAnimSpaceRoot && SpaceTask.IsSet())
449   Записывает в SpaceTask->CaptureAnimSpaceRoot значение Filter.CaptureAnimSpaceRoot
451 Если (Filter.CaptureAnimSpaceAccumulated && SpaceTask.IsSet())
453   Записывает в SpaceTask->CaptureAnimSpaceAccumulated значение Filter.CaptureAnimSpaceAccumulated
456 Если (SpaceTask.IsSet())
458   Вызывает MiniProgram->AppendTask(MoveTemp(SpaceTask.GetValue()))
461 Объявляет — TSharedPtr<FAnimNextExecuteProgramTask> WrappedTask = MakeShared<FAnimNextExecuteProgramTask>();
462 Записывает в WrappedTask->Program значение MiniProgram
463 Возвращает WrappedTask
```

<a id="sym-274211"></a>

## UE::MovieScene::BuildProgramFromEntries::__anone10fbf000202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 558 · function

```
bool UE::MovieScene::BuildProgramFromEntries::__anone10fbf000202(int32 StartAtIndex, int32 Priority, bool bBackwardsCompat, float& OutAccumulatedWeight)
```

Лямбда AST · строки 558–591

```
557 Захват лямбды — [&FinalEntries, NumEntries]
559 Объявляет — int32 NumAbsoluteBlends = 0;
560 Объявляет — int32 NumSkippedBlends = 0;
561 Объявляет — float AccumulatedWeight = 0.f;
562 Цикл — for (int32 NextIndex = StartAtIndex; NextIndex < NumEntries; ++NextIndex)
564   Объявляет — const TSharedPtr<FMovieSceneAnimMixerEntry>& NextEntry = FinalEntries[NextIndex];
565   Если (!NextEntry->EvalTask.IsValid())
567     Переходит к следующей итерации — continue;
569   Если (NextEntry->Priority != Priority || NextEntry->bAdditive)
571     Выходит из ближайшего цикла или switch — break;
573   Объявляет — const double EntryWeight = bBackwardsCompat ? NextEntry->CombinedWeight : NextEntry->EasingWeight;
574   Если (!FMath::IsNearlyEqual(AccumulatedWeight, AccumulatedWeight + EntryWeight, KINDA_SMALL_NUMBER))
576     Операция — ++NumAbsoluteBlends
577     Обновляет AccumulatedWeight операцией += с EntryWeight
579   Иначе
581     Операция — ++NumSkippedBlends
585 Если (NumAbsoluteBlends + NumSkippedBlends > 1 && !FMath::IsNearlyZero(AccumulatedWeight, KINDA_SMALL_NUMBER))
587   Записывает в OutAccumulatedWeight значение AccumulatedWeight
588   Возвращает true
590 Возвращает false
```

<a id="sym-274212"></a>

## UE::MovieScene::BuildProgramFromEntries::__anone10fbf000302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 595 · function

```
UE::MovieScene::BuildProgramFromEntries::__anone10fbf000302(const TSharedPtr<FMovieSceneAnimMixerEntry>& MixerEntry)
```

Лямбда AST · строки 595–669

```
594 Захват лямбды — [&]
603 Объявляет — const bool bHasRootMotionOverride = MixerEntry->RootMotionSettings.IsSet() && MixerEntry->RootMotionSettings->bHasRootMotionOverride;
605 Объявляет — const bool bWantsBakedBone = MixerEntry->bPreBakeRootMotion && Context.RootMotion.IsValid() && Context.RootMotion->bComponentSpaceRoot && !MixerEntry->bIsTransition && MixerEntry->MixerLayer.IsValid() && !bHasRootMotionOverride;
612 Если (bWantsBakedBone)
614   Вызывает Program->AppendTask(FAnimNextBakeRootAttributeToBoneTask::Make(Context.RootMotion))
617 Вызывает Program->AppendTaskPtr(MixerEntry->EvalTask)
619 Если (MixerEntry->MirrorTable)
621   Объявляет — TSharedPtr<FAnimNextEvaluationMirroringTask> MirrorTask = MakeShared<FAnimNextEvaluationMirroringTask>();
622   Записывает в MirrorTask->Setup.MirrorDataTable значение MixerEntry->MirrorTable
623   Вызывает Program->AppendTaskPtr(MirrorTask)
626 Если (MixerEntry->RootMotionSettings.IsSet() && !MixerEntry->bIsTransition)
638   Объявляет — const bool bEvalTaskHandledExtraction = MixerEntry->RootMotionSettings->bHasRootMotionOverride;
639   Объявляет — const bool bBackwardsCompat = !MixerEntry->MixerLayer.IsValid();
640   Если (!bEvalTaskHandledExtraction && !bBackwardsCompat)
642     Вызывает Program->AppendTask(FAnimNextExtractRootMotionTask::Make( MixerEntry->RootMotionSettings->RootMotionSource))
647 Если (bWantsBakedBone)
649   Вызывает Program->AppendTask(FAnimNextResetRootBoneTask::Make())
652 Если (!Filter.bSkipRootMotionConversion && !MixerEntry->bIsTransition && MixerEntry->RootMotionSettings.IsSet())
654   Объявляет — TOptional<FAnimNextConvertRootMotionToWorldSpaceTask> SpaceTask = BuildSpaceConversionTask(*MixerEntry, Context, bRootComponentHasKeyedTransform);
656   Если (SpaceTask.IsSet())
658     Если (Filter.CaptureAnimSpaceRoot)
660       Записывает в SpaceTask->CaptureAnimSpaceRoot значение Filter.CaptureAnimSpaceRoot
662     Если (Filter.CaptureAnimSpaceAccumulated)
664       Записывает в SpaceTask->CaptureAnimSpaceAccumulated значение Filter.CaptureAnimSpaceAccumulated
666     Вызывает Program->AppendTask(MoveTemp(SpaceTask.GetValue()))
```

<a id="sym-274213"></a>

## UE::MovieScene::BuildProgramFromEntries::__anone10fbf000402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 675 · function

```
UE::MovieScene::BuildProgramFromEntries::__anone10fbf000402(const TSharedPtr<FMovieSceneAnimMixerEntry>& MixerEntry, FNotifyLayerInfo& InNotifyLayer)
```

Лямбда AST · строки 675–682

```
674 Захват лямбды — [&]
676 Вызывает AppendEntryEvaluation(MixerEntry)
677 Вызывает Program->AppendTask(FAnimNextApplyAdditiveKeyframeTask::Make(MixerEntry->EasingWeight))
678 Если (OutNotifyBatches)
680   Вызывает InNotifyLayer.Contributions.Add({MixerEntry, MixerEntry->EasingWeight})
```

<a id="sym-274214"></a>

## UE::MovieScene::FUpdateTaskEntities::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 925 · function

```
void UE::MovieScene::FUpdateTaskEntities::ForEachEntity(TSharedPtr<FAnimNextEvaluationTask> Task,TSharedPtr<FMovieSceneAnimMixerEntry> MixerEntry,const FMovieSceneRootMotionSettings * RootMotionSettings,const double * WeightAndEasings,const double * EasingResult,const double * WeightResult,const FTransform * BoneMatchTransform,const FFrameTime * OptEvalTime)
```

AST · строки 925–996

```
935 Если (MixerEntry)
937   Записывает в MixerEntry->EvalTask значение Task
941   Вызывает MixerEntry->PendingNotifies.Reset()
942   Если (Task && Task->GetStruct() == FMovieSceneSkeletalAnimationEvaluationTask::StaticStruct())
944     Объявляет — FMovieSceneSkeletalAnimationEvaluationTask* AnimTask = static_cast<FMovieSceneSkeletalAnimationEvaluationTask*>(Task.Get());
946     Записывает в MixerEntry->PendingNotifies значение MoveTemp(AnimTask->AnimationData.PendingNotifies)
949   Если (MixerEntry->bSkipPoseWeight)
951     Записывает в MixerEntry->CombinedWeight значение 1.0
952     Записывает в MixerEntry->EasingWeight значение 1.0
953     Записывает в MixerEntry->SectionWeight значение 1.0
955   Иначе
957     Объявляет — const double Combined = WeightAndEasings ? *WeightAndEasings : 1.0;
958     Записывает в MixerEntry->CombinedWeight значение Combined
959     Записывает в MixerEntry->EasingWeight значение EasingResult ? *EasingResult : Combined
960     Записывает в MixerEntry->SectionWeight значение WeightResult ? *WeightResult : 1.0
963   Если (RootMotionSettings)
965     Записывает в MixerEntry->RootMotionSettings значение *RootMotionSettings
970     Если (OptEvalTime)
972       Объявляет — FMovieSceneRootMotionSettings& Settings = *MixerEntry->RootMotionSettings;
973       Объявляет — FVector Location = Settings.RootLocation;
974       Объявляет — FRotator Rotation = Settings.RootRotation.Rotator();
975       Объявляет — const FMovieSceneDoubleChannel* const* Channels = Settings.OffsetChannels;
976       Если (Channels[0])
976         Объявляет — double Val;
976         Если (Channels[0]->Evaluate(*OptEvalTime, Val))
976           Записывает в Location.X значение Val
977       Если (Channels[1])
977         Объявляет — double Val;
977         Если (Channels[1]->Evaluate(*OptEvalTime, Val))
977           Записывает в Location.Y значение Val
978       Если (Channels[2])
978         Объявляет — double Val;
978         Если (Channels[2]->Evaluate(*OptEvalTime, Val))
978           Записывает в Location.Z значение Val
979       Если (Channels[3])
979         Объявляет — double Val;
979         Если (Channels[3]->Evaluate(*OptEvalTime, Val))
979           Записывает в Rotation.Roll значение Val
980       Если (Channels[4])
980         Объявляет — double Val;
980         Если (Channels[4]->Evaluate(*OptEvalTime, Val))
980           Записывает в Rotation.Pitch значение Val
981       Если (Channels[5])
981         Объявляет — double Val;
981         Если (Channels[5]->Evaluate(*OptEvalTime, Val))
981           Записывает в Rotation.Yaw значение Val
982       Записывает в Settings.RootLocation значение Location
983       Записывает в Settings.RootRotation значение Rotation.Quaternion()
987   Если (BoneMatchTransform)
989     Записывает в MixerEntry->BoneMatchTransform значение *BoneMatchTransform
991   Иначе
993     Вызывает MixerEntry->BoneMatchTransform.Reset()
```

<a id="sym-274215"></a>

## UE::MovieScene::FEvaluateAnimMixers::FEvaluateAnimMixers

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1014 · function

```
UE::MovieScene::FEvaluateAnimMixers::FEvaluateAnimMixers(TMap<FMovieSceneAnimMixerKey,TSharedPtr<FMovieSceneAnimMixer>> * InMixers,TMap<FObjectKey,TWeakPtr<FMovieSceneMixerRootMotionComponentData>> * InRootMotions,UMovieSceneEntitySystemLinker * InLinker,UMovieSceneAnimMixerSystem * InMixerSystem)
```

AST · строки 1014–1022

```
1015 Инициализирует — : Mixers(InMixers) , RootMotions(InRootMotions) , Linker(InLinker) , MixerSystem(InMixerSystem)
1020 Записывает в RootMotionSystem значение InLinker->FindSystem<UMovieSceneRootMotionSystem>()
1021 Записывает в TransformOriginSystem значение InLinker->FindSystem<UMovieSceneTransformOriginSystem>()
```

<a id="sym-274216"></a>

## UE::MovieScene::FEvaluateAnimMixers::PreTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1024 · function

```
void UE::MovieScene::FEvaluateAnimMixers::PreTask()
```

AST · строки 1024–1074

```
1028 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
1029 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
1030 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObjectKey) .Read(AnimMixerComponents->MixerLayer) .Read(AnimMixerComponents->LayerBlendTask) .FilterNone({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, [this](FObjectKey BoundObjectKey, TObjectPtr<UMovieSceneAnimationMixerLayer> MixerLayer, const FLayerBlendTaskBuilder& Builder) { if (MixerLayer && Builder.IsValid()) { LayerBlendBuilders.FindOrAdd(BoundObjectKey).Add(MixerLayer, Builder); } } )
1048 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObjectKey) .Read(AnimMixerComponents->MixerLayer) .Read(BuiltInComponents->WeightResult) .FilterAll({ AnimMixerComponents->Tags.LayerWeight }) .FilterNone({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, [this](FObjectKey BoundObjectKey, TObjectPtr<UMovieSceneAnimationMixerLayer> MixerLayer, double Weight) { if (MixerLayer) { DecorationLayerWeights.FindOrAdd(BoundObjectKey).Add(MixerLayer, Weight); } } )
1066 Если (HasAnyBusTarget())
1068   Вызывает EvaluateBusTargetMixers()
1070 Иначе
1072   Вызывает MixerSystem->ClearBusStorage()
```

<a id="sym-274217"></a>

## UE::MovieScene::FEvaluateAnimMixers::PreTask::__anone10fbf000502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1037 · function

```
UE::MovieScene::FEvaluateAnimMixers::PreTask::__anone10fbf000502(FObjectKey BoundObjectKey, TObjectPtr<UMovieSceneAnimationMixerLayer> MixerLayer, const FLayerBlendTaskBuilder& Builder)
```

Лямбда AST · строки 1037–1042

```
1036 Захват лямбды — [this]
1038 Если (MixerLayer && Builder.IsValid())
1040   Вызывает LayerBlendBuilders.FindOrAdd(BoundObjectKey).Add(MixerLayer, Builder)
```

<a id="sym-274218"></a>

## UE::MovieScene::FEvaluateAnimMixers::PreTask::__anone10fbf000602

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1056 · function

```
UE::MovieScene::FEvaluateAnimMixers::PreTask::__anone10fbf000602(FObjectKey BoundObjectKey, TObjectPtr<UMovieSceneAnimationMixerLayer> MixerLayer, double Weight)
```

Лямбда AST · строки 1056–1061

```
1055 Захват лямбды — [this]
1057 Если (MixerLayer)
1059   Вызывает DecorationLayerWeights.FindOrAdd(BoundObjectKey).Add(MixerLayer, Weight)
```

<a id="sym-274219"></a>

## UE::MovieScene::FEvaluateAnimMixers::HasAnyBusTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1076 · function

```
bool UE::MovieScene::FEvaluateAnimMixers::HasAnyBusTarget() const
```

AST · строки 1076–1086

```
1078 Перебор — for (const auto& MixerPair : *Mixers)
1080   Если (MixerPair.Key.Target.GetPtr<FMovieSceneAnimBusTarget>())
1082     Возвращает true
1085 Возвращает false
```

<a id="sym-274220"></a>

## UE::MovieScene::FEvaluateAnimMixers::EvaluateBusTargetMixers

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1088 · function

```
void UE::MovieScene::FEvaluateAnimMixers::EvaluateBusTargetMixers()
```

AST · строки 1088–1207

```
1090 Вызывает MixerSystem->ClearBusStorage()
1094 Объявляет — TSet<FObjectKey> ObjectsWithBusTargets;
1095 Перебор — for (const auto& MixerPair : *Mixers)
1097   Если (MixerPair.Key.Target.GetPtr<FMovieSceneAnimBusTarget>())
1099     Вызывает ObjectsWithBusTargets.Add(MixerPair.Key.BoundObjectKey)
1103 Вызывает MixerSystem->RemoveStaleBusTopologies(ObjectsWithBusTargets)
1105 Перебор — for (FObjectKey ObjKey : ObjectsWithBusTargets)
1107   Объявляет — auto& Cache = MixerSystem->GetOrCreateBusTopology(ObjKey);
1108   Если (Cache.bDirty)
1111     Объявляет — TArray<UMovieSceneAnimationMixerTrack*> ObjectTracks;
1112     Перебор — for (const auto& MixerPair : *Mixers)
1114       Если (MixerPair.Key.BoundObjectKey == ObjKey)
1116         Если (TSharedPtr<FMovieSceneAnimMixer> Mixer = MixerPair.Value)
1118           Если (Mixer->OwnerTrack.IsValid())
1120             Вызывает ObjectTracks.AddUnique(Mixer->OwnerTrack.Get())
1125     Записывает в Cache.EvalOrder значение FAnimMixerBusUtils::ComputeBusEvaluationOrder(ObjectTracks)
1126     Записывает в Cache.bDirty значение false
1130   Перебор — for (const FName& BusName : Cache.EvalOrder)
1132     Объявляет — FMovieSceneAnimMixerKey MixerKey;
1133     Записывает в MixerKey.BoundObjectKey значение ObjKey
1134     Записывает в MixerKey.Target значение TInstancedStruct<FMovieSceneAnimBusTarget>::Make(BusName)
1136     Объявляет — TSharedPtr<FMovieSceneAnimMixer> Mixer = Mixers->FindRef(MixerKey);
1137     Если (!Mixer)
1139       Переходит к следующей итерации — continue;
1142     Объявляет — USceneComponent* Component = Cast<USceneComponent>(ObjKey.ResolveObjectPtr());
1143     Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = RootMotions->FindRef(ObjKey).Pin();
1145     Объявляет — FProgramBuildContext BuildContext;
1146     Записывает в BuildContext.RootMotion значение RootMotion
1147     Записывает в BuildContext.RootMotionSystem значение RootMotionSystem
1148     Записывает в BuildContext.TransformOriginSystem значение TransformOriginSystem
1149     Записывает в BuildContext.Linker значение Linker
1150     Записывает в BuildContext.Component значение Component
1151     Записывает в BuildContext.LayerBlendTaskMap значение LayerBlendBuilders.Find(ObjKey)
1152     Записывает в BuildContext.DecorationLayerWeightMap значение DecorationLayerWeights.Find(ObjKey)
1154     Объявляет — FProgramBuildFilter BuildFilter;
1155     Записывает в BuildFilter.bPushImplicitReferenceBase значение true
1158     Вызывает Mixer->PendingNotifyBatches.Reset()
1159     Записывает в Mixer->EvaluationProgram значение BuildProgramFromEntries(*Mixer, BuildContext, BuildFilter, &Mixer->PendingNotifyBatches)
1162     Объявляет — bool bHasRootMotion = false;
1163     Если (Mixer->EvaluationProgram && RootMotion)
1165       Перебор — for (const TWeakPtr<FMovieSceneAnimMixerEntry>& WeakEntry : Mixer->WeakEntries)
1167         Если (TSharedPtr<FMovieSceneAnimMixerEntry> Entry = WeakEntry.Pin())
1169           Если (Entry->RootMotionSettings.IsSet())
1171             Записывает в bHasRootMotion значение true
1172             Выходит из ближайшего цикла или switch — break;
1174           Если (UMovieSceneAnimBusSection* BusSection = Cast<UMovieSceneAnimBusSection>(Entry->EntityOwner.ResolveObjectPtr()))
1176             Объявляет — TSharedPtr<FMovieSceneAnimBusData> BusData = MixerSystem->ReadBusData(ObjKey, BusSection->BusName);
1177             Если (BusData && BusData->bHasRootMotion)
1179               Записывает в bHasRootMotion значение true
1180               Выходит из ближайшего цикла или switch — break;
1186       Если (bHasRootMotion)
1188         Объявляет — AActor* Owner = Component ? Component->GetOwner() : nullptr;
1189         Объявляет — USceneComponent* Root = Owner ? Owner->GetRootComponent() : nullptr;
1190         Объявляет — const bool bComponentHasKeyedTransform = (Component && RootMotionSystem && RootMotionSystem->IsTransformKeyed(Component));
1191         Объявляет — const bool bRootComponentHasKeyedTransform = (Root && RootMotionSystem && RootMotionSystem->IsTransformKeyed(Root));
1192         Объявляет — FAnimNextStoreRootTransformTask StoreTask = FAnimNextStoreRootTransformTask::Make(RootMotion, bComponentHasKeyedTransform, bRootComponentHasKeyedTransform);
1193         Записывает в StoreTask.bForceRootBoneDestination значение true
1194         Вызывает Mixer->EvaluationProgram->AppendTask(MoveTemp(StoreTask))
1198     Если (Mixer->EvaluationProgram)
1200       Объявляет — TSharedPtr<FMovieSceneAnimBusData> BusData = MakeShared<FMovieSceneAnimBusData>();
1201       Записывает в BusData->Program значение Mixer->EvaluationProgram
1202       Записывает в BusData->bHasRootMotion значение bHasRootMotion
1203       Вызывает MixerSystem->StoreBusData(ObjKey, BusName, BusData)
```

<a id="sym-274221"></a>

## UE::MovieScene::FEvaluateAnimMixers::GetInstanceHandleFromMixer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1211 · function

```
FInstanceHandle UE::MovieScene::FEvaluateAnimMixers::GetInstanceHandleFromMixer(const FMovieSceneAnimMixer & Mixer)
```

AST · строки 1211–1224

```
1213 Перебор — for (const TWeakPtr<FMovieSceneAnimMixerEntry>& WeakEntry : Mixer.WeakEntries)
1215   Если (TSharedPtr<FMovieSceneAnimMixerEntry> Entry = WeakEntry.Pin())
1217     Если (Entry->InstanceHandle.IsValid())
1219       Возвращает Entry->InstanceHandle
1223 Возвращает FInstanceHandle()
```

<a id="sym-274222"></a>

## UE::MovieScene::FEvaluateAnimMixers::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1226 · function

```
void UE::MovieScene::FEvaluateAnimMixers::ForEachEntity(FObjectComponent MeshComponent,const TInstancedStruct<FMovieSceneMixedAnimationTarget> & Target,TSharedPtr<FAnimNextEvaluationTask> & MixerTask) const
```

AST · строки 1226–1415

```
1234 Если (Target.GetPtr<FMovieSceneAnimBusTarget>())
1236   Завершает вызов без значения
1239 Объявляет — TSharedPtr<FMovieSceneAnimMixer> Mixer = Mixers->FindRef(FMovieSceneAnimMixerKey({ MeshComponent.GetObject(), Target }));
1240 Если (!Mixer)
1242   Завершает вызов без значения
1245 Объявляет — USceneComponent* Component = Cast<USceneComponent>(MeshComponent.GetObject());
1246 Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = RootMotions->FindRef(MeshComponent.GetObject()).Pin();
1248 Объявляет — FProgramBuildContext BuildContext;
1249 Записывает в BuildContext.RootMotion значение RootMotion
1250 Записывает в BuildContext.RootMotionSystem значение RootMotionSystem
1251 Записывает в BuildContext.TransformOriginSystem значение TransformOriginSystem
1252 Записывает в BuildContext.Linker значение Linker
1253 Записывает в BuildContext.Component значение Component
1256 Объявляет — const TMap<TWeakObjectPtr<UMovieSceneAnimationMixerLayer>, FLayerBlendTaskBuilder>* BlendMap = LayerBlendBuilders.Find(MeshComponent.GetObject());
1258 Записывает в BuildContext.LayerBlendTaskMap значение BlendMap
1261 Записывает в BuildContext.DecorationLayerWeightMap значение DecorationLayerWeights.Find(MeshComponent.GetObject())
1264 Объявляет — FProgramBuildFilter BuildFilter;
1265 Если (const FMovieSceneMixerBakeTarget* BakeTarget = Target.GetPtr<FMovieSceneMixerBakeTarget>())
1267   Если (!BakeTarget->Filter.ExcludeSections.IsEmpty())
1269     Записывает в BuildFilter.ExcludeSections значение &BakeTarget->Filter.ExcludeSections
1271   Если (!BakeTarget->Filter.IncludeOnlySections.IsEmpty())
1273     Записывает в BuildFilter.IncludeOnly значение &BakeTarget->Filter.IncludeOnlySections
1275   Записывает в BuildFilter.MinPriority значение BakeTarget->Filter.MinPriority
1276   Записывает в BuildFilter.MaxPriority значение BakeTarget->Filter.MaxPriority
1277   Записывает в BuildFilter.bSkipRootMotionConversion значение BakeTarget->Filter.bSkipRootMotionConversion
1278   Записывает в BuildFilter.CaptureAnimSpaceRoot значение BakeTarget->Filter.CaptureAnimSpaceRoot
1279   Записывает в BuildFilter.CaptureAnimSpaceAccumulated значение BakeTarget->Filter.CaptureAnimSpaceAccumulated
1284 Вызывает Mixer->PendingNotifyBatches.Reset()
1285 Записывает в Mixer->EvaluationProgram значение BuildProgramFromEntries(*Mixer, BuildContext, BuildFilter, &Mixer->PendingNotifyBatches)
1291 Перебор — for (const TWeakPtr<FMovieSceneAnimMixerEntry>& WeakEntry : Mixer->WeakEntries)
1293   Объявляет — TSharedPtr<FMovieSceneAnimMixerEntry> Entry = WeakEntry.Pin();
1294   Если (!Entry)
1296     Переходит к следующей итерации — continue;
1298   Объявляет — UMovieSceneAnimBusSection* BusSection = Cast<UMovieSceneAnimBusSection>(Entry->EntityOwner.ResolveObjectPtr());
1299   Если (!BusSection)
1301     Переходит к следующей итерации — continue;
1303   Объявляет — FMovieSceneAnimMixerKey BusKey;
1304   Записывает в BusKey.BoundObjectKey значение MeshComponent.GetObject()
1305   Записывает в BusKey.Target значение TInstancedStruct<FMovieSceneAnimBusTarget>::Make(BusSection->BusName)
1306   Объявляет — TSharedPtr<FMovieSceneAnimMixer> BusMixer = Mixers->FindRef(BusKey);
1307   Если (!BusMixer || BusMixer->PendingNotifyBatches.IsEmpty())
1309     Переходит к следующей итерации — continue;
1311   Объявляет — const float SectionWeight = static_cast<float>(Entry->CombinedWeight);
1312   Если (SectionWeight <= ZERO_ANIMWEIGHT_THRESH)
1314     Переходит к следующей итерации — continue;
1316   Перебор — for (const FSequencerMixerPendingNotifyBatch& BusBatch : BusMixer->PendingNotifyBatches)
1318     Объявляет — const float ForwardWeight = BusBatch.Weight * SectionWeight;
1319     Если (ForwardWeight <= ZERO_ANIMWEIGHT_THRESH)
1321       Переходит к следующей итерации — continue;
1323     Объявляет — FSequencerMixerPendingNotifyBatch& Forwarded = Mixer->PendingNotifyBatches.AddDefaulted_GetRef();
1324     Записывает в Forwarded.Notifies значение BusBatch.Notifies
1325     Записывает в Forwarded.Weight значение ForwardWeight
1329 Если (RootMotion)
1335   Объявляет — bool bAnyEntryHasRootMotion = false;
1336   Перебор — for (const TWeakPtr<FMovieSceneAnimMixerEntry>& WeakEntry : Mixer->WeakEntries)
1338     Если (TSharedPtr<FMovieSceneAnimMixerEntry> Entry = WeakEntry.Pin())
1340       Если (Entry->RootMotionSettings.IsSet())
1342         Записывает в bAnyEntryHasRootMotion значение true
1343         Выходит из ближайшего цикла или switch — break;
1346       Если (UMovieSceneAnimBusSection* BusSection = Cast<UMovieSceneAnimBusSection>(Entry->EntityOwner.ResolveObjectPtr()))
1348         Объявляет — TSharedPtr<FMovieSceneAnimBusData> BusData = MixerSystem->ReadBusData(MeshComponent.GetObject(), BusSection->BusName);
1349         Если (BusData && BusData->bHasRootMotion)
1351           Записывает в bAnyEntryHasRootMotion значение true
1352           Выходит из ближайшего цикла или switch — break;
1358   Если (!bAnyEntryHasRootMotion && RootMotion->GapBehavior == EMovieSceneRootMotionGapBehavior::PersistPreviousTransform)
1361     Объявляет — UMovieSceneRootMotionSection* Section = RootMotion->WeakRootMotionSection.Get();
1362     Объявляет — FInstanceHandle EntryInstanceHandle = GetInstanceHandleFromMixer(*Mixer);
1363     Если (Section && EntryInstanceHandle.IsValid())
1365       Объявляет — const FMovieSceneContext& Context = Linker->GetInstanceRegistry()->GetContext(EntryInstanceHandle);
1366       Объявляет — FTransform GapTransform = Section->GetAccumulatedOffsetAt(Context.GetTime());
1367       Если (!GapTransform.Equals(FTransform::Identity))
1369         Если (!Mixer->EvaluationProgram)
1371           Записывает в Mixer->EvaluationProgram значение MakeShared<UE::UAF::FEvaluationProgram>()
1376         Вызывает Mixer->EvaluationProgram->AppendTask( FAnimNextSetRootTransformAttributeTask::Make(GapTransform))
1382   Если (Mixer->EvaluationProgram)
1386     Если (!Target.GetPtr<FMovieSceneMixerBakeTarget>())
1388       Объявляет — AActor* Owner = Component ? Component->GetOwner() : nullptr;
1389       Объявляет — USceneComponent* Root = Owner ? Owner->GetRootComponent() : nullptr;
1390       Объявляет — const bool bComponentHasKeyedTransform = (Component && RootMotionSystem->IsTransformKeyed(Component));
1391       Объявляет — const bool bRootComponentHasKeyedTransform = (Root && RootMotionSystem->IsTransformKeyed(Root));
1392       Объявляет — FAnimNextStoreRootTransformTask StoreTask = FAnimNextStoreRootTransformTask::Make(RootMotion, bComponentHasKeyedTransform, bRootComponentHasKeyedTransform);
1393       Если (UMovieSceneAnimMixerSystem::IsForceRootBoneDestinationScopeActive())
1395         Записывает в StoreTask.bForceRootBoneDestination значение true
1397       Вызывает Mixer->EvaluationProgram->AppendTask(MoveTemp(StoreTask))
1402 Если (Mixer->EvaluationProgram)
1404   Если (!MixerTask.IsValid())
1406     Записывает в MixerTask значение MakeShared<FAnimNextExecuteProgramTask>()
1408   Объявляет — TSharedPtr<FAnimNextExecuteProgramTask> EvalProgramTask = StaticCastSharedPtr<FAnimNextExecuteProgramTask>(MixerTask);
1409   Записывает в EvalProgramTask->Program значение Mixer->EvaluationProgram
1411 Иначе
1413   Записывает в MixerTask значение nullptr
```

<a id="sym-274223"></a>

## FAnimNextBlendTwoKeyframesPreserveRootMotionTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1419 · function

```
FAnimNextBlendTwoKeyframesPreserveRootMotionTask FAnimNextBlendTwoKeyframesPreserveRootMotionTask::Make(float InterpolationAlpha)
```

AST · строки 1419–1424

```
1421 Объявляет — FAnimNextBlendTwoKeyframesPreserveRootMotionTask Task;
1422 Записывает в Task.InterpolationAlpha значение InterpolationAlpha
1423 Возвращает Task
```

<a id="sym-274224"></a>

## FAnimNextBlendTwoKeyframesPreserveRootMotionTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1426 · function

```
void FAnimNextBlendTwoKeyframesPreserveRootMotionTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 1426–1551

```
1428 Объявляет — using namespace UE::UAF;
1429 Объявляет — using namespace UE::MovieScene;
1431 Если (VM.GetActiveNamedSet())
1434   Объявляет — TUniquePtr<FValueBundle> DiscardedCollection;
1435   Операция — (void)VM.PopValue(ATTRIBUTE_STACK_NAME, DiscardedCollection)
1436   Завершает вызов без значения
1439 Объявляет — const UE::Anim::FAttributeId RootMotionDeltaAttributeId(UE::Anim::IAnimRootMotionProvider::AttributeName, FCompactPoseBoneIndex(0));
1441 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
1443 Объявляет — TOptional<FTransform> OverrideRootTransform;
1444 Объявляет — TOptional<float> OverrideRootWeight;
1445 Объявляет — TOptional<FTransform> OverrideRootDeltaTransform;
1446 Объявляет — bool bIsAuthoritative = false;
1483 Объявляет — const TUniquePtr<FKeyframeState>* KeyframeA = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0);
1484 Объявляет — const TUniquePtr<FKeyframeState>* KeyframeB = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 1);
1485 Если (KeyframeA && KeyframeB)
1487   Объявляет — UE::Anim::FStackAttributeContainer& AttributesA = (*KeyframeA)->Attributes;
1488   Объявляет — UE::Anim::FStackAttributeContainer& AttributesB = (*KeyframeB)->Attributes;
1490   Объявляет — const FTransformAnimationAttribute* RootMotionTransformA = AttributesA.Find<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId);
1491   Объявляет — const FTransformAnimationAttribute* RootMotionDeltaA = AttributesA.Find<FTransformAnimationAttribute>(RootMotionDeltaAttributeId);
1492   Объявляет — const FIntegerAnimationAttribute* RootMotionIsAuthoritativeA = AttributesA.Find<FIntegerAnimationAttribute>(AnimMixerComponents->RootTransformIsAuthoritativeAttributeId);
1494   Объявляет — const FTransformAnimationAttribute* RootMotionTransformB = AttributesB.Find<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId);
1495   Объявляет — const FTransformAnimationAttribute* RootMotionDeltaB = AttributesB.Find<FTransformAnimationAttribute>(RootMotionDeltaAttributeId);
1496   Объявляет — const FIntegerAnimationAttribute* RootMotionIsAuthoritativeB = AttributesB.Find<FIntegerAnimationAttribute>(AnimMixerComponents->RootTransformIsAuthoritativeAttributeId);
1499   Объявляет — const bool bAIsAuthoritative = RootMotionTransformA && RootMotionIsAuthoritativeA && !RootMotionIsAuthoritativeB;
1500   Объявляет — const bool bPreserveTransformA = bAIsAuthoritative || (RootMotionTransformA && !RootMotionTransformB);
1503   Объявляет — const bool bPreserveTransformB = RootMotionTransformB && RootMotionIsAuthoritativeB && !RootMotionIsAuthoritativeA;
1505   Если (bPreserveTransformA)
1507     Записывает в OverrideRootTransform значение RootMotionTransformA->Value
1509   Иначе
1509     Если (bPreserveTransformB)
1511       Записывает в OverrideRootTransform значение RootMotionTransformB->Value
1514   Если (!RootMotionDeltaA && RootMotionDeltaB)
1517     Записывает в OverrideRootDeltaTransform значение RootMotionDeltaB->Value
1520   Записывает в bIsAuthoritative значение RootMotionIsAuthoritativeA || RootMotionIsAuthoritativeB
1525 Вызывает FAnimNextBlendTwoKeyframesTask::Execute(VM)
1527 Если (OverrideRootTransform || OverrideRootDeltaTransform)
1529   Объявляет — TUniquePtr<FKeyframeState> Keyframe;
1530   Если (VM.PopValue(KEYFRAME_STACK_NAME, Keyframe) && Keyframe)
1532     Если (OverrideRootTransform)
1534       Записывает в Keyframe->Attributes.FindOrAdd<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId)->Value значение OverrideRootTransform.GetValue()
1537     Если (OverrideRootDeltaTransform)
1539       Записывает в Keyframe->Attributes.FindOrAdd<FTransformAnimationAttribute>(RootMotionDeltaAttributeId)->Value значение OverrideRootDeltaTransform.GetValue()
1542     Если (bIsAuthoritative)
1544       Записывает в Keyframe->Attributes.FindOrAdd<FIntegerAnimationAttribute>(AnimMixerComponents->RootTransformIsAuthoritativeAttributeId)->Value значение 1
1548     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(Keyframe))
```

<a id="sym-274225"></a>

## FMovieSceneAccumulateAbsoluteBlendTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1554 · function

```
FMovieSceneAccumulateAbsoluteBlendTask FMovieSceneAccumulateAbsoluteBlendTask::Make(float ScaleFactor)
```

AST · строки 1554–1560

```
1556 Объявляет — FMovieSceneAccumulateAbsoluteBlendTask Task;
1557 Записывает в Task.ScaleFactor значение ScaleFactor
1559 Возвращает Task
```

<a id="sym-274226"></a>

## FMovieSceneAccumulateAbsoluteBlendTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1562 · function

```
void FMovieSceneAccumulateAbsoluteBlendTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 1562–1611

```
1564 Объявляет — using namespace UE::UAF;
1566 Если (VM.GetActiveNamedSet())
1569   Объявляет — TUniquePtr<FValueBundle> DiscardedCollection;
1570   Операция — (void)VM.PopValue(ATTRIBUTE_STACK_NAME, DiscardedCollection)
1571   Завершает вызов без значения
1578 Объявляет — TUniquePtr<FKeyframeState> KeyframeA;
1579 Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeA))
1582   Завершает вызов без значения
1585 Объявляет — TUniquePtr<FKeyframeState> KeyframeB;
1586 Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeB))
1589   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeA))
1590   Завершает вызов без значения
1593 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
1595   Вызывает check(KeyframeA->Pose.GetNumBones() == KeyframeB->Pose.GetNumBones())
1597   Вызывает BlendAddWithScale(KeyframeB->Pose.LocalTransforms.GetView(), KeyframeA->Pose.LocalTransforms.GetConstView(), ScaleFactor)
1600 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
1602   Вызывает KeyframeB->Curves.Accumulate(KeyframeA->Curves, ScaleFactor)
1605 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
1607   Вызывает UE::Anim::Attributes::AccumulateAttributes(KeyframeA->Attributes, KeyframeB->Attributes, ScaleFactor, AAT_None)
1610 Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeB))
```

<a id="sym-274227"></a>

## UMovieSceneAnimMixerSystem::UMovieSceneAnimMixerSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1613 · function

```
UMovieSceneAnimMixerSystem::UMovieSceneAnimMixerSystem(const FObjectInitializer & ObjInit)
```

AST · строки 1613–1642

```
1614 Инициализирует — : Super(ObjInit)
1616 Объявляет — using namespace UE::MovieScene;
1618 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
1619 Записывает в RelevantComponent значение AnimMixerComponents->Task
1620 Записывает в Phase значение ESystemPhase::Instantiation | ESystemPhase::Scheduling
1621 Записывает в SystemCategories значение EEntitySystemCategory::BlenderSystems
1623 Если (HasAnyFlags(RF_ClassDefaultObject))
1625   Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
1627   Вызывает DefineImplicitPrerequisite(UMovieSceneCachePreAnimatedStateSystem::StaticClass(), GetClass())
1628   Вызывает DefineImplicitPrerequisite(UMovieSceneGenericBoundObjectInstantiator::StaticClass(), GetClass())
1629   Вызывает DefineImplicitPrerequisite(UMovieSceneBoundSceneComponentInstantiator::StaticClass(), GetClass())
1630   Вызывает DefineImplicitPrerequisite(UWeightAndEasingEvaluatorSystem::StaticClass(), GetClass())
1631   Вызывает DefineImplicitPrerequisite(UMovieSceneComponentTransformSystem::StaticClass(), GetClass())
1632   Вызывает DefineImplicitPrerequisite(UMovieSceneTransformOriginSystem::StaticClass(), GetClass())
1633   Вызывает DefineImplicitPrerequisite(UByteChannelEvaluatorSystem::StaticClass(), GetClass())
1634   Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->BoundObjectKey)
1635   Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->BoundObject)
1636   Вызывает DefineComponentConsumer(GetClass(), AnimMixerComponents->Task)
1637   Вызывает DefineComponentConsumer(GetClass(), AnimMixerComponents->Target)
1638   Вызывает DefineComponentConsumer(GetClass(), AnimMixerComponents->Priority)
1639   Вызывает DefineComponentConsumer(GetClass(), AnimMixerComponents->MirrorTable)
1640   Вызывает DefineComponentProducer(GetClass(), AnimMixerComponents->MixerTask)
```

<a id="sym-274228"></a>

## UMovieSceneAnimMixerSystem::FindRootMotion

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1644 · function

```
TSharedPtr<FMovieSceneMixerRootMotionComponentData> UMovieSceneAnimMixerSystem::FindRootMotion(FObjectKey InObject) const
```

AST · строки 1644–1671

```
1646 Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = RootMotionByObject.FindRef(InObject).Pin();
1647 Если (RootMotion)
1649   Возвращает RootMotion
1652 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InObject.ResolveObjectPtr()))
1654   Объявляет — AActor* Actor = SceneComponent ? SceneComponent->GetOwner() : nullptr;
1655   Если (!Actor || SceneComponent != Actor->GetRootComponent())
1657     Возвращает nullptr
1660   Объявляет — FObjectKey ActorKey(Actor);
1661   Цикл — for (auto It = ActorToRootMotion.CreateConstKeyIterator(ActorKey); It; ++It)
1663     Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> ThisRootMotion = It.Value().Pin();
1664     Если (ThisRootMotion && ThisRootMotion->RootDestination == EMovieSceneRootMotionDestination::Actor)
1666       Возвращает ThisRootMotion
1670 Возвращает nullptr
```

<a id="sym-274229"></a>

## UMovieSceneAnimMixerSystem::UpdateRootMotionOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1673 · function

```
void UMovieSceneAnimMixerSystem::UpdateRootMotionOffset(UObject * InObject)
```

AST · строки 1673–1692

```
1675 Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = FindRootMotion(FObjectKey(InObject));
1676 Если (!RootMotion)
1679   Если (const AActor* Actor = Cast<AActor>(InObject))
1681     Если (USceneComponent* RootComponent = Actor->GetRootComponent())
1683       Записывает в RootMotion значение FindRootMotion(FObjectKey(RootComponent))
1688 Если (RootMotion)
1690   Вызывает RootMotion->UpdateActorTransformBaseline()
```

<a id="sym-274230"></a>

## UMovieSceneAnimMixerSystem::FindMixer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1694 · function

```
TSharedPtr<FMovieSceneAnimMixer> UMovieSceneAnimMixerSystem::FindMixer(const FMovieSceneAnimMixerKey & InKey) const
```

Возвращает результат Mixers.FindRef с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1694–1697

```
1696 Возвращает Mixers.FindRef(InKey)
```

<a id="sym-274231"></a>

## UMovieSceneAnimMixerSystem::ConsumeMixerNotifyBatches

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1699 · function

```
TArray<FSequencerMixerPendingNotifyBatch> UMovieSceneAnimMixerSystem::ConsumeMixerNotifyBatches(UMovieSceneEntitySystemLinker * Linker,UObject * BoundObject,const TInstancedStruct<FMovieSceneMixedAnimationTarget> & Target)
```

AST · строки 1699–1719

```
1704 Если (!Linker)
1706   Возвращает {}
1708 Объявляет — UMovieSceneAnimMixerSystem* MixerSystem = Linker->FindSystem<UMovieSceneAnimMixerSystem>();
1709 Если (!MixerSystem)
1711   Возвращает {}
1713 Объявляет — TSharedPtr<FMovieSceneAnimMixer> Mixer = MixerSystem->FindMixer(FMovieSceneAnimMixerKey({ FObjectKey(BoundObject), Target }));
1714 Если (!Mixer)
1716   Возвращает {}
1718 Возвращает MoveTemp(Mixer->PendingNotifyBatches)
```

<a id="sym-274232"></a>

## UMovieSceneAnimMixerSystem::FindMixerLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1721 · function

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimMixerSystem::FindMixerLayer(TFunctionRef<bool (UMovieSceneAnimationMixerLayer *)> Predicate) const
```

AST · строки 1721–1744

```
1724 Перебор — for (const auto& [Key, Mixer] : Mixers)
1726   Если (!Mixer)
1728     Переходит к следующей итерации — continue;
1730   Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Mixer->OwnerTrack.Get();
1731   Если (!MixerTrack)
1733     Переходит к следующей итерации — continue;
1735   Перебор — for (UMovieSceneAnimationMixerLayer* Layer : MixerTrack->GetLayers())
1737     Если (Layer && Predicate(Layer))
1739       Возвращает Layer
1743 Возвращает nullptr
```

<a id="sym-274233"></a>

## UMovieSceneAnimMixerSystem::AssignRootMotion

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1746 · function

```
void UMovieSceneAnimMixerSystem::AssignRootMotion(FObjectKey InObject,TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion)
```

AST · строки 1746–1762

```
1748 Если (RootMotion)
1750   Вызывает RootMotionByObject.Add(InObject, RootMotion)
1751   Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(InObject.ResolveObjectPtr());
1752   Объявляет — AActor* Actor = SceneComponent ? SceneComponent->GetOwner() : nullptr;
1753   Если (Actor && !ActorToRootMotion.FindPair(Actor, RootMotion))
1755     Вызывает ActorToRootMotion.Add(Actor, RootMotion)
1758 Иначе
1760   Вызывает RootMotionByObject.Remove(InObject)
```

<a id="sym-274234"></a>

## UMovieSceneAnimMixerSystem::PreInitializeAllRootMotion

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1764 · function

```
void UMovieSceneAnimMixerSystem::PreInitializeAllRootMotion()
```

AST · строки 1764–1774

```
1766 Цикл — for (auto It = RootMotionByObject.CreateIterator(); It; ++It)
1768   Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = It.Value().Pin();
1769   Если (RootMotion)
1771     Записывает в RootMotion->bActorTransformSet значение false
```

<a id="sym-274235"></a>

## UMovieSceneAnimMixerSystem::GetOrCreateBusTopology

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1776 · function

```
UMovieSceneAnimMixerSystem::FBusTopologyCache & UMovieSceneAnimMixerSystem::GetOrCreateBusTopology(FObjectKey ObjectKey)
```

Возвращает результат BusTopologyByObject.FindOrAdd с аргументами ObjectKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1776–1779

```
1778 Возвращает BusTopologyByObject.FindOrAdd(ObjectKey)
```

<a id="sym-274236"></a>

## UMovieSceneAnimMixerSystem::PushForceRootBoneDestinationScope

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1787 · function

```
void UMovieSceneAnimMixerSystem::PushForceRootBoneDestinationScope()
```

AST · строки 1787–1791

```
1789 Вызывает check(IsInGameThread())
1790 Операция — ++UE::MovieScene::Private::GForceRootBoneDestinationScopeCount
```

<a id="sym-274237"></a>

## UMovieSceneAnimMixerSystem::PopForceRootBoneDestinationScope

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1793 · function

```
void UMovieSceneAnimMixerSystem::PopForceRootBoneDestinationScope()
```

AST · строки 1793–1798

```
1795 Вызывает check(IsInGameThread())
1796 Вызывает check(UE::MovieScene::Private::GForceRootBoneDestinationScopeCount > 0)
1797 Операция — --UE::MovieScene::Private::GForceRootBoneDestinationScopeCount
```

<a id="sym-274238"></a>

## UMovieSceneAnimMixerSystem::IsForceRootBoneDestinationScopeActive

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1800 · function

```
bool UMovieSceneAnimMixerSystem::IsForceRootBoneDestinationScopeActive()
```

Результат определяет оператор > для левого операнда UE::MovieScene::Private::GForceRootBoneDestinationScopeCount и правого операнда 0.

AST · строки 1800–1803

```
1802 Возвращает UE::MovieScene::Private::GForceRootBoneDestinationScopeCount > 0
```

<a id="sym-274239"></a>

## UMovieSceneAnimMixerSystem::RemoveStaleBusTopologies

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1805 · function

```
void UMovieSceneAnimMixerSystem::RemoveStaleBusTopologies(const TSet<FObjectKey> & ActiveObjects)
```

AST · строки 1805–1814

```
1807 Цикл — for (auto It = BusTopologyByObject.CreateIterator(); It; ++It)
1809   Если (!ActiveObjects.Contains(It.Key()))
1811     Вызывает It.RemoveCurrent()
```

<a id="sym-274240"></a>

## UMovieSceneAnimMixerSystem::InitializeAllRootMotion

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1816 · function

```
void UMovieSceneAnimMixerSystem::InitializeAllRootMotion()
```

AST · строки 1816–1826

```
1818 Цикл — for (auto It = RootMotionByObject.CreateIterator(); It; ++It)
1820   Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = It.Value().Pin();
1821   Если (RootMotion)
1823     Вызывает RootMotion->Initialize()
```

<a id="sym-274241"></a>

## UMovieSceneAnimMixerSystem::StoreBusData

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1828 · function

```
void UMovieSceneAnimMixerSystem::StoreBusData(FObjectKey BoundObject,FName BusName,TSharedPtr<FMovieSceneAnimBusData> Data)
```

AST · строки 1828–1834

```
1830 Объявляет — FMovieSceneAnimBusStorageKey Key;
1831 Записывает в Key.BoundObjectKey значение BoundObject
1832 Записывает в Key.BusName значение BusName
1833 Вызывает BusStorage.Add(Key, MoveTemp(Data))
```

<a id="sym-274242"></a>

## UMovieSceneAnimMixerSystem::ReadBusData

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1836 · function

```
TSharedPtr<FMovieSceneAnimBusData> UMovieSceneAnimMixerSystem::ReadBusData(FObjectKey BoundObject,FName BusName) const
```

AST · строки 1836–1843

```
1838 Объявляет — FMovieSceneAnimBusStorageKey Key;
1839 Записывает в Key.BoundObjectKey значение BoundObject
1840 Записывает в Key.BusName значение BusName
1841 Объявляет — const TSharedPtr<FMovieSceneAnimBusData>* Found = BusStorage.Find(Key);
1842 Возвращает Found ? *Found : nullptr
```

<a id="sym-274243"></a>

## UMovieSceneAnimMixerSystem::ClearBusStorage

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1845 · function

```
void UMovieSceneAnimMixerSystem::ClearBusStorage()
```

Передаёт управление BusStorage.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1845–1848

```
1847 Вызывает BusStorage.Reset()
```

<a id="sym-274244"></a>

## UMovieSceneAnimMixerSystem::IsRelevantImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1850 · function

```
bool UMovieSceneAnimMixerSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 1850–1853

```
1852 Возвращает Mixers.Num() != 0
```

<a id="sym-274245"></a>

## UMovieSceneAnimMixerSystem::OnLink

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1855 · function

```
void UMovieSceneAnimMixerSystem::OnLink()
```

AST · строки 1855–1869

```
1857 Записывает в RootMotionSystem значение Linker->LinkSystem<UMovieSceneRootMotionSystem>()
1858 Вызывает Linker->SystemGraph.AddReference(this, RootMotionSystem)
1865 Объявляет — UMovieSceneCachePreAnimatedStateSystem* CacheSystem = Linker->LinkSystem<UMovieSceneCachePreAnimatedStateSystem>();
1866 Вызывает Linker->SystemGraph.AddReference(this, CacheSystem)
1868 Записывает в PreFlushHandle значение Linker->Events.PreFlush.AddUObject(this, &UMovieSceneAnimMixerSystem::HandlePreFlush)
```

<a id="sym-274246"></a>

## UMovieSceneAnimMixerSystem::OnUnlink

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1871 · function

```
void UMovieSceneAnimMixerSystem::OnUnlink()
```

AST · строки 1871–1878

```
1873 Если (PreFlushHandle.IsValid() && Linker)
1875   Вызывает Linker->Events.PreFlush.Remove(PreFlushHandle)
1876   Вызывает PreFlushHandle.Reset()
```

<a id="sym-274247"></a>

## UMovieSceneAnimMixerSystem::HandlePreFlush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1880 · function

```
void UMovieSceneAnimMixerSystem::HandlePreFlush(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 1880–1948

```
1882 Объявляет — using namespace UE::MovieScene;
1884 Если (bInsidePreFlush)
1886   Завершает вызов без значения
1888 Объявляет — TGuardValue<bool> ReentrancyGuard(bInsidePreFlush, true);
1895 Если (UMovieSceneMixerBakeTargetSystem* BakeSystem = InLinker->FindSystem<UMovieSceneMixerBakeTargetSystem>())
1897   Если (BakeSystem->bBakeActive)
1899     Завершает вызов без значения
1906 Объявляет — TArray<TWeakObjectPtr<UMovieSceneAnimationMixerTrack>> DirtyTracks;
1907 Объявляет — TArray<FInstanceHandle> DirtyHandles;
1909 Перебор — for (TPair<FMovieSceneAnimMixerKey, TSharedPtr<FMovieSceneAnimMixer>>& Pair : Mixers)
1911   Если (!Pair.Value)
1913     Переходит к следующей итерации — continue;
1915   Объявляет — UMovieSceneAnimationMixerTrack* Track = Pair.Value->OwnerTrack.Get();
1916   Если (!Track || !Track->HasDirtyAccumulatedOffsetCache())
1918     Переходит к следующей итерации — continue;
1921   Перебор — for (const TWeakPtr<FMovieSceneAnimMixerEntry>& WeakEntry : Pair.Value->WeakEntries)
1923     Если (TSharedPtr<FMovieSceneAnimMixerEntry> Entry = WeakEntry.Pin())
1925       Если (Entry->InstanceHandle.IsValid())
1929         Объявляет — FInstanceHandle Handle = Entry->InstanceHandle;
1930         Объявляет — const FSequenceInstance& Instance = InLinker->GetInstanceRegistry()->GetInstance(Handle);
1931         Объявляет — FRootInstanceHandle RootHandle = Instance.GetRootInstanceHandle();
1933         Вызывает DirtyTracks.Add(Track)
1934         Вызывает DirtyHandles.Add(RootHandle)
1935         Выходит из ближайшего цикла или switch — break;
1941 Цикл — for (int32 Index = 0; Index < DirtyTracks.Num(); ++Index)
1943   Если (UMovieSceneAnimationMixerTrack* Track = DirtyTracks[Index].Get())
1945     Вызывает Track->RebuildDirtyAccumulatedOffsetCache(InLinker, DirtyHandles[Index])
```

<a id="sym-274248"></a>

## UMovieSceneAnimMixerSystem::OnRun

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1950 · function

```
void UMovieSceneAnimMixerSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 1950–2272

```
1952 Объявляет — using namespace UE::MovieScene;
1954 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
1956 Если (Runner->GetCurrentPhase() == ESystemPhase::Instantiation)
1958   Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
1959   Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
1960   Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
1964   Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObjectKey) .Write(AnimMixerComponents->MixerEntry) .FilterAll({ BuiltInComponents->Tags.NeedsUnlink, AnimMixerComponents->Task }) .Iterate_PerEntity(&Linker->EntityManager, [this](FObjectKey BoundObjectKey, TSharedPtr<FMovieSceneAnimMixerEntry>& MixerEntry) { if (MixerEntry) { if (TSharedPtr<FMovieSceneAnimMixer> Mixer = MixerEntry->WeakMixer.Pin()) { Mixer->bNeedsResort = true; } } MixerEntry = nullptr; } )
1984   Объявляет — TArray<FMovieSceneAnimMixerKey> NewMixers;
1986   Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->BoundObjectKey) .Write(AnimMixerComponents->Target) .Write(AnimMixerComponents->MixerEntry) .Read(AnimMixerComponents->Task) .Read(AnimMixerComponents->Priority) .ReadOptional(TrackComponents->SkeletalAnimation) .ReadOptional(AnimMixerComponents->RootMotionSettings) .ReadOptional(AnimMixerComponents->MirrorTable) .ReadOptional(AnimMixerComponents->EntityOwner) .ReadOptional(AnimMixerComponents->MixerLayer) .FilterAll({ BuiltInComponents->Tags.NeedsLink}) .Iterate_PerEntity( &Linker->EntityManager, [this, &NewMixers, BuiltInComponents, AnimMixerComponents] ( FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, FObjectKey BoundObjectKey, TInstancedStruct<FMovieSceneMixedAnimationTarget>& Target, TSharedPtr<FMovieSceneAnimMixerEntry>& InOutMixerEntry, TSharedPtr<FAnimNextEvaluationTask> Task, int32 Priority, const FMovieSceneSkeletalAnimationComponentData* SkelAnimData, const FMovieSceneRootMotionSettings* RootMotionSettings, const TObjectPtr<UMirrorDataTable>* OptMirrorDataTable, const FObjectKey* EntityOwner, const TObjectPtr<UMovieSceneAnimationMixerLayer>* MixerLayer) { // For new entities, we 'resolve' the animation target so if 'Automatic' is picked we choose the right one automatically. Target = ResolveAnimationTarget(BoundObjectKey, Target, SkelAnimData); FMovieSceneAnimMixerKey Key({ BoundObjectKey, Target }); TSharedPtr<FMovieSceneAnimMixer> Mixer = Mixers.FindRef(Key); if (!Mixer) { Mixer = MakeShared<FMovieSceneAnimMixer>(); Mixers.Add(Key, Mixer); NewMixers.Add(Key); } else if (Mixer->WeakEntries.Num() == 0) { NewMixers.Add(Key); } // Create a new mixer entry if necessary if (!InOutMixerEntry) { InOutMixerEntry = MakeShared<FMovieSceneAnimMixerEntry>(); } FMovieSceneAnimMixerEntry* Entry = InOutMixerEntry.Get(); Entry->InstanceHandle = InstanceHandle; Entry->EntityID = EntityID; Entry->EvalTask = Task; Entry->Priority = Priority; Entry->CombinedWeight = 0; Entry->EasingWeight = 0; Entry->SectionWeight = 1.0; Entry->MixerLayer = (MixerLayer && MixerLayer->Get()) ? *MixerLayer : nullptr; Entry->EntityOwner = EntityOwner ? *EntityOwner : FObjectKey(); if (RootMotionSettings) { Entry->RootMotionSettings = *RootMotionSettings; // If we know we'll need root motion, ensure it is set up correctly with a lifetime reference that keeps it // alive as long as this entry TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = FindRootMotion(BoundObjectKey); if (!RootMotion) { RootMotion = MakeShared<FMovieSceneMixerRootMotionComponentData>(); RootMotion->RootDestination = EMovieSceneRootMotionDestination::RootBone; RootMotion->OriginalBoundObject = Cast<USceneComponent>(BoundObjectKey.ResolveObjectPtr()); AssignRootMotion(BoundObjectKey, RootMotion); } // Overwrite the RootDestination for the root motion if we have a legacy setting. // If any actual RootDestination components exist, they will simply override this on eval switch (RootMotionSettings->LegacySwapRootBone) { case ESwapRootBone::SwapRootBone_None: break; case ESwapRootBone::SwapRootBone_Component: RootMotion->RootDestination = EMovieSceneRootMotionDestination::Component; break; case ESwapRootBone::SwapRootBone_Actor: RootMotion->RootDestination = EMovieSceneRootMotionDestination::Actor; break; } Entry->RootMotionLifetimeReference = RootMotion; } else { Entry->RootMotionLifetimeReference = nullptr; } const FComponentMask& Type = Linker->EntityManager.GetEntityType(EntityID); Entry->bAdditive = Type.Contains(BuiltInComponents->Tags.AdditiveAnimation); Entry->bSkipPoseWeight = Type.Contains(AnimMixerComponents->Tags.SkipPoseWeight); Entry->bPreBakeRootMotion = Type.Contains(AnimMixerComponents->Tags.PreBakeRootMotion); Entry->MirrorTable = OptMirrorDataTable ? *OptMirrorDataTable : nullptr; Entry->bIsTransition = Type.Contains(AnimMixerComponents->Tags.Transition); TSharedPtr<FMovieSceneAnimMixer> ExistingMixer = Entry->WeakMixer.Pin(); if (ExistingMixer) { if (ExistingMixer != Mixer) { ExistingMixer->WeakEntries.Remove(InOutMixerEntry); Entry->WeakMixer = nullptr; Mixer->WeakEntries.Emplace(InOutMixerEntry); Entry->WeakMixer = Mixer; } } else { Mixer->WeakEntries.Emplace(InOutMixerEntry); Entry->WeakMixer = Mixer; } Mixer->bNeedsResort = true; if (!Mixer->OwnerTrack.IsValid()) { if (UMovieSceneSection* Section = Cast<UMovieSceneSection>(Entry->EntityOwner.ResolveObjectPtr())) { Mixer->OwnerTrack = Section->GetTypedOuter<UMovieSceneAnimationMixerTrack>(); } } })
2122   Перебор — for (const FMovieSceneAnimMixerKey& NewMixerKey : NewMixers)
2124     Объявляет — TSharedPtr<FMovieSceneAnimMixer> NewMixer = Mixers.FindChecked(NewMixerKey);
2125     Записывает в NewMixer->MixerEntityID значение FEntityBuilder() .Add(AnimMixerComponents->MeshComponent, FObjectComponent::Weak(NewMixerKey.BoundObjectKey.ResolveObjectPtr())) .Add(AnimMixerComponents->Target, NewMixerKey.Target) .Add(AnimMixerComponents->MixerTask, nullptr) .AddTag(BuiltInComponents->Tags.RestoreState) // TODO: For now we always restore state on the mixer when it gets unlinked. .CreateEntity(&Linker->EntityManager)
2133   Объявляет — auto SortPredicate = [](const TWeakPtr<FMovieSceneAnimMixerEntry>& A, const TWeakPtr<FMovieSceneAnimMixerEntry>& B) { return *A.Pin() < *B.Pin(); };
2140   Цикл — for (auto It = Mixers.CreateIterator(); It; ++It)
2142     Объявляет — const FMovieSceneAnimMixerKey& MixerKey = It.Key();
2143     Объявляет — TSharedPtr<FMovieSceneAnimMixer> Mixer = It.Value();
2147     Объявляет — const bool bIsBusTarget = MixerKey.Target.GetPtr<FMovieSceneAnimBusTarget>() != nullptr;
2149     Если (Mixer->bNeedsResort)
2151       Объявляет — bool bNeedsRootMotion = false;
2154       Цикл — for (int32 Index = Mixer->WeakEntries.Num()-1; Index >= 0; --Index)
2156         Если (Mixer->WeakEntries[Index].Pin() == nullptr)
2158           Вызывает Mixer->WeakEntries.RemoveAtSwap(Index, 1, EAllowShrinking::No)
2162       Вызывает Algo::Sort(Mixer->WeakEntries, SortPredicate)
2163       Записывает в Mixer->bNeedsResort значение false
2165       Если (bIsBusTarget)
2167         Записывает в GetOrCreateBusTopology(MixerKey.BoundObjectKey).bDirty значение true
2171     Если (Mixer->WeakEntries.IsEmpty())
2173       Записывает в Mixer->EvaluationProgram значение nullptr
2175       Если (bIsBusTarget)
2177         Записывает в GetOrCreateBusTopology(MixerKey.BoundObjectKey).bDirty значение true
2180       Если (Mixer->MixerEntityID)
2182         Вызывает Linker->EntityManager.AddComponent(Mixer->MixerEntityID, BuiltInComponents->Tags.NeedsUnlink, EEntityRecursion::Full)
2183         Записывает в Mixer->MixerEntityID значение FMovieSceneEntityID()
2186       Вызывает It.RemoveCurrent()
2190   Цикл — for (auto It = RootMotionByObject.CreateIterator(); It; ++It)
2192     Если (It.Value().Pin() == nullptr)
2194       Вызывает It.RemoveCurrent()
2197   Цикл — for (auto It = ActorToRootMotion.CreateIterator(); It; ++It)
2199     Если (It.Value().Pin() == nullptr)
2201       Вызывает It.RemoveCurrent()
2207   Операция — struct FMutateTransforms : IMovieSceneConditionalEntityMutation { const TMap<FObjectKey, TWeakPtr<FMovieSceneMixerRootMotionComponentData>>* RootMotionByObject; const TMultiMap<FObjectKey, TWeakPtr<FMovieSceneMixerRootMotionComponentData>>* ActorToRootMotion; FComponentTypeID AnimMixerPoseProducer; FMutateTransforms( const TMap<FObjectKey, TWeakPtr<FMovieSceneMixerRootMotionComponentData>>* InRootMotionByObject, const TMultiMap<FObjectKey, TWeakPtr<FMovieSceneMixerRootMotionComponentData>>* InActorToRootMotion) : RootMotionByObject(InRootMotionByObject) , ActorToRootMotion(InActorToRootMotion) , AnimMixerPoseProducer(FMovieSceneTracksComponentTypes::Get()->Tags.AnimMixerPoseProducer) { } virtual void CreateMutation(FEntityManager* EntityManager, FComponentMask* InOutEntityComponentTypes) const override { if (InOutEntityComponentTypes->Contains(AnimMixerPoseProducer)) { InOutEntityComponentTypes->Remove(AnimMixerPoseProducer); } else { InOutEntityComponentTypes->Set(AnimMixerPoseProducer); } } virtual void MarkAllocation(FEntityAllocation* Allocation, TBitArray<>& OutEntitiesToMutate) const { TComponentReader<UObject*> BoundObjects = Allocation->ReadComponents(FBuiltInComponentTypes::Get()->BoundObject); const bool bAlreadyRedirectingToRoot = Allocation->HasComponent(AnimMixerPoseProducer); const int32 NumEntities = Allocation->Num(); for (int32 Index = 0; Index < NumEntities; ++Index) { USceneComponent* SceneComponent = Cast<USceneComponent>(BoundObjects[Index]); if (!SceneComponent) { continue; } bool bNeedsTracking = RootMotionByObject->Contains(SceneComponent); if (!bNeedsTracking) { if (AActor* Owner = SceneComponent->GetOwner()) { bNeedsTracking = Owner->GetRootComponent() == SceneComponent && ActorToRootMotion->Contains(Owner); } } if (bAlreadyRedirectingToRoot != bNeedsTracking) { OutEntitiesToMutate.PadToNum(Index+1, false); OutEntitiesToMutate[Index] = true; } } } }
2267   Объявляет — FMutateTransforms Mutation(&RootMotionByObject, &ActorToRootMotion);
2268   Объявляет — FEntityComponentFilter Filter;
2269   Вызывает Filter.All({ BuiltInComponents->BoundObject, TrackComponents->ComponentTransform.PropertyTag, BuiltInComponents->CustomPropertyIndex })
2270   Вызывает Linker->EntityManager.MutateConditional(Filter, Mutation)
```

<a id="sym-274249"></a>

## UMovieSceneAnimMixerSystem::OnRun::__anone10fbf000702

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 1970 · function

```
UMovieSceneAnimMixerSystem::OnRun::__anone10fbf000702(FObjectKey BoundObjectKey, TSharedPtr<FMovieSceneAnimMixerEntry>& MixerEntry)
```

Лямбда AST · строки 1970–1979

```
1969 Захват лямбды — [this]
1971 Если (MixerEntry)
1973   Если (TSharedPtr<FMovieSceneAnimMixer> Mixer = MixerEntry->WeakMixer.Pin())
1975     Записывает в Mixer->bNeedsResort значение true
1978 Записывает в MixerEntry значение nullptr
```

<a id="sym-274250"></a>

## UMovieSceneAnimMixerSystem::OnRun::__anone10fbf000802

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 2015 · function

```
UMovieSceneAnimMixerSystem::OnRun::__anone10fbf000802( FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, FObjectKey BoundObjectKey, TInstancedStruct<FMovieSceneMixedAnimationTarget>& Target, TSharedPtr<FMovieSceneAnimMixerEntry>& InOutMixerEntry, TSharedPtr<FAnimNextEvaluationTask> Task, int32 Priority, const FMovieSceneSkeletalAnimationComponentData* SkelAnimData, const FMovieSceneRootMotionSettings* RootMotionSettings, const TObjectPtr<UMirrorDataTable>* OptMirrorDataTable, const FObjectKey* EntityOwner, const TObjectPtr<UMovieSceneAnimationMixerLayer>* MixerLayer)
```

Лямбда AST · строки 2015–2118

```
2001 Захват лямбды — [this, &NewMixers, BuiltInComponents, AnimMixerComponents]
2017 Записывает в Target значение ResolveAnimationTarget(BoundObjectKey, Target, SkelAnimData)
2018 Объявляет — FMovieSceneAnimMixerKey Key({ BoundObjectKey, Target });
2019 Объявляет — TSharedPtr<FMovieSceneAnimMixer> Mixer = Mixers.FindRef(Key);
2020 Если (!Mixer)
2022   Записывает в Mixer значение MakeShared<FMovieSceneAnimMixer>()
2023   Вызывает Mixers.Add(Key, Mixer)
2024   Вызывает NewMixers.Add(Key)
2026 Иначе
2026   Если (Mixer->WeakEntries.Num() == 0)
2028     Вызывает NewMixers.Add(Key)
2032 Если (!InOutMixerEntry)
2034   Записывает в InOutMixerEntry значение MakeShared<FMovieSceneAnimMixerEntry>()
2037 Объявляет — FMovieSceneAnimMixerEntry* Entry = InOutMixerEntry.Get();
2039 Записывает в Entry->InstanceHandle значение InstanceHandle
2040 Записывает в Entry->EntityID значение EntityID
2041 Записывает в Entry->EvalTask значение Task
2042 Записывает в Entry->Priority значение Priority
2043 Записывает в Entry->CombinedWeight значение 0
2044 Записывает в Entry->EasingWeight значение 0
2045 Записывает в Entry->SectionWeight значение 1.0
2046 Записывает в Entry->MixerLayer значение (MixerLayer && MixerLayer->Get()) ? *MixerLayer : nullptr
2047 Записывает в Entry->EntityOwner значение EntityOwner ? *EntityOwner : FObjectKey()
2048 Если (RootMotionSettings)
2050   Записывает в Entry->RootMotionSettings значение *RootMotionSettings
2054   Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = FindRootMotion(BoundObjectKey);
2055   Если (!RootMotion)
2057     Записывает в RootMotion значение MakeShared<FMovieSceneMixerRootMotionComponentData>()
2059     Записывает в RootMotion->RootDestination значение EMovieSceneRootMotionDestination::RootBone
2060     Записывает в RootMotion->OriginalBoundObject значение Cast<USceneComponent>(BoundObjectKey.ResolveObjectPtr())
2061     Вызывает AssignRootMotion(BoundObjectKey, RootMotion)
2066   Выбор ветви — switch (RootMotionSettings->LegacySwapRootBone)
2068     Ветка ESwapRootBone::SwapRootBone_None
2069       Выходит из ближайшего цикла или switch — break;
2070     Ветка ESwapRootBone::SwapRootBone_Component
2071       Записывает в RootMotion->RootDestination значение EMovieSceneRootMotionDestination::Component
2072       Выходит из ближайшего цикла или switch — break;
2073     Ветка ESwapRootBone::SwapRootBone_Actor
2074       Записывает в RootMotion->RootDestination значение EMovieSceneRootMotionDestination::Actor
2075       Выходит из ближайшего цикла или switch — break;
2078   Записывает в Entry->RootMotionLifetimeReference значение RootMotion
2080 Иначе
2082   Записывает в Entry->RootMotionLifetimeReference значение nullptr
2084 Объявляет — const FComponentMask& Type = Linker->EntityManager.GetEntityType(EntityID);
2085 Записывает в Entry->bAdditive значение Type.Contains(BuiltInComponents->Tags.AdditiveAnimation)
2086 Записывает в Entry->bSkipPoseWeight значение Type.Contains(AnimMixerComponents->Tags.SkipPoseWeight)
2087 Записывает в Entry->bPreBakeRootMotion значение Type.Contains(AnimMixerComponents->Tags.PreBakeRootMotion)
2088 Записывает в Entry->MirrorTable значение OptMirrorDataTable ? *OptMirrorDataTable : nullptr
2089 Записывает в Entry->bIsTransition значение Type.Contains(AnimMixerComponents->Tags.Transition)
2091 Объявляет — TSharedPtr<FMovieSceneAnimMixer> ExistingMixer = Entry->WeakMixer.Pin();
2092 Если (ExistingMixer)
2094   Если (ExistingMixer != Mixer)
2096     Вызывает ExistingMixer->WeakEntries.Remove(InOutMixerEntry)
2097     Записывает в Entry->WeakMixer значение nullptr
2099     Вызывает Mixer->WeakEntries.Emplace(InOutMixerEntry)
2100     Записывает в Entry->WeakMixer значение Mixer
2103 Иначе
2105   Вызывает Mixer->WeakEntries.Emplace(InOutMixerEntry)
2106   Записывает в Entry->WeakMixer значение Mixer
2109 Записывает в Mixer->bNeedsResort значение true
2111 Если (!Mixer->OwnerTrack.IsValid())
2113   Если (UMovieSceneSection* Section = Cast<UMovieSceneSection>(Entry->EntityOwner.ResolveObjectPtr()))
2115     Записывает в Mixer->OwnerTrack значение Section->GetTypedOuter<UMovieSceneAnimationMixerTrack>()
```

<a id="sym-274251"></a>

## UMovieSceneAnimMixerSystem::OnRun::__anone10fbf000902

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 2134 · function

```
UMovieSceneAnimMixerSystem::OnRun::__anone10fbf000902(const TWeakPtr<FMovieSceneAnimMixerEntry>& A, const TWeakPtr<FMovieSceneAnimMixerEntry>& B)
```

Лямбда AST · строки 2134–2136

```
2133 Захват лямбды — []
2135 Возвращает *A.Pin() < *B.Pin()
```

<a id="sym-274252"></a>

## UMovieSceneAnimMixerSystem::OnRun::FMutateTransforms::FMutateTransforms

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 2214 · function

```
UMovieSceneAnimMixerSystem::OnRun::FMutateTransforms::FMutateTransforms(const TMap<FObjectKey,TWeakPtr<FMovieSceneMixerRootMotionComponentData>> * InRootMotionByObject,const TMultiMap<FObjectKey,TWeakPtr<FMovieSceneMixerRootMotionComponentData>> * InActorToRootMotion)
```

AST · строки 2214–2221

```
2217 Инициализирует — : RootMotionByObject(InRootMotionByObject) , ActorToRootMotion(InActorToRootMotion) , AnimMixerPoseProducer(FMovieSceneTracksComponentTypes::Get()->Tags.AnimMixerPoseProducer)
2220 Пустое тело функции.
```

<a id="sym-274253"></a>

## UMovieSceneAnimMixerSystem::OnRun::FMutateTransforms::CreateMutation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 2223 · function

```
void UMovieSceneAnimMixerSystem::OnRun::FMutateTransforms::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

AST · строки 2223–2233

```
2225 Если (InOutEntityComponentTypes->Contains(AnimMixerPoseProducer))
2227   Вызывает InOutEntityComponentTypes->Remove(AnimMixerPoseProducer)
2229 Иначе
2231   Вызывает InOutEntityComponentTypes->Set(AnimMixerPoseProducer)
```

<a id="sym-274254"></a>

## UMovieSceneAnimMixerSystem::OnRun::FMutateTransforms::MarkAllocation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 2234 · function

```
void UMovieSceneAnimMixerSystem::OnRun::FMutateTransforms::MarkAllocation(FEntityAllocation * Allocation,TBitArray<> & OutEntitiesToMutate) const
```

AST · строки 2234–2264

```
2236 Объявляет — TComponentReader<UObject*> BoundObjects = Allocation->ReadComponents(FBuiltInComponentTypes::Get()->BoundObject);
2237 Объявляет — const bool bAlreadyRedirectingToRoot = Allocation->HasComponent(AnimMixerPoseProducer);
2239 Объявляет — const int32 NumEntities = Allocation->Num();
2240 Цикл — for (int32 Index = 0; Index < NumEntities; ++Index)
2242   Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(BoundObjects[Index]);
2244   Если (!SceneComponent)
2246     Переходит к следующей итерации — continue;
2249   Объявляет — bool bNeedsTracking = RootMotionByObject->Contains(SceneComponent);
2250   Если (!bNeedsTracking)
2252     Если (AActor* Owner = SceneComponent->GetOwner())
2254       Записывает в bNeedsTracking значение Owner->GetRootComponent() == SceneComponent && ActorToRootMotion->Contains(Owner)
2258   Если (bAlreadyRedirectingToRoot != bNeedsTracking)
2260     Вызывает OutEntitiesToMutate.PadToNum(Index+1, false)
2261     Записывает в OutEntitiesToMutate[Index] значение true
```

<a id="sym-274255"></a>

## UMovieSceneAnimMixerSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 2274 · function

```
void UMovieSceneAnimMixerSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 2274–2308

```
2276 Объявляет — using namespace UE::MovieScene;
2278 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
2279 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
2280 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
2287 Объявляет — FTaskID UpdateTask = FEntityTaskBuilder() .Read(AnimMixerComponents->Task) .Write(AnimMixerComponents->MixerEntry) .ReadOptional(AnimMixerComponents->RootMotionSettings) .ReadOptional(BuiltInComponents->WeightAndEasingResult) .ReadOptional(BuiltInComponents->EasingResult) .ReadOptional(BuiltInComponents->WeightResult) .ReadOptional(AnimMixerComponents->BoneMatchTransform) .ReadOptional(BuiltInComponents->EvalTime) .FilterNone({BuiltInComponents->Tags.NeedsUnlink, BuiltInComponents->Tags.Ignored}) .Schedule_PerEntity<FUpdateTaskEntities>(&Linker->EntityManager, TaskScheduler);
2300 Объявляет — FTaskID MixTask = FEntityTaskBuilder() .Read(AnimMixerComponents->MeshComponent) .Read(AnimMixerComponents->Target) .Write(AnimMixerComponents->MixerTask) .FilterNone({BuiltInComponents->Tags.Ignored}) .Schedule_PerEntity<FEvaluateAnimMixers>(&Linker->EntityManager, TaskScheduler, &Mixers, &RootMotionByObject, Linker, this);
2307 Вызывает TaskScheduler->AddPrerequisite(UpdateTask, MixTask)
```

<a id="sym-274256"></a>

## UMovieSceneAnimMixerSystem::OnCleanTaggedGarbage

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 2310 · function

```
void UMovieSceneAnimMixerSystem::OnCleanTaggedGarbage()
```

AST · строки 2310–2347

```
2312 Объявляет — using namespace UE::MovieScene;
2314 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
2315 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
2317 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObjectKey) .Write(AnimMixerComponents->MixerEntry) .FilterAll({ BuiltInComponents->Tags.NeedsUnlink, AnimMixerComponents->Task }) .Iterate_PerEntity(&Linker->EntityManager, [this](FObjectKey BoundObjectKey, TSharedPtr<FMovieSceneAnimMixerEntry>& MixerEntry) { if (MixerEntry) { TSharedPtr<FMovieSceneAnimMixer> Mixer = MixerEntry->WeakMixer.Pin(); if (Mixer) { Mixer->bNeedsResort = true; } } MixerEntry = nullptr; } )
2336 Вызывает FEntityTaskBuilder() .Read(AnimMixerComponents->MeshComponent) .Read(AnimMixerComponents->Target) .FilterAll({ BuiltInComponents->Tags.NeedsUnlink, AnimMixerComponents->MixerTask }) .Iterate_PerEntity(&Linker->EntityManager, [this](FObjectComponent MeshComponent, const TInstancedStruct<FMovieSceneMixedAnimationTarget>& Target) { RootMotionByObject.Remove(MeshComponent.GetObject()); Mixers.Remove(FMovieSceneAnimMixerKey({ MeshComponent.GetObject(), Target })); } )
```

<a id="sym-274257"></a>

## UMovieSceneAnimMixerSystem::OnCleanTaggedGarbage::__anone10fbf000a02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 2323 · function

```
UMovieSceneAnimMixerSystem::OnCleanTaggedGarbage::__anone10fbf000a02(FObjectKey BoundObjectKey, TSharedPtr<FMovieSceneAnimMixerEntry>& MixerEntry)
```

Лямбда AST · строки 2323–2333

```
2322 Захват лямбды — [this]
2324 Если (MixerEntry)
2326   Объявляет — TSharedPtr<FMovieSceneAnimMixer> Mixer = MixerEntry->WeakMixer.Pin();
2327   Если (Mixer)
2329     Записывает в Mixer->bNeedsResort значение true
2332 Записывает в MixerEntry значение nullptr
```

<a id="sym-274258"></a>

## UMovieSceneAnimMixerSystem::OnCleanTaggedGarbage::__anone10fbf000b02

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 2342 · function

```
UMovieSceneAnimMixerSystem::OnCleanTaggedGarbage::__anone10fbf000b02(FObjectComponent MeshComponent, const TInstancedStruct<FMovieSceneMixedAnimationTarget>& Target)
```

Лямбда AST · строки 2342–2345

```
2341 Захват лямбды — [this]
2343 Вызывает RootMotionByObject.Remove(MeshComponent.GetObject())
2344 Вызывает Mixers.Remove(FMovieSceneAnimMixerKey({ MeshComponent.GetObject(), Target }))
```

<a id="sym-274259"></a>

## UMovieSceneAnimMixerSystem::ResolveAnimationTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimMixerSystem.cpp, строка 2349 · function

```
TInstancedStruct<FMovieSceneMixedAnimationTarget> UMovieSceneAnimMixerSystem::ResolveAnimationTarget(FObjectKey ObjectKey,const TInstancedStruct<FMovieSceneMixedAnimationTarget> & InTarget,const FMovieSceneSkeletalAnimationComponentData * SkelAnimData)
```

AST · строки 2349–2407

```
2352 Если (!InTarget.IsValid() || InTarget.GetScriptStruct() == FMovieSceneMixedAnimationTarget::StaticStruct())
2354   Если (UObject* Object = ObjectKey.ResolveObjectPtr())
2356     Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Object);
2357     Объявляет — UUAFComponent* AnimNextComponent = nullptr;
2358     Если (!SkeletalMeshComponent)
2360       Если (AActor* Actor = Cast<AActor>(Object))
2362         Записывает в SkeletalMeshComponent значение Actor->FindComponentByClass<USkeletalMeshComponent>()
2363         Записывает в AnimNextComponent значение SkeletalMeshComponent->GetOwner()->FindComponentByClass<UUAFComponent>()
2366     Иначе
2368       Записывает в AnimNextComponent значение SkeletalMeshComponent->GetOwner()->FindComponentByClass<UUAFComponent>()
2371     Если (AnimNextComponent != nullptr && (!SkeletalMeshComponent || !SkeletalMeshComponent->bEnableAnimation))
2374       Возвращает TInstancedStruct<FMovieSceneAnimNextInjectionTarget>::Make()
2376     Иначе
2376       Если (SkeletalMeshComponent)
2379         Объявляет — const bool bForceCustomMode = SkelAnimData != nullptr && SkelAnimData->Section && SkelAnimData->Section->Params.bForceCustomMode;
2381         Если (!bForceCustomMode)
2383           Если (UAnimInstance* AnimInstance = SkeletalMeshComponent->GetAnimInstance())
2385             Если (const FAnimSubsystem_SequencerMixer* MixerSubsystem = AnimInstance->FindSubsystem<FAnimSubsystem_SequencerMixer>())
2387               Объявляет — FName BlueprintNodeName = FAnimNode_SequencerMixerTarget::DefaultTargetName;
2390               Если (SkelAnimData != nullptr && SkelAnimData->Section && !SkelAnimData->Section->Params.SlotName.IsNone())
2392                 Записывает в BlueprintNodeName значение SkelAnimData->Section->Params.SlotName
2396               Возвращает TInstancedStruct<FMovieSceneAnimBlueprintTarget>::Make((FMovieSceneAnimBlueprintTarget(BlueprintNodeName)))
2402         Возвращает TInstancedStruct<FMovieSceneAnimInstanceTarget>::Make()
2406 Возвращает InTarget
```

<a id="sym-274260"></a>

## UE::MovieScene::FPreAnimatedAnimNextMixedSkeletalAnimationTraits::RestorePreAnimatedValue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 75 · function

```
void UE::MovieScene::FPreAnimatedAnimNextMixedSkeletalAnimationTraits::RestorePreAnimatedValue(const KeyType & ObjectAndInjectionSite,StorageType & InOutCachedValue,const FRestoreStateParams & Params)
```

AST · строки 75–108

```
78 Если (InOutCachedValue.InjectionHandle.IsValid())
80   Если (InOutCachedValue.System)
82     Вызывает InOutCachedValue.System->CurrentTargets.RemoveAll([&InOutCachedValue](const FMovieSceneAnimNextTargetData& TargetData) { return TargetData.InjectionRequestHandle == InOutCachedValue.InjectionHandle;})
84   Вызывает UE::UAF::FInjectionUtils::Uninject(InOutCachedValue.InjectionHandle)
87 Если (InOutCachedValue.bModuleReplaced)
89   Если (UUAFComponent* AnimNextComponent = Cast<UUAFComponent>(ObjectAndInjectionSite.Key.ResolveObjectPtr()))
94     Вызывает FAnimMixerUtils::UnregisterUAFSystem(AnimNextComponent)
95     Вызывает FAnimMixerUtils::SetUAFComponentModule(AnimNextComponent, InOutCachedValue.PreAnimatedModule.Get())
96     Вызывает FAnimMixerUtils::RegisterUAFSystem(AnimNextComponent)
101 Если (!InOutCachedValue.bAnimNextModuleEnabled)
103   Если (UUAFComponent* AnimNextComponent = Cast<UUAFComponent>(ObjectAndInjectionSite.Key.ResolveObjectPtr()))
105     Вызывает AnimNextComponent->SetActive(false)
```

<a id="sym-274261"></a>

## UE::MovieScene::FPreAnimatedAnimNextMixedSkeletalAnimationTraits::RestorePreAnimatedValue::__anonc773dfc10102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 82 · function

```
UE::MovieScene::FPreAnimatedAnimNextMixedSkeletalAnimationTraits::RestorePreAnimatedValue::__anonc773dfc10102(const FMovieSceneAnimNextTargetData& TargetData)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [&InOutCachedValue]
82 Возвращает TargetData.InjectionRequestHandle == InOutCachedValue.InjectionHandle
```

<a id="sym-274262"></a>

## UE::MovieScene::FPreAnimatedSkelMeshComponentTraits::CachePreAnimatedValue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 115 · function

```
StorageType UE::MovieScene::FPreAnimatedSkelMeshComponentTraits::CachePreAnimatedValue(const KeyType & Object)
```

AST с фрагментами · строки 115–128

```
117 Объявляет — USkeletalMeshComponent* SkelMeshComp = CastChecked<USkeletalMeshComponent>(Object.ResolveObjectPtr());
119 Объявляет — StorageType State;
120 Вызывает State.SaveState(SkelMeshComp)
121 Если (FPrimitiveSceneProxy* Proxy = SkelMeshComp->GetSceneProxy())
123   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Proxy->SetCanSkipRedundantTransformUpdates(false);
125   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
127 Возвращает State
```

<a id="sym-274263"></a>

## UE::MovieScene::FPreAnimatedSkelMeshComponentTraits::RestorePreAnimatedValue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 130 · function

```
void UE::MovieScene::FPreAnimatedSkelMeshComponentTraits::RestorePreAnimatedValue(const KeyType & Object,StorageType & InOutCachedValue,const FRestoreStateParams & Params)
```

AST с фрагментами · строки 130–143

```
132 Объявляет — USkeletalMeshComponent* SkelMeshComp = Cast<USkeletalMeshComponent>(Object.ResolveObjectPtr());
133 Если (SkelMeshComp != nullptr && SkelMeshComp->GetSceneProxy())
135   Если (FPrimitiveSceneProxy* Proxy = SkelMeshComp->GetSceneProxy())
137     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Proxy->SetCanSkipRedundantTransformUpdates(true);
139     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
141   Вызывает InOutCachedValue.RestoreState()
```

<a id="sym-274264"></a>

## UE::MovieScene::FPreAnimatedAnimNextMixedSkeletalAnimationStorage::BeginTrackingEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 151 · function

```
void UE::MovieScene::FPreAnimatedAnimNextMixedSkeletalAnimationStorage::BeginTrackingEntity(FMovieSceneEntityID EntityID,bool bWantsRestoreState,FRootInstanceHandle RootInstanceHandle,UUAFComponent * Component,FAnimNextVariableReference InjectionSite)
```

AST · строки 151–167

```
153 Если (!this->ParentExtension->IsCapturingGlobalState() && !bWantsRestoreState)
155   Завершает вызов без значения
158 Объявляет — FPreAnimatedEntityCaptureSource* EntityMetaData = this->ParentExtension->GetOrCreateEntityMetaData();
160 Объявляет — KeyType Key{ Component, InjectionSite };
162 Объявляет — FPreAnimatedStorageIndex StorageIndex = this->GetOrCreateStorageIndex(Key);
163 Объявляет — FPreAnimatedStorageGroupHandle GroupHandle = this->Traits.MakeGroup(Component);
164 Объявляет — FPreAnimatedStateEntry Entry { GroupHandle, FPreAnimatedStateCachedValueHandle{ this->StorageID, StorageIndex } };
166 Вызывает EntityMetaData->BeginTrackingEntity(Entry, EntityID, RootInstanceHandle, bWantsRestoreState)
```

<a id="sym-274265"></a>

## UE::MovieScene::FPreAnimatedAnimNextMixedSkeletalAnimationStorage::CachePreAnimatedValue

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 170 · function

```
void UE::MovieScene::FPreAnimatedAnimNextMixedSkeletalAnimationStorage::CachePreAnimatedValue(UUAFComponent * Component,FAnimNextVariableReference InjectionSite,OnCacheValue && CacheCallback)
```

AST · строки 170–191

```
172 Объявляет — EPreAnimatedCaptureSourceTracking TrackingMode = EPreAnimatedCaptureSourceTracking::CacheIfTracked;
174 Если (this->ShouldTrackCaptureSource(TrackingMode, Component, InjectionSite))
176   Объявляет — KeyType Key{ Component, InjectionSite };
178   Объявляет — FPreAnimatedStorageIndex StorageIndex = this->GetOrCreateStorageIndex(Key);
179   Объявляет — FPreAnimatedStorageGroupHandle GroupHandle = this->Traits.MakeGroup(Component);
180   Объявляет — FPreAnimatedStateEntry Entry { GroupHandle, FPreAnimatedStateCachedValueHandle{ this->StorageID, StorageIndex } };
182   Вызывает this->TrackCaptureSource(Entry, TrackingMode)
184   Объявляет — EPreAnimatedStorageRequirement StorageRequirement = this->ParentExtension->GetStorageRequirement(Entry);
185   Если (!this->IsStorageRequirementSatisfied(StorageIndex, StorageRequirement))
187     Объявляет — StorageType NewValue = CacheCallback(Component);
188     Вызывает this->AssignPreAnimatedValue(StorageIndex, StorageRequirement, MoveTemp(NewValue))
```

<a id="sym-274266"></a>

## UE::MovieScene::FEvaluateAnimNextTasks::FEvaluateAnimNextTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 216 · function

```
UE::MovieScene::FEvaluateAnimNextTasks::FEvaluateAnimNextTasks(UMovieSceneEntitySystemLinker * InLinker,UMovieSceneAnimNextTargetSystem * InSystem)
```

AST · строки 216–222

```
217 Инициализирует — : Linker(InLinker) , System(InSystem)
220 Записывает в PreAnimatedStorage значение InLinker->PreAnimatedState.GetOrCreateStorage<FPreAnimatedAnimNextMixedSkeletalAnimationStorage>()
221 Записывает в PreAnimatedSkelMeshCompStorage значение InLinker->PreAnimatedState.GetOrCreateStorage<FPreAnimatedSkelMeshComponentStorage>()
```

<a id="sym-274267"></a>

## UE::MovieScene::FEvaluateAnimNextTasks::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 224 · function

```
void UE::MovieScene::FEvaluateAnimNextTasks::ForEachEntity(FMovieSceneEntityID EntityID,FObjectComponent ObjectComponent,const TInstancedStruct<FMovieSceneMixedAnimationTarget> & Target,TSharedPtr<FAnimNextEvaluationTask> MixerTask) const
```

AST с фрагментами · строки 224–334

```
233 Объявляет — const FMovieSceneAnimNextInjectionTarget* InjectionTarget = Target.GetPtr<FMovieSceneAnimNextInjectionTarget>();
234 Если (!InjectionTarget)
236   Завершает вызов без значения
242 Объявляет — UObject* BoundMesh = ObjectComponent.GetObject();
243 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(BoundMesh);
244 Объявляет — UUAFComponent* AnimNextComponent = Cast<UUAFComponent>(BoundMesh);
245 Объявляет — bool bModuleReplaced = false;
247 Если (!AnimNextComponent)
249   Объявляет — AActor* Actor = nullptr;
251   Если (UActorComponent* ActorComponent = Cast<UActorComponent>(BoundMesh))
253     Записывает в Actor значение ActorComponent->GetOwner()
255   Иначе
257     Записывает в Actor значение Cast<AActor>(ObjectComponent.GetObject())
260   Если (Actor)
262     Записывает в AnimNextComponent значение Actor->FindComponentByClass<UUAFComponent>()
266 Если (AnimNextComponent)
268   Объявляет — TStrongObjectPtr<const UUAFSystem> PreAnimatedModule = TStrongObjectPtr<const UUAFSystem>(FAnimMixerUtils::GetUAFModule(AnimNextComponent));
269   Если (!FAnimMixerUtils::IsUAFModuleValid(AnimNextComponent))
271     Объявляет — const UMovieSceneAnimMixerSettings* AnimMixerSettings = GetDefault<UMovieSceneAnimMixerSettings>();
273     Вызывает FAnimMixerUtils::UnregisterUAFSystem(AnimNextComponent)
274     Вызывает FAnimMixerUtils::SetUAFComponentModule(AnimNextComponent, AnimMixerSettings->DefaultUAFModule.LoadSynchronous())
275     Вызывает FAnimMixerUtils::RegisterUAFSystem(AnimNextComponent)
277     Записывает в bModuleReplaced значение true
279   Объявляет — UE::UAF::FInjectionSite InjectionSite(InjectionTarget->InjectionSite);
280   Если (InjectionSite.DesiredSite.IsNone())
282     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InjectionSite.DesiredSite = FAnimNextVariableReference(GSequencerDefaultAnimNextInjectionSite);
284     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InjectionSite.bUseModuleFallback = true;
289   Объявляет — FMovieSceneAnimNextTargetData* TargetData = System->CurrentTargets.FindByPredicate([AnimNextComponent, InjectionSite](const FMovieSceneAnimNextTargetData& Data) { return Data.AnimNextComponent == AnimNextComponent && Data.InjectionSite.DesiredSite == InjectionSite.DesiredSite;});
291   Если (!TargetData)
293     Записывает в TargetData значение &System->CurrentTargets.AddDefaulted_GetRef()
294     Записывает в TargetData->AnimNextComponent значение AnimNextComponent
295     Записывает в TargetData->InjectionSite значение InjectionSite
296     Записывает в TargetData->Modifier значение MakeShared<FMovieSceneAnimMixerEvaluationModifier>(MixerTask)
299     Записывает в TargetData->InjectionRequestHandle значение UE::UAF::FInjectionUtils::InjectEvaluationModifier(AnimNextComponent, TargetData->Modifier.ToSharedRef(), TargetData->InjectionSite)
302     Вызывает PreAnimatedStorage->BeginTrackingEntity(EntityID, true, FRootInstanceHandle(), AnimNextComponent, InjectionSite.DesiredSite)
303     Вызывает PreAnimatedSkelMeshCompStorage->BeginTrackingEntity(EntityID, true, FRootInstanceHandle(), SkeletalMeshComponent)
305     Объявляет — bool bAnimNextModuleEnabled = AnimNextComponent->IsActive();
307     Объявляет — auto OnCacheAnimatedState = [this, TargetData, bAnimNextModuleEnabled, bModuleReplaced, PreAnimatedModule](UUAFComponent*) { FPreAnimatedAnimNextState State; State.InjectionHandle = TargetData->InjectionRequestHandle; State.System = this->System; State.bAnimNextModuleEnabled = bAnimNextModuleEnabled; State.bModuleReplaced = bModuleReplaced; State.PreAnimatedModule = PreAnimatedModule; return State; };
318     Вызывает PreAnimatedStorage->CachePreAnimatedValue(AnimNextComponent, InjectionSite.DesiredSite, OnCacheAnimatedState)
319     Вызывает PreAnimatedSkelMeshCompStorage->CachePreAnimatedValue(FCachePreAnimatedValueParams(), SkeletalMeshComponent)
322     Если (!bAnimNextModuleEnabled)
324       Вызывает AnimNextComponent->SetActive(true)
327   Иначе
327     Если (TargetData->Modifier.IsValid())
330       Записывает в TargetData->Modifier->TaskToInject значение MixerTask
```

<a id="sym-274268"></a>

## UE::MovieScene::FEvaluateAnimNextTasks::ForEachEntity::__anonc773dfc10202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 289 · function

```
UE::MovieScene::FEvaluateAnimNextTasks::ForEachEntity::__anonc773dfc10202(const FMovieSceneAnimNextTargetData& Data)
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — [AnimNextComponent, InjectionSite]
289 Возвращает Data.AnimNextComponent == AnimNextComponent && Data.InjectionSite.DesiredSite == InjectionSite.DesiredSite
```

<a id="sym-274269"></a>

## UE::MovieScene::FEvaluateAnimNextTasks::ForEachEntity::__anonc773dfc10302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 308 · function

```
UE::MovieScene::FEvaluateAnimNextTasks::ForEachEntity::__anonc773dfc10302(UUAFComponent*)
```

Лямбда AST · строки 308–316

```
307 Захват лямбды — [this, TargetData, bAnimNextModuleEnabled, bModuleReplaced, PreAnimatedModule]
309 Объявляет — FPreAnimatedAnimNextState State;
310 Записывает в State.InjectionHandle значение TargetData->InjectionRequestHandle
311 Записывает в State.System значение this->System
312 Записывает в State.bAnimNextModuleEnabled значение bAnimNextModuleEnabled
313 Записывает в State.bModuleReplaced значение bModuleReplaced
314 Записывает в State.PreAnimatedModule значение PreAnimatedModule
315 Возвращает State
```

<a id="sym-274270"></a>

## FMovieSceneAnimMixerEvaluationModifier::PostEvaluate

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 339 · function

```
void FMovieSceneAnimMixerEvaluationModifier::PostEvaluate(UE::UAF::FEvaluateTraversalContext & Context) const
```

AST · строки 339–345

```
341 Если (TaskToInject.IsValid())
343   Вызывает Context.AppendTaskPtr(TaskToInject)
```

<a id="sym-274271"></a>

## FMovieSceneAnimNextInjectionTarget::Serialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 348 · function

```
bool FMovieSceneAnimNextInjectionTarget::Serialize(FArchive & Ar)
```

AST · строки 348–352

```
350 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
351 Возвращает false
```

<a id="sym-274272"></a>

## FMovieSceneAnimNextInjectionTarget::PostSerialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 354 · function

```
void FMovieSceneAnimNextInjectionTarget::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 354–362

```
356 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextVariableReferences)
358   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InjectionSite = FAnimNextVariableReference(InjectionSiteName_DEPRECATED);
360   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-274273"></a>

## UMovieSceneAnimNextTargetSystem::UMovieSceneAnimNextTargetSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 365 · function

```
UMovieSceneAnimNextTargetSystem::UMovieSceneAnimNextTargetSystem(const FObjectInitializer & ObjInit)
```

AST · строки 365–383

```
366 Инициализирует — : Super(ObjInit)
368 Объявляет — using namespace UE::MovieScene;
370 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
371 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
373 Записывает в RelevantComponent значение AnimMixerComponents->MixerTask
374 Записывает в Phase значение ESystemPhase::Scheduling
376 Обновляет SystemCategories операцией |= с FSystemInterrogator::GetExcludedFromInterrogationCategory()
378 Если (HasAnyFlags(RF_ClassDefaultObject))
380   Вызывает DefineImplicitPrerequisite(UMovieSceneAnimMixerSystem::StaticClass(), GetClass())
381   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneRestorePreAnimatedStateSystem::StaticClass())
```

<a id="sym-274274"></a>

## UMovieSceneAnimNextTargetSystem::AddReferencedObjects

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 385 · function

```
void UMovieSceneAnimNextTargetSystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 385–398

```
387 Объявляет — UMovieSceneAnimNextTargetSystem* This = static_cast<UMovieSceneAnimNextTargetSystem*>(InThis);
389 Вызывает Super::AddReferencedObjects(InThis, Collector)
391 Перебор — for (const FMovieSceneAnimNextTargetData& TargetData : This->CurrentTargets)
393   Если (TargetData.InjectionRequestHandle)
395     Вызывает TargetData.InjectionRequestHandle->ExternalAddReferencedObjects(Collector)
```

<a id="sym-274275"></a>

## UMovieSceneAnimNextTargetSystem::OnUnlink

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 400 · function

```
void UMovieSceneAnimNextTargetSystem::OnUnlink()
```

AST · строки 400–413

```
403 Перебор — for (const FMovieSceneAnimNextTargetData& TargetData : CurrentTargets)
406   Если (TargetData.InjectionRequestHandle.IsValid())
408     Вызывает UE::UAF::FInjectionUtils::Uninject(TargetData.InjectionRequestHandle)
412 Вызывает CurrentTargets.Empty()
```

<a id="sym-274276"></a>

## UMovieSceneAnimNextTargetSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneAnimNextTargetSystem.cpp, строка 415 · function

```
void UMovieSceneAnimNextTargetSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 415–434

```
417 Объявляет — using namespace UE::MovieScene;
419 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
420 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
421 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
424 Объявляет — FTaskParams Params(TEXT("Apply AnimNext Animation Tasks"));
425 Вызывает Params.ForceGameThread()
426 Объявляет — FTaskID EvaluateTask = FEntityTaskBuilder() .ReadEntityIDs() .Read(AnimMixerComponents->MeshComponent) .Read(AnimMixerComponents->Target) .Read(AnimMixerComponents->MixerTask) .SetParams(Params) .Schedule_PerEntity<FEvaluateAnimNextTasks>(&Linker->EntityManager, TaskScheduler, Linker, this);
```

<a id="sym-274277"></a>

## UE::MovieScene::FSkeletalAnimMixerMutation::FSkeletalAnimMixerMutation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 77 · function

```
UE::MovieScene::FSkeletalAnimMixerMutation::FSkeletalAnimMixerMutation(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 77–83

```
79 Записывает в BuiltInComponents значение FBuiltInComponentTypes::Get()
80 Записывает в TrackComponents значение FMovieSceneTracksComponentTypes::Get()
81 Записывает в AnimMixerComponents значение FAnimMixerComponentTypes::Get()
82 Записывает в Linker значение InLinker
```

<a id="sym-274278"></a>

## UE::MovieScene::FSkeletalAnimMixerMutation::CreateMutation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 85 · function

```
void UE::MovieScene::FSkeletalAnimMixerMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

AST · строки 85–105

```
87 Вызывает InOutEntityComponentTypes->SetAll( { TrackComponents->Tags.AnimMixerPoseProducer, AnimMixerComponents->Priority, AnimMixerComponents->Target, AnimMixerComponents->Task, AnimMixerComponents->MixerEntry, AnimMixerComponents->MirrorTable })
101 Если (!InOutEntityComponentTypes->Contains(AnimMixerComponents->MixerLayer))
103   Вызывает InOutEntityComponentTypes->Set(AnimMixerComponents->RootMotionSettings)
```

<a id="sym-274279"></a>

## UE::MovieScene::FSkeletalAnimMixerMutation::InitializeAllocation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 107 · function

```
void UE::MovieScene::FSkeletalAnimMixerMutation::InitializeAllocation(FEntityAllocation * Allocation,const FComponentMask & AllocationType) const
```

AST · строки 107–216

```
109 Объявляет — const int32 Num = Allocation->Num();
110 Объявляет — FEntityAllocationWriteContext WriteContext = FEntityAllocationWriteContext::NewAllocation();
113 Объявляет — const bool bWantsRestore = false;
114 Объявляет — const bool bCapturePreAnimatedState = Linker->PreAnimatedState.IsCapturingGlobalState() || bWantsRestore;
115 Объявляет — static const FName PreAnimatedTransformName("Transform");
117 Объявляет — FPreAnimatedEntityCaptureSource* EntityMetaData = nullptr;
118 Объявляет — TSharedPtr<FPreAnimatedComponentTransformStorage> ComponentTransformStorage;
119 Если (bCapturePreAnimatedState)
121   Записывает в EntityMetaData значение Linker->PreAnimatedState.GetOrCreateEntityMetaData()
122   Записывает в ComponentTransformStorage значение Linker->PreAnimatedState.GetOrCreateStorage<FPreAnimatedComponentTransformStorage>()
125 Объявляет — TArrayView<const FMovieSceneEntityID> EntityIDs = Allocation->GetEntityIDs();
126 Объявляет — TComponentReader<FRootInstanceHandle> RootInstanceHandles = Allocation->ReadComponents(BuiltInComponents->RootInstanceHandle);
127 Объявляет — TComponentReader<UObject*> BoundObjects = Allocation->ReadComponents(BuiltInComponents->BoundObject);
129 Объявляет — TComponentReader<FMovieSceneSkeletalAnimationComponentData> SkeletalAnimationData = Allocation->ReadComponents(TrackComponents->SkeletalAnimation);
130 Объявляет — TComponentWriter<TInstancedStruct<FMovieSceneMixedAnimationTarget>> OutAnimTargets = Allocation->WriteComponents(AnimMixerComponents->Target, WriteContext);
131 Объявляет — TComponentWriter<TSharedPtr<FAnimNextEvaluationTask>> OutTasks = Allocation->WriteComponents(AnimMixerComponents->Task, WriteContext);
132 Объявляет — TComponentWriter<int32> OutPriorities = Allocation->WriteComponents(AnimMixerComponents->Priority, WriteContext);
133 Объявляет — TOptionalComponentWriter<FMovieSceneRootMotionSettings> OutRootMotionSettings = Allocation->TryWriteComponents(AnimMixerComponents->RootMotionSettings, WriteContext);
134 Объявляет — TOptionalComponentReader<TObjectPtr<UMovieSceneAnimationMixerLayer>> OptMixerLayers = Allocation->TryReadComponents(AnimMixerComponents->MixerLayer);
136 Объявляет — TComponentWriter<TObjectPtr<UMirrorDataTable>> OutMirrorTables = Allocation->WriteComponents(AnimMixerComponents->MirrorTable, WriteContext);
137 Цикл — for (int32 Index = 0; Index < Num; ++Index)
140   Записывает в OutTasks[Index] значение nullptr
142   Объявляет — const FMovieSceneSkeletalAnimationComponentData& SkeletalAnim = SkeletalAnimationData[Index];
143   Если (SkeletalAnim.Section)
146     Если (!OptMixerLayers || !OptMixerLayers[Index])
148       Записывает в OutAnimTargets[Index] значение TInstancedStruct<FMovieSceneMixedAnimationTarget>::Make()
149       Записывает в OutPriorities[Index] значение -100000
152     Объявляет — UMovieSceneCommonAnimationTrack* Track = SkeletalAnim.Section->GetTypedOuter<UMovieSceneCommonAnimationTrack>();
153     Объявляет — UMovieSceneSkeletalAnimationTrack* SkelAnimTrack = Cast<UMovieSceneSkeletalAnimationTrack>(Track);
155     Объявляет — ESwapRootBone LegacySwapRootBone = SkeletalAnim.Section->Params.SwapRootBone;
156     Если (LegacySwapRootBone == ESwapRootBone::SwapRootBone_None && SkelAnimTrack)
158       Записывает в LegacySwapRootBone значение SkelAnimTrack->SwapRootBone
160     Если (OutRootMotionSettings)
162       Записывает в OutRootMotionSettings[Index].LegacySwapRootBone значение LegacySwapRootBone
166     Если (SkeletalAnim.Section->Params.MirrorDataTable)
168       Записывает в OutMirrorTables[Index] значение SkeletalAnim.Section->Params.MirrorDataTable
171     Если (bCapturePreAnimatedState)
173       Объявляет — USceneComponent* SwapRootComponent = nullptr;
174       Если (USceneComponent* BoundComponent = Cast<USceneComponent>(BoundObjects[Index]))
176         Выбор ветви — switch (LegacySwapRootBone)
178           Ветка ESwapRootBone::SwapRootBone_None
178             Выходит из ближайшего цикла или switch — break;
179           Ветка ESwapRootBone::SwapRootBone_Component
179             Записывает в SwapRootComponent значение BoundComponent
179             Выходит из ближайшего цикла или switch — break;
180           Ветка ESwapRootBone::SwapRootBone_Actor
180             Записывает в SwapRootComponent значение BoundComponent->GetOwner()->GetRootComponent()
180             Выходит из ближайшего цикла или switch — break;
183       Если (SwapRootComponent)
185         Объявляет — FPreAnimatedStateEntry Entry = ComponentTransformStorage->MakeEntry(SwapRootComponent, PreAnimatedTransformName);
186         Вызывает EntityMetaData->BeginTrackingEntity(Entry, EntityIDs[Index], RootInstanceHandles[Index], bWantsRestore)
187         Вызывает ComponentTransformStorage->CachePreAnimatedTransform(FCachePreAnimatedValueParams(), SwapRootComponent)
191     Если (OutRootMotionSettings)
193       Записывает в OutRootMotionSettings[Index].bHasRootMotionOverride значение false
195       Если (Track)
197         Если (Track->RootMotionParams.bRootMotionsDirty)
199           Объявляет — constexpr bool bForce = true;
200           Вызывает Track->SetUpRootMotions(bForce)
203         Если (Track->RootMotionParams.bHaveRootMotion)
205           Записывает в OutRootMotionSettings[Index].bHasRootMotionOverride значение true
209       Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(SkeletalAnim.Section ? SkeletalAnim.Section->Params.Animation.Get() : nullptr))
211         Записывает в OutRootMotionSettings[Index].bForceRootLock значение AnimSequence->bForceRootLock && AnimSequence->bEnableRootMotion
```

<a id="sym-274280"></a>

## UE::MovieScene::FGatherMixableRootMotion::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 223 · function

```
void UE::MovieScene::FGatherMixableRootMotion::ForEachEntity(const FMovieSceneSkeletalAnimationComponentData & SkeletalAnimation,FFrameTime EvalTime,FMovieSceneRootMotionSettings & RootMotionSettings)
```

AST · строки 223–242

```
229 Если (RootMotionSettings.bHasRootMotionOverride)
231   Объявляет — UMovieSceneSkeletalAnimationSection::FRootMotionParams RootMotionParams;
233   Вызывает SkeletalAnimation.Section->GetRootMotion(EvalTime, RootMotionParams)
234   Если (RootMotionParams.Transform.IsSet())
236     Записывает в RootMotionSettings.RootOverrideLocation значение RootMotionParams.Transform->GetLocation()
237     Записывает в RootMotionSettings.RootOverrideRotation значение RootMotionParams.Transform->GetRotation()
238     Записывает в RootMotionSettings.bBlendFirstChildOfRoot значение RootMotionParams.bBlendFirstChildOfRoot
239     Записывает в RootMotionSettings.ChildBoneIndex значение RootMotionParams.ChildBoneIndex
```

<a id="sym-274281"></a>

## UE::MovieScene::FGatherMixableSkeletalAnimations::FGatherMixableSkeletalAnimations

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 253 · function

```
UE::MovieScene::FGatherMixableSkeletalAnimations::FGatherMixableSkeletalAnimations(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 253–257

```
254 Инициализирует — : InstanceRegistry(InLinker->GetInstanceRegistry())
256 Записывает в TransformOriginSystem значение InLinker->FindSystem<UMovieSceneTransformOriginSystem>()
```

<a id="sym-274282"></a>

## UE::MovieScene::FGatherMixableSkeletalAnimations::ForEachAllocation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 259 · function

```
void UE::MovieScene::FGatherMixableSkeletalAnimations::ForEachAllocation(const FEntityAllocationProxy AllocationProxy,TRead<FMovieSceneEntityID> EntityIDs,TRead<FInstanceHandle> InstanceHandles,TRead<UObject * > BoundObjects,TRead<FMovieSceneSkeletalAnimationComponentData> SkeletalAnimations,TReadOptional<FFrameTime> OptionalEvalTimes,TWriteOptional<FMovieSceneRootMotionSettings> OptionalRootMotionSettings,TWrite<TSharedPtr<FAnimNextEvaluationTask>> EvalTask) const
```

AST · строки 259–426

```
272 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
273 Объявляет — const FEntityAllocation* Allocation = AllocationProxy.GetAllocation();
274 Объявляет — const int32 Num = Allocation->Num();
276 Цикл — for (int32 Index = 0; Index < Num; ++Index)
278   Объявляет — FMovieSceneEntityID EntityID(EntityIDs[Index]);
279   Объявляет — const FInstanceHandle& InstanceHandle(InstanceHandles[Index]);
280   Объявляет — UObject* BoundObject(BoundObjects[Index]);
281   Объявляет — const FMovieSceneSkeletalAnimationComponentData& SkeletalAnimation(SkeletalAnimations[Index]);
284   Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandle);
285   Объявляет — const FMovieSceneContext& Context = SequenceInstance.GetContext();
288   Объявляет — const UMovieSceneSkeletalAnimationSection* AnimSection = SkeletalAnimation.Section;
289   Объявляет — const FMovieSceneSkeletalAnimationParams& AnimParams = AnimSection->Params;
292   Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = CastChecked<USkeletalMeshComponent>(BoundObject);
293   Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimSection->GetPlaybackAnimation());
294   Если (!SkeletalMeshComponent || AnimSequence == nullptr)
296     Переходит к следующей итерации — continue;
300   Объявляет — FFrameTime EvalFrameTime = OptionalEvalTimes ? OptionalEvalTimes[Index] : Context.GetTime();
301   Объявляет — FFrameTime PreviousEvalFrameTime = Context.GetPreviousTime();
303   Объявляет — FFrameNumber SectionStartTime = AnimSection->GetInclusiveStartFrame();
304   Объявляет — FFrameNumber SectionEndTime = AnimSection->GetExclusiveEndFrame();
306   Если (AnimParams.bLinearPlaybackWhenScaled)
308     Объявляет — UMovieSceneScalingAnchors* ScalingAnchors = AnimSection->GetTypedOuter<UMovieScene>()->FindDecoration<UMovieSceneScalingAnchors>();
310     Если (ScalingAnchors)
312       Объявляет — TOptional<FFrameTime> UnwarpedTime = ScalingAnchors->InverseRemapTimeCycled(EvalFrameTime, EvalFrameTime, FInverseTransformTimeParams());
313       Если (UnwarpedTime.IsSet())
315         Записывает в EvalFrameTime значение UnwarpedTime.GetValue()
317       Объявляет — TOptional<FFrameTime> PreviousUnwarpedTime = ScalingAnchors->InverseRemapTimeCycled(PreviousEvalFrameTime, PreviousEvalFrameTime, FInverseTransformTimeParams());
318       Если (PreviousUnwarpedTime.IsSet())
320         Записывает в PreviousEvalFrameTime значение PreviousUnwarpedTime.GetValue()
322       Объявляет — TOptional<FFrameTime> UnwarpedStartTime = ScalingAnchors->InverseRemapTimeCycled(SectionStartTime, SectionStartTime, FInverseTransformTimeParams());
323       Если (UnwarpedStartTime.IsSet())
325         Записывает в SectionStartTime значение UnwarpedStartTime.GetValue().RoundToFrame()
327       Объявляет — TOptional<FFrameTime> UnwarpedEndTime = ScalingAnchors->InverseRemapTimeCycled(SectionEndTime, SectionEndTime, FInverseTransformTimeParams());
328       Если (UnwarpedEndTime.IsSet())
330         Записывает в SectionEndTime значение UnwarpedEndTime.GetValue().RoundToFrame()
336   Объявляет — const float EvalTime = AnimParams.MapTimeToAnimation(SectionStartTime, SectionEndTime, EvalFrameTime, Context.GetFrameRate(), AnimSequence);
337   Объявляет — const float PreviousEvalTime = AnimParams.MapTimeToAnimation(SectionStartTime, SectionEndTime, PreviousEvalFrameTime, Context.GetFrameRate(), AnimSequence);
339   Объявляет — const EMovieScenePlayerStatus::Type PlayerStatus = Context.GetStatus();
341   Объявляет — const bool bPreviewPlayback = ShouldUsePreviewPlayback(PlayerStatus, *BoundObject);
346   Объявляет — const bool bFireNotifies = !bPreviewPlayback || (PlayerStatus != EMovieScenePlayerStatus::Jumping && PlayerStatus != EMovieScenePlayerStatus::Stopped && PlayerStatus != EMovieScenePlayerStatus::Scrubbing);
347   Объявляет — const bool bPlaying = PlayerStatus == EMovieScenePlayerStatus::Playing;
350   Объявляет — bool bLooped = false;
351   Если (AnimParams.bReverse)
353     Если (PreviousEvalTime <= EvalTime)
355       Записывает в bLooped значение true
358   Иначе
358     Если (PreviousEvalTime >= EvalTime)
360       Записывает в bLooped значение true
363   Объявляет — FMixedAnimSkeletalAnimationData AnimData;
364   Записывает в AnimData.AnimSequence значение AnimSequence
365   Если (OptionalRootMotionSettings)
367     Если (OptionalRootMotionSettings[Index].bHasRootMotionOverride)
369       Объявляет — FSkeletalAnimationRootMotionOverride NewOverride;
370       Записывает в NewOverride.RootMotion значение FTransform(OptionalRootMotionSettings[Index].RootOverrideRotation, OptionalRootMotionSettings[Index].RootOverrideLocation)
371       Записывает в NewOverride.ChildBoneIndex значение OptionalRootMotionSettings[Index].ChildBoneIndex
372       Записывает в NewOverride.bBlendFirstChildOfRoot значение OptionalRootMotionSettings[Index].bBlendFirstChildOfRoot
374       Записывает в AnimData.RootMotionOverride значение NewOverride
376     Иначе
378       Вызывает AnimData.RootMotionOverride.Reset()
381   Записывает в AnimData.FromPosition значение PreviousEvalTime
382   Записывает в AnimData.ToPosition значение EvalTime
383   Записывает в AnimData.bFireNotifies значение bFireNotifies && !AnimParams.bSkipAnimNotifiers && !bLooped
385   Записывает в AnimData.bAdditive значение AnimData.AnimSequence.IsValid() ? AnimData.AnimSequence->IsValidAdditive() : false
387   Записывает в AnimData.bSuppressForceRootLock значение OptionalRootMotionSettings && OptionalRootMotionSettings[Index].bForceRootLock && OptionalRootMotionSettings[Index].RootMotionSource == EMovieSceneRootMotionSource::RootBone
392   Вызывает AnimData.PendingNotifies.Reset()
394   Объявляет — const float MoveDelta = EvalTime - PreviousEvalTime;
395   Если (AnimData.bFireNotifies && !FMath::IsNearlyZero(MoveDelta))
399     Объявляет — const uint32 AssetPlayerInstanceID = HashCombine( GetTypeHash(FObjectKey(AnimSection)), GetTypeHash(FObjectKey(SkeletalMeshComponent)));
405     Объявляет — FAnimTickRecord StubRecord;
406     Записывает в StubRecord.SourceAsset значение AnimSequence
408     Объявляет — FAnimNotifyContext NotifyContext(StubRecord);
409     Вызывает AnimSequence->GetAnimNotifies(PreviousEvalTime, MoveDelta, NotifyContext)
411     Перебор — for (FAnimNotifyEventReference& Ref : NotifyContext.ActiveNotifies)
413       Вызывает Ref.AddContextData<UE::Anim::FAnimNotifyAssetPlayerInstanceContext>(AssetPlayerInstanceID)
415     Записывает в AnimData.PendingNotifies значение MoveTemp(NotifyContext.ActiveNotifies)
418   Если (!EvalTask[Index].IsValid())
421     Записывает в EvalTask[Index] значение MakeShared<FMovieSceneSkeletalAnimationEvaluationTask>()
423   Объявляет — TSharedPtr<FMovieSceneSkeletalAnimationEvaluationTask> AnimTask = StaticCastSharedPtr<FMovieSceneSkeletalAnimationEvaluationTask>(EvalTask[Index]);
424   Записывает в AnimTask->AnimationData значение AnimData
```

<a id="sym-274283"></a>

## UE::MovieScene::FGatherMixableSkeletalAnimations::ShouldUsePreviewPlayback

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 430 · function

```
bool UE::MovieScene::FGatherMixableSkeletalAnimations::ShouldUsePreviewPlayback(EMovieScenePlayerStatus::Type PlayerStatus,UObject & RuntimeObject)
```

AST · строки 430–435

```
433 Объявляет — bool bIsNotInPIEOrNotPlaying = (RuntimeObject.GetWorld() && !RuntimeObject.GetWorld()->HasBegunPlay()) || PlayerStatus != EMovieScenePlayerStatus::Playing;
434 Возвращает GIsEditor && bIsNotInPIEOrNotPlaying
```

<a id="sym-274284"></a>

## FMovieSceneSkeletalAnimationEvaluationTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 440 · function

```
void FMovieSceneSkeletalAnimationEvaluationTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 440–546

```
442 Объявляет — using namespace UE::UAF;
443 Объявляет — using namespace UE::MovieScene;
445 Если (VM.GetActiveNamedSet())
448   Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
449   Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
451   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
452   Завершает вызов без значения
455 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
456 Если (const UAnimSequence* AnimSequencePtr = AnimationData.AnimSequence.Get())
458   Объявляет — const bool bIsAdditive = AnimSequencePtr->IsValidAdditive();
459   Объявляет — FDeltaTimeRecord DeltaTime;
460   Вызывает DeltaTime.Set(AnimationData.FromPosition, AnimationData.ToPosition)
462   Объявляет — const bool bExtractRootMotion = AnimationData.RootMotionOverride.IsSet();
463   Объявляет — FAnimExtractContext ExtractionContext(AnimationData.ToPosition, bExtractRootMotion, DeltaTime, false);
465   Объявляет — FKeyframeState Keyframe = VM.MakeUninitializedKeyframe(bIsAdditive);
467   Объявляет — const bool bUseRawData = FDecompressionTools::ShouldUseRawData(AnimSequencePtr, ExtractionContext);
469   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
471     Вызывает FDecompressionTools::GetAnimationPose(AnimSequencePtr, ExtractionContext, Keyframe.Pose, bUseRawData, AnimationData.bSuppressForceRootLock)
475     Если (AnimationData.RootMotionOverride.IsSet())
477       Если (!AnimationData.RootMotionOverride->bBlendFirstChildOfRoot)
482         Объявляет — const int32 PoseIndex = Keyframe.Pose.GetRefPose().GetLODBoneIndexFromSkeletonBoneIndex(0);
483         Если (PoseIndex != INDEX_NONE)
485           Записывает в Keyframe.Pose.LocalTransformsView[PoseIndex] значение AnimationData.RootMotionOverride->RootMotion
488         Объявляет — FTransformAnimationAttribute* RootMotionAttribute = Keyframe.Attributes.FindOrAdd<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId);
489         Объявляет — FFloatAnimationAttribute* RootMotionWeight = Keyframe.Attributes.FindOrAdd<FFloatAnimationAttribute>(AnimMixerComponents->RootTransformWeightAttributeId);
490         Записывает в RootMotionAttribute->Value значение AnimationData.RootMotionOverride->RootMotion
491         Записывает в RootMotionWeight->Value значение 1.f
493         Объявляет — const int32 RootIndex = Keyframe.Pose.GetRefPose().GetLODBoneIndexFromSkeletonBoneIndex(0);
494         Если (RootIndex != INDEX_NONE)
496           Записывает в Keyframe.Pose.LocalTransformsView[RootIndex] значение FTransform::Identity
499       Иначе
499         Если (AnimationData.RootMotionOverride->ChildBoneIndex != INDEX_NONE)
506           Объявляет — const int32 ChildPoseIndex = Keyframe.Pose.GetRefPose().GetLODBoneIndexFromSkeletonBoneIndex(AnimationData.RootMotionOverride->ChildBoneIndex);
507           Если (ChildPoseIndex != INDEX_NONE)
509             Записывает в Keyframe.Pose.LocalTransformsView[ChildPoseIndex] значение AnimationData.RootMotionOverride->RootMotion
514           Объявляет — const int32 RootIndex = Keyframe.Pose.GetRefPose().GetLODBoneIndexFromSkeletonBoneIndex(0);
515           Если (RootIndex != INDEX_NONE)
517             Объявляет — FTransformAnimationAttribute* RootMotionAttribute = Keyframe.Attributes.FindOrAdd<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId);
518             Объявляет — FFloatAnimationAttribute* RootMotionWeight = Keyframe.Attributes.FindOrAdd<FFloatAnimationAttribute>(AnimMixerComponents->RootTransformWeightAttributeId);
519             Записывает в RootMotionAttribute->Value значение Keyframe.Pose.LocalTransformsView[RootIndex]
520             Записывает в RootMotionWeight->Value значение 1.f
522             Записывает в Keyframe.Pose.LocalTransformsView[RootIndex] значение FTransform::Identity
528   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
530     Вызывает FDecompressionTools::GetAnimationCurves(AnimSequencePtr, ExtractionContext, Keyframe.Curves, bUseRawData)
533   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
535     Вызывает FDecompressionTools::GetAnimationAttributes(AnimSequencePtr, ExtractionContext, Keyframe.Pose.GetRefPose(), Keyframe.Attributes, bUseRawData)
538   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(Keyframe)))
540 Иначе
542   Объявляет — constexpr bool bIsAdditive = false;
543   Объявляет — FKeyframeState Keyframe = VM.MakeReferenceKeyframe(bIsAdditive);
544   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(Keyframe)))
```

<a id="sym-274285"></a>

## UMovieSceneMixedSkeletalAnimationSystem::UMovieSceneMixedSkeletalAnimationSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 548 · function

```
UMovieSceneMixedSkeletalAnimationSystem::UMovieSceneMixedSkeletalAnimationSystem(const FObjectInitializer & ObjInit)
```

AST · строки 548–577

```
549 Инициализирует — : Super(ObjInit)
551 Объявляет — using namespace UE::MovieScene;
553 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
554 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
555 Записывает в RelevantComponent значение TrackComponents->SkeletalAnimation
556 Записывает в Phase значение ESystemPhase::Instantiation | ESystemPhase::Scheduling
557 Записывает в SystemCategories значение EEntitySystemCategory::BlenderSystems
559 Если (HasAnyFlags(RF_ClassDefaultObject))
561   Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
563   Вызывает DefineImplicitPrerequisite(UMovieSceneEvalTimeSystem::StaticClass(), GetClass())
564   Вызывает DefineImplicitPrerequisite(UMovieSceneGenericBoundObjectInstantiator::StaticClass(), GetClass())
565   Вызывает DefineImplicitPrerequisite(UMovieSceneBoundSceneComponentInstantiator::StaticClass(), GetClass())
566   Вызывает DefineImplicitPrerequisite(UMovieSceneTransformOriginSystem::StaticClass(), GetClass())
567   Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->BoundObject)
568   Вызывает DefineComponentConsumer(GetClass(), TrackComponents->SkeletalAnimation)
569   Вызывает DefineComponentProducer(GetClass(), TrackComponents->Tags.AnimMixerPoseProducer)
570   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneRestorePreAnimatedStateSystem::StaticClass())
571   Вызывает DefineComponentProducer(GetClass(), AnimMixerComponents->Task)
572   Вызывает DefineComponentProducer(GetClass(), AnimMixerComponents->Target)
573   Вызывает DefineComponentProducer(GetClass(), AnimMixerComponents->Priority)
576 Обновляет SystemCategories операцией |= с FSystemInterrogator::GetExcludedFromInterrogationCategory()
```

<a id="sym-274286"></a>

## UMovieSceneMixedSkeletalAnimationSystem::OnRun

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 579 · function

```
void UMovieSceneMixedSkeletalAnimationSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 579–610

```
581 Объявляет — using namespace UE::MovieScene;
583 Если (!GMovieSceneAnimMixerEnabled)
585   Завершает вызов без значения
588 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
589 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
590 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
591 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
593 Если (Runner->GetCurrentPhase() == ESystemPhase::Instantiation)
595   Объявляет — FEntityComponentFilter Filter;
596   Вызывает Filter.All({ BuiltInComponents->BoundObject, TrackComponents->SkeletalAnimation, BuiltInComponents->Tags.NeedsLink })
597   Вызывает Filter.None({ BuiltInComponents->Tags.ImportedEntity })
599   Если (GAnimMixerOverrideAnimationTrack == false)
603     Вызывает Filter.All({ TrackComponents->Tags.AnimMixerPoseProducer })
607   Объявляет — FSkeletalAnimMixerMutation SkeletalAnimMixerMutation(Linker);
608   Вызывает Linker->EntityManager.MutateAll(Filter, SkeletalAnimMixerMutation)
```

<a id="sym-274287"></a>

## UMovieSceneMixedSkeletalAnimationSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixedSkeletalAnimationSystem.cpp, строка 612 · function

```
void UMovieSceneMixedSkeletalAnimationSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 612–644

```
614 Объявляет — using namespace UE::MovieScene;
616 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
617 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
618 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
621 Объявляет — FTaskID GatherRootMotionTask = FEntityTaskBuilder() .Read(TrackComponents->SkeletalAnimation) .Read(BuiltInComponents->EvalTime) .Write(AnimMixerComponents->RootMotionSettings) .SetDesiredThread(ENamedThreads::GameThread_Local) .FilterNone({ BuiltInComponents->Tags.Ignored }) .Schedule_PerEntity<FGatherMixableRootMotion>(&Linker->EntityManager, TaskScheduler);
630 Объявляет — FTaskID GatherTask = FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->BoundObject) .Read(TrackComponents->SkeletalAnimation) .ReadOptional(BuiltInComponents->EvalTime) .WriteOptional(AnimMixerComponents->RootMotionSettings) .Write(AnimMixerComponents->Task) .FilterAll( { TrackComponents->Tags.AnimMixerPoseProducer }) .FilterNone({ BuiltInComponents->Tags.Ignored}) .Schedule_PerAllocation<FGatherMixableSkeletalAnimations>(&Linker->EntityManager, TaskScheduler, Linker);
643 Вызывает TaskScheduler->AddPrerequisite(GatherRootMotionTask, GatherTask)
```

<a id="sym-274288"></a>

## UE::MovieScene::FCaptureBakeResults::FCaptureBakeResults

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixerBakeTargetSystem.cpp, строка 34 · function

```
UE::MovieScene::FCaptureBakeResults::FCaptureBakeResults(UMovieSceneEntitySystemLinker * InLinker,UMovieSceneMixerBakeTargetSystem * InBakeSystem)
```

AST · строки 34–38

```
35 Инициализирует — : Linker(InLinker) , BakeSystem(InBakeSystem)
37 Пустое тело функции.
```

<a id="sym-274289"></a>

## UE::MovieScene::FCaptureBakeResults::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixerBakeTargetSystem.cpp, строка 40 · function

```
void UE::MovieScene::FCaptureBakeResults::ForEachEntity(FObjectComponent MeshComponent,const TInstancedStruct<FMovieSceneMixedAnimationTarget> & Target,const TSharedPtr<FAnimNextEvaluationTask> & MixerTask) const
```

AST · строки 40–109

```
45 Если (!BakeSystem->bBakeActive || !MixerTask.IsValid())
47   Завершает вызов без значения
53 Если (!Target.GetPtr<FMovieSceneMixerBakeTarget>())
55   Завершает вызов без значения
58 Объявляет — USkeletalMeshComponent* SkelMeshComp = Cast<USkeletalMeshComponent>(MeshComponent.GetObject());
59 Если (!SkelMeshComp || !SkelMeshComp->GetSkeletalMeshAsset())
61   Завершает вызов без значения
64 Объявляет — using namespace UE::UAF;
66 Объявляет — FMemMark Mark(FMemStack::Get());
69 Объявляет — FDataHandle RefPoseHandle = FDataRegistry::Get()->GetOrGenerateReferencePose(SkelMeshComp);
70 Объявляет — const FReferencePose& RefPose = RefPoseHandle.GetRef<FReferencePose>();
71 Объявляет — int32 LODLevel = SkelMeshComp->GetPredictedLODLevel();
73 Объявляет — FEvaluationVM TempVM(EEvaluationFlags::All, RefPose, LODLevel);
76 Объявляет — FKeyframeState InitialKeyframe = TempVM.MakeReferenceKeyframe(false);
77 Вызывает TempVM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(InitialKeyframe)))
80 Вызывает MixerTask->Execute(TempVM)
86 Объявляет — UMovieSceneMixerBakeTargetSystem::FBakedResult Result;
88 Объявляет — TUniquePtr<FKeyframeState> ResultKeyframe;
89 Если (TempVM.PopValue(KEYFRAME_STACK_NAME, ResultKeyframe))
91   Объявляет — const FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
92   Объявляет — const FTransformAnimationAttribute* RootAttr = ResultKeyframe->Attributes.Find<FTransformAnimationAttribute>( AnimMixerComponents->RootTransformAttributeId);
95   Если (RootAttr)
97     Записывает в Result.RootMotionTransform значение RootAttr->Value
102   Вызывает Result.Pose.PrepareForLOD(RefPose, LODLevel)
103   Вызывает Result.Pose.CopyFrom(ResultKeyframe->Pose)
104   Вызывает Result.Curves.CopyFrom(ResultKeyframe->Curves)
105   Вызывает Result.Attributes.CopyFrom(ResultKeyframe->Attributes)
108 Вызывает BakeSystem->BakedResults.Add(MoveTemp(Result))
```

<a id="sym-274290"></a>

## UMovieSceneMixerBakeTargetSystem::UMovieSceneMixerBakeTargetSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixerBakeTargetSystem.cpp, строка 114 · function

```
UMovieSceneMixerBakeTargetSystem::UMovieSceneMixerBakeTargetSystem(const FObjectInitializer & Init)
```

AST · строки 114–131

```
115 Инициализирует — : Super(Init)
117 Объявляет — using namespace UE::MovieScene;
119 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
121 Записывает в RelevantComponent значение AnimMixerComponents->MixerTask
122 Записывает в Phase значение ESystemPhase::Scheduling
125 Обновляет SystemCategories операцией |= с FSystemInterrogator::GetExcludedFromInterrogationCategory()
127 Если (HasAnyFlags(RF_ClassDefaultObject))
129   Вызывает DefineImplicitPrerequisite(UMovieSceneAnimMixerSystem::StaticClass(), GetClass())
```

<a id="sym-274291"></a>

## UMovieSceneMixerBakeTargetSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneMixerBakeTargetSystem.cpp, строка 133 · function

```
void UMovieSceneMixerBakeTargetSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 133–153

```
135 Объявляет — using namespace UE::MovieScene;
137 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
138 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
140 Объявляет — FTaskParams Params(TEXT("Capture Bake Results"));
141 Вызывает Params.ForceGameThread()
145 Вызывает FEntityTaskBuilder() .Read(AnimMixerComponents->MeshComponent) .Read(AnimMixerComponents->Target) .Read(AnimMixerComponents->MixerTask) .FilterNone({ BuiltInComponents->Tags.NeedsUnlink }) .SetParams(Params) .Schedule_PerEntity<FCaptureBakeResults>(&Linker->EntityManager, TaskScheduler, Linker, this)
```

<a id="sym-274292"></a>

## UE::MovieScene::FGatherRootDestinations::FGatherRootDestinations

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 55 · function

```
UE::MovieScene::FGatherRootDestinations::FGatherRootDestinations(UMovieSceneAnimMixerSystem * InAnimMixer)
```

AST · строки 55–57

```
56 Инициализирует — : AnimMixer(InAnimMixer)
57 Пустое тело функции.
```

<a id="sym-274293"></a>

## UE::MovieScene::FGatherRootDestinations::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 59 · function

```
void UE::MovieScene::FGatherRootDestinations::ForEachEntity(FObjectKey BoundObjectKey,uint8 ByteResult,EMovieSceneRootMotionDestination & OutRootDestination,TSharedPtr<FMovieSceneMixerRootMotionComponentData> & OutRootMotion) const
```

AST · строки 59–79

```
66 Записывает в OutRootDestination значение (EMovieSceneRootMotionDestination)(ByteResult)
70 Если (!OutRootMotion)
72   Записывает в OutRootMotion значение AnimMixer->FindRootMotion(BoundObjectKey)
75 Если (OutRootMotion)
77   Записывает в OutRootMotion->RootDestination значение OutRootDestination
```

<a id="sym-274294"></a>

## UE::MovieScene::FInitializeRootMotionTask::FInitializeRootMotionTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 86 · function

```
UE::MovieScene::FInitializeRootMotionTask::FInitializeRootMotionTask(UMovieSceneAnimMixerSystem * InAnimMixer)
```

AST · строки 86–88

```
87 Инициализирует — : AnimMixer(InAnimMixer)
88 Пустое тело функции.
```

<a id="sym-274295"></a>

## UE::MovieScene::FInitializeRootMotionTask::PreTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 90 · function

```
void UE::MovieScene::FInitializeRootMotionTask::PreTask()
```

Передаёт управление AnimMixer->PreInitializeAllRootMotion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает AnimMixer->PreInitializeAllRootMotion()
```

<a id="sym-274296"></a>

## UE::MovieScene::FInitializeRootMotionTask::ForEachEntity

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 95 · function

```
void UE::MovieScene::FInitializeRootMotionTask::ForEachEntity(UObject * BoundObject,const double * InLocationX,const double * InLocationY,const double * InLocationZ,const double * InRotationX,const double * InRotationY,const double * InRotationZ,const double * InScaleX,const double * InScaleY,const double * InScaleZ) const
```

AST · строки 95–152

```
100 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(BoundObject);
101 Если (!SceneComponent)
103   Завершает вызов без значения
106 Объявляет — USceneComponent* RootComponent = SceneComponent ? SceneComponent->GetOwner()->GetRootComponent() : SceneComponent;
107 Если (BoundObject == RootComponent)
109   Объявляет — FObjectKey BoundObjectKey(BoundObject);
111   Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = AnimMixer->FindRootMotion(BoundObjectKey);
112   Если (RootMotion && RootMotion->RootDestination == EMovieSceneRootMotionDestination::Actor)
114     Объявляет — FVector Location = RootMotion->ActorTransform.GetLocation();
115     Объявляет — FRotator Rotation = RootMotion->ActorTransform.GetRotation().Rotator();
116     Объявляет — FVector Scale = RootMotion->ActorTransform.GetScale3D();
118     Если (InLocationX)
118       Записывает в Location.X значение *InLocationX
119     Если (InLocationY)
119       Записывает в Location.Y значение *InLocationY
120     Если (InLocationZ)
120       Записывает в Location.Z значение *InLocationZ
122     Если (InRotationX)
122       Записывает в Rotation.Roll значение *InRotationX
123     Если (InRotationY)
123       Записывает в Rotation.Pitch значение *InRotationY
124     Если (InRotationZ)
124       Записывает в Rotation.Yaw значение *InRotationZ
126     Если (InScaleX)
126       Записывает в Scale.X значение *InScaleX
127     Если (InScaleY)
127       Записывает в Scale.Y значение *InScaleY
128     Если (InScaleZ)
128       Записывает в Scale.Z значение *InScaleZ
130     Записывает в RootMotion->ActorTransform значение FTransform(Rotation, Location, Scale)
131     Записывает в RootMotion->bActorTransformSet значение true
132     Завершает вызов без значения
136 Объявляет — FTransform Transform = SceneComponent->GetRelativeTransform();
137 Объявляет — FIntermediate3DTransform IntermediateTransform(Transform.GetLocation(), Transform.GetRotation().Rotator(), Transform.GetScale3D());
139 Если (InLocationX)
139   Записывает в IntermediateTransform.T_X значение *InLocationX
140 Если (InLocationY)
140   Записывает в IntermediateTransform.T_Y значение *InLocationY
141 Если (InLocationZ)
141   Записывает в IntermediateTransform.T_Z значение *InLocationZ
143 Если (InRotationX)
143   Записывает в IntermediateTransform.R_X значение *InRotationX
144 Если (InRotationY)
144   Записывает в IntermediateTransform.R_Y значение *InRotationY
145 Если (InRotationZ)
145   Записывает в IntermediateTransform.R_Z значение *InRotationZ
147 Если (InScaleX)
147   Записывает в IntermediateTransform.S_X значение *InScaleX
148 Если (InScaleY)
148   Записывает в IntermediateTransform.S_Y значение *InScaleY
149 Если (InScaleZ)
149   Записывает в IntermediateTransform.S_Z значение *InScaleZ
151 Вызывает UE::MovieScene::FIntermediate3DTransform::ApplyTransformTo(SceneComponent, IntermediateTransform)
```

<a id="sym-274297"></a>

## UE::MovieScene::FInitializeRootMotionTask::PostTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 154 · function

```
void UE::MovieScene::FInitializeRootMotionTask::PostTask()
```

Передаёт управление AnimMixer->InitializeAllRootMotion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает AnimMixer->InitializeAllRootMotion()
```

<a id="sym-274298"></a>

## UE::MovieScene::FIsActorBeingMovedStatics::IsActive

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 163 · function

```
bool UE::MovieScene::FIsActorBeingMovedStatics::IsActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–166

```
165 Возвращает false
```

<a id="sym-274299"></a>

## UE::MovieScene::FIsActorBeingMovedStatics::Initialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 168 · function

```
void UE::MovieScene::FIsActorBeingMovedStatics::Initialize()
```

AST · строки 168–170

```
169 Пустое тело функции.
```

<a id="sym-274300"></a>

## UE::MovieScene::ConvertRootAttributeToComponentSpace

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 208 · function

```
FTransform UE::MovieScene::ConvertRootAttributeToComponentSpace(const FTransform & InAttributeValue,const FMovieSceneMixerRootMotionComponentData & InRootMotionData)
```

Возвращает результат InRootMotionData.ConvertWorldSpaceRootToComponentSpace с аргументами InAttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает InRootMotionData.ConvertWorldSpaceRootToComponentSpace(InAttributeValue)
```

<a id="sym-274301"></a>

## FMovieSceneMixerRootMotionComponentData::GetInverseMeshToActorRotation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 217 · function

```
TOptional<FQuat> FMovieSceneMixerRootMotionComponentData::GetInverseMeshToActorRotation() const
```

AST · строки 217–221

```
219 Объявляет — UE::TReadScopeLock ScopeLock(RootMotionLock);
220 Возвращает InverseMeshToActorRotation
```

<a id="sym-274302"></a>

## FMovieSceneMixerRootMotionComponentData::ConvertWorldSpaceRootToComponentSpace

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 223 · function

```
FTransform FMovieSceneMixerRootMotionComponentData::ConvertWorldSpaceRootToComponentSpace(const FTransform & InWorldSpaceRoot) const
```

AST · строки 223–237

```
225 Если (!bComponentSpaceRoot)
227   Возвращает InWorldSpaceRoot
230 Объявляет — FTransform Result = InWorldSpaceRoot * ActorTransform.Inverse();
231 Объявляет — const TOptional<FQuat> InverseMeshRotation = GetInverseMeshToActorRotation();
232 Если (InverseMeshRotation.IsSet())
234   Вызывает Result.SetTranslation(InverseMeshRotation.GetValue().Inverse() * Result.GetTranslation())
236 Возвращает Result
```

<a id="sym-274303"></a>

## FMovieSceneMixerRootMotionComponentData::Initialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 239 · function

```
void FMovieSceneMixerRootMotionComponentData::Initialize()
```

AST · строки 239–295

```
241 Объявляет — UE::TWriteScopeLock ScopeLock(RootMotionLock);
243 Вызывает InverseMeshToActorRotation.Reset()
245 Объявляет — USceneComponent* BoundObject = OriginalBoundObject.Get();
247 Если (!BoundObject)
249   Записывает в Target значение nullptr
251   Завершает вызов без значения
255 Объявляет — const bool bNeedInverseMeshRotation = RootDestination == EMovieSceneRootMotionDestination::Actor || RootDestination == EMovieSceneRootMotionDestination::Attribute;
258 Объявляет — USceneComponent* RootComponent = BoundObject->GetOwner()->GetRootComponent();
259 Если (RootComponent)
261   Записывает в ComponentToActorTransform значение BoundObject->GetComponentTransform().GetRelativeTransform(RootComponent->GetComponentTransform()).Inverse()
263   Если (bNeedInverseMeshRotation && RootComponent != BoundObject)
265     Записывает в InverseMeshToActorRotation значение RootComponent->GetComponentTransform().GetRelativeTransformReverse(BoundObject->GetComponentTransform()).GetRotation()
268   Если (!bActorTransformSet)
270     Записывает в ActorTransform значение RootComponent->GetRelativeTransform()
274 Выбор ветви — switch (RootDestination)
276   Ветка EMovieSceneRootMotionDestination::Discard
277   Ветка EMovieSceneRootMotionDestination::RootBone
278   Ветка EMovieSceneRootMotionDestination::Attribute
279     Записывает в Target значение nullptr
280     Выходит из ближайшего цикла или switch — break;
282   Ветка EMovieSceneRootMotionDestination::Component
283     Записывает в Target значение BoundObject
284     Выходит из ближайшего цикла или switch — break;
286   Ветка EMovieSceneRootMotionDestination::Actor
287     Записывает в Target значение RootComponent
288     Выходит из ближайшего цикла или switch — break;
293 Записывает в bComponentSpaceRoot значение (RootDestination == EMovieSceneRootMotionDestination::RootBone) || (RootDestination == EMovieSceneRootMotionDestination::Component && RootComponent != Target)
```

<a id="sym-274304"></a>

## FMovieSceneMixerRootMotionComponentData::UpdateActorTransformBaseline

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 297 · function

```
void FMovieSceneMixerRootMotionComponentData::UpdateActorTransformBaseline()
```

AST · строки 297–316

```
302 Объявляет — USceneComponent* TargetComponent = Target.Get();
303 Если (!TargetComponent)
305   Завершает вызов без значения
313 Объявляет — const FTransform CurrentTransform = TargetComponent->GetRelativeTransform();
314 Записывает в ActorTransform значение AppliedRootMotionOffset.Inverse() * CurrentTransform
315 Записывает в bActorTransformSet значение true
```

<a id="sym-274305"></a>

## FAnimNextConvertRootMotionToWorldSpaceTask::FAnimNextConvertRootMotionToWorldSpaceTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 318 · function

```
FAnimNextConvertRootMotionToWorldSpaceTask::FAnimNextConvertRootMotionToWorldSpaceTask(const TSharedPtr<FMovieSceneMixerRootMotionComponentData> & InRootMotionData,const FTransform & InTransformOrigin,const FTransform & InRootTransform,const FVector & InRootOffsetOrigin,ESpaceConversions InConversions)
```

AST · строки 318–325

```
319 Инициализирует — : WeakRootMotionData(InRootMotionData) , RootTransform(InRootTransform) , TransformOrigin(InTransformOrigin) , RootOffsetOrigin(InRootOffsetOrigin) , Conversions(InConversions)
324 Пустое тело функции.
```

<a id="sym-274306"></a>

## FAnimNextConvertRootMotionToWorldSpaceTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 327 · function

```
FAnimNextConvertRootMotionToWorldSpaceTask FAnimNextConvertRootMotionToWorldSpaceTask::Make(const TSharedPtr<FMovieSceneMixerRootMotionComponentData> & InRootMotionData,const FTransform & InTransformOrigin,const FTransform & InRootTransform,const FVector & InRootOffsetOrigin,ESpaceConversions InConversions)
```

Возвращает результат FAnimNextConvertRootMotionToWorldSpaceTask с аргументами InRootMotionData, InTransformOrigin, InRootTransform, InRootOffsetOrigin, InConversions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает FAnimNextConvertRootMotionToWorldSpaceTask(InRootMotionData, InTransformOrigin, InRootTransform, InRootOffsetOrigin, InConversions)
```

<a id="sym-274307"></a>

## FAnimNextConvertRootMotionToWorldSpaceTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 332 · function

```
void FAnimNextConvertRootMotionToWorldSpaceTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 332–444

```
334 Объявляет — using namespace UE::UAF;
335 Объявляет — using namespace UE::MovieScene;
338 Если (CaptureAnimSpaceRoot)
340   Записывает в *CaptureAnimSpaceRoot значение FTransform::Identity
342 Если (CaptureAnimSpaceAccumulated)
344   Записывает в *CaptureAnimSpaceAccumulated значение FTransform::Identity
347 Если (VM.GetActiveNamedSet())
350   Завершает вызов без значения
353 Если (!EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes | EEvaluationFlags::Trajectory))
355   Завершает вызов без значения
358 Объявляет — TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValueMutable<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0);
359 Если (!Keyframe || !Keyframe->IsValid())
361   Завершает вызов без значения
364 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
366 Объявляет — FTransformAnimationAttribute* RootMotionAttribute = (*Keyframe)->Attributes.Find<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId);
367 Если (!RootMotionAttribute)
369   Завершает вызов без значения
372 Объявляет — FTransform RelativeTransform = EnumHasAnyFlags(Conversions, ESpaceConversions::RootTransformOverride) ? RootTransform : RootMotionAttribute->Value;
376 Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotionData = WeakRootMotionData.Pin();
383 Объявляет — FTransform Delta = RelativeTransform * InitialAnimRootTransform.Inverse();
385 Если (EnumHasAnyFlags(Conversions, ESpaceConversions::RootTransformOffset))
387   Обновляет Delta операцией *= с FTransform(-RootOffsetOrigin)
388   Записывает в Delta значение Delta * RootTransform
389   Обновляет Delta операцией *= с FTransform(RootOffsetOrigin)
392 Записывает в RelativeTransform значение Delta * AnimSpaceAccumulatedTransform
394 Если (EnumHasAnyFlags(Conversions, ESpaceConversions::BoneMatchOffset))
396   Записывает в RelativeTransform значение RelativeTransform * BoneMatchTransform
399 Если (CaptureAnimSpaceRoot)
401   Записывает в *CaptureAnimSpaceRoot значение RelativeTransform
403 Если (CaptureAnimSpaceAccumulated)
405   Записывает в *CaptureAnimSpaceAccumulated значение AnimSpaceAccumulatedTransform
408 Если (RootMotionData && EnumHasAnyFlags(Conversions, ESpaceConversions::ComponentToActorRotation))
410   Объявляет — TOptional<FQuat> InverseMeshToActorRotation = RootMotionData->GetInverseMeshToActorRotation();
411   Если (InverseMeshToActorRotation.IsSet())
413     Вызывает RelativeTransform.SetTranslation(InverseMeshToActorRotation.GetValue() * RelativeTransform.GetTranslation())
417 Если (RootMotionData && EnumHasAnyFlags(Conversions, ESpaceConversions::AnimationToWorld))
419   Обновляет RelativeTransform операцией *= с RootMotionData->ActorTransform
421 Иначе
421   Если (EnumHasAnyFlags(Conversions, ESpaceConversions::TransformOriginToWorld))
423     Обновляет RelativeTransform операцией *= с TransformOrigin
426 Если (EnumHasAnyFlags(Conversions, ESpaceConversions::WorldSpaceComponentTransformCompensation) && RootMotionData)
428   Если (RootMotionData->bComponentSpaceRoot)
432     Записывает в RelativeTransform значение RelativeTransform * RootMotionData->ActorTransform.Inverse() * RootMotionData->ComponentToActorTransform * RootMotionData->ActorTransform
435   Иначе
437     Записывает в RelativeTransform значение RootMotionData->ComponentToActorTransform * RelativeTransform
441 Вызывает RelativeTransform.NormalizeRotation()
443 Записывает в RootMotionAttribute->Value значение RelativeTransform
```

<a id="sym-274308"></a>

## FAnimNextStoreRootTransformTask::FAnimNextStoreRootTransformTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 446 · function

```
FAnimNextStoreRootTransformTask::FAnimNextStoreRootTransformTask(const TSharedPtr<FMovieSceneMixerRootMotionComponentData> & InRootMotionData,bool bInComponentHasKeyedTransform,bool bInRootComponentHasKeyedTransform)
```

AST · строки 446–452

```
447 Инициализирует — : WeakRootMotionData(InRootMotionData) , bComponentHasKeyedTransform(bInComponentHasKeyedTransform) , bRootComponentHasKeyedTransform(bInRootComponentHasKeyedTransform)
450 Пустое тело функции.
```

<a id="sym-274309"></a>

## FAnimNextStoreRootTransformTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 454 · function

```
FAnimNextStoreRootTransformTask FAnimNextStoreRootTransformTask::Make(const TSharedPtr<FMovieSceneMixerRootMotionComponentData> & InRootMotionData,bool bInComponentHasKeyedTransform,bool bInRootComponentHasKeyedTransform)
```

Возвращает результат FAnimNextStoreRootTransformTask с аргументами InRootMotionData, bInComponentHasKeyedTransform, bInRootComponentHasKeyedTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает FAnimNextStoreRootTransformTask(InRootMotionData, bInComponentHasKeyedTransform, bInRootComponentHasKeyedTransform)
```

<a id="sym-274310"></a>

## FAnimNextStoreRootTransformTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 460 · function

```
void FAnimNextStoreRootTransformTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 460–610

```
462 Объявляет — using namespace UE::UAF;
463 Объявляет — using namespace UE::MovieScene;
465 Если (VM.GetActiveNamedSet())
468   Завершает вызов без значения
471 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
473 Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotionData = WeakRootMotionData.Pin();
474 Если (!RootMotionData.IsValid() || !EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes | EEvaluationFlags::Trajectory))
476   Завершает вызов без значения
479 Объявляет — TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValueMutable<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0);
480 Если (!Keyframe || !Keyframe->IsValid())
482   Завершает вызов без значения
485 Объявляет — FTransformAnimationAttribute* RootMotionAttribute = (*Keyframe)->Attributes.Find<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId);
486 Если (!RootMotionAttribute)
488   Завершает вызов без значения
491 Объявляет — const EMovieSceneRootMotionDestination FinalDestination = bForceRootBoneDestination ? EMovieSceneRootMotionDestination::RootBone : RootMotionData->RootDestination;
495 Объявляет — FTransform RootTransform = ConvertRootAttributeToComponentSpace(RootMotionAttribute->Value, *RootMotionData);
497 Объявляет — const int32 RootBoneIndex = (*Keyframe)->Pose.GetRefPose().GetLODBoneIndexFromSkeletonBoneIndex(0);
499 Выбор ветви — switch (FinalDestination)
501   Ветка EMovieSceneRootMotionDestination::Discard
502     Если (RootBoneIndex != INDEX_NONE)
504       Записывает в (*Keyframe)->Pose.LocalTransformsView[RootBoneIndex] значение FTransform::Identity
506     Завершает вызов без значения
508   Ветка EMovieSceneRootMotionDestination::RootBone
509     Если (RootBoneIndex != INDEX_NONE)
511       Записывает в (*Keyframe)->Pose.LocalTransformsView[RootBoneIndex] значение RootTransform
513       Если (bForceRootBoneDestination)
517         Вызывает (*Keyframe)->Attributes.Remove<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId)
518         Вызывает (*Keyframe)->Attributes.Remove<FFloatAnimationAttribute>(AnimMixerComponents->RootTransformWeightAttributeId)
519         Вызывает (*Keyframe)->Attributes.Remove<FIntegerAnimationAttribute>(AnimMixerComponents->RootTransformIsAuthoritativeAttributeId)
522     Завершает вызов без значения
524   Ветка EMovieSceneRootMotionDestination::Component
525   Ветка EMovieSceneRootMotionDestination::Actor
526   Ветка EMovieSceneRootMotionDestination::Attribute
527     Выходит из ближайшего цикла или switch — break;
531 Объявляет — const FFloatAnimationAttribute* RootMotionWeight = (*Keyframe)->Attributes.Find<FFloatAnimationAttribute>(AnimMixerComponents->RootTransformWeightAttributeId);
532 Объявляет — const float TransformWeight = RootMotionWeight ? RootMotionWeight->Value : 1.f;
538 Если (const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get())
540   Объявляет — FTransform RootMotionDelta;
541   Если (RootMotionProvider->ExtractRootMotion((*Keyframe)->Attributes, RootMotionDelta))
543     Объявляет — const FTransform ActorHeadingTransform = RootMotionData->ActorTransform;
545     Объявляет — TOptional<FQuat> InverseMeshToActorRotation = RootMotionData->GetInverseMeshToActorRotation();
546     Если (InverseMeshToActorRotation.IsSet())
549       Вызывает RootMotionDelta.SetTranslation(InverseMeshToActorRotation.GetValue() * RootMotionDelta.GetTranslation())
553     Объявляет — const FTransform LocomotionDelta = RootMotionDelta;
554     Объявляет — const FTransform DesiredRootDelta = RootTransform * ActorHeadingTransform.Inverse();
556     Объявляет — FTransform BlendResult(FMath::Lerp(RootMotionDelta.GetTranslation(), DesiredRootDelta.GetTranslation(), TransformWeight));
557     Вызывает BlendResult.SetRotation(FQuat::Slerp(RootMotionDelta.GetRotation(), DesiredRootDelta.GetRotation(), TransformWeight))
560     Записывает в RootMotionDelta значение BlendResult
561     Если (InverseMeshToActorRotation.IsSet())
564       Вызывает RootMotionDelta.SetTranslation(InverseMeshToActorRotation->Inverse() * RootMotionDelta.GetTranslation())
567     Ветка препроцессора — #if ENABLE_VISUAL_LOG
568       Если (FVisualLogger::IsRecording())
570         Объявляет — static const TCHAR* LogName = TEXT("MovieSceneRootMotion");
571         Объявляет — USceneComponent* Component = RootMotionData->OriginalBoundObject.Get();
573         Объявляет — auto DrawMarker = [Component](const FTransform& Transform, const FColor& Color, auto&&... Args) { FVector Dir(50.f, 0.f, 0.f); UE_VLOG_CIRCLE(Component, LogName, Display, Transform.GetLocation(), FVector::UpVector, 10.f, Color, Args...); UE_VLOG_ARROW(Component, LogName, Display, Transform.GetLocation(), Transform.GetLocation() + Transform.GetRotation()*Dir, Color, TEXT("")); };
581         Вызывает DrawMarker(ActorHeadingTransform, FColorList::Black, TEXT("Actor"))
582         Вызывает DrawMarker(RootTransform, FColorList::Blue, TEXT("Sequencer (%.2f%%"), TransformWeight *100.f)
583         Вызывает DrawMarker(LocomotionDelta * ActorHeadingTransform, FColorList::Red, TEXT("Locomotion %.2f%%"), (1.f-TransformWeight)*100.f)
584         Вызывает DrawMarker(BlendResult * ActorHeadingTransform, FColorList::Green, TEXT("Result"))
588     Вызывает RootMotionProvider->OverrideRootMotion(RootMotionDelta, (*Keyframe)->Attributes)
593 Записывает в RootMotionData->AppliedRootMotionOffset значение RootTransform * RootMotionData->ActorTransform.Inverse()
595 Если (FinalDestination != EMovieSceneRootMotionDestination::Attribute)
597   Объявляет — TWeakPtr<FMovieSceneMixerRootMotionComponentData> WeakRootMotion = RootMotionData;
599   Объявляет — auto ApplyRootMotion = [RootTransform, WeakTarget = RootMotionData->Target] { SCOPED_NAMED_EVENT(UAF_StoreRootTransformTask_ApplyRootMotion, FColor::Orange); USceneComponent* TargetComponent = WeakTarget.Get(); if (TargetComponent && !GActorMovementTracker.IsActive()) { TargetComponent->SetRelativeLocationAndRotation(RootTransform.GetLocation(), RootTransform.GetRotation().Rotator()); } };
608   Вызывает FAnimNextModuleInstance::RunTaskOnGameThread(MoveTemp(ApplyRootMotion))
```

<a id="sym-274311"></a>

## FAnimNextStoreRootTransformTask::Execute::__anon26793d900102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 574 · function

```
FAnimNextStoreRootTransformTask::Execute::__anon26793d900102(const FTransform& Transform, const FColor& Color, auto&&... Args)
```

Лямбда AST · строки 574–579

```
573 Захват лямбды — [Component]
575 Объявляет — FVector Dir(50.f, 0.f, 0.f);
577 Вызывает UE_VLOG_CIRCLE(Component, LogName, Display, Transform.GetLocation(), FVector::UpVector, 10.f, Color, Args...)
578 Вызывает UE_VLOG_ARROW(Component, LogName, Display, Transform.GetLocation(), Transform.GetLocation() + Transform.GetRotation()*Dir, Color, TEXT(""))
```

<a id="sym-274312"></a>

## FAnimNextStoreRootTransformTask::Execute::__anon26793d900202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 600 · function

```
FAnimNextStoreRootTransformTask::Execute::__anon26793d900202
```

Лямбда AST · строки 600–607

```
599 Захват лямбды — [RootTransform, WeakTarget = RootMotionData->Target]
601 Вызывает SCOPED_NAMED_EVENT(UAF_StoreRootTransformTask_ApplyRootMotion, FColor::Orange)
602 Объявляет — USceneComponent* TargetComponent = WeakTarget.Get();
603 Если (TargetComponent && !GActorMovementTracker.IsActive())
605   Вызывает TargetComponent->SetRelativeLocationAndRotation(RootTransform.GetLocation(), RootTransform.GetRotation().Rotator())
```

<a id="sym-274313"></a>

## FAnimNextSetRootTransformAttributeTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 612 · function

```
FAnimNextSetRootTransformAttributeTask FAnimNextSetRootTransformAttributeTask::Make(const FTransform & InTransform)
```

AST · строки 612–617

```
614 Объявляет — FAnimNextSetRootTransformAttributeTask Task;
615 Записывает в Task.Transform значение InTransform
616 Возвращает Task
```

<a id="sym-274314"></a>

## FAnimNextSetRootTransformAttributeTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 619 · function

```
void FAnimNextSetRootTransformAttributeTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 619–641

```
621 Объявляет — using namespace UE::UAF;
622 Объявляет — using namespace UE::MovieScene;
624 Если (!EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes | EEvaluationFlags::Trajectory))
626   Завершает вызов без значения
629 Объявляет — TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValueMutable<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0);
630 Если (!Keyframe || !Keyframe->IsValid())
632   Завершает вызов без значения
635 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
638 Объявляет — FTransformAnimationAttribute* RootMotionAttribute = (*Keyframe)->Attributes.FindOrAdd<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId);
640 Записывает в RootMotionAttribute->Value значение Transform
```

<a id="sym-274315"></a>

## FAnimNextBakeRootAttributeToBoneTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 643 · function

```
FAnimNextBakeRootAttributeToBoneTask FAnimNextBakeRootAttributeToBoneTask::Make(const TSharedPtr<FMovieSceneMixerRootMotionComponentData> & InRootMotionData)
```

AST · строки 643–648

```
645 Объявляет — FAnimNextBakeRootAttributeToBoneTask Task;
646 Записывает в Task.WeakRootMotionData значение InRootMotionData
647 Возвращает Task
```

<a id="sym-274316"></a>

## FAnimNextBakeRootAttributeToBoneTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 650 · function

```
void FAnimNextBakeRootAttributeToBoneTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 650–692

```
652 Объявляет — using namespace UE::UAF;
653 Объявляет — using namespace UE::MovieScene;
655 Если (VM.GetActiveNamedSet())
657   Завершает вызов без значения
660 Если (!EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
662   Завершает вызов без значения
665 Объявляет — TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValueMutable<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0);
666 Если (!Keyframe || !Keyframe->IsValid())
668   Завершает вызов без значения
671 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
672 Объявляет — const FTransformAnimationAttribute* RootMotionAttribute = (*Keyframe)->Attributes.Find<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId);
674 Если (!RootMotionAttribute)
676   Завершает вызов без значения
679 Объявляет — const int32 RootBoneIndex = (*Keyframe)->Pose.GetRefPose().GetLODBoneIndexFromSkeletonBoneIndex(0);
680 Если (RootBoneIndex == INDEX_NONE)
682   Завершает вызов без значения
685 Объявляет — FTransform RootTransform = RootMotionAttribute->Value;
686 Если (TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotionData = WeakRootMotionData.Pin())
688   Записывает в RootTransform значение ConvertRootAttributeToComponentSpace(RootTransform, *RootMotionData)
691 Записывает в (*Keyframe)->Pose.LocalTransformsView[RootBoneIndex] значение RootTransform
```

<a id="sym-274317"></a>

## FAnimNextResetRootBoneTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 694 · function

```
FAnimNextResetRootBoneTask FAnimNextResetRootBoneTask::Make()
```

Возвращает результат FAnimNextResetRootBoneTask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает FAnimNextResetRootBoneTask()
```

<a id="sym-274318"></a>

## FAnimNextResetRootBoneTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 699 · function

```
void FAnimNextResetRootBoneTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 699–724

```
701 Объявляет — using namespace UE::UAF;
703 Если (VM.GetActiveNamedSet())
705   Завершает вызов без значения
708 Если (!EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
710   Завершает вызов без значения
713 Объявляет — TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValueMutable<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 1);
714 Если (!Keyframe || !Keyframe->IsValid())
716   Завершает вызов без значения
719 Объявляет — const int32 RootBoneIndex = (*Keyframe)->Pose.GetRefPose().GetLODBoneIndexFromSkeletonBoneIndex(0);
720 Если (RootBoneIndex != INDEX_NONE)
722   Записывает в (*Keyframe)->Pose.LocalTransformsView[RootBoneIndex] значение FTransform::Identity
```

<a id="sym-274319"></a>

## FAnimNextExtractRootMotionTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 726 · function

```
FAnimNextExtractRootMotionTask FAnimNextExtractRootMotionTask::Make(EMovieSceneRootMotionSource InSource)
```

AST · строки 726–731

```
728 Объявляет — FAnimNextExtractRootMotionTask Task;
729 Записывает в Task.Source значение InSource
730 Возвращает Task
```

<a id="sym-274320"></a>

## FAnimNextExtractRootMotionTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 733 · function

```
void FAnimNextExtractRootMotionTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 733–824

```
735 Объявляет — using namespace UE::UAF;
736 Объявляет — using namespace UE::MovieScene;
738 Если (VM.GetActiveNamedSet())
740   Завершает вызов без значения
743 Если (!EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones | EEvaluationFlags::Attributes | EEvaluationFlags::Trajectory))
745   Завершает вызов без значения
748 Объявляет — TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValueMutable<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0);
749 Если (!Keyframe || !Keyframe->IsValid())
751   Завершает вызов без значения
754 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
756 Объявляет — const int32 RootLODIndex = (*Keyframe)->Pose.GetRefPose().GetLODBoneIndexFromSkeletonBoneIndex(0);
757 Если (RootLODIndex == INDEX_NONE)
759   Завершает вызов без значения
762 Объявляет — const int32 NumBones = (*Keyframe)->Pose.LocalTransformsView.Num();
763 Объявляет — int32 SourceLODIndex = RootLODIndex;
765 Если (Source == EMovieSceneRootMotionSource::FirstAnimatedChild)
768   Объявляет — const TArrayView<const FBoneIndexType> ParentMap = (*Keyframe)->Pose.GetLODBoneIndexToParentLODBoneIndexMap();
770   Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
772     Если (ParentMap.IsValidIndex(BoneIdx) && ParentMap[BoneIdx] == RootLODIndex)
775       Объявляет — FTransform BoneTransform = (*Keyframe)->Pose.LocalTransformsView[BoneIdx];
776       Если (!BoneTransform.GetTranslation().IsNearlyZero())
778         Записывает в SourceLODIndex значение BoneIdx
779         Выходит из ближайшего цикла или switch — break;
785 Если (SourceLODIndex < 0 || SourceLODIndex >= NumBones)
787   Завершает вызов без значения
790 Объявляет — const auto& RefPose = (*Keyframe)->Pose.GetRefPose();
791 Объявляет — FTransform SourceBoneTransform = (*Keyframe)->Pose.LocalTransformsView[SourceLODIndex];
797 Объявляет — FTransform RootMotionTransform;
798 Если (SourceLODIndex != RootLODIndex)
800   Объявляет — FTransform RefTransform = RefPose.ReferenceLocalTransforms[SourceLODIndex];
801   Записывает в RootMotionTransform значение RefTransform.Inverse() * SourceBoneTransform
805   Объявляет — FQuat Swing, Twist;
806   Вызывает RootMotionTransform.GetRotation().ToSwingTwist(FVector::UpVector, Swing, Twist)
807   Вызывает RootMotionTransform.SetRotation(Twist)
809   Записывает в (*Keyframe)->Pose.LocalTransformsView[SourceLODIndex] значение RefTransform
811 Иначе
813   Записывает в RootMotionTransform значение SourceBoneTransform
814   Записывает в (*Keyframe)->Pose.LocalTransformsView[SourceLODIndex] значение FTransform::Identity
817 Объявляет — FTransformAnimationAttribute* RootMotionAttribute = (*Keyframe)->Attributes.FindOrAdd<FTransformAnimationAttribute>(AnimMixerComponents->RootTransformAttributeId);
819 Объявляет — FFloatAnimationAttribute* RootMotionWeight = (*Keyframe)->Attributes.FindOrAdd<FFloatAnimationAttribute>(AnimMixerComponents->RootTransformWeightAttributeId);
822 Записывает в RootMotionAttribute->Value значение RootMotionTransform
823 Записывает в RootMotionWeight->Value значение 1.f
```

<a id="sym-274321"></a>

## UMovieSceneRootMotionSystem::UMovieSceneRootMotionSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 826 · function

```
UMovieSceneRootMotionSystem::UMovieSceneRootMotionSystem(const FObjectInitializer & ObjInit)
```

AST · строки 826–852

```
827 Инициализирует — : Super(ObjInit)
829 Объявляет — using namespace UE::MovieScene;
831 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
833 Записывает в RelevantComponent значение AnimMixerComponents->MixerRootMotion
834 Записывает в Phase значение ESystemPhase::Instantiation | ESystemPhase::Scheduling
836 Обновляет SystemCategories операцией |= с FSystemInterrogator::GetExcludedFromInterrogationCategory()
838 Если (HasAnyFlags(RF_ClassDefaultObject))
841   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneAnimMixerSystem::StaticClass())
845   Вызывает DefineImplicitPrerequisite(UMovieSceneGenericBoundObjectInstantiator::StaticClass(), GetClass())
847   Вызывает DefineImplicitPrerequisite(UByteChannelEvaluatorSystem::StaticClass(), GetClass())
848   Вызывает DefineImplicitPrerequisite(UDoubleChannelEvaluatorSystem::StaticClass(), GetClass())
849   Вызывает DefineImplicitPrerequisite(UMovieScenePiecewiseDoubleBlenderSystem::StaticClass(), GetClass())
850   Вызывает DefineImplicitPrerequisite(UMovieSceneComponentTransformSystem::StaticClass(), GetClass())
```

<a id="sym-274322"></a>

## UMovieSceneRootMotionSystem::IsTransformKeyed

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 854 · function

```
bool UMovieSceneRootMotionSystem::IsTransformKeyed(const FObjectKey & Object) const
```

Возвращает результат ObjectsWithTransforms.Contains с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–857

```
856 Возвращает ObjectsWithTransforms.Contains(Object)
```

<a id="sym-274323"></a>

## UMovieSceneRootMotionSystem::OnLink

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 859 · function

```
void UMovieSceneRootMotionSystem::OnLink()
```

AST · строки 859–865

```
861 Объявляет — UMovieSceneAnimMixerSystem* AnimMixer = Linker->LinkSystem<UMovieSceneAnimMixerSystem>();
862 Вызывает Linker->SystemGraph.AddReference(AnimMixer, this)
864 Вызывает UE::MovieScene::GActorMovementTracker.Initialize()
```

<a id="sym-274324"></a>

## UMovieSceneRootMotionSystem::OnRun

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 867 · function

```
void UMovieSceneRootMotionSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 867–1025

```
869 Объявляет — using namespace UE::MovieScene;
871 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
872 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
873 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
874 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
876 Если (Runner->GetCurrentPhase() == ESystemPhase::Instantiation)
878   Объявляет — UMovieSceneAnimMixerSystem* AnimMixer = Linker->FindSystem<UMovieSceneAnimMixerSystem>();
879   Если (!AnimMixer)
882     Завершает вызов без значения
886   Вызывает FEntityTaskBuilder() .Write(AnimMixerComponents->MixerRootMotion) .FilterAll({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerEntity( &Linker->EntityManager, [](TSharedPtr<FMovieSceneMixerRootMotionComponentData>& OutRootMotion) { OutRootMotion = nullptr; } )
897   Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->RootInstanceHandle) .Read(BuiltInComponents->BoundObjectKey) .Read(BuiltInComponents->BoundObject) .ReadOptional(AnimMixerComponents->GapBehavior) .ReadOptional(AnimMixerComponents->EntityOwner) .Write(AnimMixerComponents->Target) .Write(AnimMixerComponents->MixerRootMotion) .FilterAll({ AnimMixerComponents->RootDestination, BuiltInComponents->Tags.NeedsLink }) .Iterate_PerAllocation( &Linker->EntityManager, [this, AnimMixer, BuiltInComponents]( FEntityAllocationIteratorItem Item, TRead<FMovieSceneEntityID> EntityIDs, TRead<FRootInstanceHandle> RootInstanceHandles, TRead<FObjectKey> BoundObjectKeys, TRead<UObject*> BoundObjects, TReadOptional<EMovieSceneRootMotionGapBehavior> GapBehaviors, TReadOptional<FObjectKey> EntityOwners, TWrite<TInstancedStruct<FMovieSceneMixedAnimationTarget>> OutTargets, TWrite<TSharedPtr<FMovieSceneMixerRootMotionComponentData>> OutRootMotions) { const FEntityAllocation* Allocation = Item.GetAllocation(); const int32 Num = Allocation->Num(); // @todo: figure out restore state semantics with root motion const bool bWantsRestore = false; const bool bCapturePreAnimatedState = Linker->PreAnimatedState.IsCapturingGlobalState() || bWantsRestore; FPreAnimatedEntityCaptureSource* EntityMetaData = nullptr; TSharedPtr<FPreAnimatedComponentTransformStorage> ComponentTransformStorage; if (bCapturePreAnimatedState) { EntityMetaData = Linker->PreAnimatedState.GetOrCreateEntityMetaData(); ComponentTransformStorage = Linker->PreAnimatedState.GetOrCreateStorage<FPreAnimatedComponentTransformStorage>(); } static const FName PreAnimatedTransformName("Transform"); for (int32 Index = 0; Index < Num; ++Index) { USceneComponent* BoundObject = Cast<USceneComponent>(BoundObjects[Index]); if (!BoundObject) { continue; } if (bCapturePreAnimatedState) { const FMovieSceneEntityID EntityID = EntityIDs[Index]; const FRootInstanceHandle RootInstanceHandle = RootInstanceHandles[Index]; const FCachePreAnimatedValueParams CacheParams; // Track transform for the component and the root component FPreAnimatedStateEntry Entry = ComponentTransformStorage->MakeEntry(BoundObject, PreAnimatedTransformName); EntityMetaData->BeginTrackingEntity(Entry, EntityID, RootInstanceHandle, bWantsRestore); ComponentTransformStorage->CachePreAnimatedTransform(CacheParams, BoundObject); USceneComponent* RootComponent = BoundObject->GetOwner()->GetRootComponent(); if (RootComponent && RootComponent != BoundObject) { FPreAnimatedStateEntry RootEntry = ComponentTransformStorage->MakeEntry(RootComponent, PreAnimatedTransformName); EntityMetaData->BeginTrackingEntity(RootEntry, EntityID, RootInstanceHandle, bWantsRestore); ComponentTransformStorage->CachePreAnimatedTransform(CacheParams, RootComponent); } } FObjectKey BoundObjectKey = BoundObjectKeys[Index]; TInstancedStruct<FMovieSceneMixedAnimationTarget>& OutTarget = OutTargets[Index]; TSharedPtr<FMovieSceneMixerRootMotionComponentData>& OutRootMotion = OutRootMotions[Index]; // For new entities, we 'resolve' the animation target so if 'Automatic' is picked we choose the right one automatically. OutTarget = UMovieSceneAnimMixerSystem::ResolveAnimationTarget(BoundObjectKey, OutTarget); FMovieSceneAnimMixerKey Key{BoundObjectKey, OutTarget}; if (OutRootMotion) { AnimMixer->AssignRootMotion(BoundObjectKey, OutRootMotion); } else if (TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = AnimMixer->FindRootMotion(BoundObjectKey)) { OutRootMotion = RootMotion; } else { // Make a new one OutRootMotion = MakeShared<FMovieSceneMixerRootMotionComponentData>(); AnimMixer->AssignRootMotion(BoundObjectKey, OutRootMotion); } USceneComponent* Target = Cast<USceneComponent>(BoundObjectKey.ResolveObjectPtr()); OutRootMotion->OriginalBoundObject = Target; // Store gap behavior data from the root motion section entity if (GapBehaviors.IsValid()) { OutRootMotion->GapBehavior = GapBehaviors[Index]; } if (EntityOwners.IsValid()) { UMovieSceneRootMotionSection* Section = Cast<UMovieSceneRootMotionSection>(EntityOwners[Index].ResolveObjectPtr()); OutRootMotion->WeakRootMotionSection = Section; } } } )
1006 Вызывает ObjectsWithTransforms.Reset()
1009 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObjectKey) .FilterAll({ TrackComponents->ComponentTransform.PropertyTag, BuiltInComponents->CustomPropertyIndex }) .FilterNone({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerAllocation(&Linker->EntityManager, [this](const FEntityAllocation* Allocation, const FObjectKey* RootMotionTargets) { const int32 Num = Allocation->Num(); for (int32 Index = 0; Index < Num; ++Index) { this->ObjectsWithTransforms.Add(RootMotionTargets[Index]); } } )
1024 Вызывает ObjectsWithTransforms.Shrink()
```

<a id="sym-274325"></a>

## UMovieSceneRootMotionSystem::OnRun::__anon26793d900302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 891 · function

```
UMovieSceneRootMotionSystem::OnRun::__anon26793d900302(TSharedPtr<FMovieSceneMixerRootMotionComponentData>& OutRootMotion)
```

Лямбда AST · строки 891–893

```
890 Захват лямбды — []
892 Записывает в OutRootMotion значение nullptr
```

<a id="sym-274326"></a>

## UMovieSceneRootMotionSystem::OnRun::__anon26793d900402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 918 · function

```
UMovieSceneRootMotionSystem::OnRun::__anon26793d900402( FEntityAllocationIteratorItem Item, TRead<FMovieSceneEntityID> EntityIDs, TRead<FRootInstanceHandle> RootInstanceHandles, TRead<FObjectKey> BoundObjectKeys, TRead<UObject*> BoundObjects, TReadOptional<EMovieSceneRootMotionGapBehavior> GapBehaviors, TReadOptional<FObjectKey> EntityOwners, TWrite<TInstancedStruct<FMovieSceneMixedAnimationTarget>> OutTargets, TWrite<TSharedPtr<FMovieSceneMixerRootMotionComponentData>> OutRootMotions)
```

Лямбда AST · строки 918–1002

```
908 Захват лямбды — [this, AnimMixer, BuiltInComponents]
919 Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
920 Объявляет — const int32 Num = Allocation->Num();
924 Объявляет — const bool bWantsRestore = false;
925 Объявляет — const bool bCapturePreAnimatedState = Linker->PreAnimatedState.IsCapturingGlobalState() || bWantsRestore;
927 Объявляет — FPreAnimatedEntityCaptureSource* EntityMetaData = nullptr;
928 Объявляет — TSharedPtr<FPreAnimatedComponentTransformStorage> ComponentTransformStorage;
929 Если (bCapturePreAnimatedState)
931   Записывает в EntityMetaData значение Linker->PreAnimatedState.GetOrCreateEntityMetaData()
932   Записывает в ComponentTransformStorage значение Linker->PreAnimatedState.GetOrCreateStorage<FPreAnimatedComponentTransformStorage>()
935 Объявляет — static const FName PreAnimatedTransformName("Transform");
936 Цикл — for (int32 Index = 0; Index < Num; ++Index)
938   Объявляет — USceneComponent* BoundObject = Cast<USceneComponent>(BoundObjects[Index]);
939   Если (!BoundObject)
941     Переходит к следующей итерации — continue;
944   Если (bCapturePreAnimatedState)
946     Объявляет — const FMovieSceneEntityID EntityID = EntityIDs[Index];
947     Объявляет — const FRootInstanceHandle RootInstanceHandle = RootInstanceHandles[Index];
948     Объявляет — const FCachePreAnimatedValueParams CacheParams;
951     Объявляет — FPreAnimatedStateEntry Entry = ComponentTransformStorage->MakeEntry(BoundObject, PreAnimatedTransformName);
952     Вызывает EntityMetaData->BeginTrackingEntity(Entry, EntityID, RootInstanceHandle, bWantsRestore)
953     Вызывает ComponentTransformStorage->CachePreAnimatedTransform(CacheParams, BoundObject)
955     Объявляет — USceneComponent* RootComponent = BoundObject->GetOwner()->GetRootComponent();
956     Если (RootComponent && RootComponent != BoundObject)
958       Объявляет — FPreAnimatedStateEntry RootEntry = ComponentTransformStorage->MakeEntry(RootComponent, PreAnimatedTransformName);
959       Вызывает EntityMetaData->BeginTrackingEntity(RootEntry, EntityID, RootInstanceHandle, bWantsRestore)
960       Вызывает ComponentTransformStorage->CachePreAnimatedTransform(CacheParams, RootComponent)
964   Объявляет — FObjectKey BoundObjectKey = BoundObjectKeys[Index];
965   Объявляет — TInstancedStruct<FMovieSceneMixedAnimationTarget>& OutTarget = OutTargets[Index];
966   Объявляет — TSharedPtr<FMovieSceneMixerRootMotionComponentData>& OutRootMotion = OutRootMotions[Index];
969   Записывает в OutTarget значение UMovieSceneAnimMixerSystem::ResolveAnimationTarget(BoundObjectKey, OutTarget)
971   Объявляет — FMovieSceneAnimMixerKey Key{BoundObjectKey, OutTarget};
973   Если (OutRootMotion)
975     Вызывает AnimMixer->AssignRootMotion(BoundObjectKey, OutRootMotion)
977   Иначе
977     Если (TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion = AnimMixer->FindRootMotion(BoundObjectKey))
979       Записывает в OutRootMotion значение RootMotion
981     Иначе
984       Записывает в OutRootMotion значение MakeShared<FMovieSceneMixerRootMotionComponentData>()
985       Вызывает AnimMixer->AssignRootMotion(BoundObjectKey, OutRootMotion)
988   Объявляет — USceneComponent* Target = Cast<USceneComponent>(BoundObjectKey.ResolveObjectPtr());
989   Записывает в OutRootMotion->OriginalBoundObject значение Target
992   Если (GapBehaviors.IsValid())
994     Записывает в OutRootMotion->GapBehavior значение GapBehaviors[Index]
996   Если (EntityOwners.IsValid())
998     Объявляет — UMovieSceneRootMotionSection* Section = Cast<UMovieSceneRootMotionSection>(EntityOwners[Index].ResolveObjectPtr());
999     Записывает в OutRootMotion->WeakRootMotionSection значение Section
```

<a id="sym-274327"></a>

## UMovieSceneRootMotionSystem::OnRun::__anon26793d900502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 1015 · function

```
UMovieSceneRootMotionSystem::OnRun::__anon26793d900502(const FEntityAllocation* Allocation, const FObjectKey* RootMotionTargets)
```

Лямбда AST · строки 1015–1021

```
1014 Захват лямбды — [this]
1016 Объявляет — const int32 Num = Allocation->Num();
1017 Цикл — for (int32 Index = 0; Index < Num; ++Index)
1019   Вызывает this->ObjectsWithTransforms.Add(RootMotionTargets[Index])
```

<a id="sym-274328"></a>

## UMovieSceneRootMotionSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/Systems/MovieSceneRootMotionSystem.cpp, строка 1027 · function

```
void UMovieSceneRootMotionSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 1027–1075

```
1029 Объявляет — using namespace UE::MovieScene;
1031 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
1032 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
1033 Объявляет — FAnimMixerComponentTypes* AnimMixerComponents = FAnimMixerComponentTypes::Get();
1035 Объявляет — UMovieSceneAnimMixerSystem* AnimMixer = Linker->FindSystem<UMovieSceneAnimMixerSystem>();
1036 Если (!AnimMixer)
1038   Завершает вызов без значения
1041 Объявляет — FTaskID WaitForAllTransforms = FEntityTaskBuilder() .Write(BuiltInComponents->CustomPropertyIndex) .FilterAll({ TrackComponents->ComponentTransform.PropertyTag }) .Fork_PerAllocation<FNoopTask>(&Linker->EntityManager, TaskScheduler);
1047 Объявляет — FTaskID GatherRootDestinationTask = FEntityTaskBuilder() .Read(BuiltInComponents->BoundObjectKey) .Read(BuiltInComponents->ByteResult) .Write(AnimMixerComponents->RootDestination) .Write(AnimMixerComponents->MixerRootMotion) .FilterNone({ BuiltInComponents->Tags.Ignored }) .Schedule_PerEntity<FGatherRootDestinations>(&Linker->EntityManager, TaskScheduler, AnimMixer);
1056 Объявляет — FTaskParams InitialzeParams(TEXT("Initialize Root Motion"));
1057 Вызывает InitialzeParams.ForceGameThread()
1058 Записывает в InitialzeParams.bForcePropagateDownstream значение true
1059 Записывает в InitialzeParams.bForcePrePostTask значение true
1061 Объявляет — FTaskID InitializeRootMotion = FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .ReadAnyOf( BuiltInComponents->DoubleResult[0], BuiltInComponents->DoubleResult[1], BuiltInComponents->DoubleResult[2], BuiltInComponents->DoubleResult[3], BuiltInComponents->DoubleResult[4], BuiltInComponents->DoubleResult[5], BuiltInComponents->DoubleResult[6], BuiltInComponents->DoubleResult[7], BuiltInComponents->DoubleResult[8] ) .FilterAll({ TrackComponents->ComponentTransform.PropertyTag, BuiltInComponents->CustomPropertyIndex, TrackComponents->Tags.AnimMixerPoseProducer }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .SetParams(InitialzeParams) .Schedule_PerEntity<FInitializeRootMotionTask>(&Linker->EntityManager, TaskScheduler, AnimMixer);
1073 Вызывает TaskScheduler->AddPrerequisite(WaitForAllTransforms, InitializeRootMotion)
1074 Вызывает TaskScheduler->AddPrerequisite(GatherRootDestinationTask, InitializeRootMotion)
```

<a id="sym-274329"></a>

## UE::MovieScene::AnimMixerBakeEvaluation::FBakeResult::IsValid

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBakeEvaluation.h, строка 60 · function

```
bool UE::MovieScene::AnimMixerBakeEvaluation::FBakeResult::IsValid() const
```

Возвращает результат Pose.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает Pose.IsValid()
```

<a id="sym-274330"></a>

## UE::MovieScene::AnimMixerBakeEvaluation::EvaluateAtTime

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBakeEvaluation.h, строка 66 · prototype

```
FBakeResult UE::MovieScene::AnimMixerBakeEvaluation::EvaluateAtTime(UMovieSceneEntitySystemLinker * Linker,FInstanceHandle InstanceHandle,UMovieSceneAnimationMixerTrack * MixerTrack,FFrameTime Time,const FBakeFilter & Filter={})
```

[Разбор связанной реализации](symbols-0274.md#sym-273941)

Комментарий исходника

```
Evaluate the mixer at a single time, capturing results through the bake target system.
Temporarily swaps the track's target, sets a bake filter on the mixer system,
then re-evaluates the ECS and restores original state.
```

<a id="sym-274331"></a>

## UE::MovieScene::AnimMixerBakeEvaluation::EvaluateRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBakeEvaluation.h, строка 76 · prototype

```
TArray<FBakeResult> UE::MovieScene::AnimMixerBakeEvaluation::EvaluateRange(UMovieSceneEntitySystemLinker * Linker,FInstanceHandle InstanceHandle,UMovieSceneAnimationMixerTrack * MixerTrack,FFrameTime StartTime,FFrameTime FrameStep,int32 NumSamples,const FBakeFilter & Filter={})
```

[Разбор связанной реализации](symbols-0274.md#sym-273942)

Комментарий исходника

```
Evaluate the mixer at regular intervals from StartTime (inclusive) for NumSamples.
More efficient than calling EvaluateAtTime in a loop because save/restore only
happens once around the entire batch.
```

<a id="sym-274332"></a>

## UE::MovieScene::AnimMixerBoneMatching::ComputeBoneMatch

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBoneMatching.h, строка 37 · prototype

```
FMovieSceneBoneMatchData UE::MovieScene::AnimMixerBoneMatching::ComputeBoneMatch(UMovieSceneSection * TargetSection,const FMovieSceneBoneMatchData & Settings,const FBoneMatchingContext & Context)
```

[Разбор связанной реализации](symbols-0274.md#sym-273946)

Комментарий исходника

```
Compute the bone match transform for a target section.
Evaluates the ECS at the resolved match time to get both the underlying
pose (everything except the target, capped at the target's priority) and
the target section's isolated pose, then computes the selective per-axis
match offset between them.

Returns a copy of Settings with MatchTransform, bIsValid, and bIsDirty updated.
```

<a id="sym-274333"></a>

## UE::MovieScene::AnimMixerBoneMatching::DoesSectionAffectBoneMatch

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBoneMatching.h, строка 47 · prototype

```
bool UE::MovieScene::AnimMixerBoneMatching::DoesSectionAffectBoneMatch(UMovieSceneSection * UpdatedSection,UMovieSceneSection * Other,FFrameNumber MatchKeyTime,UMovieSceneSection * OtherReferenceSection)
```

[Разбор связанной реализации](symbols-0274.md#sym-273947)

Комментарий исходника

```
Returns true when an edit to UpdatedSection could affect Other's bone match
transform. Considers UpdatedSection's row index (must sit at or below Other's,
to fall within ComputeBoneMatch's underlying-pose filter) and its start frame
relative to MatchKeyTime. Always returns true when UpdatedSection is Other's
explicit ReferenceSection.
```

<a id="sym-274334"></a>

## UE::MovieScene::AnimMixerBoneMatching::PropagateRematch

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBoneMatching.h, строка 56 · prototype

```
void UE::MovieScene::AnimMixerBoneMatching::PropagateRematch(UMovieSceneSection * UpdatedSection,const FBoneMatchingContext & Context,TSet<UMovieSceneSection * > & Visited)
```

[Разбор связанной реализации](symbols-0274.md#sym-273948)

Комментарий исходника

```
Propagate bone match rebakes from UpdatedSection to every bone-matched section
on the mixer track whose underlying pose depends on it. Recurses through the
dependency chain using Visited to prevent cycles.
```

<a id="sym-274335"></a>

## FBusDependencyGraph::TopologicalSort

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBusUtils.h, строка 28 · prototype

```
TArray<int32> FBusDependencyGraph::TopologicalSort()
```

[Разбор связанной реализации](symbols-0274.md#sym-273949)

Комментарий исходника

```
Kahn's algorithm. Returns sorted node indices; nodes in cycles keep
InDegree > 0 and are excluded. Self-references are skipped.
```

<a id="sym-274336"></a>

## FBusDependencyGraph::IsReachable

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBusUtils.h, строка 31 · prototype

```
bool FBusDependencyGraph::IsReachable(FName StartBus,FName TargetBus) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273950)

Комментарий исходника

```
True if TargetBus is reachable from StartBus through dependency edges.
```

<a id="sym-274337"></a>

## FAnimMixerBusValidationResult::HasErrors

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBusUtils.h, строка 39 · function

```
bool FAnimMixerBusValidationResult::HasErrors() const
```

AST · строки 39–39

```
39 Возвращает !Errors.IsEmpty()
```

<a id="sym-274338"></a>

## FAnimMixerBusValidationResult::HasWarnings

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBusUtils.h, строка 40 · function

```
bool FAnimMixerBusValidationResult::HasWarnings() const
```

AST · строки 40–40

```
40 Возвращает !Warnings.IsEmpty()
```

<a id="sym-274339"></a>

## FAnimMixerBusValidationResult::IsClean

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBusUtils.h, строка 41 · function

```
bool FAnimMixerBusValidationResult::IsClean() const
```

AST · строки 41–41

```
41 Возвращает Errors.IsEmpty() && Warnings.IsEmpty()
```

<a id="sym-274340"></a>

## FAnimMixerBusUtils::GatherBusNamesFromSequence

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBusUtils.h, строка 49 · prototype

```
TArray<FName> FAnimMixerBusUtils::GatherBusNamesFromSequence(UMovieSceneSequence * RootSequence)
```

[Разбор связанной реализации](symbols-0274.md#sym-273954)

Комментарий исходника

```
Gather all bus names across the sequence hierarchy
```

<a id="sym-274341"></a>

## FAnimMixerBusUtils::ComputeBusEvaluationOrder

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBusUtils.h, строка 53 · prototype

```
TArray<FName> FAnimMixerBusUtils::ComputeBusEvaluationOrder(TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

[Разбор связанной реализации](symbols-0274.md#sym-273955)

Комментарий исходника

```
Build a dependency graph from mixer tracks and return topologically
sorted bus names. Cyclic buses are excluded (with an ensure).
```

<a id="sym-274342"></a>

## FAnimMixerBusUtils::ValidateBusTopology

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBusUtils.h, строка 56 · prototype

```
FAnimMixerBusValidationResult FAnimMixerBusUtils::ValidateBusTopology(TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

[Разбор связанной реализации](symbols-0274.md#sym-273956)

Комментарий исходника

```
Validate bus topology: cycles, self-references, duplicate writers, orphans.
```

<a id="sym-274343"></a>

## FAnimMixerBusUtils::WouldBusSectionCreateCycle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBusUtils.h, строка 59 · prototype

```
bool FAnimMixerBusUtils::WouldBusSectionCreateCycle(FName BusName,UMovieSceneAnimationMixerTrack * Track,TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

[Разбор связанной реализации](symbols-0274.md#sym-273957)

Комментарий исходника

```
Would adding a bus section reading BusName to Track create a cycle?
```

<a id="sym-274344"></a>

## FAnimMixerBusUtils::WouldBusTargetCreateCycle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerBusUtils.h, строка 63 · prototype

```
bool FAnimMixerBusUtils::WouldBusTargetCreateCycle(FName BusName,UMovieSceneAnimationMixerTrack * Track,TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

[Разбор связанной реализации](symbols-0274.md#sym-273958)

Комментарий исходника

```
Would setting Track's target to BusName create a cycle?
```

<a id="sym-274345"></a>

## FLayerBlendTaskBuilder::IsValid

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerComponentTypes.h, строка 37 · function

```
bool FLayerBlendTaskBuilder::IsValid() const
```

AST · строки 37–37

```
37 Возвращает static_cast<bool>(BuildTask)
```

<a id="sym-274346"></a>

## FLayerBlendTaskBuilder::Build

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerComponentTypes.h, строка 38 · function

```
TSharedPtr<FAnimNextEvaluationTask> FLayerBlendTaskBuilder::Build(double LayerWeight) const
```

AST · строки 38–38

```
38 Возвращает BuildTask ? BuildTask(LayerWeight) : nullptr
```

<a id="sym-274347"></a>

## UE::MovieScene::FAnimMixerComponentTypes::Get

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerComponentTypes.h, строка 45 · prototype

```
FAnimMixerComponentTypes * UE::MovieScene::FAnimMixerComponentTypes::Get()
```

[Разбор связанной реализации](symbols-0274.md#sym-273959)

<a id="sym-274348"></a>

## UE::MovieScene::FAnimMixerComponentTypes::Destroy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerComponentTypes.h, строка 46 · prototype

```
void UE::MovieScene::FAnimMixerComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-0274.md#sym-273960)

<a id="sym-274349"></a>

## UE::MovieScene::FAnimMixerComponentTypes::FAnimMixerComponentTypes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerComponentTypes.h, строка 91 · prototype

```
UE::MovieScene::FAnimMixerComponentTypes::FAnimMixerComponentTypes()
```

[Разбор связанной реализации](symbols-0274.md#sym-273961)

<a id="sym-274350"></a>

## FAnimMixerUtils::RegisterUAFSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerUtils.h, строка 10 · function

```
void FAnimMixerUtils::RegisterUAFSystem(UUAFComponent * InComponent)
```

AST · строки 10–16

```
12 Если (InComponent)
14   Вызывает InComponent->RegisterSystem()
```

<a id="sym-274351"></a>

## FAnimMixerUtils::UnregisterUAFSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerUtils.h, строка 18 · function

```
void FAnimMixerUtils::UnregisterUAFSystem(UUAFComponent * InComponent)
```

AST · строки 18–24

```
20 Если (InComponent)
22   Вызывает InComponent->UnregisterSystem()
```

<a id="sym-274352"></a>

## FAnimMixerUtils::SetUAFComponentModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerUtils.h, строка 26 · function

```
void FAnimMixerUtils::SetUAFComponentModule(UUAFComponent * InComponent,TObjectPtr<const UUAFSystem> InModule)
```

AST · строки 26–32

```
28 Если (InComponent)
30   Вызывает InComponent->SetAssetFromObject(InModule)
```

<a id="sym-274353"></a>

## FAnimMixerUtils::IsUAFModuleValid

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerUtils.h, строка 34 · function

```
bool FAnimMixerUtils::IsUAFModuleValid(UUAFComponent * InComponent)
```

AST · строки 34–37

```
36 Возвращает InComponent ? InComponent->IsModuleValid() : false
```

<a id="sym-274354"></a>

## FAnimMixerUtils::GetUAFModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimMixerUtils.h, строка 39 · function

```
TObjectPtr<const UUAFSystem> FAnimMixerUtils::GetUAFModule(UUAFComponent * InComponent)
```

AST · строки 39–42

```
41 Возвращает InComponent ? InComponent->GetSystemReference().GetSystem() : nullptr
```

<a id="sym-274355"></a>

## FAnimNode_SequencerMixerTarget::ApplySequencerMixedPose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimNode_SequencerMixerTarget.h, строка 25 · prototype

```
void FAnimNode_SequencerMixerTarget::ApplySequencerMixedPose(FPoseContext & Output,FName InTargetName)
```

[Разбор связанной реализации](symbols-0274.md#sym-273967)

Комментарий исходника

```
We expose this so that the anim slot node can (through IAnimGraph_SequencerMixerTargetConnector) be backwards compatible with the mixer when the mixer plugin is enabled
```

<a id="sym-274356"></a>

## FAnimNode_SequencerMixerTarget::FAnimNode_SequencerMixerTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimNode_SequencerMixerTarget.h, строка 28 · prototype

```
FAnimNode_SequencerMixerTarget::FAnimNode_SequencerMixerTarget()
```

[Разбор связанной реализации](symbols-0274.md#sym-273962)

Комментарий исходника

```
FAnimNode_Base overrides
```

<a id="sym-274357"></a>

## FAnimNode_SequencerMixerTarget::Initialize_AnyThread

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimNode_SequencerMixerTarget.h, строка 29 · prototype

```
void FAnimNode_SequencerMixerTarget::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0274.md#sym-273963)

<a id="sym-274358"></a>

## FAnimNode_SequencerMixerTarget::CacheBones_AnyThread

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimNode_SequencerMixerTarget.h, строка 30 · prototype

```
void FAnimNode_SequencerMixerTarget::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0274.md#sym-273964)

<a id="sym-274359"></a>

## FAnimNode_SequencerMixerTarget::Update_AnyThread

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimNode_SequencerMixerTarget.h, строка 31 · prototype

```
void FAnimNode_SequencerMixerTarget::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0274.md#sym-273965)

<a id="sym-274360"></a>

## FAnimNode_SequencerMixerTarget::Evaluate_AnyThread

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimNode_SequencerMixerTarget.h, строка 32 · prototype

```
void FAnimNode_SequencerMixerTarget::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0274.md#sym-273966)

<a id="sym-274361"></a>

## FAnimSubsystem_SequencerMixer::Initialize_WorkerThread

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimSubsystem_SequencerMixer.h, строка 18 · prototype

```
void FAnimSubsystem_SequencerMixer::Initialize_WorkerThread()
```

[Разбор связанной реализации](symbols-0274.md#sym-273968)

Комментарий исходника

```
FAnimSubsystemInstance interface
```

<a id="sym-274362"></a>

## FAnimSubsystem_SequencerMixer::RegisterEvalTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimSubsystem_SequencerMixer.h, строка 20 · prototype

```
void FAnimSubsystem_SequencerMixer::RegisterEvalTask(FName TargetName,TSharedPtr<FAnimNextEvaluationTask> EvalTask)
```

[Разбор связанной реализации](symbols-0274.md#sym-273969)

<a id="sym-274363"></a>

## FAnimSubsystem_SequencerMixer::GetEvalTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimSubsystem_SequencerMixer.h, строка 22 · prototype

```
const TSharedPtr<FAnimNextEvaluationTask> * FAnimSubsystem_SequencerMixer::GetEvalTask(FName TargetName) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273970)

<a id="sym-274364"></a>

## FAnimSubsystem_SequencerMixer::ResetEvalTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimSubsystem_SequencerMixer.h, строка 24 · prototype

```
void FAnimSubsystem_SequencerMixer::ResetEvalTasks()
```

[Разбор связанной реализации](symbols-0274.md#sym-273971)

<a id="sym-274365"></a>

## FAnimSubsystem_SequencerMixer::StagePendingNotifyBatches

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimSubsystem_SequencerMixer.h, строка 26 · prototype

```
void FAnimSubsystem_SequencerMixer::StagePendingNotifyBatches(FName TargetName,TArray<FSequencerMixerPendingNotifyBatch> && InBatches)
```

[Разбор связанной реализации](symbols-0274.md#sym-273972)

<a id="sym-274366"></a>

## FAnimSubsystem_SequencerMixer::ConsumePendingNotifyBatches

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/AnimSubsystem_SequencerMixer.h, строка 28 · prototype

```
TArray<FSequencerMixerPendingNotifyBatch> FAnimSubsystem_SequencerMixer::ConsumePendingNotifyBatches(FName TargetName)
```

[Разбор связанной реализации](symbols-0274.md#sym-273973)

<a id="sym-274367"></a>

## FAnimNextTransitionEvaluationTask::FAnimNextTransitionEvaluationTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/EvaluationVM/Tasks/TransitionEvaluationTask.h, строка 27 · prototype

```
FAnimNextTransitionEvaluationTask FAnimNextTransitionEvaluationTask::FAnimNextTransitionEvaluationTask()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-274368"></a>

## FAnimNextTransitionEvaluationTask::~FAnimNextTransitionEvaluationTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/EvaluationVM/Tasks/TransitionEvaluationTask.h, строка 28 · prototype

```
FAnimNextTransitionEvaluationTask::~FAnimNextTransitionEvaluationTask()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-274369"></a>

## FAnimNextTransitionEvaluationTask::Update

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/EvaluationVM/Tasks/TransitionEvaluationTask.h, строка 38 · prototype

```
void FAnimNextTransitionEvaluationTask::Update(const TSharedPtr<FAnimNextEvaluationTask> & InFromTask,const TSharedPtr<FAnimNextEvaluationTask> & InToTask,double InBlendWeight,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0274.md#sym-273974)

Комментарий исходника

```
Update the task with the current frame's data.
Called by the mixer system each frame before the task is executed.

The base implementation stores the from/to tasks and blend weight.
Derived classes should call the base implementation and then perform
any additional per-frame setup.
```

<a id="sym-274370"></a>

## FAnimNextTransitionEvaluationTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/EvaluationVM/Tasks/TransitionEvaluationTask.h, строка 44 · function

```
void FAnimNextTransitionEvaluationTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 44–44

```
44 Вызывает LowLevelFatalError(TEXT("Pure virtual not implemented (FAnimNextTransitionEvaluationTask::Execute)"))
```

<a id="sym-274371"></a>

## UMovieSceneAnimBusSection::UMovieSceneAnimBusSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimBusSection.h, строка 24 · prototype

```
UMovieSceneAnimBusSection::UMovieSceneAnimBusSection()
```

[Разбор связанной реализации](symbols-0274.md#sym-273975)

<a id="sym-274372"></a>

## UMovieSceneAnimBusSection::GetMixerItemTint

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimBusSection.h, строка 37 · function

```
FColor UMovieSceneAnimBusSection::GetMixerItemTint() const
```

AST · строки 37–40

```
39 Возвращает BusSectionTintColor
```

<a id="sym-274373"></a>

## UMovieSceneAnimBusSection::CacheChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimBusSection.h, строка 44 · prototype

```
EMovieSceneChannelProxyType UMovieSceneAnimBusSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0274.md#sym-273976)

<a id="sym-274374"></a>

## UMovieSceneAnimBusSection::ImportEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimBusSection.h, строка 45 · prototype

```
void UMovieSceneAnimBusSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0274.md#sym-273977)

<a id="sym-274375"></a>

## UMovieSceneAnimCrossfadeTransitionSection::UMovieSceneAnimCrossfadeTransitionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimCrossfadeTransitionSection.h, строка 21 · prototype

```
UMovieSceneAnimCrossfadeTransitionSection::UMovieSceneAnimCrossfadeTransitionSection(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0274.md#sym-273979)

<a id="sym-274376"></a>

## UMovieSceneAnimCrossfadeTransitionSection::InitializeDefaultCurve

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimCrossfadeTransitionSection.h, строка 32 · prototype

```
void UMovieSceneAnimCrossfadeTransitionSection::InitializeDefaultCurve()
```

[Разбор связанной реализации](symbols-0274.md#sym-273980)

Комментарий исходника

```
Initialize the blend curve with a default linear ramp from 0 to 1
```

<a id="sym-274377"></a>

## UMovieSceneAnimCrossfadeTransitionSection::CreateTransitionTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimCrossfadeTransitionSection.h, строка 35 · prototype

```
TSharedPtr<FAnimNextTransitionEvaluationTask> UMovieSceneAnimCrossfadeTransitionSection::CreateTransitionTask() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273981)

Комментарий исходника

```
~ UMovieSceneAnimTransitionSectionBase interface
```

<a id="sym-274378"></a>

## UMovieSceneAnimCrossfadeTransitionSection::GetTransitionIconStyleName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimCrossfadeTransitionSection.h, строка 36 · prototype

```
FName UMovieSceneAnimCrossfadeTransitionSection::GetTransitionIconStyleName() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273982)

<a id="sym-274379"></a>

## UMovieSceneAnimCrossfadeTransitionSection::GetTransitionDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimCrossfadeTransitionSection.h, строка 37 · prototype

```
FText UMovieSceneAnimCrossfadeTransitionSection::GetTransitionDisplayName() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273983)

<a id="sym-274380"></a>

## UMovieSceneAnimCrossfadeTransitionSection::RebuildChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimCrossfadeTransitionSection.h, строка 42 · prototype

```
void UMovieSceneAnimCrossfadeTransitionSection::RebuildChannelProxy(FMovieSceneChannelProxyData & Channels)
```

[Разбор связанной реализации](symbols-0274.md#sym-273984)

Комментарий исходника

```
~ UMovieSceneAnimTransitionSectionBase interface
```

<a id="sym-274381"></a>

## UMovieSceneAnimCrossfadeTransitionSection::GetBlendWeightChannel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimCrossfadeTransitionSection.h, строка 43 · function

```
const FMovieSceneFloatChannel * UMovieSceneAnimCrossfadeTransitionSection::GetBlendWeightChannel() const
```

Применяет унарный оператор & к BlendCurve и возвращает результат.

AST · строки 43–43

```
43 Возвращает &BlendCurve
```

<a id="sym-274382"></a>

## UMovieSceneAnimInertialDeadBlendTransitionSection::UMovieSceneAnimInertialDeadBlendTransitionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimInertialDeadBlendTransitionSection.h, строка 28 · prototype

```
UMovieSceneAnimInertialDeadBlendTransitionSection::UMovieSceneAnimInertialDeadBlendTransitionSection(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0274.md#sym-273988)

<a id="sym-274383"></a>

## UMovieSceneAnimInertialDeadBlendTransitionSection::CreateTransitionTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimInertialDeadBlendTransitionSection.h, строка 86 · prototype

```
TSharedPtr<FAnimNextTransitionEvaluationTask> UMovieSceneAnimInertialDeadBlendTransitionSection::CreateTransitionTask() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273989)

Комментарий исходника

```
~ UMovieSceneAnimTransitionSectionBase interface
```

<a id="sym-274384"></a>

## UMovieSceneAnimInertialDeadBlendTransitionSection::GetTransitionIconStyleName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimInertialDeadBlendTransitionSection.h, строка 87 · prototype

```
FName UMovieSceneAnimInertialDeadBlendTransitionSection::GetTransitionIconStyleName() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273990)

<a id="sym-274385"></a>

## UMovieSceneAnimInertialDeadBlendTransitionSection::GetTransitionDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimInertialDeadBlendTransitionSection.h, строка 88 · prototype

```
FText UMovieSceneAnimInertialDeadBlendTransitionSection::GetTransitionDisplayName() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273991)

<a id="sym-274386"></a>

## UMovieSceneAnimInertialDeadBlendTransitionSection::RebuildChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimInertialDeadBlendTransitionSection.h, строка 93 · prototype

```
void UMovieSceneAnimInertialDeadBlendTransitionSection::RebuildChannelProxy(FMovieSceneChannelProxyData & Channels)
```

[Разбор связанной реализации](symbols-0274.md#sym-273992)

Комментарий исходника

```
~ UMovieSceneAnimTransitionSectionBase interface
```

<a id="sym-274387"></a>

## UMovieSceneAnimMixerLayerWeightSection::UMovieSceneAnimMixerLayerWeightSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerLayerWeightSection.h, строка 23 · prototype

```
UMovieSceneAnimMixerLayerWeightSection::UMovieSceneAnimMixerLayerWeightSection()
```

[Разбор связанной реализации](symbols-0274.md#sym-273993)

<a id="sym-274388"></a>

## UMovieSceneAnimMixerLayerWeightSection::SetAnimMixerLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerLayerWeightSection.h, строка 27 · function

```
void UMovieSceneAnimMixerLayerWeightSection::SetAnimMixerLayer(UMovieSceneAnimationMixerLayer * InLayer)
```

Выполняет присваивание OwningLayer из InLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в OwningLayer значение InLayer
```

<a id="sym-274389"></a>

## UMovieSceneAnimMixerLayerWeightSection::SupportsVerticalDragging

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerLayerWeightSection.h, строка 30 · function

```
bool UMovieSceneAnimMixerLayerWeightSection::SupportsVerticalDragging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-274390"></a>

## UMovieSceneAnimMixerLayerWeightSection::IsVisibleInAddSectionMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerLayerWeightSection.h, строка 31 · function

```
bool UMovieSceneAnimMixerLayerWeightSection::IsVisibleInAddSectionMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-274391"></a>

## UMovieSceneAnimMixerLayerWeightSection::CacheChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerLayerWeightSection.h, строка 39 · prototype

```
EMovieSceneChannelProxyType UMovieSceneAnimMixerLayerWeightSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0274.md#sym-273994)

<a id="sym-274392"></a>

## UMovieSceneAnimMixerLayerWeightSection::ImportEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerLayerWeightSection.h, строка 40 · prototype

```
void UMovieSceneAnimMixerLayerWeightSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0274.md#sym-273995)

<a id="sym-274393"></a>

## UMovieSceneAnimMixerMaskSection::UMovieSceneAnimMixerMaskSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerMaskSection.h, строка 26 · prototype

```
UMovieSceneAnimMixerMaskSection::UMovieSceneAnimMixerMaskSection()
```

[Разбор связанной реализации](symbols-0274.md#sym-273996)

<a id="sym-274394"></a>

## UMovieSceneAnimMixerMaskSection::SetAnimMixerLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerMaskSection.h, строка 30 · function

```
void UMovieSceneAnimMixerMaskSection::SetAnimMixerLayer(UMovieSceneAnimationMixerLayer * InLayer)
```

Выполняет присваивание OwningLayer из InLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в OwningLayer значение InLayer
```

<a id="sym-274395"></a>

## UMovieSceneAnimMixerMaskSection::GetBlendMask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerMaskSection.h, строка 32 · function

```
TObjectKey<UUAFBlendMask> UMovieSceneAnimMixerMaskSection::GetBlendMask()
```

AST · строки 32–32

```
32 Возвращает BlendMask
```

<a id="sym-274396"></a>

## UMovieSceneAnimMixerMaskSection::SetBlendMask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerMaskSection.h, строка 34 · prototype

```
UE_API void UMovieSceneAnimMixerMaskSection::SetBlendMask(UObject * InMask)
```

[Разбор связанной реализации](symbols-0274.md#sym-273997)

<a id="sym-274397"></a>

## UMovieSceneAnimMixerMaskSection::SupportsVerticalDragging

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerMaskSection.h, строка 37 · function

```
bool UMovieSceneAnimMixerMaskSection::SupportsVerticalDragging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-274398"></a>

## UMovieSceneAnimMixerMaskSection::IsVisibleInAddSectionMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerMaskSection.h, строка 39 · function

```
bool UMovieSceneAnimMixerMaskSection::IsVisibleInAddSectionMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-274399"></a>

## UMovieSceneAnimMixerMaskSection::ImportEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerMaskSection.h, строка 52 · prototype

```
void UMovieSceneAnimMixerMaskSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0274.md#sym-273998)

<a id="sym-274400"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMovieSceneAnimMixer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-274401"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerModule.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPreEvaluateMixerTasks,const FAnimationUpdateContext &,UE::UAF::FEvaluationVM &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreEvaluateMixerTasks,const FAnimationUpdateContext &,UE::UAF::FEvaluationVM &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-274402"></a>

## UE::MovieScene::FMovieSceneAnimMixerModule::StartupModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerModule.h, строка 30 · prototype

```
void UE::MovieScene::FMovieSceneAnimMixerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-274000)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-274403"></a>

## UE::MovieScene::FMovieSceneAnimMixerModule::ShutdownModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerModule.h, строка 31 · prototype

```
void UE::MovieScene::FMovieSceneAnimMixerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0275.md#sym-274001)

<a id="sym-274404"></a>

## UE::MovieScene::FMovieSceneAnimMixerModule::ApplySequencerMixedPose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerModule.h, строка 33 · prototype

```
void UE::MovieScene::FMovieSceneAnimMixerModule::ApplySequencerMixedPose(FPoseContext & Output,FName InTargetName) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274002)

<a id="sym-274405"></a>

## UMovieSceneAnimMixerSettings::GetCategoryName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerSettings.h, строка 25 · prototype

```
FName UMovieSceneAnimMixerSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274003)

<a id="sym-274406"></a>

## UMovieSceneAnimMixerSettings::PostEditChangeProperty

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerSettings.h, строка 30 · prototype

```
void UMovieSceneAnimMixerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0275.md#sym-274004)

<a id="sym-274407"></a>

## UMovieSceneAnimMixerSettings::GetSectionText

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimMixerSettings.h, строка 32 · prototype

```
FText UMovieSceneAnimMixerSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274005)

<a id="sym-274408"></a>

## UMovieSceneAnimTransitionSectionBase::UMovieSceneAnimTransitionSectionBase

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 38 · prototype

```
UMovieSceneAnimTransitionSectionBase::UMovieSceneAnimTransitionSectionBase(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274006)

<a id="sym-274409"></a>

## UMovieSceneAnimTransitionSectionBase::IsValid

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 49 · prototype

```
bool UMovieSceneAnimTransitionSectionBase::IsValid() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274007)

Комментарий исходника

```
Check if this transition is structurally valid (sections exist, same row, bounded, overlap exists, neither fully contained)
```

<a id="sym-274410"></a>

## UMovieSceneAnimTransitionSectionBase::UpdateBoundsFromSourceSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 52 · prototype

```
bool UMovieSceneAnimTransitionSectionBase::UpdateBoundsFromSourceSections()
```

[Разбор связанной реализации](symbols-0275.md#sym-274009)

Комментарий исходника

```
Update this transition's bounds to match the current overlap of from/to sections
```

<a id="sym-274411"></a>

## UMovieSceneAnimTransitionSectionBase::ScaleKeysToRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 55 · prototype

```
void UMovieSceneAnimTransitionSectionBase::ScaleKeysToRange(const TRange<FFrameNumber> & OldRange,const TRange<FFrameNumber> & NewRange)
```

[Разбор связанной реализации](symbols-0275.md#sym-274010)

Комментарий исходника

```
Scale blend weight keys proportionally from old range to new range
```

<a id="sym-274412"></a>

## UMovieSceneAnimTransitionSectionBase::ComputeOverlapRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 58 · prototype

```
TRange<FFrameNumber> UMovieSceneAnimTransitionSectionBase::ComputeOverlapRange() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274008)

Комментарий исходника

```
Get the computed overlap range between from and to sections
```

<a id="sym-274413"></a>

## UMovieSceneAnimTransitionSectionBase::GetTransitionProgress

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 61 · prototype

```
float UMovieSceneAnimTransitionSectionBase::GetTransitionProgress(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274011)

Комментарий исходника

```
Get transition progress [0,1] at the given time. 0 = start of transition, 1 = end
```

<a id="sym-274414"></a>

## UMovieSceneAnimTransitionSectionBase::InitializeDefaultCurve

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 64 · function

```
void UMovieSceneAnimTransitionSectionBase::InitializeDefaultCurve()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-274415"></a>

## UMovieSceneAnimTransitionSectionBase::CreateTransitionTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 71 · prototype

```
TSharedPtr<FAnimNextTransitionEvaluationTask> UMovieSceneAnimTransitionSectionBase::CreateTransitionTask() const
```

Явное объявление · строки 71–71

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-274416"></a>

## UMovieSceneAnimTransitionSectionBase::GetBlendWeightChannel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 78 · function

```
const FMovieSceneFloatChannel * UMovieSceneAnimTransitionSectionBase::GetBlendWeightChannel() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 78–78

```
78 Возвращает nullptr
```

<a id="sym-274417"></a>

## UMovieSceneAnimTransitionSectionBase::GetTransitionIconStyleName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 84 · function

```
FName UMovieSceneAnimTransitionSectionBase::GetTransitionIconStyleName() const
```

AST · строки 84–84

```
84 Возвращает NAME_None
```

<a id="sym-274418"></a>

## UMovieSceneAnimTransitionSectionBase::GetTransitionDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 90 · function

```
FText UMovieSceneAnimTransitionSectionBase::GetTransitionDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает FText::GetEmpty()
```

<a id="sym-274419"></a>

## UMovieSceneAnimTransitionSectionBase::GetMixerItemTint

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 93 · function

```
FColor UMovieSceneAnimTransitionSectionBase::GetMixerItemTint() const
```

AST · строки 93–93

```
93 Возвращает TransitionTintColor
```

<a id="sym-274420"></a>

## UMovieSceneAnimTransitionSectionBase::SupportsVerticalDragging

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 95 · function

```
bool UMovieSceneAnimTransitionSectionBase::SupportsVerticalDragging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–95

```
95 Возвращает false
```

<a id="sym-274421"></a>

## UMovieSceneAnimTransitionSectionBase::IsVisibleInAddSectionMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 97 · function

```
bool UMovieSceneAnimTransitionSectionBase::IsVisibleInAddSectionMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-274422"></a>

## UMovieSceneAnimTransitionSectionBase::CacheChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 100 · prototype

```
EMovieSceneChannelProxyType UMovieSceneAnimTransitionSectionBase::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0275.md#sym-274012)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-274423"></a>

## UMovieSceneAnimTransitionSectionBase::IsLocalEvalDisabled

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 102 · prototype

```
bool UMovieSceneAnimTransitionSectionBase::IsLocalEvalDisabled() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274016)

<a id="sym-274424"></a>

## UMovieSceneAnimTransitionSectionBase::ImportEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 106 · prototype

```
void UMovieSceneAnimTransitionSectionBase::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0275.md#sym-274013)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-274425"></a>

## UMovieSceneAnimTransitionSectionBase::PopulateEvaluationFieldImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 107 · prototype

```
bool UMovieSceneAnimTransitionSectionBase::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-0275.md#sym-274015)

<a id="sym-274426"></a>

## UMovieSceneAnimTransitionSectionBase::RebuildChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimTransitionSectionBase.h, строка 112 · prototype

```
void UMovieSceneAnimTransitionSectionBase::RebuildChannelProxy(FMovieSceneChannelProxyData & Channels)
```

Явное объявление · строки 112–112

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-274427"></a>

## UMovieSceneAnimationMaskDecoration::UMovieSceneAnimationMaskDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMaskDecoration.h, строка 38 · prototype

```
UMovieSceneAnimationMaskDecoration::UMovieSceneAnimationMaskDecoration(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274017)

<a id="sym-274428"></a>

## UMovieSceneAnimationMaskDecoration::GetSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMaskDecoration.h, строка 40 · function

```
TArrayView<TObjectPtr<UMovieSceneSection>> UMovieSceneAnimationMaskDecoration::GetSections()
```

AST · строки 40–40

```
40 Возвращает MaskSections
```

<a id="sym-274429"></a>

## UMovieSceneAnimationMaskDecoration::CreateNewSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMaskDecoration.h, строка 42 · prototype

```
UMovieSceneSection * UMovieSceneAnimationMaskDecoration::CreateNewSection()
```

[Разбор связанной реализации](symbols-0275.md#sym-274018)

<a id="sym-274430"></a>

## UMovieSceneAnimationMaskDecoration::AddSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMaskDecoration.h, строка 44 · prototype

```
void UMovieSceneAnimationMaskDecoration::AddSection(UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0275.md#sym-274020)

<a id="sym-274431"></a>

## UMovieSceneAnimationMaskDecoration::RemoveSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMaskDecoration.h, строка 46 · prototype

```
void UMovieSceneAnimationMaskDecoration::RemoveSection(UMovieSceneSection & SectionToRemove)
```

[Разбор связанной реализации](symbols-0275.md#sym-274021)

<a id="sym-274432"></a>

## UMovieSceneAnimationMaskDecoration::SupportsMultipleSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMaskDecoration.h, строка 48 · function

```
bool UMovieSceneAnimationMaskDecoration::SupportsMultipleSections()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-274433"></a>

## UMovieSceneAnimationMaskDecoration::GetHostedSectionClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMaskDecoration.h, строка 50 · prototype

```
TSubclassOf<UMovieSceneSection> UMovieSceneAnimationMaskDecoration::GetHostedSectionClass() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274019)

<a id="sym-274434"></a>

## UMovieSceneAnimationMaskDecoration::PostEditUndo

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMaskDecoration.h, строка 56 · prototype

```
void UMovieSceneAnimationMaskDecoration::PostEditUndo()
```

[Разбор связанной реализации](symbols-0275.md#sym-274023)

<a id="sym-274435"></a>

## UMovieSceneAnimationMixerLayer::UMovieSceneAnimationMixerLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 39 · prototype

```
UMovieSceneAnimationMixerLayer::UMovieSceneAnimationMixerLayer(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274024)

<a id="sym-274436"></a>

## UMovieSceneAnimationMixerLayer::HasChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 42 · function

```
bool UMovieSceneAnimationMixerLayer::HasChildTrack() const
```

Результат определяет оператор != для левого операнда ChildTrack и правого операнда nullptr.

AST · строки 42–42

```
42 Возвращает ChildTrack != nullptr
```

<a id="sym-274437"></a>

## UMovieSceneAnimationMixerLayer::GetChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 45 · function

```
UMovieSceneTrack * UMovieSceneAnimationMixerLayer::GetChildTrack() const
```

AST · строки 45–45

```
45 Возвращает ChildTrack
```

<a id="sym-274438"></a>

## UMovieSceneAnimationMixerLayer::SetChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 48 · prototype

```
void UMovieSceneAnimationMixerLayer::SetChildTrack(UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-0275.md#sym-274025)

Комментарий исходника

```
Set the child track for this layer
```

<a id="sym-274439"></a>

## UMovieSceneAnimationMixerLayer::GetSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 51 · function

```
const TArray<TObjectPtr<UMovieSceneSection>> & UMovieSceneAnimationMixerLayer::GetSections() const
```

Границы Ctags · строки 51–51

```
51 Возвращает Sections
```

<a id="sym-274440"></a>

## UMovieSceneAnimationMixerLayer::AddSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 54 · prototype

```
void UMovieSceneAnimationMixerLayer::AddSection(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0275.md#sym-274026)

Комментарий исходника

```
Add a section reference to this layer
```

<a id="sym-274441"></a>

## UMovieSceneAnimationMixerLayer::RemoveSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 57 · prototype

```
void UMovieSceneAnimationMixerLayer::RemoveSection(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0275.md#sym-274027)

Комментарий исходника

```
Remove a section reference from this layer
```

<a id="sym-274442"></a>

## UMovieSceneAnimationMixerLayer::ContainsSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 60 · prototype

```
bool UMovieSceneAnimationMixerLayer::ContainsSection(UMovieSceneSection * Section) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274028)

Комментарий исходника

```
Check if this layer contains the given section
```

<a id="sym-274443"></a>

## UMovieSceneAnimationMixerLayer::GetNumSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 63 · function

```
int32 UMovieSceneAnimationMixerLayer::GetNumSections() const
```

Возвращает результат Sections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает Sections.Num()
```

<a id="sym-274444"></a>

## UMovieSceneAnimationMixerLayer::IsEmpty

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 66 · function

```
bool UMovieSceneAnimationMixerLayer::IsEmpty() const
```

AST · строки 66–66

```
66 Возвращает Sections.IsEmpty() && ChildTrack == nullptr
```

<a id="sym-274445"></a>

## UMovieSceneAnimationMixerLayer::GetLayerIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 68 · prototype

```
int32 UMovieSceneAnimationMixerLayer::GetLayerIndex() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274029)

<a id="sym-274446"></a>

## UMovieSceneAnimationMixerLayer::GetMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 70 · prototype

```
const UMovieSceneAnimationMixerTrack * UMovieSceneAnimationMixerLayer::GetMixerTrack() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274030)

<a id="sym-274447"></a>

## UMovieSceneAnimationMixerLayer::GetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 74 · prototype

```
FText UMovieSceneAnimationMixerLayer::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274031)

Комментарий исходника

```
Get the display name for this layer
```

<a id="sym-274448"></a>

## UMovieSceneAnimationMixerLayer::SetDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 77 · prototype

```
void UMovieSceneAnimationMixerLayer::SetDisplayName(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0275.md#sym-274032)

Комментарий исходника

```
Set a custom display name for this layer
```

<a id="sym-274449"></a>

## UMovieSceneAnimationMixerLayer::HasCustomDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerLayer.h, строка 80 · function

```
bool UMovieSceneAnimationMixerLayer::HasCustomDisplayName() const
```

AST · строки 80–80

```
80 Возвращает !DisplayName.IsEmpty()
```

<a id="sym-274450"></a>

## FMovieSceneByteChannelDefaultOnly::SerializeFromMismatchedTag

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 41 · prototype

```
bool FMovieSceneByteChannelDefaultOnly::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0275.md#sym-274034)

<a id="sym-274451"></a>

## UMovieSceneAnimationSectionDecoration::ExtendEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 80 · prototype

```
void UMovieSceneAnimationSectionDecoration::ExtendEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0275.md#sym-274050)

<a id="sym-274452"></a>

## UMovieSceneAnimationSectionDecoration::GetMixerItemTint

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 82 · function

```
FColor UMovieSceneAnimationSectionDecoration::GetMixerItemTint() const
```

AST · строки 82–85

```
84 Возвращает MixerTintOverride
```

<a id="sym-274453"></a>

## UMovieSceneRootMotionHostSection::UMovieSceneRootMotionHostSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 99 · function

```
UMovieSceneRootMotionHostSection::UMovieSceneRootMotionHostSection()
```

Выполняет присваивание bSupportsInfiniteRange из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в bSupportsInfiniteRange значение true
```

<a id="sym-274454"></a>

## UMovieSceneRootMotionHostSection::CacheChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 104 · prototype

```
EMovieSceneChannelProxyType UMovieSceneRootMotionHostSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0275.md#sym-274036)

<a id="sym-274455"></a>

## UMovieSceneRootMotionHostSection::SetOwnerDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 106 · prototype

```
void UMovieSceneRootMotionHostSection::SetOwnerDecoration(UObject * InOwnerDecoration)
```

[Разбор связанной реализации](symbols-0275.md#sym-274035)

<a id="sym-274456"></a>

## UMovieSceneRootMotionSettingsDecoration::UMovieSceneRootMotionSettingsDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 131 · prototype

```
UMovieSceneRootMotionSettingsDecoration::UMovieSceneRootMotionSettingsDecoration(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274037)

<a id="sym-274457"></a>

## UMovieSceneRootMotionSettingsDecoration::GetRootTransformMode

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 133 · prototype

```
EMovieSceneRootMotionTransformMode UMovieSceneRootMotionSettingsDecoration::GetRootTransformMode() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274044)

<a id="sym-274458"></a>

## UMovieSceneRootMotionSettingsDecoration::GetRootMotionSource

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 134 · prototype

```
EMovieSceneRootMotionSource UMovieSceneRootMotionSettingsDecoration::GetRootMotionSource() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274045)

<a id="sym-274459"></a>

## UMovieSceneRootMotionSettingsDecoration::GetFirstLoopBoundary

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 139 · prototype

```
TOptional<FFrameTime> UMovieSceneRootMotionSettingsDecoration::GetFirstLoopBoundary(const FFrameRate & TickResolution) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274041)

Комментарий исходника

```
Returns the first loop boundary time for the owning section, or TOptional empty
if the section doesn't loop. Uses the section's timing transform to find the
actual loop wrap point (preserving sub-frames).
```

<a id="sym-274460"></a>

## UMovieSceneRootMotionSettingsDecoration::GetInitialRootTransformAtTime

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 144 · prototype

```
FTransform UMovieSceneRootMotionSettingsDecoration::GetInitialRootTransformAtTime(FFrameTime Time,const FFrameRate & TickResolution) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274043)

Комментарий исходника

```
Returns the appropriate initial root transform for the given time - either
InitialRootTransform for the first loop iteration, or LoopStartRootTransform
for subsequent iterations.
```

<a id="sym-274461"></a>

## UMovieSceneRootMotionSettingsDecoration::PopulateChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 146 · prototype

```
EMovieSceneChannelProxyType UMovieSceneRootMotionSettingsDecoration::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData)
```

[Разбор связанной реализации](symbols-0275.md#sym-274046)

<a id="sym-274462"></a>

## UMovieSceneRootMotionSettingsDecoration::ExtendEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 147 · prototype

```
void UMovieSceneRootMotionSettingsDecoration::ExtendEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0275.md#sym-274047)

<a id="sym-274463"></a>

## UMovieSceneRootMotionSettingsDecoration::GetSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 150 · prototype

```
TArrayView<TObjectPtr<UMovieSceneSection>> UMovieSceneRootMotionSettingsDecoration::GetSections()
```

[Разбор связанной реализации](symbols-0275.md#sym-274048)

Комментарий исходника

```
IMovieSceneSectionProviderDecoration - provides an internal section when on a track
```

<a id="sym-274464"></a>

## UMovieSceneRootMotionSettingsDecoration::OnDecorationAdded

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 153 · prototype

```
void UMovieSceneRootMotionSettingsDecoration::OnDecorationAdded(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0275.md#sym-274039)

Комментарий исходника

```
IMovieSceneSectionDecoration - auto-creates Root Motion Target when added to a section
```

<a id="sym-274465"></a>

## UMovieSceneRootMotionSettingsDecoration::OnDecorationAdded

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 156 · prototype

```
void UMovieSceneRootMotionSettingsDecoration::OnDecorationAdded(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0275.md#sym-274040)

Комментарий исходника

```
IMovieSceneTrackDecoration - auto-creates Root Motion Target when added to a child track
```

<a id="sym-274466"></a>

## UMovieSceneRootMotionSettingsDecoration::EnsureHostSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 159 · prototype

```
void UMovieSceneRootMotionSettingsDecoration::EnsureHostSection()
```

[Разбор связанной реализации](symbols-0275.md#sym-274049)

Комментарий исходника

```
Creates the internal host section when the decoration is added to a track
```

<a id="sym-274467"></a>

## UMovieSceneRootMotionSettingsDecoration::GetBoneMatchData

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 187 · function

```
FMovieSceneBoneMatchData UMovieSceneRootMotionSettingsDecoration::GetBoneMatchData() const
```

AST · строки 187–192

```
189 Объявляет — TMovieSceneChannelData<const FMovieSceneBoneMatchData> Data = BoneMatchChannel.GetData();
190 Объявляет — TArrayView<const FMovieSceneBoneMatchData> Values = Data.GetValues();
191 Возвращает Values.Num() > 0 ? Values[0] : FMovieSceneBoneMatchData()
```

<a id="sym-274468"></a>

## UMovieSceneRootMotionSettingsDecoration::HasBoneMatch

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 194 · function

```
bool UMovieSceneRootMotionSettingsDecoration::HasBoneMatch() const
```

AST · строки 194–197

```
196 Возвращает BoneMatchChannel.GetNumKeys() > 0
```

<a id="sym-274469"></a>

## UMovieSceneRootMotionSettingsDecoration::GetKeepStateAfterSectionEnds

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 204 · function

```
bool UMovieSceneRootMotionSettingsDecoration::GetKeepStateAfterSectionEnds() const
```

AST · строки 204–208

```
206 Возвращает KeepStateChannel.GetDefault().Get((uint8)EMovieSceneRootMotionKeepState::DontKeep) == (uint8)EMovieSceneRootMotionKeepState::KeepState
```

<a id="sym-274470"></a>

## UMovieSceneRootMotionSettingsDecoration::GetLoopMode

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 213 · function

```
EMovieSceneAnimLoopMode UMovieSceneRootMotionSettingsDecoration::GetLoopMode() const
```

AST · строки 213–216

```
215 Возвращает (EMovieSceneAnimLoopMode)LoopModeChannel.GetDefault().Get((uint8)EMovieSceneAnimLoopMode::Accumulated)
```

<a id="sym-274471"></a>

## WouldCreateBoneMatchCycle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 247 · prototype

```
bool WouldCreateBoneMatchCycle(UMovieSceneSection * CandidateSection,UMovieSceneSection * TargetSection)
```

[Разбор связанной реализации](symbols-0275.md#sym-274051)

Комментарий исходника

```
Returns true if setting TargetSection to reference CandidateSection
would create a bone match dependency cycle
```

<a id="sym-274472"></a>

## UMovieSceneAnimationMixerTrack::UMovieSceneAnimationMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 260 · prototype

```
UMovieSceneAnimationMixerTrack::UMovieSceneAnimationMixerTrack(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0275.md#sym-274052)

<a id="sym-274473"></a>

## UMovieSceneAnimationMixerTrack::FixRowIndices

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 262 · prototype

```
bool UMovieSceneAnimationMixerTrack::FixRowIndices()
```

[Разбор связанной реализации](symbols-0275.md#sym-274057)

<a id="sym-274474"></a>

## UMovieSceneAnimationMixerTrack::SupportsType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 263 · prototype

```
bool UMovieSceneAnimationMixerTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274054)

<a id="sym-274475"></a>

## UMovieSceneAnimationMixerTrack::GetDecorationContainerForRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 264 · prototype

```
UMovieSceneDecorationContainerObject * UMovieSceneAnimationMixerTrack::GetDecorationContainerForRow(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274055)

<a id="sym-274476"></a>

## UMovieSceneAnimationMixerTrack::RemoveSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 267 · prototype

```
void UMovieSceneAnimationMixerTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0275.md#sym-274058)

Комментарий исходника

```
~ IMovieSceneTrackVirtualAPI interface
```

<a id="sym-274477"></a>

## UMovieSceneAnimationMixerTrack::PopulateEvaluationTree

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 268 · prototype

```
bool UMovieSceneAnimationMixerTrack::PopulateEvaluationTree(TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274056)

<a id="sym-274478"></a>

## UMovieSceneAnimationMixerTrack::OnSectionAddedImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 270 · prototype

```
void UMovieSceneAnimationMixerTrack::OnSectionAddedImpl(UMovieSceneSection * Secton)
```

[Разбор связанной реализации](symbols-0275.md#sym-274059)

<a id="sym-274479"></a>

## UMovieSceneAnimationMixerTrack::OnSectionRemovedImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 271 · prototype

```
void UMovieSceneAnimationMixerTrack::OnSectionRemovedImpl(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0275.md#sym-274060)

<a id="sym-274480"></a>

## UMovieSceneAnimationMixerTrack::OnRemovedFromMovieSceneImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 272 · prototype

```
void UMovieSceneAnimationMixerTrack::OnRemovedFromMovieSceneImpl()
```

[Разбор связанной реализации](symbols-0275.md#sym-274084)

<a id="sym-274481"></a>

## UMovieSceneAnimationMixerTrack::OnSectionMoved

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 274 · prototype

```
EMovieSceneSectionMovedResult UMovieSceneAnimationMixerTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

[Разбор связанной реализации](symbols-0275.md#sym-274071)

<a id="sym-274482"></a>

## UMovieSceneAnimationMixerTrack::SupportsEasing

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 276 · prototype

```
EMovieSceneTrackEasingSupportFlags UMovieSceneAnimationMixerTrack::SupportsEasing(FMovieSceneSupportsEasingParams & Params) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274072)

<a id="sym-274483"></a>

## UMovieSceneAnimationMixerTrack::UpdateEasing

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 278 · prototype

```
void UMovieSceneAnimationMixerTrack::UpdateEasing()
```

[Разбор связанной реализации](symbols-0275.md#sym-274073)

<a id="sym-274484"></a>

## UMovieSceneAnimationMixerTrack::AddNewAnimationOnRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 280 · prototype

```
UMovieSceneSection * UMovieSceneAnimationMixerTrack::AddNewAnimationOnRow(FFrameNumber KeyTime,UAnimSequenceBase * AnimSequence,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0275.md#sym-274079)

<a id="sym-274485"></a>

## UMovieSceneAnimationMixerTrack::AddSectionWithAutoRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 281 · prototype

```
void UMovieSceneAnimationMixerTrack::AddSectionWithAutoRow(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0275.md#sym-274080)

<a id="sym-274486"></a>

## UMovieSceneAnimationMixerTrack::ComputeNextAvailableRowIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 282 · prototype

```
int32 UMovieSceneAnimationMixerTrack::ComputeNextAvailableRowIndex() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274081)

<a id="sym-274487"></a>

## UMovieSceneAnimationMixerTrack::InvalidateAccumulatedOffsetCache

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 286 · prototype

```
void UMovieSceneAnimationMixerTrack::InvalidateAccumulatedOffsetCache()
```

[Разбор связанной реализации](symbols-0275.md#sym-274094)

Комментарий исходника

```
Invalidate the accumulated offset cache on the root motion section.
Call whenever sections change (add/remove/move) to mark the cache for rebuild.
```

<a id="sym-274488"></a>

## UMovieSceneAnimationMixerTrack::HasDirtyAccumulatedOffsetCache

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 288 · prototype

```
bool UMovieSceneAnimationMixerTrack::HasDirtyAccumulatedOffsetCache() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274095)

<a id="sym-274489"></a>

## UMovieSceneAnimationMixerTrack::RebuildDirtyAccumulatedOffsetCache

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 293 · prototype

```
void UMovieSceneAnimationMixerTrack::RebuildDirtyAccumulatedOffsetCache(class UMovieSceneEntitySystemLinker * Linker,UE::MovieScene::FInstanceHandle InstanceHandle)
```

[Разбор связанной реализации](symbols-0275.md#sym-274096)

Комментарий исходника

```
Rebuild the accumulated offset cache on the root motion section if dirty.
Must be called from outside the ECS evaluation pipeline — the rebuild uses
isolated bake evaluations that re-enter the ECS.
```

<a id="sym-274490"></a>

## UMovieSceneAnimationMixerTrack::GetTrackRowDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 298 · prototype

```
FText UMovieSceneAnimationMixerTrack::GetTrackRowDisplayName(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274074)

<a id="sym-274491"></a>

## UMovieSceneAnimationMixerTrack::GetDefaultDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 299 · prototype

```
FText UMovieSceneAnimationMixerTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274075)

<a id="sym-274492"></a>

## UMovieSceneAnimationMixerTrack::CanRename

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 300 · prototype

```
bool UMovieSceneAnimationMixerTrack::CanRename() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274076)

<a id="sym-274493"></a>

## UMovieSceneAnimationMixerTrack::AddChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 304 · prototype

```
UMovieSceneTrack * UMovieSceneAnimationMixerTrack::AddChildTrack(FGuid ObjectBinding,TSubclassOf<UMovieSceneTrack> TrackClass,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0275.md#sym-274077)

<a id="sym-274494"></a>

## UMovieSceneAnimationMixerTrack::GetNextChildTrackRowIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 305 · prototype

```
int32 UMovieSceneAnimationMixerTrack::GetNextChildTrackRowIndex() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274078)

<a id="sym-274495"></a>

## UMovieSceneAnimationMixerTrack::GetAllChildTracks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 306 · prototype

```
void UMovieSceneAnimationMixerTrack::GetAllChildTracks(TArray<TObjectPtr<UMovieSceneTrack>> & OutChildTracks) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274082)

<a id="sym-274496"></a>

## UMovieSceneAnimationMixerTrack::RemoveChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 307 · prototype

```
void UMovieSceneAnimationMixerTrack::RemoveChildTrack(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0275.md#sym-274083)

<a id="sym-274497"></a>

## UMovieSceneAnimationMixerTrack::GetChildTrackAtRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 309 · prototype

```
UMovieSceneTrack * UMovieSceneAnimationMixerTrack::GetChildTrackAtRow(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274085)

<a id="sym-274498"></a>

## UMovieSceneAnimationMixerTrack::IsChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 311 · prototype

```
bool UMovieSceneAnimationMixerTrack::IsChildTrack(UMovieSceneTrack * Track) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274086)

<a id="sym-274499"></a>

## UMovieSceneAnimationMixerTrack::GetChildTrackRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 312 · prototype

```
int32 UMovieSceneAnimationMixerTrack::GetChildTrackRow(UMovieSceneTrack * Track) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274087)

<a id="sym-274500"></a>

## UMovieSceneAnimationMixerTrack::SetChildTrackRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 313 · prototype

```
void UMovieSceneAnimationMixerTrack::SetChildTrackRow(UMovieSceneTrack * Track,int32 NewRowIndex)
```

[Разбор связанной реализации](symbols-0275.md#sym-274088)

<a id="sym-274501"></a>

## UMovieSceneAnimationMixerTrack::GetOrCreateLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 321 · prototype

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimationMixerTrack::GetOrCreateLayer(int32 RowIndex)
```

[Разбор связанной реализации](symbols-0275.md#sym-274089)

Комментарий исходника

```
Create or get a layer at the specified row index
```

<a id="sym-274502"></a>

## UMovieSceneAnimationMixerTrack::GetLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 324 · prototype

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimationMixerTrack::GetLayer(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274090)

Комментарий исходника

```
Get the layer at the specified row index (returns null if doesn't exist)
```

<a id="sym-274503"></a>

## UMovieSceneAnimationMixerTrack::GetLayers

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 327 · function

```
const TArray<TObjectPtr<UMovieSceneAnimationMixerLayer>> & UMovieSceneAnimationMixerTrack::GetLayers() const
```

Границы Ctags · строки 327–327

```
327 Возвращает Layers
```

<a id="sym-274504"></a>

## UMovieSceneAnimationMixerTrack::GetLayerForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 330 · prototype

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimationMixerTrack::GetLayerForSection(UMovieSceneSection * Section) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274091)

Комментарий исходника

```
Get the layer containing the given section (uses section's row index)
```

<a id="sym-274505"></a>

## UMovieSceneAnimationMixerTrack::GetLayerForChildTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 333 · prototype

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimationMixerTrack::GetLayerForChildTrack(UMovieSceneTrack * Track) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274092)

Комментарий исходника

```
Get the layer containing the given child track
```

<a id="sym-274506"></a>

## UMovieSceneAnimationMixerTrack::InsertLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 336 · prototype

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimationMixerTrack::InsertLayer(int32 InsertIndex)
```

[Разбор связанной реализации](symbols-0275.md#sym-274093)

Комментарий исходника

```
Insert a new empty layer at the specified index, shifting existing layers down
```

<a id="sym-274507"></a>

## UMovieSceneAnimationMixerTrack::CreateTransitionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 344 · prototype

```
TransitionClass * UMovieSceneAnimationMixerTrack::CreateTransitionSection(UMovieSceneSection * FromSection,UMovieSceneSection * ToSection)
```

[Разбор связанной реализации](symbols-0275.md#sym-274518)

Комментарий исходника

```
Create a transition section between two overlapping sections on the same layer.
```

<a id="sym-274508"></a>

## UMovieSceneAnimationMixerTrack::CreateTransitionSectionOfType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 349 · prototype

```
UMovieSceneAnimTransitionSectionBase * UMovieSceneAnimationMixerTrack::CreateTransitionSectionOfType(UMovieSceneSection * FromSection,UMovieSceneSection * ToSection,TSubclassOf<UMovieSceneAnimTransitionSectionBase> TransitionClass)
```

[Разбор связанной реализации](symbols-0275.md#sym-274066)

Комментарий исходника

```
Create a transition section of the specified type between two overlapping sections (runtime class selection).
```

<a id="sym-274509"></a>

## UMovieSceneAnimationMixerTrack::FindTransitionsForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 355 · prototype

```
TArray<UMovieSceneAnimTransitionSectionBase * > UMovieSceneAnimationMixerTrack::FindTransitionsForSection(UMovieSceneSection * Section) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274061)

Комментарий исходника

```
Find transition sections that reference the given section as either from or to
```

<a id="sym-274510"></a>

## UMovieSceneAnimationMixerTrack::FindOverlappingSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 358 · prototype

```
TArray<UMovieSceneSection * > UMovieSceneAnimationMixerTrack::FindOverlappingSections(UMovieSceneSection * Section) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274063)

Комментарий исходника

```
Find sections that overlap with the given section on the same layer (excluding transitions)
```

<a id="sym-274511"></a>

## UMovieSceneAnimationMixerTrack::IsOverlapLargeEnoughForTransition

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 365 · prototype

```
bool UMovieSceneAnimationMixerTrack::IsOverlapLargeEnoughForTransition(const TRange<FFrameNumber> & Overlap,const UObject * ContextObject)
```

[Разбор связанной реализации](symbols-0275.md#sym-274062)

Комментарий исходника

```
Returns true if the given overlap range is large enough to warrant a transition.
Sub-frame overlaps (from section endpoints that don't align to display frame
boundaries) are rejected so that abutting sections don't produce zero-width transitions.
```

<a id="sym-274512"></a>

## UMovieSceneAnimationMixerTrack::CountSectionsOverlappingRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 368 · prototype

```
int32 UMovieSceneAnimationMixerTrack::CountSectionsOverlappingRange(const TRange<FFrameNumber> & Range,int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274064)

Комментарий исходника

```
Count how many non-transition sections overlap the given range on the specified row
```

<a id="sym-274513"></a>

## UMovieSceneAnimationMixerTrack::FindTransitionForPair

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 371 · prototype

```
UMovieSceneAnimTransitionSectionBase * UMovieSceneAnimationMixerTrack::FindTransitionForPair(UMovieSceneSection * FromSection,UMovieSceneSection * ToSection) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274065)

Комментарий исходника

```
Check if a transition already exists for the given from/to section pair
```

<a id="sym-274514"></a>

## UMovieSceneAnimationMixerTrack::AutoCreateTransitionsForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 374 · prototype

```
void UMovieSceneAnimationMixerTrack::AutoCreateTransitionsForSection(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0275.md#sym-274067)

Комментарий исходника

```
Auto-create transitions for any overlapping sections involving the given section
```

<a id="sym-274515"></a>

## UMovieSceneAnimationMixerTrack::UpdateTransitionsForRow

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 382 · prototype

```
bool UMovieSceneAnimationMixerTrack::UpdateTransitionsForRow(int32 RowIndex)
```

[Разбор связанной реализации](symbols-0275.md#sym-274068)

Комментарий исходника

```
Validates and updates all transitions on the specified row.
This removes invalid transitions and creates new ones for valid overlaps.
Call this after any operation that might affect transition validity on a row
(section added, moved, removed, or row changed).
```

<a id="sym-274516"></a>

## UMovieSceneAnimationMixerTrack::UpdateTransitionsForRows

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 388 · prototype

```
bool UMovieSceneAnimationMixerTrack::UpdateTransitionsForRows(const TSet<int32> & RowIndices)
```

[Разбор связанной реализации](symbols-0275.md#sym-274069)

Комментарий исходника

```
Validates and updates all transitions on the specified rows.
Convenience method that calls UpdateTransitionsForRow for each row.
```

<a id="sym-274517"></a>

## UMovieSceneAnimationMixerTrack::HandleTransitionSectionMoved

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 397 · prototype

```
EMovieSceneSectionMovedResult UMovieSceneAnimationMixerTrack::HandleTransitionSectionMoved(UMovieSceneAnimTransitionSectionBase & TransitionSection)
```

[Разбор связанной реализации](symbols-0275.md#sym-274070)

Комментарий исходника

```
Handle when a transition section is moved - adjusts from/to sections and constrains row changes
```

<a id="sym-274518"></a>

## UMovieSceneAnimationMixerTrack::CreateTransitionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationMixerTrack.h, строка 410 · function

```
TransitionClass * UMovieSceneAnimationMixerTrack::CreateTransitionSection(UMovieSceneSection * FromSection,UMovieSceneSection * ToSection)
```

AST · строки 410–456

```
412 Операция — static_assert(TIsDerivedFrom<TransitionClass, UMovieSceneAnimTransitionSectionBase>::Value, "TransitionClass must derive from UMovieSceneAnimTransitionSectionBase");
415 Если (!FromSection || !ToSection)
417   Возвращает nullptr
421 Если (FromSection->GetRowIndex() != ToSection->GetRowIndex())
423   Возвращает nullptr
427 Объявляет — TRange<FFrameNumber> Overlap = TRange<FFrameNumber>::Intersection( FromSection->GetRange(), ToSection->GetRange() );
432 Если (Overlap.IsEmpty())
434   Возвращает nullptr
437 Вызывает Modify()
440 Объявляет — TransitionClass* TransitionSection = NewObject<TransitionClass>(this, TransitionClass::StaticClass(), NAME_None, RF_Transactional);
441 Вызывает TransitionSection->SetRange(Overlap)
442 Вызывает TransitionSection->SetRowIndex(FromSection->GetRowIndex())
443 Записывает в TransitionSection->FromSection значение FromSection
444 Записывает в TransitionSection->ToSection значение ToSection
447 Вызывает TransitionSection->SetOverlapPriority(INT32_MAX)
450 Вызывает TransitionSection->InitializeDefaultCurve()
453 Вызывает UMovieSceneTrack::AddSection(FSectionParameter{*TransitionSection})
455 Возвращает TransitionSection
```

<a id="sym-274519"></a>

## UMovieSceneAnimationTrackDecoration::ExtendEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneAnimationTrackDecoration.h, строка 31 · prototype

```
void UMovieSceneAnimationTrackDecoration::ExtendEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0275.md#sym-274097)

Комментарий исходника

```
IMovieSceneEntityDecorator interface
```

<a id="sym-274520"></a>

## FMovieSceneBoneMatchChannel::GetData

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 22 · function

```
TMovieSceneChannelData<FMovieSceneBoneMatchData> FMovieSceneBoneMatchChannel::GetData()
```

AST · строки 22–25

```
24 Возвращает TMovieSceneChannelData<FMovieSceneBoneMatchData>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-274521"></a>

## FMovieSceneBoneMatchChannel::GetData

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 27 · function

```
TMovieSceneChannelData<const FMovieSceneBoneMatchData> FMovieSceneBoneMatchChannel::GetData() const
```

AST · строки 27–30

```
29 Возвращает TMovieSceneChannelData<const FMovieSceneBoneMatchData>(&Times, &Values)
```

<a id="sym-274522"></a>

## FMovieSceneBoneMatchChannel::GetKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 33 · prototype

```
void FMovieSceneBoneMatchChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-0275.md#sym-274098)

Комментарий исходника

```
FMovieSceneChannel interface
```

<a id="sym-274523"></a>

## FMovieSceneBoneMatchChannel::GetKeyTimes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 34 · prototype

```
void FMovieSceneBoneMatchChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-0275.md#sym-274099)

<a id="sym-274524"></a>

## FMovieSceneBoneMatchChannel::SetKeyTimes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 35 · prototype

```
void FMovieSceneBoneMatchChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-0275.md#sym-274100)

<a id="sym-274525"></a>

## FMovieSceneBoneMatchChannel::DuplicateKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 36 · prototype

```
void FMovieSceneBoneMatchChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-0275.md#sym-274101)

<a id="sym-274526"></a>

## FMovieSceneBoneMatchChannel::DeleteKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 37 · prototype

```
void FMovieSceneBoneMatchChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-0275.md#sym-274102)

<a id="sym-274527"></a>

## FMovieSceneBoneMatchChannel::DeleteKeysFrom

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 38 · prototype

```
void FMovieSceneBoneMatchChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-0275.md#sym-274103)

<a id="sym-274528"></a>

## FMovieSceneBoneMatchChannel::RemapTimes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 39 · prototype

```
void FMovieSceneBoneMatchChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274104)

<a id="sym-274529"></a>

## FMovieSceneBoneMatchChannel::ComputeEffectiveRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 40 · prototype

```
TRange<FFrameNumber> FMovieSceneBoneMatchChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274105)

<a id="sym-274530"></a>

## FMovieSceneBoneMatchChannel::GetNumKeys

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 41 · prototype

```
int32 FMovieSceneBoneMatchChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274106)

<a id="sym-274531"></a>

## FMovieSceneBoneMatchChannel::Reset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 42 · prototype

```
void FMovieSceneBoneMatchChannel::Reset()
```

[Разбор связанной реализации](symbols-0275.md#sym-274107)

<a id="sym-274532"></a>

## FMovieSceneBoneMatchChannel::NotifyReferenceChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 43 · prototype

```
void FMovieSceneBoneMatchChannel::NotifyReferenceChanged(FFrameNumber NewResolvedTime)
```

[Разбор связанной реализации](symbols-0275.md#sym-274109)

<a id="sym-274533"></a>

## FMovieSceneBoneMatchChannel::ApplyOwningSectionRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 44 · prototype

```
void FMovieSceneBoneMatchChannel::ApplyOwningSectionRange(TOptional<FFrameNumber> NewStart,TOptional<FFrameNumber> NewEnd)
```

[Разбор связанной реализации](symbols-0275.md#sym-274108)

<a id="sym-274534"></a>

## FMovieSceneBoneMatchChannel::Optimize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 45 · prototype

```
void FMovieSceneBoneMatchChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-0275.md#sym-274110)

<a id="sym-274535"></a>

## FMovieSceneBoneMatchChannel::ClearDefault

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 46 · prototype

```
void FMovieSceneBoneMatchChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-0275.md#sym-274111)

<a id="sym-274536"></a>

## FMovieSceneBoneMatchChannel::GetHandle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 47 · prototype

```
FKeyHandle FMovieSceneBoneMatchChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-0275.md#sym-274112)

<a id="sym-274537"></a>

## FMovieSceneBoneMatchChannel::GetIndex

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchChannel.h, строка 48 · prototype

```
int32 FMovieSceneBoneMatchChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-0275.md#sym-274113)

<a id="sym-274538"></a>

## operator ==

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchData.h, строка 77 · function

```
bool operator ==(const FMovieSceneBoneMatchData & A,const FMovieSceneBoneMatchData & B)
```

AST · строки 77–89

```
79 Возвращает A.BoneName == B.BoneName && A.ReferenceSection == B.ReferenceSection && A.MatchTimeMode == B.MatchTimeMode && A.bIsValid == B.bIsValid && A.bMatchLocationX == B.bMatchLocationX && A.bMatchLocationY == B.bMatchLocationY && A.bMatchLocationZ == B.bMatchLocationZ && A.bMatchRotationX == B.bMatchRotationX && A.bMatchRotationY == B.bMatchRotationY && A.bMatchRotationZ == B.bMatchRotationZ
```

<a id="sym-274539"></a>

## operator !=

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneBoneMatchData.h, строка 91 · function

```
bool operator !=(const FMovieSceneBoneMatchData & A,const FMovieSceneBoneMatchData & B)
```

AST · строки 91–94

```
93 Возвращает !(A == B)
```

<a id="sym-274540"></a>

## UMovieSceneLayerWeightDecoration::UMovieSceneLayerWeightDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneLayerWeightDecoration.h, строка 26 · prototype

```
UMovieSceneLayerWeightDecoration::UMovieSceneLayerWeightDecoration(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274114)

<a id="sym-274541"></a>

## UMovieSceneLayerWeightDecoration::GetSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneLayerWeightDecoration.h, строка 29 · function

```
TArrayView<TObjectPtr<UMovieSceneSection>> UMovieSceneLayerWeightDecoration::GetSections()
```

AST · строки 29–29

```
29 Возвращает WeightSections
```

<a id="sym-274542"></a>

## UMovieSceneLayerWeightDecoration::CreateNewSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneLayerWeightDecoration.h, строка 30 · prototype

```
UMovieSceneSection * UMovieSceneLayerWeightDecoration::CreateNewSection()
```

[Разбор связанной реализации](symbols-0275.md#sym-274116)

<a id="sym-274543"></a>

## UMovieSceneLayerWeightDecoration::AddSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneLayerWeightDecoration.h, строка 31 · prototype

```
void UMovieSceneLayerWeightDecoration::AddSection(UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0275.md#sym-274118)

<a id="sym-274544"></a>

## UMovieSceneLayerWeightDecoration::RemoveSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneLayerWeightDecoration.h, строка 32 · prototype

```
void UMovieSceneLayerWeightDecoration::RemoveSection(UMovieSceneSection & SectionToRemove)
```

[Разбор связанной реализации](symbols-0275.md#sym-274119)

<a id="sym-274545"></a>

## UMovieSceneLayerWeightDecoration::SupportsMultipleSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneLayerWeightDecoration.h, строка 33 · function

```
bool UMovieSceneLayerWeightDecoration::SupportsMultipleSections()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-274546"></a>

## UMovieSceneLayerWeightDecoration::GetHostedSectionClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneLayerWeightDecoration.h, строка 34 · prototype

```
TSubclassOf<UMovieSceneSection> UMovieSceneLayerWeightDecoration::GetHostedSectionClass() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274117)

<a id="sym-274547"></a>

## UMovieSceneLayerWeightDecoration::PopulateChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneLayerWeightDecoration.h, строка 37 · prototype

```
EMovieSceneChannelProxyType UMovieSceneLayerWeightDecoration::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData)
```

[Разбор связанной реализации](symbols-0275.md#sym-274115)

Комментарий исходника

```
IMovieSceneChannelDecoration
```

<a id="sym-274548"></a>

## UMovieSceneLayerWeightDecoration::GetWeightChannel

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneLayerWeightDecoration.h, строка 39 · function

```
const FMovieSceneFloatChannel & UMovieSceneLayerWeightDecoration::GetWeightChannel() const
```

Границы Ctags · строки 39–39

```
39 Возвращает WeightChannel
```

<a id="sym-274549"></a>

## UMovieSceneLayerWeightDecoration::PostEditUndo

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneLayerWeightDecoration.h, строка 48 · prototype

```
void UMovieSceneLayerWeightDecoration::PostEditUndo()
```

[Разбор связанной реализации](symbols-0275.md#sym-274121)

<a id="sym-274550"></a>

## UMovieSceneMirroringDecoration::ExtendEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneMirroringDecoration.h, строка 34 · prototype

```
void UMovieSceneMirroringDecoration::ExtendEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0275.md#sym-274122)

Комментарий исходника

```
IMovieSceneEntityDecorator interface
```

<a id="sym-274551"></a>

## UMovieSceneRootMotionSection::UMovieSceneRootMotionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 85 · prototype

```
UMovieSceneRootMotionSection::UMovieSceneRootMotionSection(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0275.md#sym-274127)

<a id="sym-274552"></a>

## UMovieSceneRootMotionSection::GetRowSortOrder

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 87 · prototype

```
int32 UMovieSceneRootMotionSection::GetRowSortOrder() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274130)

<a id="sym-274553"></a>

## UMovieSceneRootMotionSection::GetMixerItemTint

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 89 · function

```
FColor UMovieSceneRootMotionSection::GetMixerItemTint() const
```

AST · строки 89–92

```
91 Возвращает MixerTintOverride
```

<a id="sym-274554"></a>

## UMovieSceneRootMotionSection::CacheChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 94 · prototype

```
EMovieSceneChannelProxyType UMovieSceneRootMotionSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0275.md#sym-274129)

<a id="sym-274555"></a>

## UMovieSceneRootMotionSection::ImportEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 96 · prototype

```
void UMovieSceneRootMotionSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0275.md#sym-274131)

<a id="sym-274556"></a>

## UMovieSceneRootMotionSection::PopulateEvaluationFieldImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 97 · prototype

```
bool UMovieSceneRootMotionSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-0275.md#sym-274132)

<a id="sym-274557"></a>

## UMovieSceneRootMotionSection::GetAccumulatedOffsetAt

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 100 · prototype

```
FTransform UMovieSceneRootMotionSection::GetAccumulatedOffsetAt(FFrameTime Time) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274133)

Комментарий исходника

```
Get the accumulated offset at a given time (world space)
```

<a id="sym-274558"></a>

## UMovieSceneRootMotionSection::GetAccumulatedOffsetForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 105 · prototype

```
FTransform UMovieSceneRootMotionSection::GetAccumulatedOffsetForSection(FFrameTime Time,UMovieSceneSection * Section,bool bAllowCrossSection) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274134)

Комментарий исходника

```
Section-filtered accumulated offset lookup. bAllowCrossSection lets the
 query see entries owned by other sections that fall before this section's
 start, for AccumulatedOffset-style chaining.
```

<a id="sym-274559"></a>

## UMovieSceneRootMotionSection::GetAnimSpaceAccumulatedOffsetAt

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 108 · prototype

```
FTransform UMovieSceneRootMotionSection::GetAnimSpaceAccumulatedOffsetAt(FFrameTime Time) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274135)

Комментарий исходника

```
Get the accumulated offset at a given time in animation space (pre-world conversion)
```

<a id="sym-274560"></a>

## UMovieSceneRootMotionSection::GetAnimSpaceAccumulatedOffsetForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 111 · prototype

```
FTransform UMovieSceneRootMotionSection::GetAnimSpaceAccumulatedOffsetForSection(FFrameTime Time,UMovieSceneSection * Section,bool bAllowCrossSection) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274136)

Комментарий исходника

```
Anim-space variant of GetAccumulatedOffsetForSection.
```

<a id="sym-274561"></a>

## UMovieSceneRootMotionSection::HasApplicableAccumulatedEntry

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 114 · prototype

```
bool UMovieSceneRootMotionSection::HasApplicableAccumulatedEntry(FFrameTime Time,UMovieSceneSection * Section,bool bAllowCrossSection) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274137)

Комментарий исходника

```
Existence check using the same filter rules as GetAccumulatedOffsetForSection.
```

<a id="sym-274562"></a>

## UMovieSceneRootMotionSection::FindAccumulatedOffsetForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 117 · prototype

```
FTransform UMovieSceneRootMotionSection::FindAccumulatedOffsetForSection(FFrameTime Time,UMovieSceneSection * Section,bool bAnimSpace,bool bAllowCrossSection) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274138)

<a id="sym-274563"></a>

## UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 121 · prototype

```
void UMovieSceneRootMotionSection::RebuildAccumulatedOffsetCache(class UMovieSceneEntitySystemLinker * Linker,UE::MovieScene::FInstanceHandle InstanceHandle,class UMovieSceneAnimationMixerTrack * MixerTrack)
```

[Разбор связанной реализации](symbols-0275.md#sym-274139)

Комментарий исходника

```
Rebuild the accumulated offset cache using isolated bake evaluations.
```

<a id="sym-274564"></a>

## UMovieSceneRootMotionSection::InvalidateAccumulatedOffsetCache

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 126 · function

```
void UMovieSceneRootMotionSection::InvalidateAccumulatedOffsetCache()
```

Выполняет присваивание bAccumulatedOffsetCacheDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в bAccumulatedOffsetCacheDirty значение true
```

<a id="sym-274565"></a>

## UMovieSceneRootMotionSection::IsAccumulatedOffsetCacheDirty

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 127 · function

```
bool UMovieSceneRootMotionSection::IsAccumulatedOffsetCacheDirty() const
```

AST · строки 127–127

```
127 Возвращает bAccumulatedOffsetCacheDirty
```

<a id="sym-274566"></a>

## UMovieSceneRootMotionSection::ResolveLoopTransitionTick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionSection.h, строка 132 · prototype

```
FFrameNumber UMovieSceneRootMotionSection::ResolveLoopTransitionTick(const FMovieSceneSequenceTransform & Transform,FFrameTime ApproximateBoundary,float Duration)
```

[Разбор связанной реализации](symbols-0275.md#sym-274126)

Комментарий исходника

```
Resolve a loop boundary returned by ExtractBoundariesWithinRange to the
 integer outer tick at which the runtime's loop index actually transitions.
 Used so cache entries land on exactly the same tick as runtime wraps.
```

<a id="sym-274567"></a>

## UMovieSceneRootMotionTargetDecoration::UMovieSceneRootMotionTargetDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionTargetDecoration.h, строка 29 · prototype

```
UMovieSceneRootMotionTargetDecoration::UMovieSceneRootMotionTargetDecoration(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0275.md#sym-274145)

<a id="sym-274568"></a>

## UMovieSceneRootMotionTargetDecoration::OnDecorationAdded

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionTargetDecoration.h, строка 32 · prototype

```
void UMovieSceneRootMotionTargetDecoration::OnDecorationAdded(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0275.md#sym-274147)

Комментарий исходника

```
IMovieSceneTrackDecoration interface
```

<a id="sym-274569"></a>

## UMovieSceneRootMotionTargetDecoration::OnDecorationRemoved

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionTargetDecoration.h, строка 33 · prototype

```
void UMovieSceneRootMotionTargetDecoration::OnDecorationRemoved()
```

[Разбор связанной реализации](symbols-0275.md#sym-274148)

<a id="sym-274570"></a>

## UMovieSceneRootMotionTargetDecoration::GetSections

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionTargetDecoration.h, строка 36 · prototype

```
TArrayView<TObjectPtr<UMovieSceneSection>> UMovieSceneRootMotionTargetDecoration::GetSections()
```

[Разбор связанной реализации](symbols-0275.md#sym-274149)

Комментарий исходника

```
IMovieSceneSectionProviderDecoration interface
```

<a id="sym-274571"></a>

## UMovieSceneRootMotionTargetDecoration::GetHostedSectionClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionTargetDecoration.h, строка 37 · prototype

```
TSubclassOf<UMovieSceneSection> UMovieSceneRootMotionTargetDecoration::GetHostedSectionClass() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274150)

<a id="sym-274572"></a>

## UMovieSceneRootMotionTargetDecoration::GetRootMotionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/MovieSceneRootMotionTargetDecoration.h, строка 40 · function

```
UMovieSceneRootMotionSection * UMovieSceneRootMotionTargetDecoration::GetRootMotionSection() const
```

AST · строки 40–40

```
40 Возвращает Cast<UMovieSceneRootMotionSection>(RootMotionSection)
```

<a id="sym-274573"></a>

## GetTypeHash

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimBlueprintTargetSystem.h, строка 23 · function

```
uint32 GetTypeHash(const FMovieSceneAnimBlueprintTarget & Target)
```

AST · строки 23–26

```
25 Возвращает HashCombine(GetTypeHash(FMovieSceneAnimBlueprintTarget::StaticStruct()), GetTypeHash(Target.BlueprintNodeName))
```

<a id="sym-274574"></a>

## FMovieSceneAnimBlueprintTarget::FMovieSceneAnimBlueprintTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimBlueprintTargetSystem.h, строка 28 · function

```
FMovieSceneAnimBlueprintTarget::FMovieSceneAnimBlueprintTarget(FName InBlueprintNodeName)
```

AST · строки 28–32

```
29 Инициализирует — : BlueprintNodeName(InBlueprintNodeName)
30 Пустое тело функции.
```

<a id="sym-274575"></a>

## FMovieSceneAnimBlueprintTarget::FMovieSceneAnimBlueprintTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimBlueprintTargetSystem.h, строка 34 · function

```
FMovieSceneAnimBlueprintTarget::FMovieSceneAnimBlueprintTarget()
```

AST · строки 34–38

```
35 Инициализирует — : BlueprintNodeName(FAnimNode_SequencerMixerTarget::DefaultTargetName)
36 Пустое тело функции.
```

<a id="sym-274576"></a>

## FMovieSceneAnimBlueprintTarget::GetShortDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimBlueprintTargetSystem.h, строка 41 · function

```
FText FMovieSceneAnimBlueprintTarget::GetShortDisplayName() const
```

Возвращает результат FText::FromName с аргументами BlueprintNodeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FText::FromName(BlueprintNodeName)
```

<a id="sym-274577"></a>

## UMovieSceneAnimBlueprintTargetSystem::UMovieSceneAnimBlueprintTargetSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimBlueprintTargetSystem.h, строка 55 · prototype

```
UMovieSceneAnimBlueprintTargetSystem::UMovieSceneAnimBlueprintTargetSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274155)

<a id="sym-274578"></a>

## UMovieSceneAnimBlueprintTargetSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimBlueprintTargetSystem.h, строка 59 · prototype

```
void UMovieSceneAnimBlueprintTargetSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0275.md#sym-274156)

<a id="sym-274579"></a>

## FMovieSceneAnimBusReadTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimBusSystem.h, строка 21 · prototype

```
FMovieSceneAnimBusReadTask::DECLARE_ANIM_EVALUATION_TASK(FMovieSceneAnimBusReadTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-274580"></a>

## FMovieSceneAnimBusReadTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimBusSystem.h, строка 25 · prototype

```
void FMovieSceneAnimBusReadTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274158)

<a id="sym-274581"></a>

## UMovieSceneAnimBusSystem::UMovieSceneAnimBusSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimBusSystem.h, строка 45 · prototype

```
UMovieSceneAnimBusSystem::UMovieSceneAnimBusSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274161)

<a id="sym-274582"></a>

## UMovieSceneAnimBusSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimBusSystem.h, строка 49 · prototype

```
void UMovieSceneAnimBusSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0275.md#sym-274162)

<a id="sym-274583"></a>

## GetTypeHash

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 26 · function

```
uint32 GetTypeHash(const FMovieSceneAnimInstanceTarget & Target)
```

AST · строки 26–29

```
28 Возвращает GetTypeHash(FMovieSceneAnimInstanceTarget::StaticStruct())
```

<a id="sym-274584"></a>

## FMovieSceneAnimInstanceTarget::GetShortDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 32 · function

```
FText FMovieSceneAnimInstanceTarget::GetShortDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneAnimInstanceTarget", "CustomAnimInstance", "Custom Anim Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает NSLOCTEXT("MovieSceneAnimInstanceTarget", "CustomAnimInstance", "Custom Anim Instance")
```

<a id="sym-274585"></a>

## USequencerMixedAnimInstance::USequencerMixedAnimInstance

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 46 · prototype

```
USequencerMixedAnimInstance::USequencerMixedAnimInstance(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274163)

<a id="sym-274586"></a>

## USequencerMixedAnimInstance::SetMixerTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 49 · prototype

```
void USequencerMixedAnimInstance::SetMixerTask(TSharedPtr<FAnimNextEvaluationTask> InEvalTask)
```

[Разбор связанной реализации](symbols-0275.md#sym-274167)

<a id="sym-274587"></a>

## USequencerMixedAnimInstance::StagePendingNotifyBatches

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 51 · prototype

```
void USequencerMixedAnimInstance::StagePendingNotifyBatches(TArray<FSequencerMixerPendingNotifyBatch> && InBatches)
```

[Разбор связанной реализации](symbols-0275.md#sym-274168)

<a id="sym-274588"></a>

## USequencerMixedAnimInstance::CreateAnimInstanceProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 55 · prototype

```
FAnimInstanceProxy * USequencerMixedAnimInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-0275.md#sym-274164)

Комментарий исходника

```
UAnimInstance interface
```

<a id="sym-274589"></a>

## USequencerMixedAnimInstance::UpdateAnimTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 60 · function

```
void USequencerMixedAnimInstance::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,int32 SequenceId,float InPosition,float Weight,bool bFireNotifies)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-274590"></a>

## USequencerMixedAnimInstance::UpdateAnimTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 61 · function

```
void USequencerMixedAnimInstance::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,int32 SequenceId,float InFromPosition,float InToPosition,float Weight,bool bFireNotifies)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-274591"></a>

## USequencerMixedAnimInstance::ConstructNodes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 62 · function

```
void USequencerMixedAnimInstance::ConstructNodes()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-274592"></a>

## USequencerMixedAnimInstance::ResetNodes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 63 · function

```
void USequencerMixedAnimInstance::ResetNodes()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-274593"></a>

## USequencerMixedAnimInstance::ResetPose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 64 · function

```
void USequencerMixedAnimInstance::ResetPose()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-274594"></a>

## USequencerMixedAnimInstance::SavePose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 65 · function

```
void USequencerMixedAnimInstance::SavePose()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-274595"></a>

## USequencerMixedAnimInstance::GetSourceAnimInstance

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 67 · prototype

```
UAnimInstance * USequencerMixedAnimInstance::GetSourceAnimInstance()
```

[Разбор связанной реализации](symbols-0275.md#sym-274165)

<a id="sym-274596"></a>

## USequencerMixedAnimInstance::SetSourceAnimInstance

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 68 · prototype

```
void USequencerMixedAnimInstance::SetSourceAnimInstance(UAnimInstance * SourceAnimInstance)
```

[Разбор связанной реализации](symbols-0275.md#sym-274166)

<a id="sym-274597"></a>

## USequencerMixedAnimInstance::DoesSupportDifferentSourceAnimInstance

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 69 · function

```
bool USequencerMixedAnimInstance::DoesSupportDifferentSourceAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-274598"></a>

## FSequencerMixedAnimInstanceProxy::FSequencerMixedAnimInstanceProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 80 · function

```
FSequencerMixedAnimInstanceProxy::FSequencerMixedAnimInstanceProxy()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-274599"></a>

## FSequencerMixedAnimInstanceProxy::FSequencerMixedAnimInstanceProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 84 · function

```
FSequencerMixedAnimInstanceProxy::FSequencerMixedAnimInstanceProxy(UAnimInstance * InAnimInstance)
```

AST · строки 84–87

```
85 Инициализирует — : FAnimInstanceProxy(InAnimInstance)
86 Пустое тело функции.
```

<a id="sym-274600"></a>

## FSequencerMixedAnimInstanceProxy::~FSequencerMixedAnimInstanceProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 89 · function

```
FSequencerMixedAnimInstanceProxy::~FSequencerMixedAnimInstanceProxy()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-274601"></a>

## FSequencerMixedAnimInstanceProxy::Initialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 92 · prototype

```
void FSequencerMixedAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0275.md#sym-274169)

Комментарий исходника

```
FAnimInstanceProxy interface
```

<a id="sym-274602"></a>

## FSequencerMixedAnimInstanceProxy::Evaluate

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 93 · prototype

```
bool FSequencerMixedAnimInstanceProxy::Evaluate(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0275.md#sym-274172)

<a id="sym-274603"></a>

## FSequencerMixedAnimInstanceProxy::CacheBones

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 94 · prototype

```
void FSequencerMixedAnimInstanceProxy::CacheBones()
```

[Разбор связанной реализации](symbols-0275.md#sym-274170)

<a id="sym-274604"></a>

## FSequencerMixedAnimInstanceProxy::UpdateAnimationNode

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 95 · prototype

```
void FSequencerMixedAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-0275.md#sym-274173)

<a id="sym-274605"></a>

## FSequencerMixedAnimInstanceProxy::PreEvaluateAnimation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 96 · prototype

```
void FSequencerMixedAnimInstanceProxy::PreEvaluateAnimation(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0275.md#sym-274171)

<a id="sym-274606"></a>

## FSequencerMixedAnimInstanceProxy::SetSourceAnimInstance

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 99 · prototype

```
void FSequencerMixedAnimInstanceProxy::SetSourceAnimInstance(UAnimInstance * SourceAnimInstance,FAnimInstanceProxy * SourceAnimInputProxy)
```

[Разбор связанной реализации](symbols-0275.md#sym-274176)

Комментарий исходника

```
Anim Instance Source info - created externally and used here
```

<a id="sym-274607"></a>

## FSequencerMixedAnimInstanceProxy::GetSourceAnimInstance

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 100 · function

```
UAnimInstance * FSequencerMixedAnimInstanceProxy::GetSourceAnimInstance() const
```

AST · строки 100–100

```
100 Возвращает CurrentSourceAnimInstance
```

<a id="sym-274608"></a>

## FSequencerMixedAnimInstanceProxy::SetMixerTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 102 · prototype

```
void FSequencerMixedAnimInstanceProxy::SetMixerTask(TSharedPtr<FAnimNextEvaluationTask> InEvalTask)
```

[Разбор связанной реализации](symbols-0275.md#sym-274177)

<a id="sym-274609"></a>

## FSequencerMixedAnimInstanceProxy::LinkSourcePose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 103 · prototype

```
void FSequencerMixedAnimInstanceProxy::LinkSourcePose(UAnimInstance * InInputInstance,FAnimInstanceProxy * InInputProxy)
```

[Разбор связанной реализации](symbols-0275.md#sym-274174)

<a id="sym-274610"></a>

## FSequencerMixedAnimInstanceProxy::UnlinkSourcePose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 104 · prototype

```
void FSequencerMixedAnimInstanceProxy::UnlinkSourcePose()
```

[Разбор связанной реализации](symbols-0275.md#sym-274175)

<a id="sym-274611"></a>

## FSequencerMixedAnimInstanceProxy::StagePendingNotifyBatches

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 106 · prototype

```
void FSequencerMixedAnimInstanceProxy::StagePendingNotifyBatches(TArray<FSequencerMixerPendingNotifyBatch> && InBatches)
```

[Разбор связанной реализации](symbols-0275.md#sym-274178)

<a id="sym-274612"></a>

## UMovieSceneAnimInstanceTargetSystem::UMovieSceneAnimInstanceTargetSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 136 · prototype

```
UMovieSceneAnimInstanceTargetSystem::UMovieSceneAnimInstanceTargetSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274184)

<a id="sym-274613"></a>

## UMovieSceneAnimInstanceTargetSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimInstanceTargetSystem.h, строка 146 · prototype

```
void UMovieSceneAnimInstanceTargetSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0275.md#sym-274186)

<a id="sym-274614"></a>

## FCachedMaskAssetData::CacheFromAsset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 25 · prototype

```
void FCachedMaskAssetData::CacheFromAsset(UUAFBlendMask * InBlendMask)
```

[Разбор связанной реализации](symbols-0275.md#sym-274187)

<a id="sym-274615"></a>

## FCachedMaskAssetData::IsStale

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 26 · prototype

```
bool FCachedMaskAssetData::IsStale(const UUAFBlendMask * InBlendMask) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274189)

<a id="sym-274616"></a>

## FMaskLayerAccumulation::ResetAccumulation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 56 · prototype

```
void FMaskLayerAccumulation::ResetAccumulation()
```

[Разбор связанной реализации](symbols-0275.md#sym-274190)

<a id="sym-274617"></a>

## FMaskLayerAccumulation::AccumulateMask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 57 · prototype

```
void FMaskLayerAccumulation::AccumulateMask(UUAFBlendMask * BlendMask,double EasingWeight)
```

[Разбор связанной реализации](symbols-0275.md#sym-274191)

<a id="sym-274618"></a>

## FMaskLayerAccumulation::BuildBlendTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 58 · prototype

```
TSharedPtr<FAnimNextEvaluationTask> FMaskLayerAccumulation::BuildBlendTask(float LayerWeight)
```

[Разбор связанной реализации](symbols-0275.md#sym-274192)

<a id="sym-274619"></a>

## operator ==

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 67 · function

```
bool operator ==(const FMaskLayerKey & A,const FMaskLayerKey & B)
```

AST · строки 67–70

```
69 Возвращает A.BoundObjectKey == B.BoundObjectKey && A.MixerLayer == B.MixerLayer
```

<a id="sym-274620"></a>

## GetTypeHash

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 72 · function

```
uint32 GetTypeHash(const FMaskLayerKey & Key)
```

AST · строки 72–75

```
74 Возвращает HashCombineFast(GetTypeHash(Key.BoundObjectKey), GetTypeHash(Key.MixerLayer))
```

<a id="sym-274621"></a>

## UMovieSceneAnimMixerMaskSystem::UMovieSceneAnimMixerMaskSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 87 · prototype

```
UMovieSceneAnimMixerMaskSystem::UMovieSceneAnimMixerMaskSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274198)

<a id="sym-274622"></a>

## UMovieSceneAnimMixerMaskSystem::UpdateAccumulationLifetimes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 92 · prototype

```
void UMovieSceneAnimMixerMaskSystem::UpdateAccumulationLifetimes()
```

[Разбор связанной реализации](symbols-0275.md#sym-274200)

<a id="sym-274623"></a>

## UMovieSceneAnimMixerMaskSystem::OnLink

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 94 · prototype

```
void UMovieSceneAnimMixerMaskSystem::OnLink()
```

[Разбор связанной реализации](symbols-0275.md#sym-274199)

<a id="sym-274624"></a>

## UMovieSceneAnimMixerMaskSystem::IsRelevantImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 95 · prototype

```
bool UMovieSceneAnimMixerMaskSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274202)

<a id="sym-274625"></a>

## UMovieSceneAnimMixerMaskSystem::OnRun

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 96 · prototype

```
void UMovieSceneAnimMixerMaskSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0275.md#sym-274203)

<a id="sym-274626"></a>

## UMovieSceneAnimMixerMaskSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 97 · prototype

```
void UMovieSceneAnimMixerMaskSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0275.md#sym-274205)

<a id="sym-274627"></a>

## UMovieSceneAnimMixerMaskSystem::OnCleanTaggedGarbage

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerMaskSystem.h, строка 98 · prototype

```
void UMovieSceneAnimMixerMaskSystem::OnCleanTaggedGarbage()
```

[Разбор связанной реализации](symbols-0275.md#sym-274206)

<a id="sym-274628"></a>

## GetTypeHash

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 39 · function

```
uint32 GetTypeHash(const FMovieSceneAnimBusTarget & Target)
```

AST · строки 39–42

```
41 Возвращает HashCombine(GetTypeHash(FMovieSceneAnimBusTarget::StaticStruct()), GetTypeHash(Target.BusName))
```

<a id="sym-274629"></a>

## FMovieSceneAnimBusTarget::FMovieSceneAnimBusTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 44 · function

```
FMovieSceneAnimBusTarget::FMovieSceneAnimBusTarget(FName InBusName)
```

AST · строки 44–47

```
45 Инициализирует — : BusName(InBusName)
46 Пустое тело функции.
```

<a id="sym-274630"></a>

## FMovieSceneAnimBusTarget::FMovieSceneAnimBusTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 49 · function

```
FMovieSceneAnimBusTarget::FMovieSceneAnimBusTarget()
```

AST · строки 49–52

```
50 Инициализирует — : BusName(NAME_None)
51 Пустое тело функции.
```

<a id="sym-274631"></a>

## FMovieSceneAnimBusTarget::GetShortDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 55 · function

```
FText FMovieSceneAnimBusTarget::GetShortDisplayName() const
```

AST · строки 55–62

```
57 Если (!BusName.IsNone())
59   Возвращает FText::Format(NSLOCTEXT("MovieSceneAnimBusTarget", "BusDisplayFmt", "Bus: {0}"), FText::FromName(BusName))
61 Возвращает NSLOCTEXT("MovieSceneAnimBusTarget", "BusTarget", "Bus Target")
```

<a id="sym-274632"></a>

## FMovieSceneAnimMixerEntry::operator <

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 110 · function

```
bool FMovieSceneAnimMixerEntry::operator <(const FMovieSceneAnimMixerEntry & RHS) const
```

AST · строки 110–122

```
112 Если (Priority == RHS.Priority)
115   Если (bAdditive != RHS.bAdditive)
117     Возвращает RHS.bAdditive
119   Возвращает false
121 Возвращает Priority < RHS.Priority
```

<a id="sym-274633"></a>

## operator ==

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 133 · function

```
bool operator ==(const FMovieSceneAnimMixerKey & A,const FMovieSceneAnimMixerKey & B)
```

AST · строки 133–136

```
135 Возвращает A.BoundObjectKey == B.BoundObjectKey && A.Target == B.Target
```

<a id="sym-274634"></a>

## GetTypeHash

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 139 · function

```
uint32 GetTypeHash(const FMovieSceneAnimMixerKey & AnimMixerKey)
```

AST · строки 139–142

```
141 Возвращает HashCombineFast(GetTypeHash(AnimMixerKey.BoundObjectKey), AnimMixerKey.Target.IsValid() ? AnimMixerKey.Target.GetScriptStruct()->GetStructTypeHash(&AnimMixerKey.Target.Get()) : INDEX_NONE)
```

<a id="sym-274635"></a>

## FMovieSceneAnimMixer::FindEntryByOwner

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 166 · function

```
TSharedPtr<FMovieSceneAnimMixerEntry> FMovieSceneAnimMixer::FindEntryByOwner(const FObjectKey & InOwner) const
```

AST · строки 166–179

```
168 Перебор — for (const TWeakPtr<FMovieSceneAnimMixerEntry>& WeakEntry : WeakEntries)
170   Если (TSharedPtr<FMovieSceneAnimMixerEntry> Entry = WeakEntry.Pin())
172     Если (Entry->EntityOwner == InOwner)
174       Возвращает Entry
178 Возвращает nullptr
```

<a id="sym-274636"></a>

## FMovieSceneAccumulateAbsoluteBlendTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 198 · prototype

```
FMovieSceneAccumulateAbsoluteBlendTask::DECLARE_ANIM_EVALUATION_TASK(FMovieSceneAccumulateAbsoluteBlendTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-274637"></a>

## FMovieSceneAccumulateAbsoluteBlendTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 203 · prototype

```
void FMovieSceneAccumulateAbsoluteBlendTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274226)

Комментарий исходника

```
Task entry point
```

<a id="sym-274638"></a>

## FAnimNextBlendTwoKeyframesPreserveRootMotionTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 215 · prototype

```
FAnimNextBlendTwoKeyframesPreserveRootMotionTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextBlendTwoKeyframesPreserveRootMotionTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-274639"></a>

## FAnimNextBlendTwoKeyframesPreserveRootMotionTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 220 · prototype

```
void FAnimNextBlendTwoKeyframesPreserveRootMotionTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274224)

Комментарий исходника

```
Task entry point
```

<a id="sym-274640"></a>

## operator ==

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 231 · function

```
bool operator ==(const FMovieSceneAnimBusStorageKey & A,const FMovieSceneAnimBusStorageKey & B)
```

AST · строки 231–234

```
233 Возвращает A.BoundObjectKey == B.BoundObjectKey && A.BusName == B.BusName
```

<a id="sym-274641"></a>

## GetTypeHash

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 236 · function

```
uint32 GetTypeHash(const FMovieSceneAnimBusStorageKey & Key)
```

AST · строки 236–239

```
238 Возвращает HashCombineFast(GetTypeHash(Key.BoundObjectKey), GetTypeHash(Key.BusName))
```

<a id="sym-274642"></a>

## FMovieSceneAnimBusData::IsValid

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 251 · function

```
bool FMovieSceneAnimBusData::IsValid() const
```

Возвращает результат Program.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает Program.IsValid()
```

<a id="sym-274643"></a>

## UMovieSceneAnimMixerSystem::UMovieSceneAnimMixerSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 267 · prototype

```
UMovieSceneAnimMixerSystem::UMovieSceneAnimMixerSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274227)

<a id="sym-274644"></a>

## UMovieSceneAnimMixerSystem::ResolveAnimationTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 269 · prototype

```
TInstancedStruct<FMovieSceneMixedAnimationTarget> UMovieSceneAnimMixerSystem::ResolveAnimationTarget(FObjectKey ObjectKey,const TInstancedStruct<FMovieSceneMixedAnimationTarget> & InTarget,const FMovieSceneSkeletalAnimationComponentData * SkelAnimData=nullptr)
```

[Разбор связанной реализации](symbols-0275.md#sym-274259)

<a id="sym-274645"></a>

## UMovieSceneAnimMixerSystem::FindRootMotion

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 271 · prototype

```
TSharedPtr<FMovieSceneMixerRootMotionComponentData> UMovieSceneAnimMixerSystem::FindRootMotion(FObjectKey InObject) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274228)

<a id="sym-274646"></a>

## UMovieSceneAnimMixerSystem::AssignRootMotion

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 272 · prototype

```
void UMovieSceneAnimMixerSystem::AssignRootMotion(FObjectKey InObjectKey,TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotion)
```

[Разбор связанной реализации](symbols-0275.md#sym-274233)

<a id="sym-274647"></a>

## UMovieSceneAnimMixerSystem::UpdateRootMotionOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 276 · prototype

```
void UMovieSceneAnimMixerSystem::UpdateRootMotionOffset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0275.md#sym-274229)

Комментарий исходника

```
Re-bases the root motion baseline for an object after it has been manually moved and keyed,
so the next evaluation doesn't re-apply root motion on top of the previous baseline.
```

<a id="sym-274648"></a>

## UMovieSceneAnimMixerSystem::FindMixer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 279 · prototype

```
TSharedPtr<FMovieSceneAnimMixer> UMovieSceneAnimMixerSystem::FindMixer(const FMovieSceneAnimMixerKey & InKey) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274230)

Комментарий исходника

```
Look up a mixer by (bound object, target).
```

<a id="sym-274649"></a>

## UMovieSceneAnimMixerSystem::ConsumeMixerNotifyBatches

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 283 · prototype

```
TArray<FSequencerMixerPendingNotifyBatch> UMovieSceneAnimMixerSystem::ConsumeMixerNotifyBatches(UMovieSceneEntitySystemLinker * Linker,UObject * BoundObject,const TInstancedStruct<FMovieSceneMixedAnimationTarget> & Target)
```

[Разбор связанной реализации](symbols-0275.md#sym-274231)

Комментарий исходника

```
Move-and-erase the per-frame notify dispatch list from the mixer keyed by (BoundObject, Target).
Empty when no mixer exists or no batches were produced this frame.
```

<a id="sym-274650"></a>

## UMovieSceneAnimMixerSystem::FindMixerLayer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 289 · prototype

```
UMovieSceneAnimationMixerLayer * UMovieSceneAnimMixerSystem::FindMixerLayer(TFunctionRef<bool (UMovieSceneAnimationMixerLayer *)> Predicate) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274232)

Комментарий исходника

```
Iterate all mixer layers known to this system and return the first one matching the predicate.
```

<a id="sym-274651"></a>

## UMovieSceneAnimMixerSystem::PreInitializeAllRootMotion

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 292 · prototype

```
void UMovieSceneAnimMixerSystem::PreInitializeAllRootMotion()
```

[Разбор связанной реализации](symbols-0275.md#sym-274234)

<a id="sym-274652"></a>

## UMovieSceneAnimMixerSystem::InitializeAllRootMotion

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 293 · prototype

```
void UMovieSceneAnimMixerSystem::InitializeAllRootMotion()
```

[Разбор связанной реализации](symbols-0275.md#sym-274240)

<a id="sym-274653"></a>

## UMovieSceneAnimMixerSystem::StoreBusData

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 298 · prototype

```
void UMovieSceneAnimMixerSystem::StoreBusData(FObjectKey BoundObject,FName BusName,TSharedPtr<FMovieSceneAnimBusData> Data)
```

[Разбор связанной реализации](symbols-0275.md#sym-274241)

Комментарий исходника

```
Store a pose result into the named bus for the given bound object
```

<a id="sym-274654"></a>

## UMovieSceneAnimMixerSystem::ReadBusData

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 301 · prototype

```
TSharedPtr<FMovieSceneAnimBusData> UMovieSceneAnimMixerSystem::ReadBusData(FObjectKey BoundObject,FName BusName) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274242)

Комментарий исходника

```
Read a stored bus pose for the given bound object and bus name (returns null if not written this frame)
```

<a id="sym-274655"></a>

## UMovieSceneAnimMixerSystem::ClearBusStorage

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 304 · prototype

```
void UMovieSceneAnimMixerSystem::ClearBusStorage()
```

[Разбор связанной реализации](symbols-0275.md#sym-274243)

Комментарий исходника

```
Clear all bus storage (called at the start of each evaluation frame)
```

<a id="sym-274656"></a>

## UMovieSceneAnimMixerSystem::GetOrCreateBusTopology

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 313 · prototype

```
FBusTopologyCache & UMovieSceneAnimMixerSystem::GetOrCreateBusTopology(FObjectKey ObjectKey)
```

[Разбор связанной реализации](symbols-0275.md#sym-274235)

<a id="sym-274657"></a>

## UMovieSceneAnimMixerSystem::RemoveStaleBusTopologies

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 314 · prototype

```
void UMovieSceneAnimMixerSystem::RemoveStaleBusTopologies(const TSet<FObjectKey> & ActiveObjects)
```

[Разбор связанной реализации](symbols-0275.md#sym-274239)

<a id="sym-274658"></a>

## UMovieSceneAnimMixerSystem::PushForceRootBoneDestinationScope

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 320 · prototype

```
void UMovieSceneAnimMixerSystem::PushForceRootBoneDestinationScope()
```

[Разбор связанной реализации](symbols-0275.md#sym-274236)

Комментарий исходника

```
Force-root-bone scope: while the counter is non-zero, normal (non-bus, non-bake-target)
mixer programs flip bForceRootBoneDestination on their FAnimNextStoreRootTransformTask.
Used by the binding-level Bake to Control Rig flow so the recorder captures root motion
on the root bone rather than having it applied to the actor.
```

<a id="sym-274659"></a>

## UMovieSceneAnimMixerSystem::PopForceRootBoneDestinationScope

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 321 · prototype

```
void UMovieSceneAnimMixerSystem::PopForceRootBoneDestinationScope()
```

[Разбор связанной реализации](symbols-0275.md#sym-274237)

<a id="sym-274660"></a>

## UMovieSceneAnimMixerSystem::IsForceRootBoneDestinationScopeActive

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 322 · prototype

```
bool UMovieSceneAnimMixerSystem::IsForceRootBoneDestinationScopeActive()
```

[Разбор связанной реализации](symbols-0275.md#sym-274238)

<a id="sym-274661"></a>

## UMovieSceneAnimMixerSystem::OnLink

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 341 · prototype

```
void UMovieSceneAnimMixerSystem::OnLink()
```

[Разбор связанной реализации](symbols-0275.md#sym-274245)

<a id="sym-274662"></a>

## UMovieSceneAnimMixerSystem::OnUnlink

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 342 · prototype

```
void UMovieSceneAnimMixerSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-0275.md#sym-274246)

<a id="sym-274663"></a>

## UMovieSceneAnimMixerSystem::IsRelevantImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 343 · prototype

```
bool UMovieSceneAnimMixerSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274244)

<a id="sym-274664"></a>

## UMovieSceneAnimMixerSystem::OnRun

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 344 · prototype

```
void UMovieSceneAnimMixerSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0275.md#sym-274248)

<a id="sym-274665"></a>

## UMovieSceneAnimMixerSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 345 · prototype

```
void UMovieSceneAnimMixerSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0275.md#sym-274255)

<a id="sym-274666"></a>

## UMovieSceneAnimMixerSystem::OnCleanTaggedGarbage

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 346 · prototype

```
void UMovieSceneAnimMixerSystem::OnCleanTaggedGarbage()
```

[Разбор связанной реализации](symbols-0275.md#sym-274256)

<a id="sym-274667"></a>

## UMovieSceneAnimMixerSystem::HandlePreFlush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimMixerSystem.h, строка 348 · prototype

```
void UMovieSceneAnimMixerSystem::HandlePreFlush(UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-0275.md#sym-274247)

<a id="sym-274668"></a>

## FMovieSceneAnimMixerEvaluationModifier::FMovieSceneAnimMixerEvaluationModifier

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 18 · function

```
FMovieSceneAnimMixerEvaluationModifier::FMovieSceneAnimMixerEvaluationModifier(TSharedPtr<FAnimNextEvaluationTask> InTaskToInject)
```

AST · строки 18–21

```
19 Инициализирует — : TaskToInject(InTaskToInject)
20 Пустое тело функции.
```

<a id="sym-274669"></a>

## FMovieSceneAnimMixerEvaluationModifier::PreEvaluate

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 24 · function

```
void FMovieSceneAnimMixerEvaluationModifier::PreEvaluate(UE::UAF::FEvaluateTraversalContext & Context) const
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-274670"></a>

## FMovieSceneAnimMixerEvaluationModifier::PostEvaluate

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 26 · prototype

```
void FMovieSceneAnimMixerEvaluationModifier::PostEvaluate(UE::UAF::FEvaluateTraversalContext & Context) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274270)

<a id="sym-274671"></a>

## FMovieSceneAnimNextInjectionTarget::FMovieSceneAnimNextInjectionTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 40 · function

```
FMovieSceneAnimNextInjectionTarget::FMovieSceneAnimNextInjectionTarget(const FAnimNextSoftVariableReference & InVariableReference)
```

AST · строки 40–44

```
41 Инициализирует — : InjectionSite(InVariableReference)
42 Пустое тело функции.
```

<a id="sym-274672"></a>

## FMovieSceneAnimNextInjectionTarget::FMovieSceneAnimNextInjectionTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 46 · function

```
FMovieSceneAnimNextInjectionTarget::FMovieSceneAnimNextInjectionTarget()
```

AST · строки 46–50

```
47 Инициализирует — : InjectionSite()
48 Пустое тело функции.
```

<a id="sym-274673"></a>

## GetTypeHash

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 60 · function

```
uint32 GetTypeHash(const FMovieSceneAnimNextInjectionTarget & Target)
```

AST · строки 60–63

```
62 Возвращает HashCombine(GetTypeHash(FMovieSceneAnimNextInjectionTarget::StaticStruct()), GetTypeHash(Target.InjectionSite))
```

<a id="sym-274674"></a>

## FMovieSceneAnimNextInjectionTarget::Serialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 66 · prototype

```
bool FMovieSceneAnimNextInjectionTarget::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0275.md#sym-274271)

<a id="sym-274675"></a>

## FMovieSceneAnimNextInjectionTarget::PostSerialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 67 · prototype

```
void FMovieSceneAnimNextInjectionTarget::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0275.md#sym-274272)

<a id="sym-274676"></a>

## FMovieSceneAnimNextInjectionTarget::GetShortDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 71 · function

```
FText FMovieSceneAnimNextInjectionTarget::GetShortDisplayName() const
```

AST · строки 71–78

```
73 Если (!InjectionSite.IsNone())
75   Возвращает FText::FromName(InjectionSite.GetName())
77 Возвращает NSLOCTEXT("MovieSceneAnimNextInjectionTarget", "UAFModuleInjection", "UAF Module Injection")
```

<a id="sym-274677"></a>

## UMovieSceneAnimNextTargetSystem::UMovieSceneAnimNextTargetSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 99 · prototype

```
UMovieSceneAnimNextTargetSystem::UMovieSceneAnimNextTargetSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274273)

<a id="sym-274678"></a>

## UMovieSceneAnimNextTargetSystem::AddReferencedObjects

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 101 · prototype

```
void UMovieSceneAnimNextTargetSystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0275.md#sym-274274)

<a id="sym-274679"></a>

## UMovieSceneAnimNextTargetSystem::OnUnlink

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 103 · prototype

```
void UMovieSceneAnimNextTargetSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-0275.md#sym-274275)

<a id="sym-274680"></a>

## UMovieSceneAnimNextTargetSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneAnimNextTargetSystem.h, строка 109 · prototype

```
void UMovieSceneAnimNextTargetSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0275.md#sym-274276)

<a id="sym-274681"></a>

## FMovieSceneSkeletalAnimationEvaluationTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneMixedSkeletalAnimationSystem.h, строка 56 · prototype

```
FMovieSceneSkeletalAnimationEvaluationTask::DECLARE_ANIM_EVALUATION_TASK(FMovieSceneSkeletalAnimationEvaluationTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-274682"></a>

## UMovieSceneMixedSkeletalAnimationSystem::UMovieSceneMixedSkeletalAnimationSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneMixedSkeletalAnimationSystem.h, строка 74 · prototype

```
UMovieSceneMixedSkeletalAnimationSystem::UMovieSceneMixedSkeletalAnimationSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274285)

<a id="sym-274683"></a>

## UMovieSceneMixedSkeletalAnimationSystem::OnRun

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneMixedSkeletalAnimationSystem.h, строка 78 · prototype

```
void UMovieSceneMixedSkeletalAnimationSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0275.md#sym-274286)

<a id="sym-274684"></a>

## UMovieSceneMixedSkeletalAnimationSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneMixedSkeletalAnimationSystem.h, строка 79 · prototype

```
void UMovieSceneMixedSkeletalAnimationSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0275.md#sym-274287)

<a id="sym-274685"></a>

## UMovieSceneMixerBakeTargetSystem::UMovieSceneMixerBakeTargetSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneMixerBakeTargetSystem.h, строка 48 · prototype

```
UMovieSceneMixerBakeTargetSystem::UMovieSceneMixerBakeTargetSystem(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0275.md#sym-274290)

<a id="sym-274686"></a>

## UMovieSceneMixerBakeTargetSystem::FBakedResult::IsValid

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneMixerBakeTargetSystem.h, строка 59 · function

```
bool UMovieSceneMixerBakeTargetSystem::FBakedResult::IsValid() const
```

Возвращает результат Pose.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает Pose.IsValid()
```

<a id="sym-274687"></a>

## UMovieSceneMixerBakeTargetSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneMixerBakeTargetSystem.h, строка 70 · prototype

```
void UMovieSceneMixerBakeTargetSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0275.md#sym-274291)

<a id="sym-274688"></a>

## FMovieSceneMixerRootMotionComponentData::GetInverseMeshToActorRotation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 126 · prototype

```
TOptional<FQuat> FMovieSceneMixerRootMotionComponentData::GetInverseMeshToActorRotation() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274301)

<a id="sym-274689"></a>

## FMovieSceneMixerRootMotionComponentData::Initialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 128 · prototype

```
void FMovieSceneMixerRootMotionComponentData::Initialize()
```

[Разбор связанной реализации](symbols-0275.md#sym-274303)

<a id="sym-274690"></a>

## FMovieSceneMixerRootMotionComponentData::UpdateActorTransformBaseline

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 133 · prototype

```
void FMovieSceneMixerRootMotionComponentData::UpdateActorTransformBaseline()
```

[Разбор связанной реализации](symbols-0275.md#sym-274304)

Комментарий исходника

```
Re-bases ActorTransform to the object's current position so a subsequent evaluation
doesn't apply root motion on top of the stale baseline. Used after the user manually
moves and keys the object.
```

<a id="sym-274691"></a>

## FMovieSceneMixerRootMotionComponentData::ConvertWorldSpaceRootToComponentSpace

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 137 · prototype

```
FTransform FMovieSceneMixerRootMotionComponentData::ConvertWorldSpaceRootToComponentSpace(const FTransform & InWorldSpaceRoot) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274302)

Комментарий исходника

```
Project a world-space root motion transform into the component/bone space the store
task writes onto the root bone. No-op unless bComponentSpaceRoot. Exposed so the
editor offset gizmo can place its drawn root the way the runtime renders it.
```

<a id="sym-274692"></a>

## FAnimNextConvertRootMotionToWorldSpaceTask::FAnimNextConvertRootMotionToWorldSpaceTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 204 · prototype

```
FAnimNextConvertRootMotionToWorldSpaceTask::FAnimNextConvertRootMotionToWorldSpaceTask()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-274693"></a>

## FAnimNextConvertRootMotionToWorldSpaceTask::FAnimNextConvertRootMotionToWorldSpaceTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 205 · prototype

```
FAnimNextConvertRootMotionToWorldSpaceTask::FAnimNextConvertRootMotionToWorldSpaceTask(const TSharedPtr<FMovieSceneMixerRootMotionComponentData> & InRootMotionData,const FTransform & InTransformOrigin,const FTransform & InRootTransform,const FVector & InRootOffsetOrigin,ESpaceConversions InConversions)
```

[Разбор связанной реализации](symbols-0275.md#sym-274305)

<a id="sym-274694"></a>

## FAnimNextConvertRootMotionToWorldSpaceTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 207 · prototype

```
FAnimNextConvertRootMotionToWorldSpaceTask FAnimNextConvertRootMotionToWorldSpaceTask::Make(const TSharedPtr<FMovieSceneMixerRootMotionComponentData> & InRootMotionData,const FTransform & InTransformOrigin,const FTransform & InRootTransform,const FVector & InRootOffsetOrigin,ESpaceConversions InConversions)
```

[Разбор связанной реализации](symbols-0275.md#sym-274306)

<a id="sym-274695"></a>

## FAnimNextConvertRootMotionToWorldSpaceTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 209 · prototype

```
void FAnimNextConvertRootMotionToWorldSpaceTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274307)

<a id="sym-274696"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 236 · prototype

```
ENUM_CLASS_FLAGS(FAnimNextConvertRootMotionToWorldSpaceTask::ESpaceConversions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-274697"></a>

## FAnimNextStoreRootTransformTask::FAnimNextStoreRootTransformTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 248 · prototype

```
FAnimNextStoreRootTransformTask FAnimNextStoreRootTransformTask::FAnimNextStoreRootTransformTask()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-274698"></a>

## FAnimNextStoreRootTransformTask::FAnimNextStoreRootTransformTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 249 · prototype

```
FAnimNextStoreRootTransformTask::FAnimNextStoreRootTransformTask(const TSharedPtr<FMovieSceneMixerRootMotionComponentData> & InRootMotionData,bool bInComponentHasKeyedTransform,bool bInRootComponentHasKeyedTransform)
```

[Разбор связанной реализации](symbols-0275.md#sym-274308)

<a id="sym-274699"></a>

## FAnimNextStoreRootTransformTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 251 · prototype

```
FAnimNextStoreRootTransformTask FAnimNextStoreRootTransformTask::Make(const TSharedPtr<FMovieSceneMixerRootMotionComponentData> & InRootMotionData,bool bInComponentHasKeyedTransform,bool bInRootComponentHasKeyedTransform)
```

[Разбор связанной реализации](symbols-0275.md#sym-274309)

<a id="sym-274700"></a>

## FAnimNextStoreRootTransformTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 253 · prototype

```
void FAnimNextStoreRootTransformTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274310)

<a id="sym-274701"></a>

## FAnimNextSetRootTransformAttributeTask::FAnimNextSetRootTransformAttributeTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 280 · prototype

```
FAnimNextSetRootTransformAttributeTask FAnimNextSetRootTransformAttributeTask::FAnimNextSetRootTransformAttributeTask()
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-274702"></a>

## FAnimNextSetRootTransformAttributeTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 282 · prototype

```
FAnimNextSetRootTransformAttributeTask FAnimNextSetRootTransformAttributeTask::Make(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0275.md#sym-274313)

<a id="sym-274703"></a>

## FAnimNextSetRootTransformAttributeTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 284 · prototype

```
void FAnimNextSetRootTransformAttributeTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274314)

<a id="sym-274704"></a>

## FAnimNextBakeRootAttributeToBoneTask::FAnimNextBakeRootAttributeToBoneTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 299 · prototype

```
FAnimNextBakeRootAttributeToBoneTask FAnimNextBakeRootAttributeToBoneTask::FAnimNextBakeRootAttributeToBoneTask()
```

Явное объявление · строки 299–299

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-274705"></a>

## FAnimNextBakeRootAttributeToBoneTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 301 · prototype

```
FAnimNextBakeRootAttributeToBoneTask FAnimNextBakeRootAttributeToBoneTask::Make(const TSharedPtr<FMovieSceneMixerRootMotionComponentData> & InRootMotionData)
```

[Разбор связанной реализации](symbols-0275.md#sym-274315)

<a id="sym-274706"></a>

## FAnimNextBakeRootAttributeToBoneTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 303 · prototype

```
void FAnimNextBakeRootAttributeToBoneTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274316)

<a id="sym-274707"></a>

## FAnimNextResetRootBoneTask::FAnimNextResetRootBoneTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 317 · prototype

```
FAnimNextResetRootBoneTask FAnimNextResetRootBoneTask::FAnimNextResetRootBoneTask()
```

Явное объявление · строки 317–317

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-274708"></a>

## FAnimNextResetRootBoneTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 319 · prototype

```
FAnimNextResetRootBoneTask FAnimNextResetRootBoneTask::Make()
```

[Разбор связанной реализации](symbols-0275.md#sym-274317)

<a id="sym-274709"></a>

## FAnimNextResetRootBoneTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 321 · prototype

```
void FAnimNextResetRootBoneTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274318)

<a id="sym-274710"></a>

## FAnimNextExtractRootMotionTask::FAnimNextExtractRootMotionTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 339 · prototype

```
FAnimNextExtractRootMotionTask FAnimNextExtractRootMotionTask::FAnimNextExtractRootMotionTask()
```

Явное объявление · строки 339–339

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-274711"></a>

## FAnimNextExtractRootMotionTask::Make

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 341 · prototype

```
FAnimNextExtractRootMotionTask FAnimNextExtractRootMotionTask::Make(EMovieSceneRootMotionSource InSource)
```

[Разбор связанной реализации](symbols-0275.md#sym-274319)

<a id="sym-274712"></a>

## FAnimNextExtractRootMotionTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 343 · prototype

```
void FAnimNextExtractRootMotionTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274320)

<a id="sym-274713"></a>

## UMovieSceneRootMotionSystem::UMovieSceneRootMotionSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 360 · prototype

```
UMovieSceneRootMotionSystem::UMovieSceneRootMotionSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0275.md#sym-274321)

<a id="sym-274714"></a>

## UMovieSceneRootMotionSystem::IsTransformKeyed

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 362 · prototype

```
bool UMovieSceneRootMotionSystem::IsTransformKeyed(const FObjectKey & Object) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274322)

<a id="sym-274715"></a>

## UMovieSceneRootMotionSystem::OnLink

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 366 · prototype

```
void UMovieSceneRootMotionSystem::OnLink()
```

[Разбор связанной реализации](symbols-0275.md#sym-274323)

<a id="sym-274716"></a>

## UMovieSceneRootMotionSystem::OnRun

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 367 · prototype

```
void UMovieSceneRootMotionSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0275.md#sym-274324)

<a id="sym-274717"></a>

## UMovieSceneRootMotionSystem::OnSchedulePersistentTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Public/Systems/MovieSceneRootMotionSystem.h, строка 368 · prototype

```
void UMovieSceneRootMotionSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0275.md#sym-274328)

<a id="sym-274718"></a>

## UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::GetDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/MovieSceneAnimationMaskDecorationEditor.cpp, строка 10 · function

```
UClass * UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::GetDecorationClass() const
```

Возвращает результат UMovieSceneAnimationMaskDecoration::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UMovieSceneAnimationMaskDecoration::StaticClass()
```

<a id="sym-274719"></a>

## UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/MovieSceneAnimationMaskDecorationEditor.cpp, строка 15 · function

```
const FSlateBrush * UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::GetIconBrush() const
```

AST · строки 15–18

```
17 Возвращает FMovieSceneAnimMixerEditorStyle::Get().GetBrush("Tracks.Masking")
```

<a id="sym-274720"></a>

## UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::MakeSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/MovieSceneAnimationMaskDecorationEditor.cpp, строка 20 · function

```
TSharedPtr<ISequencerSection> UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::MakeSectionInterface(UMovieSceneSection & Section,UMovieSceneTrack & OwningTrack,FGuid ObjectBinding)
```

AST · строки 20–23

```
22 Возвращает MakeShared<FAnimMixerMaskSection>(Section)
```

<a id="sym-274721"></a>

## UE::Sequencer::FAnimMixerMaskSection::FAnimMixerMaskSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/MovieSceneAnimationMaskDecorationEditor.h, строка 16 · function

```
UE::Sequencer::FAnimMixerMaskSection::FAnimMixerMaskSection(UMovieSceneSection & InSection)
```

AST · строки 16–18

```
17 Инициализирует — : FSequencerSection(InSection)
18 Пустое тело функции.
```

<a id="sym-274722"></a>

## UE::Sequencer::FAnimMixerMaskSection::GetSectionTitle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/MovieSceneAnimationMaskDecorationEditor.h, строка 21 · function

```
FText UE::Sequencer::FAnimMixerMaskSection::GetSectionTitle() const
```

AST · строки 21–34

```
23 Если (TStrongObjectPtr<UMovieSceneSection> Section = WeakSection.Pin())
25   Если (UMovieSceneAnimMixerMaskSection* MaskSection = Cast<UMovieSceneAnimMixerMaskSection>(Section.Get()))
27     Если (const UUAFBlendMask* BlendMask = MaskSection->GetBlendMask().ResolveObjectPtr())
29       Возвращает FText::FromString(BlendMask->GetName())
33 Возвращает FText()
```

<a id="sym-274723"></a>

## UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::GetDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/MovieSceneAnimationMaskDecorationEditor.h, строка 40 · prototype

```
UClass * UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::GetDecorationClass() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274718)

<a id="sym-274724"></a>

## UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/MovieSceneAnimationMaskDecorationEditor.h, строка 41 · prototype

```
const FSlateBrush * UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274719)

<a id="sym-274725"></a>

## UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::MakeSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/MovieSceneAnimationMaskDecorationEditor.h, строка 43 · prototype

```
TSharedPtr<ISequencerSection> UE::Sequencer::FMovieSceneAnimationMaskDecorationEditor::MakeSectionInterface(UMovieSceneSection & Section,UMovieSceneTrack & OwningTrack,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0275.md#sym-274720)

<a id="sym-274726"></a>

## UE::Sequencer::FAnimBusSectionInterface::FAnimBusSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 24 · function

```
UE::Sequencer::FAnimBusSectionInterface::FAnimBusSectionInterface(UMovieSceneSection & InSection,UMovieSceneTrack & InTrack,FGuid InObjectBinding,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 24–30

```
25 Инициализирует — : FSequencerSection(InSection) , WeakTrack(&InTrack) , WeakSequencer(InSequencer) , ObjectBindingId(InObjectBinding)
29 Пустое тело функции.
```

<a id="sym-274727"></a>

## UE::Sequencer::FAnimBusSectionInterface::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 32 · function

```
const FSlateBrush * UE::Sequencer::FAnimBusSectionInterface::GetIconBrush() const
```

AST · строки 32–35

```
34 Возвращает FMovieSceneAnimMixerEditorStyle::Get().GetBrush("Tracks.Bus")
```

<a id="sym-274728"></a>

## UE::Sequencer::FAnimBusSectionInterface::GetSectionTitle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 37 · function

```
FText UE::Sequencer::FAnimBusSectionInterface::GetSectionTitle() const
```

AST · строки 37–45

```
39 Объявляет — UMovieSceneAnimBusSection* BusSection = GetBusSection();
40 Если (BusSection && !BusSection->BusName.IsNone())
42   Возвращает FText::Format(LOCTEXT("BusSectionTitleFmt", "Bus: {0}"), FText::FromName(BusSection->BusName))
44 Возвращает LOCTEXT("BusSectionTitle", "Bus")
```

<a id="sym-274729"></a>

## UE::Sequencer::FAnimBusSectionInterface::GetSectionToolTip

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 47 · function

```
FText UE::Sequencer::FAnimBusSectionInterface::GetSectionToolTip() const
```

AST · строки 47–55

```
49 Объявляет — UMovieSceneAnimBusSection* BusSection = GetBusSection();
50 Если (BusSection && !BusSection->BusName.IsNone())
52   Возвращает FText::Format(LOCTEXT("BusSectionTooltipFmt", "Reads pose from bus '{0}'"), FText::FromName(BusSection->BusName))
54 Возвращает LOCTEXT("BusSectionTooltip", "Bus section (no bus assigned)")
```

<a id="sym-274730"></a>

## UE::Sequencer::FAnimBusSectionInterface::GetBusSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 57 · function

```
UMovieSceneAnimBusSection * UE::Sequencer::FAnimBusSectionInterface::GetBusSection() const
```

AST · строки 57–60

```
59 Возвращает Cast<UMovieSceneAnimBusSection>(WeakSection.Get())
```

<a id="sym-274731"></a>

## UE::Sequencer::FAnimBusSectionInterface::GetMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 62 · function

```
UMovieSceneAnimationMixerTrack * UE::Sequencer::FAnimBusSectionInterface::GetMixerTrack() const
```

AST · строки 62–65

```
64 Возвращает Cast<UMovieSceneAnimationMixerTrack>(WeakTrack.Get())
```

<a id="sym-274732"></a>

## UE::Sequencer::FAnimBusSectionInterface::BuildSectionContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 67 · function

```
void UE::Sequencer::FAnimBusSectionInterface::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

AST · строки 67–74

```
69 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeBus", "Change Bus..."), LOCTEXT("ChangeBusTooltip", "Change which bus this section reads from."), FNewMenuDelegate::CreateSP(this, &FAnimBusSectionInterface::PopulateChangeBusMenu) )
```

<a id="sym-274733"></a>

## UE::Sequencer::FAnimBusSectionInterface::PopulateChangeBusMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 76 · function

```
void UE::Sequencer::FAnimBusSectionInterface::PopulateChangeBusMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 76–162

```
78 Объявляет — TWeakPtr<FAnimBusSectionInterface> WeakThis = SharedThis(this);
79 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
80 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = GetMixerTrack();
82 Объявляет — TArray<UMovieSceneAnimationMixerTrack*> TracksForObject = Sequencer ? AnimMixerEditorBusUtils::GatherMixerTracksForSameObject(MixerTrack, *Sequencer) : TArray<UMovieSceneAnimationMixerTrack*>();
89 Объявляет — TArray<FName> KnownBuses = AnimMixerEditorBusUtils::GatherBusNamesFromTracks(TracksForObject);
91 Объявляет — UMovieSceneAnimBusSection* BusSection = GetBusSection();
92 Объявляет — const FName CurrentBusName = BusSection ? BusSection->BusName : NAME_None;
94 Перебор — for (const FName& BusName : KnownBuses)
96   Если (BusName == CurrentBusName)
98     Переходит к следующей итерации — continue;
101   Объявляет — const bool bWouldCycle = MixerTrack && FAnimMixerBusUtils::WouldBusSectionCreateCycle(BusName, MixerTrack, TracksForObject);
104   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(BusName), bWouldCycle ? FText::Format(LOCTEXT("ChangeBusCycleTooltip", "Cannot read from bus '{0}': would create a dependency cycle."), FText::FromName(BusName)) : FText::Format(LOCTEXT("ChangeBusEntryTooltip", "Read from bus '{0}'."), FText::FromName(BusName)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakThis, BusName]() { if (TSharedPtr<FAnimBusSectionInterface> This = WeakThis.Pin()) { This->ChangeBusName(BusName); } FSlateApplication::Get().DismissAllMenus(); }), FCanExecuteAction::CreateLambda([bWouldCycle]() { return !bWouldCycle; })) )
124 Объявляет — TSharedRef<SEditableTextBox> TextBox = SNew(SEditableTextBox) .HintText(LOCTEXT("BusNameHint", "Enter bus name...")) .OnTextCommitted_Lambda([WeakThis, TracksForObject](const FText& InText, ETextCommit::Type CommitType) { TSharedPtr<FAnimBusSectionInterface> This = WeakThis.Pin(); if (!This) { return; } if (CommitType == ETextCommit::OnEnter && !InText.IsEmpty()) { FName BusName(*InText.ToString()); UMovieSceneAnimationMixerTrack* Track = This->GetMixerTrack(); if (Track && FAnimMixerBusUtils::WouldBusSectionCreateCycle(BusName, Track, TracksForObject)) { FNotificationInfo Info(FText::Format( LOCTEXT("ChangeBusCycleBlocked", "Cannot read from bus '{0}': would create a dependency cycle."), FText::FromName(BusName))); Info.ExpireDuration = 4.0f; FSlateNotificationManager::Get().AddNotification(Info); return; } This->ChangeBusName(BusName); FSlateApplication::Get().DismissAllMenus(); } });
151 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f) .FillWidth(1.0f) [ TextBox ], LOCTEXT("NewBusNameLabel", "Bus Name"), /*bNoIndent=*/ true )
```

<a id="sym-274734"></a>

## UE::Sequencer::FAnimBusSectionInterface::PopulateChangeBusMenu::__anonb319eb580102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 112 · function

```
UE::Sequencer::FAnimBusSectionInterface::PopulateChangeBusMenu::__anonb319eb580102()
```

Лямбда AST · строки 112–118

```
111 Захват лямбды — [WeakThis, BusName]
113 Если (TSharedPtr<FAnimBusSectionInterface> This = WeakThis.Pin())
115   Вызывает This->ChangeBusName(BusName)
117 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-274735"></a>

## UE::Sequencer::FAnimBusSectionInterface::PopulateChangeBusMenu::__anonb319eb580202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 119 · function

```
UE::Sequencer::FAnimBusSectionInterface::PopulateChangeBusMenu::__anonb319eb580202()
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [bWouldCycle]
119 Возвращает !bWouldCycle
```

<a id="sym-274736"></a>

## UE::Sequencer::FAnimBusSectionInterface::PopulateChangeBusMenu::__anonb319eb580302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 127 · function

```
UE::Sequencer::FAnimBusSectionInterface::PopulateChangeBusMenu::__anonb319eb580302(const FText& InText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 127–149

```
126 Захват лямбды — [WeakThis, TracksForObject]
128 Объявляет — TSharedPtr<FAnimBusSectionInterface> This = WeakThis.Pin();
129 Если (!This)
131   Завершает вызов без значения
133 Если (CommitType == ETextCommit::OnEnter && !InText.IsEmpty())
135   Объявляет — FName BusName(*InText.ToString());
136   Объявляет — UMovieSceneAnimationMixerTrack* Track = This->GetMixerTrack();
137   Если (Track && FAnimMixerBusUtils::WouldBusSectionCreateCycle(BusName, Track, TracksForObject))
139     Объявляет — FNotificationInfo Info(FText::Format( LOCTEXT("ChangeBusCycleBlocked", "Cannot read from bus '{0}': would create a dependency cycle."), FText::FromName(BusName)));
142     Записывает в Info.ExpireDuration значение 4.0f
143     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
144     Завершает вызов без значения
146   Вызывает This->ChangeBusName(BusName)
147   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-274737"></a>

## UE::Sequencer::FAnimBusSectionInterface::ChangeBusName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.cpp, строка 164 · function

```
void UE::Sequencer::FAnimBusSectionInterface::ChangeBusName(FName NewBusName)
```

AST · строки 164–175

```
166 Объявляет — UMovieSceneAnimBusSection* BusSection = GetBusSection();
167 Если (!BusSection || NewBusName.IsNone())
169   Завершает вызов без значения
172 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeBusName", "Change Bus Name"));
173 Вызывает BusSection->Modify()
174 Записывает в BusSection->BusName значение NewBusName
```

<a id="sym-274738"></a>

## UE::Sequencer::FAnimBusSectionInterface::FAnimBusSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 24 · prototype

```
UE::Sequencer::FAnimBusSectionInterface::FAnimBusSectionInterface(UMovieSceneSection & InSection,UMovieSceneTrack & InTrack,FGuid InObjectBinding,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274726)

<a id="sym-274739"></a>

## UE::Sequencer::FAnimBusSectionInterface::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 26 · prototype

```
const FSlateBrush * UE::Sequencer::FAnimBusSectionInterface::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274727)

<a id="sym-274740"></a>

## UE::Sequencer::FAnimBusSectionInterface::GetSectionTitle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 27 · prototype

```
FText UE::Sequencer::FAnimBusSectionInterface::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274728)

<a id="sym-274741"></a>

## UE::Sequencer::FAnimBusSectionInterface::GetSectionToolTip

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 28 · prototype

```
FText UE::Sequencer::FAnimBusSectionInterface::GetSectionToolTip() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274729)

<a id="sym-274742"></a>

## UE::Sequencer::FAnimBusSectionInterface::SectionIsResizable

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 29 · function

```
bool UE::Sequencer::FAnimBusSectionInterface::SectionIsResizable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-274743"></a>

## UE::Sequencer::FAnimBusSectionInterface::IsDeletable

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 30 · function

```
bool UE::Sequencer::FAnimBusSectionInterface::IsDeletable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-274744"></a>

## UE::Sequencer::FAnimBusSectionInterface::BuildSectionContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 31 · prototype

```
void UE::Sequencer::FAnimBusSectionInterface::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

[Разбор связанной реализации](symbols-0275.md#sym-274732)

<a id="sym-274745"></a>

## UE::Sequencer::FAnimBusSectionInterface::PopulateChangeBusMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 34 · prototype

```
void UE::Sequencer::FAnimBusSectionInterface::PopulateChangeBusMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0275.md#sym-274733)

<a id="sym-274746"></a>

## UE::Sequencer::FAnimBusSectionInterface::ChangeBusName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 35 · prototype

```
void UE::Sequencer::FAnimBusSectionInterface::ChangeBusName(FName NewBusName)
```

[Разбор связанной реализации](symbols-0275.md#sym-274737)

<a id="sym-274747"></a>

## UE::Sequencer::FAnimBusSectionInterface::GetBusSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 37 · prototype

```
UMovieSceneAnimBusSection * UE::Sequencer::FAnimBusSectionInterface::GetBusSection() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274730)

<a id="sym-274748"></a>

## UE::Sequencer::FAnimBusSectionInterface::GetMixerTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionInterface.h, строка 38 · prototype

```
UMovieSceneAnimationMixerTrack * UE::Sequencer::FAnimBusSectionInterface::GetMixerTrack() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274731)

<a id="sym-274749"></a>

## FAnimBusSectionMenuProvider::GetHandledMixerItemClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionMenuProvider.cpp, строка 24 · function

```
const UClass * FAnimBusSectionMenuProvider::GetHandledMixerItemClass() const
```

Возвращает результат UMovieSceneAnimBusSection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UMovieSceneAnimBusSection::StaticClass()
```

<a id="sym-274750"></a>

## FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionMenuProvider.cpp, строка 29 · function

```
void FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TSharedPtr<ISequencer> Sequencer,int32 RowIndex)
```

AST · строки 29–189

```
36 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track);
37 Если (!MixerTrack || !Sequencer)
39   Завершает вызов без значения
45 Объявляет — TArray<UMovieSceneAnimationMixerTrack*> TracksForObject = AnimMixerEditorBusUtils::GatherMixerTracksForSameObject(MixerTrack, *Sequencer);
48 Объявляет — TArray<FName> KnownBuses = AnimMixerEditorBusUtils::GatherBusNamesFromTracks(TracksForObject);
50 Объявляет — TWeakObjectPtr<UMovieSceneAnimationMixerTrack> WeakMixerTrack = MixerTrack;
51 Объявляет — TWeakPtr<ISequencer> WeakSequencer = Sequencer;
54 Объявляет — TFunction<void(FName)> CreateBusSection = [WeakMixerTrack, RowIndex, WeakSequencer](FName InBusName) { TSharedPtr<ISequencer> Seq = WeakSequencer.Pin(); UMovieSceneAnimationMixerTrack* MixTrack = WeakMixerTrack.Get(); if (!Seq || !MixTrack || InBusName.IsNone()) { return; } // Check for cycles before modifying the track TArray<UMovieSceneAnimationMixerTrack*> TracksForObject = AnimMixerEditorBusUtils::GatherMixerTracksForSameObject(MixTrack, *Seq); if (FAnimMixerBusUtils::WouldBusSectionCreateCycle(InBusName, MixTrack, TracksForObject)) { FNotificationInfo Info(LOCTEXT("BusCycleDetected", "Cannot add bus section: this would create a dependency cycle.")); Info.ExpireDuration = 4.0f; FSlateNotificationManager::Get().AddNotification(Info); return; } FScopedTransaction Transaction(LOCTEXT("AddBusSection", "Add Bus Section")); MixTrack->Modify(); UMovieSceneAnimBusSection* NewSection = NewObject<UMovieSceneAnimBusSection>(MixTrack, NAME_None, RF_Transactional); NewSection->BusName = InBusName; // Determine the row index for the new section int32 NewRowIndex = RowIndex; if (NewRowIndex == INDEX_NONE) { int32 MaxRowIndex = -1; for (UMovieSceneSection* Section : MixTrack->GetAllSections()) { MaxRowIndex = FMath::Max(MaxRowIndex, Section->GetRowIndex()); } NewRowIndex = FMath::Max(MaxRowIndex + 1, MixTrack->GetNextChildTrackRowIndex()); } NewSection->SetRowIndex(NewRowIndex); static_cast<UMovieSceneTrack*>(MixTrack)->AddSection(UMovieSceneTrack::FSectionParameter{*NewSection}); // Auto-add root motion settings if the bus source has root motion if (TSharedPtr<UE::MovieScene::FSharedPlaybackState> PlaybackState = Seq->FindSharedPlaybackState()) { if (UMovieSceneEntitySystemLinker* SeqLinker = PlaybackState->GetLinker()) { if (UMovieSceneAnimMixerSystem* MixerSystem = SeqLinker->FindSystem<UMovieSceneAnimMixerSystem>()) { FGuid BindingGuid = MixTrack->FindObjectBindingGuid(); TArrayView<TWeakObjectPtr<>> BoundObjects = Seq->FindObjectsInCurrentSequence(BindingGuid); for (const TWeakObjectPtr<>& WeakObj : BoundObjects) { if (UObject* BoundObj = WeakObj.Get()) { // Resolve to the skeletal mesh component, matching // how the mixer system keys bus storage. UObject* ResolvedObj = BoundObj; if (AActor* Actor = Cast<AActor>(BoundObj)) { if (USkeletalMeshComponent* SkelMesh = Actor->FindComponentByClass<USkeletalMeshComponent>()) { ResolvedObj = SkelMesh; } } TSharedPtr<FMovieSceneAnimBusData> BusData = MixerSystem->ReadBusData(FObjectKey(ResolvedObj), InBusName); if (BusData && BusData->bHasRootMotion) { auto* RootMotionSettings = NewObject<UMovieSceneRootMotionSettingsDecoration>( NewSection, UMovieSceneRootMotionSettingsDecoration::StaticClass(), NAME_None, RF_Transactional); // Default to world space since buses bake their root motion back to the root bone in world space RootMotionSettings->RootMotionSpace.SetDefault((uint8)EMovieSceneRootMotionSpace::WorldSpace); NewSection->AddDecoration(RootMotionSettings); break; } } } } } } Seq->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded); };
137 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("BusSectionMenu", "Bus"), LOCTEXT("BusSectionMenuTooltip", "Add a bus section that reads from a named bus."), FNewMenuDelegate::CreateLambda([KnownBuses, CreateBusSection, WeakMixerTrack, TracksForObject](FMenuBuilder& SubMenuBuilder) { UMovieSceneAnimationMixerTrack* MixTrack = WeakMixerTrack.Get(); for (const FName& BusName : KnownBuses) { const bool bWouldCycle = MixTrack && FAnimMixerBusUtils::WouldBusSectionCreateCycle(BusName, MixTrack, TracksForObject); SubMenuBuilder.AddMenuEntry( FText::FromName(BusName), bWouldCycle ? FText::Format(LOCTEXT("BusSectionCycleTooltip", "Cannot read from bus '{0}': would create a dependency cycle."), FText::FromName(BusName)) : FText::Format(LOCTEXT("BusSectionEntryTooltip", "Read from bus '{0}'."), FText::FromName(BusName)), FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.Bus"), FUIAction( FExecuteAction::CreateLambda([CreateBusSection, BusName]() { CreateBusSection(BusName); }), FCanExecuteAction::CreateLambda([bWouldCycle]() { return !bWouldCycle; })) ); } // "New Bus..." with inline text input TSharedRef<SEditableTextBox> TextBox = SNew(SEditableTextBox) .HintText(LOCTEXT("NewBusNameHint", "Enter bus name...")) .OnTextCommitted_Lambda([CreateBusSection](const FText& InText, ETextCommit::Type CommitType) { if (CommitType == ETextCommit::OnEnter && !InText.IsEmpty()) { FName BusName(*InText.ToString()); CreateBusSection(BusName); FSlateApplication::Get().DismissAllMenus(); } }); SubMenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f) .FillWidth(1.0f) [ TextBox ], LOCTEXT("NewBusLabel", "New Bus..."), /*bNoIndent=*/ true ); }), /*bInOpenSubMenuOnClick=*/ false, FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.Bus") )
```

<a id="sym-274751"></a>

## FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu::__anon9f99dae70102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionMenuProvider.cpp, строка 55 · function

```
FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu::__anon9f99dae70102(FName InBusName)
```

Лямбда AST · строки 55–135

```
54 Захват лямбды — [WeakMixerTrack, RowIndex, WeakSequencer]
56 Объявляет — TSharedPtr<ISequencer> Seq = WeakSequencer.Pin();
57 Объявляет — UMovieSceneAnimationMixerTrack* MixTrack = WeakMixerTrack.Get();
58 Если (!Seq || !MixTrack || InBusName.IsNone())
60   Завершает вызов без значения
64 Объявляет — TArray<UMovieSceneAnimationMixerTrack*> TracksForObject = AnimMixerEditorBusUtils::GatherMixerTracksForSameObject(MixTrack, *Seq);
65 Если (FAnimMixerBusUtils::WouldBusSectionCreateCycle(InBusName, MixTrack, TracksForObject))
67   Объявляет — FNotificationInfo Info(LOCTEXT("BusCycleDetected", "Cannot add bus section: this would create a dependency cycle."));
68   Записывает в Info.ExpireDuration значение 4.0f
69   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
70   Завершает вызов без значения
73 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddBusSection", "Add Bus Section"));
74 Вызывает MixTrack->Modify()
76 Объявляет — UMovieSceneAnimBusSection* NewSection = NewObject<UMovieSceneAnimBusSection>(MixTrack, NAME_None, RF_Transactional);
77 Записывает в NewSection->BusName значение InBusName
80 Объявляет — int32 NewRowIndex = RowIndex;
81 Если (NewRowIndex == INDEX_NONE)
83   Объявляет — int32 MaxRowIndex = -1;
84   Перебор — for (UMovieSceneSection* Section : MixTrack->GetAllSections())
86     Записывает в MaxRowIndex значение FMath::Max(MaxRowIndex, Section->GetRowIndex())
88   Записывает в NewRowIndex значение FMath::Max(MaxRowIndex + 1, MixTrack->GetNextChildTrackRowIndex())
90 Вызывает NewSection->SetRowIndex(NewRowIndex)
92 Вызывает static_cast<UMovieSceneTrack*>(MixTrack)->AddSection(UMovieSceneTrack::FSectionParameter{*NewSection})
95 Если (TSharedPtr<UE::MovieScene::FSharedPlaybackState> PlaybackState = Seq->FindSharedPlaybackState())
97   Если (UMovieSceneEntitySystemLinker* SeqLinker = PlaybackState->GetLinker())
99     Если (UMovieSceneAnimMixerSystem* MixerSystem = SeqLinker->FindSystem<UMovieSceneAnimMixerSystem>())
101       Объявляет — FGuid BindingGuid = MixTrack->FindObjectBindingGuid();
102       Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Seq->FindObjectsInCurrentSequence(BindingGuid);
103       Перебор — for (const TWeakObjectPtr<>& WeakObj : BoundObjects)
105         Если (UObject* BoundObj = WeakObj.Get())
109           Объявляет — UObject* ResolvedObj = BoundObj;
110           Если (AActor* Actor = Cast<AActor>(BoundObj))
112             Если (USkeletalMeshComponent* SkelMesh = Actor->FindComponentByClass<USkeletalMeshComponent>())
114               Записывает в ResolvedObj значение SkelMesh
117           Объявляет — TSharedPtr<FMovieSceneAnimBusData> BusData = MixerSystem->ReadBusData(FObjectKey(ResolvedObj), InBusName);
118           Если (BusData && BusData->bHasRootMotion)
120             Объявляет — auto* RootMotionSettings = NewObject<UMovieSceneRootMotionSettingsDecoration>( NewSection, UMovieSceneRootMotionSettingsDecoration::StaticClass(), NAME_None, RF_Transactional);
124             Вызывает RootMotionSettings->RootMotionSpace.SetDefault((uint8)EMovieSceneRootMotionSpace::WorldSpace)
125             Вызывает NewSection->AddDecoration(RootMotionSettings)
126             Выходит из ближайшего цикла или switch — break;
134 Вызывает Seq->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-274752"></a>

## FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu::__anon9f99dae70202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionMenuProvider.cpp, строка 141 · function

```
FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu::__anon9f99dae70202(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 141–185

```
140 Захват лямбды — [KnownBuses, CreateBusSection, WeakMixerTrack, TracksForObject]
142 Объявляет — UMovieSceneAnimationMixerTrack* MixTrack = WeakMixerTrack.Get();
144 Перебор — for (const FName& BusName : KnownBuses)
146   Объявляет — const bool bWouldCycle = MixTrack && FAnimMixerBusUtils::WouldBusSectionCreateCycle(BusName, MixTrack, TracksForObject);
149   Вызывает SubMenuBuilder.AddMenuEntry( FText::FromName(BusName), bWouldCycle ? FText::Format(LOCTEXT("BusSectionCycleTooltip", "Cannot read from bus '{0}': would create a dependency cycle."), FText::FromName(BusName)) : FText::Format(LOCTEXT("BusSectionEntryTooltip", "Read from bus '{0}'."), FText::FromName(BusName)), FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.Bus"), FUIAction( FExecuteAction::CreateLambda([CreateBusSection, BusName]() { CreateBusSection(BusName); }), FCanExecuteAction::CreateLambda([bWouldCycle]() { return !bWouldCycle; })) )
162 Объявляет — TSharedRef<SEditableTextBox> TextBox = SNew(SEditableTextBox) .HintText(LOCTEXT("NewBusNameHint", "Enter bus name...")) .OnTextCommitted_Lambda([CreateBusSection](const FText& InText, ETextCommit::Type CommitType) { if (CommitType == ETextCommit::OnEnter && !InText.IsEmpty()) { FName BusName(*InText.ToString()); CreateBusSection(BusName); FSlateApplication::Get().DismissAllMenus(); } });
174 Вызывает SubMenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f) .FillWidth(1.0f) [ TextBox ], LOCTEXT("NewBusLabel", "New Bus..."), /*bNoIndent=*/ true )
```

<a id="sym-274753"></a>

## FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu::__anon9f99dae70202::__anon9f99dae70302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionMenuProvider.cpp, строка 156 · function

```
FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu::__anon9f99dae70202::__anon9f99dae70302()
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [CreateBusSection, BusName]
156 Вызывает CreateBusSection(BusName)
```

<a id="sym-274754"></a>

## FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu::__anon9f99dae70202::__anon9f99dae70402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionMenuProvider.cpp, строка 157 · function

```
FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu::__anon9f99dae70202::__anon9f99dae70402()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [bWouldCycle]
157 Возвращает !bWouldCycle
```

<a id="sym-274755"></a>

## FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu::__anon9f99dae70202::__anon9f99dae70502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionMenuProvider.cpp, строка 165 · function

```
FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu::__anon9f99dae70202::__anon9f99dae70502(const FText& InText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 165–172

```
164 Захват лямбды — [CreateBusSection]
166 Если (CommitType == ETextCommit::OnEnter && !InText.IsEmpty())
168   Объявляет — FName BusName(*InText.ToString());
169   Вызывает CreateBusSection(BusName)
170   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-274756"></a>

## FAnimBusSectionMenuProvider::GetHandledMixerItemClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionMenuProvider.h, строка 12 · prototype

```
const UClass * FAnimBusSectionMenuProvider::GetHandledMixerItemClass() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274749)

<a id="sym-274757"></a>

## FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionMenuProvider.h, строка 13 · prototype

```
void FAnimBusSectionMenuProvider::PopulateAddMixerItemMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TSharedPtr<ISequencer> Sequencer,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0275.md#sym-274750)

<a id="sym-274758"></a>

## FAnimBusSectionMenuProvider::GetMixerItemMenuPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusSectionMenuProvider.h, строка 14 · function

```
int32 FAnimBusSectionMenuProvider::GetMixerItemMenuPriority() const
```

AST · строки 14–14

```
14 Возвращает 50
```

<a id="sym-274759"></a>

## FAnimBusTargetMenuProvider::GetHandledTargetStructType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.cpp, строка 20 · function

```
UScriptStruct * FAnimBusTargetMenuProvider::GetHandledTargetStructType() const
```

Возвращает результат FMovieSceneAnimBusTarget::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FMovieSceneAnimBusTarget::StaticStruct()
```

<a id="sym-274760"></a>

## FAnimBusTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.cpp, строка 25 · function

```
void FAnimBusTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected,TSharedPtr<ISequencer> Sequencer,UMovieSceneAnimationMixerTrack * Track)
```

AST · строки 25–37

```
32 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("BusTarget", "Bus Target"), LOCTEXT("BusTargetTooltip", "Write the mixer's evaluated pose to a named bus for consumption by other mixers."), FNewMenuDelegate::CreateRaw(this, &FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu, BoundObject, OnTargetSelected, Sequencer, Track) )
```

<a id="sym-274761"></a>

## FAnimBusTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.cpp, строка 39 · function

```
void FAnimBusTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

Передаёт управление PopulateTargetMenu с аргументами MenuBuilder, BoundObject, OnTargetSelected, nullptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 39–45

```
44 Вызывает PopulateTargetMenu(MenuBuilder, BoundObject, OnTargetSelected, nullptr, nullptr)
```

<a id="sym-274762"></a>

## FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.cpp, строка 47 · function

```
void FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected,TSharedPtr<ISequencer> Sequencer,UMovieSceneAnimationMixerTrack * Track)
```

AST · строки 47–139

```
57 Объявляет — TArray<UMovieSceneAnimationMixerTrack*> TracksForObject;
58 Если (Sequencer)
60   Записывает в TracksForObject значение Track ? AnimMixerEditorBusUtils::GatherMixerTracksForSameObject(Track, *Sequencer) : AnimMixerEditorBusUtils::GatherMixerTracksForBoundObject(BoundObject, *Sequencer)
65 Объявляет — TArray<FName> KnownBuses = AnimMixerEditorBusUtils::GatherBusNamesFromTracks(TracksForObject);
67 Перебор — for (const FName& BusName : KnownBuses)
69   Объявляет — const bool bWouldCycle = Track && FAnimMixerBusUtils::WouldBusTargetCreateCycle(BusName, Track, TracksForObject);
72   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(BusName), bWouldCycle ? FText::Format(LOCTEXT("BusTargetCycleTooltip", "Cannot target bus '{0}': would create a dependency cycle."), FText::FromName(BusName)) : FText::Format(LOCTEXT("BusTargetEntryTooltip", "Write to bus '{0}'."), FText::FromName(BusName)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OnTargetSelected, BusName]() { OnTargetSelected(TInstancedStruct<FMovieSceneAnimBusTarget>::Make(BusName)); FSlateApplication::Get().DismissAllMenus(); }), FCanExecuteAction::CreateLambda([bWouldCycle]() { return !bWouldCycle; })) )
89 Объявляет — TSharedRef<SEditableTextBox> TextBox = SNew(SEditableTextBox) .HintText(LOCTEXT("NewBusNameHint", "Enter bus name...")) .OnTextCommitted_Lambda([OnTargetSelected](const FText& InText, ETextCommit::Type CommitType) { if (CommitType == ETextCommit::OnEnter && !InText.IsEmpty()) { FName BusName(*InText.ToString()); OnTargetSelected(TInstancedStruct<FMovieSceneAnimBusTarget>::Make(BusName)); FSlateApplication::Get().DismissAllMenus(); } });
104 Вызывает TextBox->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda( [WeakTextBox = TWeakPtr<SEditableTextBox>(TextBox)](double, float) -> EActiveTimerReturnType { TSharedPtr<SEditableTextBox> Box = WeakTextBox.Pin(); if (!Box.IsValid()) { return EActiveTimerReturnType::Stop; } FWidgetPath WidgetToFocusPath; if (FSlateApplication::Get().GeneratePathToWidgetUnchecked(Box.ToSharedRef(), WidgetToFocusPath) && WidgetToFocusPath.IsValid()) { FSlateApplication::Get().SetKeyboardFocus(WidgetToFocusPath, EFocusCause::SetDirectly); if (TSharedPtr<SWindow> Window = WidgetToFocusPath.GetWindow()) { Window->SetWidgetToFocusOnActivate(Box); } return EActiveTimerReturnType::Stop; } // Not in a window yet; retry next tick. return EActiveTimerReturnType::Continue; }))
128 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f) .FillWidth(1.0f) [ TextBox ], LOCTEXT("NewBusLabel", "New Bus..."), /*bNoIndent=*/ true )
```

<a id="sym-274763"></a>

## FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu::__anon359259f90102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.cpp, строка 80 · function

```
FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu::__anon359259f90102()
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [OnTargetSelected, BusName]
81 Вызывает OnTargetSelected(TInstancedStruct<FMovieSceneAnimBusTarget>::Make(BusName))
82 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-274764"></a>

## FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu::__anon359259f90202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.cpp, строка 84 · function

```
FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu::__anon359259f90202()
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [bWouldCycle]
84 Возвращает !bWouldCycle
```

<a id="sym-274765"></a>

## FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu::__anon359259f90302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.cpp, строка 92 · function

```
FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu::__anon359259f90302(const FText& InText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — [OnTargetSelected]
93 Если (CommitType == ETextCommit::OnEnter && !InText.IsEmpty())
95   Объявляет — FName BusName(*InText.ToString());
96   Вызывает OnTargetSelected(TInstancedStruct<FMovieSceneAnimBusTarget>::Make(BusName))
97   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-274766"></a>

## FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu::__anon359259f90402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.cpp, строка 106 · function

```
EActiveTimerReturnType FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu::__anon359259f90402(double, float)
```

Лямбда AST · строки 106–126

```
105 Захват лямбды — [WeakTextBox = TWeakPtr<SEditableTextBox>(TextBox)]
107 Объявляет — TSharedPtr<SEditableTextBox> Box = WeakTextBox.Pin();
108 Если (!Box.IsValid())
110   Возвращает EActiveTimerReturnType::Stop
113 Объявляет — FWidgetPath WidgetToFocusPath;
114 Если (FSlateApplication::Get().GeneratePathToWidgetUnchecked(Box.ToSharedRef(), WidgetToFocusPath) && WidgetToFocusPath.IsValid())
116   Вызывает FSlateApplication::Get().SetKeyboardFocus(WidgetToFocusPath, EFocusCause::SetDirectly)
117   Если (TSharedPtr<SWindow> Window = WidgetToFocusPath.GetWindow())
119     Вызывает Window->SetWidgetToFocusOnActivate(Box)
121   Возвращает EActiveTimerReturnType::Stop
125 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-274767"></a>

## FAnimBusTargetMenuProvider::GetHandledTargetStructType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.h, строка 12 · prototype

```
UScriptStruct * FAnimBusTargetMenuProvider::GetHandledTargetStructType() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274759)

<a id="sym-274768"></a>

## FAnimBusTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.h, строка 15 · prototype

```
void FAnimBusTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected,TSharedPtr<ISequencer> Sequencer,UMovieSceneAnimationMixerTrack * Track)
```

[Разбор связанной реализации](symbols-0275.md#sym-274760)

Комментарий исходника

```
Override the 5-param version to use sequencer/track for bus listing and cycle checks
```

<a id="sym-274769"></a>

## FAnimBusTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.h, строка 23 · prototype

```
void FAnimBusTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

[Разбор связанной реализации](symbols-0275.md#sym-274761)

Комментарий исходника

```
3-param fallback
```

<a id="sym-274770"></a>

## FAnimBusTargetMenuProvider::GetTargetMenuPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.h, строка 28 · function

```
int32 FAnimBusTargetMenuProvider::GetTargetMenuPriority() const
```

AST · строки 28–28

```
28 Возвращает 40
```

<a id="sym-274771"></a>

## FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimBusTargetMenuProvider.h, строка 31 · prototype

```
void FAnimBusTargetMenuProvider::PopulateBusTargetSubmenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected,TSharedPtr<ISequencer> Sequencer,UMovieSceneAnimationMixerTrack * Track)
```

[Разбор связанной реализации](symbols-0275.md#sym-274762)

<a id="sym-274772"></a>

## UAnimGraphNode_SequencerMixerTarget::GetNodeTitleColor

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimGraphNode_SequencerMixerTarget.cpp, строка 10 · function

```
FLinearColor UAnimGraphNode_SequencerMixerTarget::GetNodeTitleColor() const
```

Возвращает результат Super::GetNodeTitleColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Super::GetNodeTitleColor()
```

<a id="sym-274773"></a>

## UAnimGraphNode_SequencerMixerTarget::GetTooltipText

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimGraphNode_SequencerMixerTarget.cpp, строка 15 · function

```
FText UAnimGraphNode_SequencerMixerTarget::GetTooltipText() const
```

AST · строки 15–21

```
17 Объявляет — FFormatNamedArguments Args;
18 Вызывает Args.Add(TEXT("TargetName"), FText::FromName(Node.TargetName))
20 Возвращает FText::Format(LOCTEXT("TargetNodeToolTip", "Receives Animation Mixer results from animation sections in a Level Sequence. Target Name: '{TargetName}'"), Args)
```

<a id="sym-274774"></a>

## UAnimGraphNode_SequencerMixerTarget::GetNodeTitle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimGraphNode_SequencerMixerTarget.cpp, строка 23 · function

```
FText UAnimGraphNode_SequencerMixerTarget::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 23–29

```
25 Объявляет — FFormatNamedArguments Args;
26 Вызывает Args.Add(TEXT("TargetName"), FText::FromName(Node.TargetName))
28 Возвращает FText::Format(LOCTEXT("TargetNodeTitle", "Sequencer Target: '{TargetName}'"), Args)
```

<a id="sym-274775"></a>

## UAnimGraphNode_SequencerMixerTarget::GetNodeCategory

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimGraphNode_SequencerMixerTarget.cpp, строка 31 · function

```
FString UAnimGraphNode_SequencerMixerTarget::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Sequencer|Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает TEXT("Sequencer|Animation")
```

<a id="sym-274776"></a>

## UAnimGraphNode_SequencerMixerTarget::BakeDataDuringCompilation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimGraphNode_SequencerMixerTarget.cpp, строка 36 · function

```
void UAnimGraphNode_SequencerMixerTarget::BakeDataDuringCompilation(FCompilerResultsLog & MessageLog)
```

Передаёт управление Super::BakeDataDuringCompilation с аргументами MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Super::BakeDataDuringCompilation(MessageLog)
```

<a id="sym-274777"></a>

## UAnimGraphNode_SequencerMixerTarget::GetRequiredExtensions

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimGraphNode_SequencerMixerTarget.cpp, строка 41 · function

```
void UAnimGraphNode_SequencerMixerTarget::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 41–45

```
43 Вызывает Super::GetRequiredExtensions(OutExtensions)
44 Вызывает OutExtensions.Add(UAnimBlueprintExtension_SequencerMixerTarget::StaticClass())
```

<a id="sym-274778"></a>

## __anonaadfa1a00111::MatchesNameFilter

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerBakeHelper.cpp, строка 34 · function

```
bool __anonaadfa1a00111::MatchesNameFilter(const FName & InName,const TArray<FString> & FilterList)
```

AST · строки 34–45

```
36 Объявляет — const FString NameStr = InName.ToString();
37 Перебор — for (const FString& Filter : FilterList)
39   Если (NameStr.Contains(Filter))
41     Возвращает true
44 Возвращает false
```

<a id="sym-274779"></a>

## __anonaadfa1a00111::ShouldSkipName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerBakeHelper.cpp, строка 48 · function

```
bool __anonaadfa1a00111::ShouldSkipName(const FName & InName,const TArray<FString> & IncludeNames,const TArray<FString> & ExcludeNames)
```

AST · строки 48–59

```
50 Если (MatchesNameFilter(InName, ExcludeNames))
52   Возвращает true
54 Если (IncludeNames.Num() > 0 && !MatchesNameFilter(InName, IncludeNames))
56   Возвращает true
58 Возвращает false
```

<a id="sym-274780"></a>

## UE::Sequencer::AnimMixerBake::ExportMixerToAnimSequence

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerBakeHelper.cpp, строка 66 · function

```
bool UE::Sequencer::AnimMixerBake::ExportMixerToAnimSequence(const TSharedPtr<ISequencer> & InSequencer,UAnimSequence * AnimSequence,UAnimSeqExportOption * ExportOptions,USkeletalMeshComponent * SkelMeshComp,UMovieSceneAnimationMixerTrack * MixerTrack,const UE::MovieScene::AnimMixerBakeEvaluation::FBakeFilter & Filter)
```

AST · строки 66–332

```
72 Объявляет — using namespace UE::MovieScene::AnimMixerBakeEvaluation;
74 Объявляет — USkeleton* Skeleton = AnimSequence ? AnimSequence->GetSkeleton() : nullptr;
75 Если (!AnimSequence || !MixerTrack || !SkelMeshComp || !Skeleton || !ExportOptions || !InSequencer)
75   Возвращает false
77 Объявляет — UMovieSceneEntitySystemLinker* Linker = InSequencer->GetEvaluationTemplate().GetEntitySystemLinker();
78 Если (!Linker)
78   Возвращает false
79 Объявляет — UE::MovieScene::FRootInstanceHandle RootInstanceHandle = InSequencer->GetEvaluationTemplate().GetRootInstanceHandle();
82 Объявляет — UMovieSceneSequence* FocusedSequence = InSequencer->GetFocusedMovieSceneSequence();
83 Объявляет — UMovieScene* MovieScene = FocusedSequence ? FocusedSequence->GetMovieScene() : nullptr;
84 Если (!MovieScene)
84   Возвращает false
85 Объявляет — const FFrameRate SampleRate = ExportOptions->bUseCustomFrameRate ? ExportOptions->CustomFrameRate : MovieScene->GetDisplayRate();
86 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
87 Объявляет — const bool bTransact = ExportOptions->bTransactRecording;
89 Объявляет — TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
90 Объявляет — FFrameNumber StartTick = PlaybackRange.GetLowerBoundValue();
91 Объявляет — FFrameNumber EndTick = PlaybackRange.GetUpperBoundValue();
93 Если (ExportOptions->bUseCustomTimeRange)
95   Записывает в StartTick значение FFrameRate::TransformTime(FFrameTime(ExportOptions->CustomStartFrame), ExportOptions->CustomDisplayRate, TickResolution).FloorToFrame()
96   Записывает в EndTick значение FFrameRate::TransformTime(FFrameTime(ExportOptions->CustomEndFrame), ExportOptions->CustomDisplayRate, TickResolution).CeilToFrame()
97   Если (EndTick < StartTick)
97     Записывает в EndTick значение StartTick
100 Объявляет — const double RangeDurationSeconds = TickResolution.AsSeconds(FFrameTime(EndTick - StartTick));
101 Объявляет — const int32 NumSamples = FMath::Max(1, FMath::RoundToInt32(RangeDurationSeconds * SampleRate.AsDecimal()) + 1);
102 Объявляет — const FFrameTime FrameStep = FFrameRate::TransformTime(FFrameTime(1), SampleRate, TickResolution);
105 Объявляет — TArray<FBakeResult> BakeResults = EvaluateRange(Linker, RootInstanceHandle, MixerTrack, FFrameTime(StartTick), FrameStep, NumSamples, Filter);
107 Если (BakeResults.Num() == 0)
107   Возвращает false
110 Объявляет — int32 FirstValidIdx = INDEX_NONE;
111 Цикл — for (int32 i = 0; i < BakeResults.Num(); ++i)
113   Если (BakeResults[i].IsValid())
113     Записывает в FirstValidIdx значение i
113     Выходит из ближайшего цикла или switch — break;
115 Если (FirstValidIdx == INDEX_NONE)
115   Возвращает false
117 Объявляет — const FBakeResult& FirstResult = BakeResults[FirstValidIdx];
118 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
119 Объявляет — const int32 NumSkeletonBones = RefSkeleton.GetNum();
122 Объявляет — const TArrayView<const FBoneIndexType> LODToSkeletonMap = FirstResult.Pose.GetLODBoneIndexToSkeletonBoneIndexMap();
123 Объявляет — TArray<int32> SkeletonToLODMap;
124 Вызывает SkeletonToLODMap.Init(INDEX_NONE, NumSkeletonBones)
125 Цикл — for (int32 LODIdx = 0; LODIdx < LODToSkeletonMap.Num(); ++LODIdx)
127   Объявляет — const int32 SkelIdx = LODToSkeletonMap[LODIdx];
128   Если (SkelIdx >= 0 && SkelIdx < NumSkeletonBones)
130     Записывает в SkeletonToLODMap[SkelIdx] значение LODIdx
137 Объявляет — bool bHasRootMotion = false;
138 Если (!Filter.bSkipRootMotionConversion)
140   Перебор — for (const FBakeResult& Result : BakeResults)
142     Если (Result.IsValid() && !Result.AnimationSpaceRootMotion.Equals(FTransform::Identity))
144       Записывает в bHasRootMotion значение true
145       Выходит из ближайшего цикла или switch — break;
151 Объявляет — const ERichCurveInterpMode CurveInterpMode = ExportOptions->CurveInterpolation;
152 Объявляет — const ERichCurveTangentMode CurveTangentMode = (CurveInterpMode == ERichCurveInterpMode::RCIM_Constant || CurveInterpMode == ERichCurveInterpMode::RCIM_None) ? ERichCurveTangentMode::RCTM_None : ERichCurveTangentMode::RCTM_Auto;
157 Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
158 Вызывает Controller.OpenBracket(LOCTEXT("BakeMixerToAnimSeq", "Bake Mixer to Animation Sequence"), bTransact)
159 Вызывает Controller.InitializeModel()
161 Записывает в AnimSequence->Interpolation значение ExportOptions->Interpolation
162 Вызывает Controller.SetFrameRate(SampleRate, bTransact)
163 Вызывает Controller.SetNumberOfFrames(FFrameNumber(FMath::Max(0, NumSamples - 1)), bTransact)
166 Если (ExportOptions->bExportTransforms)
168   Цикл — for (int32 BoneIdx = 0; BoneIdx < NumSkeletonBones; ++BoneIdx)
170     Вызывает Controller.AddBoneCurve(RefSkeleton.GetBoneName(BoneIdx), bTransact)
173   Цикл — for (int32 BoneIdx = 0; BoneIdx < NumSkeletonBones; ++BoneIdx)
175     Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIdx);
176     Объявляет — const int32 LODIdx = SkeletonToLODMap[BoneIdx];
177     Объявляет — const bool bShouldSkip = ShouldSkipName(BoneName, ExportOptions->IncludeAnimationNames, ExportOptions->ExcludeAnimationNames);
179     Объявляет — TArray<FVector3f> PosKeys;
180     Объявляет — TArray<FQuat4f> RotKeys;
181     Объявляет — TArray<FVector3f> ScaleKeys;
183     Если (bShouldSkip)
185       Объявляет — FTransform RefTransform = (BoneIdx < RefSkeleton.GetRawRefBonePose().Num()) ? RefSkeleton.GetRawRefBonePose()[BoneIdx] : FTransform::Identity;
186       Вызывает PosKeys.Add(FVector3f(RefTransform.GetTranslation()))
187       Вызывает RotKeys.Add(FQuat4f(RefTransform.GetRotation()))
188       Вызывает ScaleKeys.Add(FVector3f(RefTransform.GetScale3D()))
190     Иначе
192       Вызывает PosKeys.Reserve(NumSamples)
193       Вызывает RotKeys.Reserve(NumSamples)
194       Вызывает ScaleKeys.Reserve(NumSamples)
196       Перебор — for (const FBakeResult& Result : BakeResults)
198         Объявляет — FTransform LocalTransform = FTransform::Identity;
199         Если (Result.IsValid() && LODIdx != INDEX_NONE && LODIdx < Result.Pose.LocalTransformsView.Num())
201           Записывает в LocalTransform значение Result.Pose.LocalTransformsView[LODIdx]
203         Иначе
203           Если (BoneIdx < RefSkeleton.GetRawRefBonePose().Num())
205             Записывает в LocalTransform значение RefSkeleton.GetRawRefBonePose()[BoneIdx]
210         Если (BoneIdx == 0 && !Filter.bSkipRootMotionConversion && Result.IsValid() && !Result.AnimationSpaceRootMotion.Equals(FTransform::Identity))
215           Записывает в LocalTransform значение LocalTransform * Result.AnimationSpaceRootMotion
218         Вызывает PosKeys.Add(FVector3f(LocalTransform.GetTranslation()))
219         Вызывает RotKeys.Add(FQuat4f(LocalTransform.GetRotation()))
220         Вызывает ScaleKeys.Add(FVector3f(LocalTransform.GetScale3D()))
224     Вызывает Controller.SetBoneTrackKeys(BoneName, PosKeys, RotKeys, ScaleKeys, bTransact)
230 Объявляет — const bool bRecordMorphTargets = ExportOptions->bExportMorphTargets;
231 Объявляет — const bool bRecordMaterialCurves = ExportOptions->bExportMaterialCurves;
232 Объявляет — const bool bRecordAttributeCurves = ExportOptions->bExportAttributeCurves;
233 Объявляет — const bool bSkipZeroValue = ExportOptions->bSkipCurvesWithZeroValue;
235 Объявляет — TMap<FName, UE::Anim::ECurveElementFlags> FilteredCurves;
236 Перебор — for (const FBakeResult& Result : BakeResults)
238   Если (!Result.IsValid())
238     Переходит к следующей итерации — continue;
239   Вызывает Result.Curves.ForEachElement([&](const UE::Anim::FCurveElement& Element) { if (FilteredCurves.Contains(Element.Name)) { return; } const bool bIsMorphTarget = EnumHasAnyFlags(Element.Flags, UE::Anim::ECurveElementFlags::MorphTarget); const bool bIsMaterial = EnumHasAnyFlags(Element.Flags, UE::Anim::ECurveElementFlags::Material); const bool bIsAttribute = !bIsMorphTarget && !bIsMaterial; if ((bIsMorphTarget && !bRecordMorphTargets) || (bIsMaterial && !bRecordMaterialCurves) || (bIsAttribute && !bRecordAttributeCurves)) { return; } if (ShouldSkipName(Element.Name, ExportOptions->IncludeAnimationNames, ExportOptions->ExcludeAnimationNames)) { return; } FilteredCurves.Add(Element.Name, Element.Flags); })
263 Перебор — for (const auto& Pair : FilteredCurves)
265   Объявляет — const FName CurveName = Pair.Key;
266   Объявляет — const FAnimationCurveIdentifier CurveId(CurveName, ERawCurveTrackTypes::RCT_Float);
267   Вызывает Controller.AddCurve(CurveId, AACF_DefaultCurve, bTransact)
269   Объявляет — TArray<FRichCurveKey> Keys;
270   Вызывает Keys.Reserve(BakeResults.Num())
271   Объявляет — bool bHasNonZeroValue = false;
273   Цикл — for (int32 FrameIdx = 0; FrameIdx < BakeResults.Num(); ++FrameIdx)
275     Объявляет — float Value = 0.0f;
276     Если (BakeResults[FrameIdx].IsValid())
278       Вызывает BakeResults[FrameIdx].Curves.ForEachElement([&CurveName, &Value](const UE::Anim::FCurveElement& Element) { if (Element.Name == CurveName) { Value = Element.Value; } })
284     Если (!FMath::IsNearlyZero(Value, UE_KINDA_SMALL_NUMBER))
286       Записывает в bHasNonZeroValue значение true
289     Объявляет — FRichCurveKey Key(SampleRate.AsSeconds(FFrameTime(FrameIdx)), Value);
290     Записывает в Key.InterpMode значение CurveInterpMode
291     Записывает в Key.TangentMode значение CurveTangentMode
292     Вызывает Keys.Add(Key)
295   Если (bSkipZeroValue && !bHasNonZeroValue)
297     Вызывает Controller.RemoveCurve(CurveId, bTransact)
299   Иначе
301     Вызывает Controller.SetCurveKeys(CurveId, Keys, bTransact)
307 Вызывает Controller.NotifyPopulated()
308 Вызывает Controller.CloseBracket(bTransact)
313 Если (bHasRootMotion)
315   Записывает в AnimSequence->bEnableRootMotion значение true
318 Если (ExportOptions->bSetRetargetSourceAsset && SkelMeshComp->GetSkeletalMeshAsset())
320   Записывает в AnimSequence->RetargetSource значение Skeleton->GetRetargetSourceForMesh(SkelMeshComp->GetSkeletalMeshAsset())
321   Если (AnimSequence->RetargetSource == NAME_None)
323     Вызывает AnimSequence->SetRetargetSourceAsset(SkelMeshComp->GetSkeletalMeshAsset())
324     Вызывает AnimSequence->UpdateRetargetSourceAssetData()
328 Вызывает AnimSequence->PostEditChange()
329 Вызывает AnimSequence->MarkPackageDirty()
331 Возвращает AnimSequence->GetDataModel()->HasBeenPopulated()
```

<a id="sym-274781"></a>

## UE::Sequencer::AnimMixerBake::ExportMixerToAnimSequence::__anonaadfa1a00202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerBakeHelper.cpp, строка 240 · function

```
UE::Sequencer::AnimMixerBake::ExportMixerToAnimSequence::__anonaadfa1a00202(const UE::Anim::FCurveElement& Element)
```

Лямбда AST · строки 240–260

```
239 Захват лямбды — [&]
241 Если (FilteredCurves.Contains(Element.Name))
241   Завершает вызов без значения
243 Объявляет — const bool bIsMorphTarget = EnumHasAnyFlags(Element.Flags, UE::Anim::ECurveElementFlags::MorphTarget);
244 Объявляет — const bool bIsMaterial = EnumHasAnyFlags(Element.Flags, UE::Anim::ECurveElementFlags::Material);
245 Объявляет — const bool bIsAttribute = !bIsMorphTarget && !bIsMaterial;
247 Если ((bIsMorphTarget && !bRecordMorphTargets) || (bIsMaterial && !bRecordMaterialCurves) || (bIsAttribute && !bRecordAttributeCurves))
251   Завершает вызов без значения
254 Если (ShouldSkipName(Element.Name, ExportOptions->IncludeAnimationNames, ExportOptions->ExcludeAnimationNames))
256   Завершает вызов без значения
259 Вызывает FilteredCurves.Add(Element.Name, Element.Flags)
```

<a id="sym-274782"></a>

## UE::Sequencer::AnimMixerBake::ExportMixerToAnimSequence::__anonaadfa1a00302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerBakeHelper.cpp, строка 279 · function

```
UE::Sequencer::AnimMixerBake::ExportMixerToAnimSequence::__anonaadfa1a00302(const UE::Anim::FCurveElement& Element)
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [&CurveName, &Value]
280 Если (Element.Name == CurveName)
280   Записывает в Value значение Element.Value
```

<a id="sym-274783"></a>

## UE::Sequencer::AnimMixerBake::BuildBakeMenuSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerBakeHelper.cpp, строка 334 · function

```
void UE::Sequencer::AnimMixerBake::BuildBakeMenuSection(FMenuBuilder & MenuBuilder,const TSharedPtr<ISequencer> & Sequencer,UMovieSceneAnimationMixerTrack * MixerTrack,USkeletalMeshComponent * SkelMeshComp,USkeleton * Skeleton,FGuid ObjectBinding,UObject * BoundObject,bool & bFilterAssetBySkeleton,const UE::MovieScene::AnimMixerBakeEvaluation::FBakeFilter & Filter,TFunction<UMovieSceneTrack * (UMovieScene *,TSubclassOf<UMovieSceneTrack>)> ChildTrackFactory,TFunction<void (UMovieSceneTrack *,UObject *,bool)> OnComplete,const FText & EntryLabelVerb,FCanExecuteAction CanExecuteOverride,const FText & DisabledTooltipOverride)
```

AST · строки 334–471

```
350 Если (!Sequencer || !MixerTrack || !SkelMeshComp || !Skeleton)
350   Завершает вызов без значения
352 Объявляет — TSharedPtr<ISequencer> SequencerShared = Sequencer;
355 Объявляет — const FText ResolvedVerb = EntryLabelVerb.IsEmpty() ? LOCTEXT("DefaultBakeVerb", "Bake") : EntryLabelVerb;
362 Объявляет — const bool bEnabled = !CanExecuteOverride.IsBound() || CanExecuteOverride.Execute();
365 Объявляет — const FText AnimSeqEnabledTooltip = FText::Format( LOCTEXT("BakeAnimSequenceTooltipFmt", "{0} to an Animation Sequence based upon the Sequencer Display Range and Display Frame Rate."), ResolvedVerb);
369 Объявляет — const FText AnimSeqTooltip = (!bEnabled && !DisabledTooltipOverride.IsEmpty()) ? DisabledTooltipOverride : AnimSeqEnabledTooltip;
374 Объявляет — const TWeakObjectPtr<UMovieSceneAnimationMixerTrack> WeakMixerTrack(MixerTrack);
375 Объявляет — const TWeakObjectPtr<USkeletalMeshComponent> WeakSkelMeshComp(SkelMeshComp);
376 Объявляет — const TWeakObjectPtr<USkeleton> WeakSkeleton(Skeleton);
377 Объявляет — FUIAction AnimSeqAction( FExecuteAction::CreateLambda( [SequencerShared, WeakMixerTrack, WeakSkelMeshComp, WeakSkeleton, Filter]() { USkeletalMeshComponent* SkelMeshComp = WeakSkelMeshComp.Get(); USkeleton* Skeleton = WeakSkeleton.Get(); UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get(); if (!SkelMeshComp || !MixerTrack) { return; } TArray<TSoftObjectPtr<UObject>> Skels; Skels.Add(SkelMeshComp->GetSkeletalMeshAsset() ? TSoftObjectPtr<UObject>(SkelMeshComp->GetSkeletalMeshAsset()) : TSoftObjectPtr<UObject>(Skeleton)); AnimationEditorUtils::ExecuteNewAnimAsset<UAnimSequenceFactory, UAnimSequence>( Skels, FString("_Sequence"), FAnimAssetCreated::CreateLambda( [SequencerShared, WeakMixerTrack, WeakSkelMeshComp, Filter](const TArray<UObject*> NewAssets) -> bool { if (NewAssets.Num() == 0) { return false; } UAnimSequence* AnimSequence = Cast<UAnimSequence>(NewAssets[0]); if (!AnimSequence || !AnimSequence->GetSkeleton()) { return false; } UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get(); USkeletalMeshComponent* SkelMeshComp = WeakSkelMeshComp.Get(); if (!MixerTrack || !SkelMeshComp) { return false; } UAnimSeqExportOption* ExportOptions = NewObject<UAnimSeqExportOption>(GetTransientPackage(), NAME_None); ExportOptions->CustomDisplayRate = SequencerShared->GetFocusedDisplayRate(); bool bResult = ExportMixerToAnimSequence(SequencerShared, AnimSequence, ExportOptions, SkelMeshComp, MixerTrack, Filter); if (bResult) { FNotificationInfo Info(FText::Format( LOCTEXT("BakeSuccess", "Successfully baked mixer to {0}"), FText::FromString(AnimSequence->GetName()))); Info.ExpireDuration = 8.0f; Info.bUseLargeFont = false; Info.Hyperlink = FSimpleDelegate::CreateLambda([AnimSequence]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimSequence); }); Info.HyperlinkText = FText::Format( LOCTEXT("OpenNewAnimSeqHyperlink", "Open {0}"), FText::FromString(AnimSequence->GetName())); FSlateNotificationManager::Get().AddNotification(Info); SequencerShared->RequestEvaluate(); } ExportOptions->MarkAsGarbage(); return bResult; }), false, true); }), CanExecuteOverride.IsBound() ? CanExecuteOverride : FCanExecuteAction());
434 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("BakeToAnimSequenceFmt", "{0} to Anim Sequence"), ResolvedVerb), AnimSeqTooltip, FSlateIcon(), AnimSeqAction)
442 Если (bEnabled)
444   Объявляет — TArray<IMovieSceneAnimMixerBakeProvider*> BakeProviders = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneAnimMixerBakeProvider>( IMovieSceneAnimMixerBakeProvider::GetModularFeatureName());
448   Если (BakeProviders.Num() > 0)
450     Объявляет — FAnimMixerBakeMenuParams BakeParams;
451     Записывает в BakeParams.Sequencer значение SequencerShared
452     Записывает в BakeParams.SkelMeshComp значение SkelMeshComp
453     Записывает в BakeParams.Skeleton значение Skeleton
454     Записывает в BakeParams.ObjectBinding значение ObjectBinding
455     Записывает в BakeParams.BoundObject значение BoundObject
456     Записывает в BakeParams.bFilterAssetBySkeleton значение &bFilterAssetBySkeleton
457     Записывает в BakeParams.EntryLabelVerb значение ResolvedVerb
458     Вызывает BakeParams.PopulateAnimSequence.BindLambda( [SequencerShared, WeakMixerTrack, Filter](UAnimSequence* AnimSeq, UAnimSeqExportOption* Opts, USkeletalMeshComponent* Mesh) -> bool { UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get(); if (!MixerTrack) { return false; } return ExportMixerToAnimSequence(SequencerShared, AnimSeq, Opts, Mesh, MixerTrack, Filter); })
465     Записывает в BakeParams.ChildTrackFactory значение ChildTrackFactory
466     Записывает в BakeParams.OnComplete значение OnComplete
468     Вызывает BakeProviders[0]->BuildBakeToControlRigMenuSection(MenuBuilder, BakeParams)
```

<a id="sym-274784"></a>

## UE::Sequencer::AnimMixerBake::BuildBakeMenuSection::__anonaadfa1a00402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerBakeHelper.cpp, строка 380 · function

```
UE::Sequencer::AnimMixerBake::BuildBakeMenuSection::__anonaadfa1a00402()
```

Лямбда AST · строки 380–431

```
379 Захват лямбды — [SequencerShared, WeakMixerTrack, WeakSkelMeshComp, WeakSkeleton, Filter]
381 Объявляет — USkeletalMeshComponent* SkelMeshComp = WeakSkelMeshComp.Get();
382 Объявляет — USkeleton* Skeleton = WeakSkeleton.Get();
383 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get();
384 Если (!SkelMeshComp || !MixerTrack)
384   Завершает вызов без значения
386 Объявляет — TArray<TSoftObjectPtr<UObject>> Skels;
387 Вызывает Skels.Add(SkelMeshComp->GetSkeletalMeshAsset() ? TSoftObjectPtr<UObject>(SkelMeshComp->GetSkeletalMeshAsset()) : TSoftObjectPtr<UObject>(Skeleton))
391 Вызывает AnimationEditorUtils::ExecuteNewAnimAsset<UAnimSequenceFactory, UAnimSequence>( Skels, FString("_Sequence"), FAnimAssetCreated::CreateLambda( [SequencerShared, WeakMixerTrack, WeakSkelMeshComp, Filter](const TArray<UObject*> NewAssets) -> bool { if (NewAssets.Num() == 0) { return false; } UAnimSequence* AnimSequence = Cast<UAnimSequence>(NewAssets[0]); if (!AnimSequence || !AnimSequence->GetSkeleton()) { return false; } UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get(); USkeletalMeshComponent* SkelMeshComp = WeakSkelMeshComp.Get(); if (!MixerTrack || !SkelMeshComp) { return false; } UAnimSeqExportOption* ExportOptions = NewObject<UAnimSeqExportOption>(GetTransientPackage(), NAME_None); ExportOptions->CustomDisplayRate = SequencerShared->GetFocusedDisplayRate(); bool bResult = ExportMixerToAnimSequence(SequencerShared, AnimSequence, ExportOptions, SkelMeshComp, MixerTrack, Filter); if (bResult) { FNotificationInfo Info(FText::Format( LOCTEXT("BakeSuccess", "Successfully baked mixer to {0}"), FText::FromString(AnimSequence->GetName()))); Info.ExpireDuration = 8.0f; Info.bUseLargeFont = false; Info.Hyperlink = FSimpleDelegate::CreateLambda([AnimSequence]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimSequence); }); Info.HyperlinkText = FText::Format( LOCTEXT("OpenNewAnimSeqHyperlink", "Open {0}"), FText::FromString(AnimSequence->GetName())); FSlateNotificationManager::Get().AddNotification(Info); SequencerShared->RequestEvaluate(); } ExportOptions->MarkAsGarbage(); return bResult; }), false, true)
```

<a id="sym-274785"></a>

## UE::Sequencer::AnimMixerBake::BuildBakeMenuSection::__anonaadfa1a00402::__anonaadfa1a00502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerBakeHelper.cpp, строка 395 · function

```
bool UE::Sequencer::AnimMixerBake::BuildBakeMenuSection::__anonaadfa1a00402::__anonaadfa1a00502(const TArray<UObject*> NewAssets)
```

Лямбда AST · строки 395–429

```
394 Захват лямбды — [SequencerShared, WeakMixerTrack, WeakSkelMeshComp, Filter]
396 Если (NewAssets.Num() == 0)
396   Возвращает false
397 Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(NewAssets[0]);
398 Если (!AnimSequence || !AnimSequence->GetSkeleton())
398   Возвращает false
400 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get();
401 Объявляет — USkeletalMeshComponent* SkelMeshComp = WeakSkelMeshComp.Get();
402 Если (!MixerTrack || !SkelMeshComp)
402   Возвращает false
404 Объявляет — UAnimSeqExportOption* ExportOptions = NewObject<UAnimSeqExportOption>(GetTransientPackage(), NAME_None);
405 Записывает в ExportOptions->CustomDisplayRate значение SequencerShared->GetFocusedDisplayRate()
407 Объявляет — bool bResult = ExportMixerToAnimSequence(SequencerShared, AnimSequence, ExportOptions, SkelMeshComp, MixerTrack, Filter);
409 Если (bResult)
411   Объявляет — FNotificationInfo Info(FText::Format( LOCTEXT("BakeSuccess", "Successfully baked mixer to {0}"), FText::FromString(AnimSequence->GetName())));
414   Записывает в Info.ExpireDuration значение 8.0f
415   Записывает в Info.bUseLargeFont значение false
416   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([AnimSequence]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimSequence); })
420   Записывает в Info.HyperlinkText значение FText::Format( LOCTEXT("OpenNewAnimSeqHyperlink", "Open {0}"), FText::FromString(AnimSequence->GetName()))
423   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
424   Вызывает SequencerShared->RequestEvaluate()
427 Вызывает ExportOptions->MarkAsGarbage()
428 Возвращает bResult
```

<a id="sym-274786"></a>

## UE::Sequencer::AnimMixerBake::BuildBakeMenuSection::__anonaadfa1a00402::__anonaadfa1a00502::__anonaadfa1a00602

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerBakeHelper.cpp, строка 417 · function

```
UE::Sequencer::AnimMixerBake::BuildBakeMenuSection::__anonaadfa1a00402::__anonaadfa1a00502::__anonaadfa1a00602()
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [AnimSequence]
418 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimSequence)
```

<a id="sym-274787"></a>

## UE::Sequencer::AnimMixerBake::BuildBakeMenuSection::__anonaadfa1a00702

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerBakeHelper.cpp, строка 460 · function

```
bool UE::Sequencer::AnimMixerBake::BuildBakeMenuSection::__anonaadfa1a00702(UAnimSequence* AnimSeq, UAnimSeqExportOption* Opts, USkeletalMeshComponent* Mesh)
```

Лямбда AST · строки 460–464

```
459 Захват лямбды — [SequencerShared, WeakMixerTrack, Filter]
461 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = WeakMixerTrack.Get();
462 Если (!MixerTrack)
462   Возвращает false
463 Возвращает ExportMixerToAnimSequence(SequencerShared, AnimSeq, Opts, Mesh, MixerTrack, Filter)
```

<a id="sym-274788"></a>

## FMaskDecorationMenuProvider::GetHandledDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.cpp, строка 29 · function

```
UClass * FMaskDecorationMenuProvider::GetHandledDecorationClass() const
```

Возвращает результат UMovieSceneAnimationMaskDecoration::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает UMovieSceneAnimationMaskDecoration::StaticClass()
```

<a id="sym-274789"></a>

## FMaskDecorationMenuProvider::PopulateAddDecorationMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.cpp, строка 34 · function

```
void FMaskDecorationMenuProvider::PopulateAddDecorationMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 34–44

```
37 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("MaskDecoration", "Mask"), LOCTEXT("MaskDecorationTooltip", "Add a mask from the selected asset."), FNewMenuDelegate::CreateRaw(this, &FMaskDecorationMenuProvider::PopulateMaskSubmenu, BoundObject, DecorationContainer, InSequencer), /*bInOpenSubMenuOnClick=*/ false, FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.Masking") )
```

<a id="sym-274790"></a>

## FMaskDecorationMenuProvider::FindSkeletonForObject

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.cpp, строка 46 · function

```
const USkeleton * FMaskDecorationMenuProvider::FindSkeletonForObject(const TObjectPtr<UObject> & Object)
```

AST · строки 46–72

```
48 Объявляет — const USkeletalMeshComponent* SkeletalMesh = nullptr;
51 Если (const AActor* Actor = Cast<AActor>(Object))
53   Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
54   Вызывает Actor->GetComponents(SkeletalMeshComponents)
60   Если (SkeletalMeshComponents.Num() == 1)
62     Записывает в SkeletalMesh значение SkeletalMeshComponents[0]
66 Иначе
68   Записывает в SkeletalMesh значение Cast<USkeletalMeshComponent>(Object)
71 Возвращает SkeletalMesh && SkeletalMesh->GetSkeletalMeshAsset() ? SkeletalMesh->GetSkeletalMeshAsset()->GetSkeleton() : nullptr
```

<a id="sym-274791"></a>

## FMaskDecorationMenuProvider::OnCreateNewBlendMask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.cpp, строка 74 · function

```
void FMaskDecorationMenuProvider::OnCreateNewBlendMask(UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> WeakSequencer)
```

AST · строки 74–112

```
76 Объявляет — UFactory* BlendMaskFactory = nullptr;
77 Цикл — for (TObjectIterator<UClass> It; It; ++It)
79   Объявляет — UClass* CurrentClass = *It;
80   Если (CurrentClass->IsChildOf(UFactory::StaticClass()) && !CurrentClass->HasAnyClassFlags(CLASS_Abstract))
82     Объявляет — UFactory* Factory = Cast<UFactory>(CurrentClass->GetDefaultObject());
83     Если (Factory->CanCreateNew() && Factory->SupportedClass == UUAFBlendMask::StaticClass())
85       Записывает в BlendMaskFactory значение Factory
86       Выходит из ближайшего цикла или switch — break;
91 Если (!BlendMaskFactory)
93   Завершает вызов без значения
96 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
97 Объявляет — UObject* NewAsset = AssetTools.CreateAssetWithDialog(UUAFBlendMask::StaticClass(), BlendMaskFactory);
98 Если (!NewAsset)
100   Завершает вызов без значения
104 Объявляет — constexpr bool bOnlyDirty = false;
105 Вызывает UEditorLoadingAndSavingUtils::SavePackages({ NewAsset->GetPackage() }, bOnlyDirty)
108 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewAsset)
110 Объявляет — FAssetData AssetData(NewAsset);
111 Вызывает OnMaskAssetSelected(AssetData, DecorationContainer, WeakSequencer)
```

<a id="sym-274792"></a>

## FMaskDecorationMenuProvider::PopulateMaskSubmenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.cpp, строка 114 · function

```
void FMaskDecorationMenuProvider::PopulateMaskSubmenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 114–159

```
121 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateNewBlendMask", "Create New Blend Mask"), LOCTEXT("CreateNewBlendMaskTooltip", "Create a new blend mask asset."), FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.Masking"), FUIAction(FExecuteAction::CreateRaw(this, &FMaskDecorationMenuProvider::OnCreateNewBlendMask, DecorationContainer, InSequencer)) )
128 Вызывает MenuBuilder.AddSeparator()
130 Объявляет — const USkeleton* Skeleton = FindSkeletonForObject(BoundObject);
132 Объявляет — FAssetPickerConfig AssetPickerConfig;
134 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FMaskDecorationMenuProvider::OnMaskAssetSelected, DecorationContainer, InSequencer)
135 Записывает в AssetPickerConfig.bAllowNullSelection значение false
136 Записывает в AssetPickerConfig.bAddFilterUI значение true
137 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
138 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
139 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
140 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UUAFBlendMask::StaticClass()->GetClassPathName())
141 Вызывает AssetPickerConfig.OnShouldFilterAsset.BindRaw(this, &FMaskDecorationMenuProvider::FilterBlendMasks, Skeleton)
142 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
143 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData())
146 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
148 Объявляет — const float WidthOverride = InSequencer.IsValid() ? InSequencer.Pin()->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
149 Объявляет — const float HeightOverride = InSequencer.IsValid() ? InSequencer.Pin()->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
151 Объявляет — const TSharedPtr<SBox> MenuEntry = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
158 Вызывает MenuBuilder.AddWidget(MenuEntry.ToSharedRef(), FText::GetEmpty(), true)
```

<a id="sym-274793"></a>

## FMaskDecorationMenuProvider::OnMaskAssetSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.cpp, строка 161 · function

```
void FMaskDecorationMenuProvider::OnMaskAssetSelected(const FAssetData & AssetData,UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> WeakSequencer)
```

AST · строки 161–208

```
163 Если (!DecorationContainer)
165   Завершает вызов без значения
168 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
169 Если (!Sequencer)
171   Завершает вызов без значения
174 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("AddDecorationSection", "Add {0}"), UMovieSceneAnimationMaskDecoration::StaticClass()->GetDisplayNameText()));
176 Объявляет — UMovieSceneAnimationMaskDecoration* MaskDecoration = DecorationContainer->GetOrCreateDecoration<UMovieSceneAnimationMaskDecoration>();
179 Объявляет — const FQualifiedFrameTime CurrentTime = Sequencer->GetLocalTime();
180 Объявляет — const FFrameNumber PlaybackEnd = UE::MovieScene::DiscreteExclusiveUpper(Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange());
183 Объявляет — FFrameNumber NewSectionRangeEnd = PlaybackEnd;
184 Если (PlaybackEnd <= CurrentTime.Time.FrameNumber)
186   Объявляет — const FAnimatedRange ViewRange = Sequencer->GetViewRange();
187   Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
188   Записывает в NewSectionRangeEnd значение (ViewRange.GetUpperBoundValue() * TickResolution).FloorToFrame()
192 Вызывает DecorationContainer->Modify()
193 Объявляет — UMovieSceneSection* NewSection = MaskDecoration->CreateNewSection();
196 Вызывает NewSection->SetRange(TRange<FFrameNumber>(CurrentTime.Time.FrameNumber, NewSectionRangeEnd))
199 Вызывает MaskDecoration->AddSection(NewSection)
202 Объявляет — UObject* SelectedMask = AssetData.GetAsset();
203 Если (UMovieSceneAnimMixerMaskSection* MaskSection = Cast<UMovieSceneAnimMixerMaskSection>(NewSection))
205   Вызывает MaskSection->SetBlendMask(SelectedMask)
207 Вызывает DecorationContainer->MarkAsChanged()
```

<a id="sym-274794"></a>

## FMaskDecorationMenuProvider::FilterBlendMasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.cpp, строка 210 · function

```
bool FMaskDecorationMenuProvider::FilterBlendMasks(const FAssetData & AssetData,const USkeleton * Skeleton)
```

AST · строки 210–232

```
217 Если (!Skeleton)
219   Возвращает false
223 Объявляет — const FString AssetSkeleton = AssetData.GetTagValueRef<FString>(TEXT("Skeleton"));
226 Объявляет — TStringBuilder<128> SkeletonStringBuilder;
227 Вызывает FAssetData(Skeleton, FAssetData::ECreationFlags::SkipAssetRegistryTagsGathering).GetExportTextName(SkeletonStringBuilder)
228 Объявляет — const TCHAR* SkeletonString = SkeletonStringBuilder.ToString();
231 Возвращает AssetSkeleton != SkeletonString
```

<a id="sym-274795"></a>

## FMaskDecorationMenuProvider::GetHandledDecorationClass

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.h, строка 17 · prototype

```
UClass * FMaskDecorationMenuProvider::GetHandledDecorationClass() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274788)

Комментарий исходника

```
IMovieSceneDecorationMenuProvider *
```

<a id="sym-274796"></a>

## FMaskDecorationMenuProvider::PopulateAddDecorationMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.h, строка 18 · prototype

```
void FMaskDecorationMenuProvider::PopulateAddDecorationMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274789)

<a id="sym-274797"></a>

## FMaskDecorationMenuProvider::GetDecorationMenuPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.h, строка 20 · function

```
int32 FMaskDecorationMenuProvider::GetDecorationMenuPriority() const
```

AST · строки 20–20

```
20 Возвращает 0
```

<a id="sym-274798"></a>

## FMaskDecorationMenuProvider::FindSkeletonForObject

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.h, строка 24 · prototype

```
const USkeleton * FMaskDecorationMenuProvider::FindSkeletonForObject(const TObjectPtr<UObject> & Object)
```

[Разбор связанной реализации](symbols-0275.md#sym-274790)

<a id="sym-274799"></a>

## FMaskDecorationMenuProvider::PopulateMaskSubmenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.h, строка 26 · prototype

```
void FMaskDecorationMenuProvider::PopulateMaskSubmenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274792)

<a id="sym-274800"></a>

## FMaskDecorationMenuProvider::OnCreateNewBlendMask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.h, строка 28 · prototype

```
void FMaskDecorationMenuProvider::OnCreateNewBlendMask(UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> WeakSequencer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274791)

<a id="sym-274801"></a>

## FMaskDecorationMenuProvider::OnMaskAssetSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.h, строка 30 · prototype

```
void FMaskDecorationMenuProvider::OnMaskAssetSelected(const FAssetData & AssetData,UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274793)

<a id="sym-274802"></a>

## FMaskDecorationMenuProvider::FilterBlendMasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerDecorationMenuProviders.h, строка 32 · prototype

```
bool FMaskDecorationMenuProvider::FilterBlendMasks(const FAssetData & AssetData,const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0275.md#sym-274794)

<a id="sym-274803"></a>

## AnimMixerEditorBusUtils::GatherFromMovieScene

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerEditorBusUtils.cpp, строка 19 · function

```
void AnimMixerEditorBusUtils::GatherFromMovieScene(UMovieScene * MovieScene,FMovieSceneSequenceID SequenceID,UObject * TargetObject,ISequencer & Sequencer,TArray<UMovieSceneAnimationMixerTrack * > & OutTracks)
```

AST · строки 19–58

```
26 Если (!MovieScene)
28   Завершает вызов без значения
31 Объявляет — const UMovieScene* ConstMovieScene = MovieScene;
32 Перебор — for (const FMovieSceneBinding& Binding : ConstMovieScene->GetBindings())
34   Объявляет — bool bMatchesTarget = false;
35   Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Sequencer.FindBoundObjects(Binding.GetObjectGuid(), SequenceID);
36   Перебор — for (TWeakObjectPtr<> WeakObj : BoundObjects)
38     Если (WeakObj.Get() == TargetObject)
40       Записывает в bMatchesTarget значение true
41       Выходит из ближайшего цикла или switch — break;
45   Если (!bMatchesTarget)
47     Переходит к следующей итерации — continue;
50   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
52     Если (UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track))
54       Вызывает OutTracks.AddUnique(MixerTrack)
```

<a id="sym-274804"></a>

## AnimMixerEditorBusUtils::FindSequenceIDForMovieScene

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerEditorBusUtils.cpp, строка 62 · function

```
FMovieSceneSequenceID AnimMixerEditorBusUtils::FindSequenceIDForMovieScene(UMovieScene * TargetMovieScene,ISequencer & Sequencer)
```

AST · строки 62–95

```
66 Объявляет — UMovieSceneSequence* RootSequence = Sequencer.GetRootMovieSceneSequence();
67 Если (RootSequence && RootSequence->GetMovieScene() == TargetMovieScene)
69   Возвращает MovieSceneSequenceID::Root
72 Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootInstance = Sequencer.GetEvaluationTemplate();
73 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = RootInstance.GetCompiledDataManager();
74 Если (!CompiledDataManager)
76   Возвращает MovieSceneSequenceID::Invalid
79 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(RootInstance.GetCompiledDataID());
80 Если (!Hierarchy)
82   Возвращает MovieSceneSequenceID::Invalid
85 Перебор — for (const auto& Pair : Hierarchy->AllSubSequenceData())
87   Объявляет — UMovieSceneSequence* SubSequence = Pair.Value.GetSequence();
88   Если (SubSequence && SubSequence->GetMovieScene() == TargetMovieScene)
90     Возвращает Pair.Key
94 Возвращает MovieSceneSequenceID::Invalid
```

<a id="sym-274805"></a>

## AnimMixerEditorBusUtils::GatherMixerTracksForSameObject

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerEditorBusUtils.cpp, строка 97 · function

```
TArray<UMovieSceneAnimationMixerTrack * > AnimMixerEditorBusUtils::GatherMixerTracksForSameObject(UMovieSceneAnimationMixerTrack * Track,ISequencer & Sequencer)
```

AST · строки 97–163

```
100 Если (!Track)
102   Возвращает {}
105 Объявляет — UMovieScene* TrackMovieScene = Track->GetTypedOuter<UMovieScene>();
106 Если (!TrackMovieScene)
108   Возвращает {}
112 Объявляет — FGuid BindingGuid;
113 Объявляет — const UMovieScene* ConstMovieScene = TrackMovieScene;
114 Перебор — for (const FMovieSceneBinding& Binding : ConstMovieScene->GetBindings())
116   Объявляет — bool bFound = false;
117   Перебор — for (UMovieSceneTrack* BoundTrack : Binding.GetTracks())
119     Если (BoundTrack == Track)
121       Записывает в BindingGuid значение Binding.GetObjectGuid()
122       Записывает в bFound значение true
123       Выходит из ближайшего цикла или switch — break;
126   Если (bFound)
128     Выходит из ближайшего цикла или switch — break;
132 Если (!BindingGuid.IsValid())
134   Возвращает {}
139 Объявляет — FMovieSceneSequenceID TrackSequenceID = FindSequenceIDForMovieScene(TrackMovieScene, Sequencer);
140 Если (TrackSequenceID == MovieSceneSequenceID::Invalid)
142   Возвращает {}
146 Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Sequencer.FindBoundObjects(BindingGuid, TrackSequenceID);
147 Объявляет — UObject* BoundObject = nullptr;
148 Перебор — for (TWeakObjectPtr<> WeakObj : BoundObjects)
150   Записывает в BoundObject значение WeakObj.Get()
151   Если (BoundObject)
153     Выходит из ближайшего цикла или switch — break;
157 Если (!BoundObject)
159   Возвращает {}
162 Возвращает GatherMixerTracksForBoundObject(BoundObject, Sequencer)
```

<a id="sym-274806"></a>

## AnimMixerEditorBusUtils::GatherMixerTracksForBoundObject

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerEditorBusUtils.cpp, строка 165 · function

```
TArray<UMovieSceneAnimationMixerTrack * > AnimMixerEditorBusUtils::GatherMixerTracksForBoundObject(UObject * BoundObject,ISequencer & Sequencer)
```

AST · строки 165–202

```
168 Если (!BoundObject)
170   Возвращает {}
175 Объявляет — TArray<UMovieSceneAnimationMixerTrack*> Result;
177 Объявляет — UMovieSceneSequence* RootSequence = Sequencer.GetRootMovieSceneSequence();
178 Если (RootSequence)
180   Вызывает GatherFromMovieScene(RootSequence->GetMovieScene(), MovieSceneSequenceID::Root, BoundObject, Sequencer, Result)
183 Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootInstance = Sequencer.GetEvaluationTemplate();
184 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = RootInstance.GetCompiledDataManager();
185 Если (CompiledDataManager)
187   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(RootInstance.GetCompiledDataID());
188   Если (Hierarchy)
190     Перебор — for (const auto& Pair : Hierarchy->AllSubSequenceData())
192       Объявляет — UMovieSceneSequence* SubSequence = Pair.Value.GetSequence();
193       Если (SubSequence)
195         Вызывает GatherFromMovieScene(SubSequence->GetMovieScene(), Pair.Key, BoundObject, Sequencer, Result)
201 Возвращает Result
```

<a id="sym-274807"></a>

## AnimMixerEditorBusUtils::GatherBusNamesFromTracks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerEditorBusUtils.cpp, строка 204 · function

```
TArray<FName> AnimMixerEditorBusUtils::GatherBusNamesFromTracks(TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

AST · строки 204–238

```
206 Объявляет — TSet<FName> BusNames;
208 Перебор — for (UMovieSceneAnimationMixerTrack* Track : MixerTracks)
210   Если (!Track)
212     Переходит к следующей итерации — continue;
215   Если (const FMovieSceneAnimBusTarget* BusTarget = Track->MixedAnimationTarget.GetPtr<FMovieSceneAnimBusTarget>())
217     Если (!BusTarget->BusName.IsNone())
219       Вызывает BusNames.Add(BusTarget->BusName)
223   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
225     Если (UMovieSceneAnimBusSection* BusSection = Cast<UMovieSceneAnimBusSection>(Section))
227       Если (!BusSection->BusName.IsNone())
229         Вызывает BusNames.Add(BusSection->BusName)
235 Объявляет — TArray<FName> Result = BusNames.Array();
236 Вызывает Result.Sort(FNameLexicalLess())
237 Возвращает Result
```

<a id="sym-274808"></a>

## AnimMixerEditorBusUtils::GatherMixerTracksForSameObject

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerEditorBusUtils.h, строка 17 · prototype

```
TArray<UMovieSceneAnimationMixerTrack * > AnimMixerEditorBusUtils::GatherMixerTracksForSameObject(UMovieSceneAnimationMixerTrack * Track,ISequencer & Sequencer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274805)

Комментарий исходника

```
Gather all mixer tracks across the sequence hierarchy that are bound to
the same object as the given track. Resolves the track's binding through
the compiled hierarchy (not just the focused sequence) so this works
correctly for tracks in any sub-sequence.
```

<a id="sym-274809"></a>

## AnimMixerEditorBusUtils::GatherMixerTracksForBoundObject

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerEditorBusUtils.h, строка 22 · prototype

```
TArray<UMovieSceneAnimationMixerTrack * > AnimMixerEditorBusUtils::GatherMixerTracksForBoundObject(UObject * BoundObject,ISequencer & Sequencer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274806)

Комментарий исходника

```
Gather all mixer tracks bound to the given object across the sequence
hierarchy. Use when no track exists yet to resolve a binding from.
```

<a id="sym-274810"></a>

## AnimMixerEditorBusUtils::GatherBusNamesFromTracks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerEditorBusUtils.h, строка 29 · prototype

```
TArray<FName> AnimMixerEditorBusUtils::GatherBusNamesFromTracks(TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

[Разбор связанной реализации](symbols-0275.md#sym-274807)

Комментарий исходника

```
Gather the bus names (targets and sections) referenced by the given mixer
tracks, sorted. Buses are scoped per bound object, so pass the tracks for a
single character (see GatherMixerTracksForSameObject) to get the buses
relevant to that character rather than every bus in the sequence.
```

<a id="sym-274811"></a>

## FAutomaticTargetMenuProvider::GetHandledTargetStructType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 31 · function

```
UScriptStruct * FAutomaticTargetMenuProvider::GetHandledTargetStructType() const
```

Возвращает результат FMovieSceneMixedAnimationTarget::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FMovieSceneMixedAnimationTarget::StaticStruct()
```

<a id="sym-274812"></a>

## FAutomaticTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 36 · function

```
void FAutomaticTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

AST · строки 36–52

```
41 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutomaticTarget", "Automatic"), LOCTEXT("AutomaticTargetTooltip", "Automatically determine the animation target based on the object's configuration."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OnTargetSelected]() { OnTargetSelected(TInstancedStruct<FMovieSceneMixedAnimationTarget>::Make()); }) ) )
```

<a id="sym-274813"></a>

## FAutomaticTargetMenuProvider::PopulateTargetMenu::__anonff17e2870102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 47 · function

```
FAutomaticTargetMenuProvider::PopulateTargetMenu::__anonff17e2870102()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [OnTargetSelected]
48 Вызывает OnTargetSelected(TInstancedStruct<FMovieSceneMixedAnimationTarget>::Make())
```

<a id="sym-274814"></a>

## FAnimInstanceTargetMenuProvider::GetHandledTargetStructType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 58 · function

```
UScriptStruct * FAnimInstanceTargetMenuProvider::GetHandledTargetStructType() const
```

Возвращает результат FMovieSceneAnimInstanceTarget::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FMovieSceneAnimInstanceTarget::StaticStruct()
```

<a id="sym-274815"></a>

## FAnimInstanceTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 63 · function

```
void FAnimInstanceTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

AST · строки 63–79

```
68 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomAnimInstanceTarget", "Custom Anim Instance"), LOCTEXT("CustomAnimInstanceTargetTooltip", "Use a custom anim instance on the skeletal mesh component."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OnTargetSelected]() { OnTargetSelected(TInstancedStruct<FMovieSceneAnimInstanceTarget>::Make()); }) ) )
```

<a id="sym-274816"></a>

## FAnimInstanceTargetMenuProvider::PopulateTargetMenu::__anonff17e2870202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 74 · function

```
FAnimInstanceTargetMenuProvider::PopulateTargetMenu::__anonff17e2870202()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [OnTargetSelected]
75 Вызывает OnTargetSelected(TInstancedStruct<FMovieSceneAnimInstanceTarget>::Make())
```

<a id="sym-274817"></a>

## FAnimBlueprintTargetMenuProvider::GetHandledTargetStructType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 85 · function

```
UScriptStruct * FAnimBlueprintTargetMenuProvider::GetHandledTargetStructType() const
```

Возвращает результат FMovieSceneAnimBlueprintTarget::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FMovieSceneAnimBlueprintTarget::StaticStruct()
```

<a id="sym-274818"></a>

## FAnimBlueprintTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 90 · function

```
void FAnimBlueprintTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

AST · строки 90–100

```
95 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AnimBlueprintTarget", "Anim Blueprint Target"), LOCTEXT("AnimBlueprintTargetTooltip", "Target a specific Sequencer Mixer Target node in an Animation Blueprint."), FNewMenuDelegate::CreateRaw(this, &FAnimBlueprintTargetMenuProvider::PopulateAnimBlueprintTargetSubmenu, BoundObject, OnTargetSelected) )
```

<a id="sym-274819"></a>

## FAnimBlueprintTargetMenuProvider::PopulateAnimBlueprintTargetSubmenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 102 · function

```
void FAnimBlueprintTargetMenuProvider::PopulateAnimBlueprintTargetSubmenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

AST · строки 102–165

```
108 Объявляет — TArray<FName> TargetNames;
111 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = nullptr;
112 Если (AActor* Actor = Cast<AActor>(BoundObject))
114   Записывает в SkeletalMeshComponent значение Actor->FindComponentByClass<USkeletalMeshComponent>()
116 Иначе
116   Если (USkeletalMeshComponent* SMC = Cast<USkeletalMeshComponent>(BoundObject))
118     Записывает в SkeletalMeshComponent значение SMC
121 Если (SkeletalMeshComponent)
124   Если (UClass* AnimClass = SkeletalMeshComponent->GetAnimClass())
126     Если (UAnimBlueprintGeneratedClass* AnimBPClass = Cast<UAnimBlueprintGeneratedClass>(AnimClass))
130       Объявляет — UAnimInstance* AnimCDO = AnimBPClass->GetDefaultObject<UAnimInstance>();
131       Перебор — for (const FStructProperty* NodeProperty : AnimBPClass->AnimNodeProperties)
133         Если (NodeProperty && NodeProperty->Struct == FAnimNode_SequencerMixerTarget::StaticStruct())
136           Объявляет — const FAnimNode_SequencerMixerTarget* Node = NodeProperty->ContainerPtrToValuePtr<FAnimNode_SequencerMixerTarget>(AnimCDO);
137           Если (Node && !Node->TargetName.IsNone())
139             Вызывает TargetNames.AddUnique(Node->TargetName)
148 Вызывает TargetNames.AddUnique(FAnimNode_SequencerMixerTarget::DefaultTargetName)
151 Перебор — for (const FName& TargetName : TargetNames)
153   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(TargetName), FText::Format(LOCTEXT("AnimBlueprintTargetEntryTooltip", "Target the '{0}' Sequencer Mixer Target node."), FText::FromName(TargetName)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OnTargetSelected, TargetName]() { OnTargetSelected(TInstancedStruct<FMovieSceneAnimBlueprintTarget>::Make(TargetName)); }) ) )
```

<a id="sym-274820"></a>

## FAnimBlueprintTargetMenuProvider::PopulateAnimBlueprintTargetSubmenu::__anonff17e2870302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 159 · function

```
FAnimBlueprintTargetMenuProvider::PopulateAnimBlueprintTargetSubmenu::__anonff17e2870302()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [OnTargetSelected, TargetName]
160 Вызывает OnTargetSelected(TInstancedStruct<FMovieSceneAnimBlueprintTarget>::Make(TargetName))
```

<a id="sym-274821"></a>

## FAnimNextInjectionTargetMenuProvider::GetHandledTargetStructType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 171 · function

```
UScriptStruct * FAnimNextInjectionTargetMenuProvider::GetHandledTargetStructType() const
```

Возвращает результат FMovieSceneAnimNextInjectionTarget::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FMovieSceneAnimNextInjectionTarget::StaticStruct()
```

<a id="sym-274822"></a>

## FAnimNextInjectionTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 176 · function

```
void FAnimNextInjectionTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

AST · строки 176–186

```
181 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("UAFModuleInjectionTarget", "UAF Module Injection"), LOCTEXT("UAFModuleInjectionTargetTooltip", "Target an injection site on an Unreal Animation Framework module."), FNewMenuDelegate::CreateRaw(this, &FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu, BoundObject, OnTargetSelected) )
```

<a id="sym-274823"></a>

## FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 188 · function

```
void FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

AST · строки 188–236

```
193 Объявляет — using namespace UE::UAF::Editor;
196 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UAFDefaultInjectionSite", "Default"), LOCTEXT("UAFDefaultInjectionSiteTooltip", "Use the default injection site on the actor's module."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OnTargetSelected]() { OnTargetSelected(TInstancedStruct<FMovieSceneAnimNextInjectionTarget>::Make()); }) ) )
209 Объявляет — FVariablePickerArgs PickerArgs;
210 Записывает в PickerArgs.OnVariablePicked значение FOnVariablePicked::CreateLambda([OnTargetSelected](const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType) { OnTargetSelected(TInstancedStruct<FMovieSceneAnimNextInjectionTarget>::Make(InVariableReference)); })
216 Объявляет — FAnimNextParamType FilterType = FAnimNextParamType::FromString(TEXT("FAnimNextAnimGraph"));
217 Записывает в PickerArgs.OnFilterVariableType значение FOnFilterVariableType::CreateLambda([FilterType](const FAnimNextParamType& InParamType) -> EFilterVariableResult { if (FilterType.IsValid()) { if (!UE::UAF::FParamUtils::GetCompatibility(FilterType, InParamType).IsCompatibleWithDataLoss()) { return EFilterVariableResult::Exclude; } } return EFilterVariableResult::Include; })
229 Вызывает MenuBuilder.AddWidget( SNew(SVariablePickerCombo) .PickerArgs(PickerArgs) .VariableName(LOCTEXT("SelectInjectionSite", "Select Injection Site...")), FText(), /*bNoIndent=*/ true )
```

<a id="sym-274824"></a>

## FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu::__anonff17e2870402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 202 · function

```
FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu::__anonff17e2870402()
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [OnTargetSelected]
203 Вызывает OnTargetSelected(TInstancedStruct<FMovieSceneAnimNextInjectionTarget>::Make())
```

<a id="sym-274825"></a>

## FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu::__anonff17e2870502

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 211 · function

```
FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu::__anonff17e2870502(const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [OnTargetSelected]
212 Вызывает OnTargetSelected(TInstancedStruct<FMovieSceneAnimNextInjectionTarget>::Make(InVariableReference))
```

<a id="sym-274826"></a>

## FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu::__anonff17e2870602

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.cpp, строка 218 · function

```
EFilterVariableResult FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu::__anonff17e2870602(const FAnimNextParamType& InParamType)
```

Лямбда AST · строки 218–227

```
217 Захват лямбды — [FilterType]
219 Если (FilterType.IsValid())
221   Если (!UE::UAF::FParamUtils::GetCompatibility(FilterType, InParamType).IsCompatibleWithDataLoss())
223     Возвращает EFilterVariableResult::Exclude
226 Возвращает EFilterVariableResult::Include
```

<a id="sym-274827"></a>

## FAutomaticTargetMenuProvider::GetHandledTargetStructType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 14 · prototype

```
UScriptStruct * FAutomaticTargetMenuProvider::GetHandledTargetStructType() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274811)

<a id="sym-274828"></a>

## FAutomaticTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 15 · prototype

```
void FAutomaticTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

[Разбор связанной реализации](symbols-0275.md#sym-274812)

<a id="sym-274829"></a>

## FAutomaticTargetMenuProvider::GetTargetMenuPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 19 · function

```
int32 FAutomaticTargetMenuProvider::GetTargetMenuPriority() const
```

AST · строки 19–19

```
19 Возвращает 0
```

<a id="sym-274830"></a>

## FAnimInstanceTargetMenuProvider::GetHandledTargetStructType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 29 · prototype

```
UScriptStruct * FAnimInstanceTargetMenuProvider::GetHandledTargetStructType() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274814)

<a id="sym-274831"></a>

## FAnimInstanceTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 30 · prototype

```
void FAnimInstanceTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

[Разбор связанной реализации](symbols-0275.md#sym-274815)

<a id="sym-274832"></a>

## FAnimInstanceTargetMenuProvider::GetTargetMenuPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 34 · function

```
int32 FAnimInstanceTargetMenuProvider::GetTargetMenuPriority() const
```

AST · строки 34–34

```
34 Возвращает 10
```

<a id="sym-274833"></a>

## FAnimBlueprintTargetMenuProvider::GetHandledTargetStructType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 45 · prototype

```
UScriptStruct * FAnimBlueprintTargetMenuProvider::GetHandledTargetStructType() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274817)

<a id="sym-274834"></a>

## FAnimBlueprintTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 46 · prototype

```
void FAnimBlueprintTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

[Разбор связанной реализации](symbols-0275.md#sym-274818)

<a id="sym-274835"></a>

## FAnimBlueprintTargetMenuProvider::GetTargetMenuPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 50 · function

```
int32 FAnimBlueprintTargetMenuProvider::GetTargetMenuPriority() const
```

AST · строки 50–50

```
50 Возвращает 20
```

<a id="sym-274836"></a>

## FAnimBlueprintTargetMenuProvider::PopulateAnimBlueprintTargetSubmenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 53 · prototype

```
void FAnimBlueprintTargetMenuProvider::PopulateAnimBlueprintTargetSubmenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

[Разбор связанной реализации](symbols-0275.md#sym-274819)

<a id="sym-274837"></a>

## FAnimNextInjectionTargetMenuProvider::GetHandledTargetStructType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 67 · prototype

```
UScriptStruct * FAnimNextInjectionTargetMenuProvider::GetHandledTargetStructType() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274821)

<a id="sym-274838"></a>

## FAnimNextInjectionTargetMenuProvider::PopulateTargetMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 68 · prototype

```
void FAnimNextInjectionTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

[Разбор связанной реализации](symbols-0275.md#sym-274822)

<a id="sym-274839"></a>

## FAnimNextInjectionTargetMenuProvider::GetTargetMenuPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 72 · function

```
int32 FAnimNextInjectionTargetMenuProvider::GetTargetMenuPriority() const
```

AST · строки 72–72

```
72 Возвращает 30
```

<a id="sym-274840"></a>

## FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTargetMenuProviders.h, строка 75 · prototype

```
void FAnimNextInjectionTargetMenuProvider::PopulateAnimNextTargetSubmenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

[Разбор связанной реализации](symbols-0275.md#sym-274823)

<a id="sym-274841"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::FAnimMixerTrailHierarchy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 19 · function

```
UE::Sequencer::FAnimMixerTrailHierarchy::FAnimMixerTrailHierarchy(TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 19–25

```
20 Инициализирует — : FTrailHierarchy() , WeakSequencer(InWeakSequencer) , HierarchyRenderer(MakeUnique<UE::SequencerAnimTools::FTrailHierarchyRenderer>(this, UMotionTrailToolOptions::GetTrailOptions()))
24 Записывает в TrailCategory значение ETrailCategory::AnimMixer
```

<a id="sym-274842"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::Initialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 27 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::Initialize()
```

AST · строки 27–100

```
29 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
30 Если (!Sequencer)
32   Завершает вызов без значения
35 Если (UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions())
37   Записывает в OnViewOptionsChangedHandle значение Settings->OnDisplayPropertyChanged.AddLambda([this](FName PropertyName) { if (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, EvalsPerFrame) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, MotionTrailRange) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, FramesBefore) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, FramesAfter)) { InvalidateAllTrails(); } else if (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TrailStyle) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DefaultColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TimePreColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TimePostColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DashPreColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DashPostColor)) { for (const TPair<FGuid, TUniquePtr<UE::SequencerAnimTools::FTrail>>& GuidTrailPair : GetAllTrails()) { GuidTrailPair.Value->ClearCachedData(); } } else if (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowSelectedTrails)) { UMotionTrailToolOptions* TrailSettings = UMotionTrailToolOptions::GetTrailOptions(); if (TrailSettings && !TrailSettings->bShowSelectedTrails) { // Switching off: make all trails always visible for (const TPair<TWeakObjectPtr<UMovieSceneAnimationMixerTrack>, FGuid>& Pair : TrackedMixerTrails) { VisibilityManager.AlwaysVisible.Add(Pair.Value); } } else { // Switching on: clear always-visible and use selection-driven visibility for (const TPair<TWeakObjectPtr<UMovieSceneAnimationMixerTrack>, FGuid>& Pair : TrackedMixerTrails) { VisibilityManager.AlwaysVisible.Remove(Pair.Value); } OnSelectionChanged(); } } })
82 Записывает в OnSelectionChangedObjectGuidsHandle значение Sequencer->GetSelectionChangedObjectGuids().AddLambda([this](TArray<FGuid>) { OnSelectionChanged(); })
87 Записывает в OnSelectionChangedSectionsHandle значение Sequencer->GetSelectionChangedSections().AddLambda([this](TArray<UMovieSceneSection*>) { OnSelectionChanged(); })
92 Записывает в OnSelectionChangedTracksHandle значение Sequencer->GetSelectionChangedTracks().AddLambda([this](TArray<UMovieSceneTrack*>) { OnSelectionChanged(); })
97 Вызывает RegisterPinDelegates()
99 Вызывает RebuildTrailsFromSequencer()
```

<a id="sym-274843"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::Initialize::__anon316d29a80102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 38 · function

```
UE::Sequencer::FAnimMixerTrailHierarchy::Initialize::__anon316d29a80102(FName PropertyName)
```

Лямбда AST · строки 38–79

```
37 Захват лямбды — [this]
39 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, EvalsPerFrame) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, MotionTrailRange) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, FramesBefore) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, FramesAfter))
44   Вызывает InvalidateAllTrails()
46 Иначе
46   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TrailStyle) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DefaultColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TimePreColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TimePostColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DashPreColor) || PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, DashPostColor))
53     Перебор — for (const TPair<FGuid, TUniquePtr<UE::SequencerAnimTools::FTrail>>& GuidTrailPair : GetAllTrails())
55       Вызывает GuidTrailPair.Value->ClearCachedData()
58   Иначе
58     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowSelectedTrails))
60       Объявляет — UMotionTrailToolOptions* TrailSettings = UMotionTrailToolOptions::GetTrailOptions();
61       Если (TrailSettings && !TrailSettings->bShowSelectedTrails)
64         Перебор — for (const TPair<TWeakObjectPtr<UMovieSceneAnimationMixerTrack>, FGuid>& Pair : TrackedMixerTrails)
66           Вызывает VisibilityManager.AlwaysVisible.Add(Pair.Value)
69       Иначе
72         Перебор — for (const TPair<TWeakObjectPtr<UMovieSceneAnimationMixerTrack>, FGuid>& Pair : TrackedMixerTrails)
74           Вызывает VisibilityManager.AlwaysVisible.Remove(Pair.Value)
76         Вызывает OnSelectionChanged()
```

<a id="sym-274844"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::Initialize::__anon316d29a80202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 83 · function

```
UE::Sequencer::FAnimMixerTrailHierarchy::Initialize::__anon316d29a80202(TArray<FGuid>)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Вызывает OnSelectionChanged()
```

<a id="sym-274845"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::Initialize::__anon316d29a80302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 88 · function

```
UE::Sequencer::FAnimMixerTrailHierarchy::Initialize::__anon316d29a80302(TArray<UMovieSceneSection*>)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [this]
89 Вызывает OnSelectionChanged()
```

<a id="sym-274846"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::Initialize::__anon316d29a80402

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 93 · function

```
UE::Sequencer::FAnimMixerTrailHierarchy::Initialize::__anon316d29a80402(TArray<UMovieSceneTrack*>)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [this]
94 Вызывает OnSelectionChanged()
```

<a id="sym-274847"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::Destroy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 102 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::Destroy()
```

AST · строки 102–122

```
104 Если (UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions())
106   Вызывает Settings->OnDisplayPropertyChanged.Remove(OnViewOptionsChangedHandle)
109 Вызывает UnregisterPinDelegates()
111 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
113   Вызывает Sequencer->GetSelectionChangedObjectGuids().Remove(OnSelectionChangedObjectGuidsHandle)
114   Вызывает Sequencer->GetSelectionChangedSections().Remove(OnSelectionChangedSectionsHandle)
115   Вызывает Sequencer->GetSelectionChangedTracks().Remove(OnSelectionChangedTracksHandle)
118 Вызывает TrackedMixerTrails.Reset()
119 Вызывает EvaluatingTrails.Reset()
120 Вызывает AllTrails.Reset()
121 Вызывает VisibilityManager.Reset()
```

<a id="sym-274848"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetRenderer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 124 · function

```
UE::SequencerAnimTools::ITrailHierarchyRenderer * UE::Sequencer::FAnimMixerTrailHierarchy::GetRenderer() const
```

Возвращает результат HierarchyRenderer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает HierarchyRenderer.Get()
```

<a id="sym-274849"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetFramesPerFrame

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 129 · function

```
FFrameNumber UE::Sequencer::FAnimMixerTrailHierarchy::GetFramesPerFrame() const
```

AST · строки 129–137

```
131 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
133   Возвращает FFrameRate::TransformTime(FFrameNumber(1), Sequencer->GetFocusedDisplayRate(), Sequencer->GetFocusedTickResolution()).RoundToFrame()
136 Возвращает FFrameNumber(0)
```

<a id="sym-274850"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetFramesPerSegment

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 139 · function

```
FFrameNumber UE::Sequencer::FAnimMixerTrailHierarchy::GetFramesPerSegment() const
```

Возвращает результат GetFramesPerFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает GetFramesPerFrame()
```

<a id="sym-274851"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetCurrentFramesInfo

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 144 · function

```
const UE::SequencerAnimTools::FCurrentFramesInfo * UE::Sequencer::FAnimMixerTrailHierarchy::GetCurrentFramesInfo() const
```

Применяет унарный оператор & к CurrentFramesInfo и возвращает результат.

AST · строки 144–147

```
146 Возвращает &CurrentFramesInfo
```

<a id="sym-274852"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetLocalTime

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 149 · function

```
FFrameNumber UE::Sequencer::FAnimMixerTrailHierarchy::GetLocalTime() const
```

AST · строки 149–156

```
151 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
153   Возвращает Sequencer->GetLocalTime().Time.GetFrame()
155 Возвращает FFrameNumber(0)
```

<a id="sym-274853"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::CheckForChanges

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 158 · function

```
bool UE::Sequencer::FAnimMixerTrailHierarchy::CheckForChanges()
```

AST · строки 158–179

```
160 Объявляет — bool bHasChange = false;
161 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
163   Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
164   Если (FocusedSequence && FocusedSequence->GetMovieScene())
166     Объявляет — FGuid CurrentSignature = FocusedSequence->GetMovieScene()->GetSignature();
167     Записывает в bHasChange значение LastMovieSceneGuid != CurrentSignature
168     Записывает в LastMovieSceneGuid значение CurrentSignature
170     Если (bHasChange && !bSuppressChangeDetection)
174       Вызывает SyncTrailsWithSequencer()
178 Возвращает bHasChange
```

<a id="sym-274854"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::InvalidateAllTrails

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 181 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::InvalidateAllTrails()
```

AST · строки 181–187

```
183 Перебор — for (const TPair<FGuid, TUniquePtr<UE::SequencerAnimTools::FTrail>>& GuidTrailPair : GetAllTrails())
185   Вызывает GuidTrailPair.Value->ForceEvaluateNextTick()
```

<a id="sym-274855"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::InvalidateTrailForTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 189 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::InvalidateTrailForTrack(UMovieSceneAnimationMixerTrack * MixerTrack)
```

AST · строки 189–198

```
191 Если (const FGuid* TrailGuid = TrackedMixerTrails.Find(MixerTrack))
193   Если (const TUniquePtr<UE::SequencerAnimTools::FTrail>* TrailPtr = GetAllTrails().Find(*TrailGuid))
195     Вызывает (*TrailPtr)->ForceEvaluateNextTick()
```

<a id="sym-274856"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::SyncTrailsWithSequencer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 200 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::SyncTrailsWithSequencer()
```

AST · строки 200–253

```
202 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
203 Если (!Sequencer)
205   Завершает вызов без значения
208 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
209 Если (!FocusedSequence || !FocusedSequence->GetMovieScene())
211   Завершает вызов без значения
214 Объявляет — const UMovieScene* MovieScene = FocusedSequence->GetMovieScene();
217 Объявляет — TSet<TWeakObjectPtr<UMovieSceneAnimationMixerTrack>> CurrentMixerTracks;
218 Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
220   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
222     Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track);
223     Если (MixerTrack)
225       Вызывает CurrentMixerTracks.Add(MixerTrack)
231 Объявляет — bool bStructuralChange = CurrentMixerTracks.Num() != TrackedMixerTrails.Num();
232 Если (!bStructuralChange)
234   Перебор — for (const auto& Pair : TrackedMixerTrails)
236     Если (!CurrentMixerTracks.Contains(Pair.Key))
238       Записывает в bStructuralChange значение true
239       Выходит из ближайшего цикла или switch — break;
244 Если (bStructuralChange)
246   Вызывает RebuildTrailsFromSequencer()
248 Иначе
251   Вызывает InvalidateAllTrails()
```

<a id="sym-274857"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::IsTrailEvaluating

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 255 · function

```
bool UE::Sequencer::FAnimMixerTrailHierarchy::IsTrailEvaluating(const FGuid & InTrailGuid,bool bIndirectlyOnly) const
```

AST · строки 255–270

```
257 Если (!EvaluatingTrails.Contains(InTrailGuid))
259   Возвращает false
265 Если (bIndirectlyOnly)
267   Возвращает false
269 Возвращает true
```

<a id="sym-274858"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::CalculateEvalRangeArray

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 272 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::CalculateEvalRangeArray()
```

AST · строки 272–286

```
274 Записывает в TicksPerSegment значение GetFramesPerFrame()
275 Вызывает CurrentFramesInfo.SetViewRange(TickViewRange, TickEvalRange == TickViewRange)
276 Если (LastTicksPerSegment != TicksPerSegment || TickEvalRange != LastTickEvalRange)
278   Записывает в LastTicksPerSegment значение TicksPerSegment
279   Записывает в LastTickEvalRange значение TickEvalRange
280   Перебор — for (const TPair<FGuid, TUniquePtr<UE::SequencerAnimTools::FTrail>>& GuidTrailPair : GetAllTrails())
282     Вызывает GuidTrailPair.Value->ForceEvaluateNextTick()
284   Вызывает CurrentFramesInfo.SetUpFrameTimes(TickEvalRange, TicksPerSegment)
```

<a id="sym-274859"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::Update

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 288 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::Update()
```

AST · строки 288–323

```
294 Объявляет — bool bHasPendingRebake = false;
295 Перебор — for (const TPair<FGuid, TUniquePtr<UE::SequencerAnimTools::FTrail>>& GuidTrailPair : GetAllTrails())
297   Объявляет — FMixerRootMotionTrail* MixerTrail = static_cast<FMixerRootMotionTrail*>(GuidTrailPair.Value.Get());
298   Если (MixerTrail && MixerTrail->NeedsSynchronousRebake())
300     Записывает в bHasPendingRebake значение true
301     Выходит из ближайшего цикла или switch — break;
305 Если (bHasPendingRebake)
307   Записывает в bSuppressChangeDetection значение true
310 Вызывает UpdateViewAndEvalRange()
311 Вызывает CalculateEvalRangeArray()
314 Вызывает FTrailHierarchy::Update()
316 Вызывает EvaluateAndSetTransforms()
318 Если (bHasPendingRebake)
320   Записывает в bSuppressChangeDetection значение false
321   Вызывает SynchronousRebakeIfNeeded()
```

<a id="sym-274860"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::UpdateViewAndEvalRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 325 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::UpdateViewAndEvalRange()
```

AST · строки 325–367

```
327 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
328 Если (!Sequencer || !Sequencer->GetFocusedMovieSceneSequence() || !Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene())
330   Завершает вызов без значения
333 Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
334 Объявляет — FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
335 Если (UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions())
337   Если (Settings->MotionTrailRange == EMotionTrailRange::SelectionRange && Sequencer->GetSelectionRange().IsEmpty() == false)
339     Записывает в TickEvalRange значение Sequencer->GetSelectionRange()
340     Записывает в TickViewRange значение TickEvalRange
342   Иначе
344     Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = Sequencer->GetSubSequenceRange();
345     Записывает в TickEvalRange значение OptionalRange.IsSet() ? OptionalRange.GetValue() : Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange()
346     Если (Settings->MotionTrailRange == EMotionTrailRange::SpecifiedRange)
348       Объявляет — FFrameTime SequenceTime = Sequencer->GetLocalTime().Time;
349       Объявляет — const FFrameNumber TicksBefore = FFrameRate::TransformTime(FFrameNumber(Settings->FramesBefore), DisplayRate, TickResolution).FloorToFrame();
350       Объявляет — const FFrameNumber TicksAfter = FFrameRate::TransformTime(FFrameNumber(Settings->FramesAfter), DisplayRate, TickResolution).FloorToFrame();
351       Записывает в TickViewRange значение TRange<FFrameNumber>(SequenceTime.GetFrame() - TicksBefore, SequenceTime.GetFrame() + TicksAfter)
352       Если (TickViewRange.GetLowerBoundValue() < TickEvalRange.GetLowerBoundValue())
354         Вызывает TickViewRange.SetLowerBoundValue(TickEvalRange.GetLowerBoundValue())
356       Если (TickViewRange.GetUpperBoundValue() > TickEvalRange.GetUpperBoundValue())
358         Вызывает TickViewRange.SetUpperBoundValue(TickEvalRange.GetUpperBoundValue())
361     Иначе
363       Записывает в TickViewRange значение TickEvalRange
```

<a id="sym-274861"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::RebuildTrailsFromSequencer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 369 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::RebuildTrailsFromSequencer()
```

AST · строки 369–448

```
371 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
372 Если (!Sequencer)
374   Завершает вызов без значения
377 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
378 Если (!FocusedSequence || !FocusedSequence->GetMovieScene())
380   Завершает вызов без значения
383 Объявляет — const UMovieScene* MovieScene = FocusedSequence->GetMovieScene();
385 Вызывает TrackedMixerTrails.Reset()
386 Вызывает EvaluatingTrails.Reset()
387 Вызывает AllTrails.Reset()
388 Вызывает VisibilityManager.Reset()
390 Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
392   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
394     Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track);
395     Если (!MixerTrack)
397       Переходит к следующей итерации — continue;
400     Объявляет — FGuid TrailGuid = FGuid::NewGuid();
401     Объявляет — TUniquePtr<FMixerRootMotionTrail> NewTrail = MakeUnique<FMixerRootMotionTrail>(MixerTrack, WeakSequencer);
402     Вызывает NewTrail->SetHierarchy(this)
403     Вызывает NewTrail->ForceEvaluateNextTick()
406     Объявляет — TArray<TWeakObjectPtr<UMovieSceneRootMotionSettingsDecoration>> TrailDecorations;
407     Перебор — for (UMovieSceneSection* Section : MixerTrack->GetAllSections())
409       Если (UMovieSceneRootMotionSettingsDecoration* Decoration = Section->FindDecoration<UMovieSceneRootMotionSettingsDecoration>())
411         Вызывает TrailDecorations.Add(Decoration)
414     Вызывает NewTrail->SetDecorations(MoveTemp(TrailDecorations))
417     Объявляет — TArrayView<TWeakObjectPtr<UObject>> BoundObjects = Sequencer->FindObjectsInCurrentSequence(Binding.GetObjectGuid());
418     Перебор — for (TWeakObjectPtr<UObject>& WeakObj : BoundObjects)
420       Если (UObject* Obj = WeakObj.Get())
422         Объявляет — USkeletalMeshComponent* SkelMeshComp = MovieSceneToolHelpers::AcquireSkeletalMeshFromObject(Obj);
423         Если (SkelMeshComp)
425           Вызывает NewTrail->SetBoundComponent(SkelMeshComp)
426           Выходит из ближайшего цикла или switch — break;
431     Вызывает TrackedMixerTrails.Add(MixerTrack, TrailGuid)
433     Объявляет — UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions();
434     Если (!Settings || !Settings->bShowSelectedTrails)
436       Вызывает VisibilityManager.AlwaysVisible.Add(TrailGuid)
439     Вызывает AddTrail(TrailGuid, MoveTemp(NewTrail))
443 Объявляет — UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions();
444 Если (Settings && Settings->bShowSelectedTrails)
446   Вызывает OnSelectionChanged()
```

<a id="sym-274862"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::EvaluateAndSetTransforms

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 450 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::EvaluateAndSetTransforms()
```

AST · строки 450–575

```
452 Если (EvaluatingTrails.Num() == 0)
455   Перебор — for (const TPair<FGuid, TUniquePtr<UE::SequencerAnimTools::FTrail>>& GuidTrailPair : GetAllTrails())
457     Если (GuidTrailPair.Value->GetCacheState() == UE::SequencerAnimTools::ETrailCacheState::Stale)
459       Вызывает EvaluatingTrails.Add(GuidTrailPair.Key)
460       Вызывает GuidTrailPair.Value->HasStartedEvaluating()
463       Объявляет — FMixerRootMotionTrail* MixerTrail = static_cast<FMixerRootMotionTrail*>(GuidTrailPair.Value.Get());
464       Если (MixerTrail)
466         Объявляет — TSharedPtr<UE::AIE::FArrayOfTransforms>& CalcTransforms = MixerTrail->GetCalculatedTransforms();
467         Если (CalcTransforms.IsValid())
469           Вызывает CalcTransforms->Transforms.SetNum(CurrentFramesInfo.CurrentFrameTimes.NumFrames)
474       Вызывает CurrentFramesInfo.Reset()
478   Если (EvaluatingTrails.Num() == 0)
480     Завершает вызов без значения
484 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
485 Если (!SequencerPtr)
487   Завершает вызов без значения
490 Объявляет — UMovieSceneEntitySystemLinker* Linker = SequencerPtr->GetEvaluationTemplate().GetEntitySystemLinker();
491 Если (!Linker)
493   Завершает вызов без значения
495 Объявляет — UE::MovieScene::FRootInstanceHandle RootInstanceHandle = SequencerPtr->GetEvaluationTemplate().GetRootInstanceHandle();
498 Объявляет — TSet<FFrameNumber> MustHaveTimes;
499 Вызывает MustHaveTimes.Add(TickEvalRange.GetLowerBoundValue())
500 Вызывает MustHaveTimes.Add(TickEvalRange.GetUpperBoundValue())
501 Объявляет — FFrameNumber CurrentFrame = SequencerPtr->GetLocalTime().Time.GetFrame();
502 Вызывает CurrentFramesInfo.AddMustHaveTimes(MustHaveTimes, CurrentFrame)
504 Объявляет — bool bKeepCalculating = false;
505 Если (CurrentFramesInfo.CurrentFrameTimes.NumFrames > 0)
507   Записывает в bKeepCalculating значение CurrentFramesInfo.KeepCalculating()
510 Объявляет — const TArray<int32>& IndicesToCalculate = CurrentFramesInfo.IndicesToCalculate();
513 Если (IndicesToCalculate.Num() > 0)
515   Перебор — for (const FGuid& TrailGuid : EvaluatingTrails)
517     Объявляет — const TUniquePtr<UE::SequencerAnimTools::FTrail>* TrailPtr = GetAllTrails().Find(TrailGuid);
518     Если (!TrailPtr || !TrailPtr->IsValid())
520       Переходит к следующей итерации — continue;
523     Объявляет — FMixerRootMotionTrail* MixerTrail = static_cast<FMixerRootMotionTrail*>(TrailPtr->Get());
524     Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = MixerTrail->GetMixerTrack();
525     Если (!MixerTrack)
527       Переходит к следующей итерации — continue;
530     Объявляет — TSharedPtr<UE::AIE::FArrayOfTransforms>& CalcTransforms = MixerTrail->GetCalculatedTransforms();
531     Если (!CalcTransforms.IsValid())
533       Переходит к следующей итерации — continue;
537     Если (CalcTransforms->Num() < CurrentFramesInfo.CurrentFrameTimes.NumFrames)
539       Вызывает CalcTransforms->Transforms.SetNum(CurrentFramesInfo.CurrentFrameTimes.NumFrames)
542     Перебор — for (int32 Index : IndicesToCalculate)
544       Если (Index < 0 || Index >= CalcTransforms->Num())
546         Переходит к следующей итерации — continue;
549       Объявляет — FFrameNumber Frame = CurrentFramesInfo.CurrentFrameTimes.CalculateFrame(Index);
551       Объявляет — using namespace UE::MovieScene::AnimMixerBakeEvaluation;
552       Объявляет — FBakeResult Result = EvaluateAtTime(Linker, RootInstanceHandle, MixerTrack, FFrameTime(Frame));
553       Записывает в CalcTransforms->Transforms[Index] значение Result.RootMotionTransform
559 Объявляет — const TRange<FFrameNumber> Range = TickEvalRange;
560 Если (CurrentFramesInfo.TransformIndices.Num() > 0 || IndicesToCalculate.Num() > 0)
562   Перебор — for (const FGuid& TrailGuid : EvaluatingTrails)
564     Если (const TUniquePtr<UE::SequencerAnimTools::FTrail>* TrailPtr = GetAllTrails().Find(TrailGuid))
566       Вызывает (*TrailPtr)->UpdateFinished(Range, IndicesToCalculate, !bKeepCalculating)
571 Если (!bKeepCalculating)
573   Вызывает EvaluatingTrails.Reset()
```

<a id="sym-274863"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::RequestRebakeAll

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 577 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::RequestRebakeAll()
```

AST · строки 577–587

```
579 Перебор — for (const TPair<FGuid, TUniquePtr<UE::SequencerAnimTools::FTrail>>& GuidTrailPair : GetAllTrails())
581   Объявляет — FMixerRootMotionTrail* MixerTrail = static_cast<FMixerRootMotionTrail*>(GuidTrailPair.Value.Get());
582   Если (MixerTrail)
584     Вызывает MixerTrail->RequestSynchronousRebake()
```

<a id="sym-274864"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::SynchronousRebakeIfNeeded

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 589 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::SynchronousRebakeIfNeeded()
```

AST · строки 589–702

```
592 Объявляет — bool bAnyNeedRebake = false;
593 Перебор — for (const TPair<FGuid, TUniquePtr<UE::SequencerAnimTools::FTrail>>& GuidTrailPair : GetAllTrails())
595   Объявляет — FMixerRootMotionTrail* MixerTrail = static_cast<FMixerRootMotionTrail*>(GuidTrailPair.Value.Get());
596   Если (MixerTrail && MixerTrail->NeedsSynchronousRebake())
598     Записывает в bAnyNeedRebake значение true
599     Выходит из ближайшего цикла или switch — break;
603 Если (!bAnyNeedRebake)
605   Завершает вызов без значения
608 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
609 Если (!SequencerPtr)
611   Завершает вызов без значения
614 Объявляет — UMovieSceneEntitySystemLinker* Linker = SequencerPtr->GetEvaluationTemplate().GetEntitySystemLinker();
615 Если (!Linker)
617   Завершает вызов без значения
619 Объявляет — UE::MovieScene::FRootInstanceHandle RootInstanceHandle = SequencerPtr->GetEvaluationTemplate().GetRootInstanceHandle();
623 Записывает в bSuppressChangeDetection значение true
625 Перебор — for (const TPair<FGuid, TUniquePtr<UE::SequencerAnimTools::FTrail>>& GuidTrailPair : GetAllTrails())
627   Объявляет — FMixerRootMotionTrail* MixerTrail = static_cast<FMixerRootMotionTrail*>(GuidTrailPair.Value.Get());
628   Если (!MixerTrail || !MixerTrail->NeedsSynchronousRebake())
630     Переходит к следующей итерации — continue;
633   Вызывает MixerTrail->ClearSynchronousRebakeFlag()
635   Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = MixerTrail->GetMixerTrack();
636   Если (!MixerTrack)
638     Переходит к следующей итерации — continue;
641   Объявляет — TSharedPtr<UE::AIE::FArrayOfTransforms>& CalcTransforms = MixerTrail->GetCalculatedTransforms();
642   Если (!CalcTransforms.IsValid())
644     Переходит к следующей итерации — continue;
647   Объявляет — const UE::AIE::FFrameTimeByIndex& FrameTimes = CurrentFramesInfo.CurrentFrameTimes;
648   Если (FrameTimes.NumFrames <= 0)
650     Переходит к следующей итерации — continue;
655   Вызывает SequencerPtr->ForceEvaluate()
658   Объявляет — using namespace UE::MovieScene::AnimMixerBakeEvaluation;
659   Объявляет — TArray<FBakeResult> Results = EvaluateRange( Linker, RootInstanceHandle, MixerTrack, FFrameTime(FrameTimes.StartFrame), FFrameTime(FrameTimes.FrameStep), FrameTimes.NumFrames);
664   Вызывает CalcTransforms->Transforms.SetNum(FrameTimes.NumFrames)
665   Цикл — for (int32 i = 0; i < Results.Num(); ++i)
667     Записывает в CalcTransforms->Transforms[i] значение Results[i].RootMotionTransform
671   Объявляет — TArray<int32> AllIndices;
672   Вызывает AllIndices.SetNum(FrameTimes.NumFrames)
673   Цикл — for (int32 i = 0; i < FrameTimes.NumFrames; ++i)
675     Записывает в AllIndices[i] значение i
677   Вызывает MixerTrail->UpdateFinished(TickEvalRange, AllIndices, true)
684 Объявляет — const UE::AIE::FFrameTimeByIndex& FrameTimes = CurrentFramesInfo.CurrentFrameTimes;
685 Вызывает CurrentFramesInfo.TransformIndices.SetNum(FrameTimes.NumFrames)
686 Вызывает CurrentFramesInfo.CurrentFrames.SetNum(FrameTimes.NumFrames)
687 Цикл — for (int32 i = 0; i < FrameTimes.NumFrames; ++i)
689   Записывает в CurrentFramesInfo.TransformIndices[i] значение i
690   Записывает в CurrentFramesInfo.CurrentFrames[i] значение FrameTimes.CalculateFrame(i)
692 Вызывает CurrentFramesInfo.SetViewRange(TickViewRange, TickEvalRange == TickViewRange)
695 Записывает в bSuppressChangeDetection значение false
698 Перебор — for (const TPair<FGuid, TUniquePtr<UE::SequencerAnimTools::FTrail>>& GuidTrailPair : GetAllTrails())
700   Вызывает EvaluatingTrails.Remove(GuidTrailPair.Key)
```

<a id="sym-274865"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::IsHitByClick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 704 · function

```
bool UE::Sequencer::FAnimMixerTrailHierarchy::IsHitByClick(HHitProxy * InHitProxy)
```

AST · строки 704–721

```
706 Если (FTrailHierarchy::IsHitByClick(InHitProxy))
708   Возвращает true
710 Если (InHitProxy && HitProxyCast<HMixerTrailKeyProxy>(InHitProxy))
712   Возвращает true
716 Если (IsAnythingSelected())
718   Возвращает true
720 Возвращает false
```

<a id="sym-274866"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::OnSelectionChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 723 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::OnSelectionChanged()
```

AST · строки 723–803

```
725 Объявляет — UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions();
726 Если (!Settings || !Settings->bShowSelectedTrails)
728   Завершает вызов без значения
731 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
732 Если (!Sequencer)
734   Завершает вызов без значения
737 Вызывает VisibilityManager.Selected.Reset()
740 Объявляет — TArray<UMovieSceneSection*> SelectedSections;
741 Вызывает Sequencer->GetSelectedSections(SelectedSections)
742 Перебор — for (UMovieSceneSection* Section : SelectedSections)
744   Если (UMovieSceneAnimationMixerTrack* MixerTrack = Section->GetTypedOuter<UMovieSceneAnimationMixerTrack>())
746     Если (const FGuid* TrailGuid = TrackedMixerTrails.Find(MixerTrack))
748       Вызывает VisibilityManager.Selected.Add(*TrailGuid)
754 Объявляет — TArray<UMovieSceneTrack*> SelectedTracks;
755 Вызывает Sequencer->GetSelectedTracks(SelectedTracks)
756 Перебор — for (UMovieSceneTrack* Track : SelectedTracks)
758   Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track);
759   Если (!MixerTrack)
761     Записывает в MixerTrack значение Track->GetTypedOuter<UMovieSceneAnimationMixerTrack>()
763   Если (MixerTrack)
765     Если (const FGuid* TrailGuid = TrackedMixerTrails.Find(MixerTrack))
767       Вызывает VisibilityManager.Selected.Add(*TrailGuid)
775 Объявляет — TArray<FGuid> SelectedBindingGuids;
776 Вызывает Sequencer->GetSelectedObjects(SelectedBindingGuids)
777 Если (SelectedBindingGuids.Num() > 0)
779   Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
780   Если (FocusedSequence && FocusedSequence->GetMovieScene())
782     Объявляет — const UMovieScene* MovieScene = FocusedSequence->GetMovieScene();
783     Перебор — for (const FGuid& BindingGuid : SelectedBindingGuids)
785       Объявляет — const FMovieSceneBinding* Binding = MovieScene->FindBinding(BindingGuid);
786       Если (!Binding)
788         Переходит к следующей итерации — continue;
790       Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
792         Если (UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track))
794           Если (const FGuid* TrailGuid = TrackedMixerTrails.Find(MixerTrack))
796             Вызывает VisibilityManager.Selected.Add(*TrailGuid)
```

<a id="sym-274867"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::RegisterPinDelegates

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 805 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::RegisterPinDelegates()
```

AST · строки 805–813

```
807 Если (UMotionTrailToolOptions* TrailOptions = UMotionTrailToolOptions::GetTrailOptions())
809   Вызывает TrailOptions->OnPinSelection.AddRaw(this, &FAnimMixerTrailHierarchy::OnPinSelection)
810   Вызывает TrailOptions->OnUnPinSelection.AddRaw(this, &FAnimMixerTrailHierarchy::OnUnPinSelection)
811   Вызывает TrailOptions->OnDeleteAllPinned.AddRaw(this, &FAnimMixerTrailHierarchy::OnDeleteAllPinned)
```

<a id="sym-274868"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::UnregisterPinDelegates

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 815 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::UnregisterPinDelegates()
```

AST · строки 815–823

```
817 Если (UMotionTrailToolOptions* TrailOptions = UMotionTrailToolOptions::GetTrailOptions())
819   Вызывает TrailOptions->OnPinSelection.RemoveAll(this)
820   Вызывает TrailOptions->OnUnPinSelection.RemoveAll(this)
821   Вызывает TrailOptions->OnDeleteAllPinned.RemoveAll(this)
```

<a id="sym-274869"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::OnPinSelection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 825 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::OnPinSelection(ETrailCategory Category)
```

AST · строки 825–863

```
827 Если (!EnumHasAnyFlags(Category, ETrailCategory::AnimMixer))
829   Завершает вызов без значения
832 Объявляет — UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions();
833 Если (!Settings)
835   Завершает вызов без значения
838 Перебор — for (const FGuid& Guid : VisibilityManager.Selected)
840   Если (VisibilityManager.IsTrailAlwaysVisible(Guid))
842     Переходит к следующей итерации — continue;
845   Если (Settings->GetNumPinned() >= Settings->MaxNumberPinned)
847     Выходит из ближайшего цикла или switch — break;
850   Вызывает VisibilityManager.SetTrailAlwaysVisible(Guid, true)
852   Если (const TUniquePtr<UE::SequencerAnimTools::FTrail>* TrailPtr = GetAllTrails().Find(Guid))
854     Объявляет — UMotionTrailToolOptions::FPinnedTrail PinnedTrail;
855     Записывает в PinnedTrail.TrailGuid значение Guid
856     Записывает в PinnedTrail.TrailName значение (*TrailPtr)->GetName()
857     Записывает в PinnedTrail.TrailColor значение Settings->DefaultColor
858     Записывает в PinnedTrail.bHasOffset значение false
859     Записывает в PinnedTrail.Category значение ETrailCategory::AnimMixer
860     Вызывает Settings->AddPinned(PinnedTrail)
```

<a id="sym-274870"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::OnUnPinSelection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 865 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::OnUnPinSelection(ETrailCategory Category)
```

AST · строки 865–892

```
867 Если (!EnumHasAnyFlags(Category, ETrailCategory::AnimMixer))
869   Завершает вызов без значения
872 Объявляет — UMotionTrailToolOptions* Settings = UMotionTrailToolOptions::GetTrailOptions();
874 Перебор — for (const FGuid& Guid : VisibilityManager.Selected)
876   Если (!VisibilityManager.IsTrailAlwaysVisible(Guid))
878     Переходит к следующей итерации — continue;
881   Если (Settings)
883     Объявляет — int32 Index = Settings->GetIndexFromGuid(Guid);
884     Если (Index != INDEX_NONE)
886       Вызывает Settings->DeletePinned(Index)
890   Вызывает VisibilityManager.SetTrailAlwaysVisible(Guid, false)
```

<a id="sym-274871"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::OnDeleteAllPinned

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.cpp, строка 894 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::OnDeleteAllPinned(ETrailCategory Category)
```

AST · строки 894–919

```
896 Если (!EnumHasAnyFlags(Category, ETrailCategory::AnimMixer))
898   Завершает вызов без значения
901 Объявляет — TArray<FGuid> AlwaysVisibleTrails = VisibilityManager.AlwaysVisible.Array();
902 Перебор — for (const FGuid& Guid : AlwaysVisibleTrails)
905   Объявляет — bool bIsMixerTrail = false;
906   Перебор — for (const TPair<TWeakObjectPtr<UMovieSceneAnimationMixerTrack>, FGuid>& Pair : TrackedMixerTrails)
908     Если (Pair.Value == Guid)
910       Записывает в bIsMixerTrail значение true
911       Выходит из ближайшего цикла или switch — break;
914   Если (bIsMixerTrail)
916     Вызывает VisibilityManager.SetTrailAlwaysVisible(Guid, false)
```

<a id="sym-274872"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::FAnimMixerTrailHierarchy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 19 · prototype

```
UE::Sequencer::FAnimMixerTrailHierarchy::FAnimMixerTrailHierarchy(TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-0275.md#sym-274841)

<a id="sym-274873"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::Initialize

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 22 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::Initialize()
```

[Разбор связанной реализации](symbols-0275.md#sym-274842)

Комментарий исходника

```
FTrailHierarchy interface
```

<a id="sym-274874"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::Destroy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 23 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::Destroy()
```

[Разбор связанной реализации](symbols-0275.md#sym-274847)

<a id="sym-274875"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetRenderer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 24 · prototype

```
UE::SequencerAnimTools::ITrailHierarchyRenderer * UE::Sequencer::FAnimMixerTrailHierarchy::GetRenderer() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274848)

<a id="sym-274876"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetFramesPerFrame

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 25 · prototype

```
FFrameNumber UE::Sequencer::FAnimMixerTrailHierarchy::GetFramesPerFrame() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274849)

<a id="sym-274877"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetFramesPerSegment

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 26 · prototype

```
FFrameNumber UE::Sequencer::FAnimMixerTrailHierarchy::GetFramesPerSegment() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274850)

<a id="sym-274878"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetCurrentFramesInfo

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 27 · prototype

```
const UE::SequencerAnimTools::FCurrentFramesInfo * UE::Sequencer::FAnimMixerTrailHierarchy::GetCurrentFramesInfo() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274851)

<a id="sym-274879"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::CheckForChanges

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 28 · prototype

```
bool UE::Sequencer::FAnimMixerTrailHierarchy::CheckForChanges()
```

[Разбор связанной реализации](symbols-0275.md#sym-274853)

<a id="sym-274880"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::Update

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 29 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::Update()
```

[Разбор связанной реализации](symbols-0275.md#sym-274859)

<a id="sym-274881"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::CalculateEvalRangeArray

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 30 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::CalculateEvalRangeArray()
```

[Разбор связанной реализации](symbols-0275.md#sym-274858)

<a id="sym-274882"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::IsTrailEvaluating

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 31 · prototype

```
bool UE::Sequencer::FAnimMixerTrailHierarchy::IsTrailEvaluating(const FGuid & InTrailGuid,bool bIndirectlyOnly) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274857)

<a id="sym-274883"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::IsHitByClick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 32 · prototype

```
bool UE::Sequencer::FAnimMixerTrailHierarchy::IsHitByClick(HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-0275.md#sym-274865)

<a id="sym-274884"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetLocalTime

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 34 · prototype

```
FFrameNumber UE::Sequencer::FAnimMixerTrailHierarchy::GetLocalTime() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274852)

<a id="sym-274885"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::GetSequencer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 35 · function

```
TWeakPtr<ISequencer> UE::Sequencer::FAnimMixerTrailHierarchy::GetSequencer() const
```

AST · строки 35–35

```
35 Возвращает WeakSequencer
```

<a id="sym-274886"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::SetSuppressChangeDetection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 39 · function

```
void UE::Sequencer::FAnimMixerTrailHierarchy::SetSuppressChangeDetection(bool bSuppress)
```

Выполняет присваивание bSuppressChangeDetection из bSuppress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bSuppressChangeDetection значение bSuppress
```

<a id="sym-274887"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::RequestRebakeAll

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 43 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::RequestRebakeAll()
```

[Разбор связанной реализации](symbols-0275.md#sym-274863)

Комментарий исходника

```
Request a synchronous rebake of all trails on the next Update.
Called from the edit mode's InputDelta when root offsets change.
```

<a id="sym-274888"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::InvalidateAllTrails

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 47 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::InvalidateAllTrails()
```

[Разбор связанной реализации](symbols-0275.md#sym-274854)

Комментарий исходника

```
Invalidate the cached trajectory data for all trails without rebuilding them.
Call on data changes (key edits, section moves) that don't add/remove tracks.
```

<a id="sym-274889"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::InvalidateTrailForTrack

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 50 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::InvalidateTrailForTrack(UMovieSceneAnimationMixerTrack * MixerTrack)
```

[Разбор связанной реализации](symbols-0275.md#sym-274855)

Комментарий исходника

```
Invalidate the cached trajectory data for a specific mixer track's trail.
```

<a id="sym-274890"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::UpdateViewAndEvalRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 53 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::UpdateViewAndEvalRange()
```

[Разбор связанной реализации](symbols-0275.md#sym-274860)

<a id="sym-274891"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::RebuildTrailsFromSequencer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 54 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::RebuildTrailsFromSequencer()
```

[Разбор связанной реализации](symbols-0275.md#sym-274861)

<a id="sym-274892"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::SyncTrailsWithSequencer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 55 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::SyncTrailsWithSequencer()
```

[Разбор связанной реализации](symbols-0275.md#sym-274856)

<a id="sym-274893"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::EvaluateAndSetTransforms

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 56 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::EvaluateAndSetTransforms()
```

[Разбор связанной реализации](symbols-0275.md#sym-274862)

<a id="sym-274894"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::SynchronousRebakeIfNeeded

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 57 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::SynchronousRebakeIfNeeded()
```

[Разбор связанной реализации](symbols-0275.md#sym-274864)

<a id="sym-274895"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::OnSelectionChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 58 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-0275.md#sym-274866)

<a id="sym-274896"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::RegisterPinDelegates

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 60 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::RegisterPinDelegates()
```

[Разбор связанной реализации](symbols-0275.md#sym-274867)

<a id="sym-274897"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::UnregisterPinDelegates

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 61 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::UnregisterPinDelegates()
```

[Разбор связанной реализации](symbols-0275.md#sym-274868)

<a id="sym-274898"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::OnPinSelection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 62 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::OnPinSelection(ETrailCategory Category)
```

[Разбор связанной реализации](symbols-0275.md#sym-274869)

<a id="sym-274899"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::OnUnPinSelection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 63 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::OnUnPinSelection(ETrailCategory Category)
```

[Разбор связанной реализации](symbols-0275.md#sym-274870)

<a id="sym-274900"></a>

## UE::Sequencer::FAnimMixerTrailHierarchy::OnDeleteAllPinned

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimMixerTrailHierarchy.h, строка 64 · prototype

```
void UE::Sequencer::FAnimMixerTrailHierarchy::OnDeleteAllPinned(ETrailCategory Category)
```

[Разбор связанной реализации](symbols-0275.md#sym-274871)

<a id="sym-274901"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::FAnimTransitionSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 26 · function

```
UE::Sequencer::FAnimTransitionSectionInterface::FAnimTransitionSectionInterface(UMovieSceneSection & InSection,UMovieSceneTrack & InTrack,FGuid InObjectBinding)
```

AST · строки 26–31

```
27 Инициализирует — : SectionPtr(&InSection) , TrackPtr(&InTrack) , ObjectBindingId(InObjectBinding)
30 Пустое тело функции.
```

<a id="sym-274902"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GetSectionObject

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 33 · function

```
UMovieSceneSection * UE::Sequencer::FAnimTransitionSectionInterface::GetSectionObject()
```

Возвращает результат SectionPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает SectionPtr.Get()
```

<a id="sym-274903"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 38 · function

```
const FSlateBrush * UE::Sequencer::FAnimTransitionSectionInterface::GetIconBrush() const
```

AST · строки 38–41

```
40 Возвращает FMovieSceneAnimMixerEditorStyle::Get().GetBrush("Tracks.Transition")
```

<a id="sym-274904"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GetSectionTitle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 43 · function

```
FText UE::Sequencer::FAnimTransitionSectionInterface::GetSectionTitle() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–47

```
46 Возвращает FText::GetEmpty()
```

<a id="sym-274905"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GetSectionToolTip

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 49 · function

```
FText UE::Sequencer::FAnimTransitionSectionInterface::GetSectionToolTip() const
```

AST · строки 49–56

```
51 Если (UMovieSceneAnimTransitionSectionBase* TransitionSection = GetTransitionSection())
53   Возвращает TransitionSection->GetTransitionDisplayName()
55 Возвращает LOCTEXT("TransitionTooltip", "Transition")
```

<a id="sym-274906"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GetTransitionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 58 · function

```
UMovieSceneAnimTransitionSectionBase * UE::Sequencer::FAnimTransitionSectionInterface::GetTransitionSection() const
```

AST · строки 58–61

```
60 Возвращает Cast<UMovieSceneAnimTransitionSectionBase>(SectionPtr.Get())
```

<a id="sym-274907"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::OnPaintSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 63 · function

```
int32 UE::Sequencer::FAnimTransitionSectionInterface::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 63–248

```
65 Объявляет — int32 LayerId = Painter.LayerId;
67 Объявляет — UMovieSceneAnimTransitionSectionBase* TransitionSection = GetTransitionSection();
68 Если (!TransitionSection)
70   Возвращает LayerId
73 Объявляет — const TRange<FFrameNumber> SectionRange = TransitionSection->GetRange();
74 Если (SectionRange.IsEmpty() || !SectionRange.HasLowerBound() || !SectionRange.HasUpperBound())
76   Возвращает LayerId
83 Объявляет — const bool bIsInOutlinerMode = Painter.SectionModel && Painter.SectionModel->FindAncestorOfType<FSectionOutlinerModel>().IsValid();
85 Если (bIsInOutlinerMode)
89   Объявляет — const FLinearColor TealBackground(0.08f, 0.22f, 0.25f, 1.0f);
90   Записывает в LayerId значение Painter.PaintSectionBackground(TealBackground)
94 Объявляет — const FVector2D HeaderSize = Painter.HeaderGeometry.GetLocalSize();
95 Объявляет — const float CurveHeight = HeaderSize.Y - 2.0f;
98 Объявляет — const FMovieSceneFloatChannel* BlendChannel = TransitionSection->GetBlendWeightChannel();
101 Объявляет — const FTimeToPixel& TimeToPixel = Painter.GetTimeConverter();
104 Объявляет — const FSlateBrush* CurveBrush = FAppStyle::Get().GetBrush("Sequencer.Timeline.EaseInOut");
105 Объявляет — FSlateResourceHandle ResourceHandle = FSlateApplication::Get().GetRenderer()->GetResourceHandle(*CurveBrush);
106 Объявляет — const FSlateShaderResourceProxy* ResourceProxy = ResourceHandle.GetResourceProxy();
107 Объявляет — FVector2f AtlasOffset = ResourceProxy ? ResourceProxy->StartUV : FVector2f(0.f, 0.f);
108 Объявляет — FVector2f AtlasUVSize = ResourceProxy ? ResourceProxy->SizeUV : FVector2f(1.f, 1.f);
111 Объявляет — TArray<FSlateVertex> Verts;
112 Объявляет — TArray<SlateIndex> Indices;
113 Объявляет — TArray<FVector2D> BorderPoints;
116 Объявляет — const int32 NumSamples = FMath::Max(2, FMath::CeilToInt(HeaderSize.X / 4.0f));
117 Вызывает Verts.Reserve(NumSamples * 2)
118 Вызывает BorderPoints.Reserve(NumSamples)
120 Объявляет — const FFrameNumber StartFrame = SectionRange.GetLowerBoundValue();
121 Объявляет — const FFrameNumber EndFrame = SectionRange.GetUpperBoundValue();
122 Объявляет — const double FrameRange = (EndFrame - StartFrame).Value;
124 Объявляет — const FVector2f HeaderSizeF(HeaderSize);
125 Объявляет — const FVector2f Pos(Painter.HeaderGeometry.GetAbsolutePosition());
126 Объявляет — const FSlateRenderTransform RenderTransform;
129 Объявляет — const FColor FillColor = bIsInOutlinerMode ? FColor(0, 0, 0, 100) : FColor(0, 0, 0, 51);
131 Цикл — for (int32 i = 0; i < NumSamples; ++i)
134   Объявляет — const float Alpha = static_cast<float>(i) / static_cast<float>(NumSamples - 1);
137   Объявляет — const FFrameTime SampleTime = FFrameTime(StartFrame) + FFrameTime::FromDecimal(Alpha * FrameRange);
140   Объявляет — float BlendWeight = Alpha;
141   Если (BlendChannel)
143     Объявляет — float ChannelValue = 0.0f;
144     Вызывает BlendChannel->Evaluate(SampleTime, ChannelValue)
145     Записывает в BlendWeight значение FMath::Clamp(ChannelValue, 0.0f, 1.0f)
149   Объявляет — const float X = Alpha * HeaderSize.X;
153   Объявляет — const float CurveY = 1.0f + (1.0f - BlendWeight) * CurveHeight;
156   Объявляет — const FVector2f UV_Top(Alpha, 0.0f);
157   Объявляет — const FVector2f UV_Curve(Alpha, 0.5f);
160   Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>( RenderTransform, Pos + FVector2f(X, 1.0f) * Painter.HeaderGeometry.Scale, AtlasOffset + UV_Top * AtlasUVSize, FillColor))
167   Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>( RenderTransform, Pos + FVector2f(X, CurveY) * Painter.HeaderGeometry.Scale, AtlasOffset + UV_Curve * AtlasUVSize, FillColor))
174   Вызывает BorderPoints.Add(FVector2D(X, CurveY))
177   Если (Verts.Num() >= 4)
179     Объявляет — const int32 Index0 = Verts.Num() - 4;
180     Объявляет — const int32 Index1 = Verts.Num() - 3;
181     Объявляет — const int32 Index2 = Verts.Num() - 2;
182     Объявляет — const int32 Index3 = Verts.Num() - 1;
185     Вызывает Indices.Add(Index0)
186     Вызывает Indices.Add(Index1)
187     Вызывает Indices.Add(Index2)
189     Вызывает Indices.Add(Index1)
190     Вызывает Indices.Add(Index2)
191     Вызывает Indices.Add(Index3)
196 Если (Indices.Num() > 0)
198   Вызывает FSlateDrawElement::MakeCustomVerts( Painter.DrawElements, LayerId, ResourceHandle, Verts, Indices, nullptr, 0, 0, ESlateDrawEffect::PreMultipliedAlpha)
209 Операция — ++LayerId
212 Если (BorderPoints.Num() >= 2)
214   Объявляет — const FLinearColor BorderColor(0.4f, 0.7f, 0.75f, 0.9f);
215   Вызывает FSlateDrawElement::MakeLines( Painter.DrawElements, LayerId, Painter.HeaderGeometry.ToPaintGeometry(), BorderPoints, ESlateDrawEffect::None, BorderColor, true, // bAntialias 1.5f)
225 Операция — ++LayerId
228 Объявляет — const FName IconStyleName = TransitionSection->GetTransitionIconStyleName();
229 Если (!IconStyleName.IsNone())
231   Объявляет — const FSlateBrush* IconBrush = FAppStyle::Get().GetBrush(IconStyleName);
232   Если (IconBrush && IconBrush->GetResourceName() != NAME_None)
234     Объявляет — const float IconSize = FMath::Min(16.0f, HeaderSize.Y - 4.0f);
235     Объявляет — const FVector2D IconPosition(2.0f, 2.0f);
237     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId, Painter.HeaderGeometry.ToPaintGeometry(FVector2D(IconSize, IconSize), FSlateLayoutTransform(IconPosition)), IconBrush, ESlateDrawEffect::None, FLinearColor::White)
247 Возвращает LayerId + 1
```

<a id="sym-274908"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GenerateSectionLayout

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 250 · function

```
void UE::Sequencer::FAnimTransitionSectionInterface::GenerateSectionLayout(ISectionLayoutBuilder & LayoutBuilder)
```

Передаёт управление ISequencerSection::GenerateSectionLayout с аргументами LayoutBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 250–257

```
256 Вызывает ISequencerSection::GenerateSectionLayout(LayoutBuilder)
```

<a id="sym-274909"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::BuildSectionContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 259 · function

```
void UE::Sequencer::FAnimTransitionSectionInterface::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

AST · строки 259–272

```
261 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("TransitionSection", "Transition"))
263 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChangeTransitionType_Label", "Change Transition Type"), LOCTEXT("ChangeTransitionType_Tooltip", "Change the type of this transition"), FNewMenuDelegate::CreateSP(this, &FAnimTransitionSectionInterface::PopulateChangeTypeMenu), /*bInOpenSubMenuOnClick=*/ false, FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.Transition") )
271 Вызывает MenuBuilder.EndSection()
```

<a id="sym-274910"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::PopulateChangeTypeMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 274 · function

```
void UE::Sequencer::FAnimTransitionSectionInterface::PopulateChangeTypeMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 274–321

```
276 Объявляет — UMovieSceneAnimTransitionSectionBase* TransitionSection = GetTransitionSection();
277 Если (!TransitionSection)
279   Завершает вызов без значения
283 Объявляет — TArray<UClass*> TransitionClasses;
284 Цикл — for (TObjectIterator<UClass> It; It; ++It)
286   Объявляет — UClass* Class = *It;
287   Если (Class->IsChildOf(UMovieSceneAnimTransitionSectionBase::StaticClass()) && !Class->HasAnyClassFlags(CLASS_Abstract) && Class != UMovieSceneAnimTransitionSectionBase::StaticClass())
291     Вызывает TransitionClasses.Add(Class)
296 Вызывает TransitionClasses.Sort([](const UClass& A, const UClass& B) { return A.GetDisplayNameText().CompareTo(B.GetDisplayNameText()) < 0; })
301 Объявляет — UClass* CurrentClass = TransitionSection->GetClass();
303 Перебор — for (UClass* TransitionClass : TransitionClasses)
305   Объявляет — FText DisplayName = TransitionClass->GetDisplayNameText();
306   Объявляет — bool bIsCurrentType = (TransitionClass == CurrentClass);
308   Вызывает MenuBuilder.AddMenuEntry( DisplayName, FText::Format(LOCTEXT("ChangeToType_Tooltip", "Change to {0}"), DisplayName), FSlateIcon(FMovieSceneAnimMixerEditorStyle::Get().GetStyleSetName(), "Tracks.Transition"), FUIAction( FExecuteAction::CreateSP(this, &FAnimTransitionSectionInterface::ChangeTransitionType, TransitionClass), FCanExecuteAction::CreateLambda([bIsCurrentType] { return !bIsCurrentType; }), FIsActionChecked::CreateLambda([bIsCurrentType] { return bIsCurrentType; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-274911"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::PopulateChangeTypeMenu::__anon568731b90102

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 297 · function

```
UE::Sequencer::FAnimTransitionSectionInterface::PopulateChangeTypeMenu::__anon568731b90102(const UClass& A, const UClass& B)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Возвращает A.GetDisplayNameText().CompareTo(B.GetDisplayNameText()) < 0
```

<a id="sym-274912"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::PopulateChangeTypeMenu::__anon568731b90202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 314 · function

```
UE::Sequencer::FAnimTransitionSectionInterface::PopulateChangeTypeMenu::__anon568731b90202
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [bIsCurrentType]
314 Возвращает !bIsCurrentType
```

<a id="sym-274913"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::PopulateChangeTypeMenu::__anon568731b90302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 315 · function

```
UE::Sequencer::FAnimTransitionSectionInterface::PopulateChangeTypeMenu::__anon568731b90302
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — [bIsCurrentType]
315 Возвращает bIsCurrentType
```

<a id="sym-274914"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::BeginResizeSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 323 · function

```
void UE::Sequencer::FAnimTransitionSectionInterface::BeginResizeSection()
```

AST · строки 323–351

```
325 Объявляет — UMovieSceneAnimTransitionSectionBase* TransitionSection = GetTransitionSection();
326 Если (!TransitionSection)
328   Завершает вызов без значения
332 Записывает в InitialTransitionRange значение TransitionSection->GetRange()
334 Если (TransitionSection->FromSection)
336   Записывает в InitialFromRange значение TransitionSection->FromSection->GetRange()
338 Иначе
340   Записывает в InitialFromRange значение TRange<FFrameNumber>::Empty()
343 Если (TransitionSection->ToSection)
345   Записывает в InitialToRange значение TransitionSection->ToSection->GetRange()
347 Иначе
349   Записывает в InitialToRange значение TRange<FFrameNumber>::Empty()
```

<a id="sym-274915"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::ResizeSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 353 · function

```
void UE::Sequencer::FAnimTransitionSectionInterface::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeFrameNumber)
```

AST · строки 353–422

```
355 Объявляет — UMovieSceneAnimTransitionSectionBase* TransitionSection = GetTransitionSection();
356 Если (!TransitionSection)
358   Завершает вызов без значения
361 Если (!TransitionSection->FromSection || !TransitionSection->ToSection)
363   Завершает вызов без значения
367 Объявляет — TRange<FFrameNumber> OldRange = TransitionSection->GetRange();
373 Если (ResizeMode == SSRM_LeadingEdge)
377   Если (TransitionSection->ToSection->IsLocked())
379     Завершает вызов без значения
383   Объявляет — FFrameNumber MinFrame = InitialFromRange.HasLowerBound() ? InitialFromRange.GetLowerBoundValue() : TNumericLimits<int32>::Min();
384   Объявляет — FFrameNumber MaxFrame = TransitionSection->HasEndFrame() ? TransitionSection->GetExclusiveEndFrame() - 1 : TNumericLimits<int32>::Max();
386   Объявляет — FFrameNumber ClampedFrame = FMath::Clamp(ResizeFrameNumber, MinFrame, MaxFrame);
389   Вызывает TransitionSection->ToSection->Modify()
390   Вызывает TransitionSection->ToSection->SetStartFrame(TRangeBound<FFrameNumber>::Inclusive(ClampedFrame))
393   Вызывает TransitionSection->Modify()
394   Вызывает TransitionSection->SetStartFrame(TRangeBound<FFrameNumber>::Inclusive(ClampedFrame))
396 Иначе
400   Если (TransitionSection->FromSection->IsLocked())
402     Завершает вызов без значения
406   Объявляет — FFrameNumber MinFrame = TransitionSection->HasStartFrame() ? TransitionSection->GetInclusiveStartFrame() + 1 : TNumericLimits<int32>::Min();
407   Объявляет — FFrameNumber MaxFrame = InitialToRange.HasUpperBound() ? InitialToRange.GetUpperBoundValue() : TNumericLimits<int32>::Max();
409   Объявляет — FFrameNumber ClampedFrame = FMath::Clamp(ResizeFrameNumber, MinFrame, MaxFrame);
412   Вызывает TransitionSection->FromSection->Modify()
413   Вызывает TransitionSection->FromSection->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive(ClampedFrame))
416   Вызывает TransitionSection->Modify()
417   Вызывает TransitionSection->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive(ClampedFrame))
421 Вызывает TransitionSection->ScaleKeysToRange(OldRange, TransitionSection->GetRange())
```

<a id="sym-274916"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::ChangeTransitionType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.cpp, строка 424 · function

```
void UE::Sequencer::FAnimTransitionSectionInterface::ChangeTransitionType(UClass * NewTransitionClass)
```

AST · строки 424–480

```
426 Объявляет — UMovieSceneAnimTransitionSectionBase* OldTransition = GetTransitionSection();
427 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(TrackPtr.Get());
429 Если (!OldTransition || !MixerTrack || !NewTransitionClass)
431   Завершает вызов без значения
435 Если (OldTransition->GetClass() == NewTransitionClass)
437   Завершает вызов без значения
440 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeTransitionType", "Change Transition Type"));
443 Объявляет — UMovieSceneSection* FromSection = OldTransition->FromSection;
444 Объявляет — UMovieSceneSection* ToSection = OldTransition->ToSection;
445 Объявляет — TRange<FFrameNumber> Range = OldTransition->GetRange();
446 Объявляет — int32 RowIndex = OldTransition->GetRowIndex();
449 Объявляет — const FMovieSceneFloatChannel* OldBlendChannel = OldTransition->GetBlendWeightChannel();
452 Вызывает MixerTrack->Modify()
453 Вызывает MixerTrack->RemoveSection(*OldTransition)
455 Объявляет — UMovieSceneAnimTransitionSectionBase* NewTransition = MixerTrack->CreateTransitionSectionOfType(FromSection, ToSection, NewTransitionClass);
456 Если (!NewTransition)
460   Записывает в SectionPtr значение nullptr
461   Завершает вызов без значения
465 Объявляет — const FMovieSceneFloatChannel* NewBlendChannel = NewTransition->GetBlendWeightChannel();
466 Если (OldBlendChannel && NewBlendChannel)
469   Объявляет — FMovieSceneFloatChannel* MutableNewChannel = const_cast<FMovieSceneFloatChannel*>(NewBlendChannel);
470   Записывает в *MutableNewChannel значение *OldBlendChannel
472 Иначе
475   Вызывает NewTransition->InitializeDefaultCurve()
479 Записывает в SectionPtr значение NewTransition
```

<a id="sym-274917"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::FAnimTransitionSectionInterface

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 27 · prototype

```
UE::Sequencer::FAnimTransitionSectionInterface::FAnimTransitionSectionInterface(UMovieSceneSection & InSection,UMovieSceneTrack & InTrack,FGuid InObjectBinding)
```

[Разбор связанной реализации](symbols-0275.md#sym-274901)

<a id="sym-274918"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GetSectionObject

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 30 · prototype

```
UMovieSceneSection * UE::Sequencer::FAnimTransitionSectionInterface::GetSectionObject()
```

[Разбор связанной реализации](symbols-0275.md#sym-274902)

Комментарий исходника

```
~ ISequencerSection interface
```

<a id="sym-274919"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GetIconBrush

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 31 · prototype

```
const FSlateBrush * UE::Sequencer::FAnimTransitionSectionInterface::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274903)

<a id="sym-274920"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GetSectionTitle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 32 · prototype

```
FText UE::Sequencer::FAnimTransitionSectionInterface::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274904)

<a id="sym-274921"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GetSectionToolTip

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 33 · prototype

```
FText UE::Sequencer::FAnimTransitionSectionInterface::GetSectionToolTip() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274905)

<a id="sym-274922"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::OnPaintSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 34 · prototype

```
int32 UE::Sequencer::FAnimTransitionSectionInterface::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274907)

<a id="sym-274923"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GenerateSectionLayout

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 35 · prototype

```
void UE::Sequencer::FAnimTransitionSectionInterface::GenerateSectionLayout(class ISectionLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-0275.md#sym-274908)

<a id="sym-274924"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::IsReadOnly

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 36 · function

```
bool UE::Sequencer::FAnimTransitionSectionInterface::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-274925"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::BuildSectionContextMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 37 · prototype

```
void UE::Sequencer::FAnimTransitionSectionInterface::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

[Разбор связанной реализации](symbols-0275.md#sym-274909)

<a id="sym-274926"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::BeginResizeSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 40 · prototype

```
void UE::Sequencer::FAnimTransitionSectionInterface::BeginResizeSection()
```

[Разбор связанной реализации](symbols-0275.md#sym-274914)

Комментарий исходника

```
Custom resize behavior: resizing the transition adjusts the from/to sections
```

<a id="sym-274927"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::ResizeSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 41 · prototype

```
void UE::Sequencer::FAnimTransitionSectionInterface::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeFrameNumber)
```

[Разбор связанной реализации](symbols-0275.md#sym-274915)

<a id="sym-274928"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::SectionIsResizable

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 44 · function

```
bool UE::Sequencer::FAnimTransitionSectionInterface::SectionIsResizable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-274929"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::IsDeletable

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 47 · function

```
bool UE::Sequencer::FAnimTransitionSectionInterface::IsDeletable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-274930"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::SupportsOutlinerColumnToggle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 50 · function

```
bool UE::Sequencer::FAnimTransitionSectionInterface::SupportsOutlinerColumnToggle(FName ColumnName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-274931"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::ShouldShowKeyAreaWhenCollapsed

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 53 · function

```
bool UE::Sequencer::FAnimTransitionSectionInterface::ShouldShowKeyAreaWhenCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-274932"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::GetTransitionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 56 · prototype

```
UMovieSceneAnimTransitionSectionBase * UE::Sequencer::FAnimTransitionSectionInterface::GetTransitionSection() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274906)

<a id="sym-274933"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::PopulateChangeTypeMenu

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 59 · prototype

```
void UE::Sequencer::FAnimTransitionSectionInterface::PopulateChangeTypeMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0275.md#sym-274910)

<a id="sym-274934"></a>

## UE::Sequencer::FAnimTransitionSectionInterface::ChangeTransitionType

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimTransitionSectionInterface.h, строка 60 · prototype

```
void UE::Sequencer::FAnimTransitionSectionInterface::ChangeTransitionType(UClass * NewTransitionClass)
```

[Разбор связанной реализации](symbols-0275.md#sym-274916)

<a id="sym-274935"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 36 · prototype

```
IMPLEMENT_HIT_PROXY(HMixerEditModeRootHitProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-274936"></a>

## UE::Sequencer::FOffsetDragState::SnapshotFromDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 43 · function

```
void UE::Sequencer::FOffsetDragState::SnapshotFromDecoration(UMovieSceneRootMotionSettingsDecoration * Decoration,FFrameTime Time)
```

AST · строки 43–57

```
45 Вызывает Reset()
46 Если (!Decoration)
48   Завершает вызов без значения
50 Объявляет — double Val = 0.0;
51 Если (Decoration->Location[0].Evaluate(Time, Val))
51   Записывает в DragStartLocationOffset.X значение Val
52 Если (Decoration->Location[1].Evaluate(Time, Val))
52   Записывает в DragStartLocationOffset.Y значение Val
53 Если (Decoration->Location[2].Evaluate(Time, Val))
53   Записывает в DragStartLocationOffset.Z значение Val
54 Если (Decoration->Rotation[0].Evaluate(Time, Val))
54   Записывает в DragStartRotationOffset.Roll значение Val
55 Если (Decoration->Rotation[1].Evaluate(Time, Val))
55   Записывает в DragStartRotationOffset.Pitch значение Val
56 Если (Decoration->Rotation[2].Evaluate(Time, Val))
56   Записывает в DragStartRotationOffset.Yaw значение Val
```

<a id="sym-274937"></a>

## UE::Sequencer::FOffsetDragState::AccumulateWorldDelta

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 59 · function

```
void UE::Sequencer::FOffsetDragState::AccumulateWorldDelta(const FVector & WorldDrag,const FRotator & WorldRot,const FTransform & ComponentTransform,const FQuat & AccumulatedRotation,bool bWorldSpace)
```

AST · строки 59–72

```
67 Объявляет — FVector LocalDrag = bWorldSpace ? WorldDrag : ComponentTransform.InverseTransformVector(WorldDrag);
69 Записывает в LocalDrag значение AccumulatedRotation.UnrotateVector(LocalDrag)
70 Обновляет AccumulatedLocalDrag операцией += с LocalDrag
71 Обновляет AccumulatedLocalRot операцией += с WorldRot
```

<a id="sym-274938"></a>

## UAnimationMixerTrackEditMode::UAnimationMixerTrackEditMode

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 87 · function

```
UAnimationMixerTrackEditMode::UAnimationMixerTrackEditMode()
```

AST · строки 87–95

```
89 Записывает в Info значение FEditorModeInfo( ModeName, LOCTEXT("ModeName", "Animation Mixer"), FSlateIcon(), false )
```

<a id="sym-274939"></a>

## UAnimationMixerTrackEditMode::Enter

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 97 · function

```
void UAnimationMixerTrackEditMode::Enter()
```

AST · строки 97–119

```
99 Вызывает UBaseLegacyWidgetEdMode::Enter()
101 Вызывает UE::Sequencer::MotionTrailMenu::RegisterMotionPathsToolbarEntry( "LevelEditor.ViewportToolbar.Transform", MixerToolbarOwnerName, "MixerTrails", LOCTEXT("MixerTrailsLabel", "Mixer Trails"), LOCTEXT("MixerTrailsTooltip", "Toggle animation mixer root motion trails"), ETrailCategory::AnimMixer)
113 Вызывает Owner->ActivateMode(USequencerToolsEditMode::ModeName)
117 Записывает в EditorModeIDChangedHandle значение Owner->OnEditorModeIDChanged().AddUObject( this, &UAnimationMixerTrackEditMode::OnEditorModeIDChanged)
```

<a id="sym-274940"></a>

## UAnimationMixerTrackEditMode::SetSequencer

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 121 · function

```
void UAnimationMixerTrackEditMode::SetSequencer(const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 121–141

```
124 Если (TSharedPtr<ISequencer> OldSequencer = WeakSequencer.Pin())
126   Вызывает OldSequencer->GetSelectionChangedSections().Remove(SectionSelectionChangedHandle)
127   Вызывает OldSequencer->OnMovieSceneDataChanged().Remove(MovieSceneDataChangedHandle)
128   Вызывает SectionSelectionChangedHandle.Reset()
129   Вызывает MovieSceneDataChangedHandle.Reset()
132 Записывает в WeakSequencer значение InSequencer
134 Если (InSequencer)
136   Записывает в SectionSelectionChangedHandle значение InSequencer->GetSelectionChangedSections().AddUObject( this, &UAnimationMixerTrackEditMode::OnSequencerSectionSelectionChanged)
138   Записывает в MovieSceneDataChangedHandle значение InSequencer->OnMovieSceneDataChanged().AddUObject( this, &UAnimationMixerTrackEditMode::OnMovieSceneDataChanged)
```

<a id="sym-274941"></a>

## UAnimationMixerTrackEditMode::Exit

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 143 · function

```
void UAnimationMixerTrackEditMode::Exit()
```

AST · строки 143–168

```
145 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
147   Вызывает Sequencer->GetSelectionChangedSections().Remove(SectionSelectionChangedHandle)
148   Вызывает Sequencer->OnMovieSceneDataChanged().Remove(MovieSceneDataChangedHandle)
149   Вызывает SectionSelectionChangedHandle.Reset()
150   Вызывает MovieSceneDataChangedHandle.Reset()
153 Вызывает Owner->OnEditorModeIDChanged().Remove(EditorModeIDChangedHandle)
154 Вызывает EditorModeIDChangedHandle.Reset()
156 Если (bIsTransacting)
158   Если (GEditor)
160     Вызывает GEditor->EndTransaction()
162   Записывает в bIsTransacting значение false
165 Вызывает UE::Sequencer::MotionTrailMenu::UnregisterMotionPathsToolbarEntry(MixerToolbarOwnerName)
167 Вызывает UBaseLegacyWidgetEdMode::Exit()
```

<a id="sym-274942"></a>

## UAnimationMixerTrackEditMode::Tick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 170 · function

```
void UAnimationMixerTrackEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 170–189

```
172 Вызывает UBaseLegacyWidgetEdMode::Tick(ViewportClient, DeltaTime)
176 Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"));
177 Если (LevelEditorModule)
179   Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin();
180   Если (LevelEditor.IsValid())
182     Объявляет — UInteractiveToolManager* ToolManager = LevelEditor->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager;
183     Если (ToolManager->GetActiveTool(EToolSide::Left))
185       Вызывает ToolManager->Tick(DeltaTime)
```

<a id="sym-274943"></a>

## UAnimationMixerTrackEditMode::Render

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 191 · function

```
void UAnimationMixerTrackEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 191–387

```
193 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
194 Если (!Sequencer.IsValid())
196   Завершает вызов без значения
199 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
200 Если (!Sequence)
202   Завершает вызов без значения
205 Объявляет — const UMovieScene* MovieScene = Sequence->GetMovieScene();
206 Если (!MovieScene)
208   Завершает вызов без значения
211 Объявляет — const FLinearColor Colors[5] = { FLinearColor(1.0f, 0.0f, 1.0f, 1.0f), FLinearColor(0.0f, 1.0f, 0.0f, 1.0f), FLinearColor(0.0f, 0.0f, 1.0f, 1.0f), FLinearColor(0.5f, 0.5f, 0.0f, 1.0f), FLinearColor(0.0f, 0.5f, 0.5f, 1.0f) };
219 Объявляет — FQualifiedFrameTime CurrentTime = Sequencer->GetLocalTime();
222 Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
224   Объявляет — TArrayView<TWeakObjectPtr<UObject>> BoundObjects = Sequencer->FindObjectsInCurrentSequence(Binding.GetObjectGuid());
226   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
228     Если (Track->IsEvalDisabled())
230       Переходит к следующей итерации — continue;
233     Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track);
234     Если (!MixerTrack)
236       Переходит к следующей итерации — continue;
239     Перебор — for (TWeakObjectPtr<> WeakBinding : BoundObjects)
241       Объявляет — UObject* BoundObject = WeakBinding.Get();
242       Если (!BoundObject)
244         Переходит к следующей итерации — continue;
247       Объявляет — USkeletalMeshComponent* SkelMeshComp = MovieSceneToolHelpers::AcquireSkeletalMeshFromObject(BoundObject);
248       Если (!SkelMeshComp)
250         Переходит к следующей итерации — continue;
254       Объявляет — FFrameNumber CurrentFrame = CurrentTime.Time.GetFrame();
255       Если (CurrentFrame != LastRenderedFrame)
257         Вызывает InvalidateAllCachedPoses()
258         Записывает в LastRenderedFrame значение CurrentFrame
261       Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
263         Если (!Section || !Section->IsActive())
265           Переходит к следующей итерации — continue;
268         Объявляет — UMovieSceneRootMotionSettingsDecoration* Decoration = Section->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
269         Если (!Decoration)
271           Переходит к следующей итерации — continue;
275         Объявляет — bool bIsSelected = false;
276         Перебор — for (const FMixerSelectedRootData& SelData : SelectedRootData)
278           Если (SelData.Section.Get() == Section)
280             Записывает в bIsSelected значение true
281             Выходит из ближайшего цикла или switch — break;
286         Если (!Decoration->bShowSkeleton && !bIsSelected)
288           Переходит к следующей итерации — continue;
293         Объявляет — FFrameNumber EvalFrame = CurrentFrame;
294         Если (Section->HasStartFrame() && EvalFrame < Section->GetInclusiveStartFrame())
296           Записывает в EvalFrame значение Section->GetInclusiveStartFrame()
298         Иначе
298           Если (Section->HasEndFrame() && EvalFrame > Section->GetExclusiveEndFrame() - 1)
300             Записывает в EvalFrame значение Section->GetExclusiveEndFrame() - 1
303         Если (PDI)
305           Объявляет — FLinearColor SectionColor = FLinearColor(Section->GetColorTint());
307           Объявляет — const float Alpha = SectionColor.A;
308           Записывает в SectionColor.A значение 1.f
310           Объявляет — FLinearColor BoneColor = Colors[GetTypeHash(Section) % UE_ARRAY_COUNT(Colors)] * (1.f - Alpha) + SectionColor * Alpha;
312           Объявляет — FCachedSectionPose& CachedPose = GetOrEvaluateSectionPose( Section, MixerTrack, SkelMeshComp, EvalFrame);
315           Объявляет — FVector RootLocation = CachedPose.RootBoneLocation;
319           Если (bIsSelected)
321             Вызывает CurrentRootTransform.SetLocation(RootLocation)
324           Если (Decoration->bShowSkeleton)
327             Объявляет — const USkeletalMesh* SkelMesh = SkelMeshComp->GetSkeletalMeshAsset();
328             Если (SkelMesh && CachedPose.WorldBoneTransforms.Num() > 0 && CachedPose.ParentBoneIndices.Num() > 0)
330               Объявляет — const int32 NumBones = CachedPose.WorldBoneTransforms.Num();
332               Объявляет — FSkelDebugDrawConfig DrawConfig;
333               Записывает в DrawConfig.BoneDrawMode значение EBoneDrawMode::All
334               Записывает в DrawConfig.BoneDrawSize значение 1.f
335               Записывает в DrawConfig.bAddHitProxy значение false
336               Записывает в DrawConfig.bForceDraw значение true
337               Записывает в DrawConfig.DefaultBoneColor значение BoneColor
338               Записывает в DrawConfig.AffectedBoneColor значение BoneColor
339               Записывает в DrawConfig.SelectedBoneColor значение BoneColor
340               Записывает в DrawConfig.ParentOfSelectedBoneColor значение BoneColor
342               Объявляет — TArray<uint16> RequiredBones;
343               Вызывает RequiredBones.Reserve(NumBones)
344               Объявляет — TArray<FLinearColor> BoneColours;
345               Вызывает BoneColours.Reserve(NumBones)
346               Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
348                 Вызывает RequiredBones.Add(static_cast<uint16>(BoneIdx))
349                 Вызывает BoneColours.Add(BoneColor)
352               Вызывает SkeletalDebugRendering::DrawBones( PDI, SkelMeshComp->GetComponentLocation(), RequiredBones, SkelMesh->GetRefSkeleton(), CachedPose.WorldBoneTransforms, TArray<int32>(), BoneColours, TArray<TRefCountPtr<HHitProxy>>(), DrawConfig )
367             Объявляет — FLinearColor RootColor = (BoneColor + FLinearColor::White) * 0.5f;
368             Записывает в RootColor.A значение 1.0f
370             Если (PDI->IsHitTesting())
372               Вызывает PDI->SetHitProxy(new HMixerEditModeRootHitProxy(Section, SkelMeshComp))
374             Вызывает PDI->DrawPoint(RootLocation, RootColor, 18.f, SDPG_Foreground)
375             Если (PDI->IsHitTesting())
377               Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-274944"></a>

## UAnimationMixerTrackEditMode::HandleClick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 389 · function

```
bool UAnimationMixerTrackEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 389–458

```
391 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
392 Если (!Sequencer.IsValid())
394   Возвращает false
397 Объявляет — const bool bShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
398 Объявляет — const bool bCtrlDown = FSlateApplication::Get().GetModifierKeys().IsControlDown();
400 Если (HitProxy && HitProxy->IsA(HMixerEditModeRootHitProxy::StaticGetType()))
402   Объявляет — HMixerEditModeRootHitProxy* Proxy = static_cast<HMixerEditModeRootHitProxy*>(HitProxy);
404   Объявляет — UMovieSceneSection* Section = Proxy->Section.Get();
405   Объявляет — USkeletalMeshComponent* Comp = Proxy->SkelMeshComp.Get();
407   Если (Section && Comp)
409     Объявляет — FMixerSelectedRootData RootData;
410     Записывает в RootData.Section значение Section
411     Записывает в RootData.MeshComp значение Comp
412     Записывает в RootData.Decoration значение Section->FindDecoration<UMovieSceneRootMotionSettingsDecoration>()
414     Если (bCtrlDown)
417       Объявляет — int32 ExistingIdx = SelectedRootData.IndexOfByPredicate([&RootData](const FMixerSelectedRootData& ExistingData) { return ExistingData == RootData; });
418       Если (ExistingIdx != INDEX_NONE)
420         Вызывает SelectedRootData.RemoveAt(ExistingIdx)
422       Иначе
424         Вызывает SelectedRootData.Add(RootData)
427     Иначе
427       Если (bShiftDown)
430         Если (!SelectedRootData.Contains(RootData))
432           Вызывает SelectedRootData.Add(RootData)
435       Иначе
438         Вызывает SelectedRootData.Empty()
439         Вызывает SelectedRootData.Add(RootData)
441         Если (GEditor)
443           Вызывает GEditor->Exec(GetWorld(), TEXT("SELECT NONE"))
448 Иначе
451   Если (!bShiftDown && !bCtrlDown)
453     Вызывает SelectedRootData.Empty()
457 Возвращает false
```

<a id="sym-274945"></a>

## UAnimationMixerTrackEditMode::HandleClick::__anond02387e80202

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 417 · function

```
UAnimationMixerTrackEditMode::HandleClick::__anond02387e80202(const FMixerSelectedRootData& ExistingData)
```

Лямбда AST · строки 417–417

```
417 Захват лямбды — [&RootData]
417 Возвращает ExistingData == RootData
```

<a id="sym-274946"></a>

## UAnimationMixerTrackEditMode::SelectNone

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 460 · function

```
void UAnimationMixerTrackEditMode::SelectNone()
```

AST · строки 460–464

```
462 Вызывает SelectedRootData.Empty()
463 Вызывает UBaseLegacyWidgetEdMode::SelectNone()
```

<a id="sym-274947"></a>

## UAnimationMixerTrackEditMode::IsSomethingSelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 466 · function

```
bool UAnimationMixerTrackEditMode::IsSomethingSelected() const
```

AST · строки 466–469

```
468 Возвращает SelectedRootData.Num() > 0
```

<a id="sym-274948"></a>

## UAnimationMixerTrackEditMode::IsTrailKeySelected

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 471 · function

```
bool UAnimationMixerTrackEditMode::IsTrailKeySelected() const
```

AST · строки 471–475

```
473 Объявляет — TSharedPtr<FAnimMixerTrailHierarchy> Hierarchy = WeakTrailHierarchy.Pin();
474 Возвращает Hierarchy && Hierarchy->IsAnythingSelected()
```

<a id="sym-274949"></a>

## UAnimationMixerTrackEditMode::UsesTransformWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 477 · function

```
bool UAnimationMixerTrackEditMode::UsesTransformWidget() const
```

AST · строки 477–480

```
479 Возвращает IsSomethingSelected() && !IsTrailKeySelected()
```

<a id="sym-274950"></a>

## UAnimationMixerTrackEditMode::UsesTransformWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 482 · function

```
bool UAnimationMixerTrackEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 482–485

```
484 Возвращает IsSomethingSelected() && !IsTrailKeySelected()
```

<a id="sym-274951"></a>

## UAnimationMixerTrackEditMode::GetWidgetLocation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 487 · function

```
FVector UAnimationMixerTrackEditMode::GetWidgetLocation() const
```

AST · строки 487–501

```
489 Если (IsSomethingSelected() && WeakSequencer.IsValid())
491   Объявляет — FQualifiedFrameTime CurrentTime = WeakSequencer.Pin()->GetLocalTime();
492   Перебор — for (const FMixerSelectedRootData& Data : SelectedRootData)
494     Если (Data.Section.IsValid() && Data.Section->GetRange().Contains(CurrentTime.Time.GetFrame()))
496       Возвращает CurrentRootTransform.GetLocation()
500 Возвращает UBaseLegacyWidgetEdMode::GetWidgetLocation()
```

<a id="sym-274952"></a>

## UAnimationMixerTrackEditMode::ShouldDrawWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 503 · function

```
bool UAnimationMixerTrackEditMode::ShouldDrawWidget() const
```

AST · строки 503–506

```
505 Возвращает IsSomethingSelected() && !IsTrailKeySelected()
```

<a id="sym-274953"></a>

## UAnimationMixerTrackEditMode::GetWidgetAxisToDraw

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 508 · function

```
EAxisList::Type UAnimationMixerTrackEditMode::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 508–517

```
512 Если (IsSomethingSelected() && !IsTrailKeySelected())
514   Возвращает EAxisList::All
516 Возвращает EAxisList::None
```

<a id="sym-274954"></a>

## UAnimationMixerTrackEditMode::GetCustomDrawingCoordinateSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 519 · function

```
bool UAnimationMixerTrackEditMode::GetCustomDrawingCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

AST · строки 519–527

```
521 Если (IsSomethingSelected())
523   Записывает в OutMatrix значение CurrentRootTransform.ToMatrixNoScale().RemoveTranslation()
524   Возвращает true
526 Возвращает false
```

<a id="sym-274955"></a>

## UAnimationMixerTrackEditMode::GetCustomInputCoordinateSystem

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 529 · function

```
bool UAnimationMixerTrackEditMode::GetCustomInputCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

Возвращает результат GetCustomDrawingCoordinateSystem с аргументами OutMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает GetCustomDrawingCoordinateSystem(OutMatrix, InData)
```

<a id="sym-274956"></a>

## UAnimationMixerTrackEditMode::IsCompatibleWith

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 534 · function

```
bool UAnimationMixerTrackEditMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 534–537

```
536 Возвращает true
```

<a id="sym-274957"></a>

## UAnimationMixerTrackEditMode::BeginDragInternal

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 539 · function

```
bool UAnimationMixerTrackEditMode::BeginDragInternal()
```

AST · строки 539–561

```
541 Если (bIsTransacting)
543   Возвращает false
546 Записывает в bIsTransacting значение IsSomethingSelected()
547 Записывает в bManipulatorMadeChange значение false
548 Если (bIsTransacting)
550   Вызывает DragState.Reset()
551   Если (SelectedRootData.Num() > 0 && SelectedRootData[0].Decoration.IsValid())
553     Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
554     Если (Sequencer.IsValid())
556       Вызывает DragState.SnapshotFromDecoration(SelectedRootData[0].Decoration.Get(), Sequencer->GetLocalTime().Time)
560 Возвращает bIsTransacting
```

<a id="sym-274958"></a>

## UAnimationMixerTrackEditMode::EndDragInternal

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 563 · function

```
bool UAnimationMixerTrackEditMode::EndDragInternal()
```

AST · строки 563–584

```
565 Если (bIsTransacting)
567   Если (bManipulatorMadeChange)
569     Записывает в bManipulatorMadeChange значение false
570     Вызывает GEditor->EndTransaction()
572     Вызывает InvalidateOffsetCacheForSelection()
574     Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
576       Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
579   Записывает в bIsTransacting значение false
580   Возвращает true
582 Записывает в bManipulatorMadeChange значение false
583 Возвращает false
```

<a id="sym-274959"></a>

## UAnimationMixerTrackEditMode::InvalidateOffsetCacheForSelection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 586 · function

```
void UAnimationMixerTrackEditMode::InvalidateOffsetCacheForSelection()
```

AST · строки 586–601

```
588 Объявляет — TSet<UMovieSceneAnimationMixerTrack*> InvalidatedTracks;
589 Перебор — for (const FMixerSelectedRootData& Data : SelectedRootData)
591   Если (UMovieSceneAnimationMixerTrack* MixerTrack = Data.Section.IsValid() ? Data.Section->GetTypedOuter<UMovieSceneAnimationMixerTrack>() : nullptr)
593     Объявляет — bool bAlreadyInSet = false;
594     Вызывает InvalidatedTracks.Add(MixerTrack, &bAlreadyInSet)
595     Если (!bAlreadyInSet)
597       Вызывает MixerTrack->InvalidateAccumulatedOffsetCache()
```

<a id="sym-274960"></a>

## UAnimationMixerTrackEditMode::StartTracking

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 603 · function

```
bool UAnimationMixerTrackEditMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Возвращает результат BeginDragInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает BeginDragInternal()
```

<a id="sym-274961"></a>

## UAnimationMixerTrackEditMode::EndTracking

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 608 · function

```
bool UAnimationMixerTrackEditMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Возвращает результат EndDragInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–611

```
610 Возвращает EndDragInternal()
```

<a id="sym-274962"></a>

## UAnimationMixerTrackEditMode::BeginTransform

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 613 · function

```
bool UAnimationMixerTrackEditMode::BeginTransform(const FGizmoState & InState)
```

Возвращает результат BeginDragInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает BeginDragInternal()
```

<a id="sym-274963"></a>

## UAnimationMixerTrackEditMode::EndTransform

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 618 · function

```
bool UAnimationMixerTrackEditMode::EndTransform(const FGizmoState & InState)
```

Возвращает результат EndDragInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает EndDragInternal()
```

<a id="sym-274964"></a>

## UAnimationMixerTrackEditMode::InputDelta

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 623 · function

```
bool UAnimationMixerTrackEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 623–697

```
625 Объявляет — const bool bCtrlDown = InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl);
626 Объявляет — const bool bShiftDown = InViewport->KeyState(EKeys::LeftShift) || InViewport->KeyState(EKeys::RightShift);
627 Объявляет — const bool bAltDown = InViewport->KeyState(EKeys::LeftAlt) || InViewport->KeyState(EKeys::RightAlt);
628 Объявляет — const bool bMouseButtonDown = InViewport->KeyState(EKeys::LeftMouseButton);
630 Объявляет — const UE::Widget::EWidgetMode WidgetMode = InViewportClient->GetWidgetMode();
631 Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
633 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
634 Если (bIsTransacting && Sequencer && bMouseButtonDown && !bCtrlDown && !bShiftDown && !bAltDown && CurrentAxis != EAxisList::None)
636   Объявляет — const bool bDoRotation = !InRot.IsZero() && (WidgetMode == UE::Widget::WM_Rotate || WidgetMode == UE::Widget::WM_TranslateRotateZ);
637   Объявляет — const bool bDoTranslation = !InDrag.IsZero() && (WidgetMode == UE::Widget::WM_Translate || WidgetMode == UE::Widget::WM_TranslateRotateZ);
640   Объявляет — const bool bShouldAutoKey = true;
642   Если (bDoRotation || bDoTranslation)
644     Перебор — for (const FMixerSelectedRootData& Data : SelectedRootData)
646       Если (!Data.Section.IsValid() || !Data.Decoration.IsValid())
648         Переходит к следующей итерации — continue;
651       Объявляет — FTransform ComponentTransform = Data.MeshComp.IsValid() ? Data.MeshComp->GetComponentTransform() : FTransform::Identity;
657       Объявляет — const bool bWorldSpace = (EMovieSceneRootMotionSpace)Data.Decoration->RootMotionSpace.GetDefault().Get( (uint8)EMovieSceneRootMotionSpace::AnimationSpace) == EMovieSceneRootMotionSpace::WorldSpace;
660       Объявляет — const FQuat AccumulatedRotation = GetCachedAnimSpaceAccumulatedRotation(Data.Section.Get());
662       Вызывает DragState.AccumulateWorldDelta( bDoTranslation ? InDrag : FVector::ZeroVector, bDoRotation ? InRot : FRotator::ZeroRotator, ComponentTransform, AccumulatedRotation, bWorldSpace)
669       Если (!bManipulatorMadeChange)
671         Записывает в bManipulatorMadeChange значение true
672         Вызывает GEditor->BeginTransaction(LOCTEXT("MoveMixerRootTransaction", "Move Mixer Root Control"))
675       Вызывает KeyOffsetChannels( Data.Decoration.Get(), DragState.GetCurrentLocationOffset(), DragState.GetCurrentRotationOffset(), Sequencer->GetLocalTime().Time.GetFrame(), bShouldAutoKey)
683     Вызывает InvalidateOffsetCacheForSelection()
686     Если (TSharedPtr<FAnimMixerTrailHierarchy> Hierarchy = WeakTrailHierarchy.Pin())
688       Вызывает Hierarchy->RequestRebakeAll()
691     Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
692     Вызывает InvalidateAllCachedPoses()
693     Возвращает true
696 Возвращает false
```

<a id="sym-274965"></a>

## UAnimationMixerTrackEditMode::FindSkelMeshForSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 699 · function

```
USkeletalMeshComponent * UAnimationMixerTrackEditMode::FindSkelMeshForSection(UMovieSceneSection * Section) const
```

AST · строки 699–748

```
701 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
702 Если (!Sequencer || !Section)
704   Возвращает nullptr
707 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
708 Если (!Sequence)
710   Возвращает nullptr
713 Объявляет — const UMovieScene* MovieScene = Sequence->GetMovieScene();
714 Если (!MovieScene)
716   Возвращает nullptr
719 Объявляет — UMovieSceneTrack* OwnerTrack = Section->GetTypedOuter<UMovieSceneTrack>();
720 Если (!OwnerTrack)
722   Возвращает nullptr
725 Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
727   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
729     Если (Track == OwnerTrack)
731       Объявляет — TArrayView<TWeakObjectPtr<UObject>> BoundObjects = Sequencer->FindObjectsInCurrentSequence(Binding.GetObjectGuid());
732       Перебор — for (TWeakObjectPtr<> WeakObj : BoundObjects)
734         Если (UObject* Obj = WeakObj.Get())
736           Если (USkeletalMeshComponent* SkelMesh = MovieSceneToolHelpers::AcquireSkeletalMeshFromObject(Obj))
738             Возвращает SkelMesh
742       Возвращает nullptr
747 Возвращает nullptr
```

<a id="sym-274966"></a>

## UAnimationMixerTrackEditMode::OnSequencerSectionSelectionChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 750 · function

```
void UAnimationMixerTrackEditMode::OnSequencerSectionSelectionChanged(TArray<UMovieSceneSection * > SelectedSections)
```

AST · строки 750–798

```
752 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
753 Если (!Sequencer)
755   Завершает вызов без значения
759 Объявляет — TArray<FMixerSelectedRootData> NewSelection;
760 Перебор — for (UMovieSceneSection* Section : SelectedSections)
762   Если (!Section || !Section->IsActive())
764     Переходит к следующей итерации — continue;
767   Объявляет — UMovieSceneRootMotionSettingsDecoration* Decoration = Section->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
768   Если (!Decoration)
770     Переходит к следующей итерации — continue;
773   Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Section->GetTypedOuter<UMovieSceneAnimationMixerTrack>();
774   Если (!MixerTrack)
776     Переходит к следующей итерации — continue;
779   Объявляет — USkeletalMeshComponent* SkelMesh = FindSkelMeshForSection(Section);
780   Если (!SkelMesh)
782     Переходит к следующей итерации — continue;
785   Объявляет — FMixerSelectedRootData RootData;
786   Записывает в RootData.Section значение Section
787   Записывает в RootData.MeshComp значение SkelMesh
788   Записывает в RootData.Decoration значение Decoration
789   Вызывает NewSelection.Add(MoveTemp(RootData))
792 Записывает в SelectedRootData значение MoveTemp(NewSelection)
794 Если (SelectedRootData.Num() > 0)
796   Вызывает EnsureWidgetPriority()
```

<a id="sym-274967"></a>

## UAnimationMixerTrackEditMode::KeyOffsetChannels

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 800 · function

```
void UAnimationMixerTrackEditMode::KeyOffsetChannels(UMovieSceneRootMotionSettingsDecoration * Decoration,const FVector & LocationOffset,const FRotator & RotationOffset,FFrameNumber KeyTime,const bool bShouldAutoKey)
```

AST · строки 800–850

```
807 Если (!Decoration)
809   Завершает вызов без значения
812 Вызывает Decoration->Modify()
814 Объявляет — auto SetKey = [KeyTime, bShouldAutoKey](FMovieSceneDoubleChannel& Channel, double Value) { TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = Channel.GetData(); int32 ExistingIndex = ChannelData.FindKey(KeyTime); if (ExistingIndex != INDEX_NONE) { // Always edit an existing key at the playhead - the user is directly adjusting that key's value. ChannelData.GetValues()[ExistingIndex].Value = Value; } else if (bShouldAutoKey && ChannelData.GetTimes().Num() > 0) { FMovieSceneDoubleValue KeyValue(Value); KeyValue.InterpMode = RCIM_Cubic; KeyValue.TangentMode = RCTM_Auto; ChannelData.AddKey(KeyTime, KeyValue); Channel.AutoSetTangents(); } else { Channel.SetDefault(Value); } };
837 Вызывает SetKey(Decoration->Location[0], LocationOffset.X)
838 Вызывает SetKey(Decoration->Location[1], LocationOffset.Y)
839 Вызывает SetKey(Decoration->Location[2], LocationOffset.Z)
840 Вызывает SetKey(Decoration->Rotation[0], RotationOffset.Roll)
841 Вызывает SetKey(Decoration->Rotation[1], RotationOffset.Pitch)
842 Вызывает SetKey(Decoration->Rotation[2], RotationOffset.Yaw)
846 Если (Decoration->GetRootTransformMode() == EMovieSceneRootMotionTransformMode::Asset)
848   Вызывает Decoration->TransformMode.SetDefault((uint8)EMovieSceneRootMotionTransformMode::Offset)
```

<a id="sym-274968"></a>

## UAnimationMixerTrackEditMode::KeyOffsetChannels::__anond02387e80302

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 815 · function

```
UAnimationMixerTrackEditMode::KeyOffsetChannels::__anond02387e80302(FMovieSceneDoubleChannel& Channel, double Value)
```

Лямбда AST · строки 815–835

```
814 Захват лямбды — [KeyTime, bShouldAutoKey]
816 Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = Channel.GetData();
817 Объявляет — int32 ExistingIndex = ChannelData.FindKey(KeyTime);
818 Если (ExistingIndex != INDEX_NONE)
821   Записывает в ChannelData.GetValues()[ExistingIndex].Value значение Value
823 Иначе
823   Если (bShouldAutoKey && ChannelData.GetTimes().Num() > 0)
825     Объявляет — FMovieSceneDoubleValue KeyValue(Value);
826     Записывает в KeyValue.InterpMode значение RCIM_Cubic
827     Записывает в KeyValue.TangentMode значение RCTM_Auto
828     Вызывает ChannelData.AddKey(KeyTime, KeyValue)
829     Вызывает Channel.AutoSetTangents()
831   Иначе
833     Вызывает Channel.SetDefault(Value)
```

<a id="sym-274969"></a>

## UAnimationMixerTrackEditMode::GetCachedAnimSpaceAccumulatedRotation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 852 · function

```
FQuat UAnimationMixerTrackEditMode::GetCachedAnimSpaceAccumulatedRotation(UMovieSceneSection * Section) const
```

AST · строки 852–859

```
854 Если (const FCachedSectionPose* Cached = CachedSectionPoses.Find(FObjectKey(Section)))
856   Возвращает Cached->AnimSpaceAccumulatedTransform.GetRotation()
858 Возвращает FQuat::Identity
```

<a id="sym-274970"></a>

## UAnimationMixerTrackEditMode::GetOrEvaluateSectionPose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 861 · function

```
UAnimationMixerTrackEditMode::FCachedSectionPose & UAnimationMixerTrackEditMode::GetOrEvaluateSectionPose(UMovieSceneSection * Section,UMovieSceneAnimationMixerTrack * MixerTrack,USkeletalMeshComponent * SkelMeshComp,FFrameNumber CurrentFrame)
```

Границы Ctags · строки 861–1004

```
867 Объявляет — FObjectKey SectionKey(Section);
868 Объявляет — FCachedSectionPose* Existing = CachedSectionPoses.Find(SectionKey);
873 Если (Existing && Existing->CachedAtFrame == CurrentFrame && Existing->RefPoseHandle.IsValid())
875   Возвращает *Existing
879 Объявляет — FCachedSectionPose& CachedPose = CachedSectionPoses.FindOrAdd(SectionKey);
880 Записывает в CachedPose.CachedAtFrame значение CurrentFrame
881 Вызывает CachedPose.WorldBoneTransforms.Reset()
882 Записывает в CachedPose.RootBoneLocation значение SkelMeshComp->GetComponentLocation()
883 Записывает в CachedPose.Pose значение UE::UAF::FLODPoseHeap()
884 Записывает в CachedPose.RefPoseHandle значение UE::UAF::FDataHandle()
886 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
887 Если (!Sequencer.IsValid())
889   Возвращает CachedPose
892 Объявляет — UMovieSceneEntitySystemLinker* Linker = Sequencer->GetEvaluationTemplate().GetEntitySystemLinker();
893 Если (!Linker)
895   Возвращает CachedPose
898 Объявляет — UE::MovieScene::FRootInstanceHandle RootHandle = Sequencer->GetEvaluationTemplate().GetRootInstanceHandle();
900 Объявляет — using namespace UE::MovieScene::AnimMixerBakeEvaluation;
902 Объявляет — FBakeFilter SoloFilter;
903 Вызывает SoloFilter.IncludeOnlySections.Add(FObjectKey(Section))
910 Объявляет — UE::UAF::FDataHandle RefPoseHandle = UE::UAF::FDataRegistry::Get()->GetOrGenerateReferencePose(SkelMeshComp);
913 Объявляет — FBakeResult PoseResult = EvaluateAtTime(Linker, RootHandle, MixerTrack, FFrameTime(CurrentFrame), SoloFilter);
915 Если (!PoseResult.IsValid())
917   Возвращает CachedPose
920 Записывает в CachedPose.RootMotionTransform значение PoseResult.RootMotionTransform
921 Записывает в CachedPose.AnimSpaceAccumulatedTransform значение PoseResult.AnimSpaceAccumulatedTransform
922 Записывает в CachedPose.Pose значение MoveTemp(PoseResult.Pose)
923 Записывает в CachedPose.RefPoseHandle значение MoveTemp(RefPoseHandle)
929 Объявляет — const int32 NumBones = CachedPose.Pose.LocalTransformsView.Num();
930 Если (NumBones > 0)
936   Объявляет — const FTransform ComponentTransform = CachedPose.RootMotionTransform;
943   Объявляет — FTransform RenderedRootTransform = FTransform::Identity;
944   Объявляет — bool bUseRenderedRoot = false;
945   Если (UMovieSceneAnimMixerSystem* AnimMixerSystem = Linker->FindSystem<UMovieSceneAnimMixerSystem>())
947     Если (TSharedPtr<FMovieSceneMixerRootMotionComponentData> RootMotionData = AnimMixerSystem->FindRootMotion(FObjectKey(SkelMeshComp)))
950       Если (RootMotionData->bComponentSpaceRoot)
952         Записывает в RenderedRootTransform значение RootMotionData->ConvertWorldSpaceRootToComponentSpace(CachedPose.RootMotionTransform) * SkelMeshComp->GetComponentTransform()
955         Записывает в bUseRenderedRoot значение true
960   Объявляет — const TArrayView<const FBoneIndexType> ParentMap = CachedPose.RefPoseHandle.GetRef<UE::UAF::FReferencePose>() .GetLODBoneIndexToParentLODBoneIndexMap(CachedPose.Pose.LODLevel);
964   Вызывает CachedPose.ParentBoneIndices.SetNum(NumBones)
965   Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
967     Если (ParentMap.IsValidIndex(BoneIdx))
969       Объявляет — FBoneIndexType Parent = ParentMap[BoneIdx];
970       Записывает в CachedPose.ParentBoneIndices[BoneIdx] значение (Parent != INVALID_BONE_INDEX) ? (int32)Parent : INDEX_NONE
972     Иначе
974       Записывает в CachedPose.ParentBoneIndices[BoneIdx] значение INDEX_NONE
978   Вызывает CachedPose.WorldBoneTransforms.SetNum(NumBones)
980   Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
982     Объявляет — int32 ParentIdx = CachedPose.ParentBoneIndices[BoneIdx];
983     Объявляет — FTransform LocalTransform = (FTransform)CachedPose.Pose.LocalTransformsView[BoneIdx];
984     Вызывает LocalTransform.NormalizeRotation()
986     Если (ParentIdx == INDEX_NONE)
988       Записывает в CachedPose.WorldBoneTransforms[BoneIdx] значение bUseRenderedRoot ? RenderedRootTransform : LocalTransform * ComponentTransform
990     Иначе
990       Если (ParentIdx < NumBones)
992         Записывает в CachedPose.WorldBoneTransforms[BoneIdx] значение LocalTransform * CachedPose.WorldBoneTransforms[ParentIdx]
994       Иначе
996         Записывает в CachedPose.WorldBoneTransforms[BoneIdx] значение ComponentTransform
1000   Записывает в CachedPose.RootBoneLocation значение CachedPose.WorldBoneTransforms[0].GetLocation()
1003 Возвращает CachedPose
```

<a id="sym-274971"></a>

## UAnimationMixerTrackEditMode::InvalidateAllCachedPoses

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 1006 · function

```
void UAnimationMixerTrackEditMode::InvalidateAllCachedPoses()
```

Передаёт управление CachedSectionPoses.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1006–1009

```
1008 Вызывает CachedSectionPoses.Reset()
```

<a id="sym-274972"></a>

## UAnimationMixerTrackEditMode::OnMovieSceneDataChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 1011 · function

```
void UAnimationMixerTrackEditMode::OnMovieSceneDataChanged(EMovieSceneDataChangeType DataChangeType)
```

Передаёт управление InvalidateAllCachedPoses без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1011–1014

```
1013 Вызывает InvalidateAllCachedPoses()
```

<a id="sym-274973"></a>

## UAnimationMixerTrackEditMode::OnEditorModeIDChanged

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 1016 · function

```
void UAnimationMixerTrackEditMode::OnEditorModeIDChanged(const FEditorModeID & ModeID,bool bIsEnteringMode)
```

AST · строки 1016–1024

```
1018 Если (bReorderingSelf || !bIsEnteringMode || ModeID == ModeName || SelectedRootData.Num() == 0)
1020   Завершает вызов без значения
1023 Вызывает EnsureWidgetPriority()
```

<a id="sym-274974"></a>

## UAnimationMixerTrackEditMode::EnsureWidgetPriority

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.cpp, строка 1026 · function

```
void UAnimationMixerTrackEditMode::EnsureWidgetPriority()
```

AST · строки 1026–1034

```
1028 Объявляет — TGuardValue<bool> Guard(bReorderingSelf, true);
1032 Вызывает Owner->DeactivateMode(ModeName)
1033 Вызывает Owner->ActivateMode(ModeName)
```

<a id="sym-274975"></a>

## HMixerEditModeRootHitProxy::DECLARE_HIT_PROXY

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 27 · prototype

```
HMixerEditModeRootHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-274976"></a>

## HMixerEditModeRootHitProxy::HMixerEditModeRootHitProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 32 · function

```
HMixerEditModeRootHitProxy::HMixerEditModeRootHitProxy(UMovieSceneSection * InSection,USkeletalMeshComponent * InComp)
```

AST · строки 32–36

```
33 Инициализирует — : HHitProxy(HPP_Foreground) , Section(InSection) , SkelMeshComp(InComp)
36 Пустое тело функции.
```

<a id="sym-274977"></a>

## UE::Sequencer::FOffsetDragState::Reset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 53 · function

```
void UE::Sequencer::FOffsetDragState::Reset()
```

AST · строки 53–59

```
55 Записывает в DragStartLocationOffset значение FVector::ZeroVector
56 Записывает в DragStartRotationOffset значение FRotator::ZeroRotator
57 Записывает в AccumulatedLocalDrag значение FVector::ZeroVector
58 Записывает в AccumulatedLocalRot значение FRotator::ZeroRotator
```

<a id="sym-274978"></a>

## UE::Sequencer::FOffsetDragState::SnapshotFromDecoration

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 62 · prototype

```
void UE::Sequencer::FOffsetDragState::SnapshotFromDecoration(UMovieSceneRootMotionSettingsDecoration * Decoration,FFrameTime Time)
```

[Разбор связанной реализации](symbols-0275.md#sym-274936)

Комментарий исходника

```
Snapshot the current offset channel values at a given time
```

<a id="sym-274979"></a>

## UE::Sequencer::FOffsetDragState::AccumulateWorldDelta

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 68 · prototype

```
void UE::Sequencer::FOffsetDragState::AccumulateWorldDelta(const FVector & WorldDrag,const FRotator & WorldRot,const FTransform & ComponentTransform,const FQuat & AccumulatedRotation,bool bWorldSpace)
```

[Разбор связанной реализации](symbols-0275.md#sym-274937)

Комментарий исходника

```
Accumulate a world-space gizmo delta into the running offset, undoing what the evaluator
applies to the offset on its way to world space: the mesh component transform, scale
included, in animation space only, then the accumulated/initial-root rotation the offset
is keyed relative to. Rotation is authored in world axes for both spaces.
```

<a id="sym-274980"></a>

## UE::Sequencer::FOffsetDragState::GetCurrentLocationOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 70 · function

```
FVector UE::Sequencer::FOffsetDragState::GetCurrentLocationOffset() const
```

AST · строки 70–70

```
70 Возвращает DragStartLocationOffset + AccumulatedLocalDrag
```

<a id="sym-274981"></a>

## UE::Sequencer::FOffsetDragState::GetCurrentRotationOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 71 · function

```
FRotator UE::Sequencer::FOffsetDragState::GetCurrentRotationOffset() const
```

AST · строки 71–71

```
71 Возвращает DragStartRotationOffset + AccumulatedLocalRot
```

<a id="sym-274982"></a>

## UE::Sequencer::FMixerSelectedRootData::operator ==

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 81 · function

```
bool UE::Sequencer::FMixerSelectedRootData::operator ==(const FMixerSelectedRootData & Other) const
```

AST · строки 81–84

```
83 Возвращает Section == Other.Section && MeshComp == Other.MeshComp
```

<a id="sym-274983"></a>

## UAnimationMixerTrackEditMode::UAnimationMixerTrackEditMode

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 98 · prototype

```
UAnimationMixerTrackEditMode::UAnimationMixerTrackEditMode()
```

[Разбор связанной реализации](symbols-0275.md#sym-274938)

<a id="sym-274984"></a>

## UAnimationMixerTrackEditMode::Enter

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 101 · prototype

```
void UAnimationMixerTrackEditMode::Enter()
```

[Разбор связанной реализации](symbols-0275.md#sym-274939)

Комментарий исходника

```
UEdMode interface
```

<a id="sym-274985"></a>

## UAnimationMixerTrackEditMode::Exit

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 102 · prototype

```
void UAnimationMixerTrackEditMode::Exit()
```

[Разбор связанной реализации](symbols-0275.md#sym-274941)

<a id="sym-274986"></a>

## UAnimationMixerTrackEditMode::IsCompatibleWith

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 103 · prototype

```
bool UAnimationMixerTrackEditMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274956)

<a id="sym-274987"></a>

## UAnimationMixerTrackEditMode::SelectNone

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 104 · prototype

```
void UAnimationMixerTrackEditMode::SelectNone()
```

[Разбор связанной реализации](symbols-0275.md#sym-274946)

<a id="sym-274988"></a>

## UAnimationMixerTrackEditMode::Tick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 107 · prototype

```
void UAnimationMixerTrackEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0275.md#sym-274942)

Комментарий исходника

```
ILegacyEdModeViewportInterface
```

<a id="sym-274989"></a>

## UAnimationMixerTrackEditMode::Render

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 108 · prototype

```
void UAnimationMixerTrackEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0275.md#sym-274943)

<a id="sym-274990"></a>

## UAnimationMixerTrackEditMode::HandleClick

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 109 · prototype

```
bool UAnimationMixerTrackEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0275.md#sym-274944)

<a id="sym-274991"></a>

## UAnimationMixerTrackEditMode::InputDelta

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 110 · prototype

```
bool UAnimationMixerTrackEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0275.md#sym-274964)

<a id="sym-274992"></a>

## UAnimationMixerTrackEditMode::StartTracking

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 111 · prototype

```
bool UAnimationMixerTrackEditMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0275.md#sym-274960)

<a id="sym-274993"></a>

## UAnimationMixerTrackEditMode::EndTracking

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 112 · prototype

```
bool UAnimationMixerTrackEditMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0275.md#sym-274961)

<a id="sym-274994"></a>

## UAnimationMixerTrackEditMode::BeginTransform

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 113 · prototype

```
bool UAnimationMixerTrackEditMode::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0275.md#sym-274962)

<a id="sym-274995"></a>

## UAnimationMixerTrackEditMode::EndTransform

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 114 · prototype

```
bool UAnimationMixerTrackEditMode::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0275.md#sym-274963)

<a id="sym-274996"></a>

## UAnimationMixerTrackEditMode::RequiresLegacyViewportInteractions

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 115 · function

```
bool UAnimationMixerTrackEditMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–115

```
115 Возвращает false
```

<a id="sym-274997"></a>

## UAnimationMixerTrackEditMode::UsesToolkits

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 118 · function

```
bool UAnimationMixerTrackEditMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–118

```
118 Возвращает false
```

<a id="sym-274998"></a>

## UAnimationMixerTrackEditMode::UsesTransformWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 119 · prototype

```
bool UAnimationMixerTrackEditMode::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274949)

<a id="sym-274999"></a>

## UAnimationMixerTrackEditMode::UsesTransformWidget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 120 · prototype

```
bool UAnimationMixerTrackEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-0275.md#sym-274950)

<a id="sym-275000"></a>

## UAnimationMixerTrackEditMode::GetWidgetLocation

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixerEditor/Private/AnimationMixerTrackEditMode.h, строка 121 · prototype

```
FVector UAnimationMixerTrackEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0275.md#sym-274951)


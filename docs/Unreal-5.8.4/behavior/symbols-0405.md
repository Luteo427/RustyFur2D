# Записи 404001–405000

[По модулям](README.md) · [Предыдущий том](symbols-0404.md) · [Следующий том](symbols-0406.md)

<a id="sym-404001"></a>

## FPreAnimatedNiagaraCacheTokenProducer::CacheExistingState::FToken::RestoreState

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.cpp, строка 32 · function

```
void FPreAnimatedNiagaraCacheTokenProducer::CacheExistingState::FToken::RestoreState(UObject & ObjectToRestore,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 32–37

```
34 Объявляет — UNiagaraComponent* NiagaraComponent = CastChecked<UNiagaraComponent>(&ObjectToRestore);
35 Вызывает NiagaraComponent->SetAgeUpdateMode(AgeMode)
36 Вызывает NiagaraComponent->SetSimCache(nullptr)
```

<a id="sym-404002"></a>

## FPreAnimatedNiagaraCacheTokenProducer::GetAnimTypeID

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.cpp, строка 44 · function

```
FMovieSceneAnimTypeID FPreAnimatedNiagaraCacheTokenProducer::GetAnimTypeID()
```

AST · строки 44–47

```
46 Возвращает TMovieSceneAnimTypeID<FPreAnimatedNiagaraCacheTokenProducer>()
```

<a id="sym-404003"></a>

## FNiagaraCacheExecutionToken::FNiagaraCacheExecutionToken

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.cpp, строка 53 · function

```
FNiagaraCacheExecutionToken::FNiagaraCacheExecutionToken(const TOptional<FMovieSceneNiagaraSectionTemplateParameter> & InSection,const ENiagaraSimCacheSectionPlayMode & TargetReplayMode)
```

AST · строки 53–55

```
53 Инициализирует — : CacheSection(InSection), ReplayMode(TargetReplayMode)
55 Пустое тело функции.
```

<a id="sym-404004"></a>

## FNiagaraCacheExecutionToken::Execute

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.cpp, строка 58 · function

```
void FNiagaraCacheExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST с фрагментами · строки 58–110

```
60 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_NiagaraCache_TokenExecute)
62 Объявляет — UNiagaraComponent* NiagaraComponent = nullptr;
63 Если (Operand.ObjectBindingID.IsValid())
65   Перебор — for (TWeakObjectPtr<> WeakObj : Player.FindBoundObjects(Operand))
67     Записывает в NiagaraComponent значение Cast<UNiagaraComponent>(WeakObj)
68     Если (NiagaraComponent)
70       Выходит из ближайшего цикла или switch — break;
74 Если (!NiagaraComponent)
76   Завершает вызов без значения
79 Если (!CacheSection.IsSet())
82   Если (ReplayMode == ENiagaraSimCacheSectionPlayMode::DisplayCacheOnly)
84     Вызывает NiagaraComponent->DeactivateImmediate()
86   Иначе
86     Если (ReplayMode == ENiagaraSimCacheSectionPlayMode::SimWithoutCache)
88       Вызывает NiagaraComponent->SetSimCache(nullptr)
90   Завершает вызов без значения
93 Объявляет — FMovieSceneNiagaraSectionTemplateParameter& Section = CacheSection.GetValue();
94 Если (NiagaraComponent->GetSimCache() != Section.Params.SimCache)
96   Вызывает NiagaraComponent->SetSimCache(Section.Params.SimCache)
100 Объявляет — float Age = MapTimeToAnimation(Section.Params, Section.Params.SimCache->GetDurationSeconds(), Context.GetTime(), Context.GetFrameRate(), Section) + Section.Params.SimCache->GetStartSeconds();
102 Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(&Player.PreAnimatedState, PersistentData.GetSectionKey(), true);
103 Вызывает Player.SavePreAnimatedState(*NiagaraComponent, FPreAnimatedNiagaraCacheTokenProducer::GetAnimTypeID(), FPreAnimatedNiagaraCacheTokenProducer())
104 Вызывает NiagaraComponent->SetDesiredAge(Age)
105 Вызывает NiagaraComponent->SetAgeUpdateMode(ENiagaraAgeUpdateMode::DesiredAge)
106 Если (!NiagaraComponent->IsActive())
108   Вызывает NiagaraComponent->ResetSystem()
```

<a id="sym-404005"></a>

## FNiagaraCacheExecutionToken::MapTimeToAnimation

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.cpp, строка 112 · function

```
float FNiagaraCacheExecutionToken::MapTimeToAnimation(const FMovieSceneBaseCacheParams & BaseParams,float ComponentDuration,FFrameTime InPosition,FFrameRate InTickResolution,const FMovieSceneNiagaraSectionTemplateParameter & Section) const
```

AST · строки 112–147

```
114 Объявляет — FFrameNumber SectionStartTime = Section.GetInclusiveStartFrame();
115 Объявляет — FFrameNumber SectionEndTime = Section.GetExclusiveEndFrame();
117 Объявляет — const float SequenceLength = Section.Params.SectionStretchMode == ENiagaraSimCacheSectionStretchMode::TimeDilate ? static_cast<float>(InTickResolution.AsSeconds(SectionEndTime - SectionStartTime)) : ComponentDuration;
118 Объявляет — const FFrameTime AnimationLength = SequenceLength * InTickResolution;
119 Объявляет — const int32 LengthInFrames = AnimationLength.FrameNumber.Value + static_cast<int>(AnimationLength.GetSubFrame() + 0.5f) + 1;
122 Объявляет — const bool bLooping = (SectionEndTime.Value - SectionStartTime.Value + BaseParams.StartFrameOffset + BaseParams.EndFrameOffset) > LengthInFrames;
124 Записывает в InPosition значение FMath::Clamp(InPosition, FFrameTime(SectionStartTime), FFrameTime(SectionEndTime - 1))
126 Объявляет — const float SectionPlayRate = BaseParams.PlayRate;
127 Объявляет — const float AnimPlayRate = FMath::IsNearlyZero(SectionPlayRate) ? 1.0f : SectionPlayRate;
128 Объявляет — const float SeqLength = SequenceLength - static_cast<float>(InTickResolution.AsSeconds(BaseParams.StartFrameOffset + BaseParams.EndFrameOffset));
130 Объявляет — float AnimPosition = static_cast<float>(FFrameTime::FromDecimal((InPosition - SectionStartTime).AsDecimal() * AnimPlayRate) / InTickResolution);
131 Обновляет AnimPosition операцией += с static_cast<float>(InTickResolution.AsSeconds(BaseParams.FirstLoopStartFrameOffset))
132 Если (SeqLength > 0.f && (bLooping || !FMath::IsNearlyEqual(AnimPosition, SeqLength, 1e-4f)))
134   Записывает в AnimPosition значение FMath::Fmod(AnimPosition, SeqLength)
136 Обновляет AnimPosition операцией += с static_cast<float>(InTickResolution.AsSeconds(BaseParams.StartFrameOffset))
137 Если (BaseParams.bReverse)
139   Записывает в AnimPosition значение SequenceLength - AnimPosition
141 Если (Section.Params.SectionStretchMode == ENiagaraSimCacheSectionStretchMode::TimeDilate)
143   Записывает в AnimPosition значение (AnimPosition / SequenceLength) * ComponentDuration
146 Возвращает AnimPosition
```

<a id="sym-404006"></a>

## FNiagaraCacheResetToken::Execute

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.cpp, строка 155 · function

```
void FNiagaraCacheResetToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST с фрагментами · строки 155–177

```
157 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_NiagaraCache_TokenExecute)
159 Объявляет — UNiagaraComponent* NiagaraComponent = nullptr;
160 Если (Operand.ObjectBindingID.IsValid())
162   Перебор — for (TWeakObjectPtr<> WeakObj : Player.FindBoundObjects(Operand))
164     Записывает в NiagaraComponent значение Cast<UNiagaraComponent>(WeakObj)
165     Если (NiagaraComponent)
167       Выходит из ближайшего цикла или switch — break;
171 Если (!NiagaraComponent)
173   Завершает вызов без значения
176 Вызывает NiagaraComponent->SetSimCache(nullptr)
```

<a id="sym-404007"></a>

## FMovieSceneNiagaraCacheSectionTemplate::FMovieSceneNiagaraCacheSectionTemplate

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.cpp, строка 180 · function

```
FMovieSceneNiagaraCacheSectionTemplate::FMovieSceneNiagaraCacheSectionTemplate(TArray<FMovieSceneNiagaraSectionTemplateParameter> InCacheSections)
```

AST · строки 180–183

```
181 Инициализирует — : CacheSections(InCacheSections)
182 Пустое тело функции.
```

<a id="sym-404008"></a>

## FMovieSceneNiagaraCacheSectionTemplate::Evaluate

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.cpp, строка 185 · function

```
void FMovieSceneNiagaraCacheSectionTemplate::Evaluate(const FMovieSceneEvaluationTrack & Track,TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 185–230

```
187 Объявляет — UMovieSceneNiagaraCacheTrack* NiagaraTrack = Cast<UMovieSceneNiagaraCacheTrack>(Track.GetSourceTrack());
188 Если (NiagaraTrack == nullptr || NiagaraTrack->bIsRecording)
190   Завершает вызов без значения
192 Вызывает ExecutionTokens.SetContext(Context)
194 Объявляет — ENiagaraSimCacheSectionPlayMode TargetReplayMode = ENiagaraSimCacheSectionPlayMode::DisplayCacheOnly;
195 Объявляет — TOptional<FMovieSceneNiagaraSectionTemplateParameter> CacheSectionToApply;
196 Объявляет — bool bHasValidSections = false;
197 Перебор — for (const FMovieSceneNiagaraSectionTemplateParameter& Section : CacheSections)
199   Обновляет bHasValidSections операцией |= с Section.Params.SimCache && Section.Params.SimCache->IsCacheValid()
200   Записывает в TargetReplayMode значение Section.Params.CacheReplayPlayMode
201   Если (Section.IsTimeWithinSection(Context.GetTime().GetFrame()) && Section.Params.SimCache)
203     Записывает в CacheSectionToApply значение Section
204     Выходит из ближайшего цикла или switch — break;
209 Если (!bHasValidSections)
211   Вызывает ExecutionTokens.Add(FNiagaraCacheResetToken())
212   Завершает вызов без значения
216 Объявляет — FMovieSceneSharedDataId TokenID = UMovieSceneNiagaraSystemTrack::SharedDataId;
217 Объявляет — FNiagaraSharedMarkerToken* SharedCacheToken = static_cast<FNiagaraSharedMarkerToken*>(ExecutionTokens.FindShared(TokenID));
218 Если (SharedCacheToken == nullptr)
220   Вызывает ExecutionTokens.Add(FNiagaraCacheExecutionToken(CacheSectionToApply, TargetReplayMode))
221   Объявляет — FNiagaraSharedMarkerToken SharedToken = FNiagaraSharedMarkerToken();
222   Вызывает SharedToken.BoundObjectIDs.Add(Operand.ObjectBindingID)
223   Вызывает ExecutionTokens.AddShared(TokenID, SharedToken)
225 Иначе
225   Если (!SharedCacheToken->BoundObjectIDs.Contains(Operand.ObjectBindingID))
227     Вызывает ExecutionTokens.Add(FNiagaraCacheExecutionToken(CacheSectionToApply, TargetReplayMode))
228     Вызывает SharedCacheToken->BoundObjectIDs.Add(Operand.ObjectBindingID)
```

<a id="sym-404009"></a>

## FMovieSceneNiagaraSectionTemplateParameter::IsTimeWithinSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.h, строка 20 · function

```
bool FMovieSceneNiagaraSectionTemplateParameter::IsTimeWithinSection(const FFrameNumber & Position) const
```

Возвращает результат SectionRange.Value.Contains с аргументами Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает SectionRange.Value.Contains(Position)
```

<a id="sym-404010"></a>

## FMovieSceneNiagaraSectionTemplateParameter::GetInclusiveStartFrame

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.h, строка 25 · function

```
FFrameNumber FMovieSceneNiagaraSectionTemplateParameter::GetInclusiveStartFrame() const
```

AST · строки 25–29

```
27 Объявляет — TRangeBound<FFrameNumber> LowerBound = SectionRange.GetLowerBound();
28 Возвращает LowerBound.IsInclusive() ? LowerBound.GetValue() : LowerBound.GetValue() + 1
```

<a id="sym-404011"></a>

## FMovieSceneNiagaraSectionTemplateParameter::GetExclusiveEndFrame

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.h, строка 31 · function

```
FFrameNumber FMovieSceneNiagaraSectionTemplateParameter::GetExclusiveEndFrame() const
```

AST · строки 31–35

```
33 Объявляет — TRangeBound<FFrameNumber> UpperBound = SectionRange.GetUpperBound();
34 Возвращает UpperBound.IsInclusive() ? UpperBound.GetValue() + 1 : UpperBound.GetValue()
```

<a id="sym-404012"></a>

## FMovieSceneNiagaraCacheSectionTemplate::FMovieSceneNiagaraCacheSectionTemplate

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.h, строка 43 · function

```
FMovieSceneNiagaraCacheSectionTemplate::FMovieSceneNiagaraCacheSectionTemplate()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-404013"></a>

## FMovieSceneNiagaraCacheSectionTemplate::FMovieSceneNiagaraCacheSectionTemplate

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.h, строка 44 · prototype

```
FMovieSceneNiagaraCacheSectionTemplate::FMovieSceneNiagaraCacheSectionTemplate(TArray<FMovieSceneNiagaraSectionTemplateParameter> CacheSections)
```

[Разбор связанной реализации](symbols-0405.md#sym-404007)

<a id="sym-404014"></a>

## FMovieSceneNiagaraCacheSectionTemplate::SetupOverrides

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.h, строка 46 · function

```
void FMovieSceneNiagaraCacheSectionTemplate::SetupOverrides()
```

Передаёт управление EnableOverrides с аргументами CustomEvaluateFlag. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает EnableOverrides(CustomEvaluateFlag)
```

<a id="sym-404015"></a>

## FMovieSceneNiagaraCacheSectionTemplate::GetScriptStructImpl

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.h, строка 52 · function

```
UScriptStruct & FMovieSceneNiagaraCacheSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 52–52

```
52 Возвращает *StaticStruct()
```

<a id="sym-404016"></a>

## FMovieSceneNiagaraCacheSectionTemplate::Evaluate

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTemplate.h, строка 53 · prototype

```
void FMovieSceneNiagaraCacheSectionTemplate::Evaluate(const FMovieSceneEvaluationTrack & Track,TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404008)

<a id="sym-404017"></a>

## UMovieSceneNiagaraCacheTrack::UMovieSceneNiagaraCacheTrack

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 18 · function

```
UMovieSceneNiagaraCacheTrack::UMovieSceneNiagaraCacheTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–29

```
19 Инициализирует — : Super(ObjectInitializer)
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Записывает в TrackTint значение FColor(19, 58, 171, 80)
25 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
27 Записывает в EvalOptions.bCanEvaluateNearestSection значение true
28 Записывает в EvalOptions.bEvaluateInPreroll значение true
```

<a id="sym-404018"></a>

## UMovieSceneNiagaraCacheTrack::AddNewAnimation

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 34 · function

```
UMovieSceneSection * UMovieSceneNiagaraCacheTrack::AddNewAnimation(FFrameNumber KeyTime,UNiagaraComponent * NiagaraComponent)
```

AST · строки 34–46

```
36 Объявляет — UMovieSceneNiagaraCacheSection* NewSection = Cast<UMovieSceneNiagaraCacheSection>(CreateNewSection());
43 Вызывает AddSection(*NewSection)
45 Возвращает NewSection
```

<a id="sym-404019"></a>

## UMovieSceneNiagaraCacheTrack::GetAnimSectionsAtTime

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 48 · function

```
TArray<UMovieSceneSection * > UMovieSceneNiagaraCacheTrack::GetAnimSectionsAtTime(FFrameNumber Time)
```

AST · строки 48–60

```
50 Объявляет — TArray<UMovieSceneSection*> Sections;
51 Перебор — for (auto Section : AnimationSections)
53   Если (Section->IsTimeWithinSection(Time))
55     Вызывает Sections.Add(Section)
59 Возвращает Sections
```

<a id="sym-404020"></a>

## UMovieSceneNiagaraCacheTrack::CreateTemplateForSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 62 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraCacheTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

Возвращает результат FMovieSceneEvalTemplatePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FMovieSceneEvalTemplatePtr()
```

<a id="sym-404021"></a>

## UMovieSceneNiagaraCacheTrack::GetAllSections

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 70 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneNiagaraCacheTrack::GetAllSections() const
```

Границы Ctags · строки 70–73

```
72 Возвращает AnimationSections
```

<a id="sym-404022"></a>

## UMovieSceneNiagaraCacheTrack::SupportsType

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 75 · function

```
bool UMovieSceneNiagaraCacheTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 75–78

```
77 Возвращает SectionClass == UMovieSceneNiagaraCacheSection::StaticClass()
```

<a id="sym-404023"></a>

## UMovieSceneNiagaraCacheTrack::CreateNewSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 80 · function

```
UMovieSceneSection * UMovieSceneNiagaraCacheTrack::CreateNewSection()
```

AST · строки 80–88

```
82 Объявляет — UMovieSceneNiagaraCacheSection* MovieSceneNiagaraCacheSection = NewObject<UMovieSceneNiagaraCacheSection>(this, NAME_None, RF_Transactional);
83 Записывает в MovieSceneNiagaraCacheSection->Params.SimCache значение NewObject<UNiagaraSimCache>(MovieSceneNiagaraCacheSection, NAME_None, RF_Transactional)
84 Записывает в MovieSceneNiagaraCacheSection->Params.CacheParameters.AttributeCaptureMode значение ENiagaraSimCacheAttributeCaptureMode::RenderingOnly
85 Записывает в MovieSceneNiagaraCacheSection->Params.CacheParameters.bAllowInterpolation значение true
86 Записывает в MovieSceneNiagaraCacheSection->Params.CacheParameters.bAllowVelocityExtrapolation значение true
87 Возвращает MovieSceneNiagaraCacheSection
```

<a id="sym-404024"></a>

## UMovieSceneNiagaraCacheTrack::PopulateEvaluationTree

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 90 · function

```
bool UMovieSceneNiagaraCacheTrack::PopulateEvaluationTree(TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData) const
```

AST · строки 90–97

```
92 Объявляет — UMovieSceneNiagaraCacheTrack* This = const_cast<UMovieSceneNiagaraCacheTrack*>(this);
94 Вызывает OutData.Add(TRange<FFrameNumber>::All(), FMovieSceneTrackEvaluationData::FromTrack(This))
96 Возвращает true
```

<a id="sym-404025"></a>

## UMovieSceneNiagaraCacheTrack::PostCompile

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 99 · function

```
void UMovieSceneNiagaraCacheTrack::PostCompile(FMovieSceneEvaluationTrack & OutTrack,const FMovieSceneTrackCompilerArgs & Args) const
```

AST · строки 99–117

```
101 Объявляет — TArray<FMovieSceneNiagaraSectionTemplateParameter> TemplateParams;
102 Перебор — for (UMovieSceneSection* Section : AnimationSections)
104   Если (UMovieSceneNiagaraCacheSection* NiagaraCacheSection = Cast<UMovieSceneNiagaraCacheSection>(Section))
106     Если (NiagaraCacheSection->IsActive() && NiagaraCacheSection->Params.SimCache)
108       Объявляет — FMovieSceneNiagaraSectionTemplateParameter& Param = TemplateParams.AddDefaulted_GetRef();
109       Записывает в Param.SectionRange значение NiagaraCacheSection->SectionRange
110       Записывает в Param.Params значение NiagaraCacheSection->Params
115 Вызывает OutTrack.SetTrackImplementation(FMovieSceneNiagaraCacheSectionTemplate(TemplateParams))
116 Вызывает OutTrack.SetEvaluationPriority(10000)
```

<a id="sym-404026"></a>

## UMovieSceneNiagaraCacheTrack::RemoveAllAnimationData

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 119 · function

```
void UMovieSceneNiagaraCacheTrack::RemoveAllAnimationData()
```

Передаёт управление AnimationSections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает AnimationSections.Empty()
```

<a id="sym-404027"></a>

## UMovieSceneNiagaraCacheTrack::HasSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 124 · function

```
bool UMovieSceneNiagaraCacheTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат AnimationSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает AnimationSections.Contains(&Section)
```

<a id="sym-404028"></a>

## UMovieSceneNiagaraCacheTrack::AddSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 129 · function

```
void UMovieSceneNiagaraCacheTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление AnimationSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает AnimationSections.Add(&Section)
```

<a id="sym-404029"></a>

## UMovieSceneNiagaraCacheTrack::RemoveSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 134 · function

```
void UMovieSceneNiagaraCacheTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление AnimationSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает AnimationSections.Remove(&Section)
```

<a id="sym-404030"></a>

## UMovieSceneNiagaraCacheTrack::RemoveSectionAt

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 139 · function

```
void UMovieSceneNiagaraCacheTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление AnimationSections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает AnimationSections.RemoveAt(SectionIndex)
```

<a id="sym-404031"></a>

## UMovieSceneNiagaraCacheTrack::IsEmpty

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 144 · function

```
bool UMovieSceneNiagaraCacheTrack::IsEmpty() const
```

AST · строки 144–147

```
146 Возвращает AnimationSections.Num() == 0
```

<a id="sym-404032"></a>

## UMovieSceneNiagaraCacheTrack::GetDefaultDisplayName

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 151 · function

```
FText UMovieSceneNiagaraCacheTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Niagara Sim Cache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает LOCTEXT("TrackName", "Niagara Sim Cache")
```

<a id="sym-404033"></a>

## UMovieSceneNiagaraCacheTrack::ResetCache

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 158 · function

```
void UMovieSceneNiagaraCacheTrack::ResetCache()
```

AST · строки 158–171

```
160 Перебор — for (TObjectPtr<UMovieSceneSection>& Section : AnimationSections)
162   Если (UMovieSceneNiagaraCacheSection* NiagaraCacheSection = Cast<UMovieSceneNiagaraCacheSection>(Section))
164     Если (UNiagaraSimCache* NiagaraSimCache = NiagaraCacheSection->Params.SimCache)
```

<a id="sym-404034"></a>

## UMovieSceneNiagaraCacheTrack::SetCacheRecordingAllowed

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 173 · function

```
void UMovieSceneNiagaraCacheTrack::SetCacheRecordingAllowed(bool bShouldRecord)
```

Выполняет присваивание bCacheRecordingEnabled из bShouldRecord. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в bCacheRecordingEnabled значение bShouldRecord
```

<a id="sym-404035"></a>

## UMovieSceneNiagaraCacheTrack::IsCacheRecordingAllowed

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 178 · function

```
bool UMovieSceneNiagaraCacheTrack::IsCacheRecordingAllowed() const
```

AST · строки 178–192

```
180 Объявляет — bool bAllSectionCanRecord = true;
181 Перебор — for (UMovieSceneSection* Section : AnimationSections)
183   Если (UMovieSceneNiagaraCacheSection* NiagaraCacheSection = Cast<UMovieSceneNiagaraCacheSection>(Section))
185     Если (NiagaraCacheSection->IsLocked() || NiagaraCacheSection->Params.bLockCacheToReadOnly)
187       Записывает в bAllSectionCanRecord значение false
191 Возвращает bCacheRecordingEnabled && !IsEvalDisabled() && bAllSectionCanRecord
```

<a id="sym-404036"></a>

## UMovieSceneNiagaraCacheTrack::GetMinimumEngineScalabilitySetting

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Private/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.cpp, строка 194 · function

```
int32 UMovieSceneNiagaraCacheTrack::GetMinimumEngineScalabilitySetting() const
```

AST · строки 194–208

```
196 Объявляет — int32 MinSetting = -1;
197 Перебор — for (UMovieSceneSection* Section : AnimationSections)
199   Если (UMovieSceneNiagaraCacheSection* NiagaraCacheSection = Cast<UMovieSceneNiagaraCacheSection>(Section))
201     Если (NiagaraCacheSection->Params.bOverrideQualityLevel)
203       Записывает в MinSetting значение FMath::Max(MinSetting, static_cast<int32>(NiagaraCacheSection->Params.RecordQualityLevel))
207 Возвращает MinSetting
```

<a id="sym-404037"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/NiagaraSimCachingPlugin.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNiagaraSimCaching,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-404038"></a>

## INiagaraSimCachingPlugin::StartupModule

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/NiagaraSimCachingPlugin.h, строка 15 · prototype

```
void INiagaraSimCachingPlugin::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-404039"></a>

## INiagaraSimCachingPlugin::ShutdownModule

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/NiagaraSimCachingPlugin.h, строка 16 · prototype

```
void INiagaraSimCachingPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0404.md#sym-403993)

<a id="sym-404040"></a>

## INiagaraSimCachingPlugin::Get

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/NiagaraSimCachingPlugin.h, строка 24 · function

```
INiagaraSimCachingPlugin & INiagaraSimCachingPlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<INiagaraSimCachingPlugin>("NiagaraSimCaching")
```

<a id="sym-404041"></a>

## INiagaraSimCachingPlugin::IsAvailable

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/NiagaraSimCachingPlugin.h, строка 34 · function

```
bool INiagaraSimCachingPlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("NiagaraSimCaching")
```

<a id="sym-404042"></a>

## FMovieSceneNiagaraCacheParams::FMovieSceneNiagaraCacheParams

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheSection.h, строка 45 · prototype

```
UE_API FMovieSceneNiagaraCacheParams::FMovieSceneNiagaraCacheParams()
```

[Разбор связанной реализации](symbols-0404.md#sym-403994)

<a id="sym-404043"></a>

## FMovieSceneNiagaraCacheParams::~FMovieSceneNiagaraCacheParams

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheSection.h, строка 46 · prototype

```
FMovieSceneNiagaraCacheParams::~FMovieSceneNiagaraCacheParams()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-404044"></a>

## FMovieSceneNiagaraCacheParams::GetSequenceLength

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheSection.h, строка 49 · prototype

```
UE_API float FMovieSceneNiagaraCacheParams::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-0404.md#sym-403995)

Комментарий исходника

```
Gets the animation sequence length, not modified by play rate
```

<a id="sym-404045"></a>

## UMovieSceneNiagaraCacheSection::UMovieSceneNiagaraCacheSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheSection.h, строка 101 · prototype

```
UMovieSceneNiagaraCacheSection::UMovieSceneNiagaraCacheSection()
```

[Разбор связанной реализации](symbols-0404.md#sym-403996)

<a id="sym-404046"></a>

## UMovieSceneNiagaraCacheSection::PostEditChangeProperty

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheSection.h, строка 104 · prototype

```
void UMovieSceneNiagaraCacheSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0404.md#sym-403997)

<a id="sym-404047"></a>

## UMovieSceneNiagaraCacheTrack::AddNewAnimation

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 24 · prototype

```
UMovieSceneSection * UMovieSceneNiagaraCacheTrack::AddNewAnimation(FFrameNumber KeyTime,class UNiagaraComponent * NiagaraComponent)
```

[Разбор связанной реализации](symbols-0405.md#sym-404018)

Комментарий исходника

```
Adds a new animation to this track
```

<a id="sym-404048"></a>

## UMovieSceneNiagaraCacheTrack::GetAnimSectionsAtTime

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 27 · prototype

```
TArray<UMovieSceneSection * > UMovieSceneNiagaraCacheTrack::GetAnimSectionsAtTime(FFrameNumber Time)
```

[Разбор связанной реализации](symbols-0405.md#sym-404019)

Комментарий исходника

```
Gets the animation sections at a certain time
```

<a id="sym-404049"></a>

## UMovieSceneNiagaraCacheTrack::RemoveAllAnimationData

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 30 · prototype

```
void UMovieSceneNiagaraCacheTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0405.md#sym-404026)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-404050"></a>

## UMovieSceneNiagaraCacheTrack::HasSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 31 · prototype

```
bool UMovieSceneNiagaraCacheTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404027)

<a id="sym-404051"></a>

## UMovieSceneNiagaraCacheTrack::AddSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 32 · prototype

```
void UMovieSceneNiagaraCacheTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0405.md#sym-404028)

<a id="sym-404052"></a>

## UMovieSceneNiagaraCacheTrack::RemoveSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 33 · prototype

```
void UMovieSceneNiagaraCacheTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0405.md#sym-404029)

<a id="sym-404053"></a>

## UMovieSceneNiagaraCacheTrack::RemoveSectionAt

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 34 · prototype

```
void UMovieSceneNiagaraCacheTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0405.md#sym-404030)

<a id="sym-404054"></a>

## UMovieSceneNiagaraCacheTrack::IsEmpty

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 35 · prototype

```
bool UMovieSceneNiagaraCacheTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404031)

<a id="sym-404055"></a>

## UMovieSceneNiagaraCacheTrack::GetAllSections

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 36 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneNiagaraCacheTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404021)

<a id="sym-404056"></a>

## UMovieSceneNiagaraCacheTrack::SupportsType

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 37 · prototype

```
bool UMovieSceneNiagaraCacheTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404022)

<a id="sym-404057"></a>

## UMovieSceneNiagaraCacheTrack::CreateNewSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 38 · prototype

```
UMovieSceneSection * UMovieSceneNiagaraCacheTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0405.md#sym-404023)

<a id="sym-404058"></a>

## UMovieSceneNiagaraCacheTrack::PopulateEvaluationTree

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 39 · prototype

```
bool UMovieSceneNiagaraCacheTrack::PopulateEvaluationTree(TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404024)

<a id="sym-404059"></a>

## UMovieSceneNiagaraCacheTrack::PostCompile

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 40 · prototype

```
void UMovieSceneNiagaraCacheTrack::PostCompile(FMovieSceneEvaluationTrack & OutTrack,const FMovieSceneTrackCompilerArgs & Args) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404025)

<a id="sym-404060"></a>

## UMovieSceneNiagaraCacheTrack::CreateTemplateForSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 43 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraCacheTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404020)

Комментарий исходника

```
~IMovieSceneTrackTemplateProducer interface
```

<a id="sym-404061"></a>

## UMovieSceneNiagaraCacheTrack::GetDefaultDisplayName

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 46 · prototype

```
FText UMovieSceneNiagaraCacheTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404032)

<a id="sym-404062"></a>

## UMovieSceneNiagaraCacheTrack::ResetCache

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 50 · prototype

```
void UMovieSceneNiagaraCacheTrack::ResetCache()
```

[Разбор связанной реализации](symbols-0405.md#sym-404033)

Комментарий исходника

```
~IMovieSceneCachedTrack interface
```

<a id="sym-404063"></a>

## UMovieSceneNiagaraCacheTrack::SetCacheRecordingAllowed

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 51 · prototype

```
void UMovieSceneNiagaraCacheTrack::SetCacheRecordingAllowed(bool bShouldRecord)
```

[Разбор связанной реализации](symbols-0405.md#sym-404034)

<a id="sym-404064"></a>

## UMovieSceneNiagaraCacheTrack::IsCacheRecordingAllowed

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 52 · prototype

```
bool UMovieSceneNiagaraCacheTrack::IsCacheRecordingAllowed() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404035)

<a id="sym-404065"></a>

## UMovieSceneNiagaraCacheTrack::GetMinimumEngineScalabilitySetting

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCaching/Public/Niagara/Sequencer/MovieSceneNiagaraCacheTrack.h, строка 53 · prototype

```
int32 UMovieSceneNiagaraCacheTrack::GetMinimumEngineScalabilitySetting() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404036)

<a id="sym-404066"></a>

## IMPLEMENT_MODULE

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Niagara/NiagaraSimCachingEditorPlugin.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(INiagaraSimCachingEditorPlugin,NiagaraSimCachingEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-404067"></a>

## INiagaraSimCachingEditorPlugin::StartupModule

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Niagara/NiagaraSimCachingEditorPlugin.cpp, строка 18 · function

```
void INiagaraSimCachingEditorPlugin::StartupModule()
```

AST · строки 18–24

```
20 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
21 Записывает в TrackEditorBindingHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FNiagaraCacheTrackEditor::CreateTrackEditor))
23 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneNiagaraCacheTrackRecorder)
```

<a id="sym-404068"></a>

## INiagaraSimCachingEditorPlugin::ShutdownModule

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Niagara/NiagaraSimCachingEditorPlugin.cpp, строка 26 · function

```
void INiagaraSimCachingEditorPlugin::ShutdownModule()
```

AST · строки 26–37

```
28 Если (UObjectInitialized())
30   Если (ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer"))
32     Вызывает SequencerModulePtr->UnRegisterTrackEditor(TrackEditorBindingHandle)
35   Вызывает IModularFeatures::Get().UnregisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneNiagaraCacheTrackRecorder)
```

<a id="sym-404069"></a>

## FNiagaraSimCachingEditorStyle::FNiagaraSimCachingEditorStyle

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Niagara/NiagaraSimCachingEditorStyle.cpp, строка 9 · function

```
FNiagaraSimCachingEditorStyle::FNiagaraSimCachingEditorStyle()
```

AST · строки 9–20

```
9 Инициализирует — : FSlateStyleSet(StyleName)
11 Объявляет — FVector2D Icon16x16(16.0f, 16.0f);
13 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("FX/NiagaraSimCaching/Content"))
14 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
16 Вызывает Set("Niagara.SimCaching.StatusIcon.Color", FLinearColor(0, 1.f, 1.f))
17 Вызывает Set("Niagara.SimCaching.RecordIconSmall", new FSlateImageBrush(RootToContentDir(TEXT("RecordButton_Idle.png")), Icon16x16))
19 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-404070"></a>

## FNiagaraSimCachingEditorStyle::~FNiagaraSimCachingEditorStyle

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Niagara/NiagaraSimCachingEditorStyle.cpp, строка 22 · function

```
FNiagaraSimCachingEditorStyle::~FNiagaraSimCachingEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-404071"></a>

## FNiagaraSimCachingEditorStyle::Get

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Niagara/NiagaraSimCachingEditorStyle.cpp, строка 27 · function

```
FNiagaraSimCachingEditorStyle & FNiagaraSimCachingEditorStyle::Get()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FNiagaraSimCachingEditorStyle Inst;
30 Возвращает Inst
```

<a id="sym-404072"></a>

## FNiagaraSimCachingEditorStyle::Get

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Niagara/NiagaraSimCachingEditorStyle.h, строка 17 · prototype

```
FNiagaraSimCachingEditorStyle & FNiagaraSimCachingEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0405.md#sym-404071)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-404073"></a>

## FNiagaraSimCachingEditorStyle::FNiagaraSimCachingEditorStyle

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Niagara/NiagaraSimCachingEditorStyle.h, строка 21 · prototype

```
FNiagaraSimCachingEditorStyle::FNiagaraSimCachingEditorStyle()
```

[Разбор связанной реализации](symbols-0405.md#sym-404069)

<a id="sym-404074"></a>

## FMovieSceneNiagaraTrackRecorderFactory::CanRecordObject

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 21 · function

```
bool FMovieSceneNiagaraTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

AST · строки 21–24

```
23 Возвращает InObjectToRecord->IsA<UNiagaraComponent>()
```

<a id="sym-404075"></a>

## FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 26 · function

```
UMovieSceneTrackRecorder * FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForObject() const
```

AST · строки 26–29

```
28 Возвращает NewObject<UMovieSceneNiagaraTrackRecorder>()
```

<a id="sym-404076"></a>

## FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForCacheTrack

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 31 · function

```
UMovieSceneTrackRecorder * FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForCacheTrack(IMovieSceneCachedTrack * CachedTrack,const TObjectPtr<ULevelSequence> & Sequence,const TSharedPtr<ISequencer> & Sequencer) const
```

AST · строки 31–103

```
33 Если (UMovieSceneNiagaraCacheTrack* NiagaraCacheTrack = Cast<UMovieSceneNiagaraCacheTrack>(CachedTrack))
35   Объявляет — UMovieSceneNiagaraTrackRecorder* TrackRecorder = NewObject<UMovieSceneNiagaraTrackRecorder>();
37   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
38   Объявляет — const TArray<FMovieSceneBinding>& SceneBindings = ((const UMovieScene*)MovieScene)->GetBindings();
40   Перебор — for (const FMovieSceneBinding& Binding : SceneBindings)
42     Объявляет — TArray<UMovieSceneTrack*> ComponentTracks = Binding.GetTracks();
44     Если (ComponentTracks.Contains(NiagaraCacheTrack))
46       Объявляет — FGuid ObjectGuid = Binding.GetObjectGuid();
47       Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Sequencer->FindBoundObjects(ObjectGuid, Sequencer->GetFocusedTemplateID());
48       Перебор — for (auto& Bound : BoundObjects)
50         Если (UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(Bound))
52           Записывает в TrackRecorder->SystemToRecord значение NiagaraComponent
53           Вызывает NiagaraComponent->SetSimCache(nullptr)
54           Выходит из ближайшего цикла или switch — break;
57       Записывает в TrackRecorder->NiagaraCacheTrack значение NiagaraCacheTrack
58       Записывает в TrackRecorder->ObjectGuid значение ObjectGuid
59       Записывает в TrackRecorder->OwningTakeRecorderSource значение nullptr
60       Записывает в TrackRecorder->ObjectToRecord значение TrackRecorder->SystemToRecord
61       Записывает в TrackRecorder->MovieScene значение MovieScene
62       Записывает в TrackRecorder->Settings значение nullptr
64       Перебор — for (UMovieSceneTrack* Track : ComponentTracks)
66         Если (UMovieSceneNiagaraSystemTrack* SystemTrack = Cast<UMovieSceneNiagaraSystemTrack>(Track))
68           Если (SystemTrack->IsEvalDisabled() == false)
70             Перебор — for (UMovieSceneSection* Section : SystemTrack->GetAllSections())
72               Объявляет — TRange<FFrameNumber> SectionRange = Section->GetRange();
74               Вызывает SectionRange.SetUpperBoundValue(SectionRange.GetUpperBoundValue().Value + 1)
75               Если (!TrackRecorder->RecordRange.IsSet())
77                 Записывает в TrackRecorder->RecordRange значение SectionRange
79               Записывает в TrackRecorder->RecordRange значение FFrameNumberRange::Hull(*TrackRecorder->RecordRange, SectionRange)
85       Объявляет — TArray<UMovieSceneSection*> SceneSections = NiagaraCacheTrack->GetAllSections();
86       Если (SceneSections.Num() > 0)
88         Записывает в TrackRecorder->NiagaraCacheSection значение Cast<UMovieSceneNiagaraCacheSection>(SceneSections[0])
90       Иначе
92         Записывает в TrackRecorder->NiagaraCacheSection значение CastChecked<UMovieSceneNiagaraCacheSection>(NiagaraCacheTrack->CreateNewSection())
93         Вызывает TrackRecorder->NiagaraCacheSection->SetIsActive(false)
94         Вызывает NiagaraCacheTrack->AddSection(*TrackRecorder->NiagaraCacheSection)
96       Записывает в NiagaraCacheTrack->bIsRecording значение true
98       Возвращает TrackRecorder
102 Возвращает nullptr
```

<a id="sym-404077"></a>

## FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 105 · function

```
UMovieSceneTrackRecorder * FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 105–108

```
107 Возвращает nullptr
```

<a id="sym-404078"></a>

## UMovieSceneNiagaraTrackRecorder::CreateTrackImpl

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 110 · function

```
void UMovieSceneNiagaraTrackRecorder::CreateTrackImpl()
```

AST · строки 110–137

```
112 Записывает в SystemToRecord значение CastChecked<UNiagaraComponent>(ObjectToRecord.Get())
114 Записывает в NiagaraCacheTrack значение MovieScene->FindTrack<UMovieSceneNiagaraCacheTrack>(ObjectGuid)
115 Если (!NiagaraCacheTrack.IsValid())
117   Записывает в NiagaraCacheTrack значение MovieScene->AddTrack<UMovieSceneNiagaraCacheTrack>(ObjectGuid)
119 Иначе
121   Вызывает NiagaraCacheTrack->RemoveAllAnimationData()
124 Если (NiagaraCacheTrack.IsValid())
126   Записывает в NiagaraCacheTrack->bIsRecording значение true
127   Записывает в NiagaraCacheSection значение CastChecked<UMovieSceneNiagaraCacheSection>(NiagaraCacheTrack->CreateNewSection())
128   Вызывает NiagaraCacheSection->SetIsActive(false)
129   Вызывает NiagaraCacheTrack->AddSection(*NiagaraCacheSection)
132   Вызывает NiagaraCacheSection->SetRange(NiagaraCacheSection->GetAutoSizeRange().Get(TRange<FFrameNumber>(0, 0)))
135   Вызывает NiagaraCacheSection->ExpandToFrame(0)
```

<a id="sym-404079"></a>

## UMovieSceneNiagaraTrackRecorder::ShouldContinueRecording

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 139 · function

```
bool UMovieSceneNiagaraTrackRecorder::ShouldContinueRecording(const FQualifiedFrameTime & FrameTime) const
```

AST · строки 139–148

```
141 Если (RecordRange.IsSet())
143   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
144   Объявляет — FFrameNumber CurrentFrame = FrameTime.ConvertTo(TickResolution).FloorToFrame();
145   Возвращает CurrentFrame <= RecordRange.GetValue().GetUpperBoundValue()
147 Возвращает true
```

<a id="sym-404080"></a>

## UMovieSceneNiagaraTrackRecorder::SetSectionStartTimecodeImpl

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 150 · function

```
void UMovieSceneNiagaraTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

AST · строки 150–191

```
152 Если (NiagaraCacheSection.IsValid() && NiagaraCacheTrack.IsValid())
154   Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
155   Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
157   Объявляет — FTakeRecorderParameters Parameters;
158   Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
159   Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
161   Если (RecordRange.IsSet())
163     Записывает в NiagaraCacheSection->TimecodeSource значение FMovieSceneTimecodeSource(FTimecode::FromFrameNumber(RecordRange->GetLowerBoundValue(), TickResolution))
164     Вызывает NiagaraCacheSection->SetRange(RecordRange.GetValue())
165     Вызывает NiagaraCacheSection->SetStartFrame(TRangeBound<FFrameNumber>::Inclusive(RecordRange->GetLowerBoundValue()))
167   Иначе
169     Записывает в NiagaraCacheSection->TimecodeSource значение FMovieSceneTimecodeSource(InSectionStartTimecode)
172   Если (SystemToRecord.IsValid())
175     Вызывает SystemToRecord->SetSimCache(nullptr)
178     Если (NiagaraCacheSection->Params.SimCache == nullptr)
180       Записывает в NiagaraCacheSection->Params.SimCache значение NewObject<UNiagaraSimCache>(NiagaraCacheSection.Get(), NAME_None, RF_Transactional)
182     Вызывает NiagaraCacheSection->Params.SimCache->BeginWrite(NiagaraCacheSection->Params.CacheParameters, SystemToRecord.Get())
184     Записывает в bRecordedFirstFrame значение false
185     Записывает в bRecordingEnabled значение false
186     Записывает в bRequestFinalize значение false
187     Записывает в PostEditorTickHandle значение GEngine->OnPostEditorTick().AddUObject(this, &UMovieSceneNiagaraTrackRecorder::OnRecordFrame)
188     Записывает в NiagaraCacheSection->bCacheOutOfDate значение false
```

<a id="sym-404081"></a>

## UMovieSceneNiagaraTrackRecorder::GetMovieSceneSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 193 · function

```
UMovieSceneSection * UMovieSceneNiagaraTrackRecorder::GetMovieSceneSection() const
```

AST · строки 193–196

```
195 Возвращает Cast<UMovieSceneSection>(NiagaraCacheSection.Get())
```

<a id="sym-404082"></a>

## UMovieSceneNiagaraTrackRecorder::FinalizeTrackImpl

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 198 · function

```
void UMovieSceneNiagaraTrackRecorder::FinalizeTrackImpl()
```

Выполняет присваивание bRequestFinalize из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в bRequestFinalize значение true
```

<a id="sym-404083"></a>

## UMovieSceneNiagaraTrackRecorder::RecordSampleImpl

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 203 · function

```
void UMovieSceneNiagaraTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentFrameTime)
```

AST · строки 203–223

```
205 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
206 Записывает в RecordingFrameNumber значение CurrentFrameTime.ConvertTo(TickResolution).FloorToFrame()
208 Объявляет — bool bRecordCurrentFrame = true;
209 Если (NiagaraCacheSection.IsValid() && NiagaraCacheSection->Params.bOverrideRecordRate)
211   Если (LastRecordedFrame.Value > 0 && NiagaraCacheSection->Params.CacheRecordRateFPS != 0)
213     Объявляет — double ElapsedTime = TickResolution.AsInterval() * (RecordingFrameNumber.Value - LastRecordedFrame.Value);
214     Объявляет — double DesiredTime = 1.0 / NiagaraCacheSection->Params.CacheRecordRateFPS;
215     Если (ElapsedTime < DesiredTime && !FMath::IsNearlyEqual(ElapsedTime,DesiredTime))
217       Записывает в bRecordCurrentFrame значение false
222 Записывает в bRecordingEnabled значение bRecordCurrentFrame && (!RecordRange.IsSet() || (RecordingFrameNumber >= RecordRange->GetLowerBoundValue() && RecordingFrameNumber < RecordRange->GetUpperBoundValue()))
```

<a id="sym-404084"></a>

## UMovieSceneNiagaraTrackRecorder::OnRecordFrame

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/MovieSceneNiagaraTrackRecorder.cpp, строка 225 · function

```
void UMovieSceneNiagaraTrackRecorder::OnRecordFrame(float DeltaSeconds)
```

AST · строки 225–276

```
227 Если (bRecordingEnabled && NiagaraCacheSection.IsValid() && SystemToRecord.IsValid())
229   Объявляет — FNiagaraSimCacheFeedbackContext FeedbackContext;
230   Записывает в FeedbackContext.bAutoLogIssues значение false
231   Если (NiagaraCacheSection->Params.SimCache->WriteFrame(SystemToRecord.Get(), FeedbackContext))
233     Если (!bRecordedFirstFrame)
236       Вызывает NiagaraCacheSection->SetStartFrame(RecordingFrameNumber)
237       Записывает в bRecordedFirstFrame значение true
241     Вызывает NiagaraCacheSection->SetEndFrame(RecordingFrameNumber)
243     Записывает в LastRecordedFrame значение RecordingFrameNumber
246   Перебор — for (const FString& Warning : FeedbackContext.Warnings)
248     Вызывает UE_LOGF(LogNiagaraSimCachingEditor, Warning, "Recording sim cache for frame %i: %ls", RecordingFrameNumber.Value, *Warning)
251   Перебор — for (const FString& Error : FeedbackContext.Errors)
253     Вызывает UE_LOGF(LogNiagaraSimCachingEditor, Warning, "Unable to record sim cache for frame %i: %ls", RecordingFrameNumber.Value, *Error)
257 Если (bRequestFinalize)
259   Вызывает GEngine->OnPostEditorTick().Remove(PostEditorTickHandle)
260   Вызывает PostEditorTickHandle.Reset()
262   Если (NiagaraCacheTrack.IsValid())
264     Записывает в NiagaraCacheTrack->bIsRecording значение false
267   Если (NiagaraCacheSection.IsValid())
270     Вызывает NiagaraCacheSection->Params.SimCache->EndWrite(true)
273     Вызывает NiagaraCacheSection->SetIsActive(true)
```

<a id="sym-404085"></a>

## AcquireNiagaraComponentFromObjectGuid

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 41 · function

```
UNiagaraComponent * AcquireNiagaraComponentFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

AST · строки 41–45

```
43 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(Guid) : nullptr;
44 Возвращает Cast<UNiagaraComponent>(BoundObject)
```

<a id="sym-404086"></a>

## FNiagaraCacheSection::FNiagaraCacheSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 47 · function

```
FNiagaraCacheSection::FNiagaraCacheSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 47–52

```
48 Инициализирует — : Section(*CastChecked<UMovieSceneNiagaraCacheSection>(&InSection)) , Sequencer(InSequencer) , InitialFirstLoopStartOffsetDuringResize(0) , InitialStartTimeDuringResize(0)
52 Пустое тело функции.
```

<a id="sym-404087"></a>

## FNiagaraCacheSection::GetSectionObject

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 54 · function

```
UMovieSceneSection * FNiagaraCacheSection::GetSectionObject()
```

Применяет унарный оператор & к Section и возвращает результат.

AST · строки 54–57

```
56 Возвращает &Section
```

<a id="sym-404088"></a>

## FNiagaraCacheSection::GetSectionTitle

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 59 · function

```
FText FNiagaraCacheSection::GetSectionTitle() const
```

AST · строки 59–69

```
61 Если (Section.Params.SimCache != nullptr)
63   Объявляет — FNumberFormattingOptions FormatOptions;
64   Записывает в FormatOptions.MaximumFractionalDigits значение 1
65   Возвращает FText::Format(FText::FromString("Sim Cache ({0} frames/{1}s)"), Section.Params.SimCache->GetNumFrames(), FText::AsNumber(Section.Params.SimCache->GetDurationSeconds(), &FormatOptions))
68 Возвращает LOCTEXT("NoNiagaraCacheSection", "No NiagaraCache")
```

<a id="sym-404089"></a>

## FNiagaraCacheSection::GetSectionHeight

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 71 · function

```
float FNiagaraCacheSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

Возвращает результат ViewDensity.UniformHeight.Get с аргументами NiagaraCacheEditorConstants::AnimationTrackHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает ViewDensity.UniformHeight.Get(NiagaraCacheEditorConstants::AnimationTrackHeight)
```

<a id="sym-404090"></a>

## FNiagaraCacheSection::OnPaintSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 76 · function

```
int32 FNiagaraCacheSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 76–187

```
78 Объявляет — using namespace UE::Sequencer;
80 Объявляет — const ESlateDrawEffect DrawEffects = Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
82 Объявляет — const FTimeToPixel& TimeToPixelConverter = Painter.GetTimeConverter();
84 Объявляет — int32 LayerId = Painter.PaintSectionBackground();
86 Объявляет — static const FSlateBrush* GenericDivider = FAppStyle::GetBrush("Sequencer.GenericDivider");
88 Если (!Section.HasStartFrame() || !Section.HasEndFrame())
90   Возвращает LayerId
93 Объявляет — FFrameRate TickResolution = TimeToPixelConverter.GetTickResolution();
96 Объявляет — const float AnimPlayRate = FMath::IsNearlyZero(Section.Params.PlayRate) ? 1.0f : Section.Params.PlayRate;
97 Объявляет — const float Duration = Section.Params.GetSequenceLength();
98 Объявляет — const float SeqLength = Duration - TickResolution.AsSeconds(Section.Params.StartFrameOffset + Section.Params.EndFrameOffset) / AnimPlayRate;
99 Объявляет — const float FirstLoopSeqLength = SeqLength - TickResolution.AsSeconds(Section.Params.FirstLoopStartFrameOffset) / AnimPlayRate;
101 Если (!FMath::IsNearlyZero(SeqLength, KINDA_SMALL_NUMBER) && SeqLength > 0 && Section.Params.SectionStretchMode == ENiagaraSimCacheSectionStretchMode::Repeat)
103   Объявляет — float MaxOffset = Section.GetRange().Size<FFrameTime>() / TickResolution;
104   Объявляет — float OffsetTime = FirstLoopSeqLength;
105   Объявляет — float StartTime = Section.GetInclusiveStartFrame() / TickResolution;
107   Цикл с условием — while (OffsetTime < MaxOffset)
109     Объявляет — float OffsetPixel = TimeToPixelConverter.SecondsToPixel(StartTime + OffsetTime) - TimeToPixelConverter.SecondsToPixel(StartTime);
111     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId, Painter.SectionGeometry.MakeChild( FVector2D(2.f, Painter.SectionGeometry.Size.Y - 2.f), FSlateLayoutTransform(FVector2D(OffsetPixel, 1.f)) ).ToPaintGeometry(), GenericDivider, DrawEffects )
122     Обновляет OffsetTime операцией += с SeqLength
126 Объявляет — TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
127 Если (Painter.bIsSelected && SequencerPtr.IsValid())
129   Объявляет — FFrameTime CurrentTime = SequencerPtr->GetLocalTime().Time;
130   Если (Section.GetRange().Contains(CurrentTime.FrameNumber) && Section.Params.SimCache != nullptr)
132     Объявляет — const float Time = TimeToPixelConverter.FrameToPixel(CurrentTime);
134     Объявляет — UNiagaraSimCache* NiagaraCache = Section.Params.SimCache;
135     Объявляет — int32 NumFrames = NiagaraCache ? NiagaraCache->GetNumFrames() : 0;
138     Объявляет — const float AnimTime = Section.MapTimeToAnimation(Duration, CurrentTime, TickResolution);
139     Объявляет — int32 FrameTime = Duration ? FMath::FloorToFloat((AnimTime / Duration) * NumFrames) + 1 : 0;
140     Если (Section.Params.SectionStretchMode == ENiagaraSimCacheSectionStretchMode::TimeDilate && Duration)
142       Объявляет — float Frames = (Section.GetExclusiveEndFrame() - Section.GetInclusiveStartFrame()).Value;
143       Объявляет — float NormalizedAge = (CurrentTime.FrameNumber - Section.GetInclusiveStartFrame()).Value / Frames;
144       Записывает в FrameTime значение FMath::FloorToFloat(NormalizedAge * NumFrames) + 1
146     Объявляет — FString FrameString = FString::FromInt(FrameTime);
148     Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
149     Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
150     Объявляет — FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
153     Объявляет — static constexpr float TextOffsetPx = 10.f;
154     Объявляет — bool bDrawLeft = (Painter.SectionGeometry.Size.X - Time) < (TextSize.X + 22.f) - TextOffsetPx;
155     Объявляет — float TextPosition = bDrawLeft ? Time - TextSize.X - TextOffsetPx : Time + TextOffsetPx;
157     Объявляет — constexpr float MajorTickHeight = 7.0f;
158     Объявляет — FVector2D TextOffset(TextPosition, Painter.SectionGeometry.Size.Y - (MajorTickHeight + TextSize.Y));
160     Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
161     Объявляет — const FVector2D BoxPadding = FVector2D(4.0f, 2.0f);
164     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId + 100, Painter.SectionGeometry.ToPaintGeometry(TextSize + 2.0f * BoxPadding, FSlateLayoutTransform(TextOffset - BoxPadding)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
173     Вызывает FSlateDrawElement::MakeText( Painter.DrawElements, LayerId + 101, Painter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, DrawEffects, DrawColor )
186 Возвращает LayerId
```

<a id="sym-404091"></a>

## FNiagaraCacheSection::BeginResizeSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 189 · function

```
void FNiagaraCacheSection::BeginResizeSection()
```

AST · строки 189–193

```
191 Записывает в InitialFirstLoopStartOffsetDuringResize значение Section.Params.FirstLoopStartFrameOffset
192 Записывает в InitialStartTimeDuringResize значение Section.HasStartFrame() ? Section.GetInclusiveStartFrame() : 0
```

<a id="sym-404092"></a>

## FNiagaraCacheSection::UpdateSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 195 · function

```
void FNiagaraCacheSection::UpdateSection(FFrameNumber & UpdateTime) const
```

AST · строки 195–217

```
197 Объявляет — const FFrameRate FrameRate = Section.GetTypedOuter<UMovieScene>()->GetTickResolution();
198 Объявляет — FFrameNumber StartOffset = FrameRate.AsFrameNumber((UpdateTime - InitialStartTimeDuringResize) / FrameRate * Section.Params.PlayRate);
200 Обновляет StartOffset операцией += с InitialFirstLoopStartOffsetDuringResize
202 Если (StartOffset < 0)
205   Записывает в UpdateTime значение UpdateTime - StartOffset
207   Записывает в StartOffset значение FFrameNumber(0)
209 Иначе
212   Объявляет — const FFrameNumber SeqLength = FrameRate.AsFrameNumber(Section.Params.GetSequenceLength()) - Section.Params.StartFrameOffset - Section.Params.EndFrameOffset;
213   Записывает в StartOffset значение StartOffset % SeqLength
216 Записывает в Section.Params.FirstLoopStartFrameOffset значение StartOffset
```

<a id="sym-404093"></a>

## FNiagaraCacheSection::ResizeSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 219 · function

```
void FNiagaraCacheSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

AST · строки 219–228

```
222 Если (ResizeMode == SSRM_LeadingEdge)
224   Вызывает UpdateSection(ResizeTime)
227 Вызывает ISequencerSection::ResizeSection(ResizeMode, ResizeTime)
```

<a id="sym-404094"></a>

## FNiagaraCacheSection::BeginSlipSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 230 · function

```
void FNiagaraCacheSection::BeginSlipSection()
```

Передаёт управление BeginResizeSection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает BeginResizeSection()
```

<a id="sym-404095"></a>

## FNiagaraCacheSection::SlipSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 235 · function

```
void FNiagaraCacheSection::SlipSection(FFrameNumber SlipTime)
```

AST · строки 235–240

```
237 Вызывает UpdateSection(SlipTime)
239 Вызывает ISequencerSection::SlipSection(SlipTime)
```

<a id="sym-404096"></a>

## FNiagaraCacheSection::BeginDilateSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 242 · function

```
void FNiagaraCacheSection::BeginDilateSection()
```

Выполняет присваивание Section.PreviousPlayRate из Section.Params.PlayRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–245

```
244 Записывает в Section.PreviousPlayRate значение Section.Params.PlayRate
```

<a id="sym-404097"></a>

## FNiagaraCacheSection::DilateSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 246 · function

```
void FNiagaraCacheSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

AST · строки 246–250

```
248 Записывает в Section.Params.PlayRate значение Section.PreviousPlayRate / DilationFactor
249 Вызывает Section.SetRange(NewRange)
```

<a id="sym-404098"></a>

## FNiagaraCacheTrackEditor::FNiagaraCacheTrackEditor

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 252 · function

```
FNiagaraCacheTrackEditor::FNiagaraCacheTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 252–254

```
253 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
254 Пустое тело функции.
```

<a id="sym-404099"></a>

## FNiagaraCacheTrackEditor::CreateTrackEditor

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 256 · function

```
TSharedRef<ISequencerTrackEditor> FNiagaraCacheTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 256–259

```
258 Возвращает MakeShareable(new FNiagaraCacheTrackEditor(InSequencer))
```

<a id="sym-404100"></a>

## FNiagaraCacheTrackEditor::SupportsSequence

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 261 · function

```
bool FNiagaraCacheTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 261–269

```
263 Если (InSequence && InSequence->IsTrackSupported(UMovieSceneNiagaraCacheTrack::StaticClass()) == ETrackSupport::NotSupported)
265   Возвращает false
268 Возвращает InSequence && InSequence->IsA(ULevelSequence::StaticClass())
```

<a id="sym-404101"></a>

## FNiagaraCacheTrackEditor::SupportsType

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 271 · function

```
bool FNiagaraCacheTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 271–274

```
273 Возвращает Type == UMovieSceneNiagaraCacheTrack::StaticClass()
```

<a id="sym-404102"></a>

## FNiagaraCacheTrackEditor::MakeSectionInterface

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 276 · function

```
TSharedRef<ISequencerSection> FNiagaraCacheTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 276–281

```
278 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
280 Возвращает MakeShareable(new FNiagaraCacheSection(SectionObject, GetSequencer()))
```

<a id="sym-404103"></a>

## FNiagaraCacheTrackEditor::GetDisplayName

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 283 · function

```
FText FNiagaraCacheTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "NiagaraCacheTrackEditor_DisplayName", "Niagara". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает LOCTEXT("NiagaraCacheTrackEditor_DisplayName", "Niagara")
```

<a id="sym-404104"></a>

## FNiagaraCacheTrackEditor::BuildObjectBindingTrackMenu

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 288 · function

```
void FNiagaraCacheTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 288–310

```
290 Если (ObjectClass->IsChildOf(UNiagaraComponent::StaticClass()) || ObjectClass->IsChildOf(AActor::StaticClass()))
292   Если (ObjectBindings.Num() > 0)
294     Если (AcquireNiagaraComponentFromObjectGuid(ObjectBindings[0], GetSequencer()))
296       Объявляет — UMovieSceneTrack* Track = nullptr;
298       Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "AddNiagaraCache", "Niagara Cache"), NSLOCTEXT("Sequencer", "AddNiagaraCacheTooltip", "Adds a Niagara Cache track."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FNiagaraCacheTrackEditor::BuildNiagaraCacheTrack, ObjectBindings, Track) ) )
```

<a id="sym-404105"></a>

## FNiagaraCacheTrackEditor::BuildTrackContextMenu

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 312 · function

```
void FNiagaraCacheTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 312–378

```
314 Вызывает MenuBuilder.BeginSection("CacheActions", LOCTEXT("CacheActions", "Cache Actions"))
316 Если (UMovieSceneNiagaraCacheTrack* CacheTrack = Cast<UMovieSceneNiagaraCacheTrack>(Track))
318   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateAssetFromThisCache", "Save Cache To Asset"), LOCTEXT("CreateAssetFromThisCacheToolTip", "Create a simulation cache asset from this track's simulation data. This is especially useful if the cached data is very big or should be iterated on outside of sequencer.\nOnly enabled if there is valid cache data available and it's not already saved in an asset."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([CacheTrack]() { UMovieSceneNiagaraCacheSection* CacheSection = Cast<UMovieSceneNiagaraCacheSection>(CacheTrack->GetAllSections()[0]); UNiagaraSimCache* SimCacheToSave = CacheSection->Params.SimCache; const FString PackagePath = FPackageName::GetLongPackagePath(SimCacheToSave->GetOutermost()->GetName()); const FName CacheName = FName(CacheTrack->GetDisplayName().ToString()); FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools"); // Duplicate and Save the sim cache. UNiagaraSimCache* CreatedAsset = Cast<UNiagaraSimCache>(AssetToolsModule.Get().DuplicateAssetWithDialogAndTitle(CacheName.ToString(), PackagePath, SimCacheToSave, LOCTEXT("CreateCacheAssetDialogTitle", "Save Sim Cache As"))); if (CreatedAsset != nullptr) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CreatedAsset); // Replace existing cache with asset FScopedTransaction ScopedTransaction(LOCTEXT("CreateAssetFromCache", "Create asset from cache")); CacheSection->Modify(); CacheSection->Params.SimCache = CreatedAsset; } }), FCanExecuteAction::CreateLambda( [CacheTrack]() { TArray<UMovieSceneSection*> Sections = CacheTrack->GetAllSections(); if (Sections.Num() == 1) { if (UMovieSceneNiagaraCacheSection* CacheSection = Cast<UMovieSceneNiagaraCacheSection>(Sections[0])) { return CacheSection->Params.SimCache && !CacheSection->Params.SimCache->IsEmpty() && !CacheSection->Params.SimCache->IsAsset(); } } return false; } ) ) )
362   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RecordCache", "Record cache"), LOCTEXT("RecordCacheToolTip", "Refresh the data in the selected cache tracks by playing the sequence and recording the Niagara system."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { UCacheTrackRecorder::RecordSelectedTracks(GetSequencer()); }), FCanExecuteAction::CreateUObject(CacheTrack, &UMovieSceneNiagaraCacheTrack::IsCacheRecordingAllowed) ) )
377 Вызывает MenuBuilder.EndSection()
```

<a id="sym-404106"></a>

## FNiagaraCacheTrackEditor::BuildTrackContextMenu::__anon41518e520102

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 324 · function

```
FNiagaraCacheTrackEditor::BuildTrackContextMenu::__anon41518e520102()
```

Лямбда AST · строки 324–344

```
323 Захват лямбды — [CacheTrack]
325 Объявляет — UMovieSceneNiagaraCacheSection* CacheSection = Cast<UMovieSceneNiagaraCacheSection>(CacheTrack->GetAllSections()[0]);
326 Объявляет — UNiagaraSimCache* SimCacheToSave = CacheSection->Params.SimCache;
328 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(SimCacheToSave->GetOutermost()->GetName());
329 Объявляет — const FName CacheName = FName(CacheTrack->GetDisplayName().ToString());
331 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
334 Объявляет — UNiagaraSimCache* CreatedAsset = Cast<UNiagaraSimCache>(AssetToolsModule.Get().DuplicateAssetWithDialogAndTitle(CacheName.ToString(), PackagePath, SimCacheToSave, LOCTEXT("CreateCacheAssetDialogTitle", "Save Sim Cache As")));
335 Если (CreatedAsset != nullptr)
337   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CreatedAsset)
340   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("CreateAssetFromCache", "Create asset from cache"));
341   Вызывает CacheSection->Modify()
342   Записывает в CacheSection->Params.SimCache значение CreatedAsset
```

<a id="sym-404107"></a>

## FNiagaraCacheTrackEditor::BuildTrackContextMenu::__anon41518e520202

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 347 · function

```
FNiagaraCacheTrackEditor::BuildTrackContextMenu::__anon41518e520202()
```

Лямбда AST · строки 347–357

```
346 Захват лямбды — [CacheTrack]
348 Объявляет — TArray<UMovieSceneSection*> Sections = CacheTrack->GetAllSections();
349 Если (Sections.Num() == 1)
351   Если (UMovieSceneNiagaraCacheSection* CacheSection = Cast<UMovieSceneNiagaraCacheSection>(Sections[0]))
353     Возвращает CacheSection->Params.SimCache && !CacheSection->Params.SimCache->IsEmpty() && !CacheSection->Params.SimCache->IsAsset()
356 Возвращает false
```

<a id="sym-404108"></a>

## FNiagaraCacheTrackEditor::BuildTrackContextMenu::__anon41518e520302

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 368 · function

```
FNiagaraCacheTrackEditor::BuildTrackContextMenu::__anon41518e520302()
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [this]
369 Вызывает UCacheTrackRecorder::RecordSelectedTracks(GetSequencer())
```

<a id="sym-404109"></a>

## FNiagaraCacheTrackEditor::BuildNiagaraCacheTrack

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 380 · function

```
void FNiagaraCacheTrackEditor::BuildNiagaraCacheTrack(TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track)
```

AST · строки 380–396

```
382 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
384 Если (SequencerPtr.IsValid())
386   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNiagaraCache_Transaction", "Add Niagara Cache"));
388   Перебор — for (FGuid ObjectBinding : ObjectBindings)
390     Если (UNiagaraComponent* NiagaraComponent = AcquireNiagaraComponentFromObjectGuid(ObjectBinding, SequencerPtr))
392       Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FNiagaraCacheTrackEditor::AddKeyInternal, NiagaraComponent, Track))
```

<a id="sym-404110"></a>

## FNiagaraCacheTrackEditor::AddKeyInternal

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 398 · function

```
FKeyPropertyResult FNiagaraCacheTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UNiagaraComponent * NiagaraComponent,UMovieSceneTrack * Track)
```

AST · строки 398–434

```
400 Объявляет — FKeyPropertyResult KeyPropertyResult;
402 Объявляет — const FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(NiagaraComponent);
403 Объявляет — const FGuid ObjectHandle = HandleResult.Handle;
404 Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
405 Если (ObjectHandle.IsValid())
407   Если (!Track)
409     Записывает в Track значение AddTrack(GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene(), ObjectHandle, UMovieSceneNiagaraCacheTrack::StaticClass(), NAME_None)
410     Записывает в KeyPropertyResult.bTrackCreated значение true
413   Если (ensure(Track))
415     Вызывает Track->Modify()
417     Объявляет — UMovieSceneNiagaraCacheTrack* CacheTrack = Cast<UMovieSceneNiagaraCacheTrack>(Track);
418     Объявляет — UMovieSceneSection* NewSection = CacheTrack->AddNewAnimation(KeyTime, NiagaraComponent);
419     Записывает в KeyPropertyResult.bTrackModified значение true
420     Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
422     Если (NiagaraComponent->GetAsset())
424       Вызывает CacheTrack->SetDisplayName(FText::Format(LOCTEXT("NiagaraCacheTrack_Name", "{0} Sim Cache"), FText::FromName(NiagaraComponent->GetAsset()->GetFName())))
427     Вызывает GetSequencer()->EmptySelection()
428     Вызывает GetSequencer()->SelectSection(NewSection)
429     Вызывает GetSequencer()->ThrobSectionSelection()
433 Возвращает KeyPropertyResult
```

<a id="sym-404111"></a>

## FNiagaraCacheTrackEditor::RecordCacheTrack

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 436 · function

```
FReply FNiagaraCacheTrackEditor::RecordCacheTrack(IMovieSceneCachedTrack * Track)
```

AST · строки 436–440

```
438 Вызывает UCacheTrackRecorder::RecordCacheTrack(Track, GetSequencer())
439 Возвращает FReply::Handled()
```

<a id="sym-404112"></a>

## FNiagaraCacheTrackEditor::IsCacheTrackOutOfDate

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 442 · function

```
bool FNiagaraCacheTrackEditor::IsCacheTrackOutOfDate(UMovieSceneTrack * Track)
```

AST · строки 442–458

```
444 Если (UMovieSceneNiagaraCacheTrack* NiagaraTrack = Cast<UMovieSceneNiagaraCacheTrack>(Track))
446   Перебор — for (UMovieSceneSection* Section : NiagaraTrack->GetAllSections())
448     Если (UMovieSceneNiagaraCacheSection* NiagaraCacheSection = Cast<UMovieSceneNiagaraCacheSection>(Section))
450       Если (NiagaraCacheSection->bCacheOutOfDate)
452         Возвращает true
457 Возвращает false
```

<a id="sym-404113"></a>

## FNiagaraCacheTrackEditor::HasConflictingLifecycleTrack

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 460 · function

```
bool FNiagaraCacheTrackEditor::HasConflictingLifecycleTrack(UMovieSceneTrack * CacheTrack) const
```

AST · строки 460–493

```
462 Объявляет — const UMovieScene* MovieScene = GetMovieSceneSequence()->GetMovieScene();
463 Объявляет — FFrameNumber PlaybackStartFrame = MovieScene->GetPlaybackRange().GetLowerBoundValue();
464 Объявляет — const TArray<FMovieSceneBinding>& SceneBindings = MovieScene->GetBindings();
466 Перебор — for (const FMovieSceneBinding& Binding : SceneBindings)
468   Объявляет — TArray<UMovieSceneTrack*> ComponentTracks = Binding.GetTracks();
470   Если (ComponentTracks.Contains(CacheTrack))
472     Перебор — for (UMovieSceneTrack* Track : ComponentTracks)
474       Если (UMovieSceneNiagaraSystemTrack* SystemTrack = Cast<UMovieSceneNiagaraSystemTrack>(Track))
476         Если (SystemTrack->IsEvalDisabled() == false)
478           Перебор — for (UMovieSceneSection* Section : SystemTrack->GetAllSections())
481             Объявляет — UMovieSceneNiagaraSystemSpawnSection* SpawnSection = Cast<UMovieSceneNiagaraSystemSpawnSection>(Section);
482             Если (SpawnSection && SpawnSection->GetAgeUpdateMode() == ENiagaraAgeUpdateMode::TickDeltaTime && SpawnSection->GetInclusiveStartFrame() == PlaybackStartFrame)
484               Возвращает true
492 Возвращает false
```

<a id="sym-404114"></a>

## FNiagaraCacheTrackEditor::GetCacheTrackWarnings

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 495 · function

```
FText FNiagaraCacheTrackEditor::GetCacheTrackWarnings(UMovieSceneTrack * Track) const
```

AST · строки 495–507

```
497 Объявляет — TArray<FText> Warnings;
498 Если (HasConflictingLifecycleTrack(Track))
500   Вызывает Warnings.Add(LOCTEXT("AddNiagaraCache_LifecycleTrackWarn", "The system life cycle track associated with this cache track is not set up well for cache recording.\nEither (1) set it to use desired age mode or (2) move it so it starts on a different frame than the sequence playback (e.g. one frame earlier)."))
502 Если (IsCacheTrackOutOfDate(Track))
504   Вызывает Warnings.Add(LOCTEXT("AddNiagaraCache_OutOfDate", "This cache track is out of date, as it's properties were changed after recording. Consider re-recording the cached data."))
506 Возвращает FText::Join(FText::FromString("\n\n"), Warnings)
```

<a id="sym-404115"></a>

## FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 509 · function

```
TSharedPtr<SWidget> FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

AST · строки 509–634

```
511 Объявляет — using namespace UE::Sequencer;
513 Если (ColumnName == FCommonOutlinerNames::Edit)
515   Объявляет — TViewModelPtr<IObjectBindingExtension> ObjectBindingModel = Params.ViewModel->FindAncestorOfType<IObjectBindingExtension>();
516   Объявляет — FGuid ObjectBinding = ObjectBindingModel ? ObjectBindingModel->GetObjectGuid() : FGuid();
518   Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
519   Объявляет — FWeakObjectPtr BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding) : nullptr;
522   Объявляет — UMovieSceneTrack* Track = nullptr;
523   Если (TViewModelPtr<ITrackExtension> TrackModel = Params.ViewModel->FindAncestorOfType<ITrackExtension>(true))
525     Записывает в Track значение TrackModel->GetTrack()
529   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2, 0, 2, 0) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("NiagaraCacheTrack_RecordCache", "Refresh the data in this cache by playing the sequence and recording the Niagara system.")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(2) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsEnabled_Lambda([Track]() { IMovieSceneCachedTrack* CachedTrack = Cast<IMovieSceneCachedTrack>(Track); return CachedTrack && CachedTrack->IsCacheRecordingAllowed(); }) .OnClicked(this, &FNiagaraCacheTrackEditor::RecordCacheTrack, Cast<IMovieSceneCachedTrack>(Track)) [ SNew(SImage) .Image(FNiagaraSimCachingEditorStyle::Get().GetBrush( "Niagara.SimCaching.RecordIconSmall")) ] ] + SHorizontalBox::Slot() .Padding(2, 0, 2, 0) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .ToolTipText_Raw(this, &FNiagaraCacheTrackEditor::GetCacheTrackWarnings, Track) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor")) .Visibility_Lambda([Track, this]() { if (IsCacheTrackOutOfDate(Track) || HasConflictingLifecycleTrack(Track)) { return EVisibility::Visible; } return EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .Padding(2, 0, 2, 0) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .ToolTipText(LOCTEXT("AddNiagaraCache_InvalidCache", "The cache used by this track does not fit the Niagara component and will be ignored. Re-Record the sim cache or select a different one.")) .Image(FAppStyle::Get().GetBrush("Icons.ErrorWithColor")) .Visibility_Lambda([Track, BoundObject]() { if (BoundObject.IsValid() && BoundObject.Get()->IsA(UNiagaraComponent::StaticClass())) { UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(BoundObject.Get()); if (UMovieSceneNiagaraCacheTrack* NiagaraTrack = Cast<UMovieSceneNiagaraCacheTrack>(Track)) { for (UMovieSceneSection* Section : NiagaraTrack->GetAllSections()) { if (UMovieSceneNiagaraCacheSection* NiagaraCacheSection = Cast<UMovieSceneNiagaraCacheSection>(Section)) { if (NiagaraCacheSection->Params.SimCache && !NiagaraCacheSection->Params.SimCache->IsEmpty() && !NiagaraCacheSection->Params.SimCache->CanRead(NiagaraComponent->GetAsset())) { return EVisibility::Visible; } } } } } return EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .Padding(2, 0, 2, 0) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .ToolTipText(LOCTEXT("NiagaraCache_Active", "This track is currently providing cached data to the Niagara component, no simulation is running.")) .Image(FSlateIconFinder::FindIconForClass(UNiagaraSimCache::StaticClass()).GetIcon()) .ColorAndOpacity(FNiagaraSimCachingEditorStyle::Get().GetColor("Niagara.SimCaching.StatusIcon.Color")) .Visibility_Lambda([Track, BoundObject]() { if (BoundObject.IsValid() && BoundObject.Get()->IsA(UNiagaraComponent::StaticClass())) { UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(BoundObject.Get()); if (UMovieSceneNiagaraCacheTrack* NiagaraTrack = Cast<UMovieSceneNiagaraCacheTrack>(Track)) { for (UMovieSceneSection* Section : NiagaraTrack->GetAllSections()) { if (UMovieSceneNiagaraCacheSection* NiagaraCacheSection = Cast<UMovieSceneNiagaraCacheSection>(Section)) { if (!NiagaraTrack->IsEvalDisabled() && NiagaraCacheSection->Params.SimCache && NiagaraCacheSection->Params.SimCache->CanRead(NiagaraComponent->GetAsset()) && NiagaraComponent->GetSimCache() == NiagaraCacheSection->Params.SimCache && NiagaraComponent->IsActive()) { return EVisibility::Visible; } } } } } return EVisibility::Collapsed; }) ]
633 Возвращает FMovieSceneTrackEditor::BuildOutlinerColumnWidget(Params, ColumnName)
```

<a id="sym-404116"></a>

## FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget::__anon41518e520402

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 543 · function

```
FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget::__anon41518e520402()
```

Лямбда AST · строки 543–546

```
542 Захват лямбды — [Track]
544 Объявляет — IMovieSceneCachedTrack* CachedTrack = Cast<IMovieSceneCachedTrack>(Track);
545 Возвращает CachedTrack && CachedTrack->IsCacheRecordingAllowed()
```

<a id="sym-404117"></a>

## FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget::__anon41518e520502

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 562 · function

```
FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget::__anon41518e520502()
```

Лямбда AST · строки 562–568

```
561 Захват лямбды — [Track, this]
563 Если (IsCacheTrackOutOfDate(Track) || HasConflictingLifecycleTrack(Track))
565   Возвращает EVisibility::Visible
567 Возвращает EVisibility::Collapsed
```

<a id="sym-404118"></a>

## FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget::__anon41518e520602

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 579 · function

```
FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget::__anon41518e520602()
```

Лямбда AST · строки 579–598

```
578 Захват лямбды — [Track, BoundObject]
580 Если (BoundObject.IsValid() && BoundObject.Get()->IsA(UNiagaraComponent::StaticClass()))
582   Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(BoundObject.Get());
583   Если (UMovieSceneNiagaraCacheTrack* NiagaraTrack = Cast<UMovieSceneNiagaraCacheTrack>(Track))
585     Перебор — for (UMovieSceneSection* Section : NiagaraTrack->GetAllSections())
587       Если (UMovieSceneNiagaraCacheSection* NiagaraCacheSection = Cast<UMovieSceneNiagaraCacheSection>(Section))
589         Если (NiagaraCacheSection->Params.SimCache && !NiagaraCacheSection->Params.SimCache->IsEmpty() && !NiagaraCacheSection->Params.SimCache->CanRead(NiagaraComponent->GetAsset()))
591           Возвращает EVisibility::Visible
597 Возвращает EVisibility::Collapsed
```

<a id="sym-404119"></a>

## FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget::__anon41518e520702

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 610 · function

```
FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget::__anon41518e520702()
```

Лямбда AST · строки 610–629

```
609 Захват лямбды — [Track, BoundObject]
611 Если (BoundObject.IsValid() && BoundObject.Get()->IsA(UNiagaraComponent::StaticClass()))
613   Объявляет — UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(BoundObject.Get());
614   Если (UMovieSceneNiagaraCacheTrack* NiagaraTrack = Cast<UMovieSceneNiagaraCacheTrack>(Track))
616     Перебор — for (UMovieSceneSection* Section : NiagaraTrack->GetAllSections())
618       Если (UMovieSceneNiagaraCacheSection* NiagaraCacheSection = Cast<UMovieSceneNiagaraCacheSection>(Section))
620         Если (!NiagaraTrack->IsEvalDisabled() && NiagaraCacheSection->Params.SimCache && NiagaraCacheSection->Params.SimCache->CanRead(NiagaraComponent->GetAsset()) && NiagaraComponent->GetSimCache() == NiagaraCacheSection->Params.SimCache && NiagaraComponent->IsActive())
622           Возвращает EVisibility::Visible
628 Возвращает EVisibility::Collapsed
```

<a id="sym-404120"></a>

## FNiagaraCacheTrackEditor::GetIconBrush

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Private/Sequencer/NiagaraCacheTrackEditor.cpp, строка 636 · function

```
const FSlateBrush * FNiagaraCacheTrackEditor::GetIconBrush() const
```

AST · строки 636–639

```
638 Возвращает FSlateIconFinder::FindIconForClass(UNiagaraSimCache::StaticClass()).GetIcon()
```

<a id="sym-404121"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Niagara/NiagaraSimCachingEditorPlugin.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNiagaraSimCachingEditor,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-404122"></a>

## INiagaraSimCachingEditorPlugin::StartupModule

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Niagara/NiagaraSimCachingEditorPlugin.h, строка 27 · prototype

```
void INiagaraSimCachingEditorPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0405.md#sym-404067)

<a id="sym-404123"></a>

## INiagaraSimCachingEditorPlugin::ShutdownModule

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Niagara/NiagaraSimCachingEditorPlugin.h, строка 28 · prototype

```
void INiagaraSimCachingEditorPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0405.md#sym-404068)

<a id="sym-404124"></a>

## INiagaraSimCachingEditorPlugin::Get

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Niagara/NiagaraSimCachingEditorPlugin.h, строка 36 · function

```
INiagaraSimCachingEditorPlugin & INiagaraSimCachingEditorPlugin::Get()
```

Границы Ctags · строки 36–39

```
38 Возвращает FModuleManager::LoadModuleChecked<INiagaraSimCachingEditorPlugin>("NiagaraSimCachingEditorPlugin")
```

<a id="sym-404125"></a>

## INiagaraSimCachingEditorPlugin::IsAvailable

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Niagara/NiagaraSimCachingEditorPlugin.h, строка 46 · function

```
bool INiagaraSimCachingEditorPlugin::IsAvailable()
```

AST · строки 46–46

```
46 Возвращает FModuleManager::Get().IsModuleLoaded("NiagaraSimCachingEditorPlugin")
```

<a id="sym-404126"></a>

## FMovieSceneNiagaraTrackRecorderFactory::~FMovieSceneNiagaraTrackRecorderFactory

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 24 · prototype

```
FMovieSceneNiagaraTrackRecorderFactory::~FMovieSceneNiagaraTrackRecorderFactory()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-404127"></a>

## FMovieSceneNiagaraTrackRecorderFactory::CanRecordObject

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 27 · prototype

```
UE_API bool FMovieSceneNiagaraTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404074)

Комментарий исходника

```
~Begin IMovieSceneTrackRecorderFactory Interface
```

<a id="sym-404128"></a>

## FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 28 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404075)

<a id="sym-404129"></a>

## FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForCacheTrack

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 29 · prototype

```
UE_API class UMovieSceneTrackRecorder * FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForCacheTrack(IMovieSceneCachedTrack * CachedTrack,const TObjectPtr<ULevelSequence> & Sequence,const TSharedPtr<ISequencer> & Sequencer) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404076)

<a id="sym-404130"></a>

## FMovieSceneNiagaraTrackRecorderFactory::CanRecordProperty

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 32 · function

```
bool FMovieSceneNiagaraTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-404131"></a>

## FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 33 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieSceneNiagaraTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404077)

<a id="sym-404132"></a>

## FMovieSceneNiagaraTrackRecorderFactory::GetDisplayName

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 34 · function

```
FText FMovieSceneNiagaraTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneNiagaraTrackRecorderFactory", "DisplayName", "Niagara Cache Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает NSLOCTEXT("MovieSceneNiagaraTrackRecorderFactory", "DisplayName", "Niagara Cache Track")
```

<a id="sym-404133"></a>

## UMovieSceneNiagaraTrackRecorder::RecordSampleImpl

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 45 · prototype

```
UE_API void UMovieSceneNiagaraTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentFrameTime)
```

[Разбор связанной реализации](symbols-0405.md#sym-404083)

Комментарий исходника

```
~Begin UMovieSceneTrackRecorder Interface
```

<a id="sym-404134"></a>

## UMovieSceneNiagaraTrackRecorder::FinalizeTrackImpl

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 46 · prototype

```
UE_API void UMovieSceneNiagaraTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0405.md#sym-404082)

<a id="sym-404135"></a>

## UMovieSceneNiagaraTrackRecorder::SetSectionStartTimecodeImpl

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 47 · prototype

```
UE_API void UMovieSceneNiagaraTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

[Разбор связанной реализации](symbols-0405.md#sym-404080)

<a id="sym-404136"></a>

## UMovieSceneNiagaraTrackRecorder::GetMovieSceneSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 48 · prototype

```
UE_API UMovieSceneSection * UMovieSceneNiagaraTrackRecorder::GetMovieSceneSection() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404081)

<a id="sym-404137"></a>

## UMovieSceneNiagaraTrackRecorder::CreateTrackImpl

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 49 · prototype

```
UE_API void UMovieSceneNiagaraTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0405.md#sym-404078)

<a id="sym-404138"></a>

## UMovieSceneNiagaraTrackRecorder::ShouldContinueRecording

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 50 · prototype

```
UE_API bool UMovieSceneNiagaraTrackRecorder::ShouldContinueRecording(const FQualifiedFrameTime & FrameTime) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404079)

<a id="sym-404139"></a>

## UMovieSceneNiagaraTrackRecorder::GetNiagaraCacheTrack

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 54 · function

```
TWeakObjectPtr<UMovieSceneNiagaraCacheTrack> UMovieSceneNiagaraTrackRecorder::GetNiagaraCacheTrack() const
```

AST · строки 54–54

```
54 Возвращает NiagaraCacheTrack
```

<a id="sym-404140"></a>

## UMovieSceneNiagaraTrackRecorder::SetRecordingEnabled

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 57 · prototype

```
UE_API void UMovieSceneNiagaraTrackRecorder::SetRecordingEnabled(bool bEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-404141"></a>

## UMovieSceneNiagaraTrackRecorder::OnRecordFrame

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/MovieSceneNiagaraTrackRecorder.h, строка 58 · prototype

```
UE_API void UMovieSceneNiagaraTrackRecorder::OnRecordFrame(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0405.md#sym-404084)

<a id="sym-404142"></a>

## FNiagaraCacheTrackEditor::FNiagaraCacheTrackEditor

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 22 · prototype

```
FNiagaraCacheTrackEditor::FNiagaraCacheTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0405.md#sym-404098)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-404143"></a>

## FNiagaraCacheTrackEditor::~FNiagaraCacheTrackEditor

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 25 · prototype

```
FNiagaraCacheTrackEditor::~FNiagaraCacheTrackEditor()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-404144"></a>

## FNiagaraCacheTrackEditor::CreateTrackEditor

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 33 · prototype

```
TSharedRef<ISequencerTrackEditor> FNiagaraCacheTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0405.md#sym-404099)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-404145"></a>

## FNiagaraCacheTrackEditor::GetDisplayName

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 38 · prototype

```
FText FNiagaraCacheTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404103)

Комментарий исходника

```
~Begin ISequencerTrackEditor interface
```

<a id="sym-404146"></a>

## FNiagaraCacheTrackEditor::BuildObjectBindingTrackMenu

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 39 · prototype

```
void FNiagaraCacheTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0405.md#sym-404104)

<a id="sym-404147"></a>

## FNiagaraCacheTrackEditor::BuildTrackContextMenu

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 40 · prototype

```
void FNiagaraCacheTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0405.md#sym-404105)

<a id="sym-404148"></a>

## FNiagaraCacheTrackEditor::MakeSectionInterface

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 41 · prototype

```
TSharedRef<ISequencerSection> FNiagaraCacheTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0405.md#sym-404102)

<a id="sym-404149"></a>

## FNiagaraCacheTrackEditor::SupportsSequence

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 42 · prototype

```
bool FNiagaraCacheTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404100)

<a id="sym-404150"></a>

## FNiagaraCacheTrackEditor::SupportsType

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 43 · prototype

```
bool FNiagaraCacheTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404101)

<a id="sym-404151"></a>

## FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 44 · prototype

```
TSharedPtr<SWidget> FNiagaraCacheTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0405.md#sym-404115)

<a id="sym-404152"></a>

## FNiagaraCacheTrackEditor::GetIconBrush

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 45 · prototype

```
const FSlateBrush * FNiagaraCacheTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404120)

<a id="sym-404153"></a>

## FNiagaraCacheTrackEditor::BuildNiagaraCacheTrack

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 51 · prototype

```
void FNiagaraCacheTrackEditor::BuildNiagaraCacheTrack(TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0405.md#sym-404109)

Комментарий исходника

```
Build an internal Niagara cache track
```

<a id="sym-404154"></a>

## FNiagaraCacheTrackEditor::AddKeyInternal

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 54 · prototype

```
FKeyPropertyResult FNiagaraCacheTrackEditor::AddKeyInternal(FFrameNumber KeyTime,class UNiagaraComponent * NiagaraComponent,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0405.md#sym-404110)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey
```

<a id="sym-404155"></a>

## FNiagaraCacheTrackEditor::RecordCacheTrack

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 56 · prototype

```
FReply FNiagaraCacheTrackEditor::RecordCacheTrack(IMovieSceneCachedTrack * Track)
```

[Разбор связанной реализации](symbols-0405.md#sym-404111)

<a id="sym-404156"></a>

## FNiagaraCacheTrackEditor::IsCacheTrackOutOfDate

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 58 · prototype

```
bool FNiagaraCacheTrackEditor::IsCacheTrackOutOfDate(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0405.md#sym-404112)

<a id="sym-404157"></a>

## FNiagaraCacheTrackEditor::HasConflictingLifecycleTrack

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 59 · prototype

```
bool FNiagaraCacheTrackEditor::HasConflictingLifecycleTrack(UMovieSceneTrack * Track) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404113)

<a id="sym-404158"></a>

## FNiagaraCacheTrackEditor::GetCacheTrackWarnings

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 60 · prototype

```
FText FNiagaraCacheTrackEditor::GetCacheTrackWarnings(UMovieSceneTrack * Track) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404114)

<a id="sym-404159"></a>

## FNiagaraCacheSection::FNiagaraCacheSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 71 · prototype

```
FNiagaraCacheSection::FNiagaraCacheSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0405.md#sym-404086)

Комментарий исходника

```
Constructor.
```

<a id="sym-404160"></a>

## FNiagaraCacheSection::GetSectionObject

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 74 · prototype

```
UMovieSceneSection * FNiagaraCacheSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-0405.md#sym-404087)

Комментарий исходника

```
~Begin ISequencerSection interface
```

<a id="sym-404161"></a>

## FNiagaraCacheSection::GetSectionTitle

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 75 · prototype

```
FText FNiagaraCacheSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404088)

<a id="sym-404162"></a>

## FNiagaraCacheSection::GetSectionHeight

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 76 · prototype

```
float FNiagaraCacheSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404089)

<a id="sym-404163"></a>

## FNiagaraCacheSection::OnPaintSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 77 · prototype

```
int32 FNiagaraCacheSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404090)

<a id="sym-404164"></a>

## FNiagaraCacheSection::BeginResizeSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 78 · prototype

```
void FNiagaraCacheSection::BeginResizeSection()
```

[Разбор связанной реализации](symbols-0405.md#sym-404091)

<a id="sym-404165"></a>

## FNiagaraCacheSection::ResizeSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 79 · prototype

```
void FNiagaraCacheSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

[Разбор связанной реализации](symbols-0405.md#sym-404093)

<a id="sym-404166"></a>

## FNiagaraCacheSection::BeginSlipSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 80 · prototype

```
void FNiagaraCacheSection::BeginSlipSection()
```

[Разбор связанной реализации](symbols-0405.md#sym-404094)

<a id="sym-404167"></a>

## FNiagaraCacheSection::SlipSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 81 · prototype

```
void FNiagaraCacheSection::SlipSection(FFrameNumber SlipTime)
```

[Разбор связанной реализации](symbols-0405.md#sym-404095)

<a id="sym-404168"></a>

## FNiagaraCacheSection::BeginDilateSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 82 · prototype

```
void FNiagaraCacheSection::BeginDilateSection()
```

[Разбор связанной реализации](symbols-0405.md#sym-404096)

<a id="sym-404169"></a>

## FNiagaraCacheSection::DilateSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 83 · prototype

```
void FNiagaraCacheSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

[Разбор связанной реализации](symbols-0405.md#sym-404097)

<a id="sym-404170"></a>

## FNiagaraCacheSection::UpdateSection

Plugins/FX/NiagaraSimCaching/Source/NiagaraSimCachingEditor/Public/Sequencer/NiagaraCacheTrackEditor.h, строка 88 · prototype

```
void FNiagaraCacheSection::UpdateSection(FFrameNumber & UpdateTime) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404092)

<a id="sym-404171"></a>

## UNiagaraUIComponent::UNiagaraUIComponent

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIComponent.cpp, строка 10 · function

```
UNiagaraUIComponent::UNiagaraUIComponent()
```

AST · строки 10–20

```
12 Вызывает SetAllowScalability(false)
13 Вызывает SetForceSolo(true)
14 Вызывает SetAgeUpdateMode(ENiagaraAgeUpdateMode::TickDeltaTime)
15 Вызывает SetCanRenderWhileSeeking(true)
16 Вызывает SetMaxSimTime(0.0f)
17 Вызывает SetAutoDestroy(false)
18 Вызывает SetAutoActivate(false)
19 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
```

<a id="sym-404172"></a>

## UNiagaraUIComponent::CreateSceneProxy

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIComponent.cpp, строка 22 · function

```
FPrimitiveSceneProxy * UNiagaraUIComponent::CreateSceneProxy()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–25

```
24 Возвращает nullptr
```

<a id="sym-404173"></a>

## UNiagaraUIComponent::GetRenderData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIComponent.cpp, строка 27 · function

```
const FNiagaraUIRenderData * UNiagaraUIComponent::GetRenderData() const
```

Возвращает результат RenderData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает RenderData.Get()
```

<a id="sym-404174"></a>

## UNiagaraUIComponent::TickComponent

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIComponent.cpp, строка 32 · function

```
void UNiagaraUIComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 32–37

```
34 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
36 Вызывает CreateRenderData()
```

<a id="sym-404175"></a>

## UNiagaraUIComponent::CreateRenderData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIComponent.cpp, строка 39 · function

```
void UNiagaraUIComponent::CreateRenderData()
```

AST · строки 39–79

```
41 Объявляет — FNiagaraSystemInstanceControllerPtr Controller = GetSystemInstanceController();
42 Если (!Controller || !Controller->IsValid())
44   Завершает вызов без значения
47 Объявляет — FNiagaraSystemInstance* Instance = Controller->GetSystemInstance_Unsafe();
48 Если (!Instance)
50   Завершает вызов без значения
53 Объявляет — TUniquePtr<FNiagaraUIRenderData> NewRenderData(new FNiagaraUIRenderData());
54 Перебор — for (const FNiagaraEmitterInstanceRef& EmitterRef : Instance->GetEmitters())
56   Объявляет — FNiagaraEmitterInstance& EmitterInstance = *EmitterRef;
58   Вызывает EmitterInstance.ForEachEnabledRenderer( [&](const UNiagaraRendererProperties* Props) { const UNiagaraUIRendererProperties* UIProperties = Cast<const UNiagaraUIRendererProperties>(Props); FNiagaraUIRendererRenderData* RendererRenderData = UIProperties ? UIProperties->CreateRenderData(EmitterInstance) : nullptr; if (RendererRenderData) { check(RendererRenderData->WeakProperties.Get() != nullptr); NewRenderData->RendererRenderDatas.Emplace(RendererRenderData); } } )
73 Если (NewRenderData->RendererRenderDatas.Num() > 0)
75   Вызывает NewRenderData->RendererRenderDatas.StableSort([](const TUniquePtr<FNiagaraUIRendererRenderData>& DataA, const TUniquePtr<FNiagaraUIRendererRenderData>& DataB) { return DataA->SortOrder < DataB->SortOrder; })
78 Вызывает Swap(RenderData, NewRenderData)
```

<a id="sym-404176"></a>

## UNiagaraUIComponent::CreateRenderData::__anon8193d1500102

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIComponent.cpp, строка 60 · function

```
UNiagaraUIComponent::CreateRenderData::__anon8193d1500102(const UNiagaraRendererProperties* Props)
```

Лямбда AST · строки 60–69

```
59 Захват лямбды — [&]
61 Объявляет — const UNiagaraUIRendererProperties* UIProperties = Cast<const UNiagaraUIRendererProperties>(Props);
62 Объявляет — FNiagaraUIRendererRenderData* RendererRenderData = UIProperties ? UIProperties->CreateRenderData(EmitterInstance) : nullptr;
63 Если (RendererRenderData)
65   Вызывает check(RendererRenderData->WeakProperties.Get() != nullptr)
67   Вызывает NewRenderData->RendererRenderDatas.Emplace(RendererRenderData)
```

<a id="sym-404177"></a>

## UNiagaraUIComponent::CreateRenderData::__anon8193d1500202

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIComponent.cpp, строка 75 · function

```
UNiagaraUIComponent::CreateRenderData::__anon8193d1500202(const TUniquePtr<FNiagaraUIRendererRenderData>& DataA, const TUniquePtr<FNiagaraUIRendererRenderData>& DataB)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — []
75 Возвращает DataA->SortOrder < DataB->SortOrder
```

<a id="sym-404178"></a>

## FNiagaraUIRenderContext::FNiagaraUIRenderContext

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderContext.cpp, строка 9 · function

```
FNiagaraUIRenderContext::FNiagaraUIRenderContext(FMaterialCacheMap & InCacheMap,const FGeometry & InAllottedGeometry)
```

AST · строки 9–16

```
10 Инициализирует — : MaterialHandleCache(InCacheMap) , AllottedGeometry(InAllottedGeometry)
13 Объявляет — const FVector2D GeometrySize = AllottedGeometry.GetLocalSize();
14 Записывает в ScreenOrigin.X значение float(GeometrySize.X) * 0.5f
15 Записывает в ScreenOrigin.Y значение float(GeometrySize.Y) * 0.5f
```

<a id="sym-404179"></a>

## FNiagaraUIRenderContext::GetScratchBuffers

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderContext.cpp, строка 18 · function

```
FNiagaraUIRendererScratchBuffers FNiagaraUIRenderContext::GetScratchBuffers(int32 NumVertices,int32 NumInidices) const
```

AST · строки 18–24

```
20 Вызывает ScratchVertices.SetNumUninitialized(NumVertices, EAllowShrinking::No)
21 Вызывает ScratchIndices.SetNumUninitialized(NumInidices, EAllowShrinking::No)
23 Возвращает FNiagaraUIRendererScratchBuffers { ScratchVertices, ScratchIndices }
```

<a id="sym-404180"></a>

## FNiagaraUIRenderContext::CreateParticleOrderTable

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderContext.cpp, строка 26 · function

```
TConstArrayView<int32> FNiagaraUIRenderContext::CreateParticleOrderTable(int32 NumInstances,ENiagaraSortMode SortMode,FNiagaraDataSetReaderFloat<FNiagaraPosition> PositionReader,FNiagaraDataSetReaderFloat<float> SortOrderReader,int32 RendererVisibility,FNiagaraDataSetReaderInt32<int32> VisTagReader) const
```

AST · строки 26–100

```
28 Вызывает ParticleOrderTable.SetNumUninitialized(NumInstances, EAllowShrinking::No)
32 Объявляет — int32 NumCulledInstances = 0;
33 Цикл — for (int32 i=0; i < NumInstances; ++i)
35   Если (VisTagReader.GetSafe(i, RendererVisibility) == RendererVisibility)
37     Записывает в ParticleOrderTable[NumCulledInstances] значение i
38     Операция — ++NumCulledInstances
41 Если (NumCulledInstances == 0)
43   Возвращает {}
46 Записывает в NumInstances значение NumCulledInstances
47 Вызывает ParticleOrderTable.SetNumUninitialized(NumCulledInstances)
51 Выбор ветви — switch (SortMode)
53   Ветка ENiagaraSortMode::ViewDepth
54   Ветка ENiagaraSortMode::ViewDistance
55     Если (PositionReader.IsValid())
57       Объявляет — int32 DepthComponent = 0;
58       Выбор ветви — switch (ScreenPlane)
60         Ветка ENiagaraUIScreenPlane::XY
60           Записывает в DepthComponent значение 2
60           Выходит из ближайшего цикла или switch — break;
61         Ветка ENiagaraUIScreenPlane::XZ
61           Записывает в DepthComponent значение 1
61           Выходит из ближайшего цикла или switch — break;
62         Ветка ENiagaraUIScreenPlane::YZ
62           Записывает в DepthComponent значение 0
62           Выходит из ближайшего цикла или switch — break;
65       Вызывает ParticleOrderTable.Sort( [&](int32 IndexA, const int32 IndexB) { return PositionReader.Get(IndexA).Component(DepthComponent) < PositionReader.Get(IndexB).Component(DepthComponent); } )
72     Выходит из ближайшего цикла или switch — break;
74   Ветка ENiagaraSortMode::CustomAscending
75     Если (SortOrderReader.IsValid())
77       Вызывает ParticleOrderTable.Sort( [&](int32 IndexA, const int32 IndexB) { return SortOrderReader.Get(IndexA) < SortOrderReader.Get(IndexB); } )
84     Выходит из ближайшего цикла или switch — break;
86   Ветка ENiagaraSortMode::CustomDecending
87     Если (SortOrderReader.IsValid())
89       Вызывает ParticleOrderTable.Sort( [&](int32 IndexA, const int32 IndexB) { return SortOrderReader.Get(IndexA) > SortOrderReader.Get(IndexB); } )
96     Выходит из ближайшего цикла или switch — break;
99 Возвращает ParticleOrderTable
```

<a id="sym-404181"></a>

## FNiagaraUIRenderContext::CreateParticleOrderTable::__anon5f99a9420102

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderContext.cpp, строка 67 · function

```
FNiagaraUIRenderContext::CreateParticleOrderTable::__anon5f99a9420102(int32 IndexA, const int32 IndexB)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&]
68 Возвращает PositionReader.Get(IndexA).Component(DepthComponent) < PositionReader.Get(IndexB).Component(DepthComponent)
```

<a id="sym-404182"></a>

## FNiagaraUIRenderContext::CreateParticleOrderTable::__anon5f99a9420202

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderContext.cpp, строка 79 · function

```
FNiagaraUIRenderContext::CreateParticleOrderTable::__anon5f99a9420202(int32 IndexA, const int32 IndexB)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [&]
80 Возвращает SortOrderReader.Get(IndexA) < SortOrderReader.Get(IndexB)
```

<a id="sym-404183"></a>

## FNiagaraUIRenderContext::CreateParticleOrderTable::__anon5f99a9420302

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderContext.cpp, строка 91 · function

```
FNiagaraUIRenderContext::CreateParticleOrderTable::__anon5f99a9420302(int32 IndexA, const int32 IndexB)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&]
92 Возвращает SortOrderReader.Get(IndexA) > SortOrderReader.Get(IndexB)
```

<a id="sym-404184"></a>

## FNiagaraUIRenderContext::DrawCustomVerts

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderContext.cpp, строка 102 · function

```
void FNiagaraUIRenderContext::DrawCustomVerts(const UMaterialInterface * Material) const
```

AST · строки 102–108

```
104 Вызывает DrawCustomVerts(Material, ScratchVertices, ScratchIndices)
106 Вызывает ScratchVertices.Reset()
107 Вызывает ScratchIndices.Reset()
```

<a id="sym-404185"></a>

## FNiagaraUIRenderContext::GetOrCreateMaterialHandle

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderContext.cpp, строка 110 · function

```
const FSlateResourceHandle & FNiagaraUIRenderContext::GetOrCreateMaterialHandle(const UMaterialInterface * Material) const
```

Границы Ctags · строки 110–136

```
112 Вызывает check(IsInGameThread())
115 Объявляет — FObjectKey MaterialKey(Material);
116 Если (const FSlateResourceHandle* Existing = MaterialHandleCache.Find(MaterialKey))
118   Если (Existing->IsValid())
120     Возвращает *Existing
122   Вызывает MaterialHandleCache.Remove(MaterialKey)
125 Если (!FSlateApplication::IsInitialized())
127   Объявляет — static FSlateResourceHandle Invalid;
128   Возвращает Invalid
132 Объявляет — FSlateMaterialBrush Brush(*const_cast<UMaterialInterface*>(Material), FVector2D(1.0, 1.0));
133 Объявляет — FSlateResourceHandle NewHandle = FSlateApplication::Get().GetRenderer()->GetResourceHandle(Brush);
135 Возвращает MaterialHandleCache.Add(MaterialKey, MoveTemp(NewHandle))
```

<a id="sym-404186"></a>

## FNiagaraUIRenderContext::SetScreenOriginAlignment

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderContext.cpp, строка 138 · function

```
void FNiagaraUIRenderContext::SetScreenOriginAlignment(EHorizontalAlignment HorizontalAlignment,EVerticalAlignment VerticalAlignment)
```

AST · строки 138–154

```
140 Объявляет — const FVector2D GeometrySize = AllottedGeometry.GetLocalSize();
141 Выбор ветви — switch (HorizontalAlignment)
143   Ветка HAlign_Left
143     Записывает в ScreenOrigin.X значение 0.0f
143     Выходит из ближайшего цикла или switch — break;
144   Ветка HAlign_Center
144     Записывает в ScreenOrigin.X значение float(GeometrySize.X) * 0.5f
144     Выходит из ближайшего цикла или switch — break;
145   Ветка HAlign_Right
145     Записывает в ScreenOrigin.X значение float(GeometrySize.X)
145     Выходит из ближайшего цикла или switch — break;
148 Выбор ветви — switch (VerticalAlignment)
150   Ветка VAlign_Top
150     Записывает в ScreenOrigin.Y значение 0.0f
150     Выходит из ближайшего цикла или switch — break;
151   Ветка VAlign_Center
151     Записывает в ScreenOrigin.Y значение float(GeometrySize.Y) * 0.5f
151     Выходит из ближайшего цикла или switch — break;
152   Ветка VAlign_Bottom
152     Записывает в ScreenOrigin.Y значение float(GeometrySize.Y)
152     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-404187"></a>

## FNiagaraUIRendererModule::StartupModule

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderer.cpp, строка 9 · function

```
void FNiagaraUIRendererModule::StartupModule()
```

Передаёт управление UNiagaraUISpriteRendererProperties::ProcessDeferredInit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–14

```
13 Вызывает UNiagaraUISpriteRendererProperties::ProcessDeferredInit()
```

<a id="sym-404188"></a>

## FNiagaraUIRendererModule::ShutdownModule

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIRenderer.cpp, строка 16 · function

```
void FNiagaraUIRendererModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-404189"></a>

## FNiagaraUISlateRenderContext::FNiagaraUISlateRenderContext

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISlateRenderContext.cpp, строка 7 · function

```
FNiagaraUISlateRenderContext::FNiagaraUISlateRenderContext(FMaterialCacheMap & InCacheMap,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements)
```

AST · строки 7–11

```
8 Инициализирует — : FNiagaraUIRenderContext(InCacheMap, InAllottedGeometry) , OutDrawElements(InOutDrawElements)
10 Пустое тело функции.
```

<a id="sym-404190"></a>

## FNiagaraUISlateRenderContext::DrawCustomVerts

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISlateRenderContext.cpp, строка 13 · function

```
void FNiagaraUISlateRenderContext::DrawCustomVerts(const UMaterialInterface * Material,const TArray<FSlateVertex> & Vertices,const TArray<SlateIndex> & Indices) const
```

AST · строки 13–28

```
15 Если (!Material)
18   Завершает вызов без значения
21 Объявляет — const FSlateResourceHandle& Handle = GetOrCreateMaterialHandle(Material);
22 Если (!Handle.IsValid())
24   Завершает вызов без значения
27 Вызывает FSlateDrawElement::MakeCustomVerts(OutDrawElements, LayerId, Handle, Vertices, Indices, nullptr, 0, 0, DrawEffect)
```

<a id="sym-404191"></a>

## FNiagaraUISlateRenderContext::FNiagaraUISlateRenderContext

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISlateRenderContext.h, строка 9 · prototype

```
FNiagaraUISlateRenderContext::FNiagaraUISlateRenderContext(FMaterialCacheMap & InCacheMap,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements)
```

[Разбор связанной реализации](symbols-0405.md#sym-404189)

<a id="sym-404192"></a>

## FNiagaraUISlateRenderContext::~FNiagaraUISlateRenderContext

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISlateRenderContext.h, строка 10 · prototype

```
FNiagaraUISlateRenderContext::~FNiagaraUISlateRenderContext()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-404193"></a>

## FNiagaraUISlateRenderContext::DrawCustomVerts

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISlateRenderContext.h, строка 12 · prototype

```
void FNiagaraUISlateRenderContext::DrawCustomVerts(const UMaterialInterface * Material,const TArray<FSlateVertex> & Vertices,const TArray<SlateIndex> & Indices) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404190)

<a id="sym-404194"></a>

## UNiagaraUISpriteRendererProperties::ProcessDeferredInit

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 19 · function

```
void UNiagaraUISpriteRendererProperties::ProcessDeferredInit()
```

AST · строки 19–31

```
21 Объявляет — using namespace NiagaraUISpriteRendererPropertiesPrivate;
23 Перебор — for (TWeakObjectPtr<UNiagaraUISpriteRendererProperties>& Weak : UISpriteRendererPropertiesToDeferredInit)
25   Если (UNiagaraUISpriteRendererProperties* Props = Weak.Get())
27     Вызывает Props->InitBindings()
30 Вызывает UISpriteRendererPropertiesToDeferredInit.Empty()
```

<a id="sym-404195"></a>

## UNiagaraUISpriteRendererProperties::UNiagaraUISpriteRendererProperties

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 33 · function

```
UNiagaraUISpriteRendererProperties::UNiagaraUISpriteRendererProperties()
```

AST · строки 33–46

```
35 Записывает в AttributeBindings значение { &PositionBinding, &ColorBinding, &SpriteSizeBinding, &SpriteRotationBinding, &SubImageIndexBinding, &DynamicMaterialParameterBinding, &CustomSortingBinding, &RendererVisibilityTagBinding, }
```

<a id="sym-404196"></a>

## UNiagaraUISpriteRendererProperties::PostInitProperties

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 48 · function

```
void UNiagaraUISpriteRendererProperties::PostInitProperties()
```

AST · строки 48–63

```
50 Объявляет — using namespace NiagaraUISpriteRendererPropertiesPrivate;
52 Вызывает Super::PostInitProperties()
54 Если (!HasAnyFlags(RF_ClassDefaultObject))
56   Если (!FModuleManager::Get().IsModuleLoaded("Niagara"))
58     Вызывает UISpriteRendererPropertiesToDeferredInit.Add(this)
59     Завершает вызов без значения
61   Вызывает InitBindings()
```

<a id="sym-404197"></a>

## UNiagaraUISpriteRendererProperties::PostLoad

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 65 · function

```
void UNiagaraUISpriteRendererProperties::PostLoad()
```

AST · строки 65–74

```
67 Вызывает Super::PostLoad()
70 Если (PositionBinding.GetParamMapBindableVariable().GetName() == NAME_None)
72   Вызывает InitBindings()
```

<a id="sym-404198"></a>

## UNiagaraUISpriteRendererProperties::InitBindings

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 76 · function

```
void UNiagaraUISpriteRendererProperties::InitBindings()
```

AST · строки 76–92

```
78 Если (PositionBinding.GetParamMapBindableVariable().GetName() != NAME_None)
81   Завершает вызов без значения
84 Записывает в PositionBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_POSITION)
85 Записывает в ColorBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_COLOR)
86 Записывает в SpriteSizeBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_SPRITE_SIZE)
87 Записывает в SpriteRotationBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_SPRITE_ROTATION)
88 Записывает в SubImageIndexBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_SUB_IMAGE_INDEX)
89 Записывает в DynamicMaterialParameterBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_DYNAMIC_MATERIAL_PARAM)
90 Записывает в CustomSortingBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_AGE)
91 Записывает в RendererVisibilityTagBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
```

<a id="sym-404199"></a>

## UNiagaraUISpriteRendererProperties::GetUsedMaterials

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 94 · function

```
void UNiagaraUISpriteRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance *,TArray<UMaterialInterface * > & OutMaterials) const
```

AST · строки 94–100

```
96 Если (Material)
98   Вызывает OutMaterials.AddUnique(Material)
```

<a id="sym-404200"></a>

## UNiagaraUISpriteRendererProperties::GetRendererWidgets

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 103 · function

```
void UNiagaraUISpriteRendererProperties::GetRendererWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

AST · строки 103–108

```
105 Объявляет — TArray<UMaterialInterface*> Materials;
106 Вызывает GetUsedMaterials(InEmitter, Materials)
107 Вызывает CreateRendererWidgetsForAssets(Materials, InThumbnailPool, OutWidgets)
```

<a id="sym-404201"></a>

## UNiagaraUISpriteRendererProperties::GetRendererTooltipWidgets

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 110 · function

```
void UNiagaraUISpriteRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

AST · строки 110–125

```
112 Объявляет — TArray<UMaterialInterface*> Materials;
113 Вызывает GetUsedMaterials(InEmitter, Materials)
114 Если (Materials.Num() > 0)
116   Вызывает GetRendererWidgets(InEmitter, OutWidgets, InThumbnailPool)
118 Иначе
120   Вызывает OutWidgets.Add( SNew(STextBlock) .Text(LOCTEXT("UISpriteRendererNoMat", "UI Sprite Renderer (No Material Set)")) )
```

<a id="sym-404202"></a>

## UNiagaraUISpriteRendererProperties::GetRendererFeedback

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 127 · function

```
void UNiagaraUISpriteRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

AST · строки 127–145

```
129 Вызывает Super::GetRendererFeedback(InEmitter, OutErrors, OutWarnings, OutInfo)
131 Если (Material == nullptr || Material->GetBaseMaterial() == nullptr)
133   Вызывает OutErrors.Emplace( LOCTEXT("NoMaterial", "No material is assigned nothing will render."), LOCTEXT("NoMaterialSummary", "No Material Assigned.") )
138 Иначе
138   Если (Material->GetBaseMaterial()->MaterialDomain != MD_UI)
140     Вызывает OutErrors.Emplace( LOCTEXT("InvalidMaterial", "The current material is invalid as it is not a UI domain material."), LOCTEXT("InvalidMaterialSummary", "Invalid Material Assigned.") )
```

<a id="sym-404203"></a>

## UNiagaraUISpriteRendererProperties::CacheFromCompiledData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 148 · function

```
void UNiagaraUISpriteRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

AST · строки 148–158

```
150 Вызывает InitParticleDataSetAccessor(PositionDataSetAccessor, CompiledData, PositionBinding)
151 Вызывает InitParticleDataSetAccessor(ColorDataSetAccessor, CompiledData, ColorBinding)
152 Вызывает InitParticleDataSetAccessor(SpriteSizeDataSetAccessor, CompiledData, SpriteSizeBinding)
153 Вызывает InitParticleDataSetAccessor(SpriteRotationDataSetAccessor, CompiledData, SpriteRotationBinding)
154 Вызывает InitParticleDataSetAccessor(SubImageIndexDataSetAccessor, CompiledData, SubImageIndexBinding)
155 Вызывает InitParticleDataSetAccessor(DynamicMaterialParameterDataSetAccessor, CompiledData, DynamicMaterialParameterBinding)
156 Вызывает InitParticleDataSetAccessor(CustomSortingDataSetAccessor, CompiledData, CustomSortingBinding)
157 Вызывает InitParticleDataSetAccessor(RendererVisibilityTagDataSetAccessor, CompiledData, RendererVisibilityTagBinding)
```

<a id="sym-404204"></a>

## UNiagaraUISpriteRendererProperties::CreateRenderData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 160 · function

```
FNiagaraUIRendererRenderData * UNiagaraUISpriteRendererProperties::CreateRenderData(const FNiagaraEmitterInstance & EmitterInstance) const
```

AST · строки 160–182

```
162 Объявляет — const FNiagaraDataSet& ParicleDataSet = EmitterInstance.GetParticleData();
163 Объявляет — FNiagaraDataBuffer* ParticleData = ParicleDataSet.GetCurrentData();
164 Если (!ParticleData || ParticleData->GetNumInstances() == 0)
166   Возвращает nullptr
169 Объявляет — UMaterial* BaseMaterial = Material ? Material->GetMaterial() : nullptr;
170 Если (!BaseMaterial || BaseMaterial->MaterialDomain != MD_UI)
172   Возвращает nullptr
175 Объявляет — FNiagaraUIRendererRenderData* RenderData = new FNiagaraUIRendererRenderData();
176 Записывает в RenderData->WeakProperties значение this
177 Записывает в RenderData->DataBuffer значение ParticleData
178 Записывает в RenderData->WeakMaterial значение Material
179 Записывает в RenderData->SortOrder значение SortOrderHint
181 Возвращает RenderData
```

<a id="sym-404205"></a>

## UNiagaraUISpriteRendererProperties::ExecuteRender

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUISpriteRendererProperties.cpp, строка 184 · function

```
void UNiagaraUISpriteRendererProperties::ExecuteRender(const FNiagaraUIRenderContext & RenderContext,const FNiagaraUIRendererRenderData & RendererRenderData) const
```

AST · строки 184–301

```
186 Объявляет — const FNiagaraDataBuffer* ParticleData = RendererRenderData.DataBuffer;
189 Объявляет — auto PositionReader = PositionDataSetAccessor.GetReader(ParticleData);
190 Объявляет — auto ColorReader = ColorDataSetAccessor.GetReader(ParticleData);
191 Объявляет — auto SpriteSizeReader = SpriteSizeDataSetAccessor.GetReader(ParticleData);
192 Объявляет — auto SpriteRotationReader = SpriteRotationDataSetAccessor.GetReader(ParticleData);
193 Объявляет — auto SubImageIndexReader = SubImageIndexDataSetAccessor.GetReader(ParticleData);
194 Объявляет — auto DynamicParamReader = DynamicMaterialParameterDataSetAccessor.GetReader(ParticleData);
197 Объявляет — const FNiagaraPosition DefaultPosition = FNiagaraPosition(0.0f, 0.0f, 0.0f);
198 Объявляет — const FLinearColor DefaultColor = FLinearColor::White;
199 Объявляет — const FVector2f DefaultSpriteSize = FVector2f(10.0f);
200 Объявляет — const float DefaultSpriteRotation = 0.0f;
201 Объявляет — const float DefaultSubImageIndex = 0;
202 Объявляет — const FVector4f DefaultDynamicParam = FVector4f::Zero();
205 Объявляет — const float SubUVInvCols = 1.f / FMath::Max(SubImageSize.X, 1.f);
206 Объявляет — const float SubUVInvRows = 1.f / FMath::Max(SubImageSize.Y, 1.f);
207 Объявляет — const int32 SubUVNumCols = FMath::Max(FMath::RoundToInt32(SubImageSize.X), 1);
208 Объявляет — const int32 SubUVNumRows = FMath::Max(FMath::RoundToInt32(SubImageSize.Y), 1);
209 Объявляет — const int32 SubUVNumFrames = SubUVNumCols * SubUVNumRows;
212 Объявляет — TConstArrayView<int32> ParticleOrderTable;
213 Если (SortMode != ENiagaraSortMode::None || RendererVisibilityTagDataSetAccessor.IsValid())
215   Записывает в ParticleOrderTable значение RenderContext.CreateParticleOrderTable(ParticleData->GetNumInstances(), SortMode, PositionReader, CustomSortingDataSetAccessor.GetReader(ParticleData), RendererVisibility, RendererVisibilityTagDataSetAccessor.GetReader(ParticleData))
216   Если (ParticleOrderTable.Num() == 0)
218     Завершает вызов без значения
222 Объявляет — const uint32 NumInstances = ParticleOrderTable.Num() > 0 ? ParticleOrderTable.Num() : ParticleData->GetNumInstances();
224 Объявляет — FNiagaraUIRendererScratchBuffers ScratchBuffers = RenderContext.GetScratchBuffers(NumInstances * 4, NumInstances * 6);
225 Вызывает ScratchBuffers.ScratchIndices.SetNumUninitialized(NumInstances * 6)
226 Вызывает ScratchBuffers.ScratchVertices.SetNumUninitialized(NumInstances * 4)
228 Цикл — for (uint32 iInstance = 0; iInstance < NumInstances; ++iInstance)
230   Объявляет — const uint32 iParticle = ParticleOrderTable.Num() > 0 ? ParticleOrderTable[iInstance] : iInstance;
231   Объявляет — const FNiagaraPosition SpritePosition = PositionReader.GetSafe(iParticle, DefaultPosition);
232   Объявляет — const FLinearColor SpriteColor = ColorReader.GetSafe(iParticle, DefaultColor);
233   Объявляет — const FVector2f SpriteSize = RenderContext.SizeToScreen(SpriteSizeReader.GetSafe(iParticle, DefaultSpriteSize));
234   Объявляет — const float SpriteRotation = SpriteRotationReader.GetSafe(iParticle, DefaultSpriteRotation);
235   Объявляет — const FVector4f SpriteDynamicParam = DynamicParamReader.GetSafe(iParticle, DefaultDynamicParam);
237   Объявляет — const FVector2f SpriteCorners[] = { FVector2f(-SpriteSize.X, -SpriteSize.Y), FVector2f( SpriteSize.X, -SpriteSize.Y), FVector2f( SpriteSize.X, SpriteSize.Y), FVector2f(-SpriteSize.X, SpriteSize.Y), };
245   Объявляет — FVector4f SpritePackedUV(0.0f, 0.0f, 1.0f, 1.0f);
246   Если (SubUVNumFrames > 1)
248     Объявляет — const float SpriteSubImageIndex = SubImageIndexReader.GetSafe(iParticle, DefaultSubImageIndex);
250     Объявляет — const int32 FrameA = FMath::FloorToInt32(SpriteSubImageIndex) % SubUVNumFrames;
251     Объявляет — const int32 ColA = FrameA % SubUVNumCols;
252     Объявляет — const int32 RowA = FrameA / SubUVNumCols;
254     Записывает в SpritePackedUV.X значение ColA * SubUVInvCols
255     Записывает в SpritePackedUV.Y значение RowA * SubUVInvRows
256     Записывает в SpritePackedUV.Z значение SpritePackedUV.X + SubUVInvCols
257     Записывает в SpritePackedUV.W значение SpritePackedUV.Y + SubUVInvRows
260   Объявляет — const FVector2f SpriteUVs[] = { FVector2f(SpritePackedUV.X, SpritePackedUV.Y), FVector2f(SpritePackedUV.Z, SpritePackedUV.Y), FVector2f(SpritePackedUV.Z, SpritePackedUV.W), FVector2f(SpritePackedUV.X, SpritePackedUV.W), };
268   Объявляет — const float CosRot = FMath::Cos(SpriteRotation);
269   Объявляет — const float SinRot = FMath::Sin(SpriteRotation);
271   Объявляет — const FVector2f Position = RenderContext.PositionToScreen(SpritePosition);
273   Объявляет — const int32 VertexOffset = iInstance * 4;
274   Цикл — for ( int32 iVertex=0; iVertex < 4; ++iVertex)
276     Объявляет — FSlateVertex& Vertex = ScratchBuffers.ScratchVertices[VertexOffset + iVertex];
277     Записывает в Vertex.Position.X значение Position.X + ( SpriteCorners[iVertex].X * CosRot) + (SpriteCorners[iVertex].Y * SinRot)
278     Записывает в Vertex.Position.Y значение Position.Y + (-SpriteCorners[iVertex].X * SinRot) + (SpriteCorners[iVertex].Y * CosRot)
279     Записывает в Vertex.TexCoords[0] значение SpriteUVs[iVertex].X
280     Записывает в Vertex.TexCoords[1] значение SpriteUVs[iVertex].Y
281     Записывает в Vertex.TexCoords[2] значение SpriteDynamicParam.X
282     Записывает в Vertex.TexCoords[3] значение SpriteDynamicParam.Y
283     Записывает в Vertex.MaterialTexCoords.X значение SpriteDynamicParam.Z
284     Записывает в Vertex.MaterialTexCoords.Y значение SpriteDynamicParam.W
285     Записывает в Vertex.PixelSize[0] значение 0
286     Записывает в Vertex.PixelSize[1] значение 0
287     Записывает в Vertex.Color значение SpriteColor.ToFColor(false)
290   Объявляет — const int32 IndexOffset = iInstance * 6;
291   Записывает в ScratchBuffers.ScratchIndices[IndexOffset + 0] значение VertexOffset + 0
292   Записывает в ScratchBuffers.ScratchIndices[IndexOffset + 1] значение VertexOffset + 1
293   Записывает в ScratchBuffers.ScratchIndices[IndexOffset + 2] значение VertexOffset + 2
295   Записывает в ScratchBuffers.ScratchIndices[IndexOffset + 3] значение VertexOffset + 0
296   Записывает в ScratchBuffers.ScratchIndices[IndexOffset + 4] значение VertexOffset + 2
297   Записывает в ScratchBuffers.ScratchIndices[IndexOffset + 5] значение VertexOffset + 3
300 Вызывает RenderContext.DrawCustomVerts(Material)
```

<a id="sym-404206"></a>

## UNiagaraUIWidget::UNiagaraUIWidget

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIWidget.cpp, строка 11 · function

```
UNiagaraUIWidget::UNiagaraUIWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-404207"></a>

## UNiagaraUIWidget::PostEditChangeProperty

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIWidget.cpp, строка 17 · function

```
void UNiagaraUIWidget::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 17–32

```
19 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
21 Если (PropertyChangedEvent.MemberProperty)
23   Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty->GetFName();
```

<a id="sym-404208"></a>

## UNiagaraUIWidget::RebuildWidget

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIWidget.cpp, строка 35 · function

```
TSharedRef<SWidget> UNiagaraUIWidget::RebuildWidget()
```

AST · строки 35–42

```
37 Записывает в NiagaraWidget значение SNew(SNiagaraUIWidget)
39 Вызывает RecreateOrInitialize()
41 Возвращает NiagaraWidget.ToSharedRef()
```

<a id="sym-404209"></a>

## UNiagaraUIWidget::SynchronizeProperties

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIWidget.cpp, строка 44 · function

```
void UNiagaraUIWidget::SynchronizeProperties()
```

AST · строки 44–54

```
46 Вызывает Super::SynchronizeProperties()
48 Если (!NiagaraWidget.IsValid())
50   Завершает вызов без значения
53 Вызывает RecreateOrInitialize()
```

<a id="sym-404210"></a>

## UNiagaraUIWidget::ReleaseSlateResources

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIWidget.cpp, строка 56 · function

```
void UNiagaraUIWidget::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 56–66

```
58 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
60 Вызывает NiagaraWidget.Reset()
61 Если (NiagaraComponent)
63   Вызывает NiagaraComponent->DestroyComponent()
64   Записывает в NiagaraComponent значение nullptr
```

<a id="sym-404211"></a>

## UNiagaraUIWidget::GetPaletteCategory

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIWidget.cpp, строка 69 · function

```
const FText UNiagaraUIWidget::GetPaletteCategory()
```

AST · строки 69–72

```
71 Возвращает FText::FromString(TEXT("Niagara"))
```

<a id="sym-404212"></a>

## UNiagaraUIWidget::SetDesiredWidgetSize

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIWidget.cpp, строка 75 · function

```
void UNiagaraUIWidget::SetDesiredWidgetSize(FVector2D InSize)
```

AST · строки 75–82

```
77 Записывает в DesiredWidgetSize значение InSize
78 Если (NiagaraWidget.IsValid())
80   Вызывает NiagaraWidget->SetDesiredSize(InSize)
```

<a id="sym-404213"></a>

## UNiagaraUIWidget::RecreateOrInitialize

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/NiagaraUIWidget.cpp, строка 84 · function

```
void UNiagaraUIWidget::RecreateOrInitialize()
```

AST · строки 84–117

```
86 Объявляет — UWorld* World = GetWorld();
87 Если (!World || !World->PersistentLevel || World->bIsTearingDown || !NiagaraSystem)
89   Если (NiagaraComponent != nullptr)
91     Вызывает NiagaraComponent->DestroyComponent()
92     Записывает в NiagaraComponent значение nullptr
95   Завершает вызов без значения
98 Если (NiagaraComponent == nullptr)
100   Записывает в NiagaraComponent значение NewObject<UNiagaraUIComponent>(this)
102 Вызывает NiagaraComponent->SetAsset(NiagaraSystem)
104 Если (NiagaraWidget)
106   Если (!NiagaraComponent->IsRegistered())
108     Вызывает NiagaraComponent->RegisterComponentWithWorld(World)
110   Вызывает NiagaraWidget->SetNiagaraComponent(NiagaraComponent)
111   Вызывает NiagaraWidget->SetDesiredSize(DesiredWidgetSize)
112   Вызывает NiagaraWidget->SetWorldToScreenScale(WorldToScreenScale)
113   Вызывает NiagaraWidget->SetWorldToScreenPlane(WorldToScreenPlane)
114   Вызывает NiagaraWidget->SetHorizontalAlignment(HorizontalAlignment)
115   Вызывает NiagaraWidget->SetVerticalAlignment(VerticalAlignment)
```

<a id="sym-404214"></a>

## SNiagaraUIWidget::Construct

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 14 · function

```
void SNiagaraUIWidget::Construct(const FArguments & InArgs)
```

AST · строки 14–24

```
16 Ветка препроцессора — #if WITH_EDITOR
17   Записывает в MaterialCompilationFinishedHandle значение UMaterial::OnMaterialCompilationFinished().AddLambda( [this](UMaterialInterface* ModifiedMaterial) { MaterialHandleCache.Empty(); } )
```

<a id="sym-404215"></a>

## SNiagaraUIWidget::Construct::__anon201533f40102

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 19 · function

```
SNiagaraUIWidget::Construct::__anon201533f40102(UMaterialInterface* ModifiedMaterial)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [this]
20 Вызывает MaterialHandleCache.Empty()
```

<a id="sym-404216"></a>

## SNiagaraUIWidget::~SNiagaraUIWidget

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 26 · function

```
SNiagaraUIWidget::~SNiagaraUIWidget()
```

AST · строки 26–31

```
28 Ветка препроцессора — #if WITH_EDITOR
29   Вызывает UMaterial::OnMaterialCompilationFinished().Remove(MaterialCompilationFinishedHandle)
```

<a id="sym-404217"></a>

## SNiagaraUIWidget::Tick

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 33 · function

```
void SNiagaraUIWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 33–42

```
35 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
37 Объявляет — UNiagaraUIComponent* NiagaraComponent = WeakNiagaraComponent.Get();
38 Если (NiagaraComponent)
40   Вызывает NiagaraComponent->TickComponent(InDeltaTime, ELevelTick::LEVELTICK_All, nullptr)
```

<a id="sym-404218"></a>

## SNiagaraUIWidget::OnPaint

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 44 · function

```
int32 SNiagaraUIWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 44–72

```
46 Объявляет — UNiagaraUIComponent* NiagaraComponent = WeakNiagaraComponent.Get();
47 Объявляет — const FNiagaraUIRenderData* RenderData = NiagaraComponent ? NiagaraComponent->GetRenderData() : nullptr;
48 Если (!RenderData)
50   Возвращает LayerId
53 Объявляет — FNiagaraUISlateRenderContext RenderContext(MaterialHandleCache, AllottedGeometry, OutDrawElements);
54 Вызывает RenderContext.SetLayerId(LayerId)
55 Вызывает RenderContext.SetDrawEffect(bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect)
56 Вызывает RenderContext.SetScreenParameters(WorldToScreenPlane)
57 Вызывает RenderContext.SetScreenOriginAlignment(HorizontalAlignment, VerticalAlignment)
58 Вызывает RenderContext.SetScreenScale(WorldToScreenScale)
60 Перебор — for (const TUniquePtr<FNiagaraUIRendererRenderData>& RendererRenderData : RenderData->RendererRenderDatas)
62   Объявляет — const UNiagaraUIRendererProperties* Properties = RendererRenderData->WeakProperties.Get();
63   Если (Properties == nullptr)
65     Переходит к следующей итерации — continue;
68   Вызывает Properties->ExecuteRender(RenderContext, *RendererRenderData.Get())
71 Возвращает LayerId
```

<a id="sym-404219"></a>

## SNiagaraUIWidget::ComputeDesiredSize

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 74 · function

```
FVector2D SNiagaraUIWidget::ComputeDesiredSize(float) const
```

AST · строки 74–77

```
76 Возвращает DesiredWidgetSize
```

<a id="sym-404220"></a>

## SNiagaraUIWidget::SetNiagaraComponent

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 79 · function

```
void SNiagaraUIWidget::SetNiagaraComponent(UNiagaraUIComponent * InComponent)
```

AST · строки 79–86

```
81 Записывает в WeakNiagaraComponent значение InComponent
82 Если (InComponent)
84   Вызывает InComponent->Activate()
```

<a id="sym-404221"></a>

## SNiagaraUIWidget::SetDesiredSize

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 88 · function

```
void SNiagaraUIWidget::SetDesiredSize(FVector2D InSize)
```

Выполняет присваивание DesiredWidgetSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в DesiredWidgetSize значение InSize
```

<a id="sym-404222"></a>

## SNiagaraUIWidget::SetWorldToScreenScale

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 93 · function

```
void SNiagaraUIWidget::SetWorldToScreenScale(float InScale)
```

Выполняет присваивание WorldToScreenScale из InScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в WorldToScreenScale значение InScale
```

<a id="sym-404223"></a>

## SNiagaraUIWidget::SetWorldToScreenPlane

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 98 · function

```
void SNiagaraUIWidget::SetWorldToScreenPlane(ENiagaraUIScreenPlane InScreenPlane)
```

Выполняет присваивание WorldToScreenPlane из InScreenPlane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в WorldToScreenPlane значение InScreenPlane
```

<a id="sym-404224"></a>

## SNiagaraUIWidget::SetHorizontalAlignment

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 103 · function

```
void SNiagaraUIWidget::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

Выполняет присваивание HorizontalAlignment из InHorizontalAlignment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в HorizontalAlignment значение InHorizontalAlignment
```

<a id="sym-404225"></a>

## SNiagaraUIWidget::SetVerticalAlignment

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Private/SNiagaraUIWidget.cpp, строка 108 · function

```
void SNiagaraUIWidget::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

Выполняет присваивание VerticalAlignment из InVerticalAlignment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в VerticalAlignment значение InVerticalAlignment
```

<a id="sym-404226"></a>

## UNiagaraUIComponent::UNiagaraUIComponent

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIComponent.h, строка 15 · prototype

```
UNiagaraUIComponent::UNiagaraUIComponent()
```

[Разбор связанной реализации](symbols-0405.md#sym-404171)

<a id="sym-404227"></a>

## UNiagaraUIComponent::CreateSceneProxy

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIComponent.h, строка 18 · prototype

```
FPrimitiveSceneProxy * UNiagaraUIComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0405.md#sym-404172)

Комментарий исходника

```
BEGIN: UNiagaraComponent interface
```

<a id="sym-404228"></a>

## UNiagaraUIComponent::TickComponent

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIComponent.h, строка 19 · prototype

```
void UNiagaraUIComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0405.md#sym-404174)

<a id="sym-404229"></a>

## UNiagaraUIComponent::GetRenderData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIComponent.h, строка 23 · prototype

```
const FNiagaraUIRenderData * UNiagaraUIComponent::GetRenderData() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404173)

Комментарий исходника

```
Get the last generated UI render data
```

<a id="sym-404230"></a>

## UNiagaraUIComponent::CreateRenderData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIComponent.h, строка 26 · prototype

```
void UNiagaraUIComponent::CreateRenderData()
```

[Разбор связанной реализации](symbols-0405.md#sym-404175)

<a id="sym-404231"></a>

## FNiagaraUIDebugRenderContext::FNiagaraUIDebugRenderContext

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIDebugRenderer.cpp, строка 22 · function

```
FNiagaraUIDebugRenderContext::FNiagaraUIDebugRenderContext(FMaterialCacheMap & TempCacheMap,ULineBatchComponent & InLineBatcher)
```

AST · строки 22–26

```
23 Инициализирует — : FNiagaraUIRenderContext(TempCacheMap, NiagaraUIDebugRendererPrivate::DebugGeometry) , LineBatcher(InLineBatcher)
25 Пустое тело функции.
```

<a id="sym-404232"></a>

## FNiagaraUIDebugRenderContext::DrawCustomVerts

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIDebugRenderer.cpp, строка 28 · function

```
void FNiagaraUIDebugRenderContext::DrawCustomVerts(const UMaterialInterface * Material,const TArray<FSlateVertex> & Vertices,const TArray<SlateIndex> & Indices) const
```

AST · строки 28–61

```
30 Объявляет — TArray<FBatchedLine> Lines;
32 Объявляет — const int32 NumTriangles = Indices.Num() / 3;
33 Цикл — for (int iTriangle = 0; iTriangle < NumTriangles; ++iTriangle)
35   Объявляет — const FSlateVertex& Vertex0 = Vertices[Indices[iTriangle * 3 + 0]];
36   Объявляет — const FSlateVertex& Vertex1 = Vertices[Indices[iTriangle * 3 + 1]];
37   Объявляет — const FSlateVertex& Vertex2 = Vertices[Indices[iTriangle * 3 + 2]];
39   Объявляет — const FVector Positions[] = { FVector(Vertex0.Position.X, 0.0f, -Vertex0.Position.Y), FVector(Vertex1.Position.X, 0.0f, -Vertex1.Position.Y), FVector(Vertex2.Position.X, 0.0f, -Vertex2.Position.Y), };
46   Вызывает Lines.Emplace(Positions[0], Positions[1], FLinearColor::White, 0.0f, 1.0f, 0)
47   Вызывает Lines.Emplace(Positions[1], Positions[2], FLinearColor::White, 0.0f, 1.0f, 0)
48   Вызывает Lines.Emplace(Positions[2], Positions[0], FLinearColor::White, 0.0f, 1.0f, 0)
51 Вызывает AsyncTask( ENamedThreads::GameThread, [WeakLineBatcher=MakeWeakObjectPtr(&LineBatcher), TaskLines=MoveTemp(Lines)]() mutable { if ( ULineBatchComponent* LineBatcher = WeakLineBatcher.Get() ) { LineBatcher->DrawLines(TaskLines); } } )
```

<a id="sym-404233"></a>

## FNiagaraUIDebugRenderContext::DrawCustomVerts::__anonb5ab6f5f0102

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIDebugRenderer.cpp, строка 54 · function

```
FNiagaraUIDebugRenderContext::DrawCustomVerts::__anonb5ab6f5f0102()
```

Лямбда AST · строки 54–59

```
53 Захват лямбды — [WeakLineBatcher=MakeWeakObjectPtr(&LineBatcher), TaskLines=MoveTemp(Lines)]
55 Если ( ULineBatchComponent* LineBatcher = WeakLineBatcher.Get() )
57   Вызывает LineBatcher->DrawLines(TaskLines)
```

<a id="sym-404234"></a>

## FNiagaraUIDebugRenderer::FNiagaraUIDebugRenderer

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIDebugRenderer.cpp, строка 68 · function

```
FNiagaraUIDebugRenderer::FNiagaraUIDebugRenderer(ERHIFeatureLevel::Type FeatureLevel,const UNiagaraRendererProperties * InProps,const FNiagaraEmitterInstance * Emitter)
```

AST · строки 68–71

```
69 Инициализирует — : FNiagaraRenderer(FeatureLevel, InProps, Emitter)
70 Пустое тело функции.
```

<a id="sym-404235"></a>

## FNiagaraUIDebugRenderer::GenerateDynamicData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIDebugRenderer.cpp, строка 73 · function

```
FNiagaraDynamicDataBase * FNiagaraUIDebugRenderer::GenerateDynamicData(const FNiagaraSceneProxy * Proxy,const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter) const
```

AST · строки 73–100

```
75 Объявляет — const UNiagaraUIRendererProperties* RendererProperties = CastChecked<const UNiagaraUIRendererProperties>(InProperties);
76 Если (!RendererProperties->IsDebugDrawEnabled())
78   Возвращает nullptr
81 Объявляет — FNiagaraSystemInstance* SystemInstance = Emitter->GetParentSystemInstance();
82 Объявляет — UWorld* World = SystemInstance ? SystemInstance->GetWorld() : nullptr;
83 Объявляет — ULineBatchComponent* LineBatcher = World ? World->GetLineBatcher(UWorld::ELineBatcherType::World) : nullptr;
84 Если (!LineBatcher)
86   Возвращает nullptr
89 Объявляет — TUniquePtr<FNiagaraUIRendererRenderData> RenderData(RendererProperties->CreateRenderData(*Emitter));
90 Если (!RenderData.IsValid())
92   Возвращает nullptr
95 Объявляет — FNiagaraUIRenderContext::FMaterialCacheMap TempCacheMap;
96 Объявляет — FNiagaraUIDebugRenderContext RenderContext(TempCacheMap , *LineBatcher);
97 Вызывает RendererProperties->ExecuteRender(RenderContext, *RenderData.Get())
99 Возвращает nullptr
```

<a id="sym-404236"></a>

## FNiagaraUIDebugRenderer::FNiagaraUIDebugRenderer

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIDebugRenderer.h, строка 14 · prototype

```
FNiagaraUIDebugRenderer::FNiagaraUIDebugRenderer(ERHIFeatureLevel::Type FeatureLevel,const UNiagaraRendererProperties * InProps,const FNiagaraEmitterInstance * Emitter)
```

[Разбор связанной реализации](symbols-0405.md#sym-404234)

<a id="sym-404237"></a>

## FNiagaraUIDebugRenderer::~FNiagaraUIDebugRenderer

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIDebugRenderer.h, строка 15 · prototype

```
FNiagaraUIDebugRenderer::~FNiagaraUIDebugRenderer()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-404238"></a>

## FNiagaraUIDebugRenderer::GenerateDynamicData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIDebugRenderer.h, строка 18 · prototype

```
FNiagaraDynamicDataBase * FNiagaraUIDebugRenderer::GenerateDynamicData(const FNiagaraSceneProxy * Proxy,const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404235)

Комментарий исходника

```
FNiagaraRenderer interface
```

<a id="sym-404239"></a>

## FNiagaraUIRenderContext::FNiagaraUIRenderContext

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 27 · prototype

```
FNiagaraUIRenderContext::FNiagaraUIRenderContext(FMaterialCacheMap & InCacheMap,const FGeometry & InAllottedGeometry)
```

[Разбор связанной реализации](symbols-0405.md#sym-404178)

<a id="sym-404240"></a>

## FNiagaraUIRenderContext::~FNiagaraUIRenderContext

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 28 · prototype

```
FNiagaraUIRenderContext::~FNiagaraUIRenderContext()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-404241"></a>

## FNiagaraUIRenderContext::GetScratchBuffers

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 31 · prototype

```
FNiagaraUIRendererScratchBuffers FNiagaraUIRenderContext::GetScratchBuffers(int32 NumVertices,int32 NumInidices) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404179)

Комментарий исходника

```
Get scratch buffers for generating vertex data into
```

<a id="sym-404242"></a>

## FNiagaraUIRenderContext::CreateParticleOrderTable

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 34 · prototype

```
TConstArrayView<int32> FNiagaraUIRenderContext::CreateParticleOrderTable(int32 NumInstances,ENiagaraSortMode SortMode,FNiagaraDataSetReaderFloat<FNiagaraPosition> PositionReader,FNiagaraDataSetReaderFloat<float> SortOrderReader,int32 RendererVisibility,FNiagaraDataSetReaderInt32<int32> VisTagReader) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404180)

Комментарий исходника

```
Genrate an indirection table for particles both sorting and culling particles
```

<a id="sym-404243"></a>

## FNiagaraUIRenderContext::DrawCustomVerts

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 37 · prototype

```
void FNiagaraUIRenderContext::DrawCustomVerts(const UMaterialInterface * Material) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404184)

Комментарий исходника

```
Draw the vertices build in the scratch buffer, will clear the buffer post draw
```

<a id="sym-404244"></a>

## FNiagaraUIRenderContext::DrawCustomVerts

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 40 · prototype

```
void FNiagaraUIRenderContext::DrawCustomVerts(const UMaterialInterface * Material,const TArray<FSlateVertex> & Vertices,const TArray<SlateIndex> & Indices) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404245"></a>

## FNiagaraUIRenderContext::PositionToScreen

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 43 · function

```
FVector2f FNiagaraUIRenderContext::PositionToScreen(const FNiagaraPosition & WorldPosition) const
```

AST · строки 43–49

```
45 Объявляет — FVector2f ScreenPosition;
46 Записывает в ScreenPosition.X значение (ScreenPlane == ENiagaraUIScreenPlane::YZ ? WorldPosition.Y : WorldPosition.X) * ScreenScale + ScreenOrigin.X
47 Записывает в ScreenPosition.Y значение (ScreenPlane == ENiagaraUIScreenPlane::XY ? WorldPosition.Y : WorldPosition.Z) * -ScreenScale + ScreenOrigin.Y
48 Возвращает FVector2f(AllottedGeometry.LocalToAbsolute(FVector2D(ScreenPosition)))
```

<a id="sym-404246"></a>

## FNiagaraUIRenderContext::SizeToScreen

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 51 · function

```
FVector2f FNiagaraUIRenderContext::SizeToScreen(const FVector2f & WorldSize) const
```

AST · строки 51–54

```
53 Возвращает WorldSize * ScreenScale
```

<a id="sym-404247"></a>

## FNiagaraUIRenderContext::SetLayerId

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 57 · function

```
void FNiagaraUIRenderContext::SetLayerId(int32 InLayerId)
```

Выполняет присваивание LayerId из InLayerId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в LayerId значение InLayerId
```

<a id="sym-404248"></a>

## FNiagaraUIRenderContext::SetDrawEffect

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 58 · function

```
void FNiagaraUIRenderContext::SetDrawEffect(ESlateDrawEffect InDrawEffect)
```

Выполняет присваивание DrawEffect из InDrawEffect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в DrawEffect значение InDrawEffect
```

<a id="sym-404249"></a>

## FNiagaraUIRenderContext::SetScreenParameters

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 59 · function

```
void FNiagaraUIRenderContext::SetScreenParameters(ENiagaraUIScreenPlane InScreenPlane)
```

Выполняет присваивание ScreenPlane из InScreenPlane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в ScreenPlane значение InScreenPlane
```

<a id="sym-404250"></a>

## FNiagaraUIRenderContext::SetScreenOrigin

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 60 · function

```
void FNiagaraUIRenderContext::SetScreenOrigin(const FVector2f & InScreenOrigin)
```

Выполняет присваивание ScreenOrigin из InScreenOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в ScreenOrigin значение InScreenOrigin
```

<a id="sym-404251"></a>

## FNiagaraUIRenderContext::SetScreenOriginAlignment

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 61 · prototype

```
void FNiagaraUIRenderContext::SetScreenOriginAlignment(EHorizontalAlignment HorizontalAlignment,EVerticalAlignment VerticalAlignment)
```

[Разбор связанной реализации](symbols-0405.md#sym-404186)

<a id="sym-404252"></a>

## FNiagaraUIRenderContext::SetScreenScale

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 62 · function

```
void FNiagaraUIRenderContext::SetScreenScale(float InScreenScale)
```

Выполняет присваивание ScreenScale из InScreenScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в ScreenScale значение InScreenScale
```

<a id="sym-404253"></a>

## FNiagaraUIRenderContext::GetOrCreateMaterialHandle

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRenderContext.h, строка 65 · prototype

```
const FSlateResourceHandle & FNiagaraUIRenderContext::GetOrCreateMaterialHandle(const UMaterialInterface * Material) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404185)

<a id="sym-404254"></a>

## UNiagaraUIRendererProperties::CreateEmitterRenderer

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRendererProperties.cpp, строка 6 · function

```
FNiagaraRenderer * UNiagaraUIRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

AST · строки 6–13

```
8 Ветка препроцессора — #if WITH_NIAGARA_RENDERER_DEBUGDRAW
9   Возвращает new FNiagaraUIDebugRenderer(FeatureLevel, this, Emitter)
10   Ветка препроцессора — #else
11     Возвращает nullptr
```

<a id="sym-404255"></a>

## UNiagaraUIRendererProperties::CreateBoundsCalculator

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRendererProperties.cpp, строка 15 · function

```
FNiagaraBoundsCalculator * UNiagaraUIRendererProperties::CreateBoundsCalculator()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 15–18

```
17 Возвращает nullptr
```

<a id="sym-404256"></a>

## UNiagaraUIRendererProperties::IsSimTargetSupported

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRendererProperties.cpp, строка 20 · function

```
bool UNiagaraUIRendererProperties::IsSimTargetSupported(ENiagaraSimTarget InSimTarget) const
```

Результат определяет оператор == для левого операнда InSimTarget и правого операнда ENiagaraSimTarget::CPUSim.

AST · строки 20–23

```
22 Возвращает InSimTarget == ENiagaraSimTarget::CPUSim
```

<a id="sym-404257"></a>

## UNiagaraUIRendererProperties::CreateEmitterRenderer

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRendererProperties.h, строка 20 · prototype

```
FNiagaraRenderer * UNiagaraUIRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

[Разбор связанной реализации](symbols-0405.md#sym-404254)

Комментарий исходника

```
~ BEGIN: UNiagaraRendererProperties interface
```

<a id="sym-404258"></a>

## UNiagaraUIRendererProperties::CreateBoundsCalculator

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRendererProperties.h, строка 21 · prototype

```
FNiagaraBoundsCalculator * UNiagaraUIRendererProperties::CreateBoundsCalculator()
```

[Разбор связанной реализации](symbols-0405.md#sym-404255)

<a id="sym-404259"></a>

## UNiagaraUIRendererProperties::IsSimTargetSupported

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRendererProperties.h, строка 22 · prototype

```
bool UNiagaraUIRendererProperties::IsSimTargetSupported(ENiagaraSimTarget InSimTarget) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404256)

<a id="sym-404260"></a>

## UNiagaraUIRendererProperties::SupportsDebugDraw

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRendererProperties.h, строка 24 · function

```
bool UNiagaraUIRendererProperties::SupportsDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-404261"></a>

## UNiagaraUIRendererProperties::CreateRenderData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRendererProperties.h, строка 28 · function

```
FNiagaraUIRendererRenderData * UNiagaraUIRendererProperties::CreateRenderData(const FNiagaraEmitterInstance &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 28–28

```
28 Возвращает nullptr
```

<a id="sym-404262"></a>

## UNiagaraUIRendererProperties::ExecuteRender

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIRendererProperties.h, строка 29 · function

```
void UNiagaraUIRendererProperties::ExecuteRender(const FNiagaraUIRenderContext & RenderContext,const FNiagaraUIRendererRenderData & RendererRenderData) const
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-404263"></a>

## UNiagaraUISpriteRendererProperties::UNiagaraUISpriteRendererProperties

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 14 · prototype

```
UNiagaraUISpriteRendererProperties::UNiagaraUISpriteRendererProperties()
```

[Разбор связанной реализации](symbols-0405.md#sym-404195)

<a id="sym-404264"></a>

## UNiagaraUISpriteRendererProperties::GetUsedMaterials

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 17 · prototype

```
void UNiagaraUISpriteRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * EmitterInstance,TArray<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404199)

Комментарий исходника

```
~ BEGIN: UNiagaraRendererProperties interface
```

<a id="sym-404265"></a>

## UNiagaraUISpriteRendererProperties::PostInitProperties

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 18 · prototype

```
void UNiagaraUISpriteRendererProperties::PostInitProperties()
```

[Разбор связанной реализации](symbols-0405.md#sym-404196)

<a id="sym-404266"></a>

## UNiagaraUISpriteRendererProperties::PostLoad

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 19 · prototype

```
void UNiagaraUISpriteRendererProperties::PostLoad()
```

[Разбор связанной реализации](symbols-0405.md#sym-404197)

<a id="sym-404267"></a>

## UNiagaraUISpriteRendererProperties::GetRendererWidgets

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 21 · prototype

```
void UNiagaraUISpriteRendererProperties::GetRendererWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404200)

<a id="sym-404268"></a>

## UNiagaraUISpriteRendererProperties::GetRendererTooltipWidgets

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 22 · prototype

```
void UNiagaraUISpriteRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404201)

<a id="sym-404269"></a>

## UNiagaraUISpriteRendererProperties::GetRendererFeedback

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 23 · prototype

```
void UNiagaraUISpriteRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404202)

<a id="sym-404270"></a>

## UNiagaraUISpriteRendererProperties::CacheFromCompiledData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 25 · prototype

```
void UNiagaraUISpriteRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

[Разбор связанной реализации](symbols-0405.md#sym-404203)

<a id="sym-404271"></a>

## UNiagaraUISpriteRendererProperties::CreateRenderData

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 29 · prototype

```
FNiagaraUIRendererRenderData * UNiagaraUISpriteRendererProperties::CreateRenderData(const FNiagaraEmitterInstance & EmitterInstance) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404204)

Комментарий исходника

```
~ BEGIN: UNiagaraUIRendererProperties interface
```

<a id="sym-404272"></a>

## UNiagaraUISpriteRendererProperties::ExecuteRender

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 30 · prototype

```
void UNiagaraUISpriteRendererProperties::ExecuteRender(const FNiagaraUIRenderContext & RenderContext,const FNiagaraUIRendererRenderData & RendererRenderData) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404205)

<a id="sym-404273"></a>

## UNiagaraUISpriteRendererProperties::InitBindings

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 33 · prototype

```
void UNiagaraUISpriteRendererProperties::InitBindings()
```

[Разбор связанной реализации](symbols-0405.md#sym-404198)

<a id="sym-404274"></a>

## UNiagaraUISpriteRendererProperties::ProcessDeferredInit

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUISpriteRendererProperties.h, строка 35 · prototype

```
void UNiagaraUISpriteRendererProperties::ProcessDeferredInit()
```

[Разбор связанной реализации](symbols-0405.md#sym-404194)

<a id="sym-404275"></a>

## UNiagaraUIWidget::UNiagaraUIWidget

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIWidget.h, строка 19 · prototype

```
UNiagaraUIWidget::UNiagaraUIWidget(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0405.md#sym-404206)

<a id="sym-404276"></a>

## UNiagaraUIWidget::PostEditChangeProperty

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIWidget.h, строка 23 · prototype

```
void UNiagaraUIWidget::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0405.md#sym-404207)

<a id="sym-404277"></a>

## UNiagaraUIWidget::RebuildWidget

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIWidget.h, строка 28 · prototype

```
TSharedRef<SWidget> UNiagaraUIWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-0405.md#sym-404208)

Комментарий исходника

```
BEGIN: UWidget interface
```

<a id="sym-404278"></a>

## UNiagaraUIWidget::SynchronizeProperties

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIWidget.h, строка 29 · prototype

```
void UNiagaraUIWidget::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0405.md#sym-404209)

<a id="sym-404279"></a>

## UNiagaraUIWidget::ReleaseSlateResources

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIWidget.h, строка 30 · prototype

```
void UNiagaraUIWidget::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0405.md#sym-404210)

<a id="sym-404280"></a>

## UNiagaraUIWidget::GetPaletteCategory

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIWidget.h, строка 32 · prototype

```
const FText UNiagaraUIWidget::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0405.md#sym-404211)

<a id="sym-404281"></a>

## UNiagaraUIWidget::SetDesiredWidgetSize

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIWidget.h, строка 37 · prototype

```
void UNiagaraUIWidget::SetDesiredWidgetSize(FVector2D InSize)
```

[Разбор связанной реализации](symbols-0405.md#sym-404212)

<a id="sym-404282"></a>

## UNiagaraUIWidget::RecreateOrInitialize

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/NiagaraUIWidget.h, строка 40 · prototype

```
void UNiagaraUIWidget::RecreateOrInitialize()
```

[Разбор связанной реализации](symbols-0405.md#sym-404213)

<a id="sym-404283"></a>

## SNiagaraUIWidget::SLATE_BEGIN_ARGS

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 17 · function

```
SNiagaraUIWidget::SLATE_BEGIN_ARGS(SNiagaraUIWidget)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-404284"></a>

## SNiagaraUIWidget::SLATE_END_ARGS

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 18 · prototype

```
SNiagaraUIWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-404285"></a>

## SNiagaraUIWidget::~SNiagaraUIWidget

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 21 · prototype

```
SNiagaraUIWidget::~SNiagaraUIWidget()
```

[Разбор связанной реализации](symbols-0405.md#sym-404216)

<a id="sym-404286"></a>

## SNiagaraUIWidget::Tick

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 24 · prototype

```
void SNiagaraUIWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0405.md#sym-404217)

Комментарий исходника

```
BEGIN: SWidget interface
```

<a id="sym-404287"></a>

## SNiagaraUIWidget::OnPaint

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 25 · prototype

```
int32 SNiagaraUIWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404218)

<a id="sym-404288"></a>

## SNiagaraUIWidget::ComputeDesiredSize

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 26 · prototype

```
FVector2D SNiagaraUIWidget::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404219)

<a id="sym-404289"></a>

## SNiagaraUIWidget::ComputeVolatility

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 27 · function

```
bool SNiagaraUIWidget::ComputeVolatility() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-404290"></a>

## SNiagaraUIWidget::SetNiagaraComponent

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 31 · prototype

```
void SNiagaraUIWidget::SetNiagaraComponent(UNiagaraUIComponent * InComponent)
```

[Разбор связанной реализации](symbols-0405.md#sym-404220)

Комментарий исходника

```
Switch which component this widget reads from.
```

<a id="sym-404291"></a>

## SNiagaraUIWidget::SetDesiredSize

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 32 · prototype

```
void SNiagaraUIWidget::SetDesiredSize(FVector2D InSize)
```

[Разбор связанной реализации](symbols-0405.md#sym-404221)

<a id="sym-404292"></a>

## SNiagaraUIWidget::SetWorldToScreenScale

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 33 · prototype

```
void SNiagaraUIWidget::SetWorldToScreenScale(float InScale)
```

[Разбор связанной реализации](symbols-0405.md#sym-404222)

<a id="sym-404293"></a>

## SNiagaraUIWidget::SetWorldToScreenPlane

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 34 · prototype

```
void SNiagaraUIWidget::SetWorldToScreenPlane(ENiagaraUIScreenPlane InScreenPlane)
```

[Разбор связанной реализации](symbols-0405.md#sym-404223)

<a id="sym-404294"></a>

## SNiagaraUIWidget::SetHorizontalAlignment

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 35 · prototype

```
void SNiagaraUIWidget::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-0405.md#sym-404224)

<a id="sym-404295"></a>

## SNiagaraUIWidget::SetVerticalAlignment

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRenderer/Public/SNiagaraUIWidget.h, строка 36 · prototype

```
void SNiagaraUIWidget::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-0405.md#sym-404225)

<a id="sym-404296"></a>

## FNiagaraUIRendererEditorModule::StartupModule

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRendererEditor/Private/NiagaraUIRendererEditor.cpp, строка 10 · function

```
void FNiagaraUIRendererEditorModule::StartupModule()
```

AST · строки 10–22

```
12 Объявляет — FNiagaraEditorModule& NiagaraEditor = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
14 Вызывает NiagaraEditor.RegisterRendererCreationInfo(FNiagaraRendererCreationInfo( UNiagaraUISpriteRendererProperties::StaticClass()->GetDisplayNameText(), FText::FromString(UNiagaraUISpriteRendererProperties::StaticClass()->GetDescription()), UNiagaraUISpriteRendererProperties::StaticClass()->GetClassPathName(), FNiagaraRendererCreationInfo::FRendererFactory::CreateLambda([](UObject* OuterEmitter) { return NewObject<UNiagaraUISpriteRendererProperties>(OuterEmitter, NAME_None, RF_Transactional); })))
```

<a id="sym-404297"></a>

## FNiagaraUIRendererEditorModule::StartupModule::__anonf8a629420102

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRendererEditor/Private/NiagaraUIRendererEditor.cpp, строка 19 · function

```
FNiagaraUIRendererEditorModule::StartupModule::__anonf8a629420102(UObject* OuterEmitter)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — []
20 Возвращает NewObject<UNiagaraUISpriteRendererProperties>(OuterEmitter, NAME_None, RF_Transactional)
```

<a id="sym-404298"></a>

## FNiagaraUIRendererEditorModule::ShutdownModule

Plugins/FX/NiagaraUIRenderer/Source/NiagaraUIRendererEditor/Private/NiagaraUIRendererEditor.cpp, строка 24 · function

```
void FNiagaraUIRendererEditorModule::ShutdownModule()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-404299"></a>

## __anonc4c9503a0111::HandleWorkflowFinished

Plugins/Fab/Source/Fab/Private/FabActiveWorkflowRegistry.cpp, строка 21 · function

```
void __anonc4c9503a0111::HandleWorkflowFinished(TWeakPtr<IFabWorkflow> InWorkflow,bool bCancelled)
```

AST · строки 21–34

```
23 Объявляет — const TSharedPtr<IFabWorkflow> Workflow = InWorkflow.Pin();
24 Если (!Workflow.IsValid())
26   Завершает вызов без значения
29 Вызывает FAB_LOG("Fab workflow %s for asset %s", bCancelled ? TEXT("cancelled") : TEXT("completed"), *Workflow->AssetId)
32 Объявляет — FScopeLock Lock(&RegistryLock);
33 Вызывает Workflows.Remove(Workflow.ToSharedRef())
```

<a id="sym-404300"></a>

## FFabActiveWorkflowRegistry::TryAddWorkflow

Plugins/Fab/Source/Fab/Private/FabActiveWorkflowRegistry.cpp, строка 37 · function

```
bool FFabActiveWorkflowRegistry::TryAddWorkflow(const TSharedRef<IFabWorkflow> & InWorkflow)
```

AST · строки 37–60

```
39 Объявляет — FScopeLock Lock(&RegistryLock);
41 Объявляет — const bool bAlreadyInFlight = Workflows.ContainsByPredicate( [&InWorkflow](const TSharedRef<IFabWorkflow>& Workflow) { return Workflow->AssetId == InWorkflow->AssetId; } );
48 Если (bAlreadyInFlight)
50   Вызывает FAB_LOG("The listing with Id %s is already being processed.", *InWorkflow->AssetId)
51   Возвращает false
54 Вызывает Workflows.Add(InWorkflow)
55 Вызывает InWorkflow->OnFabWorkflowComplete().BindStatic(&HandleWorkflowFinished, InWorkflow.ToWeakPtr(), false)
56 Вызывает InWorkflow->OnFabWorkflowCancel().BindStatic(&HandleWorkflowFinished, InWorkflow.ToWeakPtr(), true)
58 Вызывает FAB_LOG("Fab workflow registered for asset %s (%d in flight)", *InWorkflow->AssetId, Workflows.Num())
59 Возвращает true
```

<a id="sym-404301"></a>

## FFabActiveWorkflowRegistry::TryAddWorkflow::__anonc4c9503a0202

Plugins/Fab/Source/Fab/Private/FabActiveWorkflowRegistry.cpp, строка 43 · function

```
FFabActiveWorkflowRegistry::TryAddWorkflow::__anonc4c9503a0202(const TSharedRef<IFabWorkflow>& Workflow)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [&InWorkflow]
44 Возвращает Workflow->AssetId == InWorkflow->AssetId
```

<a id="sym-404302"></a>

## FFabActiveWorkflowRegistry::Shutdown

Plugins/Fab/Source/Fab/Private/FabActiveWorkflowRegistry.cpp, строка 62 · function

```
void FFabActiveWorkflowRegistry::Shutdown()
```

AST · строки 62–76

```
64 Объявляет — TArray<TSharedRef<IFabWorkflow>> Released;
66 Объявляет — FScopeLock Lock(&RegistryLock);
67 Записывает в Released значение MoveTemp(Workflows)
71 Перебор — for (const TSharedRef<IFabWorkflow>& Workflow : Released)
73   Вызывает Workflow->OnFabWorkflowComplete().Unbind()
74   Вызывает Workflow->OnFabWorkflowCancel().Unbind()
```

<a id="sym-404303"></a>

## FFabActiveWorkflowRegistry::TryAddWorkflow

Plugins/Fab/Source/Fab/Private/FabActiveWorkflowRegistry.h, строка 26 · prototype

```
bool FFabActiveWorkflowRegistry::TryAddWorkflow(const TSharedRef<IFabWorkflow> & InWorkflow)
```

[Разбор связанной реализации](symbols-0405.md#sym-404300)

Комментарий исходника

```
Takes ownership of the workflow and binds its completion and cancellation delegates, which
this registry owns exclusively. Call before Execute() so a synchronous finish still
unregisters.

@return False if a workflow for the same asset id is already in flight, in which case the
        workflow is neither stored nor bound and must not be executed.
```

<a id="sym-404304"></a>

## FFabActiveWorkflowRegistry::Shutdown

Plugins/Fab/Source/Fab/Private/FabActiveWorkflowRegistry.h, строка 29 · prototype

```
void FFabActiveWorkflowRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-0405.md#sym-404302)

Комментарий исходника

```
Releases and unbinds everything still in flight. Called at module shutdown.
```

<a id="sym-404305"></a>

## FabAuthentication::Init

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 18 · function

```
void FabAuthentication::Init()
```

AST · строки 18–106

```
20 Объявляет — IEOSSDKManager* SDKManager = IEOSSDKManager::Get();
21 Если (SDKManager && SDKManager->IsInitialized())
23   Объявляет — const UFabSettings* FabSettings = GetDefault<UFabSettings>();
24   Объявляет — FString ProductId;
25   Объявляет — FString SandboxId;
26   Объявляет — FString DeploymentId;
27   Объявляет — FString ClientId;
28   Объявляет — FString ClientSecret;
29   Объявляет — FString EncryptionKey;
30   Объявляет — const UEosConstants* const Constants = Cast<UEosConstants>(FSoftObjectPath("/Fab/Data/FabEos.FabEos").TryLoad());
31   Выбор ветви — switch (FabSettings->Environment)
33     Ветка EFabEnvironment::Prod
35       Записывает в ProductId значение Constants->Prod.ProductId
36       Записывает в SandboxId значение Constants->Prod.SandboxId
37       Записывает в DeploymentId значение Constants->Prod.DeploymentId
38       Записывает в ClientId значение Constants->Prod.ClientCredentialsId
39       Записывает в ClientSecret значение Constants->Prod.ClientCredentialsSecret
40       Записывает в EncryptionKey значение Constants->Prod.EncryptionKey
41       Выходит из ближайшего цикла или switch — break;
43     Ветка EFabEnvironment::Gamedev
45       Записывает в ProductId значение Constants->GameDev.ProductId
46       Записывает в SandboxId значение Constants->GameDev.SandboxId
47       Записывает в DeploymentId значение Constants->GameDev.DeploymentId
48       Записывает в ClientId значение Constants->GameDev.ClientCredentialsId
49       Записывает в ClientSecret значение Constants->GameDev.ClientCredentialsSecret
50       Записывает в EncryptionKey значение Constants->GameDev.EncryptionKey
51       Выходит из ближайшего цикла или switch — break;
53     Ветка default
55       Записывает в ProductId значение Constants->Prod.ProductId
56       Записывает в SandboxId значение Constants->Prod.SandboxId
57       Записывает в DeploymentId значение Constants->Prod.DeploymentId
58       Записывает в ClientId значение Constants->Prod.ClientCredentialsId
59       Записывает в ClientSecret значение Constants->Prod.ClientCredentialsSecret
60       Записывает в EncryptionKey значение Constants->Prod.EncryptionKey
64   Объявляет — const FTCHARToUTF8 Utf8ProductId(*ProductId);
65   Объявляет — const FTCHARToUTF8 Utf8SandboxId(*SandboxId);
66   Объявляет — const FTCHARToUTF8 Utf8ClientId(*ClientId);
67   Объявляет — const FTCHARToUTF8 Utf8ClientSecret(*ClientSecret);
68   Объявляет — const FTCHARToUTF8 Utf8EncryptionKey(*EncryptionKey);
69   Объявляет — const FTCHARToUTF8 Utf8DeploymentId(*DeploymentId);
72   Объявляет — EOS_Platform_Options PlatformOptions = {};
73   Записывает в PlatformOptions.ApiVersion значение EOS_PLATFORM_OPTIONS_API_LATEST
75   Записывает в PlatformOptions.ClientCredentials.ClientId значение Utf8ClientId.Get()
76   Записывает в PlatformOptions.ClientCredentials.ClientSecret значение Utf8ClientSecret.Get()
77   Записывает в PlatformOptions.ProductId значение Utf8ProductId.Get()
78   Записывает в PlatformOptions.DeploymentId значение Utf8DeploymentId.Get()
79   Записывает в PlatformOptions.SandboxId значение Utf8SandboxId.Get()
80   Записывает в PlatformOptions.EncryptionKey значение Utf8EncryptionKey.Get()
82   Записывает в PlatformOptions.bIsServer значение EOS_FALSE
83   Записывает в PlatformOptions.Flags значение 0
84   Обновляет PlatformOptions.Flags операцией |= с EOS_PF_DISABLE_OVERLAY
85   Записывает в PlatformOptions.Reserved значение nullptr
86   Записывает в PlatformOptions.TickBudgetInMilliseconds значение 0
87   Записывает в PlatformOptions.IntegratedPlatformOptionsContainerHandle значение nullptr
89   Если (FabSettings->Environment == EFabEnvironment::Gamedev)
91     Объявляет — static struct FReservedOptions { int32_t ApiVersion; const char* BackendEnvironment; } ReservedOptions = {1, "GameDev"};
97     Записывает в PlatformOptions.Reserved значение &ReservedOptions
100   Записывает в PlatformHandle значение SDKManager->CreatePlatform(PlatformOptions)
102 Иначе
104   Вызывает FAB_LOG_ERROR("EOS is not initialized.")
```

<a id="sym-404306"></a>

## FabAuthentication::Shutdown

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 108 · function

```
void FabAuthentication::Shutdown()
```

Передаёт управление PlatformHandle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает PlatformHandle.Reset()
```

<a id="sym-404307"></a>

## FabAuthentication::ExchangeCodeLoginCompleteCallbackFn

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 113 · function

```
void EOS_CALL FabAuthentication::ExchangeCodeLoginCompleteCallbackFn(const EOS_Auth_LoginCallbackInfo * Data)
```

AST · строки 113–155

```
115 Если (Data->ResultCode == EOS_EResult::EOS_Success)
117   Вызывает FAB_LOG("User logged in")
118   Объявляет — const int32_t AccountsCount = EOS_Auth_GetLoggedInAccountsCount(AuthHandle);
119   Цикл — for (int32_t AccountIdx = 0; AccountIdx < AccountsCount; ++AccountIdx)
121     Объявляет — const EOS_EpicAccountId AccountId = EOS_Auth_GetLoggedInAccountByIndex(AuthHandle, AccountIdx);
122     Объявляет — EOS_ELoginStatus LoginStatus = EOS_Auth_GetLoginStatus(AuthHandle, Data->LocalUserId);
123     Записывает в EpicAccountId значение AccountId
126   Вызывает LoggedIn()
127   Завершает вызов без значения
129 Иначе
129   Если (Data->ResultCode == EOS_EResult::EOS_Auth_PinGrantCode)
131     Вызывает FAB_LOG_ERROR("Login pin grant code")
133   Иначе
133     Если (Data->ResultCode == EOS_EResult::EOS_Auth_MFARequired)
135       Вызывает FAB_LOG_ERROR("Login MFA required")
137     Иначе
137       Если (Data->ResultCode == EOS_EResult::EOS_InvalidUser)
139         Вызывает FAB_LOG_ERROR("Invalid user")
141       Иначе
141         Если (Data->ResultCode == EOS_EResult::EOS_Auth_AccountFeatureRestricted)
143           Вызывает FAB_LOG_ERROR("Login failed, account is restricted")
145         Иначе
145           Если (EOS_EResult_IsOperationComplete(Data->ResultCode))
147             Объявляет — const FString Code = EOS_EResult_ToString(Data->ResultCode);
148             Вызывает FAB_LOG_ERROR("Login failed - error code: %s", *Code)
150           Иначе
152             Объявляет — const FString Code = EOS_EResult_ToString(Data->ResultCode);
153             Вызывает FAB_LOG_ERROR("Login failed - error code: %s", *Code)
```

<a id="sym-404308"></a>

## FabAuthentication::PersistLoginCompleteCallbackFn

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 157 · function

```
void EOS_CALL FabAuthentication::PersistLoginCompleteCallbackFn(const EOS_Auth_LoginCallbackInfo * Data)
```

AST · строки 157–203

```
159 Если (Data->ResultCode == EOS_EResult::EOS_Success)
161   Вызывает FAB_LOG("User logged in")
162   Объявляет — const int32_t AccountsCount = EOS_Auth_GetLoggedInAccountsCount(AuthHandle);
163   Цикл — for (int32_t AccountIdx = 0; AccountIdx < AccountsCount; ++AccountIdx)
165     Объявляет — const EOS_EpicAccountId AccountId = EOS_Auth_GetLoggedInAccountByIndex(AuthHandle, AccountIdx);
166     Объявляет — EOS_ELoginStatus LoginStatus = EOS_Auth_GetLoginStatus(AuthHandle, Data->LocalUserId);
167     Записывает в EpicAccountId значение AccountId
170   Вызывает LoggedIn()
171   Завершает вызов без значения
173 Иначе
173   Если (Data->ResultCode == EOS_EResult::EOS_Auth_PinGrantCode)
175     Вызывает FAB_LOG_ERROR("Login pin grant code")
177   Иначе
177     Если (Data->ResultCode == EOS_EResult::EOS_Auth_MFARequired)
179       Вызывает FAB_LOG_ERROR("Login MFA required")
181     Иначе
181       Если (Data->ResultCode == EOS_EResult::EOS_InvalidUser)
183         Вызывает FAB_LOG_ERROR("Invalid user")
185       Иначе
185         Если (Data->ResultCode == EOS_EResult::EOS_Auth_AccountFeatureRestricted)
187           Вызывает FAB_LOG_ERROR("Login failed, account is restricted")
189         Иначе
189           Если (EOS_EResult_IsOperationComplete(Data->ResultCode))
191             Объявляет — const FString Code = EOS_EResult_ToString(Data->ResultCode);
192             Вызывает FAB_LOG_ERROR("Login failed - error code: %s", *Code)
194           Иначе
196             Объявляет — const FString Code = EOS_EResult_ToString(Data->ResultCode);
197             Вызывает FAB_LOG_ERROR("Login failed - error code: %s", *Code)
202 Вызывает LoginUsingExchangeCode("")
```

<a id="sym-404309"></a>

## FabAuthentication::AccountPortalLoginCompleteCallbackFn

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 205 · function

```
void EOS_CALL FabAuthentication::AccountPortalLoginCompleteCallbackFn(const EOS_Auth_LoginCallbackInfo * Data)
```

AST · строки 205–246

```
207 Если (Data->ResultCode == EOS_EResult::EOS_Success)
209   Вызывает FAB_LOG("User logged in")
210   Объявляет — const int32_t AccountsCount = EOS_Auth_GetLoggedInAccountsCount(AuthHandle);
211   Цикл — for (int32_t AccountIdx = 0; AccountIdx < AccountsCount; ++AccountIdx)
213     Объявляет — const EOS_EpicAccountId AccountId = EOS_Auth_GetLoggedInAccountByIndex(AuthHandle, AccountIdx);
214     Объявляет — EOS_ELoginStatus LoginStatus = EOS_Auth_GetLoginStatus(AuthHandle, Data->LocalUserId);
215     Записывает в EpicAccountId значение AccountId
218   Вызывает LoggedIn()
220 Иначе
220   Если (Data->ResultCode == EOS_EResult::EOS_Auth_PinGrantCode)
222     Вызывает FAB_LOG_ERROR("Login pin grant code")
224   Иначе
224     Если (Data->ResultCode == EOS_EResult::EOS_Auth_MFARequired)
226       Вызывает FAB_LOG_ERROR("Login MFA required")
228     Иначе
228       Если (Data->ResultCode == EOS_EResult::EOS_InvalidUser)
230         Вызывает FAB_LOG_ERROR("Invalid user")
232       Иначе
232         Если (Data->ResultCode == EOS_EResult::EOS_Auth_AccountFeatureRestricted)
234           Вызывает FAB_LOG_ERROR("Login failed, account is restricted")
236         Иначе
236           Если (EOS_EResult_IsOperationComplete(Data->ResultCode))
238             Объявляет — const FString Code = EOS_EResult_ToString(Data->ResultCode);
239             Вызывает FAB_LOG_ERROR("Login failed - error code: %s", *Code)
241           Иначе
243             Объявляет — const FString Code = EOS_EResult_ToString(Data->ResultCode);
244             Вызывает FAB_LOG_ERROR("Login failed - error code: %s", *Code)
```

<a id="sym-404310"></a>

## FabAuthentication::LoginUsingExchangeCode

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 248 · function

```
bool FabAuthentication::LoginUsingExchangeCode(FString ExchangeCode)
```

AST · строки 248–286

```
250 Вызывает FAB_LOG("Logging in using exchange code")
252 Если (!PlatformHandle)
254   Вызывает FAB_LOG_ERROR("Invalid EOS platform handle.")
255   Возвращает false
258 Если (ExchangeCode.IsEmpty())
260   Вызывает FAB_LOG("Reading exchange code from commandline")
261   Объявляет — FString AuthType;
262   Если (FParse::Value(FCommandLine::Get(), TEXT("AUTH_TYPE="), AuthType) && AuthType == TEXT("exchangecode"))
264     Вызывает FParse::Value(FCommandLine::Get(), TEXT("AUTH_PASSWORD="), ExchangeCode)
268 Записывает в AuthHandle значение EOS_Platform_GetAuthInterface(*PlatformHandle)
270 Объявляет — EOS_Auth_Credentials Credentials = {0};
271 Записывает в Credentials.ApiVersion значение EOS_AUTH_CREDENTIALS_API_LATEST
273 Записывает в Credentials.Type значение EOS_ELoginCredentialType::EOS_LCT_ExchangeCode
274 Записывает в Credentials.Id значение ""
276 Объявляет — const FTCHARToUTF8 UTF8Token(*ExchangeCode);
277 Записывает в Credentials.Token значение UTF8Token.Get()
279 Объявляет — EOS_Auth_LoginOptions LoginOptions = {0};
280 Записывает в LoginOptions.ApiVersion значение EOS_AUTH_LOGIN_API_LATEST
281 Записывает в LoginOptions.Credentials значение &Credentials
283 Вызывает EOS_Auth_Login(AuthHandle, &LoginOptions, nullptr, ExchangeCodeLoginCompleteCallbackFn)
285 Возвращает true
```

<a id="sym-404311"></a>

## FabAuthentication::LoginUsingPersist

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 288 · function

```
bool FabAuthentication::LoginUsingPersist()
```

AST · строки 288–312

```
290 Вызывает FAB_LOG("Logging in using persist")
292 Если (!PlatformHandle)
294   Вызывает FAB_LOG_ERROR("Invalid EOS platform handle.")
295   Возвращает false
298 Записывает в AuthHandle значение EOS_Platform_GetAuthInterface(*PlatformHandle)
300 Объявляет — EOS_Auth_Credentials Credentials = {0};
301 Записывает в Credentials.ApiVersion значение EOS_AUTH_CREDENTIALS_API_LATEST
303 Записывает в Credentials.Type значение EOS_ELoginCredentialType::EOS_LCT_PersistentAuth
305 Объявляет — EOS_Auth_LoginOptions LoginOptions = {0};
306 Записывает в LoginOptions.ApiVersion значение EOS_AUTH_LOGIN_API_LATEST
307 Записывает в LoginOptions.Credentials значение &Credentials
309 Вызывает EOS_Auth_Login(AuthHandle, &LoginOptions, nullptr, PersistLoginCompleteCallbackFn)
311 Возвращает true
```

<a id="sym-404312"></a>

## FabAuthentication::LoginUsingAccountPortal

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 314 · function

```
bool FabAuthentication::LoginUsingAccountPortal()
```

AST · строки 314–338

```
316 Вызывает FAB_LOG("Logging in using account portal")
318 Если (!PlatformHandle)
320   Вызывает FAB_LOG_ERROR("Invalid EOS platform handle.")
321   Возвращает false
324 Записывает в AuthHandle значение EOS_Platform_GetAuthInterface(*PlatformHandle)
326 Объявляет — EOS_Auth_Credentials Credentials = {0};
327 Записывает в Credentials.ApiVersion значение EOS_AUTH_CREDENTIALS_API_LATEST
329 Записывает в Credentials.Type значение EOS_ELoginCredentialType::EOS_LCT_AccountPortal
331 Объявляет — EOS_Auth_LoginOptions LoginOptions = {0};
332 Записывает в LoginOptions.ApiVersion значение EOS_AUTH_LOGIN_API_LATEST
333 Записывает в LoginOptions.Credentials значение &Credentials
335 Вызывает EOS_Auth_Login(AuthHandle, &LoginOptions, nullptr, AccountPortalLoginCompleteCallbackFn)
337 Возвращает true
```

<a id="sym-404313"></a>

## FabAuthentication::DeletePersistentAuthCompleteCallbackFn

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 340 · function

```
void EOS_CALL FabAuthentication::DeletePersistentAuthCompleteCallbackFn(const EOS_Auth_DeletePersistentAuthCallbackInfo * Data)
```

AST · строки 340–354

```
342 Если (Data->ResultCode == EOS_EResult::EOS_Success)
344   Вызывает FAB_LOG("Persistent auth deleted")
346 Иначе
346   Если (Data->ResultCode == EOS_EResult::EOS_NotFound)
348     Вызывает FAB_LOG("Persistent auth not found - unable to delete")
350   Иначе
352     Вызывает FAB_LOG_ERROR("Unable to delete persistent auth")
```

<a id="sym-404314"></a>

## FabAuthentication::PrintAuthToken

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 356 · function

```
void FabAuthentication::PrintAuthToken(const EOS_Auth_Token * InAuthToken)
```

AST · строки 356–361

```
358 Вызывает FAB_LOG("User client id: %s", *FString(InAuthToken->ClientId))
```

<a id="sym-404315"></a>

## FabAuthentication::LoggedIn

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 363 · function

```
void FabAuthentication::LoggedIn()
```

AST · строки 363–381

```
365 Объявляет — EOS_Auth_Token* UserAuthToken = nullptr;
367 Объявляет — EOS_Auth_CopyUserAuthTokenOptions CopyTokenOptions = {0};
368 Записывает в CopyTokenOptions.ApiVersion значение EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST
370 Если (EOS_Auth_CopyUserAuthToken(AuthHandle, &CopyTokenOptions, EpicAccountId, &UserAuthToken) == EOS_EResult::EOS_Success)
372   Объявляет — const FString AccessToken = FString(UserAuthToken->AccessToken);
373   Вызывает PrintAuthToken(UserAuthToken)
374   Вызывает EOS_Auth_Token_Release(UserAuthToken)
375   Вызывает FFabBrowser::LoggedIn(AccessToken)
377 Иначе
379   Вызывает FAB_LOG_ERROR("User auth token is invalid")
```

<a id="sym-404316"></a>

## FabAuthentication::OnLogoutCallbackFn

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 383 · function

```
void EOS_CALL FabAuthentication::OnLogoutCallbackFn(const EOS_Auth_LogoutCallbackInfo * Data)
```

AST · строки 383–396

```
385 Если (Data->ResultCode != EOS_EResult::EOS_Success)
387   Вызывает FAB_LOG_ERROR("EOS_Auth_Logout failed")
389 Иначе
391   Объявляет — EOS_Auth_DeletePersistentAuthOptions Options = {};
392   Записывает в Options.ApiVersion значение EOS_AUTH_DELETEPERSISTENTAUTH_API_LATEST
394   Вызывает EOS_Auth_DeletePersistentAuth(AuthHandle, &Options, nullptr, DeletePersistentAuthCompleteCallbackFn)
```

<a id="sym-404317"></a>

## FabAuthentication::DeletePersistentAuth

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 398 · function

```
void FabAuthentication::DeletePersistentAuth()
```

AST · строки 398–408

```
400 Вызывает FAB_LOG("Delete persist auth")
402 Объявляет — EOS_Auth_LogoutOptions LogoutOptions = {};
404 Записывает в LogoutOptions.ApiVersion значение EOS_AUTH_LOGOUT_API_LATEST
405 Записывает в LogoutOptions.LocalUserId значение EpicAccountId
407 Вызывает EOS_Auth_Logout(AuthHandle, &LogoutOptions, nullptr, OnLogoutCallbackFn)
```

<a id="sym-404318"></a>

## FabAuthentication::GetAuthToken

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 410 · function

```
FString FabAuthentication::GetAuthToken()
```

AST · строки 410–428

```
412 Объявляет — EOS_Auth_Token* UserAuthToken = nullptr;
414 Объявляет — EOS_Auth_CopyUserAuthTokenOptions CopyTokenOptions = {0};
415 Записывает в CopyTokenOptions.ApiVersion значение EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST
417 Если (EOS_Auth_CopyUserAuthToken(AuthHandle, &CopyTokenOptions, EpicAccountId, &UserAuthToken) == EOS_EResult::EOS_Success)
419   Объявляет — const FString AccessToken = FString(UserAuthToken->AccessToken);
420   Вызывает EOS_Auth_Token_Release(UserAuthToken)
421   Возвращает AccessToken
423 Иначе
425   Вызывает FAB_LOG_ERROR("User auth token is invalid - unable to get auth token")
426   Возвращает ""
```

<a id="sym-404319"></a>

## FabAuthentication::GetRefreshToken

Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp, строка 430 · function

```
FString FabAuthentication::GetRefreshToken()
```

AST · строки 430–448

```
432 Объявляет — EOS_Auth_Token* UserAuthToken = nullptr;
434 Объявляет — EOS_Auth_CopyUserAuthTokenOptions CopyTokenOptions = {0};
435 Записывает в CopyTokenOptions.ApiVersion значение EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST
437 Если (EOS_Auth_CopyUserAuthToken(AuthHandle, &CopyTokenOptions, EpicAccountId, &UserAuthToken) == EOS_EResult::EOS_Success)
439   Объявляет — const FString RefreshToken = FString(UserAuthToken->RefreshToken);
440   Вызывает EOS_Auth_Token_Release(UserAuthToken)
441   Возвращает RefreshToken
443 Иначе
445   Вызывает FAB_LOG_ERROR("User auth token is invalid - unable to get refresh token")
446   Возвращает ""
```

<a id="sym-404320"></a>

## FabAuthentication::Init

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 114 · prototype

```
void FabAuthentication::Init()
```

[Разбор связанной реализации](symbols-0405.md#sym-404305)

<a id="sym-404321"></a>

## FabAuthentication::Shutdown

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 115 · prototype

```
void FabAuthentication::Shutdown()
```

[Разбор связанной реализации](symbols-0405.md#sym-404306)

<a id="sym-404322"></a>

## FabAuthentication::LoginUsingExchangeCode

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 117 · prototype

```
bool FabAuthentication::LoginUsingExchangeCode(FString ExchangeCode)
```

[Разбор связанной реализации](symbols-0405.md#sym-404310)

<a id="sym-404323"></a>

## FabAuthentication::LoginUsingRefreshToken

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 118 · prototype

```
bool FabAuthentication::LoginUsingRefreshToken(FString RefreshToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-404324"></a>

## FabAuthentication::LoginUsingAccountPortal

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 119 · prototype

```
bool FabAuthentication::LoginUsingAccountPortal()
```

[Разбор связанной реализации](symbols-0405.md#sym-404312)

<a id="sym-404325"></a>

## FabAuthentication::LoginUsingPersist

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 120 · prototype

```
bool FabAuthentication::LoginUsingPersist()
```

[Разбор связанной реализации](symbols-0405.md#sym-404311)

<a id="sym-404326"></a>

## FabAuthentication::GetAuthToken

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 122 · prototype

```
FString FabAuthentication::GetAuthToken()
```

[Разбор связанной реализации](symbols-0405.md#sym-404318)

<a id="sym-404327"></a>

## FabAuthentication::GetRefreshToken

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 123 · prototype

```
FString FabAuthentication::GetRefreshToken()
```

[Разбор связанной реализации](symbols-0405.md#sym-404319)

<a id="sym-404328"></a>

## FabAuthentication::DeletePersistentAuth

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 128 · prototype

```
void FabAuthentication::DeletePersistentAuth()
```

[Разбор связанной реализации](symbols-0405.md#sym-404317)

Комментарий исходника

```
Deletes any locally stored persistent auth credentials for the currently logged in user of the local device.
```

<a id="sym-404329"></a>

## FabAuthentication::PrintAuthToken

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 133 · prototype

```
void FabAuthentication::PrintAuthToken(const EOS_Auth_Token * InAuthToken)
```

[Разбор связанной реализации](symbols-0405.md#sym-404314)

Комментарий исходника

```
Utility for printing auth token info
```

<a id="sym-404330"></a>

## FabAuthentication::LoggedIn

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 136 · prototype

```
void FabAuthentication::LoggedIn()
```

[Разбор связанной реализации](symbols-0405.md#sym-404315)

Комментарий исходника

```
Called when successfully logged in
```

<a id="sym-404331"></a>

## FabAuthentication::ExchangeCodeLoginCompleteCallbackFn

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 141 · prototype

```
void EOS_CALL FabAuthentication::ExchangeCodeLoginCompleteCallbackFn(const EOS_Auth_LoginCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0405.md#sym-404307)

Комментарий исходника

```
Callback that is fired when the login operation completes, either successfully or in error
```

<a id="sym-404332"></a>

## FabAuthentication::AccountPortalLoginCompleteCallbackFn

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 146 · prototype

```
void EOS_CALL FabAuthentication::AccountPortalLoginCompleteCallbackFn(const EOS_Auth_LoginCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0405.md#sym-404309)

Комментарий исходника

```
Callback that is fired when the login operation completes, either successfully or in error
```

<a id="sym-404333"></a>

## FabAuthentication::PersistLoginCompleteCallbackFn

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 151 · prototype

```
void EOS_CALL FabAuthentication::PersistLoginCompleteCallbackFn(const EOS_Auth_LoginCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0405.md#sym-404308)

Комментарий исходника

```
Callback that is fired when the login operation completes, either successfully or in error
```

<a id="sym-404334"></a>

## FabAuthentication::DeletePersistentAuthCompleteCallbackFn

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 156 · prototype

```
void EOS_CALL FabAuthentication::DeletePersistentAuthCompleteCallbackFn(const EOS_Auth_DeletePersistentAuthCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0405.md#sym-404313)

Комментарий исходника

```
Callback that is fired when the delete persistent auth operation completes, either successfully or in error
```

<a id="sym-404335"></a>

## FabAuthentication::OnLogoutCallbackFn

Plugins/Fab/Source/Fab/Private/FabAuthentication.h, строка 158 · prototype

```
void EOS_CALL FabAuthentication::OnLogoutCallbackFn(const EOS_Auth_LogoutCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0405.md#sym-404316)

<a id="sym-404336"></a>

## FFabWindowMoveMessageHandler::~FFabWindowMoveMessageHandler

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 83 · prototype

```
FFabWindowMoveMessageHandler::~FFabWindowMoveMessageHandler()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-404337"></a>

## FFabWindowMoveMessageHandler::ProcessMessage

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 87 · function

```
bool FFabWindowMoveMessageHandler::ProcessMessage(HWND,uint32 msg,WPARAM,LPARAM,int32 &)
```

AST · строки 87–95

```
89 Если (msg == WM_EXITSIZEMOVE && OnMoveEnded)
91   Вызывает OnMoveEnded()
92   Возвращает false
94 Возвращает false
```

<a id="sym-404338"></a>

## FFabBrowser::Init

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 101 · function

```
void FFabBrowser::Init()
```

AST · строки 101–119

```
103 Записывает в bIsShuttingDown значение false
104 Вызывает RegisterSlateStyle()
105 Вызывает SetupEntryPoints()
106 Вызывает ExtendContextMenuInContentBrowser()
110 Записывает в CultureChangedHandle значение FInternationalization::Get().OnCultureChanged().AddLambda([LanguageName = FInternationalization::Get().GetCurrentLanguage()->GetName()]() mutable { const FString NewLanguageName = FInternationalization::Get().GetCurrentLanguage()->GetName(); if (NewLanguageName != LanguageName) { LanguageName = NewLanguageName; NotifyAllTabsLocaleChanged(); } })
```

<a id="sym-404339"></a>

## FFabBrowser::Init::__anon779c73ce0102

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 111 · function

```
FFabBrowser::Init::__anon779c73ce0102()
```

Лямбда AST · строки 111–118

```
110 Захват лямбды — [LanguageName = FInternationalization::Get().GetCurrentLanguage()->GetName()]
112 Объявляет — const FString NewLanguageName = FInternationalization::Get().GetCurrentLanguage()->GetName();
113 Если (NewLanguageName != LanguageName)
115   Записывает в LanguageName значение NewLanguageName
116   Вызывает NotifyAllTabsLocaleChanged()
```

<a id="sym-404340"></a>

## FFabBrowser::ExtendContextMenuInContentBrowser

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 121 · function

```
void FFabBrowser::ExtendContextMenuInContentBrowser()
```

AST · строки 121–131

```
123 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
124 Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& MenuExtenders = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
125 Объявляет — FAssetViewExtraStateGenerator StateGenerator( FOnGenerateAssetViewExtraStateIndicators::CreateStatic(&FFabBrowser::OnFabAssetIconGenerate), FOnGenerateAssetViewExtraStateIndicators() );
129 Вызывает ContentBrowserModule.AddAssetViewExtraStateGenerator(StateGenerator)
130 Вызывает MenuExtenders.Add(FContentBrowserMenuExtender_SelectedAssets::CreateStatic(&FFabBrowser::OnExtendContentBrowserAssetSelectionMenu))
```

<a id="sym-404341"></a>

## FFabBrowser::RegisterSlateStyle

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 133 · function

```
void FFabBrowser::RegisterSlateStyle()
```

AST · строки 133–147

```
135 Записывает в SlateStyleSet значение MakeUnique<FSlateStyleSet>(TEXT("FabStyle"))
136 Вызывает SlateStyleSet->SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("Fab"))->GetBaseDir() / TEXT("Resources"))
138 Объявляет — const FString IconPath = SlateStyleSet->RootToContentDir(TEXT("FabLogo.svg"));
139 Объявляет — const FString AlternateIconPath = SlateStyleSet->RootToContentDir(TEXT("FabLogoAlternate.svg"));
140 Вызывает SlateStyleSet->Set(FabMenuIconName, new FSlateVectorImageBrush(IconPath, CoreStyleConstants::Icon16x16))
141 Вызывает SlateStyleSet->Set(FabAssetIconName, new FSlateVectorImageBrush(AlternateIconPath, CoreStyleConstants::Icon20x20))
142 Вызывает SlateStyleSet->Set(FabToolbarIconName, new FSlateVectorImageBrush(IconPath, CoreStyleConstants::Icon20x20))
144 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*SlateStyleSet)
146 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-404342"></a>

## FFabBrowser::SetupEntryPoints

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 149 · function

```
void FFabBrowser::SetupEntryPoints()
```

AST · строки 149–202

```
151 Объявляет — const FUIAction InvokeTabAction = FUIAction( FExecuteAction::CreateLambda( []() { CreateNewFabTab(); } ), FCanExecuteAction() );
162 Объявляет — FToolMenuSection& SaveSection = UToolMenus::Get()->ExtendMenu("ContentBrowser.Toolbar")->FindOrAddSection("Save");
163 Объявляет — FToolMenuEntry& ToolMenuEntry = SaveSection.AddEntry( FToolMenuEntry::InitToolBarButton( "OpenFabWindow", InvokeTabAction, FabLabel, FabTooltip, FSlateIcon(SlateStyleSet->GetStyleSetName(), FabToolbarIconName), EUserInterfaceActionType::Button ) );
173 Записывает в ToolMenuEntry.InsertPosition.Position значение EToolMenuInsertType::Last
174 Записывает в ToolMenuEntry.StyleNameOverride значение "ContentBrowser.ToolBar.Buttons"
177 Объявляет — FToolMenuEntry FabMenuEntry = FToolMenuEntry::InitMenuEntry( "OpenFabTab", FabLabel, FabTooltip, FSlateIcon(SlateStyleSet->GetStyleSetName(), FabMenuIconName), InvokeTabAction );
186 Объявляет — UToolMenu* WindowMenu = UToolMenus::Get()->ExtendMenu("MainFrame.MainMenu.Window");
187 Объявляет — FToolMenuSection& ContentSection = WindowMenu->FindOrAddSection("GetContent", NSLOCTEXT("MainAppMenu", "GetContentHeader", "Get Content"));
188 Объявляет — FToolMenuEntry& FabEntry = ContentSection.AddEntry(FabMenuEntry);
189 Записывает в FabEntry.InsertPosition.Position значение EToolMenuInsertType::First
193 Вызывает UToolMenus::Get()->ExtendMenu(TEXT("ContentBrowser.AddNewContextMenu"))->AddSection(TEXT("ContentBrowserGetContent"), LOCTEXT("GetContentText", "Get Content")).AddEntry( FToolMenuEntry::InitMenuEntry(TEXT("OpenFabWindow"), FabLabel, FabTooltip, FSlateIcon(SlateStyleSet->GetStyleSetName(), FabMenuIconName), InvokeTabAction) )
198 Объявляет — FToolMenuEntry& FabEntry = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.AddQuickMenu")->FindOrAddSection("Content").AddEntry(FabMenuEntry);
199 Записывает в FabEntry.InsertPosition.Name значение "ImportContent"
200 Записывает в FabEntry.InsertPosition.Position значение EToolMenuInsertType::After
```

<a id="sym-404343"></a>

## FFabBrowser::SetupEntryPoints::__anon779c73ce0202

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 154 · function

```
FFabBrowser::SetupEntryPoints::__anon779c73ce0202()
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — []
155 Вызывает CreateNewFabTab()
```

<a id="sym-404344"></a>

## FFabBrowser::OnExtendContentBrowserAssetSelectionMenu

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 205 · function

```
TSharedRef<FExtender> FFabBrowser::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 205–247

```
207 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
209 Если (SelectedAssets.Num() != 1)
211   Возвращает Extender
213 Объявляет — const FAssetData AssetData = SelectedAssets[0];
214 Объявляет — const FString ObjectPath = AssetData.GetObjectPathString();
215 Объявляет — FString FabListingId;
216 Вызывает UFabLocalAssets::GetListingID(ObjectPath, FabListingId)
218 Если (FabListingId.IsEmpty())
220   Возвращает Extender
223 Вызывает Extender->AddMenuExtension( "CommonAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda( [FabListingId](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry( LOCTEXT("Fab.ViewInFab", "View in Fab"), LOCTEXT("Fab.ViewInFabTooltip", "View the asset in Fab plugin"), FSlateIcon(SlateStyleSet->GetStyleSetName(), FabMenuIconName), FUIAction( FExecuteAction::CreateLambda( [FabListingId]() { FFabBrowser::OpenURL(GetUrl() / "listings" / FabListingId); } ) ) ); } ) )
246 Возвращает Extender
```

<a id="sym-404345"></a>

## FFabBrowser::OnExtendContentBrowserAssetSelectionMenu::__anon779c73ce0302

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 229 · function

```
FFabBrowser::OnExtendContentBrowserAssetSelectionMenu::__anon779c73ce0302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 229–243

```
228 Захват лямбды — [FabListingId]
230 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Fab.ViewInFab", "View in Fab"), LOCTEXT("Fab.ViewInFabTooltip", "View the asset in Fab plugin"), FSlateIcon(SlateStyleSet->GetStyleSetName(), FabMenuIconName), FUIAction( FExecuteAction::CreateLambda( [FabListingId]() { FFabBrowser::OpenURL(GetUrl() / "listings" / FabListingId); } ) ) )
```

<a id="sym-404346"></a>

## FFabBrowser::OnExtendContentBrowserAssetSelectionMenu::__anon779c73ce0302::__anon779c73ce0402

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 237 · function

```
FFabBrowser::OnExtendContentBrowserAssetSelectionMenu::__anon779c73ce0302::__anon779c73ce0402()
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [FabListingId]
238 Вызывает FFabBrowser::OpenURL(GetUrl() / "listings" / FabListingId)
```

<a id="sym-404347"></a>

## FFabBrowser::OnFabAssetIconGenerate

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 249 · function

```
TSharedRef<SWidget> FFabBrowser::OnFabAssetIconGenerate(const FAssetData & AssetData)
```

AST · строки 249–270

```
251 Объявляет — const FSlateBrush* FabImage = nullptr;
253 Объявляет — const FString ObjectPath = AssetData.GetObjectPathString();
254 Объявляет — FString FabListingId;
255 Вызывает UFabLocalAssets::GetListingID(ObjectPath, FabListingId)
257 Если (!FabListingId.IsEmpty())
259   Записывает в FabImage значение SlateStyleSet->GetBrush(FabAssetIconName)
262 Возвращает SNew(SBox) .Padding(4.0f, 4.0f, 0.0f, 0.0f) .IsEnabled(FabImage != nullptr) [ SNew(SImage) .Image(FabImage) .ToolTipText(LOCTEXT("Fab.ImportedFromFab", "Imported from FAB")) ]
```

<a id="sym-404348"></a>

## FFabBrowser::MakeNextFabTabId

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 274 · function

```
FName FFabBrowser::MakeNextFabTabId()
```

AST · строки 274–279

```
276 Операция — ++FabTabCounter
277 Объявляет — const FString TabName = FString::Printf(TEXT("Fab%d"), FabTabCounter);
278 Возвращает FName(*TabName)
```

<a id="sym-404349"></a>

## FFabBrowser::EnsureWebBrowserAvailable

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 281 · function

```
bool FFabBrowser::EnsureWebBrowserAvailable()
```

AST · строки 281–293

```
285 Объявляет — const IWebBrowserModule& WebBrowserModule = IWebBrowserModule::Get();
286 Если (!IWebBrowserModule::IsAvailable() || !WebBrowserModule.IsWebModuleAvailable())
288   Вызывает FAB_LOG_ERROR("WebBrowserModule isn't available! Can't display Fab tab contents.")
289   Возвращает false
292 Возвращает true
```

<a id="sym-404350"></a>

## MakeErrorContent

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 295 · function

```
TSharedRef<SWidget> MakeErrorContent()
```

AST · строки 295–314

```
297 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0, 32, 0, 0)) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Fab.BrowserError", "Unable to display the Fab Browser")) .Justification(ETextJustify::Center) ]
```

<a id="sym-404351"></a>

## SpawnErrorTab

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 316 · function

```
void SpawnErrorTab()
```

AST · строки 316–335

```
318 Объявляет — const FName ErrorTabId(TEXT("FabError"));
319 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ErrorTabId)
320 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( ErrorTabId, FOnSpawnTab::CreateLambda([](const FSpawnTabArgs&) { return SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ MakeErrorContent() ]; }) ) .SetDisplayName(LOCTEXT("Fab.Label", "Fab")) .SetMenuType(ETabSpawnerMenuType::Hidden)
334 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(ErrorTabId)
```

<a id="sym-404352"></a>

## SpawnErrorTab::__anon779c73ce0502

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 323 · function

```
SpawnErrorTab::__anon779c73ce0502(const FSpawnTabArgs&)
```

Лямбда AST · строки 323–329

```
322 Захват лямбды — []
324 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ MakeErrorContent() ]
```

<a id="sym-404353"></a>

## FFabBrowser::BuildIndexFileUrl

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 337 · function

```
FString FFabBrowser::BuildIndexFileUrl()
```

AST · строки 337–346

```
339 Объявляет — const FString PluginPath = IPluginManager::Get().FindPlugin(TEXT("Fab"))->GetBaseDir();
340 Объявляет — const FString IndexPath = FPaths::ConvertRelativePathToFull( FPaths::Combine(PluginPath, TEXT("ThirdParty"), TEXT("index.html")) );
345 Возвращает FPaths::Combine(TEXT("file:///"), IndexPath)
```

<a id="sym-404354"></a>

## FFabBrowser::CreateNewFabTab

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 350 · function

```
void FFabBrowser::CreateNewFabTab(const FString & Url)
```

AST · строки 350–397

```
352 Вызывает FabAuthentication::LoginUsingPersist()
354 Если (!FabPluginSettings)
356   Записывает в FabPluginSettings значение GetDefault<UFabSettings>()
359 Если (!EnsureWebBrowserAvailable())
361   Вызывает SpawnErrorTab()
362   Завершает вызов без значения
365 Ветка препроцессора — #if PLATFORM_MAC
368   Перебор — for (const auto& Pair : TabsById)
370     Если (!Pair.Value.bIsClosing)
372       Если (TSharedPtr<SDockTab> Tab = Pair.Value.DockTab.Pin())
374         Если (!Url.IsEmpty() && Pair.Value.WebBrowserWindow.IsValid())
376           Вызывает Pair.Value.WebBrowserWindow->LoadURL(Url)
378         Вызывает Tab->FlashTab()
379         Вызывает Tab->ActivateInParent(ETabActivationCause::SetDirectly)
380         Записывает в ActiveFabTabId значение Pair.Key
381         Завершает вызов без значения
385   Вызывает CreateOsrFabTab(Url)
386   Ветка препроцессора — #else
388     Если (FabPluginSettings->ExperienceMode == EFabExperienceMode::Performance)
390       Вызывает CreateNativeFabTab(Url)
392     Иначе
394       Вызывает CreateOsrFabTab(Url)
```

<a id="sym-404355"></a>

## FFabBrowser::CreateNativeFabTab

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 399 · function

```
void FFabBrowser::CreateNativeFabTab(const FString & Url)
```

AST · строки 399–470

```
402 Если (!TabManager.IsValid())
404   Объявляет — const TSharedRef<SDockTab> RootDockTab = SNew(SDockTab) .TabRole(MajorTab);
408   Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(RootDockTab)
410   Вызывает TabManager->InsertNewDocumentTab( HostTabId, FTabManager::ESearchPreference::PreferLiveTab, RootDockTab )
417 Объявляет — const FName TabId = MakeNextFabTabId();
420 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(DocumentTab) .Label(FabDefaultTabTitle) .OnTabClosed_Lambda([TabId](TSharedRef<SDockTab> Tab) { HandleTabClosed(Tab, TabId); });
428 Объявляет — FFabBrowserTabContext& PreContext = TabsById.FindOrAdd(TabId);
429 Записывает в PreContext.TabId значение TabId
430 Записывает в PreContext.DockTab значение DockTab
432 Вызывает TabManager->InsertNewDocumentTab( HostTabId, FTabManager::ESearchPreference::PreferLiveTab, DockTab )
444 Объявляет — TWeakPtr<SDockTab> WeakDockTab = DockTab;
445 Вызывает DockTab->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda( [WeakDockTab, TabId, Url](double /*InCurrentTime*/, float /*InDeltaTime*/) -> EActiveTimerReturnType { TSharedPtr<SDockTab> PinnedTab = WeakDockTab.Pin(); if (!PinnedTab.IsValid()) { return EActiveTimerReturnType::Stop; } // If the tab was already closed between insertion and this callback, bail out. if (FFabBrowserTabContext* PreRegistered = TabsById.Find(TabId)) { if (PreRegistered->bIsClosing) { return EActiveTimerReturnType::Stop; } } AttachBrowserToDockTab(PinnedTab.ToSharedRef(), /*bNative*/ true, TabId, Url); SetupTabWindowMoveListenerForNativeRendering(PinnedTab.ToSharedRef()); return EActiveTimerReturnType::Stop; } ) )
```

<a id="sym-404356"></a>

## FFabBrowser::CreateNativeFabTab::__anon779c73ce0602

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 424 · function

```
FFabBrowser::CreateNativeFabTab::__anon779c73ce0602(TSharedRef<SDockTab> Tab)
```

Лямбда AST · строки 424–424

```
424 Захват лямбды — [TabId]
424 Вызывает HandleTabClosed(Tab, TabId)
```

<a id="sym-404357"></a>

## FFabBrowser::CreateNativeFabTab::__anon779c73ce0702

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 448 · function

```
EActiveTimerReturnType FFabBrowser::CreateNativeFabTab::__anon779c73ce0702(double , float )
```

Лямбда AST · строки 448–467

```
447 Захват лямбды — [WeakDockTab, TabId, Url]
449 Объявляет — TSharedPtr<SDockTab> PinnedTab = WeakDockTab.Pin();
450 Если (!PinnedTab.IsValid())
452   Возвращает EActiveTimerReturnType::Stop
456 Если (FFabBrowserTabContext* PreRegistered = TabsById.Find(TabId))
458   Если (PreRegistered->bIsClosing)
460     Возвращает EActiveTimerReturnType::Stop
464 Вызывает AttachBrowserToDockTab(PinnedTab.ToSharedRef(), /*bNative*/ true, TabId, Url)
465 Вызывает SetupTabWindowMoveListenerForNativeRendering(PinnedTab.ToSharedRef())
466 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-404358"></a>

## FFabBrowser::CreateOsrFabTab

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 472 · function

```
void FFabBrowser::CreateOsrFabTab(const FString & Url)
```

AST · строки 472–516

```
474 Ветка препроцессора — #if (ENGINE_MAJOR_VERSION == 5 && ENGINE_MINOR_VERSION <= 6)
480   Объявляет — int32 Count = 0;
481   Перебор — for (const TPair<FName, FFabBrowserTabContext>& Tab : TabsById)
483     Если (!Tab.Value.bIsNativelyRendered)
485       Обновляет Count операцией += с 1
489   Если (Count > 3)
491     Вызывает CreateNativeFabTab(Url)
492     Завершает вызов без значения
496 Объявляет — const FName TabId = MakeNextFabTabId();
497 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( TabId, FOnSpawnTab::CreateLambda([TabId, Url](const FSpawnTabArgs&) { const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(FabDefaultTabTitle) .OnTabClosed_Lambda([TabId](TSharedRef<SDockTab> Tab) { HandleTabClosed(Tab, TabId); }) .OnTabActivated_Static(&FFabBrowser::HandleTabActivated, TabId); AttachBrowserToDockTab(DockTab, /*bNative*/ false, TabId, Url); return DockTab; }) ) .SetDisplayName(FabDefaultTabTitle) .SetMenuType(ETabSpawnerMenuType::Hidden)
515 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TabId)
```

<a id="sym-404359"></a>

## FFabBrowser::CreateOsrFabTab::__anon779c73ce0802

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 500 · function

```
FFabBrowser::CreateOsrFabTab::__anon779c73ce0802(const FSpawnTabArgs&)
```

Лямбда AST · строки 500–510

```
499 Захват лямбды — [TabId, Url]
501 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(FabDefaultTabTitle) .OnTabClosed_Lambda([TabId](TSharedRef<SDockTab> Tab) { HandleTabClosed(Tab, TabId); }) .OnTabActivated_Static(&FFabBrowser::HandleTabActivated, TabId);
508 Вызывает AttachBrowserToDockTab(DockTab, /*bNative*/ false, TabId, Url)
509 Возвращает DockTab
```

<a id="sym-404360"></a>

## FFabBrowser::CreateOsrFabTab::__anon779c73ce0802::__anon779c73ce0902

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 505 · function

```
FFabBrowser::CreateOsrFabTab::__anon779c73ce0802::__anon779c73ce0902(TSharedRef<SDockTab> Tab)
```

Лямбда AST · строки 505–505

```
505 Захват лямбды — [TabId]
505 Вызывает HandleTabClosed(Tab, TabId)
```

<a id="sym-404361"></a>

## FFabBrowser::PreventWebBrowserFreezeInOsrMode

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 518 · function

```
void FFabBrowser::PreventWebBrowserFreezeInOsrMode(const FName & TabId,const FFabBrowserTabContext & Context)
```

AST · строки 518–544

```
520 Если (!Context.bIsNativelyRendered)
522   Вызывает Context.WebBrowserInstance->SetOnMouseEnter(FNoReplyPointerEventHandler::CreateLambda([TabId](const FGeometry& Geometry, const FPointerEvent& PointerEvent) { // Disable all other web browser instances for (const TTuple<FName, FFabBrowserTabContext>& Element : TabsById) { // Don't disable the active tab if (ActiveFabTabId != Element.Key && !Element.Value.bIsNativelyRendered && Element.Value.WebBrowserWindow.IsValid()) { Element.Value.WebBrowserWindow->SetIsDisabled(true); } } // Enable the one in focus if (FFabBrowserTabContext* const& FabBrowserTabContext = TabsById.Find(TabId)) { if (FabBrowserTabContext->WebBrowserWindow.IsValid()) { FabBrowserTabContext->WebBrowserWindow->SetIsDisabled(false); } } }))
```

<a id="sym-404362"></a>

## FFabBrowser::PreventWebBrowserFreezeInOsrMode::__anon779c73ce0a02

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 523 · function

```
FFabBrowser::PreventWebBrowserFreezeInOsrMode::__anon779c73ce0a02(const FGeometry& Geometry, const FPointerEvent& PointerEvent)
```

Лямбда AST · строки 523–542

```
522 Захват лямбды — [TabId]
525 Перебор — for (const TTuple<FName, FFabBrowserTabContext>& Element : TabsById)
528   Если (ActiveFabTabId != Element.Key && !Element.Value.bIsNativelyRendered && Element.Value.WebBrowserWindow.IsValid())
530     Вызывает Element.Value.WebBrowserWindow->SetIsDisabled(true)
535 Если (FFabBrowserTabContext* const& FabBrowserTabContext = TabsById.Find(TabId))
537   Если (FabBrowserTabContext->WebBrowserWindow.IsValid())
539     Вызывает FabBrowserTabContext->WebBrowserWindow->SetIsDisabled(false)
```

<a id="sym-404363"></a>

## ReleaseJavascriptApi

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 548 · function

```
void ReleaseJavascriptApi(FFabBrowserTabContext & Context)
```

AST · строки 548–555

```
550 Если (UFabBrowserApi* Api = Context.JavascriptApi.Get())
552   Вызывает Api->RemoveFromRoot()
554 Вызывает Context.JavascriptApi.Reset()
```

<a id="sym-404364"></a>

## FFabBrowser::AttachBrowserToDockTab

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 557 · function

```
void FFabBrowser::AttachBrowserToDockTab(const TSharedRef<SDockTab> & DockTab,const bool bNativeRendering,const FName TabId,const FString & Url)
```

AST · строки 557–642

```
559 Объявляет — FFabBrowserTabContext& Context = TabsById.FindOrAdd(TabId);
560 Записывает в Context.TabId значение TabId
561 Записывает в Context.DockTab значение DockTab
564 Если (Context.JavascriptApi.IsValid())
566   Вызывает ensureMsgf(false, TEXT("AttachBrowserToDockTab called with an existing JavascriptApi on TabId %s; cleaning up."), *TabId.ToString())
567   Вызывает ReleaseJavascriptApi(Context)
569 Объявляет — UFabBrowserApi* NewApi = NewObject<UFabBrowserApi>();
570 Записывает в Context.JavascriptApi значение NewApi
571 Вызывает NewApi->AddToRoot()
574 Объявляет — FCreateBrowserWindowSettings Settings;
575 Записывает в Settings.InitialURL значение Url.IsEmpty() ? BuildIndexFileUrl() : Url
578 Записывает в Settings.UserAgentApplication значение IWebBrowserModule::MakeUserAgentApplication(TEXT("Fab"))
580 Ветка препроцессора — #if PLATFORM_MAC
581   Записывает в Settings.bMobileJSReturnInDict значение false
584 Записывает в Context.bIsNativelyRendered значение bNativeRendering
586 Если (bNativeRendering)
588   Если (DockTab->GetParentWindow().IsValid())
590     Записывает в Settings.OSWindowHandle значение DockTab->GetParentWindow()->GetNativeWindow()->GetOSWindowHandle()
593   Вызывает SetupDockTabListenersForNativeRendering(DockTab, TabId)
596 Объявляет — IWebBrowserSingleton* Singleton = IWebBrowserModule::Get().GetSingleton();
597 Вызывает Singleton->SetDevToolsShortcutEnabled(true)
598 Записывает в Context.WebBrowserWindow значение Singleton->CreateBrowserWindow(Settings)
600 Если (!Context.WebBrowserWindow.IsValid())
602   Вызывает FAB_LOG_ERROR("WebBrowserWindow is invalid! Can't display Fab tab contents.")
603   Вызывает ReleaseJavascriptApi(Context)
604   Вызывает DockTab->SetContent(MakeErrorContent())
605   Завершает вызов без значения
608 Вызывает PreventBrowserKeyConflictWithEditor(Context)
609 Вызывает InstallUrlRestrictions(Context)
610 Вызывает InstallDebugPopup(Context)
612 Объявляет — const bool bShowAddressBar = (FabPluginSettings->Environment == EFabEnvironment::Local);
613 Вызывает SAssignNew(Context.WebBrowserInstance, SWebBrowser, Context.WebBrowserWindow) .ShowAddressBar(bShowAddressBar) .ShowControls(bShowAddressBar) .OnTitleChanged_Lambda([TabId](const FText& Title) { if (FFabBrowserTabContext* const& FabBrowserTabContext = TabsById.Find(TabId)) { if (const TSharedPtr<SDockTab>& Tab = FabBrowserTabContext->DockTab.Pin()) { if (!Title.IsEmpty()) { Tab->SetLabel(Title); } } } })
630 Вызывает PreventWebBrowserFreezeInOsrMode(TabId, Context)
632 Вызывает DockTab->SetContent(Context.WebBrowserInstance.ToSharedRef())
634 Вызывает Context.WebBrowserInstance->BindUObject(TEXT("fab"), Cast<UObject>(Context.JavascriptApi.Get()), true)
635 Вызывает Context.WebBrowserWindow->Reload()
637 Записывает в ActiveFabTabId значение TabId
639 Ветка препроцессора — #if PLATFORM_MAC && !WITH_CEF3
640   Вызывает FSlateApplication::Get().ToggleDisableLastDragOnDragEnter(true)
```

<a id="sym-404365"></a>

## FFabBrowser::AttachBrowserToDockTab::__anon779c73ce0b02

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 617 · function

```
FFabBrowser::AttachBrowserToDockTab::__anon779c73ce0b02(const FText& Title)
```

Лямбда AST · строки 617–628

```
616 Захват лямбды — [TabId]
618 Если (FFabBrowserTabContext* const& FabBrowserTabContext = TabsById.Find(TabId))
620   Если (const TSharedPtr<SDockTab>& Tab = FabBrowserTabContext->DockTab.Pin())
622     Если (!Title.IsEmpty())
624       Вызывает Tab->SetLabel(Title)
```

<a id="sym-404366"></a>

## FFabBrowser::SetupDockTabListenersForNativeRendering

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 644 · function

```
void FFabBrowser::SetupDockTabListenersForNativeRendering(const TSharedRef<SDockTab> & DockTab,const FName TabId)
```

AST · строки 644–672

```
646 Вызывает DockTab->SetOnTabDraggedOverDockArea(FSimpleDelegate::CreateLambda([TabId] { // Disable the web browser that is being dragged if (FFabBrowserTabContext* const& TabContext = TabsById.Find(TabId)) { if (!TabContext->bIsClosing && TabContext->WebBrowserWindow.IsValid()) { TabContext->WebBrowserWindow->SetIsDisabled(true); } } }))
658 Объявляет — TWeakPtr<SDockTab> WeakRelocatedTab = DockTab;
659 Вызывает DockTab->SetOnTabRelocated(FSimpleDelegate::CreateLambda([WeakRelocatedTab] { if (WeakRelocatedTab.Pin().IsValid()) { RefreshNativeTabViewPort(); ReparentDockTabs(); } }))
668 Вызывает DockTab->SetOnTabActivated(SDockTab::FOnTabActivatedCallback::CreateLambda([](TSharedRef<SDockTab>, ETabActivationCause) { ReparentDockTabs(); }))
```

<a id="sym-404367"></a>

## FFabBrowser::SetupDockTabListenersForNativeRendering::__anon779c73ce0c02

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 647 · function

```
FFabBrowser::SetupDockTabListenersForNativeRendering::__anon779c73ce0c02
```

Лямбда AST · строки 647–656

```
646 Захват лямбды — [TabId]
649 Если (FFabBrowserTabContext* const& TabContext = TabsById.Find(TabId))
651   Если (!TabContext->bIsClosing && TabContext->WebBrowserWindow.IsValid())
653     Вызывает TabContext->WebBrowserWindow->SetIsDisabled(true)
```

<a id="sym-404368"></a>

## FFabBrowser::SetupDockTabListenersForNativeRendering::__anon779c73ce0d02

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 660 · function

```
FFabBrowser::SetupDockTabListenersForNativeRendering::__anon779c73ce0d02
```

Лямбда AST · строки 660–666

```
659 Захват лямбды — [WeakRelocatedTab]
661 Если (WeakRelocatedTab.Pin().IsValid())
663   Вызывает RefreshNativeTabViewPort()
664   Вызывает ReparentDockTabs()
```

<a id="sym-404369"></a>

## FFabBrowser::SetupDockTabListenersForNativeRendering::__anon779c73ce0e02

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 669 · function

```
FFabBrowser::SetupDockTabListenersForNativeRendering::__anon779c73ce0e02(TSharedRef<SDockTab>, ETabActivationCause)
```

Лямбда AST · строки 669–671

```
668 Захват лямбды — []
670 Вызывает ReparentDockTabs()
```

<a id="sym-404370"></a>

## FFabBrowser::SetupTabWindowMoveListenerForNativeRendering

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 674 · function

```
void FFabBrowser::SetupTabWindowMoveListenerForNativeRendering(const TSharedRef<SDockTab> & DockTab)
```

AST · строки 674–700

```
676 Объявляет — const TSharedPtr<SWindow> ParentWindow = DockTab->GetParentWindow();
677 Если (!ParentWindow.IsValid())
679   Завершает вызов без значения
682 Ветка препроцессора — #if PLATFORM_WINDOWS && (ENGINE_MAJOR_VERSION > 5 || (ENGINE_MAJOR_VERSION == 5 && ENGINE_MINOR_VERSION >= 7))
683   Объявляет — FWindowsApplication* WindowsApp = static_cast<FWindowsApplication*>(FSlateApplication::Get().GetPlatformApplication().Get());
684   Если (!WindowsApp)
686     Завершает вызов без значения
689   Если (!WindowMoveMessageHandler.IsValid())
691     Записывает в WindowMoveMessageHandler значение MakeShared<FFabWindowMoveMessageHandler>()
692     Записывает в WindowMoveMessageHandler->OnMoveEnded значение []() { RefreshNativeTabViewPort(); ReparentDockTabs(); }
697     Вызывает WindowsApp->AddMessageHandler(*WindowMoveMessageHandler)
```

<a id="sym-404371"></a>

## FFabBrowser::SetupTabWindowMoveListenerForNativeRendering::__anon779c73ce0f02

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 693 · function

```
FFabBrowser::SetupTabWindowMoveListenerForNativeRendering::__anon779c73ce0f02()
```

Лямбда AST · строки 693–696

```
692 Захват лямбды — []
694 Вызывает RefreshNativeTabViewPort()
695 Вызывает ReparentDockTabs()
```

<a id="sym-404372"></a>

## FFabBrowser::ReparentDockTabs

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 702 · function

```
void FFabBrowser::ReparentDockTabs()
```

AST · строки 702–720

```
704 Перебор — for (const TTuple<FName, FFabBrowserTabContext>& Pair : TabsById)
706   Объявляет — const FFabBrowserTabContext& TabContext = Pair.Value;
707   Если (!TabContext.bIsNativelyRendered || !TabContext.WebBrowserInstance.IsValid() || !TabContext.WebBrowserWindow.IsValid())
709     Переходит к следующей итерации — continue;
712   Вызывает TabContext.WebBrowserWindow->SetIsDisabled(false)
714   Объявляет — const TSharedPtr<SDockTab>& Tab = TabContext.DockTab.Pin();
715   Если (Tab.IsValid() && Tab->GetParentWindow().IsValid())
717     Вызывает TabContext.WebBrowserWindow->SetParentWindow(Tab->GetParentWindow())
```

<a id="sym-404373"></a>

## FFabBrowser::RefreshNativeTabViewPort

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 722 · function

```
void FFabBrowser::RefreshNativeTabViewPort()
```

AST · строки 722–752

```
724 Перебор — for (const TTuple<FName, FFabBrowserTabContext>& Pair : TabsById)
726   Объявляет — const FFabBrowserTabContext& TabContext = Pair.Value;
727   Если (!TabContext.bIsNativelyRendered || !TabContext.WebBrowserInstance.IsValid() || !TabContext.WebBrowserWindow.IsValid())
729     Переходит к следующей итерации — continue;
732   Вызывает TabContext.WebBrowserWindow->SetIsDisabled(false)
734   Объявляет — const TSharedPtr<SDockTab>& DockTab = TabContext.DockTab.Pin();
735   Если (!DockTab.IsValid())
737     Переходит к следующей итерации — continue;
740   Если (const TSharedPtr<SWindow>& ParentWindow = DockTab->GetParentWindow(); ParentWindow.IsValid())
742     Объявляет — const FVector2D WindowSize = ParentWindow->GetViewportSize();
743     Объявляет — const FGeometry& CachedGeometry = TabContext.WebBrowserInstance->GetCachedGeometry();
744     Объявляет — const UE::Math::TVector2<double>& BrowserPosition = CachedGeometry.GetAbsolutePosition();
746     Вызывает TabContext.WebBrowserWindow->SetViewportSize( FIntPoint(FMath::RoundToInt(WindowSize.X), FMath::RoundToInt(WindowSize.Y)), FIntPoint(FMath::RoundToInt(BrowserPosition.X), FMath::RoundToInt(BrowserPosition.Y)) )
```

<a id="sym-404374"></a>

## FFabBrowser::PreventBrowserKeyConflictWithEditor

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 754 · function

```
void FFabBrowser::PreventBrowserKeyConflictWithEditor(const FFabBrowserTabContext & Context)
```

AST · строки 754–758

```
756 Вызывает Context.WebBrowserWindow->OnUnhandledKeyUp().BindLambda([](const FKeyEvent&) { return true; })
757 Вызывает Context.WebBrowserWindow->OnUnhandledKeyDown().BindLambda([](const FKeyEvent&) { return true; })
```

<a id="sym-404375"></a>

## FFabBrowser::PreventBrowserKeyConflictWithEditor::__anon779c73ce1002

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 756 · function

```
FFabBrowser::PreventBrowserKeyConflictWithEditor::__anon779c73ce1002(const FKeyEvent&)
```

Лямбда AST · строки 756–756

```
756 Захват лямбды — []
756 Возвращает true
```

<a id="sym-404376"></a>

## FFabBrowser::PreventBrowserKeyConflictWithEditor::__anon779c73ce1102

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 757 · function

```
FFabBrowser::PreventBrowserKeyConflictWithEditor::__anon779c73ce1102(const FKeyEvent&)
```

Лямбда AST · строки 757–757

```
757 Захват лямбды — []
757 Возвращает true
```

<a id="sym-404377"></a>

## FFabBrowser::InstallUrlRestrictions

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 760 · function

```
void FFabBrowser::InstallUrlRestrictions(const FFabBrowserTabContext & Context)
```

AST · строки 760–800

```
762 Если (!FabPluginSettings)
764   Завершает вызов без значения
767 Объявляет — TWeakPtr<IWebBrowserWindow> WeakBrowserWindow = Context.WebBrowserWindow;
769 Вызывает Context.WebBrowserWindow->OnUrlChanged().AddLambda([WeakBrowserWindow](const FString& Url) { TSharedPtr<IWebBrowserWindow> BrowserWindow = WeakBrowserWindow.Pin(); if (!BrowserWindow.IsValid()) { return; } if (!FabPluginSettings) { return; } InterceptNavigation(BrowserWindow, Url, FabPluginSettings->GetUrlFromEnvironment()); })
785 Вызывает Context.WebBrowserWindow->OnBeforeBrowse().BindLambda([WeakBrowserWindow](const FString& Url, const FWebNavigationRequest& Request) -> bool { TSharedPtr<IWebBrowserWindow> BrowserWindow = WeakBrowserWindow.Pin(); if (!BrowserWindow.IsValid()) { return false; } if (!FabPluginSettings) { return false; } return InterceptNavigation(BrowserWindow, Url, FabPluginSettings->GetUrlFromEnvironment()); })
```

<a id="sym-404378"></a>

## FFabBrowser::InstallUrlRestrictions::__anon779c73ce1202

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 770 · function

```
FFabBrowser::InstallUrlRestrictions::__anon779c73ce1202(const FString& Url)
```

Лямбда AST · строки 770–783

```
769 Захват лямбды — [WeakBrowserWindow]
771 Объявляет — TSharedPtr<IWebBrowserWindow> BrowserWindow = WeakBrowserWindow.Pin();
772 Если (!BrowserWindow.IsValid())
774   Завершает вызов без значения
777 Если (!FabPluginSettings)
779   Завершает вызов без значения
782 Вызывает InterceptNavigation(BrowserWindow, Url, FabPluginSettings->GetUrlFromEnvironment())
```

<a id="sym-404379"></a>

## FFabBrowser::InstallUrlRestrictions::__anon779c73ce1302

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 786 · function

```
bool FFabBrowser::InstallUrlRestrictions::__anon779c73ce1302(const FString& Url, const FWebNavigationRequest& Request)
```

Лямбда AST · строки 786–799

```
785 Захват лямбды — [WeakBrowserWindow]
787 Объявляет — TSharedPtr<IWebBrowserWindow> BrowserWindow = WeakBrowserWindow.Pin();
788 Если (!BrowserWindow.IsValid())
790   Возвращает false
793 Если (!FabPluginSettings)
795   Возвращает false
798 Возвращает InterceptNavigation(BrowserWindow, Url, FabPluginSettings->GetUrlFromEnvironment())
```

<a id="sym-404380"></a>

## FFabBrowser::InstallDebugPopup

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 802 · function

```
void FFabBrowser::InstallDebugPopup(const FFabBrowserTabContext & Context)
```

AST · строки 802–829

```
804 Если (!FabPluginSettings || !FabPluginSettings->bEnableDebugOptions)
806   Завершает вызов без значения
809 Вызывает Context.WebBrowserWindow->OnCreateWindow().BindLambda( [](const TWeakPtr<IWebBrowserWindow>& NewBrowserWindow, const TWeakPtr<IWebBrowserPopupFeatures>& /*PopupFeatures*/) { const TSharedRef<SWindow> Dialog = SNew(SWindow) .ClientSize(FVector2D(700, 700)) .SupportsMaximize(true) .SupportsMinimize(true) [ SNew(SVerticalBox) + SVerticalBox::Slot().HAlign(HAlign_Fill).VAlign(VAlign_Fill) [ SNew(SWebBrowser, NewBrowserWindow.Pin()) ] ]; FSlateApplication::Get().AddWindow(Dialog); return true; } )
```

<a id="sym-404381"></a>

## FFabBrowser::InstallDebugPopup::__anon779c73ce1402

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 812 · function

```
FFabBrowser::InstallDebugPopup::__anon779c73ce1402(const TWeakPtr<IWebBrowserWindow>& NewBrowserWindow, const TWeakPtr<IWebBrowserPopupFeatures>& )
```

Лямбда AST · строки 812–827

```
810 Захват лямбды — []
813 Объявляет — const TSharedRef<SWindow> Dialog = SNew(SWindow) .ClientSize(FVector2D(700, 700)) .SupportsMaximize(true) .SupportsMinimize(true) [ SNew(SVerticalBox) + SVerticalBox::Slot().HAlign(HAlign_Fill).VAlign(VAlign_Fill) [ SNew(SWebBrowser, NewBrowserWindow.Pin()) ] ];
825 Вызывает FSlateApplication::Get().AddWindow(Dialog)
826 Возвращает true
```

<a id="sym-404382"></a>

## FFabBrowser::HandleTabActivated

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 831 · function

```
void FFabBrowser::HandleTabActivated(TSharedRef<SDockTab> ActivatedTab,ETabActivationCause Cause,FName TabId)
```

AST · строки 831–852

```
833 Если (ActiveFabTabId == TabId)
835   Завершает вызов без значения
838 Если (FFabBrowserTabContext* const& FabBrowserTabContext = TabsById.Find(TabId))
840   Если (FabBrowserTabContext->bIsClosing)
842     Завершает вызов без значения
845   Если (FabBrowserTabContext->WebBrowserWindow.IsValid())
847     Вызывает FabBrowserTabContext->WebBrowserWindow->SetIsDisabled(false)
851 Записывает в ActiveFabTabId значение TabId
```

<a id="sym-404383"></a>

## FFabBrowser::HandleTabClosed

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 854 · function

```
void FFabBrowser::HandleTabClosed(TSharedRef<SDockTab> ClosedTab,FName TabId)
```

AST · строки 854–953

```
856 Вызывает LogEvent( { "click", "button", "terminatePlugin", "closeFabPlugin", "interaction", { "Fab_UE5_Plugin", UFabBrowserApi::GetApiVersion() } } )
870 Объявляет — FFabBrowserTabContext* Context = TabsById.Find(TabId);
871 Если (!Context)
873   Завершает вызов без значения
877 Записывает в Context->bIsClosing значение true
881 Если (Context->WebBrowserInstance.IsValid())
883   Если (UFabBrowserApi* Api = Context->JavascriptApi.Get())
885     Вызывает Context->WebBrowserInstance->UnbindUObject(TEXT("fab"), Cast<UObject>(Api), true)
889 Если (Context->WebBrowserWindow.IsValid())
891   Вызывает Context->WebBrowserWindow->OnUrlChanged().Clear()
892   Вызывает Context->WebBrowserWindow->OnBeforeBrowse().Unbind()
893   Вызывает Context->WebBrowserWindow->OnUnhandledKeyUp().Unbind()
894   Вызывает Context->WebBrowserWindow->OnUnhandledKeyDown().Unbind()
895   Вызывает Context->WebBrowserWindow->OnCreateWindow().Unbind()
898 Вызывает Context->DockTab.Reset()
901 Если (ActiveFabTabId == TabId)
903   Записывает в ActiveFabTabId значение NAME_None
906 Ветка препроцессора — #if PLATFORM_MAC && !WITH_CEF3
907   Вызывает FSlateApplication::Get().ToggleDisableLastDragOnDragEnter(false)
913 Если (bIsShuttingDown)
915   Вызывает ReleaseJavascriptApi(*Context)
917   Вызывает Context->WebBrowserInstance.Reset()
918   Вызывает Context->WebBrowserWindow.Reset()
920   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TabId)
921   Вызывает TabsById.Remove(TabId)
922   Завершает вызов без значения
926 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [TabId]() { FPlatformProcess::Sleep(1.5f); AsyncTask(ENamedThreads::GameThread, [TabId]() { // Guard against Shutdown() having run while we were sleeping if (bIsShuttingDown) { return; } FFabBrowserTabContext* DeferredContext = TabsById.Find(TabId); if (!DeferredContext) { return; } ReleaseJavascriptApi(*DeferredContext); DeferredContext->WebBrowserInstance.Reset(); DeferredContext->WebBrowserWindow.Reset(); FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TabId); TabsById.Remove(TabId); }); })
```

<a id="sym-404384"></a>

## FFabBrowser::HandleTabClosed::__anon779c73ce1502

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 927 · function

```
FFabBrowser::HandleTabClosed::__anon779c73ce1502()
```

Лямбда AST · строки 927–952

```
926 Захват лямбды — [TabId]
928 Вызывает FPlatformProcess::Sleep(1.5f)
930 Вызывает AsyncTask(ENamedThreads::GameThread, [TabId]() { // Guard against Shutdown() having run while we were sleeping if (bIsShuttingDown) { return; } FFabBrowserTabContext* DeferredContext = TabsById.Find(TabId); if (!DeferredContext) { return; } ReleaseJavascriptApi(*DeferredContext); DeferredContext->WebBrowserInstance.Reset(); DeferredContext->WebBrowserWindow.Reset(); FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TabId); TabsById.Remove(TabId); })
```

<a id="sym-404385"></a>

## FFabBrowser::HandleTabClosed::__anon779c73ce1502::__anon779c73ce1602

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 931 · function

```
FFabBrowser::HandleTabClosed::__anon779c73ce1502::__anon779c73ce1602()
```

Лямбда AST · строки 931–951

```
930 Захват лямбды — [TabId]
933 Если (bIsShuttingDown)
935   Завершает вызов без значения
938 Объявляет — FFabBrowserTabContext* DeferredContext = TabsById.Find(TabId);
939 Если (!DeferredContext)
941   Завершает вызов без значения
944 Вызывает ReleaseJavascriptApi(*DeferredContext)
946 Вызывает DeferredContext->WebBrowserInstance.Reset()
947 Вызывает DeferredContext->WebBrowserWindow.Reset()
949 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TabId)
950 Вызывает TabsById.Remove(TabId)
```

<a id="sym-404386"></a>

## FFabBrowser::GetActiveDockTabContext

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 955 · function

```
FFabBrowserTabContext * FFabBrowser::GetActiveDockTabContext()
```

Возвращает результат TabsById.Find с аргументами ActiveFabTabId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–958

```
957 Возвращает TabsById.Find(ActiveFabTabId)
```

<a id="sym-404387"></a>

## FFabBrowser::GetBrowserApi

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 960 · function

```
TWeakObjectPtr<UFabBrowserApi> FFabBrowser::GetBrowserApi()
```

AST · строки 960–969

```
962 Объявляет — FFabBrowserTabContext* FabBrowserTabContext = TabsById.Find(ActiveFabTabId);
963 Если (!FabBrowserTabContext)
965   Возвращает TWeakObjectPtr<UFabBrowserApi>()
968 Возвращает FabBrowserTabContext->JavascriptApi
```

<a id="sym-404388"></a>

## FFabBrowser::GetUrl

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 971 · function

```
FString FFabBrowser::GetUrl()
```

AST · строки 971–990

```
973 Если (FabPluginSettings == nullptr)
975   Возвращает TEXT("https://www.fab.com/plugins/ue5")
978 Выбор ветви — switch (FabPluginSettings->Environment)
980   Ветка default
981   Ветка EFabEnvironment::Prod
982   Ветка EFabEnvironment::Gamedev
983   Ветка EFabEnvironment::Local
985     Объявляет — FString Url = FabPluginSettings->GetUrlFromEnvironment();
986     Обновляет Url операцией += с TEXT("/plugins/ue5")
987     Возвращает Url
```

<a id="sym-404389"></a>

## FFabBrowser::GetStyleSet

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 992 · function

```
const ISlateStyle & FFabBrowser::GetStyleSet()
```

Границы Ctags · строки 992–995

```
994 Возвращает *(SlateStyleSet.Get())
```

<a id="sym-404390"></a>

## FFabBrowser::Shutdown

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 997 · function

```
void FFabBrowser::Shutdown()
```

AST · строки 997–1068

```
999 Записывает в bIsShuttingDown значение true
1001 Если (FInternationalization::IsAvailable())
1003   Вызывает FInternationalization::Get().OnCultureChanged().Remove(CultureChangedHandle)
1005 Вызывает CultureChangedHandle.Reset()
1007 Ветка препроцессора — #if PLATFORM_WINDOWS && (ENGINE_MAJOR_VERSION > 5 || (ENGINE_MAJOR_VERSION == 5 && ENGINE_MINOR_VERSION >= 7))
1008   Если (WindowMoveMessageHandler.IsValid())
1010     Если (FSlateApplication::IsInitialized())
1012       Если (FWindowsApplication* WindowsApp = static_cast<FWindowsApplication*>(FSlateApplication::Get().GetPlatformApplication().Get()))
1014         Вызывает WindowsApp->RemoveMessageHandler(*WindowMoveMessageHandler)
1017     Вызывает WindowMoveMessageHandler.Reset()
1021 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*SlateStyleSet)
1025 Объявляет — TArray<FName> TabIds;
1026 Вызывает TabsById.GetKeys(TabIds)
1028 Перебор — for (const FName& TabId : TabIds)
1031   Если (FFabBrowserTabContext* Context = TabsById.Find(TabId))
1033     Если (TSharedPtr<SDockTab> Tab = Context->DockTab.Pin())
1036       Вызывает Tab->RequestCloseTab()
1038     Иначе
1041       Вызывает ReleaseJavascriptApi(*Context)
1042       Вызывает Context->WebBrowserInstance.Reset()
1043       Вызывает Context->WebBrowserWindow.Reset()
1048   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TabId)
1052 Перебор — for (auto& Pair : TabsById)
1054   Объявляет — FFabBrowserTabContext& Context = Pair.Value;
1056   Вызывает ReleaseJavascriptApi(Context)
1058   Вызывает Context.WebBrowserInstance.Reset()
1059   Вызывает Context.WebBrowserWindow.Reset()
1060   Вызывает Context.DockTab.Reset()
1064 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(FName(TEXT("FabError")))
1066 Вызывает TabsById.Empty()
1067 Записывает в ActiveFabTabId значение NAME_None
```

<a id="sym-404391"></a>

## FFabBrowser::NotifyAllTabsLogout

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1070 · function

```
void FFabBrowser::NotifyAllTabsLogout()
```

AST · строки 1070–1079

```
1072 Перебор — for (const TPair<FName, FFabBrowserTabContext>& Pair : TabsById)
1074   Если (UFabBrowserApi* Api = Pair.Value.JavascriptApi.Get())
1076     Вызывает Api->ExecuteOnLogoutCallback()
```

<a id="sym-404392"></a>

## FFabBrowser::NotifyAllTabsLogin

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1081 · function

```
void FFabBrowser::NotifyAllTabsLogin(const FString & AccessToken)
```

AST · строки 1081–1090

```
1083 Перебор — for (const TPair<FName, FFabBrowserTabContext>& Pair : TabsById)
1085   Если (UFabBrowserApi* Api = Pair.Value.JavascriptApi.Get())
1087     Вызывает Api->ExecuteOnLoginCallback(AccessToken)
```

<a id="sym-404393"></a>

## FFabBrowser::NotifyAllTabsLocaleChanged

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1092 · function

```
void FFabBrowser::NotifyAllTabsLocaleChanged()
```

AST · строки 1092–1102

```
1094 Перебор — for (const TPair<FName, FFabBrowserTabContext>& Pair : TabsById)
1096   Объявляет — const FFabBrowserTabContext& Context = Pair.Value;
1097   Если (!Context.bIsClosing && Context.WebBrowserWindow.IsValid())
1099     Вызывает Context.WebBrowserWindow->Reload()
```

<a id="sym-404394"></a>

## FFabBrowser::LoggedIn

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1104 · function

```
void FFabBrowser::LoggedIn(const FString & InAccessToken)
```

Передаёт управление NotifyAllTabsLogin с аргументами InAccessToken. Сам вызов записан как отдельная инструкция.

AST · строки 1104–1107

```
1106 Вызывает NotifyAllTabsLogin(InAccessToken)
```

<a id="sym-404395"></a>

## FFabBrowser::LogEvent

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1109 · function

```
void FFabBrowser::LogEvent(const FFabAnalyticsPayload & Payload)
```

AST · строки 1109–1124

```
1111 Объявляет — FString JSONPayload;
1112 Вызывает FJsonObjectConverter::UStructToJsonObjectString(Payload, JSONPayload, 0, 0, 0, nullptr, false)
1114 Объявляет — const FFabBrowserTabContext* FabBrowserTabContext = TabsById.Find(ActiveFabTabId);
1115 Если (!FabBrowserTabContext)
1117   Завершает вызов без значения
1120 Если (UFabBrowserApi* Api = FabBrowserTabContext->JavascriptApi.Get())
1122   Вызывает Api->ExecuteOnLogEventCallback(JSONPayload)
```

<a id="sym-404396"></a>

## FFabBrowser::ShowSettings

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1126 · function

```
void FFabBrowser::ShowSettings()
```

AST · строки 1126–1146

```
1128 Вызывает AsyncTask(ENamedThreads::Type::GameThread, []() { const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("FabSettingsLabel", "Fab Settings")) .ClientSize(FVector2D(600.f, 300.f)) .SizingRule(ESizingRule::UserSized); TSharedPtr<SFabSettingsWindow> SettingsWindow; Window->SetContent(SAssignNew(SettingsWindow, SFabSettingsWindow).WidgetWindow(Window)); TSharedPtr<SWindow> ParentWindow; if (FModuleManager::Get().IsModuleLoaded("MainFrame")) { const IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame"); ParentWindow = MainFrame.GetParentWindow(); } FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false); })
```

<a id="sym-404397"></a>

## FFabBrowser::ShowSettings::__anon779c73ce1702

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1129 · function

```
FFabBrowser::ShowSettings::__anon779c73ce1702()
```

Лямбда AST · строки 1129–1145

```
1128 Захват лямбды — []
1130 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("FabSettingsLabel", "Fab Settings")) .ClientSize(FVector2D(600.f, 300.f)) .SizingRule(ESizingRule::UserSized);
1135 Объявляет — TSharedPtr<SFabSettingsWindow> SettingsWindow;
1136 Вызывает Window->SetContent(SAssignNew(SettingsWindow, SFabSettingsWindow).WidgetWindow(Window))
1137 Объявляет — TSharedPtr<SWindow> ParentWindow;
1138 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
1140   Объявляет — const IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
1141   Записывает в ParentWindow значение MainFrame.GetParentWindow()
1144 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
```

<a id="sym-404398"></a>

## FFabBrowser::OpenURL

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1148 · function

```
void FFabBrowser::OpenURL(const FString & InURL)
```

AST · строки 1148–1166

```
1150 Если (ActiveFabTabId != NAME_None)
1152   Если (FFabBrowserTabContext* const& FabBrowserTabContext = TabsById.Find(ActiveFabTabId))
1154     Если (!FabBrowserTabContext->WebBrowserWindow.IsValid())
1156       Вызывает FAB_LOG_WARNING("OpenURL: Active tab '%s' has no valid WebBrowserWindow (browser may still be attaching). URL not loaded: %s", *ActiveFabTabId.ToString(), *InURL)
1157       Завершает вызов без значения
1159     Вызывает FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor").GetLevelEditorTabManager()->TryInvokeTab(FabBrowserTabContext->TabId)
1160     Если (FabBrowserTabContext->WebBrowserWindow->GetUrl() != InURL)
1162       Вызывает FabBrowserTabContext->WebBrowserWindow->LoadURL(InURL)
```

<a id="sym-404399"></a>

## FFabBrowser::OpenInNewTab

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1168 · function

```
void FFabBrowser::OpenInNewTab(const FString & Url)
```

Передаёт управление CreateNewFabTab с аргументами Url. Сам вызов записан как отдельная инструкция.

AST · строки 1168–1171

```
1170 Вызывает CreateNewFabTab(Url)
```

<a id="sym-404400"></a>

## IsHttpOrHttpsUrl

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1173 · function

```
bool IsHttpOrHttpsUrl(const FString & Url)
```

AST · строки 1173–1177

```
1175 Возвращает Url.StartsWith(TEXT("http://"), ESearchCase::IgnoreCase) || Url.StartsWith(TEXT("https://"), ESearchCase::IgnoreCase)
```

<a id="sym-404401"></a>

## GetMatchingFabBaseUrl

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1180 · function

```
FString GetMatchingFabBaseUrl(const FString & CurrentUrl,const FString & FabBaseUrlNoWww)
```

AST · строки 1180–1195

```
1182 Объявляет — FString BaseUrl = FabBaseUrlNoWww;
1183 Вызывает BaseUrl.RemoveFromEnd(TEXT("/"))
1185 Если (CurrentUrl.StartsWith(TEXT("https://www."), ESearchCase::IgnoreCase))
1187   Возвращает BaseUrl.Replace(TEXT("https://"), TEXT("https://www."), ESearchCase::IgnoreCase)
1189 Если (CurrentUrl.StartsWith(TEXT("http://www."), ESearchCase::IgnoreCase))
1191   Возвращает BaseUrl.Replace(TEXT("http://"), TEXT("http://www."), ESearchCase::IgnoreCase)
1194 Возвращает BaseUrl
```

<a id="sym-404402"></a>

## BuildFabPluginUrl

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1198 · function

```
FString BuildFabPluginUrl(const FString & CurrentUrl,const FString & MatchedBaseUrl)
```

AST · строки 1198–1211

```
1200 Объявляет — FString Remainder = CurrentUrl.RightChop(MatchedBaseUrl.Len());
1201 Если (Remainder.IsEmpty())
1203   Записывает в Remainder значение TEXT("/")
1205 Иначе
1205   Если (!Remainder.StartsWith(TEXT("/")))
1207     Записывает в Remainder значение TEXT("/") + Remainder
1210 Возвращает MatchedBaseUrl + TEXT("/plugins/ue5") + Remainder
```

<a id="sym-404403"></a>

## FFabBrowser::InterceptNavigation

Plugins/Fab/Source/Fab/Private/FabBrowser.cpp, строка 1213 · function

```
bool FFabBrowser::InterceptNavigation(const TSharedPtr<IWebBrowserWindow> & BrowserWindow,const FString & CurrentUrl,const FString & FabBaseUrl)
```

AST · строки 1213–1262

```
1215 Если (!BrowserWindow.IsValid())
1217   Возвращает false
1220 Если (!IsHttpOrHttpsUrl(CurrentUrl))
1222   Возвращает false
1225 Объявляет — const FString BaseUrl = GetMatchingFabBaseUrl(CurrentUrl, FabBaseUrl);
1226 Объявляет — const bool bIsFabUrl = CurrentUrl.StartsWith(BaseUrl, ESearchCase::IgnoreCase);
1229 Если (!bIsFabUrl)
1231   Возвращает false
1235 Если (CurrentUrl.Contains(TEXT("/plugins/ue5"), ESearchCase::IgnoreCase))
1237   Возвращает false
1241 Если (CurrentUrl.Contains(TEXT("/dope/"), ESearchCase::IgnoreCase))
1243   Возвращает false
1247 Если (CurrentUrl.Contains(TEXT("/payment/"), ESearchCase::IgnoreCase))
1249   Возвращает false
1253 Объявляет — const FString Remapped = BuildFabPluginUrl(CurrentUrl, BaseUrl);
1254 Если (!Remapped.Equals(CurrentUrl, ESearchCase::CaseSensitive))
1256   Вызывает FAB_LOG("Loading remapped URL [%s]", *Remapped)
1257   Вызывает BrowserWindow->LoadURL(Remapped)
1258   Возвращает true
1261 Возвращает false
```

<a id="sym-404404"></a>

## FFabBrowser::RegisterSlateStyle

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 95 · prototype

```
void FFabBrowser::RegisterSlateStyle()
```

[Разбор связанной реализации](symbols-0405.md#sym-404341)

<a id="sym-404405"></a>

## FFabBrowser::ExtendContextMenuInContentBrowser

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 96 · prototype

```
void FFabBrowser::ExtendContextMenuInContentBrowser()
```

[Разбор связанной реализации](symbols-0405.md#sym-404340)

<a id="sym-404406"></a>

## FFabBrowser::SetupEntryPoints

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 97 · prototype

```
void FFabBrowser::SetupEntryPoints()
```

[Разбор связанной реализации](symbols-0405.md#sym-404342)

<a id="sym-404407"></a>

## FFabBrowser::MakeNextFabTabId

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 100 · prototype

```
FName FFabBrowser::MakeNextFabTabId()
```

[Разбор связанной реализации](symbols-0405.md#sym-404348)

Комментарий исходника

```
Helpers
```

<a id="sym-404408"></a>

## FFabBrowser::EnsureWebBrowserAvailable

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 101 · prototype

```
bool FFabBrowser::EnsureWebBrowserAvailable()
```

[Разбор связанной реализации](symbols-0405.md#sym-404349)

<a id="sym-404409"></a>

## FFabBrowser::BuildIndexFileUrl

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 102 · prototype

```
FString FFabBrowser::BuildIndexFileUrl()
```

[Разбор связанной реализации](symbols-0405.md#sym-404353)

<a id="sym-404410"></a>

## FFabBrowser::PreventBrowserKeyConflictWithEditor

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 103 · prototype

```
void FFabBrowser::PreventBrowserKeyConflictWithEditor(const FFabBrowserTabContext & Context)
```

[Разбор связанной реализации](symbols-0405.md#sym-404374)

<a id="sym-404411"></a>

## FFabBrowser::InstallUrlRestrictions

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 104 · prototype

```
void FFabBrowser::InstallUrlRestrictions(const FFabBrowserTabContext & Context)
```

[Разбор связанной реализации](symbols-0405.md#sym-404377)

<a id="sym-404412"></a>

## FFabBrowser::InstallDebugPopup

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 105 · prototype

```
void FFabBrowser::InstallDebugPopup(const FFabBrowserTabContext & Context)
```

[Разбор связанной реализации](symbols-0405.md#sym-404380)

<a id="sym-404413"></a>

## FFabBrowser::InterceptNavigation

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 106 · prototype

```
bool FFabBrowser::InterceptNavigation(const TSharedPtr<IWebBrowserWindow> & BrowserWindow,const FString & CurrentUrl,const FString & FabBaseUrl)
```

[Разбор связанной реализации](symbols-0405.md#sym-404403)

<a id="sym-404414"></a>

## FFabBrowser::SetupDockTabListenersForNativeRendering

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 107 · prototype

```
void FFabBrowser::SetupDockTabListenersForNativeRendering(const TSharedRef<SDockTab> & DockTab,const FName TabId)
```

[Разбор связанной реализации](symbols-0405.md#sym-404366)

<a id="sym-404415"></a>

## FFabBrowser::SetupTabWindowMoveListenerForNativeRendering

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 108 · prototype

```
void FFabBrowser::SetupTabWindowMoveListenerForNativeRendering(const TSharedRef<SDockTab> & DockTab)
```

[Разбор связанной реализации](symbols-0405.md#sym-404370)

<a id="sym-404416"></a>

## FFabBrowser::ReparentDockTabs

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 109 · prototype

```
void FFabBrowser::ReparentDockTabs()
```

[Разбор связанной реализации](symbols-0405.md#sym-404372)

<a id="sym-404417"></a>

## FFabBrowser::RefreshNativeTabViewPort

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 110 · prototype

```
void FFabBrowser::RefreshNativeTabViewPort()
```

[Разбор связанной реализации](symbols-0405.md#sym-404373)

<a id="sym-404418"></a>

## FFabBrowser::CreateNewFabTab

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 113 · prototype

```
void FFabBrowser::CreateNewFabTab(const FString & Url=TEXT (""))
```

[Разбор связанной реализации](symbols-0405.md#sym-404354)

Комментарий исходника

```
Tab Creation
```

<a id="sym-404419"></a>

## FFabBrowser::CreateOsrFabTab

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 114 · prototype

```
void FFabBrowser::CreateOsrFabTab(const FString & Url)
```

[Разбор связанной реализации](symbols-0405.md#sym-404358)

<a id="sym-404420"></a>

## FFabBrowser::PreventWebBrowserFreezeInOsrMode

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 115 · prototype

```
void FFabBrowser::PreventWebBrowserFreezeInOsrMode(const FName & TabId,const FFabBrowserTabContext & Context)
```

[Разбор связанной реализации](symbols-0405.md#sym-404361)

<a id="sym-404421"></a>

## FFabBrowser::CreateNativeFabTab

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 116 · prototype

```
void FFabBrowser::CreateNativeFabTab(const FString & Url)
```

[Разбор связанной реализации](symbols-0405.md#sym-404355)

<a id="sym-404422"></a>

## FFabBrowser::AttachBrowserToDockTab

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 117 · prototype

```
void FFabBrowser::AttachBrowserToDockTab(const TSharedRef<SDockTab> & DockTab,const bool bNativeRendering,const FName TabId,const FString & Url)
```

[Разбор связанной реализации](symbols-0405.md#sym-404364)

<a id="sym-404423"></a>

## FFabBrowser::HandleTabClosed

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 118 · prototype

```
void FFabBrowser::HandleTabClosed(TSharedRef<SDockTab> ClosedTab,FName TabId)
```

[Разбор связанной реализации](symbols-0405.md#sym-404383)

<a id="sym-404424"></a>

## FFabBrowser::HandleTabActivated

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 119 · prototype

```
void FFabBrowser::HandleTabActivated(TSharedRef<SDockTab> ActivatedTab,ETabActivationCause Cause,FName TabId)
```

[Разбор связанной реализации](symbols-0405.md#sym-404382)

<a id="sym-404425"></a>

## FFabBrowser::OnExtendContentBrowserAssetSelectionMenu

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 121 · prototype

```
TSharedRef<FExtender> FFabBrowser::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0405.md#sym-404344)

<a id="sym-404426"></a>

## FFabBrowser::OnFabAssetIconGenerate

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 122 · prototype

```
TSharedRef<SWidget> FFabBrowser::OnFabAssetIconGenerate(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0405.md#sym-404347)

<a id="sym-404427"></a>

## FFabBrowser::Init

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 125 · prototype

```
void FFabBrowser::Init()
```

[Разбор связанной реализации](symbols-0405.md#sym-404338)

<a id="sym-404428"></a>

## FFabBrowser::Shutdown

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 126 · prototype

```
void FFabBrowser::Shutdown()
```

[Разбор связанной реализации](symbols-0405.md#sym-404390)

<a id="sym-404429"></a>

## FFabBrowser::NotifyAllTabsLogout

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 129 · prototype

```
void FFabBrowser::NotifyAllTabsLogout()
```

[Разбор связанной реализации](symbols-0405.md#sym-404391)

Комментарий исходника

```
Notify all open Fab tabs that a logout has occurred by invoking their OnLogout JS callback.
```

<a id="sym-404430"></a>

## FFabBrowser::NotifyAllTabsLogin

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 132 · prototype

```
void FFabBrowser::NotifyAllTabsLogin(const FString & AccessToken)
```

[Разбор связанной реализации](symbols-0405.md#sym-404392)

Комментарий исходника

```
Notify all open Fab tabs that a login has occurred by sending the access token via their OnLogin JS callback.
```

<a id="sym-404431"></a>

## FFabBrowser::NotifyAllTabsLocaleChanged

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 135 · prototype

```
void FFabBrowser::NotifyAllTabsLocaleChanged()
```

[Разбор связанной реализации](symbols-0405.md#sym-404393)

Комментарий исходника

```
Reload every open Fab tab's webview so the web UI picks up the editor's new language.
```

<a id="sym-404432"></a>

## FFabBrowser::LogEvent

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 137 · prototype

```
void FFabBrowser::LogEvent(const FFabAnalyticsPayload & Payload)
```

[Разбор связанной реализации](symbols-0405.md#sym-404395)

<a id="sym-404433"></a>

## FFabBrowser::LoggedIn

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 138 · prototype

```
void FFabBrowser::LoggedIn(const FString & InAccessToken)
```

[Разбор связанной реализации](symbols-0405.md#sym-404394)

<a id="sym-404434"></a>

## FFabBrowser::GetBrowserApi

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 139 · prototype

```
TWeakObjectPtr<UFabBrowserApi> FFabBrowser::GetBrowserApi()
```

[Разбор связанной реализации](symbols-0405.md#sym-404387)

<a id="sym-404435"></a>

## FFabBrowser::ShowSettings

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 140 · prototype

```
void FFabBrowser::ShowSettings()
```

[Разбор связанной реализации](symbols-0405.md#sym-404396)

<a id="sym-404436"></a>

## FFabBrowser::OpenURL

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 141 · prototype

```
void FFabBrowser::OpenURL(const FString & InURL=GetUrl ())
```

[Разбор связанной реализации](symbols-0405.md#sym-404398)

<a id="sym-404437"></a>

## FFabBrowser::OpenInNewTab

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 143 · prototype

```
void FFabBrowser::OpenInNewTab(const FString & Url)
```

[Разбор связанной реализации](symbols-0405.md#sym-404399)

Комментарий исходника

```
Opens the given URL in a new Fab plugin tab (native webview, not the system browser).
```

<a id="sym-404438"></a>

## FFabBrowser::GetActiveDockTabContext

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 144 · prototype

```
FFabBrowserTabContext * FFabBrowser::GetActiveDockTabContext()
```

[Разбор связанной реализации](symbols-0405.md#sym-404386)

<a id="sym-404439"></a>

## FFabBrowser::GetUrl

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 145 · prototype

```
FString FFabBrowser::GetUrl()
```

[Разбор связанной реализации](symbols-0405.md#sym-404388)

<a id="sym-404440"></a>

## FFabBrowser::GetStyleSet

Plugins/Fab/Source/Fab/Private/FabBrowser.h, строка 146 · prototype

```
const ISlateStyle & FFabBrowser::GetStyleSet()
```

[Разбор связанной реализации](symbols-0405.md#sym-404389)

<a id="sym-404441"></a>

## __anonb5e0f3080111::StartWorkflow

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 29 · function

```
void __anonb5e0f3080111::StartWorkflow(const TSharedRef<IFabWorkflow> & InWorkflow)
```

AST · строки 29–35

```
31 Если (FFabActiveWorkflowRegistry::TryAddWorkflow(InWorkflow))
33   Вызывает InWorkflow->Execute()
```

<a id="sym-404442"></a>

## UFabBrowserApi::BeginDestroy

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 38 · function

```
void UFabBrowserApi::BeginDestroy()
```

AST · строки 38–52

```
43 Если (!IsEngineExitRequested() && OnSignedUrlGeneratedDelegate.IsBound())
45   Вызывает AsyncTask(ENamedThreads::GameThread, [PendingCallbacks = MoveTemp(OnSignedUrlGeneratedDelegate)]() { PendingCallbacks.Broadcast(FString(), FFabAssetMetadata()); })
51 Вызывает Super::BeginDestroy()
```

<a id="sym-404443"></a>

## UFabBrowserApi::BeginDestroy::__anonb5e0f3080202

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 46 · function

```
UFabBrowserApi::BeginDestroy::__anonb5e0f3080202()
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [PendingCallbacks = MoveTemp(OnSignedUrlGeneratedDelegate)]
47 Вызывает PendingCallbacks.Broadcast(FString(), FFabAssetMetadata())
```

<a id="sym-404444"></a>

## UFabBrowserApi::RegisterCallbacks

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 54 · function

```
void UFabBrowserApi::RegisterCallbacks(const FFabCallbacks & Callbacks)
```

AST · строки 54–74

```
56 Вызывает OnLogoutDelegate.Unbind()
57 Вызывает OnLoginDelegate.Unbind()
58 Вызывает OnLogEventDelegate.Unbind()
60 Если (Callbacks.OnLogout.IsValid())
62   Вызывает OnLogoutDelegate.BindLambda(Callbacks.OnLogout)
65 Если (Callbacks.OnLogin.IsValid())
67   Вызывает OnLoginDelegate.BindLambda(Callbacks.OnLogin)
70 Если (Callbacks.OnLogEvent.IsValid())
72   Вызывает OnLogEventDelegate.BindLambda(Callbacks.OnLogEvent)
```

<a id="sym-404445"></a>

## UFabBrowserApi::ExecuteOnLogoutCallback

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 76 · function

```
void UFabBrowserApi::ExecuteOnLogoutCallback() const
```

Передаёт управление OnLogoutDelegate.ExecuteIfBound с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает OnLogoutDelegate.ExecuteIfBound(0)
```

<a id="sym-404446"></a>

## UFabBrowserApi::ExecuteOnLoginCallback

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 81 · function

```
void UFabBrowserApi::ExecuteOnLoginCallback(const FString & AccessToken) const
```

Передаёт управление OnLoginDelegate.ExecuteIfBound с аргументами AccessToken. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает OnLoginDelegate.ExecuteIfBound(AccessToken)
```

<a id="sym-404447"></a>

## UFabBrowserApi::ExecuteOnLogEventCallback

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 86 · function

```
void UFabBrowserApi::ExecuteOnLogEventCallback(const FString & JSONPayload) const
```

Передаёт управление OnLogEventDelegate.ExecuteIfBound с аргументами JSONPayload. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает OnLogEventDelegate.ExecuteIfBound(JSONPayload)
```

<a id="sym-404448"></a>

## UFabBrowserApi::AddToProject

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 91 · function

```
void UFabBrowserApi::AddToProject(const FString & DownloadUrl,const FFabAssetMetadata & AssetMetadata)
```

AST · строки 91–158

```
93 Вызывает FAB_LOG("Add listing to project - %s", *AssetMetadata.AssetId)
94 Вызывает FAB_LOG("Listing type - %s", *AssetMetadata.AssetType)
96 Если (AssetMetadata.AssetType == "unreal-engine")
98   Объявляет — const FString BaseUrls = FString::Join(AssetMetadata.DistributionPointBaseUrls, TEXT(","));
99   Вызывает FAB_LOG("Base Url %s", *BaseUrls)
101   Объявляет — FString FinalDownloadUrl = DownloadUrl;
102   Если (DownloadUrl.StartsWith(TEXT("\\\\")))
104     Записывает в FinalDownloadUrl значение DownloadUrl.Replace(TEXT("\\\\"), TEXT("file://"))
107   Объявляет — const TSharedRef<FPackImportWorkflow> PackImportWorkflow = MakeShared<FPackImportWorkflow>( AssetMetadata.AssetId, AssetMetadata.AssetName, FinalDownloadUrl, BaseUrls);
109   Если (FFabActiveWorkflowRegistry::TryAddWorkflow(PackImportWorkflow))
111     Вызывает AsyncTask(ENamedThreads::Type::GameThread, [PackImportWorkflow]() { PackImportWorkflow->Execute(); })
117   Завершает вызов без значения
120 Если (AssetMetadata.IsQuixel)
122   Объявляет — const TSharedRef<FQuixelImportWorkflow> QuixelImportWorkflow = MakeShared<FQuixelImportWorkflow>( AssetMetadata.AssetId, AssetMetadata.AssetName, DownloadUrl);
124   Вызывает StartWorkflow(QuixelImportWorkflow)
125   Завершает вызов без значения
128 Если (AssetMetadata.AssetType == "gltf" || AssetMetadata.AssetType == "glb" || AssetMetadata.AssetType == "fbx")
130   Объявляет — const TSharedRef<FGenericImportWorkflow> InterchangeImportWorkflow = MakeShared<FGenericImportWorkflow>( AssetMetadata.AssetId, AssetMetadata.AssetName, DownloadUrl);
132   Вызывает StartWorkflow(InterchangeImportWorkflow)
133   Завершает вызов без значения
136 Если (AssetMetadata.AssetType == "metahuman")
138   Объявляет — const TSharedRef<FMetaHumanImportWorkflow> MetaHumanImportWorkflow = MakeShared<FMetaHumanImportWorkflow>( AssetMetadata.AssetId, AssetMetadata.AssetName, DownloadUrl);
140   Вызывает StartWorkflow(MetaHumanImportWorkflow)
141   Завершает вызов без значения
144 Если (const TSharedPtr<IFabWorkflowFactory> ImportWorkflowFactory = FFabWorkflowFactoryRegistry::GetFactory(AssetMetadata.AssetType))
146   Объявляет — const TSharedPtr<IFabWorkflow> ImportWorkflow = ImportWorkflowFactory->Create(AssetMetadata, DownloadUrl);
147   Если (!ImportWorkflow.IsValid())
149     Вызывает FAB_LOG_ERROR("Workflow factory returned no workflow for asset type %s", *AssetMetadata.AssetType)
150     Завершает вызов без значения
153   Вызывает StartWorkflow(ImportWorkflow.ToSharedRef())
154   Завершает вызов без значения
157 Вызывает FAB_LOG_ERROR("Asset type not handled %s", *AssetMetadata.AssetType)
```

<a id="sym-404449"></a>

## UFabBrowserApi::AddToProject::__anonb5e0f3080302

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 112 · function

```
UFabBrowserApi::AddToProject::__anonb5e0f3080302()
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [PackImportWorkflow]
113 Вызывает PackImportWorkflow->Execute()
```

<a id="sym-404450"></a>

## UFabBrowserApi::InstallToProject

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 160 · function

```
void UFabBrowserApi::InstallToProject(const FString & DownloadUrl,const FFabAssetMetadata & AssetMetadata)
```

AST · строки 160–173

```
162 Вызывает FAB_LOG("Install plugin to project - %s", *AssetMetadata.AssetId)
164 Объявляет — FString FinalDownloadUrl = DownloadUrl;
165 Если (DownloadUrl.StartsWith(TEXT("\\\\")))
167   Записывает в FinalDownloadUrl значение DownloadUrl.Replace(TEXT("\\\\"), TEXT("file://"))
170 Объявляет — const FString BaseUrls = FString::Join(AssetMetadata.DistributionPointBaseUrls, TEXT(","));
171 Объявляет — const TSharedRef<FPluginInstallWorkflow> PluginInstallWorkflow = MakeShared<FPluginInstallWorkflow>(AssetMetadata.AssetId, AssetMetadata.AssetName, FinalDownloadUrl, BaseUrls, false);
172 Вызывает StartWorkflow(PluginInstallWorkflow)
```

<a id="sym-404451"></a>

## UFabBrowserApi::InstallToEngine

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 175 · function

```
void UFabBrowserApi::InstallToEngine(const FString & DownloadUrl,const FFabAssetMetadata & AssetMetadata)
```

AST · строки 175–188

```
177 Вызывает FAB_LOG("Install plugin to engine - %s", *AssetMetadata.AssetId)
179 Объявляет — FString FinalDownloadUrl = DownloadUrl;
180 Если (DownloadUrl.StartsWith(TEXT("\\\\")))
182   Записывает в FinalDownloadUrl значение DownloadUrl.Replace(TEXT("\\\\"), TEXT("file://"))
185 Объявляет — const FString BaseUrls = FString::Join(AssetMetadata.DistributionPointBaseUrls, TEXT(","));
186 Объявляет — const TSharedRef<FPluginInstallWorkflow> PluginInstallWorkflow = MakeShared<FPluginInstallWorkflow>(AssetMetadata.AssetId, AssetMetadata.AssetName, FinalDownloadUrl, BaseUrls, true);
187 Вызывает StartWorkflow(PluginInstallWorkflow)
```

<a id="sym-404452"></a>

## UFabBrowserApi::DragStart

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 190 · function

```
void UFabBrowserApi::DragStart(const FFabAssetMetadata & AssetMetadata)
```

AST · строки 190–210

```
192 Вызывает FAB_LOG("Drag listing to project - %s", *AssetMetadata.AssetId)
193 Вызывает FAB_LOG("Listing type - %s", *AssetMetadata.AssetType)
195 Если (AssetMetadata.IsQuixel)
197   Объявляет — const TSharedRef<FQuixelDragDropWorkflow> QuixelDragDropWorkflow = MakeShared<FQuixelDragDropWorkflow>( AssetMetadata.AssetId, AssetMetadata.AssetName, AssetMetadata.ListingType );
202   Вызывает StartWorkflow(QuixelDragDropWorkflow)
204 Иначе
206   Объявляет — const TSharedRef<FGenericDragDropWorkflow> DragDropWorkflow = MakeShared<FGenericDragDropWorkflow>( AssetMetadata.AssetId, AssetMetadata.AssetName);
208   Вызывает StartWorkflow(DragDropWorkflow)
```

<a id="sym-404453"></a>

## UFabBrowserApi::OnDragInfoSuccess

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 212 · function

```
void UFabBrowserApi::OnDragInfoSuccess(const FString & DownloadUrl,const FFabAssetMetadata & AssetMetadata)
```

AST · строки 212–221

```
215 Если (AssetMetadata.AssetId.IsEmpty())
217   Завершает вызов без значения
220 Вызывает OnSignedUrlGenerated().Broadcast(DownloadUrl, AssetMetadata)
```

<a id="sym-404454"></a>

## UFabBrowserApi::OnDragInfoFailure

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 223 · function

```
void UFabBrowserApi::OnDragInfoFailure(const FString & AssetId)
```

AST · строки 223–235

```
225 Вызывает FAB_LOG_ERROR("Drag drop failure for asset id %s", *AssetId)
226 Если (AssetId.IsEmpty())
228   Завершает вызов без значения
232 Объявляет — FFabAssetMetadata Metadata;
233 Записывает в Metadata.AssetId значение AssetId
234 Вызывает OnSignedUrlGenerated().Broadcast("", Metadata)
```

<a id="sym-404455"></a>

## UFabBrowserApi::AddSignedUrlCallback

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 237 · function

```
FDelegateHandle UFabBrowserApi::AddSignedUrlCallback(TFunction<void (const FString &,const FFabAssetMetadata &)> Callback)
```

AST · строки 237–240

```
239 Возвращает OnSignedUrlGenerated().AddLambda(Callback)
```

<a id="sym-404456"></a>

## UFabBrowserApi::Login

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 242 · function

```
void UFabBrowserApi::Login()
```

Передаёт управление FabAuthentication::LoginUsingAccountPortal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает FabAuthentication::LoginUsingAccountPortal()
```

<a id="sym-404457"></a>

## UFabBrowserApi::Logout

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 247 · function

```
void UFabBrowserApi::Logout()
```

AST · строки 247–251

```
249 Вызывает FabAuthentication::DeletePersistentAuth()
250 Вызывает FFabBrowser::NotifyAllTabsLogout()
```

<a id="sym-404458"></a>

## UFabBrowserApi::OpenPluginSettings

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 253 · function

```
void UFabBrowserApi::OpenPluginSettings()
```

Передаёт управление FFabBrowser::ShowSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает FFabBrowser::ShowSettings()
```

<a id="sym-404459"></a>

## UFabBrowserApi::GetSettings

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 258 · function

```
FFabFrontendSettings UFabBrowserApi::GetSettings()
```

AST · строки 258–289

```
260 Объявляет — const UFabSettings* FabSettings = GetDefault<UFabSettings>();
262 Объявляет — FFabFrontendSettings FrontendSettings;
263 Если (FabSettings->PreferredDefaultFormat == EFabPreferredFormats::GLTF)
265   Записывает в FrontendSettings.preferredformat значение "gltf"
267 Иначе
267   Если (FabSettings->PreferredDefaultFormat == EFabPreferredFormats::FBX)
269     Записывает в FrontendSettings.preferredformat значение "fbx"
271 Если (FabSettings->PreferredQualityTier == EFabPreferredQualityTier::Low)
273   Записывает в FrontendSettings.preferredquality значение "low"
275 Иначе
275   Если (FabSettings->PreferredQualityTier == EFabPreferredQualityTier::Medium)
277     Записывает в FrontendSettings.preferredquality значение "medium"
279   Иначе
279     Если (FabSettings->PreferredQualityTier == EFabPreferredQualityTier::High)
281       Записывает в FrontendSettings.preferredquality значение "high"
283     Иначе
283       Если (FabSettings->PreferredQualityTier == EFabPreferredQualityTier::Raw)
285         Записывает в FrontendSettings.preferredquality значение "raw"
288 Возвращает FrontendSettings
```

<a id="sym-404460"></a>

## UFabBrowserApi::SetPreferredQualityTier

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 291 · function

```
void UFabBrowserApi::SetPreferredQualityTier(const FString & preferredquality)
```

AST · строки 291–312

```
293 Объявляет — UFabSettings* FabSettings = GetMutableDefault<UFabSettings>();
294 Если (preferredquality == "low")
296   Записывает в FabSettings->PreferredQualityTier значение EFabPreferredQualityTier::Low
298 Иначе
298   Если (preferredquality == "medium")
300     Записывает в FabSettings->PreferredQualityTier значение EFabPreferredQualityTier::Medium
302   Иначе
302     Если (preferredquality == "high")
304       Записывает в FabSettings->PreferredQualityTier значение EFabPreferredQualityTier::High
306     Иначе
306       Если (preferredquality == "raw")
308         Записывает в FabSettings->PreferredQualityTier значение EFabPreferredQualityTier::Raw
311 Вызывает FabSettings->SaveConfig()
```

<a id="sym-404461"></a>

## UFabBrowserApi::GetApiVersion

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 314 · function

```
FFabApiVersion UFabBrowserApi::GetApiVersion()
```

AST · строки 314–344

```
316 Объявляет — FFabApiVersion ApiVersion;
317 Объявляет — const FEngineVersion EngineVersion = FEngineVersion::Current();
318 Объявляет — const uint16 MajorVersion = EngineVersion.GetMajor();
319 Объявляет — const uint16 MinorVersion = EngineVersion.GetMinor();
321 Записывает в ApiVersion.ue значение FString::FromInt(MajorVersion) + "." + FString::FromInt(MinorVersion)
322 Записывает в ApiVersion.api значение "1.1.0"
324 Если (const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin("Fab"); Plugin.IsValid())
326   Объявляет — const FPluginDescriptor& PluginDescriptor = Plugin->GetDescriptor();
328   Объявляет — const FString PluginVersion = PluginDescriptor.VersionName;
329   Записывает в ApiVersion.pluginversion значение PluginVersion
332 Записывает в ApiVersion.platform значение UGameplayStatics::GetPlatformName()
335 Объявляет — FFabSupportedFeatures SupportedFeatures;
336 Записывает в SupportedFeatures.banners значение true
338 Записывает в ApiVersion.supportedfeatures значение SupportedFeatures
340 Записывает в ApiVersion.selectedlocale значение FInternationalization::Get().GetCurrentLanguage()->GetTwoLetterISOLanguageName()
341 Записывает в ApiVersion.selectedlocalename значение FInternationalization::Get().GetCurrentLanguage()->GetName()
343 Возвращает ApiVersion
```

<a id="sym-404462"></a>

## UFabBrowserApi::OpenInNewTab

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 346 · function

```
void UFabBrowserApi::OpenInNewTab(const FString & Url)
```

AST · строки 346–350

```
348 Вызывает FAB_LOG("OpenInNewTab %s", *Url)
349 Вызывает FFabBrowser::OpenInNewTab(Url)
```

<a id="sym-404463"></a>

## UFabBrowserApi::OpenUrlInBrowser

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 352 · function

```
void UFabBrowserApi::OpenUrlInBrowser(const FString & Url)
```

AST · строки 352–356

```
354 Вызывает FAB_LOG("OpenUrlInBrowser %s", *Url)
355 Вызывает FPlatformProcess::LaunchURL(*Url, nullptr, nullptr)
```

<a id="sym-404464"></a>

## UFabBrowserApi::CopyToClipboard

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 358 · function

```
void UFabBrowserApi::CopyToClipboard(const FString & Content)
```

Передаёт управление FPlatformApplicationMisc::ClipboardCopy с аргументами *Content. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Content)
```

<a id="sym-404465"></a>

## UFabBrowserApi::PluginOpened

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 363 · function

```
void UFabBrowserApi::PluginOpened()
```

AST · строки 363–378

```
365 Вызывает FFabBrowser::LogEvent( { "click", "button", "startPlugin", "openFabPlugin", "interaction", { "Fab_UE5_Plugin", GetApiVersion() } } )
```

<a id="sym-404466"></a>

## UFabBrowserApi::GetUrl

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 380 · function

```
FString UFabBrowserApi::GetUrl()
```

Возвращает результат FFabBrowser::GetUrl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает FFabBrowser::GetUrl()
```

<a id="sym-404467"></a>

## UFabBrowserApi::LogError

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 385 · function

```
void UFabBrowserApi::LogError(const FString & Payload)
```

Передаёт управление FabWebLog::Log с аргументами ELogVerbosity::Error, Payload. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает FabWebLog::Log(ELogVerbosity::Error, Payload)
```

<a id="sym-404468"></a>

## UFabBrowserApi::LogWarning

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 390 · function

```
void UFabBrowserApi::LogWarning(const FString & Payload)
```

Передаёт управление FabWebLog::Log с аргументами ELogVerbosity::Warning, Payload. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает FabWebLog::Log(ELogVerbosity::Warning, Payload)
```

<a id="sym-404469"></a>

## UFabBrowserApi::LogDisplay

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 395 · function

```
void UFabBrowserApi::LogDisplay(const FString & Payload)
```

Передаёт управление FabWebLog::Log с аргументами ELogVerbosity::Display, Payload. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает FabWebLog::Log(ELogVerbosity::Display, Payload)
```

<a id="sym-404470"></a>

## UFabBrowserApi::LogVerbose

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 400 · function

```
void UFabBrowserApi::LogVerbose(const FString & Payload)
```

Передаёт управление FabWebLog::Log с аргументами ELogVerbosity::Verbose, Payload. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает FabWebLog::Log(ELogVerbosity::Verbose, Payload)
```

<a id="sym-404471"></a>

## UFabBrowserApi::GetAuthToken

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 405 · function

```
FString UFabBrowserApi::GetAuthToken()
```

AST · строки 405–415

```
407 Объявляет — const UFabSettings* FabSettings = GetDefault<UFabSettings>();
408 Если (!FabSettings->CustomAuthToken.IsEmpty())
410   Вызывает FAB_LOG("Returning custom auth token: %s", *FabSettings->CustomAuthToken)
411   Возвращает FabSettings->CustomAuthToken
414 Возвращает FabAuthentication::GetAuthToken()
```

<a id="sym-404472"></a>

## UFabBrowserApi::GetRefreshToken

Plugins/Fab/Source/Fab/Private/FabBrowserApi.cpp, строка 417 · function

```
FString UFabBrowserApi::GetRefreshToken()
```

Возвращает результат FabAuthentication::GetRefreshToken без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает FabAuthentication::GetRefreshToken()
```

<a id="sym-404473"></a>

## UFabBrowserApi::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 90 · prototype

```
UFabBrowserApi::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSignedUrlGenerated,const FString &,FFabAssetMetadata)
```

Явное объявление · строки 90–90

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSignedUrlGenerated,const FString &,FFabAssetMetadata). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-404474"></a>

## UFabBrowserApi::DECLARE_DELEGATE_OneParam

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 93 · prototype

```
UFabBrowserApi::DECLARE_DELEGATE_OneParam(FOnLogout,int32)
```

Явное объявление · строки 93–93

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLogout,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-404475"></a>

## UFabBrowserApi::DECLARE_DELEGATE_OneParam

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 94 · prototype

```
UFabBrowserApi::DECLARE_DELEGATE_OneParam(FOnLogin,const FString &)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLogin,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-404476"></a>

## UFabBrowserApi::DECLARE_DELEGATE_OneParam

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 95 · prototype

```
UFabBrowserApi::DECLARE_DELEGATE_OneParam(FOnLogEvent,const FString &)
```

Явное объявление · строки 95–95

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLogEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-404477"></a>

## UFabBrowserApi::BeginDestroy

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 105 · prototype

```
void UFabBrowserApi::BeginDestroy()
```

[Разбор связанной реализации](symbols-0405.md#sym-404442)

<a id="sym-404478"></a>

## UFabBrowserApi::RegisterCallbacks

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 108 · prototype

```
void UFabBrowserApi::RegisterCallbacks(const FFabCallbacks & Callbacks)
```

[Разбор связанной реализации](symbols-0405.md#sym-404444)

<a id="sym-404479"></a>

## UFabBrowserApi::ExecuteOnLogoutCallback

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 111 · prototype

```
void UFabBrowserApi::ExecuteOnLogoutCallback() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404445)

Комментарий исходника

```
Invoke the stored OnLogout callback, if one has been registered by the frontend.
```

<a id="sym-404480"></a>

## UFabBrowserApi::ExecuteOnLoginCallback

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 114 · prototype

```
void UFabBrowserApi::ExecuteOnLoginCallback(const FString & AccessToken) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404446)

Комментарий исходника

```
Invoke the stored OnLogin callback, if one has been registered by the frontend.
```

<a id="sym-404481"></a>

## UFabBrowserApi::ExecuteOnLogEventCallback

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 117 · prototype

```
void UFabBrowserApi::ExecuteOnLogEventCallback(const FString & JSONPayload) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404447)

Комментарий исходника

```
Invoke the stored OnLogEvent callback, if one has been registered by the frontend.
```

<a id="sym-404482"></a>

## UFabBrowserApi::AddToProject

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 120 · prototype

```
void UFabBrowserApi::AddToProject(const FString & DownloadUrl,const FFabAssetMetadata & AssetMetadata)
```

[Разбор связанной реализации](symbols-0405.md#sym-404448)

<a id="sym-404483"></a>

## UFabBrowserApi::InstallToProject

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 123 · prototype

```
void UFabBrowserApi::InstallToProject(const FString & DownloadUrl,const FFabAssetMetadata & AssetMetadata)
```

[Разбор связанной реализации](symbols-0405.md#sym-404450)

<a id="sym-404484"></a>

## UFabBrowserApi::InstallToEngine

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 126 · prototype

```
void UFabBrowserApi::InstallToEngine(const FString & DownloadUrl,const FFabAssetMetadata & AssetMetadata)
```

[Разбор связанной реализации](symbols-0405.md#sym-404451)

<a id="sym-404485"></a>

## UFabBrowserApi::DragStart

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 129 · prototype

```
void UFabBrowserApi::DragStart(const FFabAssetMetadata & AssetMetadata)
```

[Разбор связанной реализации](symbols-0405.md#sym-404452)

<a id="sym-404486"></a>

## UFabBrowserApi::OnDragInfoSuccess

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 132 · prototype

```
void UFabBrowserApi::OnDragInfoSuccess(const FString & DownloadUrl,const FFabAssetMetadata & AssetMetadata)
```

[Разбор связанной реализации](symbols-0405.md#sym-404453)

<a id="sym-404487"></a>

## UFabBrowserApi::OnDragInfoFailure

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 135 · prototype

```
void UFabBrowserApi::OnDragInfoFailure(const FString & AssetId)
```

[Разбор связанной реализации](symbols-0405.md#sym-404454)

<a id="sym-404488"></a>

## UFabBrowserApi::Login

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 138 · prototype

```
void UFabBrowserApi::Login()
```

[Разбор связанной реализации](symbols-0405.md#sym-404456)

<a id="sym-404489"></a>

## UFabBrowserApi::Logout

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 141 · prototype

```
void UFabBrowserApi::Logout()
```

[Разбор связанной реализации](symbols-0405.md#sym-404457)

<a id="sym-404490"></a>

## UFabBrowserApi::GetAuthToken

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 144 · prototype

```
FString UFabBrowserApi::GetAuthToken()
```

[Разбор связанной реализации](symbols-0405.md#sym-404471)

<a id="sym-404491"></a>

## UFabBrowserApi::GetRefreshToken

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 147 · prototype

```
FString UFabBrowserApi::GetRefreshToken()
```

[Разбор связанной реализации](symbols-0405.md#sym-404472)

<a id="sym-404492"></a>

## UFabBrowserApi::OpenPluginSettings

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 150 · prototype

```
void UFabBrowserApi::OpenPluginSettings()
```

[Разбор связанной реализации](symbols-0405.md#sym-404458)

<a id="sym-404493"></a>

## UFabBrowserApi::GetSettings

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 153 · prototype

```
FFabFrontendSettings UFabBrowserApi::GetSettings()
```

[Разбор связанной реализации](symbols-0405.md#sym-404459)

<a id="sym-404494"></a>

## UFabBrowserApi::SetPreferredQualityTier

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 156 · prototype

```
void UFabBrowserApi::SetPreferredQualityTier(const FString & PreferredQuality)
```

[Разбор связанной реализации](symbols-0405.md#sym-404460)

<a id="sym-404495"></a>

## UFabBrowserApi::GetApiVersion

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 159 · prototype

```
FFabApiVersion UFabBrowserApi::GetApiVersion()
```

[Разбор связанной реализации](symbols-0405.md#sym-404461)

<a id="sym-404496"></a>

## UFabBrowserApi::OpenInNewTab

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 162 · prototype

```
void UFabBrowserApi::OpenInNewTab(const FString & Url)
```

[Разбор связанной реализации](symbols-0405.md#sym-404462)

<a id="sym-404497"></a>

## UFabBrowserApi::OpenUrlInBrowser

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 165 · prototype

```
void UFabBrowserApi::OpenUrlInBrowser(const FString & Url)
```

[Разбор связанной реализации](symbols-0405.md#sym-404463)

<a id="sym-404498"></a>

## UFabBrowserApi::CopyToClipboard

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 168 · prototype

```
void UFabBrowserApi::CopyToClipboard(const FString & Content)
```

[Разбор связанной реализации](symbols-0405.md#sym-404464)

<a id="sym-404499"></a>

## UFabBrowserApi::PluginOpened

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 171 · prototype

```
void UFabBrowserApi::PluginOpened()
```

[Разбор связанной реализации](symbols-0405.md#sym-404465)

<a id="sym-404500"></a>

## UFabBrowserApi::GetUrl

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 174 · prototype

```
FString UFabBrowserApi::GetUrl()
```

[Разбор связанной реализации](symbols-0405.md#sym-404466)

<a id="sym-404501"></a>

## UFabBrowserApi::LogError

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 185 · prototype

```
void UFabBrowserApi::LogError(const FString & Payload)
```

[Разбор связанной реализации](symbols-0405.md#sym-404467)

Комментарий исходника

```
Log a message reported by the Fab web frontend.

Reached from JS as window.ue.fab.logerror / logwarning / logdisplay / logverbose — the web
bridge lowercases UFUNCTION names on both the CEF and the macOS WebKit backends. Payload is
either the frontend's captureError() JSON ({ message, stack, url, context }) or a plain
string; see FabWebLog.h.
```

<a id="sym-404502"></a>

## UFabBrowserApi::LogWarning

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 188 · prototype

```
void UFabBrowserApi::LogWarning(const FString & Payload)
```

[Разбор связанной реализации](symbols-0405.md#sym-404468)

<a id="sym-404503"></a>

## UFabBrowserApi::LogDisplay

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 191 · prototype

```
void UFabBrowserApi::LogDisplay(const FString & Payload)
```

[Разбор связанной реализации](symbols-0405.md#sym-404469)

<a id="sym-404504"></a>

## UFabBrowserApi::LogVerbose

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 194 · prototype

```
void UFabBrowserApi::LogVerbose(const FString & Payload)
```

[Разбор связанной реализации](symbols-0405.md#sym-404470)

<a id="sym-404505"></a>

## UFabBrowserApi::AddSignedUrlCallback

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 196 · prototype

```
FDelegateHandle UFabBrowserApi::AddSignedUrlCallback(TFunction<void (const FString &,const FFabAssetMetadata &)> Callback)
```

[Разбор связанной реализации](symbols-0405.md#sym-404455)

<a id="sym-404506"></a>

## UFabBrowserApi::OnSignedUrlGenerated

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 197 · function

```
FOnSignedUrlGenerated & UFabBrowserApi::OnSignedUrlGenerated()
```

Границы Ctags · строки 197–197

```
197 Возвращает OnSignedUrlGeneratedDelegate
```

<a id="sym-404507"></a>

## UFabBrowserApi::RemoveSignedUrlHandle

Plugins/Fab/Source/Fab/Private/FabBrowserApi.h, строка 198 · function

```
void UFabBrowserApi::RemoveSignedUrlHandle(const FDelegateHandle & Handle)
```

Передаёт управление OnSignedUrlGeneratedDelegate.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает OnSignedUrlGeneratedDelegate.Remove(Handle)
```

<a id="sym-404508"></a>

## __anon87edfd0f0102

Plugins/Fab/Source/Fab/Private/FabConsoleCommands.cpp, строка 22 · function

```
__anon87edfd0f0102()
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Вызывает FabAuthentication::DeletePersistentAuth()
```

<a id="sym-404509"></a>

## __anon87edfd0f0202

Plugins/Fab/Source/Fab/Private/FabConsoleCommands.cpp, строка 31 · function

```
__anon87edfd0f0202()
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — []
32 Вызывает FabAuthentication::LoginUsingAccountPortal()
```

<a id="sym-404510"></a>

## __anon87edfd0f0302

Plugins/Fab/Source/Fab/Private/FabConsoleCommands.cpp, строка 46 · function

```
__anon87edfd0f0302(const TArray<FString>& Args)
```

Лямбда AST · строки 46–70

```
45 Захват лямбды — []
47 Если (Args.IsEmpty())
49   Вызывает FAB_LOG("Need to provide a valid environment arg")
50   Завершает вызов без значения
53 Объявляет — const FString Environment = Args[0];
54 Объявляет — UFabSettings* FabSettings = GetMutableDefault<UFabSettings>();
55 Если (Environment == "prod")
57   Записывает в FabSettings->Environment значение EFabEnvironment::Prod
59 Иначе
59   Если (Environment == "gamedev")
61     Записывает в FabSettings->Environment значение EFabEnvironment::Gamedev
63   Иначе
63     Если (Environment == "local")
65       Записывает в FabSettings->Environment значение EFabEnvironment::Local
68 Вызывает FabAuthentication::DeletePersistentAuth()
69 Вызывает FabSettings->SaveConfig()
```

<a id="sym-404511"></a>

## __anon87edfd0f0402

Plugins/Fab/Source/Fab/Private/FabConsoleCommands.cpp, строка 78 · function

```
__anon87edfd0f0402(const TArray<FString>& Args)
```

Лямбда AST · строки 78–88

```
77 Захват лямбды — []
79 Если (!Args.IsEmpty())
81   Если (int32 BatchSize = FCString::Atoi(*(Args[0])); BatchSize > 0)
83     Вызывает FFabTedsMyFolderIntegration::QueueSyncRequest(static_cast<uint32>(BatchSize))
84     Завершает вызов без значения
87 Вызывает FFabTedsMyFolderIntegration::QueueSyncRequest()
```

<a id="sym-404512"></a>

## FFabDownloadRequest::FFabDownloadRequest

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 26 · function

```
FFabDownloadRequest::FFabDownloadRequest(const FString & InAssetID,const FString & InDownloadURL,const FString & InDownloadLocation,EFabDownloadType InDownloadType)
```

AST · строки 26–31

```
27 Инициализирует — : AssetID(InAssetID) , DownloadURL(InDownloadURL) , DownloadLocation(InDownloadLocation) , DownloadType(InDownloadType)
31 Пустое тело функции.
```

<a id="sym-404513"></a>

## FFabDownloadRequest::LoadBuildPatchServices

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 33 · function

```
bool FFabDownloadRequest::LoadBuildPatchServices()
```

AST · строки 33–68

```
35 Если (BuildPatchServices)
37   Возвращает true
40 Объявляет — constexpr auto WinLibName = TEXT("BuildPatchInstallerLib.dll");
41 Объявляет — constexpr auto LinuxLibName = TEXT("libBuildPatchInstallerLib.so");
42 Объявляет — constexpr auto MacArmLibName = TEXT("BuildPatchInstallerLib-arm.dylib");
43 Объявляет — constexpr auto Macx86LibName = TEXT("BuildPatchInstallerLib-x86.dylib");
44 Объявляет — constexpr auto DLLName = PLATFORM_WINDOWS ? WinLibName : PLATFORM_LINUX ? LinuxLibName : PLATFORM_MAC_ARM64 ? MacArmLibName : PLATFORM_MAC_X86 ? Macx86LibName : nullptr;
45 Если (DLLName == nullptr)
47   Возвращает false
50 Объявляет — const FString PluginPath = IPluginManager::Get().FindPlugin(TEXT("Fab"))->GetBaseDir();
51 Объявляет — const FString LibPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(PluginPath, TEXT("ThirdParty"), DLLName));
53 Записывает в BuildPatchServices значение BpiLib::FBpiLibHelperFactory::Create(LibPath)
54 Если (BuildPatchServices)
56   Записывает в BpsTickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [](const float Delta) { BuildPatchServices->Tick(Delta); return true; } ) )
67 Возвращает BuildPatchServices != nullptr
```

<a id="sym-404514"></a>

## FFabDownloadRequest::LoadBuildPatchServices::__anon430090b90102

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 59 · function

```
FFabDownloadRequest::LoadBuildPatchServices::__anon430090b90102(const float Delta)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — []
60 Вызывает BuildPatchServices->Tick(Delta)
61 Возвращает true
```

<a id="sym-404515"></a>

## FFabDownloadRequest::ShutdownBpsModule

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 70 · function

```
void FFabDownloadRequest::ShutdownBpsModule()
```

AST · строки 70–80

```
72 Если (BpsTickerHandle.IsValid())
74   Вызывает FTSTicker::RemoveTicker(BpsTickerHandle)
76 Если (BuildPatchServices.IsValid())
78   Вызывает BuildPatchServices.Reset()
```

<a id="sym-404516"></a>

## FFabDownloadRequest::ExecuteHTTPRequest

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 82 · function

```
void FFabDownloadRequest::ExecuteHTTPRequest()
```

AST с фрагментами · строки 82–229

```
84 Объявляет — const FString FullFileName = GetFilenameFromURL(DownloadURL);
85 Объявляет — const FString SaveFilename = DownloadLocation / FullFileName;
86 Объявляет — const FString DownloadFile = SaveFilename + TEXT(".download");
88 Объявляет — FHttpModule& HTTPModule = FHttpModule::Get();
90 Записывает в DownloadRequest значение HTTPModule.CreateRequest().ToSharedPtr()
91 Вызывает DownloadRequest->SetURL(DownloadURL)
92 Вызывает DownloadRequest->OnHeaderReceived().BindLambda( [this, FullFileName](FHttpRequestPtr Request, const FString& HeaderName, const FString& HeaderValue) { if (HeaderName == "Content-Length") { DownloadStats.TotalBytes = FCString::Atoi64(*HeaderValue); const FString CachedAssetId = AssetID / FullFileName; OnDownloadProgressDelegate.Broadcast(this, DownloadStats); if (FFabAssetsCache::IsCached(CachedAssetId, DownloadStats.TotalBytes)) { DownloadStats.PercentComplete = 100.0f; DownloadStats.DownloadCompletedAt = FDateTime::Now().ToUnixTimestamp(); DownloadStats.bIsSuccess = true; DownloadStats.bIsCached = true; DownloadStats.CompletedBytes = DownloadStats.TotalBytes; DownloadStats.DownloadedFiles = { FFabAssetsCache::GetCachedFile(CachedAssetId) }; Request->CancelRequest(); } } } )
119 Объявляет — const FString Directory = FPaths::GetPath(DownloadFile);
120 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
121 Если (!PlatformFile.DirectoryExists(*Directory))
123   Если (!PlatformFile.CreateDirectoryTree(*Directory))
125     Вызывает FAB_LOG_ERROR("Failed to create the dir for writing: %s", *Directory)
126     Записывает в DownloadStats.bIsSuccess значение false
127     Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
128     Завершает вызов без значения
133 Операция — struct FFileHandleWrapper { TUniquePtr<IFileHandle> FileHandle; }
134 Объявляет — TSharedPtr<FFileHandleWrapper> StreamToFileHandle = MakeShared<FFileHandleWrapper>(TUniquePtr<IFileHandle>(PlatformFile.OpenWrite(*DownloadFile)));
135 Если (StreamToFileHandle == nullptr || StreamToFileHandle->FileHandle == nullptr)
137   Вызывает FAB_LOG_ERROR("Failed to open file for writing: %s", *DownloadFile)
138   Записывает в DownloadStats.bIsSuccess значение false
139   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
140   Вызывает StreamToFileHandle.Reset()
142   Завершает вызов без значения
145 Вызывает DownloadRequest->SetResponseBodyReceiveStreamDelegateV2(FHttpRequestStreamDelegateV2::CreateLambda( [this, StreamToFileHandle](const void* DataPtr, int64& DataLength) { if (StreamToFileHandle != nullptr && StreamToFileHandle->FileHandle != nullptr && DataLength > 0) { if (!StreamToFileHandle->FileHandle->Write(static_cast<const uint8*>(DataPtr), DataLength)) { // signals error to the HTTP module by setting the data length zero DataLength = 0; FAB_LOG_ERROR("Failed to write data to file"); StreamToFileHandle->FileHandle.Reset(); } } }))
160 Ветка препроцессора — #if (ENGINE_MAJOR_VERSION >=5 && ENGINE_MINOR_VERSION <=3)
161   Вызывает DownloadRequest->OnRequestProgress().BindLambda( [this](FHttpRequestPtr Request, uint32 UploadedBytes, uint32 DownloadedBytes) #else DownloadRequest->OnRequestProgress64().BindLambda( [this](FHttpRequestPtr Request, uint64 UploadedBytes, uint64 DownloadedBytes) #endif { DownloadStats.CompletedBytes = DownloadedBytes; DownloadStats.PercentComplete = DownloadStats.TotalBytes > 0 ? 100.f * static_cast<float>(DownloadStats.CompletedBytes) / static_cast<float>(DownloadStats.TotalBytes) : 0.f; // TODO: Calculate Download Speed OnDownloadProgressDelegate.Broadcast(this, DownloadStats); } )
176   Вызывает DownloadRequest->OnProcessRequestComplete().BindLambda( [this, SaveFilename, DownloadFile, StreamToFileHandle] (FHttpRequestPtr Request, FHttpResponsePtr Response, const bool bRequestComplete) { IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); bool bFileInDisk = false; if (StreamToFileHandle != nullptr && StreamToFileHandle->FileHandle != nullptr) { bFileInDisk = StreamToFileHandle->FileHandle->Flush(true); // Close file handle now: StreamToFileHandle->FileHandle.Reset(); } if (DownloadStats.bIsCached) { PlatformFile.DeleteFile(*DownloadFile); OnDownloadCompleteDelegate.Broadcast(this, DownloadStats); return; } const int32 ResponseCode = Response.IsValid() ? Response->GetResponseCode() : 0; DownloadStats.bIsSuccess = false; // false unless we can download and rename if (bFileInDisk && bRequestComplete && ResponseCode >= 200 && ResponseCode < 300) { // Remove existing file at destination — MoveFile fails if it already exists on Windows if (PlatformFile.FileExists(*SaveFilename)) { PlatformFile.DeleteFile(*SaveFilename); } // Download OK: let's rename the download to the actual final filename
			if (PlatformFile.MoveFile(*SaveFilename, *DownloadFile))
			{
				DownloadStats.DownloadCompletedAt = FDateTime::Now().ToUnixTimestamp();
				DownloadStats.DownloadedFiles = { SaveFilename };
				DownloadStats.bIsSuccess = true;
			}
			else
			{
				FAB_LOG_ERROR("Failed to rename downloaded file from '%s' to '%s'", *DownloadFile, *SaveFilename); } } if (!DownloadStats.bIsSuccess) { PlatformFile.DeleteFile(*DownloadFile); } OnDownloadCompleteDelegate.Broadcast(this, DownloadStats); })
227   Записывает в DownloadStats.DownloadStartedAt значение FDateTime::Now().ToUnixTimestamp()
228   Вызывает DownloadRequest->ProcessRequest()
```

<a id="sym-404517"></a>

## FFabDownloadRequest::ExecuteHTTPRequest::__anon430090b90202

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 94 · function

```
FFabDownloadRequest::ExecuteHTTPRequest::__anon430090b90202(FHttpRequestPtr Request, const FString& HeaderName, const FString& HeaderValue)
```

Лямбда AST · строки 94–115

```
93 Захват лямбды — [this, FullFileName]
95 Если (HeaderName == "Content-Length")
97   Записывает в DownloadStats.TotalBytes значение FCString::Atoi64(*HeaderValue)
98   Объявляет — const FString CachedAssetId = AssetID / FullFileName;
99   Вызывает OnDownloadProgressDelegate.Broadcast(this, DownloadStats)
101   Если (FFabAssetsCache::IsCached(CachedAssetId, DownloadStats.TotalBytes))
103     Записывает в DownloadStats.PercentComplete значение 100.0f
104     Записывает в DownloadStats.DownloadCompletedAt значение FDateTime::Now().ToUnixTimestamp()
105     Записывает в DownloadStats.bIsSuccess значение true
106     Записывает в DownloadStats.bIsCached значение true
107     Записывает в DownloadStats.CompletedBytes значение DownloadStats.TotalBytes
108     Записывает в DownloadStats.DownloadedFiles значение { FFabAssetsCache::GetCachedFile(CachedAssetId) }
112     Вызывает Request->CancelRequest()
```

<a id="sym-404518"></a>

## FFabDownloadRequest::ExecuteHTTPRequest::__anon430090b90302

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 147 · function

```
FFabDownloadRequest::ExecuteHTTPRequest::__anon430090b90302(const void* DataPtr, int64& DataLength)
```

Лямбда AST · строки 147–158

```
146 Захват лямбды — [this, StreamToFileHandle]
148 Если (StreamToFileHandle != nullptr && StreamToFileHandle->FileHandle != nullptr && DataLength > 0)
150   Если (!StreamToFileHandle->FileHandle->Write(static_cast<const uint8*>(DataPtr), DataLength))
153     Записывает в DataLength значение 0
154     Вызывает FAB_LOG_ERROR("Failed to write data to file")
155     Вызывает StreamToFileHandle->FileHandle.Reset()
```

<a id="sym-404519"></a>

## FFabDownloadRequest::ExecuteHTTPRequest::__anon430090b90402

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 167 · function

```
FFabDownloadRequest::ExecuteHTTPRequest::__anon430090b90402(FHttpRequestPtr Request, uint32 UploadedBytes, uint32 DownloadedBytes)
```

Лямбда AST · строки 167–174

```
165 Захват лямбды — [this]
168 Записывает в DownloadStats.CompletedBytes значение DownloadedBytes
169 Записывает в DownloadStats.PercentComplete значение DownloadStats.TotalBytes > 0 ? 100.f * static_cast<float>(DownloadStats.CompletedBytes) / static_cast<float>(DownloadStats.TotalBytes) : 0.f
173 Вызывает OnDownloadProgressDelegate.Broadcast(this, DownloadStats)
```

<a id="sym-404520"></a>

## FFabDownloadRequest::ExecuteHTTPRequest::__anon430090b90502

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 179 · function

```
FFabDownloadRequest::ExecuteHTTPRequest::__anon430090b90502(FHttpRequestPtr Request, FHttpResponsePtr Response, const bool bRequestComplete)
```

Лямбда AST · строки 179–225

```
177 Захват лямбды — [this, SaveFilename, DownloadFile, StreamToFileHandle]
180 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
181 Объявляет — bool bFileInDisk = false;
182 Если (StreamToFileHandle != nullptr && StreamToFileHandle->FileHandle != nullptr)
184   Записывает в bFileInDisk значение StreamToFileHandle->FileHandle->Flush(true)
186   Вызывает StreamToFileHandle->FileHandle.Reset()
189 Если (DownloadStats.bIsCached)
191   Вызывает PlatformFile.DeleteFile(*DownloadFile)
192   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
193   Завершает вызов без значения
196 Объявляет — const int32 ResponseCode = Response.IsValid() ? Response->GetResponseCode() : 0;
197 Записывает в DownloadStats.bIsSuccess значение false
198 Если (bFileInDisk && bRequestComplete && ResponseCode >= 200 && ResponseCode < 300)
201   Если (PlatformFile.FileExists(*SaveFilename))
203     Вызывает PlatformFile.DeleteFile(*SaveFilename)
207   Если (PlatformFile.MoveFile(*SaveFilename, *DownloadFile))
209     Записывает в DownloadStats.DownloadCompletedAt значение FDateTime::Now().ToUnixTimestamp()
210     Записывает в DownloadStats.DownloadedFiles значение { SaveFilename }
211     Записывает в DownloadStats.bIsSuccess значение true
213   Иначе
215     Вызывает FAB_LOG_ERROR("Failed to rename downloaded file from '%s' to '%s'", *DownloadFile, *SaveFilename)
219 Если (!DownloadStats.bIsSuccess)
221   Вызывает PlatformFile.DeleteFile(*DownloadFile)
224 Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
```

<a id="sym-404521"></a>

## FFabDownloadRequest::ExecuteBuildPatchRequest

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 231 · function

```
void FFabDownloadRequest::ExecuteBuildPatchRequest()
```

AST · строки 231–265

```
233 Записывает в DownloadStats.DownloadStartedAt значение FDateTime::Now().ToUnixTimestamp()
234 Если (!LoadBuildPatchServices())
236   Вызывает FAB_LOG_ERROR("Failed to load BuildPatchServicesModule")
237   Записывает в DownloadStats.bIsSuccess значение false
238   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
239   Завершает вызов без значения
242 Объявляет — FString ManifestURL, BaseURL;
243 Вызывает DownloadURL.Split(",", &ManifestURL, &BaseURL, ESearchCase::CaseSensitive)
244 Объявляет — FHttpModule& HTTPModule = FHttpModule::Get();
246 Записывает в DownloadRequest значение HTTPModule.CreateRequest().ToSharedPtr()
247 Вызывает DownloadRequest->SetURL(ManifestURL)
248 Вызывает DownloadRequest->OnProcessRequestComplete().BindLambda( [this, BaseURL](FHttpRequestPtr Request, FHttpResponsePtr Response, const bool bRequestComplete) { if (bRequestComplete && Response.IsValid() && Response->GetResponseCode() >= 200 && Response->GetResponseCode() < 300) { ManifestData = Response->GetContent(); OnPackManifestDownloaded(BaseURL); } else { DownloadStats.bIsSuccess = false; OnDownloadCompleteDelegate.Broadcast(this, DownloadStats); } } )
264 Вызывает DownloadRequest->ProcessRequest()
```

<a id="sym-404522"></a>

## FFabDownloadRequest::ExecuteBuildPatchRequest::__anon430090b90602

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 250 · function

```
FFabDownloadRequest::ExecuteBuildPatchRequest::__anon430090b90602(FHttpRequestPtr Request, FHttpResponsePtr Response, const bool bRequestComplete)
```

Лямбда AST · строки 250–261

```
249 Захват лямбды — [this, BaseURL]
251 Если (bRequestComplete && Response.IsValid() && Response->GetResponseCode() >= 200 && Response->GetResponseCode() < 300)
253   Записывает в ManifestData значение Response->GetContent()
254   Вызывает OnPackManifestDownloaded(BaseURL)
256 Иначе
258   Записывает в DownloadStats.bIsSuccess значение false
259   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
```

<a id="sym-404523"></a>

## FFabDownloadRequest::ExecuteBuildPatchInstallRequest

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 267 · function

```
void FFabDownloadRequest::ExecuteBuildPatchInstallRequest()
```

AST · строки 267–301

```
269 Записывает в DownloadStats.DownloadStartedAt значение FDateTime::Now().ToUnixTimestamp()
270 Если (!LoadBuildPatchServices())
272   Вызывает FAB_LOG_ERROR("Failed to load BuildPatchServicesModule")
273   Записывает в DownloadStats.bIsSuccess значение false
274   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
275   Завершает вызов без значения
278 Объявляет — FString ManifestURL, BaseURL;
279 Вызывает DownloadURL.Split(",", &ManifestURL, &BaseURL, ESearchCase::CaseSensitive)
280 Объявляет — FHttpModule& HTTPModule = FHttpModule::Get();
282 Записывает в DownloadRequest значение HTTPModule.CreateRequest().ToSharedPtr()
283 Вызывает DownloadRequest->SetURL(ManifestURL)
284 Вызывает DownloadRequest->OnProcessRequestComplete().BindLambda( [this, BaseURL](FHttpRequestPtr Request, FHttpResponsePtr Response, const bool bRequestComplete) { if (bRequestComplete && Response.IsValid() && Response->GetResponseCode() >= 200 && Response->GetResponseCode() < 300) { ManifestData = Response->GetContent(); OnPluginManifestDownloaded(BaseURL); } else { DownloadStats.bIsSuccess = false; OnDownloadCompleteDelegate.Broadcast(this, DownloadStats); } } )
300 Вызывает DownloadRequest->ProcessRequest()
```

<a id="sym-404524"></a>

## FFabDownloadRequest::ExecuteBuildPatchInstallRequest::__anon430090b90702

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 286 · function

```
FFabDownloadRequest::ExecuteBuildPatchInstallRequest::__anon430090b90702(FHttpRequestPtr Request, FHttpResponsePtr Response, const bool bRequestComplete)
```

Лямбда AST · строки 286–297

```
285 Захват лямбды — [this, BaseURL]
287 Если (bRequestComplete && Response.IsValid() && Response->GetResponseCode() >= 200 && Response->GetResponseCode() < 300)
289   Записывает в ManifestData значение Response->GetContent()
290   Вызывает OnPluginManifestDownloaded(BaseURL)
292 Иначе
294   Записывает в DownloadStats.bIsSuccess значение false
295   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
```

<a id="sym-404525"></a>

## FFabDownloadRequest::OnPackManifestDownloaded

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 303 · function

```
void FFabDownloadRequest::OnPackManifestDownloaded(const FString & BaseURL)
```

AST · строки 303–383

```
305 Если (bPendingCancel)
307   Записывает в DownloadStats.bIsSuccess значение false
308   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
309   Завершает вызов без значения
312 Объявляет — BuildPatchServices::FBuildInstallerConfiguration BuildInstallerConfiguration({});
313 Записывает в BuildInstallerConfiguration.InstallDirectory значение DownloadLocation
314 Записывает в BuildInstallerConfiguration.StagingDirectory значение FFabAssetsCache::GetCacheLocation() / AssetID
315 Записывает в BuildInstallerConfiguration.InstallMode значение BuildPatchServices::EInstallMode::NonDestructiveInstall
316 Вызывает BaseURL.ParseIntoArray(BuildInstallerConfiguration.CloudDirectories, TEXT(","))
318 Объявляет — auto Manifest = BuildPatchServices->MakeManifestFromData(ManifestData);
319 Если (!Manifest.IsValid())
321   Вызывает FAB_LOG_ERROR("Invalid Manifest")
322   Записывает в DownloadStats.bIsSuccess значение false
323   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
324   Завершает вызов без значения
327 Записывает в DownloadStats.DownloadedFiles значение Manifest.GetBuildFileList()
328 Если (DownloadStats.DownloadedFiles.ContainsByPredicate( [](const FString& File) { const FString Ext = FPaths::GetExtension(File); // Also check for truncated extensions due to BPS off-by-one bug return Ext == "uproject" || Ext == "uprojec" || Ext == "uplugin" || Ext == "uplugi"; } ))
337   Вызывает FAB_LOG_ERROR("Invalid pack - either contains a uproject or a uplugin file")
338   Записывает в DownloadStats.bIsSuccess значение false
339   Вызывает DownloadStats.DownloadedFiles.Empty()
340   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
341   Завершает вызов без значения
344 Объявляет — auto OnComplete = FBuildPatchInstallerDelegate::CreateLambda( [this](const IBuildInstallerRef& Installer) { DownloadStats.DownloadCompletedAt = FDateTime::Now().ToUnixTimestamp(); DownloadStats.PercentComplete = 100.0f; DownloadStats.bIsSuccess = !Installer->IsCanceled(); if (BpsProgressTickerHandle.IsValid()) { FTSTicker::RemoveTicker(BpsProgressTickerHandle); } OnDownloadCompleteDelegate.Broadcast(this, DownloadStats); } );
357 Записывает в BpsInstaller значение BuildPatchServices->CreateInstaller(Manifest, MoveTemp(BuildInstallerConfiguration), MoveTemp(OnComplete)).ToSharedPtr()
359 Объявляет — auto OnProgress = FTickerDelegate::CreateLambda( [this, Installer = BpsInstaller.ToSharedRef()](const float Delta) { const int64 TotalDownloaded = BuildPatchServices->GetTotalDownloaded(Installer); // const float UpdateProgress = BuildPatchServices->GetUpdateProgress(Installer); const int64 TotalDownloadRequired = BuildPatchServices->GetTotalDownloadRequired(Installer); if (TotalDownloadRequired == 0) { return true; } DownloadStats.CompletedBytes = TotalDownloaded; DownloadStats.TotalBytes = TotalDownloadRequired; DownloadStats.PercentComplete = (static_cast<float>(DownloadStats.CompletedBytes) / DownloadStats.TotalBytes) * 100.0f; OnDownloadProgressDelegate.Broadcast(this, DownloadStats); return true; } );
380 Записывает в BpsProgressTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(MoveTemp(OnProgress), 1.0f)
382 Вызывает BpsInstaller->StartInstallation()
```

<a id="sym-404526"></a>

## FFabDownloadRequest::OnPackManifestDownloaded::__anon430090b90802

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 330 · function

```
FFabDownloadRequest::OnPackManifestDownloaded::__anon430090b90802(const FString& File)
```

Лямбда AST · строки 330–334

```
329 Захват лямбды — []
331 Объявляет — const FString Ext = FPaths::GetExtension(File);
333 Возвращает Ext == "uproject" || Ext == "uprojec" || Ext == "uplugin" || Ext == "uplugi"
```

<a id="sym-404527"></a>

## FFabDownloadRequest::OnPackManifestDownloaded::__anon430090b90902

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 346 · function

```
FFabDownloadRequest::OnPackManifestDownloaded::__anon430090b90902(const IBuildInstallerRef& Installer)
```

Лямбда AST · строки 346–355

```
345 Захват лямбды — [this]
347 Записывает в DownloadStats.DownloadCompletedAt значение FDateTime::Now().ToUnixTimestamp()
348 Записывает в DownloadStats.PercentComplete значение 100.0f
349 Записывает в DownloadStats.bIsSuccess значение !Installer->IsCanceled()
350 Если (BpsProgressTickerHandle.IsValid())
352   Вызывает FTSTicker::RemoveTicker(BpsProgressTickerHandle)
354 Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
```

<a id="sym-404528"></a>

## FFabDownloadRequest::OnPackManifestDownloaded::__anon430090b90a02

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 361 · function

```
FFabDownloadRequest::OnPackManifestDownloaded::__anon430090b90a02(const float Delta)
```

Лямбда AST · строки 361–378

```
360 Захват лямбды — [this, Installer = BpsInstaller.ToSharedRef()]
362 Объявляет — const int64 TotalDownloaded = BuildPatchServices->GetTotalDownloaded(Installer);
364 Объявляет — const int64 TotalDownloadRequired = BuildPatchServices->GetTotalDownloadRequired(Installer);
366 Если (TotalDownloadRequired == 0)
368   Возвращает true
371 Записывает в DownloadStats.CompletedBytes значение TotalDownloaded
372 Записывает в DownloadStats.TotalBytes значение TotalDownloadRequired
373 Записывает в DownloadStats.PercentComplete значение (static_cast<float>(DownloadStats.CompletedBytes) / DownloadStats.TotalBytes) * 100.0f
376 Вызывает OnDownloadProgressDelegate.Broadcast(this, DownloadStats)
377 Возвращает true
```

<a id="sym-404529"></a>

## FFabDownloadRequest::OnPluginManifestDownloaded

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 385 · function

```
void FFabDownloadRequest::OnPluginManifestDownloaded(const FString & BaseURL)
```

AST · строки 385–464

```
387 Если (bPendingCancel)
389   Записывает в DownloadStats.bIsSuccess значение false
390   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
391   Завершает вызов без значения
394 Объявляет — BuildPatchServices::FBuildInstallerConfiguration BuildInstallerConfiguration({});
395 Записывает в BuildInstallerConfiguration.InstallDirectory значение DownloadLocation
396 Записывает в BuildInstallerConfiguration.StagingDirectory значение FFabAssetsCache::GetCacheLocation() / AssetID
397 Записывает в BuildInstallerConfiguration.InstallMode значение BuildPatchServices::EInstallMode::NonDestructiveInstall
398 Вызывает BaseURL.ParseIntoArray(BuildInstallerConfiguration.CloudDirectories, TEXT(","))
400 Объявляет — auto Manifest = BuildPatchServices->MakeManifestFromData(ManifestData);
401 Если (!Manifest.IsValid())
403   Вызывает FAB_LOG_ERROR("Invalid Manifest")
404   Записывает в DownloadStats.bIsSuccess значение false
405   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
406   Завершает вызов без значения
409 Записывает в DownloadStats.DownloadedFiles значение Manifest.GetBuildFileList()
411 Если (!DownloadStats.DownloadedFiles.ContainsByPredicate( [](const FString& File) { const FString Extension = FPaths::GetExtension(File); // Also check for "uplugi" due to BPS off-by-one bug truncating filenames return Extension == TEXT("uplugin") || Extension == TEXT("uplugi"); }))
418   Вызывает FAB_LOG_ERROR("Invalid plugin manifest - does not contain a .uplugin file")
419   Записывает в DownloadStats.bIsSuccess значение false
420   Вызывает DownloadStats.DownloadedFiles.Empty()
421   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
422   Завершает вызов без значения
425 Объявляет — auto OnComplete = FBuildPatchInstallerDelegate::CreateLambda( [this](const IBuildInstallerRef& Installer) { DownloadStats.DownloadCompletedAt = FDateTime::Now().ToUnixTimestamp(); DownloadStats.PercentComplete = 100.0f; DownloadStats.bIsSuccess = !Installer->IsCanceled(); if (BpsProgressTickerHandle.IsValid()) { FTSTicker::RemoveTicker(BpsProgressTickerHandle); } OnDownloadCompleteDelegate.Broadcast(this, DownloadStats); } );
438 Записывает в BpsInstaller значение BuildPatchServices->CreateInstaller(Manifest, MoveTemp(BuildInstallerConfiguration), MoveTemp(OnComplete)).ToSharedPtr()
440 Объявляет — auto OnProgress = FTickerDelegate::CreateLambda( [this, Installer = BpsInstaller.ToSharedRef()](const float Delta) { const int64 TotalDownloaded = BuildPatchServices->GetTotalDownloaded(Installer); // const float UpdateProgress = BuildPatchServices->GetUpdateProgress(Installer); const int64 TotalDownloadRequired = BuildPatchServices->GetTotalDownloadRequired(Installer); if (TotalDownloadRequired == 0) { return true; } DownloadStats.CompletedBytes = TotalDownloaded; DownloadStats.TotalBytes = TotalDownloadRequired; DownloadStats.PercentComplete = (static_cast<float>(DownloadStats.CompletedBytes) / DownloadStats.TotalBytes) * 100.0f; OnDownloadProgressDelegate.Broadcast(this, DownloadStats); return true; } );
461 Записывает в BpsProgressTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(MoveTemp(OnProgress), 1.0f)
463 Вызывает BpsInstaller->StartInstallation()
```

<a id="sym-404530"></a>

## FFabDownloadRequest::OnPluginManifestDownloaded::__anon430090b90b02

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 412 · function

```
FFabDownloadRequest::OnPluginManifestDownloaded::__anon430090b90b02(const FString& File)
```

Лямбда AST · строки 412–416

```
412 Захват лямбды — []
413 Объявляет — const FString Extension = FPaths::GetExtension(File);
415 Возвращает Extension == TEXT("uplugin") || Extension == TEXT("uplugi")
```

<a id="sym-404531"></a>

## FFabDownloadRequest::OnPluginManifestDownloaded::__anon430090b90c02

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 427 · function

```
FFabDownloadRequest::OnPluginManifestDownloaded::__anon430090b90c02(const IBuildInstallerRef& Installer)
```

Лямбда AST · строки 427–436

```
426 Захват лямбды — [this]
428 Записывает в DownloadStats.DownloadCompletedAt значение FDateTime::Now().ToUnixTimestamp()
429 Записывает в DownloadStats.PercentComplete значение 100.0f
430 Записывает в DownloadStats.bIsSuccess значение !Installer->IsCanceled()
431 Если (BpsProgressTickerHandle.IsValid())
433   Вызывает FTSTicker::RemoveTicker(BpsProgressTickerHandle)
435 Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
```

<a id="sym-404532"></a>

## FFabDownloadRequest::OnPluginManifestDownloaded::__anon430090b90d02

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 442 · function

```
FFabDownloadRequest::OnPluginManifestDownloaded::__anon430090b90d02(const float Delta)
```

Лямбда AST · строки 442–459

```
441 Захват лямбды — [this, Installer = BpsInstaller.ToSharedRef()]
443 Объявляет — const int64 TotalDownloaded = BuildPatchServices->GetTotalDownloaded(Installer);
445 Объявляет — const int64 TotalDownloadRequired = BuildPatchServices->GetTotalDownloadRequired(Installer);
447 Если (TotalDownloadRequired == 0)
449   Возвращает true
452 Записывает в DownloadStats.CompletedBytes значение TotalDownloaded
453 Записывает в DownloadStats.TotalBytes значение TotalDownloadRequired
454 Записывает в DownloadStats.PercentComplete значение (static_cast<float>(DownloadStats.CompletedBytes) / DownloadStats.TotalBytes) * 100.0f
457 Вызывает OnDownloadProgressDelegate.Broadcast(this, DownloadStats)
458 Возвращает true
```

<a id="sym-404533"></a>

## FFabDownloadRequest::GetFilenameFromURL

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 466 · function

```
FString FFabDownloadRequest::GetFilenameFromURL(const FString & URL)
```

AST · строки 466–480

```
468 Объявляет — int32 SlashIndex = -1;
469 Если (!URL.FindLastChar('/', SlashIndex) || SlashIndex == -1)
471   Записывает в SlashIndex значение 0
474 Объявляет — int32 QuestionIndex = -1;
475 Если (!URL.FindChar('?', QuestionIndex) || QuestionIndex == -1)
477   Записывает в QuestionIndex значение URL.Len()
479 Возвращает URL.Mid(SlashIndex + 1, QuestionIndex - 1 - SlashIndex)
```

<a id="sym-404534"></a>

## FFabDownloadRequest::StartDownload

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 482 · function

```
void FFabDownloadRequest::StartDownload()
```

AST · строки 482–502

```
484 Если (bPendingCancel)
486   Записывает в DownloadStats.bIsSuccess значение false
487   Вызывает OnDownloadCompleteDelegate.Broadcast(this, DownloadStats)
488   Завершает вызов без значения
490 Если (DownloadType == EFabDownloadType::HTTP)
492   Вызывает ExecuteHTTPRequest()
494 Иначе
494   Если (DownloadType == EFabDownloadType::BuildPatchRequest)
496     Вызывает ExecuteBuildPatchRequest()
498   Иначе
498     Если (DownloadType == EFabDownloadType::BuildPatchInstallRequest)
500       Вызывает ExecuteBuildPatchInstallRequest()
```

<a id="sym-404535"></a>

## FFabDownloadRequest::ExecuteRequest

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 504 · function

```
void FFabDownloadRequest::ExecuteRequest()
```

Передаёт управление FFabDownloadQueue::AddDownloadToQueue с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 504–507

```
506 Вызывает FFabDownloadQueue::AddDownloadToQueue(this)
```

<a id="sym-404536"></a>

## FFabDownloadRequest::Cancel

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 509 · function

```
void FFabDownloadRequest::Cancel()
```

AST · строки 509–530

```
511 Объявляет — bool bWasCancelled = false;
512 Если (DownloadRequest.IsValid() && DownloadRequest->GetStatus() == EHttpRequestStatus::Processing)
514   Записывает в DownloadStats.bIsSuccess значение false
515   Вызывает DownloadStats.DownloadedFiles.Empty()
516   Вызывает DownloadRequest->CancelRequest()
517   Записывает в bWasCancelled значение true
519 Если (BpsInstaller.IsValid() && !BpsInstaller->IsComplete() && !BpsInstaller->IsCanceled())
521   Записывает в DownloadStats.bIsSuccess значение false
522   Вызывает DownloadStats.DownloadedFiles.Empty()
523   Вызывает BuildPatchServices->CancelInstall(BpsInstaller.ToSharedRef())
524   Записывает в bWasCancelled значение true
526 Если (!bWasCancelled)
528   Записывает в bPendingCancel значение true
```

<a id="sym-404537"></a>

## FFabDownloadQueue::AddDownloadToQueue

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 536 · function

```
void FFabDownloadQueue::AddDownloadToQueue(FFabDownloadRequest * DownloadRequest)
```

AST · строки 536–557

```
538 Если (DownloadQueue.Num() >= DownloadQueueLimit)
540   Вызывает WaitingQueue.Enqueue(DownloadRequest)
542 Иначе
544   Вызывает DownloadQueue.Add(DownloadRequest)
545   Вызывает DownloadRequest->OnDownloadComplete().AddLambda( [DownloadRequest](const FFabDownloadRequest* Request, const FFabDownloadStats& Stats) { DownloadQueue.Remove(DownloadRequest); if (FFabDownloadRequest* NewRequest = nullptr; WaitingQueue.Dequeue(NewRequest)) { AddDownloadToQueue(NewRequest); } } )
555   Вызывает DownloadRequest->StartDownload()
```

<a id="sym-404538"></a>

## FFabDownloadQueue::AddDownloadToQueue::__anon430090b90e02

Plugins/Fab/Source/Fab/Private/FabDownloader.cpp, строка 547 · function

```
FFabDownloadQueue::AddDownloadToQueue::__anon430090b90e02(const FFabDownloadRequest* Request, const FFabDownloadStats& Stats)
```

Лямбда AST · строки 547–553

```
546 Захват лямбды — [DownloadRequest]
548 Вызывает DownloadQueue.Remove(DownloadRequest)
549 Если (FFabDownloadRequest* NewRequest = nullptr; WaitingQueue.Dequeue(NewRequest))
551   Вызывает AddDownloadToQueue(NewRequest)
```

<a id="sym-404539"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Fab/Source/Fab/Private/FabLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFab,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-404540"></a>

## FFabModule::StartupModule

Plugins/Fab/Source/Fab/Private/FabModule.cpp, строка 35 · function

```
void FFabModule::StartupModule()
```

AST · строки 35–97

```
37 Если (GIsEditor)
39   Объявляет — URendererSettings* RendererSettings = GetMutableDefault<URendererSettings>();
40   Записывает в RendererSettings->bEnableVirtualTextureOpacityMask значение true
41   Вызывает RendererSettings->PostEditChange()
43   Ветка препроцессора — #if (ENGINE_MAJOR_VERSION >=5 && ENGINE_MINOR_VERSION <=3)
45     Объявляет — UEditorExperimentalSettings* EditorSettings = GetMutableDefault<UEditorExperimentalSettings>();
46     Записывает в EditorSettings->bEnableAsyncTextureCompilation значение false
47     Вызывает EditorSettings->PostEditChange()
52 Если (GIsEditor && !IsRunningCommandlet())
57   Объявляет — const TSharedPtr<IPlugin> EmporiumPlugin = IPluginManager::Get().FindPlugin(TEXT("Emporium"));
58   Если (EmporiumPlugin.IsValid() && EmporiumPlugin->IsEnabled())
60     Завершает вызов без значения
63   Вызывает FFabBrowser::Init()
64   Вызывает FabAuthentication::Init()
66   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
67   Вызывает PropertyModule.RegisterCustomClassLayout("FabSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FFabSettingsCustomization::MakeInstance))
69   Объявляет — auto RegisterItems = []() { UInterchangeManager::GetInterchangeManager().RegisterFactory(UInterchangeInstancedFoliageTypeFactory::StaticClass()); };
74   Если (GEngine)
76     Вызывает RegisterItems()
78   Иначе
80     Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterItems)
83   Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("Fab"));
85   Если (Plugin.IsValid())
87     Объявляет — const FPluginDescriptor& Descriptor = Plugin->GetDescriptor();
89     Вызывает UE_LOGF(LogFab, Log, "Plugin initialized. VersionName: %ls (Version: %d) - Engine Version %ls", *Descriptor.VersionName, Descriptor.Version, *FEngineVersion::Current().ToString() )
```

<a id="sym-404541"></a>

## FFabModule::StartupModule::__anonb3ca46d00102

Plugins/Fab/Source/Fab/Private/FabModule.cpp, строка 70 · function

```
FFabModule::StartupModule::__anonb3ca46d00102()
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Вызывает UInterchangeManager::GetInterchangeManager().RegisterFactory(UInterchangeInstancedFoliageTypeFactory::StaticClass())
```

<a id="sym-404542"></a>

## FFabModule::ShutdownModule

Plugins/Fab/Source/Fab/Private/FabModule.cpp, строка 99 · function

```
void FFabModule::ShutdownModule()
```

AST · строки 99–121

```
102 Вызывает FFabActiveWorkflowRegistry::Shutdown()
104 Если (GIsEditor && !IsRunningCommandlet())
106   Объявляет — const TSharedPtr<IPlugin> EmporiumPlugin = IPluginManager::Get().FindPlugin(TEXT("Emporium"));
107   Если (EmporiumPlugin.IsValid() && EmporiumPlugin->IsEnabled())
109     Завершает вызов без значения
112   Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
114     Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
115     Вызывает PropertyModule.UnregisterCustomClassLayout("FabSettings")
117   Вызывает FabAuthentication::Shutdown()
118   Вызывает FFabBrowser::Shutdown()
119   Вызывает FFabDownloadRequest::ShutdownBpsModule()
```

<a id="sym-404543"></a>

## IMPLEMENT_MODULE

Plugins/Fab/Source/Fab/Private/FabModule.cpp, строка 124 · prototype

```
IMPLEMENT_MODULE(FFabModule,Fab)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-404544"></a>

## UFabSettings::UFabSettings

Plugins/Fab/Source/Fab/Private/FabSettings.cpp, строка 12 · function

```
UFabSettings::UFabSettings()
```

AST · строки 12–24

```
14 Ветка препроцессора — #if WITH_EDITOR
15   Цикл — for (TFieldIterator<FProperty> It(GetClass()); It; ++It)
17     Объявляет — FProperty* Property = *It;
18     Если (Property && Property->GetMetaData(TEXT("DevOnly")).ToBool())
20       Вызывает Property->SetMetaData(TEXT("Category"), TEXT("HiddenProperties"))
```

<a id="sym-404545"></a>

## UFabSettings::PostEditChangeProperty

Plugins/Fab/Source/Fab/Private/FabSettings.cpp, строка 26 · function

```
void UFabSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 26–48

```
28 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
29 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
31   Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UFabSettings, CacheDirectoryPath))
33     Если (!FPaths::DirectoryExists(CacheDirectoryPath.Path) || FPaths::IsRelative(CacheDirectoryPath.Path))
35       Записывает в CacheDirectoryPath значение FDirectoryPath { FPlatformProcess::UserTempDir() / FString("FabLibrary") }
39   Вызывает SaveConfig()
41   Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UFabSettings, Environment))
43     Вызывает FabAuthentication::DeletePersistentAuth()
44     Вызывает FabAuthentication::Init()
45     Вызывает FFabBrowser::OpenURL()
```

<a id="sym-404546"></a>

## UFabSettings::GetUrlFromEnvironment

Plugins/Fab/Source/Fab/Private/FabSettings.cpp, строка 50 · function

```
FString UFabSettings::GetUrlFromEnvironment() const
```

AST · строки 50–63

```
52 Выбор ветви — switch (Environment)
54   Ветка default
56   Ветка EFabEnvironment::Prod
57     Возвращает TEXT("https://fab.com")
58   Ветка EFabEnvironment::Gamedev
59     Возвращает TEXT("https://fab.cceb.dev.use1a.on.epicgames.com")
60   Ветка EFabEnvironment::Local
61     Возвращает TEXT("https://local-fab.on.epicgames.com")
```

<a id="sym-404547"></a>

## UFabSettings::UFabSettings

Plugins/Fab/Source/Fab/Private/FabSettings.h, строка 48 · prototype

```
UFabSettings::UFabSettings()
```

[Разбор связанной реализации](symbols-0405.md#sym-404544)

<a id="sym-404548"></a>

## UFabSettings::PostEditChangeProperty

Plugins/Fab/Source/Fab/Private/FabSettings.h, строка 87 · prototype

```
void UFabSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0405.md#sym-404545)

<a id="sym-404549"></a>

## UFabSettings::GetUrlFromEnvironment

Plugins/Fab/Source/Fab/Private/FabSettings.h, строка 89 · prototype

```
FString UFabSettings::GetUrlFromEnvironment() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404546)

<a id="sym-404550"></a>

## FFabSettingsCustomization::MakeInstance

Plugins/Fab/Source/Fab/Private/FabSettingsCustomization.cpp, строка 20 · function

```
TSharedRef<IDetailCustomization> FFabSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFabSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FFabSettingsCustomization)
```

<a id="sym-404551"></a>

## FFabSettingsCustomization::CustomizeDetails

Plugins/Fab/Source/Fab/Private/FabSettingsCustomization.cpp, строка 25 · function

```
void FFabSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 25–120

```
27 Объявляет — IDetailCategoryBuilder& GeneralCategory = DetailBuilder.EditCategory("General");
31 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UFabSettings, CacheDirectorySize))
33 Ветка препроцессора — #if PLATFORM_MAC
35   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UFabSettings, ExperienceMode))
39 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UFabSettings, ExperienceMode))
41 Объявляет — TArray<TSharedRef<IPropertyHandle>> GeneralProperties;
42 Вызывает GeneralCategory.GetDefaultProperties(GeneralProperties)
43 Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : GeneralProperties)
46   Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UFabSettings, CacheDirectorySize) || PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UFabSettings, ExperienceMode))
49     Переходит к следующей итерации — continue;
53   Вызывает GeneralCategory.AddProperty(PropertyHandle)
56 Ветка препроцессора — #if !PLATFORM_MAC
58   Объявляет — const TSharedRef<IPropertyHandle> ExperienceModeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFabSettings, ExperienceMode));
60   Операция — GeneralCategory.AddCustomRow(FText::FromString("Experience mode")) .NameContent() [ ExperienceModeHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 0.f) [ ExperienceModeHandle->CreatePropertyValueWidget() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 8.f) [ SNew(STextBlock) .Text(FText::FromString( TEXT("Standard (default): Balanced plugin behavior. Supports docked and floating windows, with up to 4 open tabs.\n\n") TEXT("Performance: Optimized for handling a higher number of simultaneous tabs. Available in floating window mode only."))) .AutoWrapText(true) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ]
89 Объявляет — const TSharedRef<IPropertyHandle> CacheSizeStringHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFabSettings, CacheDirectorySize));
90 Операция — GeneralCategory.AddCustomRow(CacheSizeStringHandle->GetPropertyDisplayName()) .NameContent() [ CacheSizeStringHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) .MinDesiredWidth(1400.f) .HAlign(HAlign_Fill) [ SNew(SOverlay) .FlowDirectionPreference(EFlowDirectionPreference::LeftToRight) + SOverlay::Slot() .HAlign(HAlign_Left) [ SNew(SEditableTextBox) .Text_Static(&FFabAssetsCache::GetCacheSizeString) .IsReadOnly(true) ] + SOverlay::Slot() .HAlign(HAlign_Right) [ SNew(SButton).Text(FText::FromString("Clean Directory")) .OnClicked(FOnClicked::CreateRaw(this, &FFabSettingsCustomization::OnButtonClick)) ] ] ]
```

<a id="sym-404552"></a>

## FFabSettingsCustomization::OnButtonClick

Plugins/Fab/Source/Fab/Private/FabSettingsCustomization.cpp, строка 122 · function

```
FReply FFabSettingsCustomization::OnButtonClick()
```

AST · строки 122–126

```
124 Вызывает FFabAssetsCache::ClearCache()
125 Возвращает FReply::Handled()
```

<a id="sym-404553"></a>

## FFabSettingsCustomization::MakeInstance

Plugins/Fab/Source/Fab/Private/FabSettingsCustomization.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FFabSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0405.md#sym-404550)

<a id="sym-404554"></a>

## FFabSettingsCustomization::CustomizeDetails

Plugins/Fab/Source/Fab/Private/FabSettingsCustomization.h, строка 14 · prototype

```
void FFabSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0405.md#sym-404551)

<a id="sym-404555"></a>

## FFabSettingsCustomization::OnButtonClick

Plugins/Fab/Source/Fab/Private/FabSettingsCustomization.h, строка 17 · prototype

```
FReply FFabSettingsCustomization::OnButtonClick()
```

[Разбор связанной реализации](symbols-0405.md#sym-404552)

<a id="sym-404556"></a>

## SFabSettingsWindow::SLATE_BEGIN_ARGS

Plugins/Fab/Source/Fab/Private/FabSettingsWindow.h, строка 16 · function

```
SFabSettingsWindow::SLATE_BEGIN_ARGS(SFabSettingsWindow)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-404557"></a>

## SFabSettingsWindow::SLATE_ARGUMENT

Plugins/Fab/Source/Fab/Private/FabSettingsWindow.h, строка 20 · function

```
SFabSettingsWindow::SLATE_ARGUMENT(TSharedPtr<SWindow>,WidgetWindow)
```

Границы Ctags · строки 20–43

```
25 Записывает в Window значение InArgs._WidgetWindow
27 Объявляет — TSharedPtr<SBox> DetailsViewBox;
28 Операция — ChildSlot[SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(2)[SAssignNew(DetailsViewBox, SBox).MaxDesiredHeight(550.0f).MinDesiredWidth(550.0f)]]
30 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
31 Объявляет — FDetailsViewArgs DetailsViewArgs;
32 Записывает в DetailsViewArgs.bAllowSearch значение false
33 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
34 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
35 Вызывает DetailsViewBox->SetContent(DetailsView)
37 Если (FabPluginSettings == nullptr)
39   Записывает в FabPluginSettings значение GetMutableDefault<UFabSettings>()
42 Вызывает DetailsView->SetObject(FabPluginSettings, true)
```

<a id="sym-404558"></a>

## SFabSettingsWindow::SupportsKeyboardFocus

Plugins/Fab/Source/Fab/Private/FabSettingsWindow.h, строка 45 · function

```
bool SFabSettingsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-404559"></a>

## __anon29e3ce4a0111::ExceedsMaxJsonNestingDepth

Plugins/Fab/Source/Fab/Private/FabWebLog.cpp, строка 36 · function

```
bool __anon29e3ce4a0111::ExceedsMaxJsonNestingDepth(const FStringView Payload)
```

AST · строки 36–77

```
38 Объявляет — int32 Depth = 0;
39 Объявляет — bool bInString = false;
40 Цикл — for (int32 Index = 0; Index < Payload.Len(); ++Index)
42   Объявляет — const TCHAR Char = Payload[Index];
43   Если (bInString)
45     Если (Char == TEXT('\\'))
47       Операция — ++Index
49     Иначе
49       Если (Char == TEXT('"'))
51         Записывает в bInString значение false
53     Переходит к следующей итерации — continue;
56   Выбор ветви — switch (Char)
58     Ветка TEXT('"')
59       Записывает в bInString значение true
60       Выходит из ближайшего цикла или switch — break;
61     Ветка TEXT('{')
62     Ветка TEXT('[')
63       Если (++Depth > MaxJsonNestingDepth)
65         Возвращает true
67       Выходит из ближайшего цикла или switch — break;
68     Ветка TEXT('}')
69     Ветка TEXT(']')
70       Операция — --Depth
71       Выходит из ближайшего цикла или switch — break;
72     Ветка default
73       Выходит из ближайшего цикла или switch — break;
76 Возвращает false
```

<a id="sym-404560"></a>

## __anon29e3ce4a0111::Emit

Plugins/Fab/Source/Fab/Private/FabWebLog.cpp, строка 85 · function

```
void __anon29e3ce4a0111::Emit(const ELogVerbosity::Type Verbosity,const TCHAR * Text,const TCHAR * Suffix=TEXT (""))
```

AST · строки 85–103

```
88 Выбор ветви — switch (Verbosity)
90   Ветка ELogVerbosity::Error
91     Вызывает FAB_LOGF_ERROR("[Web] %ls%ls", Text, Suffix)
92     Выходит из ближайшего цикла или switch — break;
93   Ветка ELogVerbosity::Warning
94     Вызывает FAB_LOGF_WARNING("[Web] %ls%ls", Text, Suffix)
95     Выходит из ближайшего цикла или switch — break;
96   Ветка ELogVerbosity::Verbose
97     Вызывает FAB_LOGF_VERBOSE("[Web] %ls%ls", Text, Suffix)
98     Выходит из ближайшего цикла или switch — break;
99   Ветка default
100     Вызывает FAB_LOGF("[Web] %ls%ls", Text, Suffix)
101     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-404561"></a>

## __anon29e3ce4a0111::SanitizeForLog

Plugins/Fab/Source/Fab/Private/FabWebLog.cpp, строка 106 · function

```
FString __anon29e3ce4a0111::SanitizeForLog(const FStringView In)
```

AST · строки 106–126

```
108 Объявляет — FString Out;
109 Вызывает Out.Reserve(In.Len())
110 Перебор — for (const TCHAR Char : In)
112   Выбор ветви — switch (Char)
114     Ветка TEXT('\n')
115       Вызывает Out.Append(TEXT("\n      "))
116       Выходит из ближайшего цикла или switch — break;
117     Ветка TEXT('\r')
118       Выходит из ближайшего цикла или switch — break;
119     Ветка default
121       Вызывает Out.AppendChar(Char >= TEXT(' ') || Char == TEXT('\t') ? Char : TEXT(' '))
122       Выходит из ближайшего цикла или switch — break;
125 Возвращает Out
```

<a id="sym-404562"></a>

## __anon29e3ce4a0111::TruncateForLog

Plugins/Fab/Source/Fab/Private/FabWebLog.cpp, строка 128 · function

```
void __anon29e3ce4a0111::TruncateForLog(FString & Text)
```

AST · строки 128–139

```
130 Если (Text.Len() <= MaxLoggedChars)
132   Завершает вызов без значения
136 Объявляет — const int32 CutAt = StringConv::IsHighSurrogate(Text[MaxLoggedChars - 1]) ? MaxLoggedChars - 1 : MaxLoggedChars;
137 Вызывает Text.LeftInline(CutAt, EAllowShrinking::No)
138 Обновляет Text операцией += с TEXT("... (truncated)")
```

<a id="sym-404563"></a>

## __anon29e3ce4a0111::ToCompactJsonString

Plugins/Fab/Source/Fab/Private/FabWebLog.cpp, строка 141 · function

```
FString __anon29e3ce4a0111::ToCompactJsonString(const TSharedPtr<FJsonObject> & Object)
```

AST · строки 141–148

```
143 Объявляет — FString Out;
144 Объявляет — const TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Out);
146 Вызывает FJsonSerializer::Serialize(Object, Writer)
147 Возвращает Out
```

<a id="sym-404564"></a>

## __anon29e3ce4a0111::FormatPayload

Plugins/Fab/Source/Fab/Private/FabWebLog.cpp, строка 151 · function

```
FString __anon29e3ce4a0111::FormatPayload(const FString & Payload)
```

AST · строки 151–196

```
153 Если (Payload.Len() > MaxParsedPayloadChars || ExceedsMaxJsonNestingDepth(Payload))
156   Возвращает SanitizeForLog(FStringView(Payload).Left(MaxLoggedChars + 1))
159 Объявляет — TSharedPtr<FJsonObject> JsonObject;
160 Объявляет — const TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::CreateFromView(Payload);
162 Объявляет — FString Message;
163 Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid() || !JsonObject->TryGetStringField(TEXT("message"), Message))
166   Возвращает SanitizeForLog(Payload)
169 Объявляет — FString Result = SanitizeForLog(Message);
171 Объявляет — FString Url;
172 Если (JsonObject->TryGetStringField(TEXT("url"), Url) && !Url.IsEmpty())
174   Вызывает Result.Append(TEXT("\n  url: "))
175   Вызывает Result.Append(SanitizeForLog(Url))
180 Объявляет — const TSharedPtr<FJsonObject>* Context = nullptr;
181 Если (JsonObject->TryGetObjectField(TEXT("context"), Context) && Context && Context->IsValid())
183   Вызывает Result.Append(TEXT("\n  context: "))
184   Вызывает Result.Append(SanitizeForLog(ToCompactJsonString(*Context)))
188 Объявляет — FString Stack;
189 Если (JsonObject->TryGetStringField(TEXT("stack"), Stack) && !Stack.IsEmpty())
191   Вызывает Result.Append(TEXT("\n  stack: "))
192   Вызывает Result.Append(SanitizeForLog(Stack))
195 Возвращает Result
```

<a id="sym-404565"></a>

## FabWebLog::Log

Plugins/Fab/Source/Fab/Private/FabWebLog.cpp, строка 201 · function

```
void FabWebLog::Log(const ELogVerbosity::Type Verbosity,const FString & Payload)
```

AST · строки 201–244

```
203 Вызывает check(IsInGameThread())
205 Если (LogFab.IsSuppressed(Verbosity) || FStringView(Payload).TrimStartAndEnd().IsEmpty())
207   Завершает вызов без значения
212 Объявляет — const double Now = FPlatformTime::Seconds();
213 Объявляет — const bool bSameAsLast = Verbosity == LastVerbosity && Payload.Equals(LastPayload, ESearchCase::CaseSensitive);
215 Если (bSameAsLast && Now - LastLoggedAt < DuplicateWindowSeconds)
217   Операция — ++SuppressedCount
218   Завершает вызов без значения
223 Объявляет — FString Tally;
224 Если (SuppressedCount > 0)
226   Если (bSameAsLast)
228     Записывает в Tally значение FString::Printf(TEXT(" (+%d duplicate(s) suppressed)"), SuppressedCount)
230   Иначе
232     Вызывает Emit(LastVerbosity, *FString::Printf(TEXT("(+%d duplicate(s) of the previous message suppressed)"), SuppressedCount))
234   Записывает в SuppressedCount значение 0
237 Объявляет — FString Text = FormatPayload(Payload);
238 Вызывает TruncateForLog(Text)
239 Вызывает Emit(Verbosity, *Text, *Tally)
241 Записывает в LastPayload значение Payload
242 Записывает в LastVerbosity значение Verbosity
243 Записывает в LastLoggedAt значение Now
```

<a id="sym-404566"></a>

## FabWebLog::Log

Plugins/Fab/Source/Fab/Private/FabWebLog.h, строка 19 · prototype

```
void FabWebLog::Log(ELogVerbosity::Type Verbosity,const FString & Payload)
```

[Разбор связанной реализации](symbols-0405.md#sym-404565)

Комментарий исходника

```
Log a message the Fab web frontend reported through window.ue.fab.log*. Game thread only.

Payload is the frontend's captureError() JSON — { message, stack, url, context } — or any plain
string; anything that isn't that shape is logged as-is. Output is sanitized and capped at 8 KB.

Identical consecutive payloads inside a short window collapse into a count reported on the next
line for that payload. If a burst is the last thing logged, its trailing count is dropped.
```

<a id="sym-404567"></a>

## FFabWorkflowFactoryRegistry::RegisterFactory

Plugins/Fab/Source/Fab/Private/FabWorkflowFactoryRegistry.cpp, строка 7 · function

```
bool FFabWorkflowFactoryRegistry::RegisterFactory(const TSharedPtr<IFabWorkflowFactory> & InFactory)
```

AST · строки 7–22

```
9 Объявляет — const TArray<FString>& ImportAssetTypes = InFactory->GetImportAssetTypes();
10 Перебор — for (const FString& ImportAssetType : ImportAssetTypes)
12   Если (Factories.Contains(ImportAssetType))
14     Возвращает false
17 Перебор — for (const FString& ImportAssetType : ImportAssetTypes)
19   Вызывает Factories.Add(ImportAssetType, InFactory)
21 Возвращает true
```

<a id="sym-404568"></a>

## FFabWorkflowFactoryRegistry::UnregisterFactory

Plugins/Fab/Source/Fab/Private/FabWorkflowFactoryRegistry.cpp, строка 24 · function

```
void FFabWorkflowFactoryRegistry::UnregisterFactory(const TSharedPtr<IFabWorkflowFactory> & InFactory)
```

AST · строки 24–30

```
26 Перебор — for (const FString& ImportAssetType : InFactory->GetImportAssetTypes())
28   Вызывает Factories.Remove(ImportAssetType)
```

<a id="sym-404569"></a>

## FFabWorkflowFactoryRegistry::GetFactory

Plugins/Fab/Source/Fab/Private/FabWorkflowFactoryRegistry.cpp, строка 32 · function

```
const TSharedPtr<IFabWorkflowFactory> & FFabWorkflowFactoryRegistry::GetFactory(const FString & ImportType)
```

Границы Ctags · строки 32–44

```
34 Если (TSharedPtr<IFabWorkflowFactory>* Factory = Factories.Find(ImportType))
36   Если ((*Factory)->CanImportAssetType(ImportType))
38     Возвращает *Factory
42 Объявляет — static TSharedPtr<IFabWorkflowFactory> NullFactory{nullptr};
43 Возвращает NullFactory
```

<a id="sym-404570"></a>

## FFabWorkflowFactoryRegistry::IsAssetTypeRegistered

Plugins/Fab/Source/Fab/Private/FabWorkflowFactoryRegistry.cpp, строка 46 · function

```
bool FFabWorkflowFactoryRegistry::IsAssetTypeRegistered(const FString & AssetType)
```

Возвращает результат Factories.Contains с аргументами AssetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Factories.Contains(AssetType)
```

<a id="sym-404571"></a>

## UFabPlaceholderSpawner::UFabPlaceholderSpawner

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 27 · function

```
UFabPlaceholderSpawner::UFabPlaceholderSpawner(const FObjectInitializer & Initializer)
```

AST · строки 27–33

```
28 Инициализирует — : Super(Initializer)
30 Записывает в DisplayName значение FText::FromString("Fab Placeholder Factory")
31 Записывает в NewActorClass значение AActor::StaticClass()
32 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-404572"></a>

## UFabStaticMeshPlaceholderSpawner::UFabStaticMeshPlaceholderSpawner

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 35 · function

```
UFabStaticMeshPlaceholderSpawner::UFabStaticMeshPlaceholderSpawner(const FObjectInitializer & Initializer)
```

AST · строки 35–41

```
36 Инициализирует — : Super(Initializer)
38 Записывает в DisplayName значение FText::FromString("Fab Static Mesh Placeholder Factory")
39 Записывает в NewActorClass значение AStaticMeshActor::StaticClass()
40 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-404573"></a>

## UFabStaticMeshPlaceholderSpawner::CanCreateActorFrom

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 43 · function

```
bool UFabStaticMeshPlaceholderSpawner::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 43–51

```
45 Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(UStaticMesh::StaticClass()))
47   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "InvalidFabStaticMesh", "A Static Mesh should be supplied.")
48   Возвращает false
50 Возвращает true
```

<a id="sym-404574"></a>

## UFabStaticMeshPlaceholderSpawner::PostSpawnActor

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 53 · function

```
void UFabStaticMeshPlaceholderSpawner::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 53–67

```
55 Вызывает Super::PostSpawnActor(Asset, NewActor)
57 Объявляет — const AStaticMeshActor* StaticMeshActor = Cast<AStaticMeshActor>(NewActor);
58 Объявляет — UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent();
59 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(Asset);
61 Вызывает StaticMeshComponent->UnregisterComponent()
62 Вызывает StaticMeshComponent->SetStaticMesh(StaticMesh)
63 Если (StaticMesh->GetRenderData())
64   Записывает в StaticMeshComponent->StaticMeshDerivedDataKey значение StaticMesh->GetRenderData()->DerivedDataKey
65 Вызывает StaticMeshComponent->RegisterComponent()
66 Вызывает this->OnActorSpawn().ExecuteIfBound(NewActor)
```

<a id="sym-404575"></a>

## UFabStaticMeshPlaceholderSpawner::GetAssetFromActorInstance

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 69 · function

```
UObject * UFabStaticMeshPlaceholderSpawner::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 69–75

```
71 Вызывает check(Instance->IsA(NewActorClass))
72 Объявляет — const AStaticMeshActor* StaticMeshActor = CastChecked<AStaticMeshActor>(Instance);
73 Вызывает check(StaticMeshActor->GetStaticMeshComponent())
74 Возвращает StaticMeshActor->GetStaticMeshComponent()->GetStaticMesh()
```

<a id="sym-404576"></a>

## UFabSkeletalMeshPlaceholderSpawner::UFabSkeletalMeshPlaceholderSpawner

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 77 · function

```
UFabSkeletalMeshPlaceholderSpawner::UFabSkeletalMeshPlaceholderSpawner(const FObjectInitializer & Initializer)
```

AST · строки 77–83

```
78 Инициализирует — : Super(Initializer)
80 Записывает в DisplayName значение FText::FromString("Fab Skeletal Mesh Placeholder Factory")
81 Записывает в NewActorClass значение ASkeletalMeshActor::StaticClass()
82 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-404577"></a>

## UFabSkeletalMeshPlaceholderSpawner::CanCreateActorFrom

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 85 · function

```
bool UFabSkeletalMeshPlaceholderSpawner::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 85–93

```
87 Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(USkeletalMesh::StaticClass()))
89   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "InvalidFabSkeletalMesh", "A Skeletal Mesh should be supplied.")
90   Возвращает false
92 Возвращает true
```

<a id="sym-404578"></a>

## UFabSkeletalMeshPlaceholderSpawner::PostSpawnActor

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 95 · function

```
void UFabSkeletalMeshPlaceholderSpawner::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 95–110

```
97 Вызывает Super::PostSpawnActor(Asset, NewActor)
99 Объявляет — ASkeletalMeshActor* SkeletalMeshActor = Cast<ASkeletalMeshActor>(NewActor);
100 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = SkeletalMeshActor->GetSkeletalMeshComponent();
101 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Asset);
103 Вызывает SkeletalMeshComponent->UnregisterComponent()
104 Вызывает SkeletalMeshComponent->SetSkeletalMesh(SkeletalMesh)
105 Если (SkeletalMeshActor->GetWorld()->IsGameWorld())
106   Записывает в SkeletalMeshActor->ReplicatedMesh значение SkeletalMesh
107 Вызывает SkeletalMeshComponent->RegisterComponent()
109 Вызывает this->OnActorSpawn().ExecuteIfBound(NewActor)
```

<a id="sym-404579"></a>

## UFabSkeletalMeshPlaceholderSpawner::GetAssetFromActorInstance

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 112 · function

```
UObject * UFabSkeletalMeshPlaceholderSpawner::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 112–118

```
114 Вызывает check(Instance->IsA(NewActorClass))
115 Объявляет — const ASkeletalMeshActor* SkeletalMeshActor = CastChecked<ASkeletalMeshActor>(Instance);
116 Вызывает check(SkeletalMeshActor->GetSkeletalMeshComponent())
117 Возвращает SkeletalMeshActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset()
```

<a id="sym-404580"></a>

## UFabDecalPlaceholderSpawner::UFabDecalPlaceholderSpawner

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 120 · function

```
UFabDecalPlaceholderSpawner::UFabDecalPlaceholderSpawner(const FObjectInitializer & Initializer)
```

AST · строки 120–126

```
121 Инициализирует — : Super(Initializer)
123 Записывает в DisplayName значение FText::FromString("Fab Decal Placeholder Factory")
124 Записывает в NewActorClass значение ADecalActor::StaticClass()
125 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-404581"></a>

## UFabDecalPlaceholderSpawner::CanCreateActorFrom

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 128 · function

```
bool UFabDecalPlaceholderSpawner::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 128–144

```
130 Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(UMaterialInstanceConstant::StaticClass()))
132   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "InvalidFabMaterialInstance", "A Material Instance Constant should be supplied.")
133   Возвращает false
135 Если (FString TagValue; AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(UMaterialInstanceConstant, Parent), TagValue))
137   Если (!TagValue.Contains("M_MS_Decal", ESearchCase::CaseSensitive, ESearchDir::FromEnd))
139     Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "InvalidFabDecalMaterialInstance", "A Fab Deferred Decal Material Instance Constant should be supplied.")
140     Возвращает false
143 Возвращает true
```

<a id="sym-404582"></a>

## UFabDecalPlaceholderSpawner::PostSpawnActor

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 146 · function

```
void UFabDecalPlaceholderSpawner::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 146–164

```
148 Вызывает Super::PostSpawnActor(Asset, NewActor)
149 Если (!Asset->IsA<UMaterialInstanceConstant>())
151   Завершает вызов без значения
154 Если (const ADecalActor* DecalActor = Cast<ADecalActor>(NewActor))
156   Объявляет — UDecalComponent* DecalComponent = DecalActor->GetDecal();
157   Объявляет — UMaterialInstanceConstant* Decal = Cast<UMaterialInstanceConstant>(Asset);
159   Вызывает DecalComponent->UnregisterComponent()
160   Вызывает DecalComponent->SetDecalMaterial(Decal)
161   Вызывает DecalComponent->RegisterComponent()
162   Вызывает this->OnActorSpawn().ExecuteIfBound(NewActor)
```

<a id="sym-404583"></a>

## UFabDecalPlaceholderSpawner::GetAssetFromActorInstance

Plugins/Fab/Source/Fab/Private/Importers/ActorSpawner.cpp, строка 166 · function

```
UObject * UFabDecalPlaceholderSpawner::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 166–172

```
168 Вызывает check(Instance->IsA(NewActorClass))
169 Объявляет — const ADecalActor* DecalActor = CastChecked<ADecalActor>(Instance);
170 Вызывает check(DecalActor->GetDecal())
171 Возвращает DecalActor->GetDecal()->GetDecalMaterial()
```

<a id="sym-404584"></a>

## BpiLib::FManifestStorage::FManifestStorage

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 42 · prototype

```
BpiLib::FManifestStorage::FManifestStorage(const BpiLibHelpers::FBpiLibHelper & InLibRef,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-0405.md#sym-404676)

<a id="sym-404585"></a>

## BpiLib::FManifestStorage::~FManifestStorage

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 43 · prototype

```
BpiLib::FManifestStorage::~FManifestStorage()
```

[Разбор связанной реализации](symbols-0405.md#sym-404677)

<a id="sym-404586"></a>

## BpiLib::FManifestStorage::operator ->

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 45 · function

```
IBuildManifestPtr BpiLib::FManifestStorage::operator ->() const
```

AST · строки 45–45

```
45 Возвращает *ManifestPtr
```

<a id="sym-404587"></a>

## BpiLib::FManifestStorage::GetManifestPtr

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 46 · function

```
IBuildManifestPtr * BpiLib::FManifestStorage::GetManifestPtr() const
```

AST · строки 46–46

```
46 Возвращает ManifestPtr
```

<a id="sym-404588"></a>

## BpiLib::FManifestStorage::IsValid

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 48 · function

```
bool BpiLib::FManifestStorage::IsValid() const
```

Результат определяет оператор != для левого операнда ManifestPtr и правого операнда nullptr.

AST · строки 48–48

```
48 Возвращает ManifestPtr != nullptr
```

<a id="sym-404589"></a>

## BpiLib::FManifestStorage::SaveToFile

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 50 · prototype

```
bool BpiLib::FManifestStorage::SaveToFile(const FString & Filename) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404678)

<a id="sym-404590"></a>

## BpiLib::FManifestStorage::GetBuildFileList

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 52 · prototype

```
TArray<FString> BpiLib::FManifestStorage::GetBuildFileList() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404679)

<a id="sym-404591"></a>

## BpiLib::FManifestStorage::GetCustomStringField

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 53 · prototype

```
FString BpiLib::FManifestStorage::GetCustomStringField(const FString & Name) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404680)

<a id="sym-404592"></a>

## BpiLib::FManifestStorage::GetAppName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 54 · prototype

```
FString BpiLib::FManifestStorage::GetAppName() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404684)

<a id="sym-404593"></a>

## BpiLib::FManifestStorage::SetCustomField

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 56 · prototype

```
void BpiLib::FManifestStorage::SetCustomField(const FString & FieldName,const FString & Value) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404681)

<a id="sym-404594"></a>

## BpiLib::FManifestStorage::SetCustomField

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 57 · prototype

```
void BpiLib::FManifestStorage::SetCustomField(const FString & FieldName,const double & Value) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404682)

<a id="sym-404595"></a>

## BpiLib::FManifestStorage::SetCustomField

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 58 · prototype

```
void BpiLib::FManifestStorage::SetCustomField(const FString & FieldName,const int64 & Value) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404683)

<a id="sym-404596"></a>

## BpiLib::IBpiLib::~IBpiLib

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 68 · prototype

```
BpiLib::IBpiLib::~IBpiLib()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-404597"></a>

## BpiLib::IBpiLib::IsValid

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 69 · prototype

```
bool BpiLib::IBpiLib::IsValid() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404598"></a>

## BpiLib::IBpiLib::CreateInstaller

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 70 · prototype

```
IBuildInstallerRef BpiLib::IBpiLib::CreateInstaller(FManifestStorage & ManifestStorage,const BuildPatchServices::FBuildInstallerConfiguration & Configuration,FBuildPatchInstallerDelegate CompleteDelegate) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404599"></a>

## BpiLib::IBpiLib::CancelInstall

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 71 · prototype

```
void BpiLib::IBpiLib::CancelInstall(const IBuildInstallerRef & Installer) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404600"></a>

## BpiLib::IBpiLib::MakeManifestFromData

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 72 · prototype

```
FManifestStorage BpiLib::IBpiLib::MakeManifestFromData(const TArray<uint8> & Data) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404601"></a>

## BpiLib::IBpiLib::Tick

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 73 · prototype

```
bool BpiLib::IBpiLib::Tick(float)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404602"></a>

## BpiLib::IBpiLib::GetBuildStats

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 74 · prototype

```
FBuildInstallStats BpiLib::IBpiLib::GetBuildStats(const IBuildInstallerRef & Installer) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404603"></a>

## BpiLib::IBpiLib::GetTotalDownloaded

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 75 · prototype

```
int64 BpiLib::IBpiLib::GetTotalDownloaded(const IBuildInstallerRef & Installer) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404604"></a>

## BpiLib::IBpiLib::GetState

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 76 · prototype

```
int64 BpiLib::IBpiLib::GetState(const IBuildInstallerRef & Installer) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404605"></a>

## BpiLib::IBpiLib::GetUpdateProgress

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 77 · prototype

```
float BpiLib::IBpiLib::GetUpdateProgress(const IBuildInstallerRef & Installer) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404606"></a>

## BpiLib::IBpiLib::GetDownloadSpeed

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 78 · prototype

```
double BpiLib::IBpiLib::GetDownloadSpeed(const IBuildInstallerRef & Installer) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404607"></a>

## BpiLib::IBpiLib::GetTotalDownloadRequired

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 79 · prototype

```
int64 BpiLib::IBpiLib::GetTotalDownloadRequired(const IBuildInstallerRef & Installer) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-404608"></a>

## BpiLib::FBpiLibHelperFactory::Create

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 85 · prototype

```
TUniquePtr<IBpiLib> BpiLib::FBpiLibHelperFactory::Create(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0405.md#sym-404675)

<a id="sym-404609"></a>

## BpiLib::FBpiBuildInstallerConfiguration::Create

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 109 · function

```
FBpiBuildInstallerConfiguration BpiLib::FBpiBuildInstallerConfiguration::Create(const BuildPatchServices::FBuildInstallerConfiguration & InCfg)
```

AST · строки 109–136

```
111 Объявляет — FBpiBuildInstallerConfiguration Out;
113 Записывает в Out.InstallDirectory значение InCfg.InstallDirectory.IsEmpty() ? nullptr : GetData(InCfg.InstallDirectory)
114 Записывает в Out.StagingDirectory значение InCfg.StagingDirectory.IsEmpty() ? nullptr : GetData(InCfg.StagingDirectory)
115 Записывает в Out.BackupDirectory значение InCfg.BackupDirectory.IsEmpty() ? nullptr : GetData(InCfg.BackupDirectory)
117 Вызывает ensure(InCfg.CloudDirectories.Num() < FBpiBuildInstallerConfiguration::MaxCloudDirs)
118 Записывает в Out.CloudDirectoriesNum значение InCfg.CloudDirectories.Num()
119 Цикл — for (int32 i = 0; i < Out.CloudDirectoriesNum; i++)
121   Записывает в Out.CloudDirectories[i] значение GetData(InCfg.CloudDirectories[i])
124 Записывает в Out.InstallMode значение int32(InCfg.InstallMode)
125 Записывает в Out.VerifyMode значение int32(InCfg.VerifyMode)
126 Записывает в Out.DeltaPolicy значение int32(InCfg.DeltaPolicy)
128 Записывает в Out.bRunRequiredPrereqs значение InCfg.bRunRequiredPrereqs
130 Записывает в Out.bAllowConcurrentExecution значение InCfg.bAllowConcurrentExecution
135 Возвращает Out
```

<a id="sym-404610"></a>

## BpiLib::BpiLibHelpers::ImportFunction

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 209 · function

```
FuncType BpiLib::BpiLibHelpers::ImportFunction(const FString & Name,void * DllHandle)
```

AST · строки 209–219

```
211 Если (DllHandle != nullptr)
213   Если (auto* Func = (FuncType)FPlatformProcess::GetDllExport(DllHandle, *Name))
215     Возвращает Func
218 Возвращает nullptr
```

<a id="sym-404611"></a>

## BpiLib::BpiLibHelpers::TExportedFunc::TExportedFunc

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 225 · function

```
BpiLib::BpiLibHelpers::TExportedFunc::TExportedFunc(void * DllHandle)
```

AST · строки 225–229

```
226 Инициализирует — : Ptr(ImportFunction<typename TTraits::FFuncType>(TTraits::GetName(), DllHandle))
228 Вызывает ensure(Ptr != nullptr)
```

<a id="sym-404612"></a>

## BpiLib::BpiLibHelpers::TExportedFunc::IsValid

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 231 · function

```
bool BpiLib::BpiLibHelpers::TExportedFunc::IsValid() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

AST · строки 231–231

```
231 Возвращает Ptr != nullptr
```

<a id="sym-404613"></a>

## BpiLib::BpiLibHelpers::TExportedFunc::operator ()

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 234 · function

```
auto BpiLib::BpiLibHelpers::TExportedFunc::operator ()(ArgsType &&...Args) const
```

AST · строки 234–237

```
236 Возвращает (*Ptr)(Forward<ArgsType>(Args)...)
```

<a id="sym-404614"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FInit::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 247 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FInit::GetName()
```

AST · строки 247–254

```
249 Ветка препроцессора — #if PLATFORM_WINDOWS
250   Возвращает TEXT("?Init@Helpers@@YAHPEB_W@Z")
251   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
252     Возвращает TEXT("_ZN7Helpers4InitEPKDs")
```

<a id="sym-404615"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FShutdown::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 260 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FShutdown::GetName()
```

AST · строки 260–267

```
262 Ветка препроцессора — #if PLATFORM_WINDOWS
263   Возвращает TEXT("?Shutdown@Helpers@@YAXXZ")
264   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
265     Возвращает TEXT("_ZN7Helpers8ShutdownEv")
```

<a id="sym-404616"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FTick::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 273 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FTick::GetName()
```

AST · строки 273–280

```
275 Ветка препроцессора — #if PLATFORM_WINDOWS
276   Возвращает TEXT("?Tick@Helpers@@YA_NM@Z")
277   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
278     Возвращает TEXT("_ZN7Helpers4TickEf")
```

<a id="sym-404617"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FFree::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 286 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FFree::GetName()
```

AST · строки 286–293

```
288 Ветка препроцессора — #if PLATFORM_WINDOWS
289   Возвращает TEXT("?Free@Helpers@@YAXPEAX@Z")
290   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
291     Возвращает TEXT("_ZN7Helpers4FreeEPv")
```

<a id="sym-404618"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FFreeArray::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 299 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FFreeArray::GetName()
```

AST · строки 299–306

```
301 Ветка препроцессора — #if PLATFORM_WINDOWS
302   Возвращает TEXT("?FreeArray@Helpers@@YAXPEAPEAXH@Z")
303   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
304     Возвращает TEXT("_ZN7Helpers9FreeArrayEPPvi")
```

<a id="sym-404619"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FCreateMakeInstall::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 316 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FCreateMakeInstall::GetName()
```

AST · строки 316–324

```
318 Ветка препроцессора — #if PLATFORM_WINDOWS
319   Возвращает TEXT("?CreateMakeInstall@Helpers@@YA?AV?$TSharedRef@VIBuildInstaller@@$00@@PEAV?$TSharedPtr@VIBuildManifest@@$00@@PEBUFBpiBuildInstallerConfiguration@1@PEBXP6AXAEBV2@2@Z@Z")
320   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
321     Возвращает TEXT("_ZN7Helpers17CreateMakeInstallEP10TSharedPtrI14IBuildManifestL7ESPMode1EEPKNS_31FBpiBuildInstallerConfigurationEPKvPFvRK10TSharedRefI15IBuildInstallerLS2_1EES9_E")
```

<a id="sym-404620"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FCancelInstall::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 330 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FCancelInstall::GetName()
```

AST · строки 330–337

```
332 Ветка препроцессора — #if PLATFORM_WINDOWS
333   Возвращает TEXT("?CancelInstall@Helpers@@YAXPEAVIBuildInstaller@@@Z")
334   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
335     Возвращает TEXT("_ZN7Helpers13CancelInstallEP15IBuildInstaller")
```

<a id="sym-404621"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FMakeManifestFromData::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 343 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FMakeManifestFromData::GetName()
```

AST · строки 343–350

```
345 Ветка препроцессора — #if PLATFORM_WINDOWS
346   Возвращает TEXT("?MakeManifestFromData@Helpers@@YAPEAV?$TSharedPtr@VIBuildManifest@@$00@@PEBEH@Z")
347   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
348     Возвращает TEXT("_ZN7Helpers20MakeManifestFromDataEPKhi")
```

<a id="sym-404622"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FDeleteManifest::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 356 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FDeleteManifest::GetName()
```

AST · строки 356–363

```
358 Ветка препроцессора — #if PLATFORM_WINDOWS
359   Возвращает TEXT("?DeleteManifest@Helpers@@YAXPEAV?$TSharedPtr@VIBuildManifest@@$00@@@Z")
360   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
361     Возвращает TEXT("_ZN7Helpers14DeleteManifestEP10TSharedPtrI14IBuildManifestL7ESPMode1EE")
```

<a id="sym-404623"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FSaveManifestToFile::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 369 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FSaveManifestToFile::GetName()
```

AST · строки 369–376

```
371 Ветка препроцессора — #if PLATFORM_WINDOWS
372   Возвращает TEXT("?SaveManifestToFile@Helpers@@YA_NPEAV?$TSharedPtr@VIBuildManifest@@$00@@PEB_W@Z")
373   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
374     Возвращает TEXT("_ZN7Helpers18SaveManifestToFileEP10TSharedPtrI14IBuildManifestL7ESPMode1EEPKDs")
```

<a id="sym-404624"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FGetBuildFileList::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 382 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FGetBuildFileList::GetName()
```

AST · строки 382–389

```
384 Ветка препроцессора — #if PLATFORM_WINDOWS
385   Возвращает TEXT("?GetBuildFileList@Helpers@@YAPEAPEA_WPEAV?$TSharedPtr@VIBuildManifest@@$00@@PEAH@Z")
386   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
387     Возвращает TEXT("_ZN7Helpers16GetBuildFileListEP10TSharedPtrI14IBuildManifestL7ESPMode1EEPi")
```

<a id="sym-404625"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FGetCustomStringField::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 395 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FGetCustomStringField::GetName()
```

AST · строки 395–402

```
397 Ветка препроцессора — #if PLATFORM_WINDOWS
398   Возвращает TEXT("?GetCustomStringField@Helpers@@YAPEA_WPEAV?$TSharedPtr@VIBuildManifest@@$00@@PEB_W@Z")
399   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
400     Возвращает TEXT("_ZN7Helpers20GetCustomStringFieldEP10TSharedPtrI14IBuildManifestL7ESPMode1EEPKDs")
```

<a id="sym-404626"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FSetCustomStringField::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 408 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FSetCustomStringField::GetName()
```

AST · строки 408–415

```
410 Ветка препроцессора — #if PLATFORM_WINDOWS
411   Возвращает TEXT("?SetCustomStringField@Helpers@@YAXPEAV?$TSharedPtr@VIBuildManifest@@$00@@PEB_W1@Z")
412   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
413     Возвращает TEXT("_ZN7Helpers20SetCustomStringFieldEP10TSharedPtrI14IBuildManifestL7ESPMode1EEPKDsS6_")
```

<a id="sym-404627"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FSetCustomDoubleField::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 421 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FSetCustomDoubleField::GetName()
```

AST · строки 421–428

```
423 Ветка препроцессора — #if PLATFORM_WINDOWS
424   Возвращает TEXT("?SetCustomDoubleField@Helpers@@YAXPEAV?$TSharedPtr@VIBuildManifest@@$00@@PEB_WN@Z")
425   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
426     Возвращает TEXT("_ZN7Helpers20SetCustomDoubleFieldEP10TSharedPtrI14IBuildManifestL7ESPMode1EEPKDsd")
```

<a id="sym-404628"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FSetCustomIntField::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 434 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FSetCustomIntField::GetName()
```

AST · строки 434–441

```
436 Ветка препроцессора — #if PLATFORM_WINDOWS
437   Возвращает TEXT("?SetCustomIntField@Helpers@@YAXPEAV?$TSharedPtr@VIBuildManifest@@$00@@PEB_W_J@Z")
438   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
439     Возвращает TEXT("_ZN7Helpers17SetCustomIntFieldEP10TSharedPtrI14IBuildManifestL7ESPMode1EEPKDsx")
```

<a id="sym-404629"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FGetAppName::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 447 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FGetAppName::GetName()
```

AST · строки 447–454

```
449 Ветка препроцессора — #if PLATFORM_WINDOWS
450   Возвращает TEXT("?GetAppName@Helpers@@YAPEA_WPEAV?$TSharedPtr@VIBuildManifest@@$00@@@Z")
451   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
452     Возвращает TEXT("_ZN7Helpers10GetAppNameEP10TSharedPtrI14IBuildManifestL7ESPMode1EE")
```

<a id="sym-404630"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FGetBuildStats::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 460 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FGetBuildStats::GetName()
```

AST · строки 460–467

```
462 Ветка препроцессора — #if PLATFORM_WINDOWS
463   Возвращает TEXT("?GetBuildStats@Helpers@@YAPEAUFBpiBuildInstallStats@1@PEAVIBuildInstaller@@@Z")
464   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
465     Возвращает TEXT("_ZN7Helpers13GetBuildStatsEP15IBuildInstaller")
```

<a id="sym-404631"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FGetTotalDownloaded::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 473 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FGetTotalDownloaded::GetName()
```

AST · строки 473–480

```
475 Ветка препроцессора — #if PLATFORM_WINDOWS
476   Возвращает TEXT("?GetTotalDownloaded@Helpers@@YA_JPEAVIBuildInstaller@@@Z")
477   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
478     Возвращает TEXT("_ZN7Helpers18GetTotalDownloadedEP15IBuildInstaller")
```

<a id="sym-404632"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FGetState::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 486 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FGetState::GetName()
```

AST · строки 486–493

```
488 Ветка препроцессора — #if PLATFORM_WINDOWS
489   Возвращает TEXT("?GetState@Helpers@@YA_JPEAVIBuildInstaller@@@Z")
490   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
491     Возвращает TEXT("_ZN7Helpers8GetStateEP15IBuildInstaller")
```

<a id="sym-404633"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FGetUpdateProgress::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 499 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FGetUpdateProgress::GetName()
```

AST · строки 499–506

```
501 Ветка препроцессора — #if PLATFORM_WINDOWS
502   Возвращает TEXT("?GetUpdateProgress@Helpers@@YAMPEAVIBuildInstaller@@@Z")
503   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
504     Возвращает TEXT("_ZN7Helpers17GetUpdateProgressEP15IBuildInstaller")
```

<a id="sym-404634"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FGetDownloadSpeed::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 512 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FGetDownloadSpeed::GetName()
```

AST · строки 512–519

```
514 Ветка препроцессора — #if PLATFORM_WINDOWS
515   Возвращает TEXT("?GetDownloadSpeed@Helpers@@YANPEAVIBuildInstaller@@@Z")
516   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
517     Возвращает TEXT("_ZN7Helpers16GetDownloadSpeedEP15IBuildInstaller")
```

<a id="sym-404635"></a>

## BpiLib::BpiLibHelpers::FuncTraits::FGetTotalDownloadRequired::GetName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 525 · function

```
const TCHAR * BpiLib::BpiLibHelpers::FuncTraits::FGetTotalDownloadRequired::GetName()
```

AST · строки 525–532

```
527 Ветка препроцессора — #if PLATFORM_WINDOWS
528   Возвращает TEXT("?GetTotalDownloadRequired@Helpers@@YA_JPEAVIBuildInstaller@@@Z")
529   Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
530     Возвращает TEXT("_ZN7Helpers24GetTotalDownloadRequiredEP15IBuildInstaller")
```

<a id="sym-404636"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::FCallbackStorage::FCallbackStorage

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 540 · function

```
BpiLib::BpiLibHelpers::FBpiLibHelper::FCallbackStorage::FCallbackStorage(FBuildPatchInstallerDelegate && InCompleteDelegate)
```

AST · строки 540–541

```
540 Инициализирует — : CompleteDelegate(MoveTemp(InCompleteDelegate))
541 Пустое тело функции.
```

<a id="sym-404637"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::FBpiLibHelper

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 546 · function

```
BpiLib::BpiLibHelpers::FBpiLibHelper::FBpiLibHelper(void * InDllHandle)
```

AST · строки 546–554

```
547 Инициализирует — : DllHandle(InDllHandle)
549 Вызывает ensure(DllHandle != nullptr)
550 Если (FuncFInit.IsValid())
552   Записывает в bIsInited значение FuncFInit(FCommandLine::Get()) == 0
```

<a id="sym-404638"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::~FBpiLibHelper

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 556 · function

```
BpiLib::BpiLibHelpers::FBpiLibHelper::~FBpiLibHelper()
```

AST · строки 556–563

```
558 Если (FuncFShutdown.IsValid())
560   Вызывает FuncFShutdown()
562 Вызывает FPlatformProcess::FreeDllHandle(DllHandle)
```

<a id="sym-404639"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::IsValid

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 565 · function

```
bool BpiLib::BpiLibHelpers::FBpiLibHelper::IsValid() const
```

AST · строки 565–565

```
565 Возвращает bIsInited
```

<a id="sym-404640"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::CreateInstaller

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 567 · function

```
IBuildInstallerRef BpiLib::BpiLibHelpers::FBpiLibHelper::CreateInstaller(FManifestStorage & ManifestStorage,const BuildPatchServices::FBuildInstallerConfiguration & Configuration,FBuildPatchInstallerDelegate InCompleteDelegate) const
```

AST · строки 567–586

```
572 Объявляет — FCallbackStorage* CbStorage = new FCallbackStorage(MoveTemp(InCompleteDelegate));
573 Объявляет — FBpiBuildInstallerConfiguration LibCfg = FBpiBuildInstallerConfiguration::Create(Configuration);
574 Возвращает FuncFCreateMakeInstall(ManifestStorage.GetManifestPtr(), &LibCfg, CbStorage, [](const IBuildInstallerRef& Installer, const void* UserPtr) { if (UserPtr) { const FCallbackStorage* ExtCbStorage = static_cast<const FCallbackStorage*>(UserPtr); ExtCbStorage->CompleteDelegate.ExecuteIfBound(Installer); delete ExtCbStorage; } } )
```

<a id="sym-404641"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::CreateInstaller::__anon1f378adf0102

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 577 · function

```
BpiLib::BpiLibHelpers::FBpiLibHelper::CreateInstaller::__anon1f378adf0102(const IBuildInstallerRef& Installer, const void* UserPtr)
```

Лямбда AST · строки 577–584

```
577 Захват лямбды — []
578 Если (UserPtr)
580   Объявляет — const FCallbackStorage* ExtCbStorage = static_cast<const FCallbackStorage*>(UserPtr);
581   Вызывает ExtCbStorage->CompleteDelegate.ExecuteIfBound(Installer)
582   Операция — delete ExtCbStorage
```

<a id="sym-404642"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::MakeManifestFromData

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 588 · function

```
FManifestStorage BpiLib::BpiLibHelpers::FBpiLibHelper::MakeManifestFromData(const TArray<uint8> & Data) const
```

Возвращает результат FManifestStorage с аргументами *this, Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает FManifestStorage(*this, Data)
```

<a id="sym-404643"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::Tick

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 593 · function

```
bool BpiLib::BpiLibHelpers::FBpiLibHelper::Tick(float Delta)
```

Возвращает результат FuncFTick с аргументами Delta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–593

```
593 Возвращает FuncFTick(Delta)
```

<a id="sym-404644"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::GetBuildStats

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 595 · function

```
FBuildInstallStats BpiLib::BpiLibHelpers::FBpiLibHelper::GetBuildStats(const IBuildInstallerRef & Installer) const
```

AST · строки 595–670

```
597 Объявляет — FBuildInstallStats Out;
598 Объявляет — FBpiBuildInstallStats* InStats = FuncFGetBuildStats(&Installer.Get());
600 Операция — #define COPY(__x__) Out.__x__ = InStats->__x__
602 Вызывает COPY(NumFilesInBuild)
603 Вызывает COPY(NumFilesOutdated)
604 Вызывает COPY(NumFilesToRemove)
605 Вызывает COPY(NumChunksRequired)
606 Вызывает COPY(ChunksQueuedForDownload)
607 Вызывает COPY(ChunksLocallyAvailable)
608 Вызывает COPY(ChunksInChunkDbs)
609 Вызывает COPY(NumChunksDownloaded)
610 Вызывает COPY(NumChunksRecycled)
611 Вызывает COPY(NumChunksReadFromChunkDbs)
612 Вызывает COPY(NumFailedDownloads)
613 Вызывает COPY(NumBadDownloads)
614 Вызывает COPY(NumAbortedDownloads)
615 Вызывает COPY(NumRecycleFailures)
616 Вызывает COPY(NumDriveStoreChunkLoads)
617 Вызывает COPY(NumDriveStoreLoadFailures)
618 Вызывает COPY(NumChunkDbChunksFailed)
619 Вызывает COPY(TotalDownloadedData)
620 Вызывает COPY(ActiveRequestCountPeak)
621 Вызывает COPY(AverageDownloadSpeed)
622 Вызывает COPY(PeakDownloadSpeed)
623 Вызывает COPY(FinalDownloadSpeed)
624 Вызывает COPY(TheoreticalDownloadTime)
625 Вызывает COPY(TotalReadData)
626 Вызывает COPY(AverageDiskReadSpeed)
627 Вызывает COPY(PeakDiskReadSpeed)
628 Вызывает COPY(TotalWrittenData)
629 Вызывает COPY(AverageDiskWriteSpeed)
630 Вызывает COPY(PeakDiskWriteSpeed)
631 Вызывает COPY(NumFilesConstructed)
632 Вызывает COPY(InitializeTime)
633 Вызывает COPY(ConstructTime)
635 Вызывает COPY(MoveFromStageTime)
636 Вызывает COPY(FileAttributesTime)
637 Вызывает COPY(VerifyTime)
638 Вызывает COPY(CleanUpTime)
639 Вызывает COPY(PrereqTime)
640 Вызывает COPY(ProcessPausedTime)
641 Вызывает COPY(ProcessActiveTime)
642 Вызывает COPY(ProcessExecuteTime)
643 Вызывает COPY(ProcessSuccess)
644 Вызывает COPY(NumInstallRetries)
646 Записывает в Out.FailureType значение EBuildPatchInstallError(InStats->FailureType)
655 Вызывает COPY(FinalProgress)
656 Вызывает COPY(OverallRequestSuccessRate)
657 Вызывает COPY(ExcellentDownloadHealthTime)
658 Вызывает COPY(GoodDownloadHealthTime)
659 Вызывает COPY(OkDownloadHealthTime)
660 Вызывает COPY(PoorDownloadHealthTime)
661 Вызывает COPY(DisconnectedDownloadHealthTime)
662 Вызывает COPY(ProcessRequiredDiskSpace)
663 Вызывает COPY(ProcessAvailableDiskSpace)
668 Операция — #undef COPY
669 Возвращает Out
```

<a id="sym-404645"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::CancelInstall

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 672 · function

```
void BpiLib::BpiLibHelpers::FBpiLibHelper::CancelInstall(const IBuildInstallerRef & Installer) const
```

AST · строки 672–672

```
672 Вызывает FuncFCancelInstall(&Installer.Get())
```

<a id="sym-404646"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::GetTotalDownloaded

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 674 · function

```
int64 BpiLib::BpiLibHelpers::FBpiLibHelper::GetTotalDownloaded(const IBuildInstallerRef & Installer) const
```

AST · строки 674–674

```
674 Возвращает FuncFGetTotalDownloaded(&Installer.Get())
```

<a id="sym-404647"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::GetState

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 675 · function

```
int64 BpiLib::BpiLibHelpers::FBpiLibHelper::GetState(const IBuildInstallerRef & Installer) const
```

AST · строки 675–675

```
675 Возвращает FuncFGetState(&Installer.Get())
```

<a id="sym-404648"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::GetUpdateProgress

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 676 · function

```
float BpiLib::BpiLibHelpers::FBpiLibHelper::GetUpdateProgress(const IBuildInstallerRef & Installer) const
```

AST · строки 676–676

```
676 Возвращает FuncFGetUpdateProgress(&Installer.Get())
```

<a id="sym-404649"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::GetDownloadSpeed

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 677 · function

```
double BpiLib::BpiLibHelpers::FBpiLibHelper::GetDownloadSpeed(const IBuildInstallerRef & Installer) const
```

AST · строки 677–677

```
677 Возвращает FuncFGetDownloadSpeed(&Installer.Get())
```

<a id="sym-404650"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::GetTotalDownloadRequired

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 678 · function

```
int64 BpiLib::BpiLibHelpers::FBpiLibHelper::GetTotalDownloadRequired(const IBuildInstallerRef & Installer) const
```

AST · строки 678–678

```
678 Возвращает FuncFGetTotalDownloadRequired(&Installer.Get())
```

<a id="sym-404651"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::ConvertAndFree

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 681 · function

```
Out BpiLib::BpiLibHelpers::FBpiLibHelper::ConvertAndFree(In Data,int32 Num) const
```

AST с фрагментами · строки 681–695

```
683 Объявляет — Out Result;
684 Если (Data != nullptr)
686   Вызывает Result.Reserve(Num)
687   Цикл — for (int32 i = 0; i < Num; i++)
689     Вызывает Result.Emplace(typename Out::ElementType(Data[i]))
691   Вызывает FuncFFreeArray((void**)Data, Num)
693 Возвращает Result
```

<a id="sym-404652"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::ConvertAndFree

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 697 · function

```
FString BpiLib::BpiLibHelpers::FBpiLibHelper::ConvertAndFree(const TCHAR * Data) const
```

AST · строки 697–707

```
699 Объявляет — FString Result;
700 Объявляет — int32 Num = 0;
701 Если (Data != nullptr)
703   Записывает в Result значение Data
704   Вызывает FuncFFree((void*)Data)
706 Возвращает Result
```

<a id="sym-404653"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 717 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FInit)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404654"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 718 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FTick)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404655"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 719 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FShutdown)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404656"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 720 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FFreeArray)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404657"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 721 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FFree)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404658"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 723 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FCreateMakeInstall)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404659"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 724 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FMakeManifestFromData)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404660"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 725 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FDeleteManifest)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404661"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 726 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FSaveManifestToFile)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404662"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 727 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FGetBuildFileList)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404663"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 728 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FGetCustomStringField)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404664"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 730 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FSetCustomStringField)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404665"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 731 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FSetCustomDoubleField)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404666"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 732 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FSetCustomIntField)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404667"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 734 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FGetAppName)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404668"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 735 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FGetBuildStats)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404669"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 736 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FGetTotalDownloaded)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404670"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 737 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FGetState)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404671"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 738 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FGetUpdateProgress)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404672"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 739 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FGetDownloadSpeed)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404673"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 740 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FGetTotalDownloadRequired)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404674"></a>

## BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 742 · prototype

```
BpiLib::BpiLibHelpers::FBpiLibHelper::DECLFUNC(FCancelInstall)
```

[Одноимённые определения макроса](macros.md#macro-386)

<a id="sym-404675"></a>

## BpiLib::FBpiLibHelperFactory::Create

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 748 · function

```
TUniquePtr<IBpiLib> BpiLib::FBpiLibHelperFactory::Create(const FString & FilePath)
```

AST с фрагментами · строки 748–764

```
750 Если (FPaths::FileExists(FilePath))
752   Ветка препроцессора — #if PLATFORM_WINDOWS
753     Если (void* DllHandle = FPlatformProcess::GetDllHandle(*FilePath))
753       Операция — 
754     Ветка препроцессора — #elif PLATFORM_LINUX || PLATFORM_MAC
755       Объявляет — FString AbsolutePath = FPaths::ConvertRelativePathToFull(FilePath);
756       Если (void* DllHandle = dlopen(TCHAR_TO_UTF8(*AbsolutePath), RTLD_NOW | RTLD_DEEPBIND))
756         Операция — 
759   Объявляет — auto BptLib = MakeUnique<BpiLibHelpers::FBpiLibHelper>(DllHandle);
760   Возвращает BptLib.IsValid() ? MoveTemp(BptLib) : nullptr
763 Возвращает nullptr
```

<a id="sym-404676"></a>

## BpiLib::FManifestStorage::FManifestStorage

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 766 · function

```
BpiLib::FManifestStorage::FManifestStorage(const BpiLibHelpers::FBpiLibHelper & InLibRef,const TArray<uint8> & Data)
```

AST · строки 766–770

```
767 Инициализирует — : LibRef(InLibRef)
769 Записывает в ManifestPtr значение LibRef.FuncFMakeManifestFromData(Data.GetData(), Data.Num())
```

<a id="sym-404677"></a>

## BpiLib::FManifestStorage::~FManifestStorage

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 772 · function

```
BpiLib::FManifestStorage::~FManifestStorage()
```

Передаёт управление LibRef.FuncFDeleteManifest с аргументами ManifestPtr. Сам вызов записан как отдельная инструкция.

AST · строки 772–775

```
774 Вызывает LibRef.FuncFDeleteManifest(ManifestPtr)
```

<a id="sym-404678"></a>

## BpiLib::FManifestStorage::SaveToFile

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 777 · function

```
bool BpiLib::FManifestStorage::SaveToFile(const FString & Filename) const
```

Возвращает результат LibRef.FuncFSaveManifestToFile с аргументами ManifestPtr, *Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–780

```
779 Возвращает LibRef.FuncFSaveManifestToFile(ManifestPtr, *Filename)
```

<a id="sym-404679"></a>

## BpiLib::FManifestStorage::GetBuildFileList

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 782 · function

```
TArray<FString> BpiLib::FManifestStorage::GetBuildFileList() const
```

AST · строки 782–787

```
784 Объявляет — int32 Num = 0;
785 Объявляет — TCHAR** Data = LibRef.FuncFGetBuildFileList(ManifestPtr, &Num);
786 Возвращает LibRef.ConvertAndFree<TArray<FString>>(Data, Num)
```

<a id="sym-404680"></a>

## BpiLib::FManifestStorage::GetCustomStringField

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 789 · function

```
FString BpiLib::FManifestStorage::GetCustomStringField(const FString & Name) const
```

AST · строки 789–793

```
791 Объявляет — TCHAR* Data = LibRef.FuncFGetCustomStringField(ManifestPtr, *Name);
792 Возвращает LibRef.ConvertAndFree(Data)
```

<a id="sym-404681"></a>

## BpiLib::FManifestStorage::SetCustomField

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 795 · function

```
void BpiLib::FManifestStorage::SetCustomField(const FString & FieldName,const FString & Value) const
```

Передаёт управление LibRef.FuncFSetCustomStringField с аргументами ManifestPtr, *FieldName, *Value. Сам вызов записан как отдельная инструкция.

AST · строки 795–798

```
797 Вызывает LibRef.FuncFSetCustomStringField(ManifestPtr, *FieldName, *Value)
```

<a id="sym-404682"></a>

## BpiLib::FManifestStorage::SetCustomField

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 800 · function

```
void BpiLib::FManifestStorage::SetCustomField(const FString & FieldName,const double & Value) const
```

Передаёт управление LibRef.FuncFSetCustomDoubleField с аргументами ManifestPtr, *FieldName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 800–803

```
802 Вызывает LibRef.FuncFSetCustomDoubleField(ManifestPtr, *FieldName, Value)
```

<a id="sym-404683"></a>

## BpiLib::FManifestStorage::SetCustomField

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 805 · function

```
void BpiLib::FManifestStorage::SetCustomField(const FString & FieldName,const int64 & Value) const
```

Передаёт управление LibRef.FuncFSetCustomIntField с аргументами ManifestPtr, *FieldName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 805–808

```
807 Вызывает LibRef.FuncFSetCustomIntField(ManifestPtr, *FieldName, Value)
```

<a id="sym-404684"></a>

## BpiLib::FManifestStorage::GetAppName

Plugins/Fab/Source/Fab/Private/Importers/BuildPatchInstallerLibHelper.h, строка 810 · function

```
FString BpiLib::FManifestStorage::GetAppName() const
```

AST · строки 810–814

```
812 Объявляет — TCHAR* Data = LibRef.FuncFGetAppName(ManifestPtr);
813 Возвращает LibRef.ConvertAndFree(Data)
```

<a id="sym-404685"></a>

## FFabDragDropOp::FFabDragDropOp

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 19 · function

```
FFabDragDropOp::FFabDragDropOp(const EDragAssetType InDragAssetType)
```

AST · строки 19–22

```
20 Инициализирует — : SpawnedActor(nullptr) , DragAssetType(InDragAssetType)
22 Пустое тело функции.
```

<a id="sym-404686"></a>

## FFabDragDropOp::~FFabDragDropOp

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 24 · function

```
FFabDragDropOp::~FFabDragDropOp()
```

Передаёт управление Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Cancel()
```

<a id="sym-404687"></a>

## FFabDragDropOp::GetDefaultDecorator

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 29 · function

```
TSharedPtr<SWidget> FFabDragDropOp::GetDefaultDecorator() const
```

AST · строки 29–69

```
31 Объявляет — const FSlateBrush* Image = nullptr;
32 Если (DragAssetType == EDragAssetType::Mesh)
34   Записывает в Image значение FClassIconFinder::FindThumbnailForClass(UStaticMesh::StaticClass())
36 Иначе
36   Если (DragAssetType == EDragAssetType::Material)
38     Записывает в Image значение FClassIconFinder::FindThumbnailForClass(UMaterial::StaticClass())
40   Иначе
40     Если (DragAssetType == EDragAssetType::Decal)
42       Записывает в Image значение FClassIconFinder::FindThumbnailForClass(ADecalActor::StaticClass())
45 Возвращает SNew(SBorder) [ SNew(SBox) .HeightOverride(80) .WidthOverride(80) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock) .Color(FColor(32, 32, 36).ReinterpretAsLinear()) .Size(FVector2D(80.0f, 80.0f)) .UseSRGB(false) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .CornerRadius(FVector4(10.0f)) ] + SOverlay::Slot() .Padding(10.0f) [ SNew(SImage) .Image(Image) ] ] ]
```

<a id="sym-404688"></a>

## FFabDragDropOp::OnDragged

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 71 · function

```
void FFabDragDropOp::OnDragged(const FDragDropEvent & DragDropEvent)
```

AST · строки 71–77

```
73 Если (CursorDecoratorWindow.IsValid())
75   Вызывает CursorDecoratorWindow->MoveWindowTo(DragDropEvent.GetScreenSpacePosition())
```

<a id="sym-404689"></a>

## FFabDragDropOp::Construct

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 79 · function

```
void FFabDragDropOp::Construct()
```

AST · строки 79–93

```
81 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
82 Если (DragAssetType == EDragAssetType::Material)
84   Записывает в EditorApplyHandle значение FEditorDelegates::OnApplyObjectToActor.AddLambda( [this](const UObject* Object, AActor* Actor) { if (GetAssets()[0].GetAsset() == Object) SpawnedActor = Actor; } )
92 Вызывает FDragDropOperation::Construct()
```

<a id="sym-404690"></a>

## FFabDragDropOp::Construct::__anonbbfd97500102

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 86 · function

```
FFabDragDropOp::Construct::__anonbbfd97500102(const UObject* Object, AActor* Actor)
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [this]
87 Если (GetAssets()[0].GetAsset() == Object)
88   Записывает в SpawnedActor значение Actor
```

<a id="sym-404691"></a>

## FFabDragDropOp::OnDrop

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 95 · function

```
void FFabDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 95–107

```
97 Если (EditorApplyHandle.IsValid())
99   Вызывает FEditorDelegates::OnApplyObjectToActor.Remove(EditorApplyHandle)
100   Вызывает EditorApplyHandle.Reset()
102 Вызывает DestroyCursorDecoratorWindow()
103 Если (!bDropWasHandled)
104   Записывает в SpawnedActor значение nullptr
105 Иначе
105   Если (OnDropDelegate.IsBound())
106     Вызывает OnDropDelegate.Execute()
```

<a id="sym-404692"></a>

## FFabDragDropOp::DestroyWindow

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 109 · function

```
void FFabDragDropOp::DestroyWindow()
```

Передаёт управление DestroyCursorDecoratorWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает DestroyCursorDecoratorWindow()
```

<a id="sym-404693"></a>

## FFabDragDropOp::DestroySpawnedActor

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 114 · function

```
void FFabDragDropOp::DestroySpawnedActor()
```

AST · строки 114–122

```
116 Если (SpawnedActor.IsValid() && (DragAssetType == EDragAssetType::Mesh || DragAssetType == EDragAssetType::Decal))
118   Вызывает SpawnedActor->Destroy()
121 Записывает в SpawnedActor значение nullptr
```

<a id="sym-404694"></a>

## FFabDragDropOp::Cancel

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 124 · function

```
void FFabDragDropOp::Cancel()
```

AST · строки 124–136

```
126 Если (EditorApplyHandle.IsValid())
128   Вызывает FEditorDelegates::OnApplyObjectToActor.Remove(EditorApplyHandle)
129   Вызывает EditorApplyHandle.Reset()
131 Если (UFabPlaceholderSpawner* PlaceholderFactory = Cast<UFabPlaceholderSpawner>(GetActorFactory()))
132   Вызывает PlaceholderFactory->OnActorSpawn().Unbind()
133 Если (OnDropDelegate.IsBound())
134   Вызывает OnDropDelegate.Unbind()
135 Вызывает DestroyWindow()
```

<a id="sym-404695"></a>

## FFabDragDropOp::New

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 138 · function

```
TSharedPtr<FFabDragDropOp> FFabDragDropOp::New(FAssetData Asset,EDragAssetType InDragAssetType)
```

AST · строки 138–182

```
140 Объявляет — TSharedPtr<FFabDragDropOp> Operation = MakeShared<FFabDragDropOp>(InDragAssetType);
142 Объявляет — UFabPlaceholderSpawner* ActorFactory = nullptr;
143 Если (InDragAssetType == EDragAssetType::Mesh)
145   Объявляет — const UClass* AssetClass = Asset.GetAsset()->GetClass();
146   Если (AssetClass->IsChildOf<UStaticMesh>())
148     Записывает в ActorFactory значение Cast<UFabPlaceholderSpawner>(GEditor->FindActorFactoryByClass(UFabStaticMeshPlaceholderSpawner::StaticClass()))
150   Иначе
150     Если (AssetClass->IsChildOf<USkeletalMesh>())
152       Записывает в ActorFactory значение Cast<UFabPlaceholderSpawner>(GEditor->FindActorFactoryByClass(UFabSkeletalMeshPlaceholderSpawner::StaticClass()))
155 Иначе
155   Если (InDragAssetType == EDragAssetType::Decal)
157     Записывает в ActorFactory значение Cast<UFabPlaceholderSpawner>(GEditor->FindActorFactoryByClass(UFabDecalPlaceholderSpawner::StaticClass()))
160 Если (ActorFactory)
162   Вызывает ActorFactory->OnActorSpawn().BindLambda( [Operation](AActor* Actor) { if (Actor->IsActorBeingDestroyed()) Operation->SpawnedActor = nullptr; else Operation->SpawnedActor = Actor; } )
173 Вызывает Operation->Init( { Asset }, TArray<FString>(), ActorFactory )
180 Вызывает Operation->Construct()
181 Возвращает Operation
```

<a id="sym-404696"></a>

## FFabDragDropOp::New::__anonbbfd97500202

Plugins/Fab/Source/Fab/Private/Importers/FabDragDropOp.cpp, строка 164 · function

```
FFabDragDropOp::New::__anonbbfd97500202(AActor* Actor)
```

Лямбда AST · строки 164–169

```
163 Захват лямбды — [Operation]
165 Если (Actor->IsActorBeingDestroyed())
166   Записывает в Operation->SpawnedActor значение nullptr
167 Иначе
168   Записывает в Operation->SpawnedActor значение Actor
```

<a id="sym-404697"></a>

## FFabGenericImporter::GetImportOptions

Plugins/Fab/Source/Fab/Private/Importers/GenericAssetImporter.cpp, строка 24 · function

```
UObject * FFabGenericImporter::GetImportOptions(const FString & SourceFile,UObject * const OptionsOuter)
```

AST · строки 24–120

```
26 Вызывает check(OptionsOuter != nullptr)
28 Объявляет — const UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
29 Объявляет — const UInterchangeSourceData* SourceData = UInterchangeManager::CreateSourceData(SourceFile);
30 Если (InterchangeManager.IsInterchangeImportEnabled() && InterchangeManager.CanTranslateSourceData(SourceData))
32   Объявляет — const FName PipelineStackName = FInterchangeProjectSettingsUtils::GetDefaultPipelineStackName(false, *SourceData);
33   Объявляет — const FInterchangeImportSettings& InterchangeImportSettings = FInterchangeProjectSettingsUtils::GetDefaultImportSettings(false);
34   Если (const FInterchangePipelineStack* const PipelineStack = InterchangeImportSettings.PipelineStacks.Find(PipelineStackName))
36     Объявляет — const TArray<FSoftObjectPath>* Pipelines = &PipelineStack->Pipelines;
37     Объявляет — UE::Interchange::FScopedTranslator ScopedTranslator(SourceData);
38     Перебор — for (const FInterchangeTranslatorPipelines& TranslatorPipelines : PipelineStack->PerTranslatorPipelines)
40       Объявляет — const UClass* TranslatorClass = TranslatorPipelines.Translator.LoadSynchronous();
41       Если (ScopedTranslator.GetTranslator() && ScopedTranslator.GetTranslator()->IsA(TranslatorClass))
43         Записывает в Pipelines значение &TranslatorPipelines.Pipelines
44         Выходит из ближайшего цикла или switch — break;
48     Объявляет — UInterchangePipelineStackOverride* StackOverride = NewObject<UInterchangePipelineStackOverride>(OptionsOuter);
50     Перебор — for (const FSoftObjectPath& Pipeline : *Pipelines)
52       Объявляет — UInterchangePipelineBase* const DefaultPipeline = Cast<UInterchangePipelineBase>(Pipeline.TryLoad());
53       Если (!DefaultPipeline)
55         Переходит к следующей итерации — continue;
57       Если (UInterchangePipelineBase* GeneratedPipeline = UE::Interchange::GeneratePipelineInstance(Pipeline))
59         Вызывает GeneratedPipeline->TransferAdjustSettings(DefaultPipeline)
60         Вызывает GeneratedPipeline->AddToRoot()
61         Если (UInterchangeGenericAssetsPipeline* const GenericAssetsPipeline = Cast<UInterchangeGenericAssetsPipeline>(GeneratedPipeline))
63           Записывает в GenericAssetsPipeline->MeshPipeline->bImportStaticMeshes значение true
64           Записывает в GenericAssetsPipeline->MeshPipeline->bImportSkeletalMeshes значение true
65           Записывает в GenericAssetsPipeline->MeshPipeline->CombineStaticMeshesBehavior значение EInterchangeCombineStaticMeshesBehavior::All
66           Записывает в GenericAssetsPipeline->MeshPipeline->CombineSkeletalMeshesBehavior значение EInterchangeCombineSkeletalMeshesBehavior::BySkeleton
67           Записывает в GenericAssetsPipeline->MeshPipeline->SkeletalMeshImportContentType значение EInterchangeSkeletalMeshContentType::All
68           Записывает в GenericAssetsPipeline->MeshPipeline->bGenerateLightmapUVs значение true
69           Записывает в GenericAssetsPipeline->MeshPipeline->bBuildNanite значение false
70           Записывает в GenericAssetsPipeline->MaterialPipeline->bImportMaterials значение true
71           Записывает в GenericAssetsPipeline->MaterialPipeline->TexturePipeline->bImportTextures значение true
73           Записывает в GenericAssetsPipeline->MaterialPipeline->MaterialImport значение EInterchangeMaterialImportOption::ImportAsMaterialInstances
74           Записывает в GenericAssetsPipeline->CommonMeshesProperties->bRecomputeNormals значение false
75           Записывает в GenericAssetsPipeline->CommonMeshesProperties->bComputeWeightedNormals значение false
76           Записывает в GenericAssetsPipeline->CommonMeshesProperties->VertexColorImportOption значение EInterchangeVertexColorImportOption::IVCIO_Replace
78         Если (UInterchangeGenericTexturePipeline* const GenericTexturePipeline = Cast<UInterchangeGenericTexturePipeline>(GeneratedPipeline))
80           Записывает в GenericTexturePipeline->bAllowNonPowerOfTwo значение true
81           Записывает в GenericTexturePipeline->bDetectNormalMapTexture значение true
83         Ветка препроцессора — #if (ENGINE_MAJOR_VERSION >=5 && ENGINE_MINOR_VERSION <=3)
85           Если (UInterchangeGLTFPipeline* const GLTFGeneratedPipeline = Cast<UInterchangeGLTFPipeline>(GeneratedPipeline))
87             Записывает в GLTFGeneratedPipeline->bUseGLTFMaterialInstanceLibrary значение true
92         Вызывает StackOverride->OverridePipelines.Add(GeneratedPipeline)
95     Возвращает StackOverride
97   Возвращает nullptr
99 Если (FPaths::GetExtension(SourceFile).ToLower() == "fbx")
101   Объявляет — UFbxImportUI* ImportOptions = NewObject<UFbxImportUI>(OptionsOuter);
103   Записывает в ImportOptions->bIsReimport значение false
104   Записывает в ImportOptions->bImportMesh значение true
105   Записывает в ImportOptions->bImportAnimations значение true
106   Записывает в ImportOptions->bImportMaterials значение true
107   Записывает в ImportOptions->bImportTextures значение true
108   Записывает в ImportOptions->bImportAsSkeletal значение false
109   Записывает в ImportOptions->StaticMeshImportData->bCombineMeshes значение true
110   Записывает в ImportOptions->StaticMeshImportData->bBuildNanite значение false
111   Записывает в ImportOptions->StaticMeshImportData->bGenerateLightmapUVs значение false
112   Записывает в ImportOptions->StaticMeshImportData->bAutoGenerateCollision значение false
113   Записывает в ImportOptions->StaticMeshImportData->VertexColorImportOption значение EVertexColorImportOption::Replace
114   Записывает в ImportOptions->StaticMeshImportData->NormalImportMethod значение FBXNIM_ImportNormalsAndTangents
116   Возвращает ImportOptions
119 Возвращает nullptr
```

<a id="sym-404698"></a>

## FFabGenericImporter::CleanImportOptions

Plugins/Fab/Source/Fab/Private/Importers/GenericAssetImporter.cpp, строка 122 · function

```
void FFabGenericImporter::CleanImportOptions(UObject * const Options)
```

AST · строки 122–132

```
124 Если (const UInterchangePipelineStackOverride* const InterchangeOptions = Cast<UInterchangePipelineStackOverride>(Options))
126   Перебор — for (const FSoftObjectPath& OverridePipeline : InterchangeOptions->OverridePipelines)
128     Если (UObject* const LoadedPipeline = OverridePipeline.TryLoad())
129       Вызывает LoadedPipeline->RemoveFromRoot()
```

<a id="sym-404699"></a>

## FFabGenericImporter::ImportAsset

Plugins/Fab/Source/Fab/Private/Importers/GenericAssetImporter.cpp, строка 134 · function

```
void FFabGenericImporter::ImportAsset(const TArray<FString> & Sources,const FString & Destination,const TFunction<void (const TArray<UObject * > &)> & Callback)
```

AST · строки 134–191

```
136 Объявляет — TSharedPtr<TArray<UAssetImportTask*>> MeshImportTasks = MakeShared<TArray<UAssetImportTask*>>();
138 Перебор — for (const FString& Source : Sources)
140   Объявляет — UAssetImportTask* MeshImportTask = NewObject<UAssetImportTask>();
141   Вызывает MeshImportTask->AddToRoot()
143   Записывает в MeshImportTask->bAutomated значение true
144   Записывает в MeshImportTask->bSave значение false
145   Записывает в MeshImportTask->bAsync значение true
146   Записывает в MeshImportTask->Filename значение Source
148   Записывает в MeshImportTask->DestinationPath значение Destination
149   Записывает в MeshImportTask->bReplaceExisting значение true
150   Записывает в MeshImportTask->Options значение GetImportOptions(Source, MeshImportTask)
152   Вызывает MeshImportTasks->Add(MeshImportTask)
155 Вызывает IAssetTools::Get().ImportAssetTasks(*MeshImportTasks)
157 Объявляет — TSharedPtr<TArray<UObject*>> ImportedObjects = MakeShared<TArray<UObject*>>();
158 Вызывает Async( EAsyncExecution::Thread, [MeshImportTasks, ImportedObjects]() { for (const UAssetImportTask* const MeshImportTask : *MeshImportTasks) { if (MeshImportTask->AsyncResults.IsValid()) { FPlatformProcess::ConditionalSleep([=]() { return MeshImportTask->IsAsyncImportComplete(); }, 0.25f); ImportedObjects->Append(MeshImportTask->AsyncResults->GetImportedObjects()); } else { ImportedObjects->Append(MeshImportTask->GetObjects()); } } }, [MeshImportTasks, ImportedObjects, Callback]() { Async( EAsyncExecution::TaskGraphMainThread, [MeshImportTasks, ImportedObjects, Callback]() { Callback(*ImportedObjects); for (UAssetImportTask* MeshImportTask : *MeshImportTasks) { CleanImportOptions(MeshImportTask->Options); MeshImportTask->RemoveFromRoot(); } } ); } )
```

<a id="sym-404700"></a>

## FFabGenericImporter::ImportAsset::__anon8fae1e040102

Plugins/Fab/Source/Fab/Private/Importers/GenericAssetImporter.cpp, строка 161 · function

```
FFabGenericImporter::ImportAsset::__anon8fae1e040102()
```

Лямбда AST · строки 161–174

```
160 Захват лямбды — [MeshImportTasks, ImportedObjects]
162 Перебор — for (const UAssetImportTask* const MeshImportTask : *MeshImportTasks)
164   Если (MeshImportTask->AsyncResults.IsValid())
166     Вызывает FPlatformProcess::ConditionalSleep([=]() { return MeshImportTask->IsAsyncImportComplete(); }, 0.25f)
167     Вызывает ImportedObjects->Append(MeshImportTask->AsyncResults->GetImportedObjects())
169   Иначе
171     Вызывает ImportedObjects->Append(MeshImportTask->GetObjects())
```

<a id="sym-404701"></a>

## FFabGenericImporter::ImportAsset::__anon8fae1e040102::__anon8fae1e040202

Plugins/Fab/Source/Fab/Private/Importers/GenericAssetImporter.cpp, строка 166 · function

```
FFabGenericImporter::ImportAsset::__anon8fae1e040102::__anon8fae1e040202()
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [=]
166 Возвращает MeshImportTask->IsAsyncImportComplete()
```

<a id="sym-404702"></a>

## FFabGenericImporter::ImportAsset::__anon8fae1e040302

Plugins/Fab/Source/Fab/Private/Importers/GenericAssetImporter.cpp, строка 176 · function

```
FFabGenericImporter::ImportAsset::__anon8fae1e040302()
```

Лямбда AST · строки 176–189

```
175 Захват лямбды — [MeshImportTasks, ImportedObjects, Callback]
177 Вызывает Async( EAsyncExecution::TaskGraphMainThread, [MeshImportTasks, ImportedObjects, Callback]() { Callback(*ImportedObjects); for (UAssetImportTask* MeshImportTask : *MeshImportTasks) { CleanImportOptions(MeshImportTask->Options); MeshImportTask->RemoveFromRoot(); } } )
```

<a id="sym-404703"></a>

## FFabGenericImporter::ImportAsset::__anon8fae1e040302::__anon8fae1e040402

Plugins/Fab/Source/Fab/Private/Importers/GenericAssetImporter.cpp, строка 180 · function

```
FFabGenericImporter::ImportAsset::__anon8fae1e040302::__anon8fae1e040402()
```

Лямбда AST · строки 180–187

```
179 Захват лямбды — [MeshImportTasks, ImportedObjects, Callback]
181 Вызывает Callback(*ImportedObjects)
182 Перебор — for (UAssetImportTask* MeshImportTask : *MeshImportTasks)
184   Вызывает CleanImportOptions(MeshImportTask->Options)
185   Вызывает MeshImportTask->RemoveFromRoot()
```

<a id="sym-404704"></a>

## FQuixelGltfImporter::SetupGlobalFoliageActor

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 42 · function

```
void FQuixelGltfImporter::SetupGlobalFoliageActor(const FString & ImportPath)
```

AST · строки 42–73

```
44 Объявляет — const FString GlobalFoliageActorPackageName = "BP_GlobalFoliageActor";
45 Объявляет — const FString GlobalFoliageActorDestinationPath = FPaths::GetPath(FPaths::GetPath(ImportPath)) / GlobalFoliageActorPackageName;
47 Если (IAssetRegistry::Get()->DoesPackageExistOnDisk(*GlobalFoliageActorDestinationPath) || FindPackage(nullptr, *GlobalFoliageActorDestinationPath))
49   Завершает вызов без значения
52 Объявляет — const FString GlobalFoliageActorClass = "BP_GlobalFoliageActor_UE5.BP_GlobalFoliageActor_UE5_C";
53 Объявляет — const FString GlobalFoliageActorClassPath = "/Fab/Actors/GlobalFoliageActor" / GlobalFoliageActorClass;
55 Если (UPackage* Package = CreatePackage(*GlobalFoliageActorDestinationPath))
57   Объявляет — UClass* ParentClass = Cast<UClass>(FSoftObjectPath(GlobalFoliageActorClassPath).TryLoad());
58   Объявляет — UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprint( ParentClass, Package, *GlobalFoliageActorPackageName, BPTYPE_Const, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass() );
67   Если (Blueprint)
69     Вызывает FAssetRegistryModule::AssetCreated(Blueprint)
70     Вызывает Package->MarkPackageDirty()
```

<a id="sym-404705"></a>

## FQuixelGltfImporter::GetPipelinesForSourceData

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 75 · function

```
TArray<FSoftObjectPath> FQuixelGltfImporter::GetPipelinesForSourceData(const UInterchangeSourceData * InSourceData)
```

AST · строки 75–81

```
77 Объявляет — TArray<FSoftObjectPath> ImportPipelines;
78 Вызывает ImportPipelines.Add(FSoftObjectPath("/Interchange/Pipelines/DefaultGLTFAssetsPipeline.DefaultGLTFAssetsPipeline"))
79 Вызывает ImportPipelines.Add(FSoftObjectPath("/Interchange/Pipelines/DefaultGLTFPipeline.DefaultGLTFPipeline"))
80 Возвращает ImportPipelines
```

<a id="sym-404706"></a>

## FQuixelGltfImporter::GeneratePipelines

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 83 · function

```
void FQuixelGltfImporter::GeneratePipelines(const TArray<FSoftObjectPath> & OriginalPipelines,TArray<UInterchangePipelineBase * > & GeneratedPipelines)
```

AST · строки 83–120

```
85 Если (!GeneratedPipelines.IsEmpty())
86   Вызывает GeneratedPipelines.Empty()
88 Перебор — for (const FSoftObjectPath& Pipeline : OriginalPipelines)
90   Объявляет — UInterchangePipelineBase* const DefaultPipeline = Cast<UInterchangePipelineBase>(Pipeline.TryLoad());
91   Если (!DefaultPipeline)
93     Переходит к следующей итерации — continue;
95   Если (UInterchangePipelineBase* const GeneratedPipeline = UE::Interchange::GeneratePipelineInstance(Pipeline))
97     Вызывает GeneratedPipeline->TransferAdjustSettings(DefaultPipeline)
98     Вызывает GeneratedPipeline->AddToRoot()
99     Вызывает GeneratedPipelines.Add(GeneratedPipeline)
100     Ветка препроцессора — #if (ENGINE_MAJOR_VERSION >=5 && ENGINE_MINOR_VERSION <=3)
102       Если (UInterchangeGLTFPipeline* const GLTFGeneratedPipeline = Cast<UInterchangeGLTFPipeline>(GeneratedPipeline))
104         Записывает в GLTFGeneratedPipeline->bUseGLTFMaterialInstanceLibrary значение true
111 Объявляет — UInterchangeMegascansPipeline* MegascansPipeline = NewObject<UInterchangeMegascansPipeline>();
112 Вызывает MegascansPipeline->AddToRoot()
113 Вызывает GeneratedPipelines.Add(MegascansPipeline)
115 Объявляет — UInterchangeGenericAssetsPipeline* AssetPipeline = GetGenericAssetPipeline(GeneratedPipelines);
116 Если (AssetPipeline)
118   Вызывает MegascansPipeline->SetCommonMeshesProperties(AssetPipeline->MeshPipeline->CommonMeshesProperties)
```

<a id="sym-404707"></a>

## FQuixelGltfImporter::GetGenericAssetPipeline

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 122 · function

```
UInterchangeGenericAssetsPipeline * FQuixelGltfImporter::GetGenericAssetPipeline(const TArray<UInterchangePipelineBase * > & GeneratedPipelines)
```

AST · строки 122–131

```
124 Если (UInterchangePipelineBase* const* const AssetPipeline = GeneratedPipelines.FindByPredicate( [](const UInterchangePipelineBase* Pipeline) { return Pipeline->IsA<UInterchangeGenericAssetsPipeline>(); } ))
128   Возвращает Cast<UInterchangeGenericAssetsPipeline>(*AssetPipeline)
130 Возвращает nullptr
```

<a id="sym-404708"></a>

## FQuixelGltfImporter::GetGenericAssetPipeline::__anon5947192c0102

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 125 · function

```
FQuixelGltfImporter::GetGenericAssetPipeline::__anon5947192c0102(const UInterchangePipelineBase* Pipeline)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — []
125 Возвращает Pipeline->IsA<UInterchangeGenericAssetsPipeline>()
```

<a id="sym-404709"></a>

## FQuixelGltfImporter::GetMegascanPipeline

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 133 · function

```
UInterchangeMegascansPipeline * FQuixelGltfImporter::GetMegascanPipeline(const TArray<UInterchangePipelineBase * > & GeneratedPipelines)
```

AST · строки 133–142

```
135 Если (UInterchangePipelineBase* const* const AssetPipeline = GeneratedPipelines.FindByPredicate( [](const UInterchangePipelineBase* Pipeline) { return Pipeline->IsA<UInterchangeMegascansPipeline>(); } ))
139   Возвращает Cast<UInterchangeMegascansPipeline>(*AssetPipeline)
141 Возвращает nullptr
```

<a id="sym-404710"></a>

## FQuixelGltfImporter::GetMegascanPipeline::__anon5947192c0202

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 136 · function

```
FQuixelGltfImporter::GetMegascanPipeline::__anon5947192c0202(const UInterchangePipelineBase* Pipeline)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — []
136 Возвращает Pipeline->IsA<UInterchangeMegascansPipeline>()
```

<a id="sym-404711"></a>

## FQuixelGltfImporter::ImportGltfDecalAsset

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 144 · function

```
void FQuixelGltfImporter::ImportGltfDecalAsset(const FString & SourcePath,const FString & DestinationPath,TFunction<void (const TArray<UObject * > &)> OnDone)
```

AST · строки 144–191

```
146 Объявляет — const UInterchangeSourceData* InSourceData = UInterchangeManager::CreateSourceData(SourcePath);
148 Объявляет — TArray<UInterchangePipelineBase*> GeneratedPipelines;
149 Вызывает GeneratePipelines(GetPipelinesForSourceData(InSourceData), GeneratedPipelines)
150 Объявляет — UInterchangeGenericAssetsPipeline* AssetPipeline = GetGenericAssetPipeline(GeneratedPipelines);
151 Если (AssetPipeline)
153   Записывает в AssetPipeline->MeshPipeline->bImportStaticMeshes значение false
154   Записывает в AssetPipeline->MeshPipeline->bImportSkeletalMeshes значение false
155   Записывает в AssetPipeline->MaterialPipeline->MaterialImport значение EInterchangeMaterialImportOption::ImportAsMaterialInstances
158 Объявляет — UInterchangeMegascansPipeline* MegascanPipeline = GetMegascanPipeline(GeneratedPipelines);
159 Если (MegascanPipeline)
161   Записывает в MegascanPipeline->MegascanImportType значение EMegascanImportType::Decal
164 Объявляет — FImportAssetParameters ImportAssetParameters;
165 Записывает в ImportAssetParameters.bIsAutomated значение true
166 Записывает в ImportAssetParameters.OverridePipelines значение TArray<FSoftObjectPath>(GeneratedPipelines)
168 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
169 Объявляет — const UE::Interchange::FAssetImportResultRef Result = InterchangeManager.ImportAssetAsync(DestinationPath, InSourceData, ImportAssetParameters);
170 Вызывает Result->OnDone( [OnDone, Pipelines = MoveTemp(GeneratedPipelines)](const UE::Interchange::FImportResult& Result) { const UE::Interchange::FImportResult::EStatus Status = Result.GetStatus(); if (Status == UE::Interchange::FImportResult::EStatus::Done) { OnDone(Result.GetImportedObjects()); } else if (Status == UE::Interchange::FImportResult::EStatus::Invalid) { OnDone({}); } if (Status == UE::Interchange::FImportResult::EStatus::Done || Status == UE::Interchange::FImportResult::EStatus::Invalid) { for (UInterchangePipelineBase* const Pipeline : Pipelines) { Pipeline->RemoveFromRoot(); } } } )
```

<a id="sym-404712"></a>

## FQuixelGltfImporter::ImportGltfDecalAsset::__anon5947192c0302

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 172 · function

```
FQuixelGltfImporter::ImportGltfDecalAsset::__anon5947192c0302(const UE::Interchange::FImportResult& Result)
```

Лямбда AST · строки 172–189

```
171 Захват лямбды — [OnDone, Pipelines = MoveTemp(GeneratedPipelines)]
173 Объявляет — const UE::Interchange::FImportResult::EStatus Status = Result.GetStatus();
174 Если (Status == UE::Interchange::FImportResult::EStatus::Done)
176   Вызывает OnDone(Result.GetImportedObjects())
178 Иначе
178   Если (Status == UE::Interchange::FImportResult::EStatus::Invalid)
180     Вызывает OnDone({})
182 Если (Status == UE::Interchange::FImportResult::EStatus::Done || Status == UE::Interchange::FImportResult::EStatus::Invalid)
184   Перебор — for (UInterchangePipelineBase* const Pipeline : Pipelines)
186     Вызывает Pipeline->RemoveFromRoot()
```

<a id="sym-404713"></a>

## FQuixelGltfImporter::ImportGltfImperfectionAsset

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 193 · function

```
void FQuixelGltfImporter::ImportGltfImperfectionAsset(const FString & SourcePath,const FString & DestinationPath,TFunction<void (const TArray<UObject * > &)> OnDone)
```

AST · строки 193–241

```
195 Объявляет — const UInterchangeSourceData* InSourceData = UInterchangeManager::CreateSourceData(SourcePath);
197 Объявляет — TArray<UInterchangePipelineBase*> GeneratedPipelines;
198 Вызывает GeneratePipelines(GetPipelinesForSourceData(InSourceData), GeneratedPipelines)
199 Объявляет — UInterchangeGenericAssetsPipeline* AssetPipeline = GetGenericAssetPipeline(GeneratedPipelines);
200 Если (AssetPipeline)
202   Записывает в AssetPipeline->MeshPipeline->bImportStaticMeshes значение false
203   Записывает в AssetPipeline->MeshPipeline->bImportSkeletalMeshes значение false
204   Записывает в AssetPipeline->MaterialPipeline->bImportMaterials значение false
205   Записывает в AssetPipeline->MaterialPipeline->TexturePipeline->bImportTextures значение true
208 Объявляет — UInterchangeMegascansPipeline* MegascanPipeline = GetMegascanPipeline(GeneratedPipelines);
209 Если (MegascanPipeline)
211   Записывает в MegascanPipeline->MegascanImportType значение EMegascanImportType::Imperfection
214 Объявляет — FImportAssetParameters ImportAssetParameters;
215 Записывает в ImportAssetParameters.bIsAutomated значение true
216 Записывает в ImportAssetParameters.OverridePipelines значение TArray<FSoftObjectPath>(GeneratedPipelines)
218 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
219 Объявляет — const UE::Interchange::FAssetImportResultRef Result = InterchangeManager.ImportAssetAsync(DestinationPath, InSourceData, ImportAssetParameters);
220 Вызывает Result->OnDone( [OnDone, Pipelines = MoveTemp(GeneratedPipelines)](const UE::Interchange::FImportResult& Result) { const UE::Interchange::FImportResult::EStatus Status = Result.GetStatus(); if (Status == UE::Interchange::FImportResult::EStatus::Done) { OnDone(Result.GetImportedObjects()); } else if (Status == UE::Interchange::FImportResult::EStatus::Invalid) { OnDone({}); } if (Status == UE::Interchange::FImportResult::EStatus::Done || Status == UE::Interchange::FImportResult::EStatus::Invalid) { for (UInterchangePipelineBase* const Pipeline : Pipelines) { Pipeline->RemoveFromRoot(); } } } )
```

<a id="sym-404714"></a>

## FQuixelGltfImporter::ImportGltfImperfectionAsset::__anon5947192c0402

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 222 · function

```
FQuixelGltfImporter::ImportGltfImperfectionAsset::__anon5947192c0402(const UE::Interchange::FImportResult& Result)
```

Лямбда AST · строки 222–239

```
221 Захват лямбды — [OnDone, Pipelines = MoveTemp(GeneratedPipelines)]
223 Объявляет — const UE::Interchange::FImportResult::EStatus Status = Result.GetStatus();
224 Если (Status == UE::Interchange::FImportResult::EStatus::Done)
226   Вызывает OnDone(Result.GetImportedObjects())
228 Иначе
228   Если (Status == UE::Interchange::FImportResult::EStatus::Invalid)
230     Вызывает OnDone({})
232 Если (Status == UE::Interchange::FImportResult::EStatus::Done || Status == UE::Interchange::FImportResult::EStatus::Invalid)
234   Перебор — for (UInterchangePipelineBase* const Pipeline : Pipelines)
236     Вызывает Pipeline->RemoveFromRoot()
```

<a id="sym-404715"></a>

## FQuixelGltfImporter::ImportGltfSurfaceAsset

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 243 · function

```
void FQuixelGltfImporter::ImportGltfSurfaceAsset(const FString & SourcePath,const FString & DestinationPath,TFunction<void (const TArray<UObject * > &)> OnDone)
```

AST · строки 243–290

```
245 Объявляет — const UInterchangeSourceData* InSourceData = UInterchangeManager::CreateSourceData(SourcePath);
247 Объявляет — TArray<UInterchangePipelineBase*> GeneratedPipelines;
248 Вызывает GeneratePipelines(GetPipelinesForSourceData(InSourceData), GeneratedPipelines)
249 Объявляет — UInterchangeGenericAssetsPipeline* AssetPipeline = GetGenericAssetPipeline(GeneratedPipelines);
250 Если (AssetPipeline)
252   Записывает в AssetPipeline->MeshPipeline->bImportStaticMeshes значение false
253   Записывает в AssetPipeline->MeshPipeline->bImportSkeletalMeshes значение false
254   Записывает в AssetPipeline->MaterialPipeline->MaterialImport значение EInterchangeMaterialImportOption::ImportAsMaterialInstances
255 Операция — ;
257 Объявляет — UInterchangeMegascansPipeline* MegascanPipeline = GetMegascanPipeline(GeneratedPipelines);
258 Если (MegascanPipeline)
260   Записывает в MegascanPipeline->MegascanImportType значение EMegascanImportType::Surface
263 Объявляет — FImportAssetParameters ImportAssetParameters;
264 Записывает в ImportAssetParameters.bIsAutomated значение true
265 Записывает в ImportAssetParameters.OverridePipelines значение TArray<FSoftObjectPath>(GeneratedPipelines)
267 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
268 Объявляет — const UE::Interchange::FAssetImportResultRef Result = InterchangeManager.ImportAssetAsync(DestinationPath, InSourceData, ImportAssetParameters);
269 Вызывает Result->OnDone( [OnDone, Pipelines = MoveTemp(GeneratedPipelines)](const UE::Interchange::FImportResult& Result) { const UE::Interchange::FImportResult::EStatus Status = Result.GetStatus(); if (Status == UE::Interchange::FImportResult::EStatus::Done) { OnDone(Result.GetImportedObjects()); } else if (Status == UE::Interchange::FImportResult::EStatus::Invalid) { OnDone({}); } if (Status == UE::Interchange::FImportResult::EStatus::Done || Status == UE::Interchange::FImportResult::EStatus::Invalid) { for (UInterchangePipelineBase* const Pipeline : Pipelines) { Pipeline->RemoveFromRoot(); } } } )
```

<a id="sym-404716"></a>

## FQuixelGltfImporter::ImportGltfSurfaceAsset::__anon5947192c0502

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 271 · function

```
FQuixelGltfImporter::ImportGltfSurfaceAsset::__anon5947192c0502(const UE::Interchange::FImportResult& Result)
```

Лямбда AST · строки 271–288

```
270 Захват лямбды — [OnDone, Pipelines = MoveTemp(GeneratedPipelines)]
272 Объявляет — const UE::Interchange::FImportResult::EStatus Status = Result.GetStatus();
273 Если (Status == UE::Interchange::FImportResult::EStatus::Done)
275   Вызывает OnDone(Result.GetImportedObjects())
277 Иначе
277   Если (Status == UE::Interchange::FImportResult::EStatus::Invalid)
279     Вызывает OnDone({})
281 Если (Status == UE::Interchange::FImportResult::EStatus::Done || Status == UE::Interchange::FImportResult::EStatus::Invalid)
283   Перебор — for (UInterchangePipelineBase* const Pipeline : Pipelines)
285     Вызывает Pipeline->RemoveFromRoot()
```

<a id="sym-404717"></a>

## FQuixelGltfImporter::ImportGltfPlantAsset

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 292 · function

```
void FQuixelGltfImporter::ImportGltfPlantAsset(const FString & SourcePath,const FString & DestinationPath,const bool bBuildNanite,TFunction<void (const TArray<UObject * > &)> OnDone)
```

AST · строки 292–356

```
294 Объявляет — const UInterchangeSourceData* InSourceData = UInterchangeManager::CreateSourceData(SourcePath);
296 Объявляет — TArray<UInterchangePipelineBase*> GeneratedPipelines;
297 Вызывает GeneratePipelines(GetPipelinesForSourceData(InSourceData), GeneratedPipelines)
298 Объявляет — UInterchangeGenericAssetsPipeline* AssetPipeline = GetGenericAssetPipeline(GeneratedPipelines);
299 Если (AssetPipeline)
301   Записывает в AssetPipeline->MeshPipeline->bImportStaticMeshes значение true
302   Записывает в AssetPipeline->MeshPipeline->bImportSkeletalMeshes значение false
304   Записывает в AssetPipeline->MeshPipeline->bBuildNanite значение bBuildNanite
305   Записывает в AssetPipeline->CommonMeshesProperties->bRecomputeNormals значение true
306   Записывает в AssetPipeline->CommonMeshesProperties->bComputeWeightedNormals значение true
307   Записывает в AssetPipeline->MaterialPipeline->MaterialImport значение EInterchangeMaterialImportOption::ImportAsMaterialInstances
308   Записывает в AssetPipeline->MaterialPipeline->TexturePipeline->bFlipNormalMapGreenChannel значение true
310   Ветка препроцессора — #if (ENGINE_MAJOR_VERSION >=5 && ENGINE_MINOR_VERSION >= 5)
311     Записывает в AssetPipeline->MeshPipeline->bCollision значение false
312     Ветка препроцессора — #else
313       Записывает в AssetPipeline->MeshPipeline->bImportCollision значение false
317 Объявляет — UInterchangeMegascansPipeline* MegascanPipeline = GetMegascanPipeline(GeneratedPipelines);
318 Если (MegascanPipeline)
320   Записывает в MegascanPipeline->MegascanImportType значение EMegascanImportType::Plant
323 Объявляет — FImportAssetParameters ImportAssetParameters;
324 Записывает в ImportAssetParameters.bIsAutomated значение true
325 Записывает в ImportAssetParameters.OverridePipelines значение TArray<FSoftObjectPath>(GeneratedPipelines)
326 Вызывает ImportAssetParameters.OnAssetsImportDoneNative.BindLambda( [DestinationPath](const TArray<UObject*>& ImportedObjects) { SetupGlobalFoliageActor(DestinationPath); } )
333 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
334 Объявляет — const UE::Interchange::FAssetImportResultRef Result = InterchangeManager.ImportAssetAsync(DestinationPath, InSourceData, ImportAssetParameters);
335 Вызывает Result->OnDone( [OnDone, Pipelines = MoveTemp(GeneratedPipelines)](const UE::Interchange::FImportResult& Result) { const UE::Interchange::FImportResult::EStatus Status = Result.GetStatus(); if (Status == UE::Interchange::FImportResult::EStatus::Done) { OnDone(Result.GetImportedObjects()); } else if (Status == UE::Interchange::FImportResult::EStatus::Invalid) { OnDone({}); } if (Status == UE::Interchange::FImportResult::EStatus::Done || Status == UE::Interchange::FImportResult::EStatus::Invalid) { for (UInterchangePipelineBase* const Pipeline : Pipelines) { Pipeline->RemoveFromRoot(); } } } )
```

<a id="sym-404718"></a>

## FQuixelGltfImporter::ImportGltfPlantAsset::__anon5947192c0602

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 328 · function

```
FQuixelGltfImporter::ImportGltfPlantAsset::__anon5947192c0602(const TArray<UObject*>& ImportedObjects)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [DestinationPath]
329 Вызывает SetupGlobalFoliageActor(DestinationPath)
```

<a id="sym-404719"></a>

## FQuixelGltfImporter::ImportGltfPlantAsset::__anon5947192c0702

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 337 · function

```
FQuixelGltfImporter::ImportGltfPlantAsset::__anon5947192c0702(const UE::Interchange::FImportResult& Result)
```

Лямбда AST · строки 337–354

```
336 Захват лямбды — [OnDone, Pipelines = MoveTemp(GeneratedPipelines)]
338 Объявляет — const UE::Interchange::FImportResult::EStatus Status = Result.GetStatus();
339 Если (Status == UE::Interchange::FImportResult::EStatus::Done)
341   Вызывает OnDone(Result.GetImportedObjects())
343 Иначе
343   Если (Status == UE::Interchange::FImportResult::EStatus::Invalid)
345     Вызывает OnDone({})
347 Если (Status == UE::Interchange::FImportResult::EStatus::Done || Status == UE::Interchange::FImportResult::EStatus::Invalid)
349   Перебор — for (UInterchangePipelineBase* const Pipeline : Pipelines)
351     Вызывает Pipeline->RemoveFromRoot()
```

<a id="sym-404720"></a>

## FQuixelGltfImporter::ImportGltf3DAsset

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 358 · function

```
void FQuixelGltfImporter::ImportGltf3DAsset(const FString & SourcePath,const FString & DestinationPath,TFunction<void (const TArray<UObject * > &)> OnDone)
```

AST · строки 358–406

```
360 Объявляет — const UInterchangeSourceData* InSourceData = UInterchangeManager::CreateSourceData(SourcePath);
362 Объявляет — TArray<UInterchangePipelineBase*> GeneratedPipelines;
363 Вызывает GeneratePipelines(GetPipelinesForSourceData(InSourceData), GeneratedPipelines)
364 Объявляет — UInterchangeGenericAssetsPipeline* AssetPipeline = GetGenericAssetPipeline(GeneratedPipelines);
365 Если (AssetPipeline)
367   Записывает в AssetPipeline->MeshPipeline->bImportStaticMeshes значение true
368   Записывает в AssetPipeline->MeshPipeline->bImportSkeletalMeshes значение false
369   Записывает в AssetPipeline->MeshPipeline->bBuildNanite значение true
370   Записывает в AssetPipeline->MaterialPipeline->MaterialImport значение EInterchangeMaterialImportOption::ImportAsMaterialInstances
373 Объявляет — UInterchangeMegascansPipeline* MegascanPipeline = GetMegascanPipeline(GeneratedPipelines);
374 Если (MegascanPipeline)
376   Записывает в MegascanPipeline->MegascanImportType значение EMegascanImportType::Model3D
379 Объявляет — FImportAssetParameters ImportAssetParameters;
380 Записывает в ImportAssetParameters.bIsAutomated значение true
381 Записывает в ImportAssetParameters.OverridePipelines значение TArray<FSoftObjectPath>(GeneratedPipelines)
383 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
384 Объявляет — const UE::Interchange::FAssetImportResultRef Result = InterchangeManager.ImportAssetAsync(DestinationPath, InSourceData, ImportAssetParameters);
385 Вызывает Result->OnDone( [OnDone, Pipelines = MoveTemp(GeneratedPipelines)](const UE::Interchange::FImportResult& Result) { const UE::Interchange::FImportResult::EStatus Status = Result.GetStatus(); if (Status == UE::Interchange::FImportResult::EStatus::Done) { OnDone(Result.GetImportedObjects()); } else if (Status == UE::Interchange::FImportResult::EStatus::Invalid) { OnDone({}); } if (Status == UE::Interchange::FImportResult::EStatus::Done || Status == UE::Interchange::FImportResult::EStatus::Invalid) { for (UInterchangePipelineBase* const Pipeline : Pipelines) { Pipeline->RemoveFromRoot(); } } } )
```

<a id="sym-404721"></a>

## FQuixelGltfImporter::ImportGltf3DAsset::__anon5947192c0802

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.cpp, строка 387 · function

```
FQuixelGltfImporter::ImportGltf3DAsset::__anon5947192c0802(const UE::Interchange::FImportResult& Result)
```

Лямбда AST · строки 387–404

```
386 Захват лямбды — [OnDone, Pipelines = MoveTemp(GeneratedPipelines)]
388 Объявляет — const UE::Interchange::FImportResult::EStatus Status = Result.GetStatus();
389 Если (Status == UE::Interchange::FImportResult::EStatus::Done)
391   Вызывает OnDone(Result.GetImportedObjects())
393 Иначе
393   Если (Status == UE::Interchange::FImportResult::EStatus::Invalid)
395     Вызывает OnDone({})
397 Если (Status == UE::Interchange::FImportResult::EStatus::Done || Status == UE::Interchange::FImportResult::EStatus::Invalid)
399   Перебор — for (UInterchangePipelineBase* const Pipeline : Pipelines)
401     Вызывает Pipeline->RemoveFromRoot()
```

<a id="sym-404722"></a>

## FQuixelGltfImporter::SetupGlobalFoliageActor

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.h, строка 11 · prototype

```
void FQuixelGltfImporter::SetupGlobalFoliageActor(const FString & ImportPath)
```

[Разбор связанной реализации](symbols-0405.md#sym-404704)

<a id="sym-404723"></a>

## FQuixelGltfImporter::GetPipelinesForSourceData

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.h, строка 13 · prototype

```
TArray<FSoftObjectPath> FQuixelGltfImporter::GetPipelinesForSourceData(const UInterchangeSourceData * InSourceData)
```

[Разбор связанной реализации](symbols-0405.md#sym-404705)

<a id="sym-404724"></a>

## FQuixelGltfImporter::GeneratePipelines

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.h, строка 14 · prototype

```
void FQuixelGltfImporter::GeneratePipelines(const TArray<FSoftObjectPath> & OriginalPipelines,TArray<UInterchangePipelineBase * > & GeneratedPipelines)
```

[Разбор связанной реализации](symbols-0405.md#sym-404706)

<a id="sym-404725"></a>

## FQuixelGltfImporter::GetGenericAssetPipeline

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.h, строка 15 · prototype

```
class:UInterchangeGenericAssetsPipeline * FQuixelGltfImporter::GetGenericAssetPipeline(const TArray<UInterchangePipelineBase * > & GeneratedPipelines)
```

[Разбор связанной реализации](symbols-0405.md#sym-404707)

<a id="sym-404726"></a>

## FQuixelGltfImporter::GetMegascanPipeline

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.h, строка 16 · prototype

```
class:UInterchangeMegascansPipeline * FQuixelGltfImporter::GetMegascanPipeline(const TArray<UInterchangePipelineBase * > & GeneratedPipelines)
```

[Разбор связанной реализации](symbols-0405.md#sym-404709)

<a id="sym-404727"></a>

## FQuixelGltfImporter::ImportGltfDecalAsset

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.h, строка 19 · prototype

```
void FQuixelGltfImporter::ImportGltfDecalAsset(const FString & SourcePath,const FString & DestinationPath,TFunction<void (const TArray<UObject * > &)> OnDone)
```

[Разбор связанной реализации](symbols-0405.md#sym-404711)

<a id="sym-404728"></a>

## FQuixelGltfImporter::ImportGltfImperfectionAsset

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.h, строка 20 · prototype

```
void FQuixelGltfImporter::ImportGltfImperfectionAsset(const FString & SourcePath,const FString & DestinationPath,TFunction<void (const TArray<UObject * > &)> OnDone)
```

[Разбор связанной реализации](symbols-0405.md#sym-404713)

<a id="sym-404729"></a>

## FQuixelGltfImporter::ImportGltfSurfaceAsset

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.h, строка 21 · prototype

```
void FQuixelGltfImporter::ImportGltfSurfaceAsset(const FString & SourcePath,const FString & DestinationPath,TFunction<void (const TArray<UObject * > &)> OnDone)
```

[Разбор связанной реализации](symbols-0405.md#sym-404715)

<a id="sym-404730"></a>

## FQuixelGltfImporter::ImportGltfPlantAsset

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.h, строка 22 · prototype

```
void FQuixelGltfImporter::ImportGltfPlantAsset(const FString & SourcePath,const FString & DestinationPath,const bool bBuildNanite,TFunction<void (const TArray<UObject * > &)> OnDone)
```

[Разбор связанной реализации](symbols-0405.md#sym-404717)

<a id="sym-404731"></a>

## FQuixelGltfImporter::ImportGltf3DAsset

Plugins/Fab/Source/Fab/Private/Importers/QuixelGLTFImporter.h, строка 23 · prototype

```
void FQuixelGltfImporter::ImportGltf3DAsset(const FString & SourcePath,const FString & DestinationPath,TFunction<void (const TArray<UObject * > &)> OnDone)
```

[Разбор связанной реализации](symbols-0405.md#sym-404720)

<a id="sym-404732"></a>

## SNotificationProgressWidget::SLATE_BEGIN_ARGS

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 23 · function

```
SNotificationProgressWidget::SLATE_BEGIN_ARGS(SNotificationProgressWidget)
```

AST · строки 23–26

```
24 Инициализирует — : _ProgressText(FText::FromString("Downloading Content")) , _HasButton(false)
26 Пустое тело функции.
```

<a id="sym-404733"></a>

## SNotificationProgressWidget::SLATE_ARGUMENT

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 28 · prototype

```
SNotificationProgressWidget::SLATE_ARGUMENT(FText,ProgressText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-404734"></a>

## SNotificationProgressWidget::SLATE_ARGUMENT

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 29 · prototype

```
SNotificationProgressWidget::SLATE_ARGUMENT(bool,HasButton)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-404735"></a>

## SNotificationProgressWidget::SLATE_ARGUMENT

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 30 · prototype

```
SNotificationProgressWidget::SLATE_ARGUMENT(FText,ButtonText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-404736"></a>

## SNotificationProgressWidget::SLATE_ARGUMENT

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 31 · prototype

```
SNotificationProgressWidget::SLATE_ARGUMENT(FText,ButtonToolTip)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-404737"></a>

## SNotificationProgressWidget::SLATE_EVENT

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 32 · prototype

```
SNotificationProgressWidget::SLATE_EVENT(FOnClicked,OnButtonClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-404738"></a>

## SNotificationProgressWidget::Construct

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 36 · function

```
void SNotificationProgressWidget::Construct(const FArguments & InArgs)
```

AST · строки 36–82

```
38 Операция — ChildSlot[ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(InArgs._ProgressText) .AutoWrapText(true) .Font(FAppStyle::Get().GetFontStyle("NotificationList.FontBold")) ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(9) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) [ SAssignNew(ProgressBar, SProgressBar) .Percent(100.0f) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(PercentText, STextBlock) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ SAssignNew(CancelButton, SButton) .Text(InArgs._ButtonText) .IsEnabled(InArgs._HasButton) .ToolTipText(InArgs._ButtonToolTip) .OnClicked(InArgs._OnButtonClicked) ] ] ]
```

<a id="sym-404739"></a>

## SNotificationProgressWidget::SetProgressPercent

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 84 · function

```
void SNotificationProgressWidget::SetProgressPercent(const float Percent)
```

AST · строки 84–89

```
86 Вызывает ProgressBar->SetPercent(Percent / 100)
87 Вызывает PercentText->SetText(FText::AsPercent(Percent / 100.0f))
88 Вызывает PercentText->SetColorAndOpacity(Percent <= 55.0f ? FLinearColor::White : FLinearColor::Black)
```

<a id="sym-404740"></a>

## SNotificationProgressWidget::DisableCancel

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 91 · function

```
void SNotificationProgressWidget::DisableCancel()
```

Передаёт управление CancelButton->SetEnabled с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает CancelButton->SetEnabled(false)
```

<a id="sym-404741"></a>

## SNotificationProgressWidget::OnSetCompletionState

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 97 · function

```
void SNotificationProgressWidget::OnSetCompletionState(SNotificationItem::ECompletionState)
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-404742"></a>

## SNotificationProgressWidget::AsWidget

Plugins/Fab/Source/Fab/Private/NotificationProgressWidget.h, строка 100 · function

```
TSharedRef<SWidget> SNotificationProgressWidget::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает AsShared()
```

<a id="sym-404743"></a>

## UInterchangeInstancedFoliageTypeFactory::GetFactoryClass

Plugins/Fab/Source/Fab/Private/Pipelines/Factories/InterchangeInstancedFoliageTypeFactory.cpp, строка 16 · function

```
UClass * UInterchangeInstancedFoliageTypeFactory::GetFactoryClass() const
```

Возвращает результат UFoliageType_InstancedStaticMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UFoliageType_InstancedStaticMesh::StaticClass()
```

<a id="sym-404744"></a>

## UInterchangeInstancedFoliageTypeFactory::BeginImportAsset_GameThread

Plugins/Fab/Source/Fab/Private/Pipelines/Factories/InterchangeInstancedFoliageTypeFactory.cpp, строка 21 · function

```
UInterchangeFactoryBase::FImportAssetResult UInterchangeInstancedFoliageTypeFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

AST · строки 21–75

```
23 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeInstancedFoliageTypeFactory::BeginImportAsset_GameThread)
25 Вызывает Super::BeginImportAsset_GameThread(Arguments)
26 Объявляет — FImportAssetResult ImportAssetResult;
28 Объявляет — UFoliageType_InstancedStaticMesh* ImportedObject = nullptr;
30 Объявляет — auto CouldNotCreateDemoObjectLog = [this, &Arguments, &ImportAssetResult](const FString& Info) { UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>(); Message->SourceAssetName = Arguments.SourceData->GetFilename(); Message->DestinationAssetName = Arguments.AssetName; Message->AssetType = GetFactoryClass(); Message->Text = FText::FromString( FString::Printf(TEXT("UInterchangeInstancedFoliageTypeFactory: Could not create UFoliageType_InstancedStaticMesh asset %s. Reason: %s"), *Arguments.AssetName, *Info) ); ImportAssetResult.bIsFactorySkipAsset = true; };
42 Объявляет — const UInterchangeInstancedFoliageTypeFactoryNode* DemoObjectFactoryNode = Cast<UInterchangeInstancedFoliageTypeFactoryNode>(Arguments.AssetNode);
43 Если (!DemoObjectFactoryNode)
45   Вызывает CouldNotCreateDemoObjectLog(TEXT("Asset node parameter is null."))
46   Возвращает ImportAssetResult
49 Объявляет — const UClass* InstancedFoliageTypeClass = Arguments.AssetNode->GetObjectClass();
50 Если (!InstancedFoliageTypeClass || !InstancedFoliageTypeClass->IsChildOf(UFoliageType_InstancedStaticMesh::StaticClass()))
52   Вызывает CouldNotCreateDemoObjectLog(TEXT("Asset node parameter class doesn't derive from UFoliageType_InstancedStaticMesh."))
53   Возвращает ImportAssetResult
56 Объявляет — FSoftObjectPath ReferenceObject;
57 Если (Arguments.AssetNode->GetCustomReferenceObject(ReferenceObject))
59   Записывает в ImportedObject значение Cast<UFoliageType_InstancedStaticMesh>(ReferenceObject.TryLoad())
61 Если (!ImportedObject)
63   Записывает в ImportedObject значение NewObject<UFoliageType_InstancedStaticMesh>(Arguments.Parent, InstancedFoliageTypeClass, *Arguments.AssetName, RF_Public | RF_Standalone)
66 Если (!ImportedObject)
68   Вызывает CouldNotCreateDemoObjectLog(TEXT("UFoliageType_InstancedStaticMeshObject creation fail."))
69   Возвращает ImportAssetResult
72 Записывает в ImportAssetResult.ImportedObject значение ImportedObject
74 Возвращает ImportAssetResult
```

<a id="sym-404745"></a>

## UInterchangeInstancedFoliageTypeFactory::BeginImportAsset_GameThread::__anon0c4dbc1a0102

Plugins/Fab/Source/Fab/Private/Pipelines/Factories/InterchangeInstancedFoliageTypeFactory.cpp, строка 31 · function

```
UInterchangeInstancedFoliageTypeFactory::BeginImportAsset_GameThread::__anon0c4dbc1a0102(const FString& Info)
```

Лямбда AST · строки 31–40

```
30 Захват лямбды — [this, &Arguments, &ImportAssetResult]
32 Объявляет — UInterchangeResultError_Generic* Message = AddMessage<UInterchangeResultError_Generic>();
33 Записывает в Message->SourceAssetName значение Arguments.SourceData->GetFilename()
34 Записывает в Message->DestinationAssetName значение Arguments.AssetName
35 Записывает в Message->AssetType значение GetFactoryClass()
36 Записывает в Message->Text значение FText::FromString( FString::Printf(TEXT("UInterchangeInstancedFoliageTypeFactory: Could not create UFoliageType_InstancedStaticMesh asset %s. Reason: %s"), *Arguments.AssetName, *Info) )
39 Записывает в ImportAssetResult.bIsFactorySkipAsset значение true
```

<a id="sym-404746"></a>

## UInterchangeInstancedFoliageTypeFactory::SetupObject_GameThread

Plugins/Fab/Source/Fab/Private/Pipelines/Factories/InterchangeInstancedFoliageTypeFactory.cpp, строка 77 · function

```
void UInterchangeInstancedFoliageTypeFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

AST · строки 77–126

```
79 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeInstancedFoliageTypeFactory::SetupObject_GameThread)
81 Вызывает check(IsInGameThread())
83 Объявляет — UFoliageType_InstancedStaticMesh* InstancedFoliageType = Cast<UFoliageType_InstancedStaticMesh>(Arguments.ImportedObject);
84 Если (!InstancedFoliageType)
86   Завершает вызов без значения
89 Ветка препроцессора — #if WITH_EDITOR
91   Вызывает InstancedFoliageType->PreEditChange(nullptr)
93   Объявляет — const UInterchangeFactoryBaseNode* FactoryNode = Arguments.FactoryNode;
94   Вызывает FactoryNode->ApplyAllCustomAttributeToObject(InstancedFoliageType)
95   Если (const UInterchangeInstancedFoliageTypeFactoryNode* InstancedFoliageTypeFactoryNode = Cast<UInterchangeInstancedFoliageTypeFactoryNode>(FactoryNode))
97     Если (FString StaticMeshNodeUid; InstancedFoliageTypeFactoryNode->GetCustomStaticMesh(StaticMeshNodeUid))
99       Если (const UInterchangeStaticMeshFactoryNode* StaticMeshFactoryNode = Cast<UInterchangeStaticMeshFactoryNode>(Arguments.NodeContainer->GetNode(StaticMeshNodeUid)))
101         Если (FSoftObjectPath StaticMeshPath; StaticMeshFactoryNode->GetCustomReferenceObject(StaticMeshPath))
103           Вызывает InstancedFoliageType->SetStaticMesh(Cast<UStaticMesh>(StaticMeshPath.TryLoad()))
108     Объявляет — FVector2f Scale;
109     Если (InstancedFoliageTypeFactoryNode->GetCustomScaleX(Scale))
111       Записывает в InstancedFoliageType->ScaleX значение FFloatInterval(Scale.X, Scale.Y)
113     Если (InstancedFoliageTypeFactoryNode->GetCustomScaleY(Scale))
115       Записывает в InstancedFoliageType->ScaleY значение FFloatInterval(Scale.X, Scale.Y)
117     Если (InstancedFoliageTypeFactoryNode->GetCustomScaleZ(Scale))
119       Записывает в InstancedFoliageType->ScaleZ значение FFloatInterval(Scale.X, Scale.Y)
125 Вызывает Super::SetupObject_GameThread(Arguments)
```

<a id="sym-404747"></a>

## UInterchangeInstancedFoliageTypeFactory::GetFactoryClass

Plugins/Fab/Source/Fab/Private/Pipelines/Factories/InterchangeInstancedFoliageTypeFactory.h, строка 17 · prototype

```
UClass * UInterchangeInstancedFoliageTypeFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404743)

<a id="sym-404748"></a>

## UInterchangeInstancedFoliageTypeFactory::GetFactoryAssetType

Plugins/Fab/Source/Fab/Private/Pipelines/Factories/InterchangeInstancedFoliageTypeFactory.h, строка 18 · function

```
EInterchangeFactoryAssetType UInterchangeInstancedFoliageTypeFactory::GetFactoryAssetType()
```

AST · строки 18–18

```
18 Возвращает EInterchangeFactoryAssetType::Meshes
```

<a id="sym-404749"></a>

## UInterchangeInstancedFoliageTypeFactory::BeginImportAsset_GameThread

Plugins/Fab/Source/Fab/Private/Pipelines/Factories/InterchangeInstancedFoliageTypeFactory.h, строка 19 · prototype

```
FImportAssetResult UInterchangeInstancedFoliageTypeFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0405.md#sym-404744)

<a id="sym-404750"></a>

## UInterchangeInstancedFoliageTypeFactory::SetupObject_GameThread

Plugins/Fab/Source/Fab/Private/Pipelines/Factories/InterchangeInstancedFoliageTypeFactory.h, строка 20 · prototype

```
void UInterchangeInstancedFoliageTypeFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0405.md#sym-404746)

<a id="sym-404751"></a>

## UInterchangeMegascansPipeline::UInterchangeMegascansPipeline

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 59 · function

```
UInterchangeMegascansPipeline::UInterchangeMegascansPipeline()
```

AST · строки 59–62

```
60 Инициализирует — : MegascanImportType(EMegascanImportType::Model3D) , MegascansMaterialParentSettings(GetMutableDefault<UMegascansMaterialParentSettings>())
62 Пустое тело функции.
```

<a id="sym-404752"></a>

## UInterchangeMegascansPipeline::ExecutePipeline

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 64 · function

```
void UInterchangeMegascansPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * NodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

AST с фрагментами · строки 64–175

```
73 Вызывает Super::ExecutePipeline( NodeContainer, SourceDatas #if ENGINE_MAJOR_VERSION== 5 && ENGINE_MINOR_VERSION > 3 , ContentBasePath #endif )
82 Записывает в BaseNodeContainer значение NodeContainer
84 Объявляет — const UInterchangeSourceData* const* GltfSourceData = SourceDatas.FindByPredicate( [](const UInterchangeSourceData* SourceData) { return FPaths::GetExtension(SourceData->GetFilename()) == "gltf"; } );
90 Если (!GltfSourceData)
92   Завершает вызов без значения
95 Если (!LoadGltfSource((*GltfSourceData)->GetFilename()))
97   Завершает вызов без значения
100 Если (const TSharedPtr<FJsonObject>* GltfExtras; GltfJson->TryGetObjectField(TEXT("extras"), GltfExtras))
102   Вызывает GltfExtras->Get()->TryGetNumberField(TEXT("tier"), reinterpret_cast<int8&>(MegascanAssetTier))
105 Записывает в TextureFactoryNodes значение GetNodesOfType<UInterchangeTextureFactoryNode>()
106 Записывает в StaticMeshFactoryNodes значение GetNodesOfType<UInterchangeStaticMeshFactoryNode>()
107 Записывает в MaterialInstanceFactoryNodes значение GetNodesOfType<UInterchangeMaterialInstanceFactoryNode>()
109 Вызывает ForEachGltfTexture( [&](const FString& TextureName, const TSharedPtr<FJsonObject>& Texture) { UInterchangeTextureFactoryNode* TextureFactoryNode = FindTextureFactoryNodeByName(TextureName); if (TextureFactoryNode == nullptr) { return; } if (const TSharedPtr<FJsonObject>* TextureExtras; Texture->TryGetObjectField(TEXT("extras"), TextureExtras)) { SetupTextureParams(TextureFactoryNode, *TextureExtras); } } )
125 Вызывает ForEachGltfMaterial( [&](const FString& MaterialName, const TSharedPtr<FJsonObject>& Material) { FString MaterialType; if (MegascanImportType == EMegascanImportType::Plant && MaterialName.EndsWith("_Billboard", ESearchCase::CaseSensitive)) MaterialType = "billboard"; UInterchangeMaterialInstanceFactoryNode* MaterialInstanceFactoryNode = FindMaterialInstanceFactoryNodeByName(MaterialName); if (MaterialInstanceFactoryNode == nullptr) { return; } SetupMaterial(MaterialInstanceFactoryNode); if (const TSharedPtr<FJsonObject>* MaterialExtras; Material->TryGetObjectField(TEXT("extras"), MaterialExtras)) { MaterialExtras->Get()->TryGetStringField(TEXT("type"), MaterialType); SetupMaterialParams(MaterialInstanceFactoryNode, *MaterialExtras); } SetupMaterialParents(MaterialInstanceFactoryNode, MaterialType); } )
148 Вызывает ForEachGltfMesh( [&](const FString& MeshName, const TSharedPtr<FJsonObject>& Mesh) { UInterchangeStaticMeshFactoryNode* StaticMeshFactoryNode = FindStaticMeshFactoryNodeByName(MeshName); if (StaticMeshFactoryNode == nullptr) { return; } SetupStaticMesh(StaticMeshFactoryNode); if (const TSharedPtr<FJsonObject>* MeshExtras; Mesh->TryGetObjectField(TEXT("extras"), MeshExtras)) { SetupStaticMeshParams(StaticMeshFactoryNode, *MeshExtras); } } )
165 Записывает в StaticMeshFactoryNodes значение GetNodesOfType<UInterchangeStaticMeshFactoryNode>()
166 Перебор — for (UInterchangeStaticMeshFactoryNode* MeshFactoryNode : StaticMeshFactoryNodes)
168   Вызывает UE::Interchange::MeshesUtilities::ReorderSlotMaterialDependencies(*MeshFactoryNode, *BaseNodeContainer)
170   Если (MegascanImportType == EMegascanImportType::Plant && MegascanAssetTier > EMegascanImportTier::Raw)
172     Вызывает SetupStaticMeshLodScreenSizes(MeshFactoryNode)
```

<a id="sym-404753"></a>

## UInterchangeMegascansPipeline::ExecutePipeline::__anonb8e8e2690102

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 86 · function

```
UInterchangeMegascansPipeline::ExecutePipeline::__anonb8e8e2690102(const UInterchangeSourceData* SourceData)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — []
87 Возвращает FPaths::GetExtension(SourceData->GetFilename()) == "gltf"
```

<a id="sym-404754"></a>

## UInterchangeMegascansPipeline::ExecutePipeline::__anonb8e8e2690202

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 111 · function

```
UInterchangeMegascansPipeline::ExecutePipeline::__anonb8e8e2690202(const FString& TextureName, const TSharedPtr<FJsonObject>& Texture)
```

Лямбда AST · строки 111–122

```
110 Захват лямбды — [&]
112 Объявляет — UInterchangeTextureFactoryNode* TextureFactoryNode = FindTextureFactoryNodeByName(TextureName);
113 Если (TextureFactoryNode == nullptr)
115   Завершает вызов без значения
118 Если (const TSharedPtr<FJsonObject>* TextureExtras; Texture->TryGetObjectField(TEXT("extras"), TextureExtras))
120   Вызывает SetupTextureParams(TextureFactoryNode, *TextureExtras)
```

<a id="sym-404755"></a>

## UInterchangeMegascansPipeline::ExecutePipeline::__anonb8e8e2690302

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 127 · function

```
UInterchangeMegascansPipeline::ExecutePipeline::__anonb8e8e2690302(const FString& MaterialName, const TSharedPtr<FJsonObject>& Material)
```

Лямбда AST · строки 127–145

```
126 Захват лямбды — [&]
128 Объявляет — FString MaterialType;
129 Если (MegascanImportType == EMegascanImportType::Plant && MaterialName.EndsWith("_Billboard", ESearchCase::CaseSensitive))
130   Записывает в MaterialType значение "billboard"
132 Объявляет — UInterchangeMaterialInstanceFactoryNode* MaterialInstanceFactoryNode = FindMaterialInstanceFactoryNodeByName(MaterialName);
133 Если (MaterialInstanceFactoryNode == nullptr)
135   Завершает вызов без значения
138 Вызывает SetupMaterial(MaterialInstanceFactoryNode)
139 Если (const TSharedPtr<FJsonObject>* MaterialExtras; Material->TryGetObjectField(TEXT("extras"), MaterialExtras))
141   Вызывает MaterialExtras->Get()->TryGetStringField(TEXT("type"), MaterialType)
142   Вызывает SetupMaterialParams(MaterialInstanceFactoryNode, *MaterialExtras)
144 Вызывает SetupMaterialParents(MaterialInstanceFactoryNode, MaterialType)
```

<a id="sym-404756"></a>

## UInterchangeMegascansPipeline::ExecutePipeline::__anonb8e8e2690402

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 150 · function

```
UInterchangeMegascansPipeline::ExecutePipeline::__anonb8e8e2690402(const FString& MeshName, const TSharedPtr<FJsonObject>& Mesh)
```

Лямбда AST · строки 150–162

```
149 Захват лямбды — [&]
151 Объявляет — UInterchangeStaticMeshFactoryNode* StaticMeshFactoryNode = FindStaticMeshFactoryNodeByName(MeshName);
152 Если (StaticMeshFactoryNode == nullptr)
154   Завершает вызов без значения
157 Вызывает SetupStaticMesh(StaticMeshFactoryNode)
158 Если (const TSharedPtr<FJsonObject>* MeshExtras; Mesh->TryGetObjectField(TEXT("extras"), MeshExtras))
160   Вызывает SetupStaticMeshParams(StaticMeshFactoryNode, *MeshExtras)
```

<a id="sym-404757"></a>

## UInterchangeMegascansPipeline::ExecutePostFactoryPipeline

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 177 · function

```
void UInterchangeMegascansPipeline::ExecutePostFactoryPipeline(const UInterchangeBaseNodeContainer * NodeContainer,const FString & NodeKey,UObject * CreatedAsset,const bool bIsAReimport)
```

AST · строки 177–203

```
184 Вызывает Super::ExecutePostFactoryPipeline(NodeContainer, NodeKey, CreatedAsset, bIsAReimport)
186 Если (bVirtualTexturesImported)
188   Завершает вызов без значения
191 Если (const UTexture* ImportedTexture = Cast<UTexture>(CreatedAsset))
193   Обновляет bVirtualTexturesImported операцией |= с ImportedTexture->VirtualTextureStreaming
196 Если (bVirtualTexturesImported)
198   Перебор — for (UInterchangeMaterialInstanceFactoryNode* MaterialInstanceFactoryNode : MaterialInstanceFactoryNodes)
200     Вызывает UpdateParentMaterial(MaterialInstanceFactoryNode, true, true)
```

<a id="sym-404758"></a>

## UInterchangeMegascansPipeline::LoadGltfSource

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 205 · function

```
bool UInterchangeMegascansPipeline::LoadGltfSource(const FString & SourceFile)
```

AST · строки 205–213

```
207 Если (FString GltfFileData; FFileHelper::LoadFileToString(GltfFileData, *SourceFile))
209   Записывает в GltfJson значение MakeShareable(new FJsonObject)
210   Возвращает FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(GltfFileData), GltfJson)
212 Возвращает false
```

<a id="sym-404759"></a>

## UInterchangeMegascansPipeline::ForEachGltfMaterial

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 215 · function

```
void UInterchangeMegascansPipeline::ForEachGltfMaterial(const TFunction<void (const FString &,const TSharedPtr<FJsonObject> &)> & Callback) const
```

AST · строки 215–225

```
217 Если (GltfJson == nullptr)
217   Завершает вызов без значения
218 Объявляет — const TArray<TSharedPtr<FJsonValue>>& Materials = GltfJson->GetArrayField(TEXT("materials"));
219 Перебор — for (const TSharedPtr<FJsonValue>& Material : Materials)
221   Объявляет — const TSharedPtr<FJsonObject>& MaterialObject = Material->AsObject();
222   Объявляет — const FString MaterialName = MaterialObject->GetStringField(TEXT("name"));
223   Вызывает Callback(MaterialName, MaterialObject)
```

<a id="sym-404760"></a>

## UInterchangeMegascansPipeline::ForEachGltfTexture

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 227 · function

```
void UInterchangeMegascansPipeline::ForEachGltfTexture(const TFunction<void (const FString &,const TSharedPtr<FJsonObject> &)> & Callback)
```

AST · строки 227–237

```
229 Если (GltfJson == nullptr)
229   Завершает вызов без значения
230 Объявляет — const TArray<TSharedPtr<FJsonValue>>& Images = GltfJson->GetArrayField(TEXT("images"));
231 Перебор — for (const TSharedPtr<FJsonValue>& Image : Images)
233   Объявляет — const TSharedPtr<FJsonObject>& ImageObject = Image->AsObject();
234   Объявляет — const FString ImageName = ImageObject->GetStringField(TEXT("name"));
235   Вызывает Callback(ImageName, ImageObject)
```

<a id="sym-404761"></a>

## UInterchangeMegascansPipeline::ForEachGltfMesh

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 239 · function

```
void UInterchangeMegascansPipeline::ForEachGltfMesh(const TFunction<void (const FString &,const TSharedPtr<FJsonObject> &)> & Callback)
```

AST · строки 239–249

```
241 Если (GltfJson == nullptr)
241   Завершает вызов без значения
242 Объявляет — const TArray<TSharedPtr<FJsonValue>>& MeshNodes = GltfJson->GetArrayField(TEXT("nodes"));
243 Перебор — for (const TSharedPtr<FJsonValue>& MeshNode : MeshNodes)
245   Объявляет — const TSharedPtr<FJsonObject>& MeshNodeObject = MeshNode->AsObject();
246   Объявляет — const FString MeshNodeName = MeshNodeObject->GetStringField(TEXT("name"));
247   Вызывает Callback(MeshNodeName, MeshNodeObject)
```

<a id="sym-404762"></a>

## UInterchangeMegascansPipeline::FindTextureFactoryNodeByName

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 251 · function

```
UInterchangeTextureFactoryNode * UInterchangeMegascansPipeline::FindTextureFactoryNodeByName(const FString & DisplayName) const
```

AST · строки 251–260

```
253 Объявляет — UInterchangeTextureFactoryNode* const* const FoundNode = TextureFactoryNodes.FindByPredicate( [&DisplayName](const UInterchangeTextureFactoryNode* Node) { return Node->GetDisplayLabel() == DisplayName; } );
259 Возвращает FoundNode ? *FoundNode : nullptr
```

<a id="sym-404763"></a>

## UInterchangeMegascansPipeline::FindTextureFactoryNodeByName::__anonb8e8e2690502

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 255 · function

```
UInterchangeMegascansPipeline::FindTextureFactoryNodeByName::__anonb8e8e2690502(const UInterchangeTextureFactoryNode* Node)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — [&DisplayName]
256 Возвращает Node->GetDisplayLabel() == DisplayName
```

<a id="sym-404764"></a>

## UInterchangeMegascansPipeline::FindStaticMeshFactoryNodeByName

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 262 · function

```
UInterchangeStaticMeshFactoryNode * UInterchangeMegascansPipeline::FindStaticMeshFactoryNodeByName(const FString & DisplayName) const
```

AST · строки 262–271

```
264 Объявляет — UInterchangeStaticMeshFactoryNode* const* const FoundNode = StaticMeshFactoryNodes.FindByPredicate( [&DisplayName](const UInterchangeStaticMeshFactoryNode* Node) { return Node->GetDisplayLabel() == DisplayName; } );
270 Возвращает FoundNode ? *FoundNode : nullptr
```

<a id="sym-404765"></a>

## UInterchangeMegascansPipeline::FindStaticMeshFactoryNodeByName::__anonb8e8e2690602

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 266 · function

```
UInterchangeMegascansPipeline::FindStaticMeshFactoryNodeByName::__anonb8e8e2690602(const UInterchangeStaticMeshFactoryNode* Node)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [&DisplayName]
267 Возвращает Node->GetDisplayLabel() == DisplayName
```

<a id="sym-404766"></a>

## UInterchangeMegascansPipeline::FindMaterialInstanceFactoryNodeByName

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 273 · function

```
UInterchangeMaterialInstanceFactoryNode * UInterchangeMegascansPipeline::FindMaterialInstanceFactoryNodeByName(const FString & DisplayName) const
```

AST · строки 273–282

```
275 Объявляет — UInterchangeMaterialInstanceFactoryNode* const* const FoundNode = MaterialInstanceFactoryNodes.FindByPredicate( [&DisplayName](const UInterchangeMaterialInstanceFactoryNode* Node) { return Node->GetDisplayLabel() == DisplayName; } );
281 Возвращает FoundNode ? *FoundNode : nullptr
```

<a id="sym-404767"></a>

## UInterchangeMegascansPipeline::FindMaterialInstanceFactoryNodeByName::__anonb8e8e2690702

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 277 · function

```
UInterchangeMegascansPipeline::FindMaterialInstanceFactoryNodeByName::__anonb8e8e2690702(const UInterchangeMaterialInstanceFactoryNode* Node)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [&DisplayName]
278 Возвращает Node->GetDisplayLabel() == DisplayName
```

<a id="sym-404768"></a>

## UInterchangeMegascansPipeline::FindSceneNodeInstancingMesh

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 284 · function

```
const UInterchangeSceneNode * UInterchangeMegascansPipeline::FindSceneNodeInstancingMesh(const UInterchangeStaticMeshFactoryNode * MeshFactoryNode) const
```

AST · строки 284–321

```
286 Объявляет — TArray<FString> TargetNodeUids;
287 Вызывает MeshFactoryNode->GetTargetNodeUids(TargetNodeUids)
289 Объявляет — FString MeshNodeUid;
290 Перебор — for (const FString& TargetNodeUid : TargetNodeUids)
292   Если (Cast<UInterchangeMeshNode>(BaseNodeContainer->GetNode(TargetNodeUid)))
294     Записывает в MeshNodeUid значение TargetNodeUid
295     Выходит из ближайшего цикла или switch — break;
299 Если (MeshNodeUid.IsEmpty())
301   Возвращает nullptr
304 Объявляет — const UInterchangeSceneNode* FoundSceneNode = nullptr;
305 Вызывает BaseNodeContainer->IterateNodesOfType<UInterchangeSceneNode>( [&](const FString& Uid, const UInterchangeSceneNode* SceneNode) { if (FoundSceneNode) { return; } FString AssetInstanceUid; if (SceneNode->GetCustomAssetInstanceUid(AssetInstanceUid) && AssetInstanceUid == MeshNodeUid) { FoundSceneNode = SceneNode; } } )
320 Возвращает FoundSceneNode
```

<a id="sym-404769"></a>

## UInterchangeMegascansPipeline::FindSceneNodeInstancingMesh::__anonb8e8e2690802

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 307 · function

```
UInterchangeMegascansPipeline::FindSceneNodeInstancingMesh::__anonb8e8e2690802(const FString& Uid, const UInterchangeSceneNode* SceneNode)
```

Лямбда AST · строки 307–318

```
306 Захват лямбды — [&]
308 Если (FoundSceneNode)
310   Завершает вызов без значения
313 Объявляет — FString AssetInstanceUid;
314 Если (SceneNode->GetCustomAssetInstanceUid(AssetInstanceUid) && AssetInstanceUid == MeshNodeUid)
316   Записывает в FoundSceneNode значение SceneNode
```

<a id="sym-404770"></a>

## UInterchangeMegascansPipeline::GetMaterialAtIndex

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 323 · function

```
const TSharedPtr<FJsonObject> * UInterchangeMegascansPipeline::GetMaterialAtIndex(uint32 Index) const
```

AST · строки 323–332

```
325 Объявляет — TSharedPtr<FJsonObject>* Material = nullptr;
326 Объявляет — const TArray<TSharedPtr<FJsonValue>> Materials = GltfJson->GetArrayField(TEXT("materials"));
327 Если (Materials.IsValidIndex(Index))
329   Вызывает Materials[Index]->TryGetObject(Material)
331 Возвращает Material
```

<a id="sym-404771"></a>

## UInterchangeMegascansPipeline::GetMegascanMaterialType

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 334 · function

```
EMegascanMaterialType UInterchangeMegascansPipeline::GetMegascanMaterialType(const UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode) const
```

AST · строки 334–340

```
336 Объявляет — int32 MaterialType = 0;
337 Вызывает MaterialInstanceFactoryNode->GetInt32Attribute(MEGASCAN_MATERIAL_TYPE_KEY, MaterialType)
339 Возвращает static_cast<EMegascanMaterialType>(MaterialType)
```

<a id="sym-404772"></a>

## UInterchangeMegascansPipeline::SetMegascanMaterialType

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 342 · function

```
bool UInterchangeMegascansPipeline::SetMegascanMaterialType(UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode,EMegascanMaterialType MaterialType) const
```

AST · строки 342–345

```
344 Возвращает MaterialInstanceFactoryNode->AddInt32Attribute(MEGASCAN_MATERIAL_TYPE_KEY, static_cast<int32>(MaterialType))
```

<a id="sym-404773"></a>

## UInterchangeMegascansPipeline::UpdateParentMaterial

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 347 · function

```
bool UInterchangeMegascansPipeline::UpdateParentMaterial(UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode,bool bVTMaterial,bool bUpdateReferencedObject)
```

AST · строки 347–372

```
349 Объявляет — const EMegascanMaterialType MaterialType = GetMegascanMaterialType(MaterialInstanceFactoryNode);
350 Если (MegascansMaterialParentSettings)
352   Если (const FMegascanMaterialPair* const ParentMaterialPair = MegascansMaterialParentSettings->MaterialParents.Find(MaterialType))
354     Объявляет — const TSoftObjectPtr<UMaterialInterface> ParentMaterial = bVTMaterial ? ParentMaterialPair->VTMaterial : ParentMaterialPair->StandardMaterial;
356     Если (bUpdateReferencedObject)
358       Если (FSoftObjectPath MaterialInstancePath; MaterialInstanceFactoryNode->GetCustomReferenceObject(MaterialInstancePath))
360         Объявляет — UObject* ImportedObject = MaterialInstancePath.TryLoad();
361         Если (UMaterialInstanceConstant* Material = Cast<UMaterialInstanceConstant>(ImportedObject))
363           Вызывает Material->SetParentEditorOnly(ParentMaterial.LoadSynchronous())
368     Возвращает MaterialInstanceFactoryNode->SetCustomParent(ParentMaterial.ToString())
371 Возвращает false
```

<a id="sym-404774"></a>

## UInterchangeMegascansPipeline::GetStaticMeshLodDataNodeUid

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 374 · function

```
FString UInterchangeMegascansPipeline::GetStaticMeshLodDataNodeUid(const UInterchangeMeshFactoryNode * MeshFactoryNode,int32 LodIndex)
```

AST · строки 374–379

```
376 Объявляет — const FString MeshFactoryUid = MeshFactoryNode->GetUniqueID();
377 Объявляет — const FString LODDataPrefix = TEXT("\\LodData") + (LodIndex > 0 ? FString::FromInt(LodIndex) : TEXT(""));
378 Возвращает LODDataPrefix + MeshFactoryUid
```

<a id="sym-404775"></a>

## UInterchangeMegascansPipeline::GetStaticMeshLodDataNodeDisplayName

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 381 · function

```
FString UInterchangeMegascansPipeline::GetStaticMeshLodDataNodeDisplayName(int32 LodIndex)
```

AST · строки 381–384

```
383 Возвращает TEXT("LodData") + FString::FromInt(LodIndex)
```

<a id="sym-404776"></a>

## UInterchangeMegascansPipeline::SetupMeshLod

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 386 · function

```
void UInterchangeMegascansPipeline::SetupMeshLod(UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode,const UInterchangeSceneNode * SceneNode,int32 LodIndex)
```

AST с фрагментами · строки 386–439

```
388 Объявляет — const FString StaticMeshFactoryUid = StaticMeshFactoryNode->GetUniqueID();
389 Объявляет — const FString StaticMeshLodDataNodeUid = GetStaticMeshLodDataNodeUid(StaticMeshFactoryNode, LodIndex);
391 Объявляет — UInterchangeStaticMeshLodDataNode* StaticMeshLodDataNode = Cast<UInterchangeStaticMeshLodDataNode>(BaseNodeContainer->GetFactoryNode(StaticMeshLodDataNodeUid));
392 Если (StaticMeshLodDataNode == nullptr)
394   Записывает в StaticMeshLodDataNode значение NewObject<UInterchangeStaticMeshLodDataNode>(BaseNodeContainer, NAME_None)
395   Вызывает BaseNodeContainer->SetupNode(StaticMeshLodDataNode, StaticMeshLodDataNodeUid, GetStaticMeshLodDataNodeDisplayName(LodIndex), EInterchangeNodeContainerType::FactoryData, StaticMeshFactoryUid)
396   Вызывает StaticMeshFactoryNode->AddLodDataUniqueId(StaticMeshLodDataNodeUid)
399 Объявляет — const FString SceneNodeUid = SceneNode->GetUniqueID();
402 Вызывает SceneNode->AddTargetNodeUid(StaticMeshFactoryUid)
404 Объявляет — FString MeshNodeUid;
405 Вызывает SceneNode->GetCustomAssetInstanceUid(MeshNodeUid)
406 Если (const UInterchangeMeshNode* MeshNode = Cast<UInterchangeMeshNode>(BaseNodeContainer->GetNode(MeshNodeUid)))
408   Объявляет — bool bBakeMeshes = true;
409   Объявляет — bool bBakePivotMeshes = false;
411   Если (CommonMeshesProperties.IsValid())
413     Записывает в bBakeMeshes значение CommonMeshesProperties->bBakeMeshes
414     Записывает в bBakePivotMeshes значение CommonMeshesProperties->bBakePivotMeshes
417   Объявляет — FTransform GlobalOffsetTransform = FTransform::Identity;
418   Если (UInterchangeCommonPipelineDataFactoryNode* CommonPipelineDataFactoryNode = UInterchangeCommonPipelineDataFactoryNode::GetUniqueInstance(BaseNodeContainer))
420     Вызывает CommonPipelineDataFactoryNode->GetCustomGlobalOffsetTransform(GlobalOffsetTransform)
423   Объявляет — FTransform CompleteSceneNodeTransform = UE::Interchange::Private::MeshHelper::CalculateCompleteSceneNodeTransform(BaseNodeContainer, SceneNode, bBakeMeshes, bBakePivotMeshes, GlobalOffsetTransform);
424   Вызывает StaticMeshLodDataNode->AddLODMeshData(FInterchangeLODMeshData(MeshNodeUid, CompleteSceneNodeTransform))
425   Вызывает StaticMeshFactoryNode->AddTargetNodeUid(MeshNodeUid)
427   Объявляет — TMap<FString, FString> SlotMaterialDependencies;
428   Вызывает MeshNode->GetSlotMaterialDependencies(SlotMaterialDependencies)
429   Вызывает UE::Interchange::MeshesUtilities::ApplySlotMaterialDependencies( *StaticMeshFactoryNode, SlotMaterialDependencies, *BaseNodeContainer #if ENGINE_MAJOR_VERSION == 5 && ENGINE_MINOR_VERSION > 3 , nullptr #endif )
```

<a id="sym-404777"></a>

## UInterchangeMegascansPipeline::SetFoliageType

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 441 · function

```
void UInterchangeMegascansPipeline::SetFoliageType(const UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode)
```

AST · строки 441–470

```
443 Объявляет — const FString StaticMeshFactoryNodeUid = StaticMeshFactoryNode->GetUniqueID();
444 Объявляет — const FString FoliageTypeNodeUid = UInterchangeInstancedFoliageTypeFactoryNode::GetNodeUidFromStaticMeshFactoryUid(StaticMeshFactoryNodeUid);
445 Объявляет — const FString FoliageTypeNodeDisplayLabel = StaticMeshFactoryNode->GetDisplayLabel().Replace(TEXT("SM_"), TEXT("FT_"), ESearchCase::CaseSensitive);
447 Объявляет — UInterchangeInstancedFoliageTypeFactoryNode* InstancedFoliageTypeFactoryNode = NewObject<UInterchangeInstancedFoliageTypeFactoryNode>(BaseNodeContainer, NAME_None);
448 Вызывает BaseNodeContainer->SetupNode(InstancedFoliageTypeFactoryNode, FoliageTypeNodeUid, FoliageTypeNodeDisplayLabel, EInterchangeNodeContainerType::FactoryData, StaticMeshFactoryNodeUid)
450 Объявляет — UInterchangeSourceNode* SourceNode = UInterchangeSourceNode::FindOrCreateUniqueInstance(BaseNodeContainer);
451 Вызывает UE::Interchange::PipelineHelper::FillSubPathFromSourceNode(InstancedFoliageTypeFactoryNode, SourceNode)
453 Вызывает StaticMeshFactoryNode->AddTargetNodeUid(FoliageTypeNodeUid)
454 Вызывает InstancedFoliageTypeFactoryNode->AddTargetNodeUid(StaticMeshFactoryNodeUid)
456 Вызывает InstancedFoliageTypeFactoryNode->AddFactoryDependencyUid(StaticMeshFactoryNodeUid)
458 Вызывает InstancedFoliageTypeFactoryNode->SetCustomSubPath("FoliageTypes")
459 Вызывает InstancedFoliageTypeFactoryNode->SetCustomStaticMesh(StaticMeshFactoryNodeUid)
460 Вызывает InstancedFoliageTypeFactoryNode->SetCustomScaling(EFoliageScaling::Free)
461 Вызывает InstancedFoliageTypeFactoryNode->SetCustomScaleX(FVector2f(0.8f, 1.2f))
462 Вызывает InstancedFoliageTypeFactoryNode->SetCustomScaleY(FVector2f(0.8f, 1.2f))
463 Вызывает InstancedFoliageTypeFactoryNode->SetCustomScaleZ(FVector2f(0.8f, 1.2f))
464 Вызывает InstancedFoliageTypeFactoryNode->SetCustomAlignToNormal(false)
465 Вызывает InstancedFoliageTypeFactoryNode->SetCustomRandomYaw(true)
466 Вызывает InstancedFoliageTypeFactoryNode->SetCustomRandomPitchAngle(3.0f)
467 Вызывает InstancedFoliageTypeFactoryNode->SetCustomAffectDistanceFieldLighting(false)
468 Если (MegascanAssetTier != EMegascanImportTier::Invalid)
469   Вызывает InstancedFoliageTypeFactoryNode->SetCustomWorldPositionOffsetDisableDistance(5000 - (1000 * static_cast<int8>(MegascanAssetTier)))
```

<a id="sym-404778"></a>

## UInterchangeMegascansPipeline::SetupTextureParams

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 472 · function

```
void UInterchangeMegascansPipeline::SetupTextureParams(UInterchangeTextureFactoryNode * TextureFactoryNode,const TSharedPtr<FJsonObject> & TextureParams)
```

AST · строки 472–526

```
474 Если (FString CompressionSettings; TextureParams->TryGetStringField(TEXT("compression"), CompressionSettings))
476   Если (CompressionSettings == "mask")
477     Вызывает TextureFactoryNode->SetCustomCompressionSettings(TC_Masks)
478   Иначе
478     Если (CompressionSettings == "displacement" || CompressionSettings == "alpha")
479       Вызывает TextureFactoryNode->SetCustomCompressionSettings(TC_Alpha)
482 Если (FString MigGenSettings; TextureParams->TryGetStringField(TEXT("mipgen"), MigGenSettings))
484   Если (MigGenSettings == "sharpen_4")
485     Вызывает TextureFactoryNode->SetCustomMipGenSettings(TMGS_Sharpen4)
486   Иначе
486     Если (MigGenSettings == "sharpen_6")
487       Вызывает TextureFactoryNode->SetCustomMipGenSettings(TMGS_Sharpen6)
490 Если (const TArray<TSharedPtr<FJsonValue>>* AlphaCoverage; TextureParams->TryGetArrayField(TEXT("alphaCoverage"), AlphaCoverage))
492   Если (AlphaCoverage->Num() >= 4)
494     Вызывает TextureFactoryNode->SetCustomAlphaCoverageThresholds( FVector4( AlphaCoverage->GetData()[0]->AsNumber(), AlphaCoverage->GetData()[1]->AsNumber(), AlphaCoverage->GetData()[2]->AsNumber(), AlphaCoverage->GetData()[3]->AsNumber() ) )
505 Если (bool bScaleMips; TextureParams->TryGetBoolField(TEXT("scaleMips"), bScaleMips))
507   Вызывает TextureFactoryNode->SetCustombDoScaleMipsForAlphaCoverage(bScaleMips)
510 Если (FString TextureSlot; TextureParams->TryGetStringField(TEXT("textureSlot"), TextureSlot))
512   Объявляет — int32 MaterialIndex = 0;
513   Вызывает TextureParams->TryGetNumberField(TEXT("materialIndex"), MaterialIndex)
514   Если (const TSharedPtr<FJsonObject>* MaterialObject = GetMaterialAtIndex(MaterialIndex))
516     Объявляет — const FString MaterialName = MaterialObject->Get()->GetStringField(TEXT("name"));
517     Если (UInterchangeMaterialInstanceFactoryNode* MaterialInstanceFactoryNode = FindMaterialInstanceFactoryNodeByName(MaterialName))
519       Объявляет — const FString ParameterName = UInterchangeShaderPortsAPI::MakeInputValueKey(TextureSlot);
520       Объявляет — const FString TextureFactoryUid = TextureFactoryNode->GetUniqueID();
521       Вызывает MaterialInstanceFactoryNode->AddStringAttribute(ParameterName, TextureFactoryUid)
522       Вызывает MaterialInstanceFactoryNode->AddFactoryDependencyUid(TextureFactoryUid)
```

<a id="sym-404779"></a>

## UInterchangeMegascansPipeline::SetupStaticMesh

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 528 · function

```
void UInterchangeMegascansPipeline::SetupStaticMesh(UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode)
```

AST · строки 528–560

```
530 Если (MegascanImportType == EMegascanImportType::Plant)
532   Вызывает StaticMeshFactoryNode->SetCustomMinLightmapResolution(128)
533   Вызывает StaticMeshFactoryNode->SetAttribute(MEGASCAN_MESH_GENERATE_DISTANCE_FIELD_KEY, true)
534   Вызывает StaticMeshFactoryNode->AddApplyAndFillDelegates<bool>( MEGASCAN_MESH_GENERATE_DISTANCE_FIELD_KEY, StaticMeshFactoryNode->GetObjectClass(), "bGenerateMeshDistanceField" )
540   Если (MegascanAssetTier == EMegascanImportTier::Raw)
542     Вызывает StaticMeshFactoryNode->SetAttribute(MEGASCAN_MESH_NANITE_PRESERVE_AREA_KEY, true)
543     Вызывает StaticMeshFactoryNode->AddApplyAndFillDelegates<bool>( MEGASCAN_MESH_NANITE_PRESERVE_AREA_KEY, StaticMeshFactoryNode->GetObjectClass(), "NaniteSettings.ShapePreservation" )
549   Иначе
551     Вызывает StaticMeshFactoryNode->SetCustomAutoComputeLODScreenSizes(false)
554   Объявляет — const FString StaticMeshDisplayName = StaticMeshFactoryNode->GetDisplayLabel();
555   Если (!StaticMeshDisplayName.Contains(TEXT("_LOD"), ESearchCase::CaseSensitive, ESearchDir::FromEnd))
557     Вызывает SetFoliageType(StaticMeshFactoryNode)
```

<a id="sym-404780"></a>

## UInterchangeMegascansPipeline::SetupStaticMeshLodScreenSizes

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 562 · function

```
void UInterchangeMegascansPipeline::SetupStaticMeshLodScreenSizes(UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode) const
```

AST · строки 562–591

```
564 Объявляет — TArray<FString> LodDataUniqueIds;
565 Вызывает StaticMeshFactoryNode->GetLodDataUniqueIds(LodDataUniqueIds)
567 Объявляет — const int32 NumLods = LodDataUniqueIds.Num();
568 Если (NumLods == 0)
570   Завершает вызов без значения
573 Объявляет — TArray<float> ScreenSizes;
574 Вызывает ScreenSizes.Reserve(NumLods)
575 Цикл — for (int32 LodIndex = 0; LodIndex < NumLods; ++LodIndex)
577   Вызывает ScreenSizes.Add(FMath::Pow(0.75f, LodIndex))
580 Объявляет — const float BillboardScreenSizes[] = { 0.03f, 0.05f, 0.10f };
585 Если (const int32 ScreenSizeIndex = static_cast<int8>(MegascanAssetTier) - 1; ScreenSizeIndex >= 0 && ScreenSizeIndex < UE_ARRAY_COUNT(BillboardScreenSizes))
587   Записывает в ScreenSizes.Last() значение BillboardScreenSizes[ScreenSizeIndex]
590 Вызывает StaticMeshFactoryNode->SetLODScreenSizes(ScreenSizes)
```

<a id="sym-404781"></a>

## UInterchangeMegascansPipeline::SetupStaticMeshParams

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 593 · function

```
void UInterchangeMegascansPipeline::SetupStaticMeshParams(const UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode,const TSharedPtr<FJsonObject> & MeshParams)
```

AST · строки 593–619

```
595 Если (const TSharedPtr<FJsonObject>* LodInfo; MeshParams->TryGetObjectField(TEXT("lod"), LodInfo))
597   Объявляет — const FString StaticMeshFactoryUid = StaticMeshFactoryNode->GetUniqueID();
598   Объявляет — const int32 LodIndex = LodInfo->Get()->GetNumberField(TEXT("index"));
599   Объявляет — const FString LodMeshName = LodInfo->Get()->GetStringField(TEXT("mesh"));
601   Объявляет — UInterchangeStaticMeshFactoryNode* ParentStaticMeshFactoryNode = FindStaticMeshFactoryNodeByName(LodMeshName);
602   Если (ParentStaticMeshFactoryNode == nullptr)
604     Вызывает FAB_LOG_ERROR("Failed to fold '%s' into LOD %d of '%s': parent static mesh not found. It will be imported as a standalone asset.", *StaticMeshFactoryNode->GetDisplayLabel(), LodIndex, *LodMeshName)
605     Завершает вызов без значения
608   Объявляет — const UInterchangeSceneNode* SceneNode = FindSceneNodeInstancingMesh(StaticMeshFactoryNode);
609   Если (SceneNode == nullptr)
611     Вызывает FAB_LOG_ERROR("Failed to fold '%s' into LOD %d of '%s': no scene node instancing this mesh was found. It will be imported as a standalone asset.", *StaticMeshFactoryNode->GetDisplayLabel(), LodIndex, *LodMeshName)
612     Завершает вызов без значения
615   Вызывает SetupMeshLod(ParentStaticMeshFactoryNode, SceneNode, LodIndex)
617   Вызывает BaseNodeContainer->RemoveFactoryNode(StaticMeshFactoryUid)
```

<a id="sym-404782"></a>

## UInterchangeMegascansPipeline::SetupMaterial

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 621 · function

```
void UInterchangeMegascansPipeline::SetupMaterial(UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode)
```

AST · строки 621–670

```
623 Если (MegascanImportType == EMegascanImportType::Plant && MegascanAssetTier == EMegascanImportTier::Raw)
625   Вызывает MaterialInstanceFactoryNode->SetAttribute(MEGASCAN_MATERIAL_BLEND_MODE_OVERRIDE_KEY, true)
626   Вызывает MaterialInstanceFactoryNode->AddApplyAndFillDelegates<bool>( MEGASCAN_MATERIAL_BLEND_MODE_OVERRIDE_KEY, UMaterialInstanceConstant::StaticClass(), "BasePropertyOverrides.bOverride_BlendMode" )
631   Вызывает MaterialInstanceFactoryNode->SetAttribute(MEGASCAN_MATERIAL_BLEND_MODE_VALUE_KEY, static_cast<int>(BLEND_Opaque))
632   Вызывает MaterialInstanceFactoryNode->AddApplyAndFillDelegates<int>( MEGASCAN_MATERIAL_BLEND_MODE_VALUE_KEY, MaterialInstanceFactoryNode->GetObjectClass(), "BasePropertyOverrides.BlendMode" )
639 Если (MegascanImportType == EMegascanImportType::Plant && MegascanAssetTier != EMegascanImportTier::Raw)
641   Вызывает MaterialInstanceFactoryNode->SetAttribute(MEGASCAN_MATERIAL_BLEND_MODE_OVERRIDE_KEY, true)
642   Вызывает MaterialInstanceFactoryNode->AddApplyAndFillDelegates<bool>( MEGASCAN_MATERIAL_BLEND_MODE_OVERRIDE_KEY, UMaterialInstanceConstant::StaticClass(), "BasePropertyOverrides.bOverride_BlendMode" )
647   Вызывает MaterialInstanceFactoryNode->SetAttribute(MEGASCAN_MATERIAL_BLEND_MODE_VALUE_KEY, static_cast<int>(BLEND_Masked))
648   Вызывает MaterialInstanceFactoryNode->AddApplyAndFillDelegates<int>( MEGASCAN_MATERIAL_BLEND_MODE_VALUE_KEY, MaterialInstanceFactoryNode->GetObjectClass(), "BasePropertyOverrides.BlendMode" )
655 Если (MegascanImportType == EMegascanImportType::Decal)
657   Вызывает MaterialInstanceFactoryNode->SetAttribute(MEGASCAN_MATERIAL_BLEND_MODE_OVERRIDE_KEY, true)
658   Вызывает MaterialInstanceFactoryNode->AddApplyAndFillDelegates<bool>( MEGASCAN_MATERIAL_BLEND_MODE_OVERRIDE_KEY, UMaterialInstanceConstant::StaticClass(), "BasePropertyOverrides.bOverride_BlendMode" )
663   Вызывает MaterialInstanceFactoryNode->SetAttribute(MEGASCAN_MATERIAL_BLEND_MODE_VALUE_KEY, static_cast<int>(BLEND_ColoredTransmittanceOnly))
664   Вызывает MaterialInstanceFactoryNode->AddApplyAndFillDelegates<int>( MEGASCAN_MATERIAL_BLEND_MODE_VALUE_KEY, MaterialInstanceFactoryNode->GetObjectClass(), "BasePropertyOverrides.BlendMode" )
```

<a id="sym-404783"></a>

## UInterchangeMegascansPipeline::SetupMaterialParams

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 672 · function

```
void UInterchangeMegascansPipeline::SetupMaterialParams(UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode,const TSharedPtr<FJsonObject> & MaterialParams)
```

AST · строки 672–744

```
674 Если (const TSharedPtr<FJsonObject>* Overrides; MaterialParams->TryGetObjectField(TEXT("overrides"), Overrides))
676   Если (const TSharedPtr<FJsonObject>* Displacement; Overrides->Get()->TryGetObjectField(TEXT("displacement"), Displacement))
678     Вызывает MaterialInstanceFactoryNode->SetAttribute(MEGASCAN_MATERIAL_DISPLACEMENT_OVERRIDE_KEY, true)
679     Вызывает MaterialInstanceFactoryNode->AddApplyAndFillDelegates<bool>( MEGASCAN_MATERIAL_DISPLACEMENT_OVERRIDE_KEY, UMaterialInstanceConstant::StaticClass(), "BasePropertyOverrides.bOverride_DisplacementScaling" )
685     Объявляет — const float Magnitude = Displacement->Get()->GetNumberField(TEXT("magnitude"));
686     Вызывает MaterialInstanceFactoryNode->SetAttribute(MEGASCAN_MATERIAL_DISPLACEMENT_MAGNITUDE_KEY, Magnitude)
687     Вызывает MaterialInstanceFactoryNode->AddApplyAndFillDelegates<float>( MEGASCAN_MATERIAL_DISPLACEMENT_MAGNITUDE_KEY, UMaterialInstanceConstant::StaticClass(), "BasePropertyOverrides.DisplacementScaling.Magnitude" )
693     Объявляет — const float Center = Displacement->Get()->GetNumberField(TEXT("center"));
694     Вызывает MaterialInstanceFactoryNode->SetAttribute(MEGASCAN_MATERIAL_DISPLACEMENT_CENTER_KEY, Center)
695     Вызывает MaterialInstanceFactoryNode->AddApplyAndFillDelegates<float>( MEGASCAN_MATERIAL_DISPLACEMENT_CENTER_KEY, UMaterialInstanceConstant::StaticClass(), "BasePropertyOverrides.DisplacementScaling.Center" )
703 Объявляет — const TArray<TSharedPtr<FJsonValue>>* CustomParams;
704 Если (!MaterialParams->TryGetArrayField(TEXT("params"), CustomParams))
706   Завершает вызов без значения
709 Перебор — for (const TSharedPtr<FJsonValue>& Param : *CustomParams)
711   Если (Param->Type != EJson::Object)
712     Переходит к следующей итерации — continue;
714   Объявляет — const TSharedPtr<FJsonObject>& ParamObject = Param->AsObject();
715   Объявляет — const FString Name = ParamObject->GetStringField(TEXT("Name"));
716   Объявляет — const TSharedPtr<FJsonValue> Value = ParamObject->TryGetField(TEXT("Value"));
718   Объявляет — const FString ParameterName = UInterchangeShaderPortsAPI::MakeInputValueKey(Name);
719   Если (Value->Type == EJson::Boolean)
721     Вызывает MaterialInstanceFactoryNode->AddBooleanAttribute(ParameterName, Value->AsBool())
723   Иначе
723     Если (Value->Type == EJson::Number)
725       Вызывает MaterialInstanceFactoryNode->AddFloatAttribute(ParameterName, Value->AsNumber())
727     Иначе
727       Если (Value->Type == EJson::Array)
729         Объявляет — const TArray<TSharedPtr<FJsonValue>>& ArrayValue = Value->AsArray();
730         Если (ArrayValue.Num() >= 4)
732           Вызывает MaterialInstanceFactoryNode->AddLinearColorAttribute( ParameterName, FLinearColor( ArrayValue[0]->AsNumber(), ArrayValue[1]->AsNumber(), ArrayValue[2]->AsNumber(), ArrayValue[3]->AsNumber() ) )
```

<a id="sym-404784"></a>

## UInterchangeMegascansPipeline::SetupMaterialParents

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.cpp, строка 746 · function

```
void UInterchangeMegascansPipeline::SetupMaterialParents(UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode,const FString & CustomType)
```

AST · строки 746–800

```
748 Выбор ветви — switch (MegascanImportType)
750   Ветка EMegascanImportType::Model3D
752     Если (CustomType.IsEmpty() || CustomType == "base")
753       Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::Base)
754     Иначе
754       Если (CustomType == "masked")
755         Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::BaseMasked)
756       Иначе
756         Если (CustomType == "transmission")
757           Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::BaseTransmission)
758         Иначе
758           Если (CustomType == "fuzz")
759             Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::BaseFuzz)
760           Иначе
760             Если (CustomType == "glass")
761               Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::Glass)
763     Выходит из ближайшего цикла или switch — break;
764   Ветка EMegascanImportType::Surface
766     Если (CustomType.IsEmpty() || CustomType == "surface")
767       Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::Surface)
768     Иначе
768       Если (CustomType == "masked")
769         Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::SurfaceMasked)
770       Иначе
770         Если (CustomType == "transmission")
771           Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::SurfaceTransmission)
772         Иначе
772           Если (CustomType == "fuzz")
773             Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::SurfaceFuzz)
774           Иначе
774             Если (CustomType == "fabric" || CustomType == "fabric_opaque")
775               Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::Fabric)
776             Иначе
776               Если (CustomType == "fabric_masked")
777                 Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::FabricMasked)
779     Выходит из ближайшего цикла или switch — break;
780   Ветка EMegascanImportType::Decal
782     Если (CustomType.IsEmpty() || CustomType == "decal")
783       Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::Decal)
785     Выходит из ближайшего цикла или switch — break;
786   Ветка EMegascanImportType::Plant
788     Если (CustomType.IsEmpty() || CustomType == "plant")
789       Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::Plant)
790     Иначе
790       Если (CustomType == "billboard")
791         Вызывает SetMegascanMaterialType(MaterialInstanceFactoryNode, EMegascanMaterialType::PlantBillboard)
793     Выходит из ближайшего цикла или switch — break;
795   Ветка default
796     Выходит из ближайшего цикла или switch — break;
799 Вызывает UpdateParentMaterial(MaterialInstanceFactoryNode)
```

<a id="sym-404785"></a>

## UInterchangeMegascansPipeline::UInterchangeMegascansPipeline

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 109 · prototype

```
UInterchangeMegascansPipeline::UInterchangeMegascansPipeline()
```

[Разбор связанной реализации](symbols-0405.md#sym-404751)

<a id="sym-404786"></a>

## UInterchangeMegascansPipeline::SetCommonMeshesProperties

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 118 · function

```
void UInterchangeMegascansPipeline::SetCommonMeshesProperties(TWeakObjectPtr<UInterchangeGenericCommonMeshesProperties> InCommonMeshesProperties)
```

Выполняет присваивание CommonMeshesProperties из InCommonMeshesProperties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–118

```
118 Записывает в CommonMeshesProperties значение InCommonMeshesProperties
```

<a id="sym-404787"></a>

## UInterchangeMegascansPipeline::ExecutePipeline

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 121 · prototype

```
void UInterchangeMegascansPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * NodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0405.md#sym-404752)

<a id="sym-404788"></a>

## UInterchangeMegascansPipeline::ExecutePostFactoryPipeline

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 130 · prototype

```
void UInterchangeMegascansPipeline::ExecutePostFactoryPipeline(const UInterchangeBaseNodeContainer * NodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0405.md#sym-404757)

<a id="sym-404789"></a>

## UInterchangeMegascansPipeline::CanExecuteOnAnyThread

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 131 · function

```
bool UInterchangeMegascansPipeline::CanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–131

```
131 Возвращает true
```

<a id="sym-404790"></a>

## UInterchangeMegascansPipeline::LoadGltfSource

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 134 · prototype

```
bool UInterchangeMegascansPipeline::LoadGltfSource(const FString & SourceFile)
```

[Разбор связанной реализации](symbols-0405.md#sym-404758)

<a id="sym-404791"></a>

## UInterchangeMegascansPipeline::ForEachGltfMaterial

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 135 · prototype

```
void UInterchangeMegascansPipeline::ForEachGltfMaterial(const TFunction<void (const FString &,const TSharedPtr<FJsonObject> &)> & Callback) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404759)

<a id="sym-404792"></a>

## UInterchangeMegascansPipeline::ForEachGltfTexture

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 136 · prototype

```
void UInterchangeMegascansPipeline::ForEachGltfTexture(const TFunction<void (const FString &,const TSharedPtr<FJsonObject> &)> & Callback)
```

[Разбор связанной реализации](symbols-0405.md#sym-404760)

<a id="sym-404793"></a>

## UInterchangeMegascansPipeline::ForEachGltfMesh

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 137 · prototype

```
void UInterchangeMegascansPipeline::ForEachGltfMesh(const TFunction<void (const FString &,const TSharedPtr<FJsonObject> &)> & Callback)
```

[Разбор связанной реализации](symbols-0405.md#sym-404761)

<a id="sym-404794"></a>

## UInterchangeMegascansPipeline::FindTextureFactoryNodeByName

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 139 · prototype

```
UInterchangeTextureFactoryNode * UInterchangeMegascansPipeline::FindTextureFactoryNodeByName(const FString & DisplayName) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404762)

<a id="sym-404795"></a>

## UInterchangeMegascansPipeline::FindStaticMeshFactoryNodeByName

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 140 · prototype

```
UInterchangeStaticMeshFactoryNode * UInterchangeMegascansPipeline::FindStaticMeshFactoryNodeByName(const FString & DisplayName) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404764)

<a id="sym-404796"></a>

## UInterchangeMegascansPipeline::FindMaterialInstanceFactoryNodeByName

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 141 · prototype

```
UInterchangeMaterialInstanceFactoryNode * UInterchangeMegascansPipeline::FindMaterialInstanceFactoryNodeByName(const FString & DisplayName) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404766)

<a id="sym-404797"></a>

## UInterchangeMegascansPipeline::FindSceneNodeInstancingMesh

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 142 · prototype

```
const UInterchangeSceneNode * UInterchangeMegascansPipeline::FindSceneNodeInstancingMesh(const UInterchangeStaticMeshFactoryNode * MeshFactoryNode) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404768)

<a id="sym-404798"></a>

## UInterchangeMegascansPipeline::GetMaterialAtIndex

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 144 · prototype

```
const TSharedPtr<FJsonObject> * UInterchangeMegascansPipeline::GetMaterialAtIndex(uint32 Index) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404770)

<a id="sym-404799"></a>

## UInterchangeMegascansPipeline::GetMegascanMaterialType

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 146 · prototype

```
EMegascanMaterialType UInterchangeMegascansPipeline::GetMegascanMaterialType(const UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404771)

<a id="sym-404800"></a>

## UInterchangeMegascansPipeline::SetMegascanMaterialType

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 147 · prototype

```
bool UInterchangeMegascansPipeline::SetMegascanMaterialType(UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode,EMegascanMaterialType MaterialType) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404772)

<a id="sym-404801"></a>

## UInterchangeMegascansPipeline::UpdateParentMaterial

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 148 · prototype

```
bool UInterchangeMegascansPipeline::UpdateParentMaterial(UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode,bool bVTMaterial=false,bool bUpdateReferencedObject=false)
```

[Разбор связанной реализации](symbols-0405.md#sym-404773)

<a id="sym-404802"></a>

## UInterchangeMegascansPipeline::GetStaticMeshLodDataNodeUid

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 150 · prototype

```
FString UInterchangeMegascansPipeline::GetStaticMeshLodDataNodeUid(const UInterchangeMeshFactoryNode * MeshFactoryNode,int32 LodIndex)
```

[Разбор связанной реализации](symbols-0405.md#sym-404774)

<a id="sym-404803"></a>

## UInterchangeMegascansPipeline::GetStaticMeshLodDataNodeDisplayName

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 151 · prototype

```
FString UInterchangeMegascansPipeline::GetStaticMeshLodDataNodeDisplayName(int32 LodIndex)
```

[Разбор связанной реализации](symbols-0405.md#sym-404775)

<a id="sym-404804"></a>

## UInterchangeMegascansPipeline::SetupMeshLod

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 153 · prototype

```
void UInterchangeMegascansPipeline::SetupMeshLod(UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode,const UInterchangeSceneNode * MeshNode,int32 LodIndex)
```

[Разбор связанной реализации](symbols-0405.md#sym-404776)

<a id="sym-404805"></a>

## UInterchangeMegascansPipeline::SetFoliageType

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 155 · prototype

```
void UInterchangeMegascansPipeline::SetFoliageType(const UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode)
```

[Разбор связанной реализации](symbols-0405.md#sym-404777)

<a id="sym-404806"></a>

## UInterchangeMegascansPipeline::SetupTextureParams

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 157 · prototype

```
void UInterchangeMegascansPipeline::SetupTextureParams(UInterchangeTextureFactoryNode * TextureFactoryNode,const TSharedPtr<FJsonObject> & TextureParams)
```

[Разбор связанной реализации](symbols-0405.md#sym-404778)

<a id="sym-404807"></a>

## UInterchangeMegascansPipeline::SetupStaticMesh

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 158 · prototype

```
void UInterchangeMegascansPipeline::SetupStaticMesh(UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode)
```

[Разбор связанной реализации](symbols-0405.md#sym-404779)

<a id="sym-404808"></a>

## UInterchangeMegascansPipeline::SetupStaticMeshParams

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 159 · prototype

```
void UInterchangeMegascansPipeline::SetupStaticMeshParams(const UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode,const TSharedPtr<FJsonObject> & MeshParams)
```

[Разбор связанной реализации](symbols-0405.md#sym-404781)

<a id="sym-404809"></a>

## UInterchangeMegascansPipeline::SetupStaticMeshLodScreenSizes

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 160 · prototype

```
void UInterchangeMegascansPipeline::SetupStaticMeshLodScreenSizes(UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404780)

<a id="sym-404810"></a>

## UInterchangeMegascansPipeline::SetupMaterial

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 161 · prototype

```
void UInterchangeMegascansPipeline::SetupMaterial(UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode)
```

[Разбор связанной реализации](symbols-0405.md#sym-404782)

<a id="sym-404811"></a>

## UInterchangeMegascansPipeline::SetupMaterialParams

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 162 · prototype

```
void UInterchangeMegascansPipeline::SetupMaterialParams(UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode,const TSharedPtr<FJsonObject> & MaterialParams)
```

[Разбор связанной реализации](symbols-0405.md#sym-404783)

<a id="sym-404812"></a>

## UInterchangeMegascansPipeline::SetupMaterialParents

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 164 · prototype

```
void UInterchangeMegascansPipeline::SetupMaterialParents(UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode,const FString & CustomType="")
```

[Разбор связанной реализации](symbols-0405.md#sym-404784)

<a id="sym-404813"></a>

## UInterchangeMegascansPipeline::GetNodesOfType

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 167 · function

```
TArray<NodeType * > UInterchangeMegascansPipeline::GetNodesOfType()
```

AST · строки 167–177

```
169 Объявляет — TArray<NodeType*> Nodes;
170 Вызывает BaseNodeContainer->IterateNodesOfType<NodeType>( [&Nodes](const FString& Uid, NodeType* Node) { Nodes.Add(Node); } )
176 Возвращает Nodes
```

<a id="sym-404814"></a>

## UInterchangeMegascansPipeline::GetNodesOfType::__anon305c5d4e0102

Plugins/Fab/Source/Fab/Private/Pipelines/InterchangeMegascansPipeline.h, строка 172 · function

```
UInterchangeMegascansPipeline::GetNodesOfType::__anon305c5d4e0102(const FString& Uid, NodeType* Node)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [&Nodes]
173 Вызывает Nodes.Add(Node)
```

<a id="sym-404815"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetNodeUidFromStaticMeshFactoryUid

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 9 · function

```
FString UInterchangeInstancedFoliageTypeFactoryNode::GetNodeUidFromStaticMeshFactoryUid(const FString & StaticMeshFactoryUid)
```

AST · строки 9–12

```
11 Возвращает UInterchangeFactoryBaseNode::BuildFactoryNodeUid(TEXT("InstancedFoliageType") + StaticMeshFactoryUid)
```

<a id="sym-404816"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetObjectClass

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 14 · function

```
UClass * UInterchangeInstancedFoliageTypeFactoryNode::GetObjectClass() const
```

Возвращает результат UFoliageType_InstancedStaticMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UFoliageType_InstancedStaticMesh::StaticClass()
```

<a id="sym-404817"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomStaticMesh

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 19 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomStaticMesh(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами StaticMesh, FString. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(StaticMesh, FString)
```

<a id="sym-404818"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomStaticMesh

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 24 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomStaticMesh(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами StaticMesh, FString. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(StaticMesh, FString)
```

<a id="sym-404819"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaling

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 29 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaling(EFoliageScaling & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Scaling, EFoliageScaling. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Scaling, EFoliageScaling)
```

<a id="sym-404820"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaling

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 34 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaling(const EFoliageScaling AttributeValue,const bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER с аргументами UInterchangeInstancedFoliageTypeFactoryNode, Scaling, EFoliageScaling, UFoliageType_InstancedStaticMesh. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeInstancedFoliageTypeFactoryNode, Scaling, EFoliageScaling, UFoliageType_InstancedStaticMesh)
```

<a id="sym-404821"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleX

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 39 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleX(FVector2f & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ScaleX, FVector2f. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ScaleX, FVector2f)
```

<a id="sym-404822"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleX

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 44 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleX(const FVector2f & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ScaleX, FVector2f. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ScaleX, FVector2f)
```

<a id="sym-404823"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 49 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleY(FVector2f & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ScaleY, FVector2f. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ScaleY, FVector2f)
```

<a id="sym-404824"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 54 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleY(const FVector2f & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ScaleY, FVector2f. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ScaleY, FVector2f)
```

<a id="sym-404825"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleZ

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 59 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleZ(FVector2f & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ScaleZ, FVector2f. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ScaleZ, FVector2f)
```

<a id="sym-404826"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleZ

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 64 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleZ(const FVector2f & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ScaleZ, FVector2f. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ScaleZ, FVector2f)
```

<a id="sym-404827"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomAlignToNormal

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 69 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomAlignToNormal(bool & AttributeValue) const
```

AST с фрагментами · строки 69–72

```
71 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AlignToNormal, bool)
71 Операция — ;
```

<a id="sym-404828"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomAlignToNormal

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 74 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomAlignToNormal(const bool AttributeValue,const bool bAddApplyDelegate)
```

AST с фрагментами · строки 74–77

```
76 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeInstancedFoliageTypeFactoryNode, AlignToNormal, bool, UFoliageType_InstancedStaticMesh)
76 Операция — ;
```

<a id="sym-404829"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomRandomYaw

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 79 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomRandomYaw(bool & AttributeValue) const
```

AST с фрагментами · строки 79–82

```
81 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(RandomYaw, bool)
81 Операция — ;
```

<a id="sym-404830"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomRandomYaw

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 84 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomRandomYaw(const bool AttributeValue,const bool bAddApplyDelegate)
```

AST с фрагментами · строки 84–87

```
86 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeInstancedFoliageTypeFactoryNode, RandomYaw, bool, UFoliageType_InstancedStaticMesh)
86 Операция — ;
```

<a id="sym-404831"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomRandomPitchAngle

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 89 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomRandomPitchAngle(float & AttributeValue) const
```

AST с фрагментами · строки 89–92

```
91 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(RandomPitchAngle, float)
91 Операция — ;
```

<a id="sym-404832"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomRandomPitchAngle

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 94 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomRandomPitchAngle(const float AttributeValue,const bool bAddApplyDelegate)
```

AST с фрагментами · строки 94–97

```
96 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeInstancedFoliageTypeFactoryNode, RandomPitchAngle, float, UFoliageType_InstancedStaticMesh)
96 Операция — ;
```

<a id="sym-404833"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomAffectDistanceFieldLighting

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 99 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomAffectDistanceFieldLighting(bool & AttributeValue) const
```

AST с фрагментами · строки 99–102

```
101 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(bAffectDistanceFieldLighting, bool)
101 Операция — ;
```

<a id="sym-404834"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomAffectDistanceFieldLighting

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 104 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomAffectDistanceFieldLighting(const bool AttributeValue,const bool bAddApplyDelegate)
```

AST с фрагментами · строки 104–107

```
106 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeInstancedFoliageTypeFactoryNode, bAffectDistanceFieldLighting, bool, UFoliageType_InstancedStaticMesh)
106 Операция — ;
```

<a id="sym-404835"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomWorldPositionOffsetDisableDistance

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 109 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomWorldPositionOffsetDisableDistance(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами WorldPositionOffsetDisableDistance, int32. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(WorldPositionOffsetDisableDistance, int32)
```

<a id="sym-404836"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomWorldPositionOffsetDisableDistance

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.cpp, строка 114 · function

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomWorldPositionOffsetDisableDistance(const int32 AttributeValue,const bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER с аргументами UInterchangeInstancedFoliageTypeFactoryNode, WorldPositionOffsetDisableDistance, int32, UFoliageType_InstancedStaticMesh. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeInstancedFoliageTypeFactoryNode, WorldPositionOffsetDisableDistance, int32, UFoliageType_InstancedStaticMesh)
```

<a id="sym-404837"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetNodeUidFromStaticMeshFactoryUid

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 17 · prototype

```
FString UInterchangeInstancedFoliageTypeFactoryNode::GetNodeUidFromStaticMeshFactoryUid(const FString & StaticMeshFactoryUid)
```

[Разбор связанной реализации](symbols-0405.md#sym-404815)

<a id="sym-404838"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetObjectClass

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 20 · prototype

```
UClass * UInterchangeInstancedFoliageTypeFactoryNode::GetObjectClass() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404816)

<a id="sym-404839"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomStaticMesh

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 23 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomStaticMesh(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404817)

<a id="sym-404840"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomStaticMesh

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 26 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomStaticMesh(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0405.md#sym-404818)

<a id="sym-404841"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaling

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 29 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaling(EFoliageScaling & AttributeValue) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404819)

<a id="sym-404842"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaling

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 32 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaling(const EFoliageScaling AttributeValue,const bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0405.md#sym-404820)

<a id="sym-404843"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleX

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 35 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleX(FVector2f & AttributeValue) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404821)

<a id="sym-404844"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleX

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 38 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleX(const FVector2f & AttributeValue)
```

[Разбор связанной реализации](symbols-0405.md#sym-404822)

<a id="sym-404845"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 41 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleY(FVector2f & AttributeValue) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404823)

<a id="sym-404846"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 44 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleY(const FVector2f & AttributeValue)
```

[Разбор связанной реализации](symbols-0405.md#sym-404824)

<a id="sym-404847"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleZ

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 47 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomScaleZ(FVector2f & AttributeValue) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404825)

<a id="sym-404848"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleZ

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 50 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomScaleZ(const FVector2f & AttributeValue)
```

[Разбор связанной реализации](symbols-0405.md#sym-404826)

<a id="sym-404849"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomAlignToNormal

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 53 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomAlignToNormal(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404827)

<a id="sym-404850"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomAlignToNormal

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 56 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomAlignToNormal(const bool AttributeValue,const bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0405.md#sym-404828)

<a id="sym-404851"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomRandomYaw

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 59 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomRandomYaw(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404829)

<a id="sym-404852"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomRandomYaw

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 62 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomRandomYaw(const bool AttributeValue,const bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0405.md#sym-404830)

<a id="sym-404853"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomRandomPitchAngle

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 65 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomRandomPitchAngle(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404831)

<a id="sym-404854"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomRandomPitchAngle

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 68 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomRandomPitchAngle(const float AttributeValue,const bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0405.md#sym-404832)

<a id="sym-404855"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomAffectDistanceFieldLighting

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 71 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomAffectDistanceFieldLighting(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404833)

<a id="sym-404856"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomAffectDistanceFieldLighting

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 74 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomAffectDistanceFieldLighting(const bool AttributeValue,const bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0405.md#sym-404834)

<a id="sym-404857"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::GetCustomWorldPositionOffsetDisableDistance

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 77 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::GetCustomWorldPositionOffsetDisableDistance(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404835)

<a id="sym-404858"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::SetCustomWorldPositionOffsetDisableDistance

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 80 · prototype

```
bool UInterchangeInstancedFoliageTypeFactoryNode::SetCustomWorldPositionOffsetDisableDistance(const int32 AttributeValue,const bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0405.md#sym-404836)

<a id="sym-404859"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 83 · prototype

```
UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(StaticMesh)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-404860"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 84 · prototype

```
UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(Scaling)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-404861"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 85 · prototype

```
UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ScaleX)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-404862"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 86 · prototype

```
UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ScaleY)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-404863"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 87 · prototype

```
UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ScaleZ)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-404864"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 88 · prototype

```
UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AlignToNormal)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-404865"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 89 · prototype

```
UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(RandomYaw)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-404866"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 90 · prototype

```
UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(RandomPitchAngle)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-404867"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 91 · prototype

```
UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(bAffectDistanceFieldLighting)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-404868"></a>

## UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Fab/Source/Fab/Private/Pipelines/Nodes/InterchangeInstancedFoliageTypeFactoryNode.h, строка 92 · prototype

```
UInterchangeInstancedFoliageTypeFactoryNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(WorldPositionOffsetDisableDistance)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-404869"></a>

## FabContentSource::Private::__anonb20518b50102

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.cpp, строка 24 · function

```
FabContentSource::Private::__anonb20518b50102(IConsoleVariable* )
```

Лямбда AST · строки 24–38

```
23 Захват лямбды — []
25 Если (bEnableContentSource)
27   Вызывает IContentBrowserSingleton::Get().RegisterContentSourceFactory(ContentSourceName, IContentBrowserSingleton::FContentSourceFactory::CreateLambda( []() -> TSharedRef<UE::Editor::ContentBrowser::IContentSource> { return MakeShared<FFabMyLibraryContentSource>(); }))
34 Иначе
36   Вызывает IContentBrowserSingleton::Get().UnregisterContentSourceFactory(ContentSourceName)
```

<a id="sym-404870"></a>

## FabContentSource::Private::__anonb20518b50102::__anonb20518b50202

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.cpp, строка 30 · function

```
TSharedRef<UE::Editor::ContentBrowser::IContentSource> FabContentSource::Private::__anonb20518b50102::__anonb20518b50202()
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — []
31 Возвращает MakeShared<FFabMyLibraryContentSource>()
```

<a id="sym-404871"></a>

## FFabMyLibraryContentSource::GetName

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.cpp, строка 41 · function

```
FName FFabMyLibraryContentSource::GetName()
```

AST · строки 41–44

```
43 Возвращает FabContentSource::Private::ContentSourceName
```

<a id="sym-404872"></a>

## FFabMyLibraryContentSource::GetDisplayName

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.cpp, строка 46 · function

```
FText FFabMyLibraryContentSource::GetDisplayName()
```

Возвращает результат LOCTEXT с аргументами "MyLibraryContentSourceDisplayName", "Fab". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает LOCTEXT("MyLibraryContentSourceDisplayName", "Fab")
```

<a id="sym-404873"></a>

## FFabMyLibraryContentSource::GetIcon

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.cpp, строка 51 · function

```
FSlateIcon FFabMyLibraryContentSource::GetIcon()
```

AST · строки 51–54

```
53 Возвращает FSlateIcon(FFabBrowser::GetStyleSet().GetStyleSetName(), "Fab.ToolbarIcon")
```

<a id="sym-404874"></a>

## FFabMyLibraryContentSource::GetAssetViewInitParams

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.cpp, строка 56 · function

```
void FFabMyLibraryContentSource::GetAssetViewInitParams(UE::Editor::ContentBrowser::FTableViewerInitParams & OutInitParams)
```

AST · строки 56–70

```
58 Объявляет — using namespace UE::Editor::DataStorage::Queries;
60 Записывает в OutInitParams.QueryDescription значение Select() .Where() .All<FFabObjectColumn>() .Compile()
65 Записывает в OutInitParams.Columns значение { FFabObjectNameColumn::StaticStruct(), FUrlColumn::StaticStruct() }
67 Записывает в OutInitParams.CellWidgetPurpose значение IUiProvider::FPurposeID(IUiProvider::FPurposeInfo( "General", "Cell", NAME_None).GeneratePurposeID())
```

<a id="sym-404875"></a>

## FFabMyLibraryContentSource::~FFabMyLibraryContentSource

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.h, строка 9 · prototype

```
FFabMyLibraryContentSource::~FFabMyLibraryContentSource()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-404876"></a>

## FFabMyLibraryContentSource::GetName

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.h, строка 11 · prototype

```
FName FFabMyLibraryContentSource::GetName()
```

[Разбор связанной реализации](symbols-0405.md#sym-404871)

<a id="sym-404877"></a>

## FFabMyLibraryContentSource::GetDisplayName

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.h, строка 12 · prototype

```
FText FFabMyLibraryContentSource::GetDisplayName()
```

[Разбор связанной реализации](symbols-0405.md#sym-404872)

<a id="sym-404878"></a>

## FFabMyLibraryContentSource::GetIcon

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.h, строка 13 · prototype

```
FSlateIcon FFabMyLibraryContentSource::GetIcon()
```

[Разбор связанной реализации](symbols-0405.md#sym-404873)

<a id="sym-404879"></a>

## FFabMyLibraryContentSource::GetAssetViewInitParams

Plugins/Fab/Source/Fab/Private/Teds/FabContentSource.h, строка 14 · prototype

```
void FFabMyLibraryContentSource::GetAssetViewInitParams(UE::Editor::ContentBrowser::FTableViewerInitParams & OutInitParams)
```

[Разбор связанной реализации](symbols-0405.md#sym-404874)

<a id="sym-404880"></a>

## UFabFactory::RegisterTables

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 21 · function

```
void UFabFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 21–24

```
23 Записывает в Table значение DataStorage.RegisterTable<FFabObjectNameColumn, FFabObjectColumn, FEditorDataStorageUrlColumn>(FName("Fab"))
```

<a id="sym-404881"></a>

## FFabTedsMyFolderIntegration::QueueSyncRequest

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 26 · function

```
void FFabTedsMyFolderIntegration::QueueSyncRequest()
```

Передаёт управление QueueSyncRequest с аргументами 1000. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает QueueSyncRequest(1000)
```

<a id="sym-404882"></a>

## FFabTedsMyFolderIntegration::QueueSyncRequest

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 31 · function

```
void FFabTedsMyFolderIntegration::QueueSyncRequest(uint32 BatchSize)
```

AST · строки 31–41

```
33 Объявляет — using namespace UE::Editor::DataStorage;
35 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
37   Вызывает Storage->RemoveAllRowsWith<FFabObjectColumn>()
39   Вызывает QueueSyncRequest({}, BatchSize)
```

<a id="sym-404883"></a>

## FFabTedsMyFolderIntegration::QueueSyncRequest

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 43 · function

```
void FFabTedsMyFolderIntegration::QueueSyncRequest(const FString & Cursor,uint32 BatchSize)
```

AST · строки 43–85

```
45 Если (EOS_Auth_GetLoggedInAccountsCount(FabAuthentication::AuthHandle) > 0)
47   Объявляет — const UFabSettings* Settings = GetDefault<UFabSettings>();
49   Объявляет — EOS_Auth_Token* UserAuthToken = nullptr;
51   Объявляет — EOS_Auth_CopyUserAuthTokenOptions CopyTokenOptions = { 0 };
52   Записывает в CopyTokenOptions.ApiVersion значение EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST
54   Если (EOS_Auth_CopyUserAuthToken(FabAuthentication::AuthHandle, &CopyTokenOptions, FabAuthentication::EpicAccountId, &UserAuthToken) == EOS_EResult::EOS_Success)
57     Объявляет — FString CursorString;
58     Если (!Cursor.IsEmpty())
60       Записывает в CursorString значение "&cursor=\""
61       Обновляет CursorString операцией += с Cursor
62       Обновляет CursorString операцией += с '"'
65     Объявляет — TSharedRef<IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
66     Вызывает HttpRequest->SetVerb("GET")
67     Вызывает HttpRequest->SetHeader("accept", "application/json")
68     Вызывает HttpRequest->SetHeader("Authorization", FString::Printf(TEXT("Bearer %s"), *FString(UserAuthToken->AccessToken)))
69     Вызывает HttpRequest->SetURL(FString::Printf(TEXT("%s/e/accounts/%s/ue/library?count=%u%s"), *Settings->GetUrlFromEnvironment(), *LexToString(FabAuthentication::EpicAccountId), BatchSize, *CursorString))
72     Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([BatchSize](HttpRequestPtr Request, HttpResponsePtr Response, bool bWasSuccessful) { ProcessSyncResults(BatchSize, Request, Response, bWasSuccessful); })
76     Вызывает HttpRequest->ProcessRequest()
78     Вызывает EOS_Auth_Token_Release(UserAuthToken)
81 Иначе
83   Вызывает FAB_LOG("Unable to retrieve My Folder data due to user not being logged into Fab.")
```

<a id="sym-404884"></a>

## FFabTedsMyFolderIntegration::QueueSyncRequest::__anon4e08aecf0102

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 73 · function

```
FFabTedsMyFolderIntegration::QueueSyncRequest::__anon4e08aecf0102(HttpRequestPtr Request, HttpResponsePtr Response, bool bWasSuccessful)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [BatchSize]
74 Вызывает ProcessSyncResults(BatchSize, Request, Response, bWasSuccessful)
```

<a id="sym-404885"></a>

## FFabTedsMyFolderIntegration::ProcessSyncResults

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 87 · function

```
void FFabTedsMyFolderIntegration::ProcessSyncResults(uint32 BatchSize,HttpRequestPtr Request,HttpResponsePtr Response,bool bWasSuccessful)
```

AST · строки 87–188

```
89 Объявляет — using namespace UE::Editor::DataStorage;
91 Вызывает FAB_LOG("Result for (portion of) the My Folder data.")
93 Объявляет — FString ContentType = bWasSuccessful ? Response->GetContentType() : FString();
94 Если (bWasSuccessful && Response->GetContentType().StartsWith(TEXT("application/json")))
96   Объявляет — FString Content = Response->GetContentAsString();
97   Объявляет — TSharedPtr<FJsonObject> JsonResults = MakeShareable(new FJsonObject());
98   Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Content);
99   Если (FJsonSerializer::Deserialize(JsonReader, JsonResults))
101     Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
103       Если (const UFabFactory* FabFactory = Storage->FindFactory<UFabFactory>())
106         Объявляет — const TSharedPtr<FJsonObject>* Cursors = nullptr;
107         Если (JsonResults->TryGetObjectField(TEXT("cursors"), Cursors))
109           Объявляет — FString Next;
110           Если ((*Cursors)->TryGetStringField(TEXT("next"), Next))
112             Вызывает QueueSyncRequest(Next, BatchSize)
117         Объявляет — const TArray<TSharedPtr<FJsonValue>>* Results = nullptr;
118         Если (JsonResults->TryGetArrayField(TEXT("results"), Results); Results && !Results->IsEmpty())
120           Объявляет — FString Temp;
122           Объявляет — TArray<RowHandle> FailedSerializationRows;
124           Объявляет — int32 Index = 0;
125           Вызывает Storage->BatchAddRow(FabFactory->Table, Results->Num(), [Storage, Results = *Results, &Index, &Temp, &FailedSerializationRows](RowHandle Row) { const TSharedPtr<FJsonValue>& Result = Results[Index++]; const TSharedPtr<FJsonObject>* ResultObject = nullptr; if (bool Found = Result->TryGetObject(ResultObject); Found && ResultObject->IsValid()) { if (FFabObjectNameColumn* Target = Storage->GetColumn<FFabObjectNameColumn>(Row)) { SetNameColumn(*Target, **ResultObject, Temp); } if (FFabObjectColumn* Target = Storage->GetColumn<FFabObjectColumn>(Row)) { SetFabObjectColumn(*Target, **ResultObject, Temp); } if (FUrlColumn* Target = Storage->GetColumn<FUrlColumn>(Row)) { SetUrlColumn(*Target, **ResultObject, Temp); } AddDistributionMethod(Storage, Row, **ResultObject, Temp); AddImages(Storage, Row, **ResultObject, Temp); } else { FailedSerializationRows.Add(Row); } })
157           Если (!FailedSerializationRows.IsEmpty())
159             Вызывает Storage->BatchRemoveRows(FailedSerializationRows)
162           Вызывает FAB_LOG("Parsed data for (portion of) My Folder.")
164         Иначе
166           Вызывает FAB_LOG_ERROR("Unable to store My Folder data due missing results. An error may have occurred: %s", *Content)
169       Иначе
171         Вызывает FAB_LOG_ERROR("Unable to store My Folder data due the factory for Fab objects hasn't been initialized.")
174     Иначе
176       Вызывает FAB_LOG_ERROR("Unable to store My Folder data due the editor data storage not being available.")
179   Иначе
181     Вызывает FAB_LOG_ERROR("Unable to retrieve My Folder data due to returned result not being valid JSON.")
184 Иначе
186   Вызывает FAB_LOG_ERROR("Unable to retrieve My Folder data due to the request failing or not returning a JSON document with the required data.")
```

<a id="sym-404886"></a>

## FFabTedsMyFolderIntegration::ProcessSyncResults::__anon4e08aecf0202

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 127 · function

```
FFabTedsMyFolderIntegration::ProcessSyncResults::__anon4e08aecf0202(RowHandle Row)
```

Лямбда AST · строки 127–155

```
126 Захват лямбды — [Storage, Results = *Results, &Index, &Temp, &FailedSerializationRows]
128 Объявляет — const TSharedPtr<FJsonValue>& Result = Results[Index++];
130 Объявляет — const TSharedPtr<FJsonObject>* ResultObject = nullptr;
131 Если (bool Found = Result->TryGetObject(ResultObject); Found && ResultObject->IsValid())
133   Если (FFabObjectNameColumn* Target = Storage->GetColumn<FFabObjectNameColumn>(Row))
135     Вызывает SetNameColumn(*Target, **ResultObject, Temp)
138   Если (FFabObjectColumn* Target = Storage->GetColumn<FFabObjectColumn>(Row))
140     Вызывает SetFabObjectColumn(*Target, **ResultObject, Temp)
143   Если (FUrlColumn* Target = Storage->GetColumn<FUrlColumn>(Row))
145     Вызывает SetUrlColumn(*Target, **ResultObject, Temp)
148   Вызывает AddDistributionMethod(Storage, Row, **ResultObject, Temp)
149   Вызывает AddImages(Storage, Row, **ResultObject, Temp)
151 Иначе
153   Вызывает FailedSerializationRows.Add(Row)
```

<a id="sym-404887"></a>

## FFabTedsMyFolderIntegration::SetNameColumn

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 190 · function

```
void FFabTedsMyFolderIntegration::SetNameColumn(FFabObjectNameColumn & Target,const FJsonObject & Object,FString & Temp)
```

AST · строки 190–197

```
192 Если (Object.TryGetStringField(TEXT("title"), Temp))
194   Записывает в Target.Name значение FName(Temp)
195   Вызывает Temp.Reset()
```

<a id="sym-404888"></a>

## FFabTedsMyFolderIntegration::SetFabObjectColumn

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 199 · function

```
void FFabTedsMyFolderIntegration::SetFabObjectColumn(FFabObjectColumn & Target,const FJsonObject & Object,FString & Temp)
```

AST · строки 199–241

```
201 Вызывает Object.TryGetStringField(TEXT("description"), Target.Description)
203 Если (Object.TryGetStringField(TEXT("assetId"), Temp))
205   Вызывает FGuid::Parse(Temp, Target.AssetId)
206   Вызывает Temp.Reset()
208 Если (Object.TryGetStringField(TEXT("assetNamespace"), Temp))
210   Вызывает FGuid::Parse(Temp, Target.AssetNamespace)
211   Вызывает Temp.Reset()
214 Если (Object.TryGetStringField(TEXT("listingType"), Temp))
216   Записывает в Target.ListingType значение FName(Temp)
217   Вызывает Temp.Reset()
220 Вызывает Object.TryGetStringField(TEXT("seller"), Target.Seller)
222 Если (Object.TryGetStringField(TEXT("source"), Temp))
224   Записывает в Target.Source значение FName(Temp)
225   Вызывает Temp.Reset()
```

<a id="sym-404889"></a>

## FFabTedsMyFolderIntegration::SetUrlColumn

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 243 · function

```
void FFabTedsMyFolderIntegration::SetUrlColumn(UE::Editor::DataStorage::FUrlColumn & Target,const FJsonObject & Object,FString & Temp)
```

AST · строки 243–246

```
245 Вызывает Object.TryGetStringField(TEXT("url"), Target.UrlString)
```

<a id="sym-404890"></a>

## FFabTedsMyFolderIntegration::AddDistributionMethod

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 248 · function

```
void FFabTedsMyFolderIntegration::AddDistributionMethod(UE::Editor::DataStorage::ICoreProvider * Storage,UE::Editor::DataStorage::RowHandle Row,const FJsonObject & Object,FString & Temp)
```

AST · строки 248–259

```
251 Если (Object.TryGetStringField(TEXT("distributionMethod"), Temp))
253   Вызывает Temp.ToLowerInline()
254   Вызывает Temp.ReplaceCharInline(TEXT('_'), TEXT(' '))
256   Вызывает Storage->AddColumn<FFabDistributionMethodTag>(Row, FName(Temp))
257   Вызывает Temp.Reset()
```

<a id="sym-404891"></a>

## FFabTedsMyFolderIntegration::AddImages

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.cpp, строка 261 · function

```
void FFabTedsMyFolderIntegration::AddImages(UE::Editor::DataStorage::ICoreProvider * Storage,UE::Editor::DataStorage::RowHandle Row,const FJsonObject & Object,FString & Temp)
```

AST · строки 261–285

```
264 Объявляет — using namespace UE::Editor::DataStorage;
266 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Images = nullptr;
267 Если (Object.TryGetArrayField(TEXT("images"), Images); Images && !Images->IsEmpty())
269   Перебор — for (const TSharedPtr<FJsonValue>& Image : *Images)
271     Объявляет — const TSharedPtr<FJsonObject>* ImageObject = nullptr;
272     Если (bool Found = Image->TryGetObject(ImageObject); Found && ImageObject->IsValid())
274       Объявляет — FWebImageColumn ImageColumn;
275       Вызывает (*ImageObject)->TryGetStringField(TEXT("url"), ImageColumn.UrlString)
276       Вызывает (*ImageObject)->TryGetNumberField(TEXT("width"), ImageColumn.Width)
277       Вызывает (*ImageObject)->TryGetNumberField(TEXT("height"), ImageColumn.Height)
279       Вызывает (*ImageObject)->TryGetStringField(TEXT("type"), Temp)
280       Вызывает Temp.TrimStartAndEndInline()
281       Вызывает Storage->AddColumn(Row, FName(Temp), MoveTemp(ImageColumn))
```

<a id="sym-404892"></a>

## UFabFactory::~UFabFactory

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 25 · prototype

```
UFabFactory::~UFabFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-404893"></a>

## UFabFactory::RegisterTables

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 27 · prototype

```
void UFabFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0405.md#sym-404880)

<a id="sym-404894"></a>

## FFabTedsMyFolderIntegration::QueueSyncRequest

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 77 · prototype

```
void FFabTedsMyFolderIntegration::QueueSyncRequest()
```

[Разбор связанной реализации](symbols-0405.md#sym-404881)

<a id="sym-404895"></a>

## FFabTedsMyFolderIntegration::QueueSyncRequest

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 78 · prototype

```
void FFabTedsMyFolderIntegration::QueueSyncRequest(uint32 BatchSize)
```

[Разбор связанной реализации](symbols-0405.md#sym-404882)

<a id="sym-404896"></a>

## FFabTedsMyFolderIntegration::QueueSyncRequest

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 84 · prototype

```
void FFabTedsMyFolderIntegration::QueueSyncRequest(const FString & Cursor,uint32 BatchSize)
```

[Разбор связанной реализации](symbols-0405.md#sym-404883)

<a id="sym-404897"></a>

## FFabTedsMyFolderIntegration::ProcessSyncResults

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 85 · prototype

```
void FFabTedsMyFolderIntegration::ProcessSyncResults(uint32 BatchSize,HttpRequestPtr Request,HttpResponsePtr Response,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0405.md#sym-404885)

<a id="sym-404898"></a>

## FFabTedsMyFolderIntegration::SetNameColumn

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 87 · prototype

```
void FFabTedsMyFolderIntegration::SetNameColumn(FFabObjectNameColumn & Target,const FJsonObject & Object,FString & Temp)
```

[Разбор связанной реализации](symbols-0405.md#sym-404887)

<a id="sym-404899"></a>

## FFabTedsMyFolderIntegration::SetFabObjectColumn

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 88 · prototype

```
void FFabTedsMyFolderIntegration::SetFabObjectColumn(FFabObjectColumn & Target,const FJsonObject & Object,FString & Temp)
```

[Разбор связанной реализации](symbols-0405.md#sym-404888)

<a id="sym-404900"></a>

## FFabTedsMyFolderIntegration::SetUrlColumn

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 89 · prototype

```
void FFabTedsMyFolderIntegration::SetUrlColumn(FEditorDataStorageUrlColumn & Target,const FJsonObject & Object,FString & Temp)
```

Реализация для этой записи пока не установлена.

<a id="sym-404901"></a>

## FFabTedsMyFolderIntegration::AddDistributionMethod

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 90 · prototype

```
void FFabTedsMyFolderIntegration::AddDistributionMethod(UE::Editor::DataStorage::ICoreProvider * Storage,UE::Editor::DataStorage::RowHandle Row,const FJsonObject & Object,FString & Temp)
```

[Разбор связанной реализации](symbols-0405.md#sym-404890)

<a id="sym-404902"></a>

## FFabTedsMyFolderIntegration::AddImages

Plugins/Fab/Source/Fab/Private/Teds/FabMyFolderIntegration.h, строка 92 · prototype

```
void FFabTedsMyFolderIntegration::AddImages(UE::Editor::DataStorage::ICoreProvider * Storage,UE::Editor::DataStorage::RowHandle Row,const FJsonObject & Object,FString & Temp)
```

[Разбор связанной реализации](symbols-0405.md#sym-404891)

<a id="sym-404903"></a>

## FAssetUtils::SanitizeFolderName

Plugins/Fab/Source/Fab/Private/Utilities/AssetUtils.cpp, строка 16 · function

```
void FAssetUtils::SanitizeFolderName(FString & AssetID)
```

AST с фрагментами · строки 16–27

```
18 Объявляет — const TCHAR* InvalidChar = INVALID_OBJECTPATH_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS;
20 Цикл с условием — while (*InvalidChar)
22   Вызывает AssetID.ReplaceCharInline(*InvalidChar, TCHAR('_'), ESearchCase::CaseSensitive)
23   Операция — ++InvalidChar
26 Вызывает AssetID.ReplaceCharInline('/', TCHAR('_'), ESearchCase::CaseSensitive)
```

<a id="sym-404904"></a>

## FAssetUtils::SanitizePath

Plugins/Fab/Source/Fab/Private/Utilities/AssetUtils.cpp, строка 29 · function

```
void FAssetUtils::SanitizePath(FString & Path)
```

AST с фрагментами · строки 29–38

```
31 Объявляет — const TCHAR* InvalidChar = INVALID_OBJECTPATH_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS;
33 Цикл с условием — while (*InvalidChar)
35   Вызывает Path.ReplaceCharInline(*InvalidChar, TCHAR('_'), ESearchCase::CaseSensitive)
36   Операция — ++InvalidChar
```

<a id="sym-404905"></a>

## FAssetUtils::Unzip

Plugins/Fab/Source/Fab/Private/Utilities/AssetUtils.cpp, строка 40 · function

```
bool FAssetUtils::Unzip(const FString & Path,const FString & TargetPath)
```

AST · строки 40–70

```
42 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
44 Объявляет — IFileHandle* ArchiveFileHandle = FileManager.OpenRead(*Path);
45 Объявляет — const FZipArchiveReader ZipArchiveReader(ArchiveFileHandle);
46 Если (!ZipArchiveReader.IsValid())
48   Вызывает FAB_LOG_ERROR("Error opening archive file")
49   Возвращает false
52 Объявляет — const TArray<FString> ArchiveFiles = ZipArchiveReader.GetFileNames();
53 Перебор — for (const FString& FileName : ArchiveFiles)
55   Если (FileName.EndsWith("/") || FileName.EndsWith("\\"))
56     Переходит к следующей итерации — continue;
57   Объявляет — const FString AbsoluteDestFileName = TargetPath / FileName;
58   Если (!FPaths::IsUnderDirectory(AbsoluteDestFileName, TargetPath))
59     Переходит к следующей итерации — continue;
60   Если (TArray<uint8> FileBuffer; ZipArchiveReader.TryReadFile(FileName, FileBuffer))
62     Если (!FFileHelper::SaveArrayToFile(FileBuffer, *(TargetPath / FileName)))
64       Вызывает FAB_LOG_ERROR("Error saving unarchived data to file")
69 Возвращает true
```

<a id="sym-404906"></a>

## FAssetUtils::ScanForAssets

Plugins/Fab/Source/Fab/Private/Utilities/AssetUtils.cpp, строка 72 · function

```
void FAssetUtils::ScanForAssets(const FString & FolderPath)
```

AST · строки 72–80

```
74 Вызывает IAssetRegistry::Get()->ScanPathsSynchronous( { FolderPath }, true )
```

<a id="sym-404907"></a>

## FAssetUtils::SyncContentBrowserToFolder

Plugins/Fab/Source/Fab/Private/Utilities/AssetUtils.cpp, строка 82 · function

```
void FAssetUtils::SyncContentBrowserToFolder(const FString & FolderPath,const bool bFocusContentBrowser)
```

AST · строки 82–91

```
84 Вызывает IContentBrowserSingleton::Get().SyncBrowserToFolders( { FolderPath }, false, bFocusContentBrowser )
```

<a id="sym-404908"></a>

## FAssetUtils::SyncContentBrowserToFolders

Plugins/Fab/Source/Fab/Private/Utilities/AssetUtils.cpp, строка 93 · function

```
void FAssetUtils::SyncContentBrowserToFolders(const TArray<FString> & Folders,const bool bFocusContentBrowser)
```

AST · строки 93–96

```
95 Вызывает IContentBrowserSingleton::Get().SyncBrowserToFolders(Folders, false, bFocusContentBrowser)
```

<a id="sym-404909"></a>

## FDragImportOperation::FDragImportOperation

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 27 · function

```
FDragImportOperation::FDragImportOperation(const UObject * InDraggedObject,EDragAssetType InDragAssetType)
```

AST · строки 27–38

```
28 Инициализирует — : DraggedAsset(InDraggedObject) , DragAssetType(InDragAssetType) , DragDropState(EDragDropState::Dragging)
32 Если (InDraggedObject == nullptr)
34   Записывает в DraggedAsset значение FAssetData(FSoftObjectPath("/Fab/Placeholders/MeshPlaceholder.MeshPlaceholder").TryLoad())
35   Записывает в DragAssetType значение EDragAssetType::Mesh
37 Вызывает InitializeDrag()
```

<a id="sym-404910"></a>

## FDragImportOperation::FDragImportOperation

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 40 · function

```
FDragImportOperation::FDragImportOperation(const FAssetData & InDraggedObject,EDragAssetType InDragAssetType)
```

AST · строки 40–45

```
41 Инициализирует — : DraggedAsset(InDraggedObject) , DragAssetType(InDragAssetType)
44 Вызывает InitializeDrag()
```

<a id="sym-404911"></a>

## FDragImportOperation::~FDragImportOperation

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 47 · function

```
FDragImportOperation::~FDragImportOperation()
```

AST · строки 47–53

```
49 Если (DragOperationHandle)
51   Вызывает DragOperationHandle->Cancel()
```

<a id="sym-404912"></a>

## FDragImportOperation::InitializeDrag

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 55 · function

```
void FDragImportOperation::InitializeDrag()
```

AST · строки 55–99

```
57 Вызывает CancelOperation()
59 Записывает в DragDropState значение EDragDropState::Dragging
60 Записывает в DragOperationHandle значение FFabDragDropOp::New(DraggedAsset, DragAssetType)
61 Вызывает DragOperationHandle->OnDrop().BindLambda([this]() { DragDropState = EDragDropState::Dropped; })
63 Объявляет — FPointerEvent FakePointerEvent( FSlateApplication::Get().GetUserIndexForMouse(), FSlateApplicationBase::CursorPointerIndex, FSlateApplication::Get().GetCursorPos(), FSlateApplication::Get().GetLastCursorPos(), { EKeys::LeftMouseButton }, EKeys::Invalid, 0, {} );
76 Объявляет — FDragDropEvent DragDropEvent(FakePointerEvent, DragOperationHandle);
78 Объявляет — FFabBrowserTabContext* const& FabBrowserTabContext = FFabBrowser::GetActiveDockTabContext();
80 Если (FabBrowserTabContext && FabBrowserTabContext->WebBrowserWindow.IsValid())
82   Объявляет — TSharedPtr<SWindow> ParentWindow = FabBrowserTabContext->WebBrowserWindow->GetParentWindow();
83   Вызывает FSlateApplication::Get().ProcessDragEnterEvent(ParentWindow.ToSharedRef(), DragDropEvent)
91   Если (FabBrowserTabContext->bIsNativelyRendered)
93     Если (TSharedPtr<FGenericWindow> NativeWindow = ParentWindow->GetNativeWindow())
95       Вызывает FSlateApplication::Get().GetPlatformApplication()->SetCapture(NativeWindow)
```

<a id="sym-404913"></a>

## FDragImportOperation::InitializeDrag::__anon3c23dff60102

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 61 · function

```
FDragImportOperation::InitializeDrag::__anon3c23dff60102()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Записывает в DragDropState значение EDragDropState::Dropped
```

<a id="sym-404914"></a>

## FDragImportOperation::UpdateDraggedAsset

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 101 · function

```
void FDragImportOperation::UpdateDraggedAsset(UObject * InDraggedObject,const EDragAssetType InDragAssetType)
```

AST · строки 101–115

```
103 Вызывает check(InDraggedObject != nullptr)
105 Записывает в DraggedAsset значение FAssetData(InDraggedObject)
106 Записывает в DragAssetType значение InDragAssetType
107 Если (DragDropState == EDragDropState::Dragging)
109   Вызывает InitializeDrag()
111 Иначе
113   Вызывает ReplaceSpawnedActor()
```

<a id="sym-404915"></a>

## FDragImportOperation::UpdateDraggedAsset

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 117 · function

```
void FDragImportOperation::UpdateDraggedAsset(const FAssetData & InDraggedObject,const EDragAssetType InDragAssetType)
```

AST · строки 117–129

```
119 Записывает в DraggedAsset значение InDraggedObject
120 Записывает в DragAssetType значение InDragAssetType
121 Если (DragDropState == EDragDropState::Dragging)
123   Вызывает InitializeDrag()
125 Иначе
127   Вызывает ReplaceSpawnedActor()
```

<a id="sym-404916"></a>

## FDragImportOperation::CancelOperation

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 131 · function

```
void FDragImportOperation::CancelOperation()
```

AST · строки 131–139

```
133 Если (DragOperationHandle)
135   Вызывает DragOperationHandle->Cancel()
136   Вызывает DragOperationHandle.Reset()
138 Вызывает FSlateApplication::Get().CancelDragDrop()
```

<a id="sym-404917"></a>

## FDragImportOperation::GetSpawnedActor

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 141 · function

```
TWeakObjectPtr<AActor> FDragImportOperation::GetSpawnedActor() const
```

AST · строки 141–149

```
143 Если (DragOperationHandle)
145   Возвращает DragOperationHandle->SpawnedActor
148 Возвращает nullptr
```

<a id="sym-404918"></a>

## FDragImportOperation::DeleteSpawnedActor

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 151 · function

```
void FDragImportOperation::DeleteSpawnedActor() const
```

AST · строки 151–157

```
153 Если (DragOperationHandle)
155   Вызывает DragOperationHandle->DestroySpawnedActor()
```

<a id="sym-404919"></a>

## FDragImportOperation::ReplaceSpawnedActor

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.cpp, строка 159 · function

```
void FDragImportOperation::ReplaceSpawnedActor() const
```

AST · строки 159–252

```
161 Если (GetSpawnedActor() == nullptr)
163   Вызывает FAB_LOG_ERROR("No spawn actor found")
164   Завершает вызов без значения
167 Объявляет — UObject* NewObject = DraggedAsset.GetAsset();
168 Объявляет — bool bIsReplaced = false;
170 Объявляет — const TWeakObjectPtr<AActor>& SpawnedActor = GetSpawnedActor();
171 Если (!SpawnedActor.IsValid())
173   Вызывает DragOperationHandle->DestroySpawnedActor()
174   Завершает вызов без значения
177 Если (DragAssetType == EDragAssetType::Mesh)
179   Если (UStaticMesh* SourceMesh = Cast<UStaticMesh>(NewObject))
181     Если (AStaticMeshActor* SMActor = Cast<AStaticMeshActor>(SpawnedActor))
183       Если (SMActor->GetStaticMeshComponent())
185         Вызывает SMActor->GetStaticMeshComponent()->EmptyOverrideMaterials()
186         Вызывает SMActor->GetStaticMeshComponent()->SetStaticMesh(SourceMesh)
187         Вызывает SMActor->SetActorLabel(DraggedAsset.AssetName.ToString())
188         Записывает в bIsReplaced значение true
192   Иначе
192     Если (USkeletalMesh* SourceSkeletalMesh = Cast<USkeletalMesh>(NewObject))
194       Объявляет — ASkeletalMeshActor* SkMActor = Cast<ASkeletalMeshActor>(SpawnedActor);
195       Если (SkMActor == nullptr)
197         Записывает в SkMActor значение SpawnedActor->GetWorld()->SpawnActor<ASkeletalMeshActor>( ASkeletalMeshActor::StaticClass(), SpawnedActor->GetTransform() )
201         Если (DragOperationHandle)
202           Записывает в DragOperationHandle->SpawnedActor значение SkMActor
203         Вызывает SpawnedActor->Destroy()
205       Если (SkMActor->GetSkeletalMeshComponent())
207         Вызывает SkMActor->GetSkeletalMeshComponent()->EmptyOverrideMaterials()
208         Вызывает SkMActor->GetSkeletalMeshComponent()->SetSkeletalMesh(SourceSkeletalMesh)
209         Вызывает SkMActor->SetActorLabel(DraggedAsset.AssetName.ToString())
210         Записывает в bIsReplaced значение true
214 Иначе
214   Если (DragAssetType == EDragAssetType::Material)
216     Объявляет — UMaterialInterface* Material = Cast<UMaterialInterface>(NewObject);
217     Если (const AStaticMeshActor* SMActor = Cast<AStaticMeshActor>(SpawnedActor))
219       Если (SMActor->GetStaticMeshComponent())
221         Вызывает SMActor->GetStaticMeshComponent()->SetMaterial(0, Material)
222         Записывает в bIsReplaced значение true
225     Иначе
225       Если (const ASkeletalMeshActor* SkMActor = Cast<ASkeletalMeshActor>(SpawnedActor))
227         Если (SkMActor->GetSkeletalMeshComponent())
229           Вызывает SkMActor->GetSkeletalMeshComponent()->SetMaterial(0, Material)
230           Записывает в bIsReplaced значение true
234   Иначе
234     Если (DragAssetType == EDragAssetType::Decal)
236       Если (UMaterialInterface* Material = Cast<UMaterialInterface>(NewObject))
238         Если (ADecalActor* DecalActor = Cast<ADecalActor>(SpawnedActor))
240           Вызывает DecalActor->SetActorLabel(DraggedAsset.AssetName.ToString())
241           Вызывает DecalActor->SetDecalMaterial(Material)
242           Вызывает DecalActor->GetDecal()->PostEditChange()
243           Записывает в bIsReplaced значение true
248 Если (!bIsReplaced && DragOperationHandle)
250   Вызывает DragOperationHandle->DestroySpawnedActor()
```

<a id="sym-404920"></a>

## FDragImportOperation::FDragImportOperation

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.h, строка 20 · prototype

```
FDragImportOperation::FDragImportOperation(const UObject * InDraggedObject=nullptr,EDragAssetType InDragAssetType=EDragAssetType::Mesh)
```

[Разбор связанной реализации](symbols-0405.md#sym-404909)

<a id="sym-404921"></a>

## FDragImportOperation::FDragImportOperation

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.h, строка 21 · prototype

```
FDragImportOperation::FDragImportOperation(const FAssetData & InDraggedObject,EDragAssetType InDragAssetType=EDragAssetType::Mesh)
```

[Разбор связанной реализации](symbols-0405.md#sym-404910)

<a id="sym-404922"></a>

## FDragImportOperation::~FDragImportOperation

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.h, строка 23 · prototype

```
FDragImportOperation::~FDragImportOperation()
```

[Разбор связанной реализации](symbols-0405.md#sym-404911)

<a id="sym-404923"></a>

## FDragImportOperation::InitializeDrag

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.h, строка 25 · prototype

```
void FDragImportOperation::InitializeDrag()
```

[Разбор связанной реализации](symbols-0405.md#sym-404912)

<a id="sym-404924"></a>

## FDragImportOperation::UpdateDraggedAsset

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.h, строка 27 · prototype

```
void FDragImportOperation::UpdateDraggedAsset(UObject * InDraggedObject,const EDragAssetType InDragAssetType)
```

[Разбор связанной реализации](symbols-0405.md#sym-404914)

<a id="sym-404925"></a>

## FDragImportOperation::UpdateDraggedAsset

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.h, строка 28 · prototype

```
void FDragImportOperation::UpdateDraggedAsset(const FAssetData & InDraggedObject,const EDragAssetType InDragAssetType)
```

[Разбор связанной реализации](symbols-0405.md#sym-404915)

<a id="sym-404926"></a>

## FDragImportOperation::CancelOperation

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.h, строка 30 · prototype

```
void FDragImportOperation::CancelOperation()
```

[Разбор связанной реализации](symbols-0405.md#sym-404916)

<a id="sym-404927"></a>

## FDragImportOperation::GetSpawnedActor

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.h, строка 32 · prototype

```
TWeakObjectPtr<AActor> FDragImportOperation::GetSpawnedActor() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404917)

<a id="sym-404928"></a>

## FDragImportOperation::DeleteSpawnedActor

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.h, строка 33 · prototype

```
void FDragImportOperation::DeleteSpawnedActor() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404918)

<a id="sym-404929"></a>

## FDragImportOperation::ReplaceSpawnedActor

Plugins/Fab/Source/Fab/Private/Utilities/DragImportOperation.h, строка 34 · prototype

```
void FDragImportOperation::ReplaceSpawnedActor() const
```

[Разбор связанной реализации](symbols-0405.md#sym-404919)

<a id="sym-404930"></a>

## SizeSuffix

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 13 · function

```
FString SizeSuffix(const int64 InSize)
```

AST · строки 13–27

```
15 Объявляет — static TArray SizeSuffixes = { TEXT("bytes"), TEXT("KiB"), TEXT("MiB"), TEXT("GiB"), TEXT("TiB") };
22 Если (InSize == 0)
23   Возвращает FString::Printf(TEXT("%d bytes"), 0)
24 Объявляет — const int64 Mag = FMath::Log2(static_cast<double>(InSize)) / 10.0;
25 Объявляет — const double AdjSize = static_cast<double>(InSize) / (1ULL << (Mag * 10));
26 Возвращает FString::Printf(TEXT("%.2f %s"), AdjSize, SizeSuffixes[Mag])
```

<a id="sym-404931"></a>

## FFabAssetsCache::GetCacheLocation

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 29 · function

```
FString FFabAssetsCache::GetCacheLocation()
```

AST · строки 29–32

```
31 Возвращает GetDefault<UFabSettings>()->CacheDirectoryPath.Path
```

<a id="sym-404932"></a>

## FFabAssetsCache::GetCachedAssets

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 34 · function

```
TArray<FString> FFabAssetsCache::GetCachedAssets()
```

AST · строки 34–49

```
36 Объявляет — TArray<FString> CachedAssets;
37 Вызывает IFileManager::Get().IterateDirectory( *GetCacheLocation(), [&CachedAssets](const TCHAR* Path, bool bIsDirectory)-> bool { if (!bIsDirectory && FPaths::GetExtension(Path) == "zip") { CachedAssets.Add(FPaths::GetBaseFilename(Path)); } return true; } )
48 Возвращает CachedAssets
```

<a id="sym-404933"></a>

## FFabAssetsCache::GetCachedAssets::__anon9cf0813c0102

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 40 · function

```
bool FFabAssetsCache::GetCachedAssets::__anon9cf0813c0102(const TCHAR* Path, bool bIsDirectory)
```

Лямбда AST · строки 40–46

```
39 Захват лямбды — [&CachedAssets]
41 Если (!bIsDirectory && FPaths::GetExtension(Path) == "zip")
43   Вызывает CachedAssets.Add(FPaths::GetBaseFilename(Path))
45 Возвращает true
```

<a id="sym-404934"></a>

## FFabAssetsCache::GetCacheSize

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 51 · function

```
int64 FFabAssetsCache::GetCacheSize()
```

AST · строки 51–66

```
53 Объявляет — int64 CacheSize = 0;
54 Вызывает IFileManager::Get().IterateDirectoryStatRecursively( *GetCacheLocation(), [&CacheSize](const TCHAR* Path, const FFileStatData& Stat)-> bool { if (!Stat.bIsDirectory) { CacheSize += Stat.FileSize; } return true; } )
65 Возвращает CacheSize
```

<a id="sym-404935"></a>

## FFabAssetsCache::GetCacheSize::__anon9cf0813c0202

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 57 · function

```
bool FFabAssetsCache::GetCacheSize::__anon9cf0813c0202(const TCHAR* Path, const FFileStatData& Stat)
```

Лямбда AST · строки 57–63

```
56 Захват лямбды — [&CacheSize]
58 Если (!Stat.bIsDirectory)
60   Обновляет CacheSize операцией += с Stat.FileSize
62 Возвращает true
```

<a id="sym-404936"></a>

## FFabAssetsCache::GetCacheSizeString

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 68 · function

```
FText FFabAssetsCache::GetCacheSizeString()
```

AST · строки 68–71

```
70 Возвращает FText::FromString(SizeSuffix(GetCacheSize()))
```

<a id="sym-404937"></a>

## FFabAssetsCache::ClearCache

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 73 · function

```
void FFabAssetsCache::ClearCache()
```

AST · строки 73–78

```
75 Объявляет — IFileManager& FileManager = IFileManager::Get();
76 Вызывает FileManager.DeleteDirectory(*GetCacheLocation(), false, true)
77 Вызывает FileManager.MakeDirectory(*GetCacheLocation())
```

<a id="sym-404938"></a>

## FFabAssetsCache::IsCached

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 80 · function

```
bool FFabAssetsCache::IsCached(const FString & AssetId,int64 DownloadSize)
```

AST · строки 80–89

```
82 Объявляет — IFileManager& FileManager = IFileManager::Get();
83 Объявляет — const FString CachedFile = GetCachedFile(AssetId);
84 Объявляет — const FFileStatData CachedFileStats = FileManager.GetStatData(*CachedFile);
86 Возвращает (CachedFileStats.bIsValid && CachedFileStats.FileSize == DownloadSize && (FDateTime::Now() - CachedFileStats.ModificationTime). GetTotalDays() < CacheExpirationTimeoutInDays)
```

<a id="sym-404939"></a>

## FFabAssetsCache::GetCachedFile

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 91 · function

```
FString FFabAssetsCache::GetCachedFile(const FString AssetId)
```

AST · строки 91–94

```
93 Возвращает GetCacheLocation() / AssetId
```

<a id="sym-404940"></a>

## FFabAssetsCache::CacheAsset

Plugins/Fab/Source/Fab/Private/Utilities/FabAssetsCache.cpp, строка 96 · function

```
FString FFabAssetsCache::CacheAsset(const FString & DownloadedAssetPath)
```

AST · строки 96–101

```
98 Объявляет — const FString CacheFilePath = GetCacheLocation() / FPaths::GetCleanFilename(DownloadedAssetPath);
99 Вызывает IFileManager::Get().Move(*CacheFilePath, *DownloadedAssetPath, true, true)
100 Возвращает CacheFilePath
```

<a id="sym-404941"></a>

## UFabLocalAssets::AddLocalAsset

Plugins/Fab/Source/Fab/Private/Utilities/FabLocalAssets.h, строка 25 · function

```
void UFabLocalAssets::AddLocalAsset(const FString & Path,const FString & AssetID)
```

AST · строки 25–53

```
27 Объявляет — UFabLocalAssets* LocalAssets = GetMutableDefault<UFabLocalAssets>();
28 Вызывает LocalAssets->PathsListingID.Add(Path, AssetID)
29 Вызывает LocalAssets->ListingIdPath.Add(AssetID, Path)
30 Вызывает Async( EAsyncExecution::TaskGraph, []() { const IAssetRegistry* const AssetRegistry = IAssetRegistry::Get(); UFabLocalAssets* LocalAssets = GetMutableDefault<UFabLocalAssets>(); TArray<FString> ToRemoveKeys; for (auto [InPath, ListingID] : LocalAssets->PathsListingID) { if (!AssetRegistry->PathExists(InPath)) { ToRemoveKeys.Add(InPath); LocalAssets->ListingIdPath.Remove(ListingID); } } for (const FString& RemoveKey : ToRemoveKeys) { LocalAssets->PathsListingID.Remove(RemoveKey); } LocalAssets->SaveConfig(); } )
```

<a id="sym-404942"></a>

## UFabLocalAssets::AddLocalAsset::__anon3ddeaa780102

Plugins/Fab/Source/Fab/Private/Utilities/FabLocalAssets.h, строка 33 · function

```
UFabLocalAssets::AddLocalAsset::__anon3ddeaa780102()
```

Лямбда AST · строки 33–51

```
32 Захват лямбды — []
34 Объявляет — const IAssetRegistry* const AssetRegistry = IAssetRegistry::Get();
36 Объявляет — UFabLocalAssets* LocalAssets = GetMutableDefault<UFabLocalAssets>();
37 Объявляет — TArray<FString> ToRemoveKeys;
38 Перебор — for (auto [InPath, ListingID] : LocalAssets->PathsListingID)
40   Если (!AssetRegistry->PathExists(InPath))
42     Вызывает ToRemoveKeys.Add(InPath)
43     Вызывает LocalAssets->ListingIdPath.Remove(ListingID)
46 Перебор — for (const FString& RemoveKey : ToRemoveKeys)
48   Вызывает LocalAssets->PathsListingID.Remove(RemoveKey)
50 Вызывает LocalAssets->SaveConfig()
```

<a id="sym-404943"></a>

## UFabLocalAssets::FindPath

Plugins/Fab/Source/Fab/Private/Utilities/FabLocalAssets.h, строка 55 · function

```
const FString * UFabLocalAssets::FindPath(const FString & AssetID)
```

AST · строки 55–59

```
57 Объявляет — const UFabLocalAssets* LocalAssets = GetDefault<UFabLocalAssets>();
58 Возвращает LocalAssets->ListingIdPath.Find(AssetID)
```

<a id="sym-404944"></a>

## UFabLocalAssets::FindListingID

Plugins/Fab/Source/Fab/Private/Utilities/FabLocalAssets.h, строка 61 · function

```
const FString * UFabLocalAssets::FindListingID(const FString & Path)
```

AST · строки 61–76

```
63 Объявляет — const UFabLocalAssets* LocalAssets = GetDefault<UFabLocalAssets>();
64 Объявляет — TArray<FString> PathParts;
65 Вызывает FPaths::GetPath(Path).ParseIntoArray(PathParts, TEXT("/"))
66 Объявляет — FString PathBuilder = "/";
67 Перебор — for (const FString& PathPart : PathParts)
69   Обновляет PathBuilder операцией /= с PathPart
70   Если (const FString* FoundAssetID = LocalAssets->PathsListingID.Find(PathBuilder))
72     Возвращает FoundAssetID
75 Возвращает nullptr
```

<a id="sym-404945"></a>

## UFabLocalAssets::GetListingID

Plugins/Fab/Source/Fab/Private/Utilities/FabLocalAssets.h, строка 78 · function

```
void UFabLocalAssets::GetListingID(const FString & Path,FString & AssetID)
```

AST · строки 78–84

```
80 Если (const FString* FoundAssetID = FindListingID(Path))
82   Записывает в AssetID значение *FoundAssetID
```

<a id="sym-404946"></a>

## FQuixelAssetTypes::ExtractMeta

Plugins/Fab/Source/Fab/Private/Utilities/QuixelAssetTypes.cpp, строка 10 · function

```
TTuple<FString,FString> FQuixelAssetTypes::ExtractMeta(const FString & JsonFile,const FString & GltfFile)
```

AST · строки 10–130

```
12 Объявляет — FString FileContent;
13 Вызывает FFileHelper::LoadFileToString(FileContent, *JsonFile)
15 Объявляет — FAssetMetaDataJson AssetMetaDataJson;
16 Вызывает FJsonObjectConverter::JsonObjectStringToUStruct(FileContent, &AssetMetaDataJson)
17 Объявляет — const FString AssetId = AssetMetaDataJson.Id;
19 Если (!GltfFile.IsEmpty() && AssetMetaDataJson.Displacement_Scale_Tier1 >= 0.0f && AssetMetaDataJson.Displacement_Bias_Tier1 >= 0.0f)
22   Объявляет — const TSharedPtr<FJsonObject> DisplacementObject = MakeShareable(new FJsonObject);
23   Вызывает DisplacementObject->SetNumberField(TEXT("magnitude"), AssetMetaDataJson.Displacement_Scale_Tier1)
24   Вызывает DisplacementObject->SetNumberField(TEXT("center"), AssetMetaDataJson.Displacement_Bias_Tier1)
25   Если (FString GltfFileData; FFileHelper::LoadFileToString(GltfFileData, *GltfFile))
27     Объявляет — TSharedPtr<FJsonObject> GltfJson = MakeShareable(new FJsonObject);
28     Если (FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(GltfFileData), GltfJson))
30       Если (const TArray<TSharedPtr<FJsonValue>>* Materials; GltfJson->TryGetArrayField(TEXT("materials"), Materials))
32         Перебор — for (const TSharedPtr<FJsonValue>& Material : *Materials)
34           Объявляет — const TSharedPtr<FJsonObject>& MaterialObject = Material->AsObject();
35           Если (const TSharedPtr<FJsonObject>* Extras; MaterialObject->TryGetObjectField(TEXT("extras"), Extras))
37             Если (const TSharedPtr<FJsonObject>* Overrides; Extras->Get()->TryGetObjectField(TEXT("overrides"), Overrides))
39               Вызывает Overrides->Get()->SetObjectField(TEXT("displacement"), DisplacementObject)
41             Иначе
43               Объявляет — TSharedPtr<FJsonObject> OverridesObject = MakeShareable(new FJsonObject);
44               Вызывает OverridesObject->SetObjectField(TEXT("displacement"), DisplacementObject)
45               Вызывает Extras->Get()->SetObjectField(TEXT("overrides"), OverridesObject)
48           Иначе
50             Объявляет — TSharedPtr<FJsonObject> OverridesObject = MakeShareable(new FJsonObject);
51             Вызывает OverridesObject->SetObjectField(TEXT("displacement"), DisplacementObject)
52             Объявляет — TSharedPtr<FJsonObject> ExtrasObject = MakeShareable(new FJsonObject);
53             Вызывает ExtrasObject->SetObjectField(TEXT("overrides"), OverridesObject)
55             Вызывает MaterialObject->SetObjectField(TEXT("extras"), ExtrasObject)
60       Если (FString SerializedJson; FJsonSerializer::Serialize(GltfJson.ToSharedRef(), TJsonWriterFactory<TCHAR>::Create(&SerializedJson, 2)))
62         Вызывает FFileHelper::SaveStringToFile(SerializedJson, *GltfFile)
68 Если (AssetMetaDataJson.Categories.Num() == 0)
70   Возвращает { AssetId, "" }
76 Если (AssetMetaDataJson.Categories[0] == "3d")
78   Возвращает { AssetId, "3D" }
84 Если (AssetMetaDataJson.Categories[0] == "surface")
86   Возвращает { AssetId, "Surfaces" }
92 Если (AssetMetaDataJson.Categories[0] == "3dplant")
94   Возвращает { AssetId, "Plants" }
100 Если (AssetMetaDataJson.Categories[0] == "atlas" && AssetMetaDataJson.Categories.Num() > 1)
102   Если (AssetMetaDataJson.Categories[1] == "decals")
104     Возвращает { AssetId, "Decals" }
109   Если (AssetMetaDataJson.Categories[1] == "imperfections")
111     Возвращает { AssetId, "Imperfections" }
118 Если (AssetMetaDataJson.SemanticTags.Asset_Type == "decal")
120   Возвращает { AssetId, "Decals" }
126 Возвращает { AssetId, "" }
```

<a id="sym-404947"></a>

## FQuixelAssetTypes::ExtractMeta

Plugins/Fab/Source/Fab/Private/Utilities/QuixelAssetTypes.h, строка 42 · prototype

```
TTuple<FString,FString> FQuixelAssetTypes::ExtractMeta(const FString & JsonFile,const FString & GltfFile="")
```

[Разбор связанной реализации](symbols-0405.md#sym-404946)

<a id="sym-404948"></a>

## IFabWorkflow::CreateDownloadNotification

Plugins/Fab/Source/Fab/Private/Workflows/FabWorkflow.cpp, строка 11 · function

```
void IFabWorkflow::CreateDownloadNotification()
```

AST · строки 11–35

```
14 Объявляет — FNotificationInfo Info(FText::FromString("Downloading..."));
16 Записывает в ProgressWidget значение SNew(SNotificationProgressWidget) .ProgressText(FText::FromString("Downloading " + AssetName))
20 Записывает в Info.bFireAndForget значение false
21 Записывает в Info.FadeOutDuration значение 1.0f
22 Записывает в Info.ExpireDuration значение 0.0f
23 Записывает в Info.bUseThrobber значение true
24 Записывает в Info.bUseSuccessFailIcons значение true
25 Записывает в Info.bAllowThrottleWhenFrameRateIsLow значение false
26 Записывает в Info.bUseLargeFont значение false
27 Записывает в Info.ContentWidget значение ProgressWidget
29 Записывает в DownloadProgressNotification значение FSlateNotificationManager::Get().AddNotification(Info)
31 Если (DownloadProgressNotification.IsValid() && ProgressWidget)
33   Вызывает DownloadProgressNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-404949"></a>

## IFabWorkflow::SetDownloadNotificationProgress

Plugins/Fab/Source/Fab/Private/Workflows/FabWorkflow.cpp, строка 37 · function

```
void IFabWorkflow::SetDownloadNotificationProgress(const float Progress) const
```

AST · строки 37–47

```
39 Если (Progress > 100.0f || Progress < 0.0f)
41   Завершает вызов без значения
43 Если (DownloadProgressNotification.IsValid() && ProgressWidget)
45   Вызывает ProgressWidget->SetProgressPercent(Progress)
```

<a id="sym-404950"></a>

## IFabWorkflow::ExpireDownloadNotification

Plugins/Fab/Source/Fab/Private/Workflows/FabWorkflow.cpp, строка 49 · function

```
void IFabWorkflow::ExpireDownloadNotification(bool bSuccess) const
```

AST · строки 49–56

```
51 Если (DownloadProgressNotification.IsValid())
53   Вызывает DownloadProgressNotification->SetCompletionState(bSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
54   Вызывает DownloadProgressNotification->ExpireAndFadeout()
```

<a id="sym-404951"></a>

## IFabWorkflow::CreateImportNotification

Plugins/Fab/Source/Fab/Private/Workflows/FabWorkflow.cpp, строка 58 · function

```
void IFabWorkflow::CreateImportNotification()
```

AST · строки 58–78

```
61 Объявляет — FNotificationInfo Info(FText::FromString("Importing..."));
64 Записывает в Info.bFireAndForget значение false
65 Записывает в Info.FadeOutDuration значение 1.0f
66 Записывает в Info.ExpireDuration значение 0.0f
67 Записывает в Info.bUseThrobber значение true
68 Записывает в Info.bUseSuccessFailIcons значение true
69 Записывает в Info.bAllowThrottleWhenFrameRateIsLow значение false
70 Записывает в Info.bUseLargeFont значение false
72 Записывает в ImportProgressNotification значение FSlateNotificationManager::Get().AddNotification(Info)
74 Если (ImportProgressNotification.IsValid())
76   Вызывает ImportProgressNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-404952"></a>

## IFabWorkflow::ExpireImportNotification

Plugins/Fab/Source/Fab/Private/Workflows/FabWorkflow.cpp, строка 80 · function

```
void IFabWorkflow::ExpireImportNotification(bool bSuccess) const
```

AST · строки 80–87

```
82 Если (ImportProgressNotification.IsValid())
84   Вызывает ImportProgressNotification->SetCompletionState(bSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
85   Вызывает ImportProgressNotification->ExpireAndFadeout()
```

<a id="sym-404953"></a>

## FGenericDragDropWorkflow::FGenericDragDropWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.cpp, строка 21 · function

```
FGenericDragDropWorkflow::FGenericDragDropWorkflow(const FString & InAssetId,const FString & InAssetName)
```

AST · строки 21–25

```
22 Инициализирует — : FGenericImportWorkflow(InAssetId, InAssetName, "")
24 Записывает в bIsDragDropWorkflow значение true
```

<a id="sym-404954"></a>

## FGenericDragDropWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.cpp, строка 27 · function

```
void FGenericDragDropWorkflow::Execute()
```

AST · строки 27–84

```
29 Объявляет — FString AssetImportFolder = AssetName.IsEmpty() ? AssetId : AssetName;
30 Вызывает FAssetUtils::SanitizeFolderName(AssetImportFolder)
31 Записывает в ImportLocation значение "/Game/Fab" / AssetImportFolder
33 Если (FAssetData CachedMeshData; CheckForCachedAsset(ImportLocation, CachedMeshData))
35   Записывает в DragOperation значение MakeUnique<FDragImportOperation>(CachedMeshData, EDragAssetType::Mesh)
36   Вызывает FGenericImportWorkflow::CompleteWorkflow()
37   Завершает вызов без значения
40 Объявляет — FAssetData PlaceHolderAsset(FSoftObjectPath("/Fab/Placeholders/MeshPlaceholder.MeshPlaceholder").TryLoad());
41 Записывает в DragOperation значение MakeUnique<FDragImportOperation>(PlaceHolderAsset, EDragAssetType::Mesh)
43 Объявляет — TWeakObjectPtr<UFabBrowserApi> WeakApi = FFabBrowser::GetBrowserApi();
44 Объявляет — UFabBrowserApi* FabBrowserApi = WeakApi.Get();
45 Если (!FabBrowserApi)
47   Вызывает CancelWorkflow()
48   Завершает вызов без значения
51 Объявляет — auto OnDragInfoSuccess = [this, WeakThis = AsWeak(), WeakApi](const FString& InDownloadUrl, const FFabAssetMetadata& AssetMetadata) { // The bridge holds this callback but the registry owns the workflow, which can be released first. const TSharedPtr<IFabWorkflow> PinnedThis = WeakThis.Pin(); if (!PinnedThis.IsValid()) { return; } // An empty asset id means the bridge is being destroyed and no url will arrive. if (AssetMetadata.AssetId.IsEmpty() || AssetId == AssetMetadata.AssetId) { if (InDownloadUrl.IsEmpty()) { CancelWorkflow(); } else { DownloadUrl = InDownloadUrl; DownloadContent(); } if (SignedUrlHandle.IsValid()) { if (UFabBrowserApi* Api = WeakApi.Get()) { Api->RemoveSignedUrlHandle(SignedUrlHandle); } SignedUrlHandle.Reset(); } } };
83 Записывает в SignedUrlHandle значение FabBrowserApi->AddSignedUrlCallback(OnDragInfoSuccess)
```

<a id="sym-404955"></a>

## FGenericDragDropWorkflow::Execute::__anon98011ca90102

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.cpp, строка 52 · function

```
FGenericDragDropWorkflow::Execute::__anon98011ca90102(const FString& InDownloadUrl, const FFabAssetMetadata& AssetMetadata)
```

Лямбда AST · строки 52–81

```
51 Захват лямбды — [this, WeakThis = AsWeak(), WeakApi]
54 Объявляет — const TSharedPtr<IFabWorkflow> PinnedThis = WeakThis.Pin();
55 Если (!PinnedThis.IsValid())
57   Завершает вызов без значения
61 Если (AssetMetadata.AssetId.IsEmpty() || AssetId == AssetMetadata.AssetId)
63   Если (InDownloadUrl.IsEmpty())
65     Вызывает CancelWorkflow()
67   Иначе
69     Записывает в DownloadUrl значение InDownloadUrl
70     Вызывает DownloadContent()
72   Если (SignedUrlHandle.IsValid())
74     Если (UFabBrowserApi* Api = WeakApi.Get())
76       Вызывает Api->RemoveSignedUrlHandle(SignedUrlHandle)
78     Вызывает SignedUrlHandle.Reset()
```

<a id="sym-404956"></a>

## FGenericDragDropWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.cpp, строка 86 · function

```
void FGenericDragDropWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

AST · строки 86–111

```
88 Вызывает FGenericImportWorkflow::OnContentDownloadProgress(Request, DownloadStats)
90 Если (DownloadStats.PercentComplete > 100.0f || DownloadStats.PercentComplete < 0.0f)
92   Завершает вызов без значения
94 Если (DragOperation)
96   Объявляет — const TWeakObjectPtr<AActor>& SpawnedActor = DragOperation->GetSpawnedActor();
97   Если (!SpawnedActor.IsValid())
97     Завершает вызов без значения
99   Если (UMeshComponent* const MeshComponent = SpawnedActor->GetComponentByClass<UMeshComponent>())
101     Если (MeshComponent->GetNumOverrideMaterials() == 0)
103       Вызывает MeshComponent->SetMaterial(0, UMaterialInstanceDynamic::Create(MeshComponent->GetMaterial(0), MeshComponent))
105     Если (UMaterialInstanceDynamic* const Material = Cast<UMaterialInstanceDynamic>(MeshComponent->GetMaterial(0)))
107       Вызывает Material->SetScalarParameterValue("Progress", DownloadStats.PercentComplete / 100.0f)
```

<a id="sym-404957"></a>

## FGenericDragDropWorkflow::CompleteWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.cpp, строка 113 · function

```
void FGenericDragDropWorkflow::CompleteWorkflow()
```

AST · строки 113–130

```
115 Если (UStaticMesh* ImportedMesh = GetImportedObjectOfType<UStaticMesh>())
117   Вызывает DragOperation->UpdateDraggedAsset(ImportedMesh, EDragAssetType::Mesh)
118   Вызывает FGenericImportWorkflow::CompleteWorkflow()
120 Иначе
120   Если (USkeletalMesh* ImportedSkeletalMesh = GetImportedObjectOfType<USkeletalMesh>())
122     Вызывает DragOperation->UpdateDraggedAsset(ImportedSkeletalMesh, EDragAssetType::Mesh)
123     Вызывает FGenericImportWorkflow::CompleteWorkflow()
125   Иначе
127     Вызывает FAB_LOG_ERROR("Drag and Drop failed for FAB Asset %s", *AssetName)
128     Вызывает CancelWorkflow()
```

<a id="sym-404958"></a>

## FGenericDragDropWorkflow::CancelWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.cpp, строка 132 · function

```
void FGenericDragDropWorkflow::CancelWorkflow()
```

AST · строки 132–140

```
134 Если (DragOperation)
136   Вызывает DragOperation->DeleteSpawnedActor()
137   Вызывает DragOperation->CancelOperation()
139 Вызывает FGenericImportWorkflow::CancelWorkflow()
```

<a id="sym-404959"></a>

## FGenericDragDropWorkflow::CheckForCachedAsset

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.cpp, строка 142 · function

```
bool FGenericDragDropWorkflow::CheckForCachedAsset(const FString & SearchPath,FAssetData & CachedMeshData) const
```

AST · строки 142–158

```
144 Объявляет — FARFilter Filter;
145 Вызывает Filter.PackagePaths.Add(FName(*SearchPath))
146 Вызывает Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
147 Вызывает Filter.ClassPaths.Add(UStaticMesh::StaticClass()->GetClassPathName())
148 Записывает в Filter.bRecursivePaths значение true
150 Объявляет — TArray<FAssetData> AssetDataList;
151 Вызывает IAssetRegistry::Get()->GetAssets(Filter, AssetDataList)
152 Если (!AssetDataList.IsEmpty())
154   Записывает в CachedMeshData значение MoveTemp(AssetDataList[0])
155   Возвращает true
157 Возвращает false
```

<a id="sym-404960"></a>

## FGenericDragDropWorkflow::FGenericDragDropWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.h, строка 13 · prototype

```
FGenericDragDropWorkflow::FGenericDragDropWorkflow(const FString & InAssetId,const FString & InAssetName)
```

[Разбор связанной реализации](symbols-0405.md#sym-404953)

<a id="sym-404961"></a>

## FGenericDragDropWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.h, строка 15 · prototype

```
void FGenericDragDropWorkflow::Execute()
```

[Разбор связанной реализации](symbols-0405.md#sym-404954)

<a id="sym-404962"></a>

## FGenericDragDropWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.h, строка 17 · prototype

```
void FGenericDragDropWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0405.md#sym-404956)

<a id="sym-404963"></a>

## FGenericDragDropWorkflow::CompleteWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.h, строка 19 · prototype

```
void FGenericDragDropWorkflow::CompleteWorkflow()
```

[Разбор связанной реализации](symbols-0405.md#sym-404957)

<a id="sym-404964"></a>

## FGenericDragDropWorkflow::CancelWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.h, строка 20 · prototype

```
void FGenericDragDropWorkflow::CancelWorkflow()
```

[Разбор связанной реализации](symbols-0405.md#sym-404958)

<a id="sym-404965"></a>

## FGenericDragDropWorkflow::CheckForCachedAsset

Plugins/Fab/Source/Fab/Private/Workflows/GenericDragDropWorkflow.h, строка 23 · prototype

```
bool FGenericDragDropWorkflow::CheckForCachedAsset(const FString & SearchPath,FAssetData & CachedMeshData) const
```

[Разбор связанной реализации](symbols-0405.md#sym-404959)

<a id="sym-404966"></a>

## FGenericImportWorkflow::FGenericImportWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 20 · function

```
FGenericImportWorkflow::FGenericImportWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InDownloadURL)
```

AST · строки 20–22

```
21 Инициализирует — : IFabWorkflow(InAssetId, InAssetName, InDownloadURL)
22 Пустое тело функции.
```

<a id="sym-404967"></a>

## FGenericImportWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 24 · function

```
void FGenericImportWorkflow::Execute()
```

Передаёт управление DownloadContent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает DownloadContent()
```

<a id="sym-404968"></a>

## FGenericImportWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 29 · function

```
void FGenericImportWorkflow::DownloadContent()
```

AST · строки 29–39

```
31 Вызывает CreateDownloadNotification()
33 Объявляет — const FString DownloadLocation = FFabAssetsCache::GetCacheLocation() / AssetId;
35 Записывает в DownloadRequest значение MakeShared<FFabDownloadRequest>(AssetId, DownloadUrl, DownloadLocation, EFabDownloadType::HTTP)
36 Вызывает DownloadRequest->OnDownloadProgress().AddSP(this, &FGenericImportWorkflow::OnContentDownloadProgress)
37 Вызывает DownloadRequest->OnDownloadComplete().AddSP(this, &FGenericImportWorkflow::OnContentDownloadComplete)
38 Вызывает DownloadRequest->ExecuteRequest()
```

<a id="sym-404969"></a>

## FGenericImportWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 41 · function

```
void FGenericImportWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

Передаёт управление SetDownloadNotificationProgress с аргументами DownloadStats.PercentComplete. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает SetDownloadNotificationProgress(DownloadStats.PercentComplete)
```

<a id="sym-404970"></a>

## FGenericImportWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 46 · function

```
void FGenericImportWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

AST · строки 46–196

```
48 Если (!DownloadStats.bIsSuccess)
50   Вызывает FAB_LOG_ERROR("Failed to download FAB Asset %s", *AssetName)
51   Вызывает ExpireDownloadNotification(false)
52   Вызывает CancelWorkflow()
53   Завершает вызов без значения
55 Вызывает ExpireDownloadNotification(true)
57 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
59 Объявляет — const FString& DownloadedFile = DownloadStats.DownloadedFiles[0];
60 Если (DownloadedFile.EndsWith(".zip") || DownloadedFile.EndsWith(".rar"))
62   Объявляет — auto UnzipFileHelper = [this](const FString& ZipFilename, const FString ExtractLocation) { if (!FAssetUtils::Unzip(ZipFilename, ExtractLocation)) { FAB_LOG_ERROR("Failed to unzip FAB Asset %s", *AssetName); ExpireDownloadNotification(false); return false; } return true; };
73   Объявляет — const FString ExtractLocation = FPaths::GetBaseFilename(DownloadedFile, false) + "_extracted";
74   Если (!UnzipFileHelper(DownloadedFile, ExtractLocation))
76     Вызывает CancelWorkflow()
77     Завершает вызов без значения
81   Объявляет — TArray<FString> ZipFiles;
82   Вызывает FileManager.FindFilesRecursively(ZipFiles, *ExtractLocation, TEXT(".rar"))
83   Если (!ZipFiles.IsEmpty())
85     Вызывает FAB_LOG_ERROR("'.rar' extract support is unavailable. Asset: %s", *AssetName)
86     Если (FMessageDialog::Open( EAppMsgCategory::Warning, EAppMsgType::YesNo, FText::FromString( "Some files will not be imported as '.rar' extract support is unavailable.\nDo you want to open the file to manually Extract and Import?") ) == EAppReturnType::Yes)
93       Вызывает FPlatformProcess::ExploreFolder(*ZipFiles[0])
95     Вызывает ZipFiles.Empty()
97   Вызывает FileManager.FindFilesRecursively(ZipFiles, *ExtractLocation, TEXT(".zip"))
98   Перебор — for (const FString& ZipFile : ZipFiles)
100     Если (!UnzipFileHelper(ZipFile, FPaths::GetBaseFilename(ZipFile, false) + "_extracted"))
102       Вызывает CancelWorkflow()
103       Завершает вызов без значения
108 Объявляет — TArray<FString> ImportFiles;
109 Объявляет — const FString SearchPath = FPaths::GetPath(DownloadedFile);
110 Вызывает FileManager.FindFilesRecursively(ImportFiles, *SearchPath, TEXT("gltf"))
111 Вызывает FileManager.FindFilesRecursively(ImportFiles, *SearchPath, TEXT("glb"))
112 Если (ImportFiles.IsEmpty())
114   Объявляет — const TSet<FString> MeshImportExtensions = { "fbx", "obj", "usdz", };
119   Объявляет — const TSet<FString> TextureImportExtensions = { "jpg", "jpeg", "png", "exr", "bmp", "tif", "tiff", "webp", };
129   Объявляет — bool bEmbeddedTextures = false;
130   Вызывает FileManager.IterateDirectoryRecursively( *SearchPath, [&](const TCHAR* FilenameOrDirectory, const bool bIsDirectory) { if (bIsDirectory) { if (FCString::Strfind(FilenameOrDirectory, TEXT(".fbm"))) bEmbeddedTextures = true; return true; } const FString Extension = FPaths::GetExtension(FilenameOrDirectory); if (MeshImportExtensions.Contains(Extension) || TextureImportExtensions.Contains(Extension)) { const bool bExist = ImportFiles.ContainsByPredicate( [CleanFilename = FPaths::GetCleanFilename(FilenameOrDirectory)](const FString& Path) { if (FPaths::GetCleanFilename(Path) == CleanFilename) return true; return false; } ); if (!bExist) ImportFiles.Add(FilenameOrDirectory); } return true; } )
157   Если (bEmbeddedTextures)
159     Вызывает ImportFiles.RemoveAll( [&](const FString& Path) { if (TextureImportExtensions.Contains(FPaths::GetExtension(Path))) return true; return false; } )
170 Объявляет — const auto IsSameFilename = [](const FString& A, const FString& B) { return FPaths::GetBaseFilename(A) == FPaths::GetBaseFilename(B); };
171 Объявляет — TArray<FString> UpdatedImportFiles;
172 Вызывает UpdatedImportFiles.Reserve(ImportFiles.Num())
173 Перебор — for (FString& ImportFile : ImportFiles)
175   Если (UpdatedImportFiles.ContainsByPredicate([&](const FString& Path) { return IsSameFilename(ImportFile, Path); }))
177     Объявляет — const FString Extension = FPaths::GetExtension(ImportFile);
178     Объявляет — const FString NewFile = FPaths::GetBaseFilename(ImportFile, false) + '_' + Extension + '.' + Extension;
179     Если (FileManager.MoveFile(*NewFile, *ImportFile))
180       Записывает в ImportFile значение NewFile
183   Если (FPaths::FileExists(ImportFile))
184     Вызывает UpdatedImportFiles.Add(ImportFile)
187 Если (UpdatedImportFiles.IsEmpty())
189   Вызывает FAB_LOG_ERROR("Import files not found for %s", *AssetName)
190   Вызывает ExpireDownloadNotification(false)
191   Вызывает CancelWorkflow()
192   Завершает вызов без значения
195 Вызывает ImportContent(UpdatedImportFiles)
```

<a id="sym-404971"></a>

## FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10102

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 63 · function

```
FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10102(const FString& ZipFilename, const FString ExtractLocation)
```

Лямбда AST · строки 63–71

```
62 Захват лямбды — [this]
64 Если (!FAssetUtils::Unzip(ZipFilename, ExtractLocation))
66   Вызывает FAB_LOG_ERROR("Failed to unzip FAB Asset %s", *AssetName)
67   Вызывает ExpireDownloadNotification(false)
68   Возвращает false
70 Возвращает true
```

<a id="sym-404972"></a>

## FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10202

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 133 · function

```
FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10202(const TCHAR* FilenameOrDirectory, const bool bIsDirectory)
```

Лямбда AST · строки 133–155

```
132 Захват лямбды — [&]
134 Если (bIsDirectory)
136   Если (FCString::Strfind(FilenameOrDirectory, TEXT(".fbm")))
137     Записывает в bEmbeddedTextures значение true
138   Возвращает true
140 Объявляет — const FString Extension = FPaths::GetExtension(FilenameOrDirectory);
141 Если (MeshImportExtensions.Contains(Extension) || TextureImportExtensions.Contains(Extension))
143   Объявляет — const bool bExist = ImportFiles.ContainsByPredicate( [CleanFilename = FPaths::GetCleanFilename(FilenameOrDirectory)](const FString& Path) { if (FPaths::GetCleanFilename(Path) == CleanFilename) return true; return false; } );
151   Если (!bExist)
152     Вызывает ImportFiles.Add(FilenameOrDirectory)
154 Возвращает true
```

<a id="sym-404973"></a>

## FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10202::__anond7f33cb10302

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 145 · function

```
FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10202::__anond7f33cb10302(const FString& Path)
```

Лямбда AST · строки 145–149

```
144 Захват лямбды — [CleanFilename = FPaths::GetCleanFilename(FilenameOrDirectory)]
146 Если (FPaths::GetCleanFilename(Path) == CleanFilename)
147   Возвращает true
148 Возвращает false
```

<a id="sym-404974"></a>

## FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10402

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 161 · function

```
FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10402(const FString& Path)
```

Лямбда AST · строки 161–165

```
160 Захват лямбды — [&]
162 Если (TextureImportExtensions.Contains(FPaths::GetExtension(Path)))
163   Возвращает true
164 Возвращает false
```

<a id="sym-404975"></a>

## FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10502

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 170 · function

```
FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10502(const FString& A, const FString& B)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — []
170 Возвращает FPaths::GetBaseFilename(A) == FPaths::GetBaseFilename(B)
```

<a id="sym-404976"></a>

## FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10602

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 175 · function

```
FGenericImportWorkflow::OnContentDownloadComplete::__anond7f33cb10602(const FString& Path)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [&]
175 Возвращает IsSameFilename(ImportFile, Path)
```

<a id="sym-404977"></a>

## FGenericImportWorkflow::CompleteWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 198 · function

```
void FGenericImportWorkflow::CompleteWorkflow()
```

AST · строки 198–202

```
200 Вызывает FAssetUtils::SyncContentBrowserToFolder(ImportLocation, !bIsDragDropWorkflow)
201 Вызывает IFabWorkflow::CompleteWorkflow()
```

<a id="sym-404978"></a>

## FGenericImportWorkflow::ImportContent

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 204 · function

```
void FGenericImportWorkflow::ImportContent(const TArray<FString> & ImportFiles)
```

AST · строки 204–231

```
206 Объявляет — FString AssetImportFolder = AssetName.IsEmpty() ? AssetId : AssetName;
207 Вызывает FAssetUtils::SanitizeFolderName(AssetImportFolder)
209 Записывает в ImportLocation значение "/Game/Fab" / AssetImportFolder
211 Вызывает FFabGenericImporter::ImportAsset( ImportFiles, ImportLocation, [this](const TArray<UObject*>& Objects) { if (!Objects.IsEmpty()) { ImportedObjects = Objects; UFabLocalAssets::AddLocalAsset(ImportLocation, AssetId); ExpireImportNotification(true); CompleteWorkflow(); } else { FAB_LOG_ERROR("Asset import failed: %s", *AssetName); ExpireImportNotification(false); CancelWorkflow(); } } )
```

<a id="sym-404979"></a>

## FGenericImportWorkflow::ImportContent::__anond7f33cb10702

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.cpp, строка 215 · function

```
FGenericImportWorkflow::ImportContent::__anond7f33cb10702(const TArray<UObject*>& Objects)
```

Лямбда AST · строки 215–229

```
214 Захват лямбды — [this]
216 Если (!Objects.IsEmpty())
218   Записывает в ImportedObjects значение Objects
219   Вызывает UFabLocalAssets::AddLocalAsset(ImportLocation, AssetId)
220   Вызывает ExpireImportNotification(true)
221   Вызывает CompleteWorkflow()
223 Иначе
225   Вызывает FAB_LOG_ERROR("Asset import failed: %s", *AssetName)
226   Вызывает ExpireImportNotification(false)
227   Вызывает CancelWorkflow()
```

<a id="sym-404980"></a>

## FGenericImportWorkflow::FGenericImportWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.h, строка 15 · prototype

```
FGenericImportWorkflow::FGenericImportWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InDownloadURL)
```

[Разбор связанной реализации](symbols-0405.md#sym-404966)

<a id="sym-404981"></a>

## FGenericImportWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.h, строка 17 · prototype

```
void FGenericImportWorkflow::Execute()
```

[Разбор связанной реализации](symbols-0405.md#sym-404967)

<a id="sym-404982"></a>

## FGenericImportWorkflow::ImportContent

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.h, строка 20 · prototype

```
void FGenericImportWorkflow::ImportContent(const TArray<FString> & SourceFiles)
```

[Разбор связанной реализации](symbols-0405.md#sym-404978)

<a id="sym-404983"></a>

## FGenericImportWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.h, строка 21 · prototype

```
void FGenericImportWorkflow::DownloadContent()
```

[Разбор связанной реализации](symbols-0405.md#sym-404968)

<a id="sym-404984"></a>

## FGenericImportWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.h, строка 23 · prototype

```
void FGenericImportWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0405.md#sym-404969)

<a id="sym-404985"></a>

## FGenericImportWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.h, строка 24 · prototype

```
void FGenericImportWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0405.md#sym-404970)

<a id="sym-404986"></a>

## FGenericImportWorkflow::CompleteWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/GenericImportWorkflow.h, строка 26 · prototype

```
void FGenericImportWorkflow::CompleteWorkflow()
```

[Разбор связанной реализации](symbols-0405.md#sym-404977)

<a id="sym-404987"></a>

## FMetaHumanImportWorkflow::FMetaHumanImportWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.cpp, строка 18 · function

```
FMetaHumanImportWorkflow::FMetaHumanImportWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InDownloadURL)
```

AST · строки 18–20

```
19 Инициализирует — : IFabWorkflow(InAssetId, InAssetName, InDownloadURL)
20 Пустое тело функции.
```

<a id="sym-404988"></a>

## FMetaHumanImportWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.cpp, строка 22 · function

```
void FMetaHumanImportWorkflow::Execute()
```

Передаёт управление DownloadContent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает DownloadContent()
```

<a id="sym-404989"></a>

## FMetaHumanImportWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.cpp, строка 27 · function

```
void FMetaHumanImportWorkflow::DownloadContent()
```

AST · строки 27–37

```
29 Вызывает CreateDownloadNotification()
31 Объявляет — const FString DownloadLocation = FFabAssetsCache::GetCacheLocation() / AssetId;
33 Записывает в DownloadRequest значение MakeShared<FFabDownloadRequest>(AssetId, DownloadUrl, DownloadLocation, EFabDownloadType::HTTP)
34 Вызывает DownloadRequest->OnDownloadProgress().AddSP(this, &FMetaHumanImportWorkflow::OnContentDownloadProgress)
35 Вызывает DownloadRequest->OnDownloadComplete().AddSP(this, &FMetaHumanImportWorkflow::OnContentDownloadComplete)
36 Вызывает DownloadRequest->ExecuteRequest()
```

<a id="sym-404990"></a>

## FMetaHumanImportWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.cpp, строка 39 · function

```
void FMetaHumanImportWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

Передаёт управление SetDownloadNotificationProgress с аргументами DownloadStats.PercentComplete. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает SetDownloadNotificationProgress(DownloadStats.PercentComplete)
```

<a id="sym-404991"></a>

## FMetaHumanImportWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.cpp, строка 44 · function

```
void FMetaHumanImportWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

AST · строки 44–56

```
46 Если (!DownloadStats.bIsSuccess)
48   Вызывает FAB_LOG_ERROR("Failed to download FAB Asset %s", *AssetName)
49   Вызывает ExpireDownloadNotification(false)
50   Вызывает CancelWorkflow()
51   Завершает вызов без значения
53 Вызывает ExpireDownloadNotification(true)
55 Вызывает ImportContent(DownloadStats.DownloadedFiles)
```

<a id="sym-404992"></a>

## FMetaHumanImportWorkflow::ImportContent

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.cpp, строка 58 · function

```
void FMetaHumanImportWorkflow::ImportContent(const TArray<FString> & ImportFiles)
```

AST · строки 58–69

```
60 Объявляет — const TArray<UObject*> ImportedAssets = IAssetTools::Get().ImportAssets(ImportFiles, "/Game/Fab/MetaHuman");
61 Если (ImportedAssets.Num())
63   Вызывает CompleteWorkflow()
65 Иначе
67   Вызывает CancelWorkflow()
```

<a id="sym-404993"></a>

## FMetaHumanImportWorkflow::FMetaHumanImportWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.h, строка 14 · prototype

```
FMetaHumanImportWorkflow::FMetaHumanImportWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InDownloadURL)
```

[Разбор связанной реализации](symbols-0405.md#sym-404987)

<a id="sym-404994"></a>

## FMetaHumanImportWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.h, строка 16 · prototype

```
void FMetaHumanImportWorkflow::Execute()
```

[Разбор связанной реализации](symbols-0405.md#sym-404988)

<a id="sym-404995"></a>

## FMetaHumanImportWorkflow::ImportContent

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.h, строка 19 · prototype

```
void FMetaHumanImportWorkflow::ImportContent(const TArray<FString> & SourceFiles)
```

[Разбор связанной реализации](symbols-0405.md#sym-404992)

<a id="sym-404996"></a>

## FMetaHumanImportWorkflow::DownloadContent

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.h, строка 20 · prototype

```
void FMetaHumanImportWorkflow::DownloadContent()
```

[Разбор связанной реализации](symbols-0405.md#sym-404989)

<a id="sym-404997"></a>

## FMetaHumanImportWorkflow::OnContentDownloadProgress

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.h, строка 22 · prototype

```
void FMetaHumanImportWorkflow::OnContentDownloadProgress(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0405.md#sym-404990)

<a id="sym-404998"></a>

## FMetaHumanImportWorkflow::OnContentDownloadComplete

Plugins/Fab/Source/Fab/Private/Workflows/MetaHumanImportWorkflow.h, строка 23 · prototype

```
void FMetaHumanImportWorkflow::OnContentDownloadComplete(const FFabDownloadRequest * Request,const FFabDownloadStats & DownloadStats)
```

[Разбор связанной реализации](symbols-0405.md#sym-404991)

<a id="sym-404999"></a>

## FPackImportWorkflow::FPackImportWorkflow

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 23 · function

```
FPackImportWorkflow::FPackImportWorkflow(const FString & InAssetId,const FString & InAssetName,const FString & InManifestDownloadUrl,const FString & InBaseUrls)
```

AST · строки 23–26

```
24 Инициализирует — : IFabWorkflow(InAssetId, InAssetName, InManifestDownloadUrl) , BaseUrls(InBaseUrls)
26 Пустое тело функции.
```

<a id="sym-405000"></a>

## FPackImportWorkflow::Execute

Plugins/Fab/Source/Fab/Private/Workflows/PackImportWorkflow.cpp, строка 28 · function

```
void FPackImportWorkflow::Execute()
```

Передаёт управление DownloadContent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает DownloadContent()
```

